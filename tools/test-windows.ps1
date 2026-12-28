# SPDX-License-Identifier: GPL-3.0-or-later
# Uses PetCursor.exe with the mouse, like a user would, and measures how much it needs.
# Only for CI: it moves the real pointer, and stops other copies of the program.
# usage: test-windows.ps1 <PetCursor.exe> <folder for pictures>
param([string]$Exe, [string]$Out)
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
New-Item -ItemType Directory -Force $Out, config | Out-Null
$Out = (Resolve-Path $Out).Path
$env:PETCURSOR_CONFIG = (Resolve-Path config).Path
$settings = "$env:PETCURSOR_CONFIG\settings.txt"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    delegate bool Each(IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w, uint m, IntPtr wp, IntPtr lp);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w, int id);
    public static List<IntPtr> Find(string cls, string title, bool visible) {
        var list = new List<IntPtr>();
        EnumWindows((w, l) => {
            var c = new StringBuilder(99); GetClassName(w, c, 99);
            var t = new StringBuilder(99); GetWindowText(w, t, 99);
            if (c.ToString() == cls && (string.IsNullOrEmpty(title) || t.ToString() == title) && IsWindowVisible(w) == visible) list.Add(w);
            return true;
        }, IntPtr.Zero);
        return list;
    }
    public static int[] Center(IntPtr w) { RECT r; GetWindowRect(w, out r); return new[] { (r.Left + r.Right) / 2, (r.Top + r.Bottom) / 2 }; }
}
'@
[Win]::SetCursorPos(500, 380) | Out-Null
$at = 500, 380
function Check($ok, $what) { if (-not $ok) { throw "failed: $what" }; "ok: $what" }
function Wait($what, $test) {
    for ($i = 0; $i -lt 50; $i++) { if (& $test) { "ok: $what"; return }; Start-Sleep -Milliseconds 100 }
    throw "failed: $what"
}
function Glide($x, $y, $ms) {
    $from = $script:at; $steps = [Math]::Max(1, [int]($ms / 15))
    for ($i = 1; $i -le $steps; $i++) {
        [Win]::SetCursorPos($from[0] + ($x - $from[0]) * $i / $steps, $from[1] + ($y - $from[1]) * $i / $steps) | Out-Null
        Start-Sleep -Milliseconds 15
    }
    $script:at = $x, $y
}
function Distance($w) { $c = [Win]::Center($w); [Math]::Sqrt([Math]::Pow($c[0] - $script:at[0], 2) + [Math]::Pow($c[1] - $script:at[1], 2)) }
function Button($down) { [Win]::mouse_event($(if ($down) { 2 } else { 4 }), 0, 0, 0, [UIntPtr]::Zero) }
function Screenshot($name) {
    $s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $s.Width, $s.Height
    [System.Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $image.Size)
    $image.Save("$Out\$name.png")
}

'== the settings window'
$env:PETCURSOR_SNAPSHOT = "$Out\pet"
$p = Start-Process $Exe -PassThru
if (-not $p.WaitForExit(30000)) { throw 'the rehearsal did not end' }
Check ($p.ExitCode -eq 0) 'the rehearsal'
$env:PETCURSOR_SNAPSHOT = $null
foreach ($i in 0, 1, 'settings') { Check (Test-Path "$Out\pet-$i.bmp") "a picture of $i" }

'== the pets'
Add-Content $settings "`n[pet]`nname = Husky`nspecies = dog`npattern = solid`nmain = #707886`nlight = #f6f8fa`nplace = bottom-right"
(Get-Content $settings) -replace '^place = left$', 'place = around' | Set-Content $settings
$p = Start-Process $Exe -PassThru
Wait 'three pets are on the screen' { [Win]::Find('PetCursor', $null, $true).Count -eq 3 }
Start-Sleep 5
Screenshot 'rest'
$near = { [Win]::Find('PetCursor', $null, $true) | Where-Object { (Distance $_) -lt 260 } }
Check (@(& $near).Count -eq 2) 'two of them are at the pointer'
# Before the pets are thrown: after that they sulk, and do not run
function Cpu { $p.Refresh(); if ($p.HasExited) { throw 'it crashed' }; $p.TotalProcessorTime.TotalSeconds }
function Circle { for ($i = 0; $i -lt 400; $i++) { [Win]::SetCursorPos(500 + 300 * [Math]::Cos($i / 40), 380 + 200 * [Math]::Sin($i / 40)) | Out-Null; Start-Sleep -Milliseconds 25 } }
Circle # every image is drawn once
$a = Cpu; Circle; $b = Cpu
Start-Sleep 20; $c = Cpu; Start-Sleep 10; $d = Cpu
'CPU while chasing for 10s: {0:N2}s; asleep for 10s: {1:N2}s; private memory: {2:N1} MB' -f ($b - $a), ($d - $c), ($p.PrivateMemorySize64 / 1MB)

[Win]::SetCursorPos(500, 380) | Out-Null
Start-Sleep 5
foreach ($pet in @(& $near)) {
    for ($i = 0; $i -lt 4; $i++) { $c = [Win]::Center($pet); Glide $c[0] $c[1] 400 }
    Check ((Distance $pet) -lt 12) 'the pointer is on a pet'
    Button $true
    Start-Sleep -Milliseconds 700
    Glide 600 300 600
    Start-Sleep -Milliseconds 100
    Check ((Distance $pet) -lt 60) 'it can be carried'
    Screenshot 'carry'
    Glide 680 290 90
    Button $false
    Start-Sleep -Milliseconds 1500
    Check ((Distance $pet) -gt 40) 'and thrown'
    Glide 450 380 300
    Start-Sleep 5
}

'== the color dialog'
$main = [Win]::Find('PetCursor', $null, $false) | Select-Object -First 1
[Win]::PostMessage($main, 0x8001, [IntPtr]1, [IntPtr]0x202) | Out-Null # a click on the tray icon
Wait 'the tray icon opens the settings' { [Win]::Find('PetCursorSettings', $null, $true).Count -eq 1 }
$window = [Win]::Find('PetCursorSettings', $null, $true)[0]
[Win]::PostMessage($window, 0x111, [IntPtr]105, [Win]::GetDlgItem($window, 105)) | Out-Null
Wait 'the button opens the dialog' { [Win]::Find('#32770', 'Color', $true).Count -eq 1 }
$dialog = [Win]::Find('#32770', 'Color', $true)[0]
Start-Sleep 1
Screenshot 'color'
function Click($x, $y) { Glide $x $y 300; Button $true; Start-Sleep -Milliseconds 80; Button $false; Start-Sleep -Milliseconds 400 }
$r = New-Object Win+RECT
[Win]::GetWindowRect($dialog, [ref]$r) | Out-Null
Click ($r.Left + 46) ($r.Top + 65) # the light yellow one
$ok = [Win]::Center([Win]::GetDlgItem($dialog, 1))
Click $ok[0] $ok[1]
Wait 'the color is saved' { (Get-Content $settings -Raw) -match 'main = #ffff80' }
[Win]::PostMessage($window, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
Check (-not $p.HasExited) 'it still runs'
Stop-Process $p
