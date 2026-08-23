# iplayer test script
param([string]$TestVideo = "D:\DevProjects\05_iplayer\release\test.mp4")

$ErrorActionPreference = "Continue"
$results = @()
$startTime = Get-Date

function Log-Test {
    param([string]$Id, [string]$Name, [string]$Status, [string]$Info = "")
    $script:results += @{Id=$Id; Name=$Name; Status=$Status; Info=$Info}
    $icon = if ($Status -eq "PASS") {"[PASS]"} else {"[FAIL]"}
    $color = if ($Status -eq "PASS") {"Green"} else {"Red"}
    Write-Host "$icon $Id - $Name $Info" -ForegroundColor $color
}

Write-Host "========================================"
Write-Host "iplayer Automated Test" -ForegroundColor Cyan
Write-Host "========================================"

# Test 1: Process check
Write-Host "`n--- Environment Tests ---" -ForegroundColor Yellow
$proc = Get-Process -Name "iplayer" -ErrorAction SilentlyContinue
if ($proc) {
    Log-Test "T-ENV-01" "App Running" "PASS" "PID: $($proc.Id)"
    $memMB = [math]::Round($proc.WorkingSet64 / 1MB, 2)
    Log-Test "T-ENV-02" "Memory Usage" "PASS" "${memMB}MB"
} else {
    Log-Test "T-ENV-01" "App Running" "FAIL" "Process not found"
}

# Test 2: Window check
Write-Host "`n--- Window Tests ---" -ForegroundColor Yellow
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class Win32 {
    [DllImport("user32.dll")]
    public static extern IntPtr FindWindow(string cls, string title);
    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hWnd);
}
"@

$wnd = [Win32]::FindWindow($null, "iplayer")
if ($wnd -ne [IntPtr]::Zero) {
    Log-Test "T-WIN-01" "Window Found" "PASS" "Handle: $wnd"
    $vis = [Win32]::IsWindowVisible($wnd)
    Log-Test "T-WIN-02" "Window Visible" $(if($vis){"PASS"}else{"FAIL"}) ""
} else {
    Log-Test "T-WIN-01" "Window Found" "FAIL" "No window"
}

# Test 3: Module check
Write-Host "`n--- MPV Integration ---" -ForegroundColor Yellow
if ($proc) {
    $mpvMod = $proc.Modules | Where-Object { $_.ModuleName -like "*mpv*" }
    if ($mpvMod) {
        Log-Test "T-MPV-01" "libmpv Loaded" "PASS" $mpvMod.ModuleName
    } else {
        Log-Test "T-MPV-01" "libmpv Loaded" "FAIL" "Not found"
    }
}

# Test 4: File check
Write-Host "`n--- File Tests ---" -ForegroundColor Yellow
if (Test-Path $TestVideo) {
    $size = [math]::Round((Get-Item $TestVideo).Length / 1MB, 2)
    Log-Test "T-FILE-01" "Test Video" "PASS" "${size}MB"
} else {
    Log-Test "T-FILE-01" "Test Video" "FAIL" "Not found"
}

# Test 5: Resource check
Write-Host "`n--- Resource Tests ---" -ForegroundColor Yellow
if ($proc) {
    Log-Test "T-RES-01" "Handles" "PASS" "$($proc.HandleCount)"
    Log-Test "T-RES-02" "Threads" "PASS" "$($proc.Threads.Count)"
}

# Summary
Write-Host "`n========================================"
Write-Host "Test Summary" -ForegroundColor Cyan
Write-Host "========================================"
$passed = ($results | Where-Object { $_.Status -eq "PASS" }).Count
$failed = ($results | Where-Object { $_.Status -eq "FAIL" }).Count
$total = $results.Count
Write-Host "Total: $total | Pass: $passed | Fail: $failed"
Write-Host "Pass Rate: $([math]::Round(($passed/$total)*100,1))%"
Write-Host "========================================"
