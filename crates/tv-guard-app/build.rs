fn main() { // 定义函数 main
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") { // 条件判断
        return; // 返回结果
    } // 结束代码块

    let cc = std::env::var("CC").unwrap_or_else(|_| "clang".to_string()); // 绑定变量 cc
    let Ok(output) = std::process::Command::new(cc) // 绑定变量 Ok
        .arg("--print-search-dirs") // 调用方法 arg
        .output() // 调用方法 output
    else { // 否则分支
        return; // 返回结果
    }; // 结束代码块
    if !output.status.success() { // 条件判断
        return; // 返回结果
    } // 结束代码块

    let stdout = String::from_utf8_lossy(&output.stdout); // 绑定变量 stdout
    if let Some(base) = stdout // 模式匹配条件分支
        .lines() // 调用方法 lines
        .find_map(|line| line.strip_prefix("libraries: =")) // 调用方法 find_map
    { // 开始代码块
        println!("cargo:rustc-link-search={base}/lib/darwin"); // 输出控制台信息
        println!("cargo:rustc-link-lib=clang_rt.osx"); // 输出控制台信息
    } // 结束代码块
} // 结束代码块
