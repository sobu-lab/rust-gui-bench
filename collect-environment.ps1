$ErrorActionPreference = "Continue"

$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$computer = Get-CimInstance Win32_ComputerSystem
$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
    [pscustomobject]@{
        name = $_.Name
        driver_version = $_.DriverVersion
        adapter_ram_bytes = $_.AdapterRAM
    }
})

$webView2Version = $null
$webView2Paths = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
)
foreach ($path in $webView2Paths) {
    if (Test-Path $path) {
        $webView2Version = (Get-ItemProperty $path).pv
        if ($webView2Version) { break }
    }
}

[pscustomobject]@{
    collected_at = (Get-Date).ToString("o")
    os_caption = $os.Caption
    os_version = $os.Version
    os_build = $os.BuildNumber
    cpu = $cpu.Name
    logical_processors = $computer.NumberOfLogicalProcessors
    total_memory_bytes = [int64]$computer.TotalPhysicalMemory
    gpus = $gpus
    webview2_version = $webView2Version
    powershell_version = $PSVersionTable.PSVersion.ToString()
} | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 environment-windows.json

Get-Content environment-windows.json
