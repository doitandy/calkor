// lsm_filter.c
#include "vmlinux.h"
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>

#define EACCES 13

SEC("lsm/path_unlink")
int BPF_PROG(lsm_path_unlink, const struct path *dir, struct dentry *dentry) {
    // 1. 현재 실행 중인 프로세스의 UID/GID 정보 획득
    // 하위 32비트는 UID, 상위 32비트는 GID를 반환함
    __u64 id = bpf_get_current_uid_gid();
    __u32 uid = (__u32)id;

    // 2. 관리자 권한 검증 (UID가 0이면 root 또는 정상적인 sudo 실행 상태임)
    // 최고 관리자 계정은 시스템 운영 유지를 위해 파일 삭제 허용
    if (uid == 0) {
        return 0; 
    }

    // 3. 일반 사용자 계정(UID != 0)의 삭제 시도만 커널에서 즉시 차단
    return -EACCES;
}

char _license[] SEC("license") = "GPL";
