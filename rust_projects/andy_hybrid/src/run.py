import andy_core

# Rust 엔진 호출
print("--- Rust Engine 가동 ---")
status = andy_core.calculate_risk(1483.0, 0.65)
print(status)
