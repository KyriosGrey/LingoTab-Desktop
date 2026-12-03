# Помощник для проверки интерфейса LingoTab Desktop без мыши пользователя.
# Нажатия отправляются сообщениями прямо окну программы; курсор не двигается.
# Использование:  . uitest.ps1   затем  Start-App [слово],  ClickAt x y,  Shot имя.png,  Stop-App
# Координаты ClickAt — в пикселях скриншота окна (как их видно на снимке Shot).
Add-Type -AssemblyName System.Drawing
if (-not ("LtUi" -as [type])) {
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public class LtUi {
  public delegate bool P(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, P p, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Rt,B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  public static IntPtr FindMain(uint target) { IntPtr res = IntPtr.Zero;
    EnumWindows((h,l)=>{ uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid==target && IsWindowVisible(h)) { var s=new StringBuilder(200); GetWindowText(h,s,200); R rc; GetWindowRect(h, out rc); if (s.ToString()=="LingoTab" && rc.Rt-rc.L > 500) { res=h; return false; } }
      return true; }, IntPtr.Zero); return res; }
  public static IntPtr FindRender(IntPtr parent) { IntPtr res = IntPtr.Zero;
    EnumChildWindows(parent, (h,l)=>{ var s=new StringBuilder(200); GetClassName(h,s,200); if (s.ToString()=="Chrome_RenderWidgetHostHWND") { res=h; return false; } return true; }, IntPtr.Zero); return res; }
  public static void Click(IntPtr h, int x, int y) { IntPtr lp = (IntPtr)((y << 16) | (x & 0xFFFF));
    PostMessage(h, 0x0200, IntPtr.Zero, lp); PostMessage(h, 0x0201, (IntPtr)1, lp); PostMessage(h, 0x0202, IntPtr.Zero, lp); }
  public static int[] Rect(IntPtr h) { R r; GetWindowRect(h, out r); return new int[] { r.L, r.T, r.Rt, r.B }; }
}
"@
}
[LtUi]::SetProcessDPIAware() | Out-Null
$script:LtSp = Split-Path -Parent $MyInvocation.MyCommand.Path
$script:LtDir = "E:\Claude\My projects\LingoTab-Desktop\src-tauri\target\debug"
$script:LtExe = "$LtDir\lingotab-desktop.exe"
$script:LtData = "$LtDir\data"

function Start-App([string]$word = "harvest") {
  Get-Process lingotab-desktop -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
  $script:LtProc = Start-Process $LtExe -PassThru; Start-Sleep -Seconds 8
  Start-Process $LtExe -ArgumentList $word; Start-Sleep -Seconds 5
  $script:LtMain = [LtUi]::FindMain([uint32]$LtProc.Id); $script:LtRender = [LtUi]::FindRender($LtMain)
  "main window found: " + ($LtMain -ne [IntPtr]::Zero)
}
function ClickAt([int]$sx, [int]$sy) { [LtUi]::Click($LtRender, $sx-8, $sy-31); Start-Sleep -Milliseconds 1200 }
# Снимок берётся у самого окна (PrintWindow), а не с экрана: в кадр попадает только программа,
# даже если поверх неё открыто другое окно.
function Shot([string]$file) { $r = [LtUi]::Rect($LtMain); $w=$r[2]-$r[0]; $h=$r[3]-$r[1]; $bmp = New-Object System.Drawing.Bitmap $w,$h; $g=[System.Drawing.Graphics]::FromImage($bmp); $hdc=$g.GetHdc(); $ok=[LtUi]::PrintWindow($LtMain, $hdc, 2); $g.ReleaseHdc($hdc); $bmp.Save("$LtSp\$file"); $g.Dispose(); $bmp.Dispose(); "captured $file (window content: $ok)" }
function Stop-App { Stop-Process -Id $LtProc.Id -Force; Start-Sleep 1 }
