# VoltOpt Pure Rust Native — Windows UI Automation (UIA / AccessKit) Verification Script
# Launches voltopt-native.exe, inspects live UIA tree, clicks safe non-destructive navigation
# and theme/refresh controls via UIA InvokePattern, verifies zero crashes, and closes cleanly.

param(
    [string]$ExePath = (Join-Path $PSScriptRoot "..\target\release\voltopt-native.exe")
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $ExePath)) {
    Write-Error "Binary not found at $ExePath"
    exit 1
}

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$fileInfo = Get-Item $ExePath
Write-Host ("BINARY: {0} ({1:N2} MB)" -f $fileInfo.Name, ($fileInfo.Length / 1MB))

$proc = Start-Process -FilePath $ExePath -PassThru
$exitCode = 0

try {
    $deadline = (Get-Date).AddSeconds(12)
    $hwnd = [IntPtr]::Zero
    while ((Get-Date) -lt $deadline) {
        if ($proc.HasExited) {
            throw "VoltOpt exited prematurely with exit code $($proc.ExitCode)"
        }
        $proc.Refresh()
        if ($proc.MainWindowHandle -ne [IntPtr]::Zero -and -not [string]::IsNullOrWhiteSpace($proc.MainWindowTitle)) {
            $hwnd = $proc.MainWindowHandle
            break
        }
        Start-Sleep -Milliseconds 250
    }

    if ($hwnd -eq [IntPtr]::Zero) {
        throw "Timed out waiting for VoltOpt main window."
    }

    # Give initial hardware profile & AccessKit tree a moment to settle
    Start-Sleep -Milliseconds 1500
    $proc.Refresh()
    $ramMb = [math]::Round($proc.WorkingSet64 / 1MB, 1)
    Write-Host ("WINDOW: Title='{0}' PID={1} WorkingSet={2} MB" -f $proc.MainWindowTitle, $proc.Id, $ramMb)

    $root = [System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
    if ($null -eq $root) {
        throw "AutomationElement.FromHandle returned null."
    }

    $rect = $root.Current.BoundingRectangle
    Write-Host ("BOUNDS: {0}x{1} at ({2},{3})" -f [int]$rect.Width, [int]$rect.Height, [int]$rect.X, [int]$rect.Y)

    # Enumerate exposed UIA/AccessKit controls
    $all = $root.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition
    )
    $btnCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button
    )
    $buttons = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $btnCond)

    Write-Host ("UIA_TREE: TotalElements={0} Buttons={1}" -f $all.Count, $buttons.Count)
    $btnNames = @()
    foreach ($b in $buttons) {
        $n = $b.Current.Name
        if (-not [string]::IsNullOrWhiteSpace($n)) { $btnNames += $n }
    }
    Write-Host ("UIA_BUTTONS_SAMPLE: {0}" -f (($btnNames | Select-Object -First 25) -join " | "))

    # Helper to find and invoke a safe button by substring
    function Invoke-SafeButton([string]$Pattern) {
        $curButtons = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $btnCond)
        foreach ($b in $curButtons) {
            if ($b.Current.Name -like "*$Pattern*") {
                $patObj = $null
                if ($b.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$patObj)) {
                    ([System.Windows.Automation.InvokePattern]$patObj).Invoke()
                    Start-Sleep -Milliseconds 350
                    $proc.Refresh()
                    if ($proc.HasExited) { throw "App crashed after invoking '$($b.Current.Name)'" }
                    Write-Host ("UIA_INVOKE_PASS: '{0}'" -f $b.Current.Name)
                    return $true
                }
            }
        }
        Write-Host ("UIA_INVOKE_SKIP: No button matched '{0}'" -f $Pattern)
        return $false
    }

    # Test ALL 18 navigation views + Theme toggle + Refresh via real UIA InvokePattern
    $invoked = 0
    $targets = @(
        "Live Monitor", "System Audit", "Gaming Mode", "Benchmarks",
        "Laptop & PC Tweaks", "RAM Booster", "Startup Apps", "Junk Cleaner",
        "Processes", "CPU & GPU", "Network", "Storage",
        "Security", "Drivers", "Backup & Restore", "Windows Tools",
        "Settings", "Dashboard", "Light", "Dark", "Refresh"
    )
    foreach ($target in $targets) {
        if (Invoke-SafeButton $target) { $invoked++ }
    }

    $proc.Refresh()
    $ramAfterMb = [math]::Round($proc.WorkingSet64 / 1MB, 1)
    Write-Host ("UIA_SUMMARY: Invoked={0} Alive={1} WorkingSetAfter={2} MB" -f $invoked, (-not $proc.HasExited), $ramAfterMb)

    # Attempt clean window close
    $winPat = $null
    if ($root.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$winPat)) {
        ([System.Windows.Automation.WindowPattern]$winPat).Close()
        Start-Sleep -Milliseconds 500
    }
}
catch {
    Write-Error $_
    $exitCode = 1
}
finally {
    if (-not $proc.HasExited) {
        # Close-to-tray may keep the process hidden in tray; stop cleanly for test cleanup
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 250
    }
    Write-Host ("CLEANUP: ProcessExited={0}" -f $proc.HasExited)
}

exit $exitCode
