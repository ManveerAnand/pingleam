# Live shots only. Resolve the real pinned notification icon, never guess a taskbar offset.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$ae = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]
$bar = $ae::RootElement.FindFirst($scope::Children,
    [System.Windows.Automation.PropertyCondition]::new($ae::ClassNameProperty, 'Shell_TrayWnd'))
$items = $bar.FindAll($scope::Descendants,
    [System.Windows.Automation.PropertyCondition]::new($ae::NameProperty, 'PinGleam'))
foreach ($item in $items) {
    $r = $item.Current.BoundingRectangle
    if (!$item.Current.IsOffscreen -and $r.Width -gt 0 -and $r.Width -le 64 -and
        $r.Height -gt 0 -and $r.Left -gt $bar.Current.BoundingRectangle.Width * 0.65) {
        Write-Output ([int]($r.Left + $r.Width / 2))
        Write-Output ([int]($r.Top + $r.Height / 2))
        exit 0
    }
}
throw 'Pin the PinGleam icon outside the tray overflow before recording D2 or E1.'
