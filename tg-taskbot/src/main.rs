use teloxide::{prelude::*, utils::command::BotCommands};

mod commands;
mod stock;
mod task;

use commands::Cmd;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    let bot = Bot::from_env();
    log::info!("TaskBot 시작");

    Cmd::repl(bot, handle).await;
}

async fn handle(bot: Bot, msg: Message, cmd: Cmd) -> ResponseResult<()> {
    let allowed_id: u64 = std::env::var("ALLOWED_USER_ID")
        .expect("ALLOWED_USER_ID 환경변수 없음")
        .parse()
        .expect("ALLOWED_USER_ID는 숫자여야 함");

    if msg.from.as_ref().map(|u| u.id.0) != Some(allowed_id) {
        log::warn!("허가되지 않은 접근: {:?}", msg.from.as_ref().map(|u| u.id));
        return Ok(());
    }

    let reply = match cmd {
        Cmd::Help => Cmd::descriptions().to_string(),

        Cmd::Add(desc) => {
            if desc.trim().is_empty() {
                "사용법: /add 태스크 내용".to_string()
            } else {
                match task::add(desc.trim()).await {
                    Ok(out) => out,
                    Err(e) => format!("오류: {e}"),
                }
            }
        }

        Cmd::List => match task::list().await {
            Ok(tasks) if tasks.is_empty() => "대기 중인 태스크 없음".to_string(),
            Ok(tasks) => format_list(&tasks),
            Err(e) => format!("오류: {e}"),
        },

        Cmd::Done(id) => match task::done(id).await {
            Ok(()) => format!("#{id} 완료 처리됨"),
            Err(e) => format!("오류: {e}"),
        },

        Cmd::Del(id) => match task::delete(id).await {
            Ok(()) => format!("#{id} 삭제됨"),
            Err(e) => format!("오류: {e}"),
        },

        Cmd::Stock(sym) => {
            if sym.trim().is_empty() {
                "사용법: /stock nvda".to_string()
            } else {
                match stock::quote(sym.trim()).await {
                    Ok(msg) => msg,
                    Err(e) => format!("오류: {e}"),
                }
            }
        }

        Cmd::Annotate(input) => {
            let mut parts = input.trim().splitn(2, ' ');
            match (parts.next(), parts.next()) {
                (Some(id_str), Some(note)) => match id_str.parse::<u64>() {
                    Ok(id) => match task::annotate(id, note).await {
                        Ok(()) => format!("#{id} 메모 추가됨"),
                        Err(e) => format!("오류: {e}"),
                    },
                    Err(_) => "사용법: /annotate 3 메모 내용".to_string(),
                },
                _ => "사용법: /annotate 3 메모 내용".to_string(),
            }
        }
    };

    bot.send_message(msg.chat.id, reply).await?;
    Ok(())
}

fn format_list(tasks: &[task::Task]) -> String {
    let mut lines = vec![format!("대기 중인 태스크 ({})\n", tasks.len())];
    for t in tasks {
        let project = t
            .project
            .as_deref()
            .map(|p| format!(" [{p}]"))
            .unwrap_or_default();
        let tags = t
            .tags
            .as_ref()
            .filter(|v| !v.is_empty())
            .map(|v| format!(" +{}", v.join(" +")))
            .unwrap_or_default();
        lines.push(format!("{}. {}{}{}", t.id, t.description, project, tags));
    }
    lines.join("\n")
}
