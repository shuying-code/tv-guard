param(
    [string]$Text = "小朋友，离电视远一点，保护眼睛哦。",
    [string]$VoiceName = "Microsoft Huihui",
    [string]$Output = "$env:TEMP\tv-guard-voice-test.wav"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Speech
$speech = New-Object System.Speech.Synthesis.SpeechSynthesizer
try { $speech.SelectVoice($VoiceName) } catch {}
$speech.Rate = 0
$speech.Volume = 90
$speech.SetOutputToWaveFile($Output)
$speech.Speak($Text)
$speech.Dispose()
Write-Host "已生成语音: $Output"
