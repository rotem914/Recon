# Runs one program in a window station of its own: a desktop that is never shown and a clipboard
# of its own, so nothing reaches the screen, the front, the mouse or the clipboard of the person
# at the computer. Its output goes to a file, and everything it started ends with it.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File host/checks/hidden.ps1 `
#     -Exe <recon-host.exe> -Line "--editor-check" -Out <file> -Done "report written to"
#
# What such a desktop does not have: a window in front, a visible window as Windows counts them,
# a picture of the screen, a tray and global shortcuts. The checks about those fail or say NOT
# RUN here and pass only on a screen someone looks at; compare a run with one of the code before.
param(
  [Parameter(Mandatory = $true)][string]$Exe,
  [string]$Line = '',
  [Parameter(Mandatory = $true)][string]$Out,
  # The time limit; the program is ended at it, with 124.
  [int]$Seconds = 300,
  # The web view's profile, so it shares none with a Recon that is open.
  [string]$Profile = '',
  # Stands in for the user's own application data folders, Local and Roaming in it.
  [string]$Data = '',
  # Arguments for the web view's browser.
  [string]$Browser = '',
  # A line of its output that says it is done, for a run that does not end by itself here.
  [string]$Done = '',
  # A file whose appearing ends it at once, as a crash would.
  [string]$Stop = ''
)
$ErrorActionPreference = 'Stop'
if ($Profile) { New-Item -ItemType Directory -Force $Profile | Out-Null; $env:WEBVIEW2_USER_DATA_FOLDER = $Profile }
if ($Data) {
  New-Item -ItemType Directory -Force "$Data\Local", "$Data\Roaming" | Out-Null
  $env:LOCALAPPDATA = "$Data\Local"; $env:APPDATA = "$Data\Roaming"
}
if ($Browser) { $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $Browser }
Remove-Item Env:RECON_PRODUCT_EXTENSIONS -ErrorAction SilentlyContinue
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Text; using System.Runtime.InteropServices;
public static class Hidden {
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct SI { public int cb; public string r1; public string desk; public string title; public int x,y,xs,ys,xc,yc,fill,flags; public short show, r2; public IntPtr r3,i,o,e; }
  [StructLayout(LayoutKind.Sequential)] struct PI { public IntPtr p, t; public int pid, tid; }
  [StructLayout(LayoutKind.Sequential)] struct BASIC { public long a, b; public uint flags; public UIntPtr c, d; public uint e; public UIntPtr f; public uint g, h; }
  [StructLayout(LayoutKind.Sequential)] struct EXT { public BASIC basic; public ulong i1, i2, i3, i4, i5, i6; public UIntPtr j, k, l, m; }
  [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateWindowStation(string n, int f, uint a, IntPtr s);
  [DllImport("user32.dll", SetLastError=true)] static extern bool SetProcessWindowStation(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateDesktop(string n, IntPtr a, IntPtr b, int f, uint acc, IntPtr s);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool GetUserObjectInformation(IntPtr h, int i, StringBuilder s, int n, out int need);
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool CreateProcess(string a, StringBuilder c, IntPtr x, IntPtr y, bool inh, uint f, IntPtr env, string dir, ref SI s, out PI p);
  [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess(IntPtr h, out uint code);
  [DllImport("kernel32.dll")] static extern uint ResumeThread(IntPtr h);
  [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr CreateJobObject(IntPtr a, string n);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetInformationJobObject(IntPtr j, int c, ref EXT i, int n);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool AssignProcessToJobObject(IntPtr j, IntPtr p);
  [DllImport("kernel32.dll")] static extern bool TerminateJobObject(IntPtr j, uint c);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetHandleInformation(IntPtr h, uint m, uint f);
  public static string Where = "";
  static bool Says(string file, string what) {
    using (var r = new StreamReader(new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))) return r.ReadToEnd().Contains(what);
  }
  public static int Run(string exe, string line, string output, int seconds, string done, string stop) {
    var station = CreateWindowStation(null, 0, 0x37F, IntPtr.Zero);
    if (station == IntPtr.Zero) throw new Exception("no window station " + Marshal.GetLastWin32Error());
    if (!SetProcessWindowStation(station)) throw new Exception("not moved to it " + Marshal.GetLastWin32Error());
    var name = new StringBuilder(200); int need; GetUserObjectInformation(station, 2, name, 400, out need);
    if (name.ToString().ToLowerInvariant() == "winsta0") throw new Exception("refused: that is the person's own window station");
    var desk = "ReconChecks" + System.Diagnostics.Process.GetCurrentProcess().Id;
    if (CreateDesktop(desk, IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero) == IntPtr.Zero) throw new Exception("no desktop " + Marshal.GetLastWin32Error());
    Where = name + "\\" + desk;
    using (var log = new FileStream(output, FileMode.Create, FileAccess.Write, FileShare.ReadWrite)) {
      var h = log.SafeFileHandle.DangerousGetHandle(); SetHandleInformation(h, 1, 1);
      var s = new SI(); s.cb = Marshal.SizeOf(s); s.desk = Where; s.flags = 0x100; s.o = h; s.e = h; PI p;
      var job = CreateJobObject(IntPtr.Zero, null);
      var info = new EXT(); info.basic.flags = 0x2000; SetInformationJobObject(job, 9, ref info, Marshal.SizeOf(info));
      // Suspended until it is in the job, so everything it starts is in it too; no console window.
      if (!CreateProcess(exe, new StringBuilder("\"" + exe + "\" " + line), IntPtr.Zero, IntPtr.Zero, true, 0x08000004, IntPtr.Zero, Path.GetDirectoryName(exe), ref s, out p)) throw new Exception("not started " + Marshal.GetLastWin32Error());
      if (!AssignProcessToJobObject(job, p.p)) throw new Exception("not in the job " + Marshal.GetLastWin32Error());
      ResumeThread(p.t);
      var until = DateTime.UtcNow.AddSeconds(seconds);
      while (WaitForSingleObject(p.p, 50) != 0) {
        if (stop != "" && File.Exists(stop)) { TerminateJobObject(job, 0); return 0; }
        if (DateTime.UtcNow > until) { TerminateJobObject(job, 124); return 124; }
        if (done == "" || !Says(output, done)) continue;
        if (WaitForSingleObject(p.p, 2000) != 0) { TerminateJobObject(job, 0); return 0; }
      }
      uint code; GetExitCodeProcess(p.p, out code); TerminateJobObject(job, 0); return (int)code;
    }
  }
}
'@
$code = [Hidden]::Run((Resolve-Path $Exe).Path, $Line, $Out, $Seconds, $Done, $Stop)
Write-Output "ran on $([Hidden]::Where), exit $code"
exit $code
