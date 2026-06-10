// xdp_filter.c
#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <linux/if_ether.h>
#include <linux/ip.h>
#include <linux/in.h>

// 1. 실시간 차단 IP를 저장할 커널 내부 해시 맵 정의
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __uint(max_entries, 10240);       // 최대 10,240개 IP 동시 차단 가능
    __type(key, __u32);               // Key: IPv4 주소 (32비트 정수)
    __type(value, __u32);             // Value: 카운터 또는 플래그 (32비트 정수)
} blacklist_map SEC(".maps");

SEC("xdp_pass")
int xdp_filter_ip(struct xdp_md *ctx) {
    void *data_end = (void *)(long)ctx->data_end;
    void *data = (void *)(long)ctx->data;

    struct ethhdr *eth = data;
    if ((void *)(eth + 1) > data_end)
        return XDP_PASS;

    if (eth->h_proto == __constant_htons(ETH_P_IP)) {
        struct iphdr *iph = (void *)(eth + 1);
        if ((void *)(iph + 1) > data_end)
            return XDP_PASS;

        // 2. 패킷의 발신지 IP(Key)가 커널 맵에 존재하는지 조회
        __u32 src_ip = iph->saddr;
        __u32 *value = bpf_map_lookup_elem(&blacklist_map, &src_ip);
        
        // 맵에 매칭되는 IP가 존재하면 커널 최하단에서 즉시 차단
        if (value) {
            return XDP_DROP; 
        }
    }

    return XDP_PASS;
}

char _license[] SEC("license") = "GPL";
