use teloxide::utils::command::BotCommands;

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "TaskBot 명령어:")]
pub enum Cmd {
    #[command(description = "이 도움말 보기")]
    Help,
    #[command(description = "태스크 추가  예) /add 보험료 정산 확인")]
    Add(String),
    #[command(description = "대기 목록 보기")]
    List,
    #[command(description = "완료 처리    예) /done 3")]
    Done(u64),
    #[command(description = "태스크 삭제  예) /del 3")]
    Del(u64),
    #[command(description = "메모 추가    예) /annotate 3 고객 전화 확인")]
    Annotate(String),
    #[command(description = "주식 시세    예) /stock nvda")]
    Stock(String),
}
