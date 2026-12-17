# Restart the dev daemon in a single console window.
# Closes the previous daemon window (and the daemon) before opening a new one,
# so repeated restarts never pile up windows.

$marker = 'cargo run -p goxlr-daemon'

# Stop the daemon itself
Get-Process goxlr-daemon -ErrorAction SilentlyContinue | Stop-Process -Force -Confirm:$false

# Close every console window that was started to run it
Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" |
    Where-Object { $_.CommandLine -like "*$marker*" -and $_.ProcessId -ne $PID } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -Confirm:$false -ErrorAction SilentlyContinue }

# Open one fresh window
$command = "`$host.UI.RawUI.WindowTitle = 'Above GoXLR daemon'; cd '$PSScriptRoot'; $marker -- --http-enable-cors"
Start-Process powershell -ArgumentList '-NoExit', '-Command', $command
Write-Output "Daemon restarting in a single window."
