param(
    [string]$Text = "小朋友，离电视远一点，保护眼睛哦。",
    [string]$VoiceName = "Microsoft Huihui",
    [string]$Output = "$env:TEMP\tv-guard-voice-test.wav" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
Add-Type -AssemblyName System.Speech # 执行脚本语句
$speech = New-Object System.Speech.Synthesis.SpeechSynthesizer # 变量赋值 $speech
try { $speech.SelectVoice($VoiceName) } catch {} # 异常捕获块
$speech.Rate = 0 # 变量赋值 $speech.Rate
$speech.Volume = 90 # 变量赋值 $speech.Volume
$speech.SetOutputToWaveFile($Output) # 执行脚本语句
$speech.Speak($Text) # 执行脚本语句
$speech.Dispose() # 执行脚本语句
Write-Host "已生成语音: $Output" # 输出提示信息
