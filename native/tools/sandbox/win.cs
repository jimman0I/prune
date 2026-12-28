using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class W {
  delegate bool P(IntPtr h, IntPtr l);
  [DllImport("user32")] static extern bool EnumWindows(P p, IntPtr l);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr h, P p, IntPtr l);
  [DllImport("user32")] static extern int GetWindowThreadProcessId(IntPtr h, out int pid);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, int m, IntPtr w, string l);
  [DllImport("user32")] static extern bool PostMessage(IntPtr h, int m, IntPtr w, IntPtr l);
  static string C(IntPtr h){ var s=new StringBuilder(256); GetClassName(h,s,256); return s.ToString(); }
  public static string Title(IntPtr h){ var s=new StringBuilder(512); GetWindowText(h,s,512); return s.ToString(); }
  public static IntPtr Top(int pid, bool dialog){ IntPtr r=IntPtr.Zero; EnumWindows((h,l)=>{ int q; GetWindowThreadProcessId(h,out q); if(q==pid && IsWindowVisible(h) && (C(h)=="#32770")==dialog && (dialog || Title(h).Length>0)){ r=h; return false; } return true; },IntPtr.Zero); return r; }
  static IntPtr Child(IntPtr d, string cls, params int[] ids){ IntPtr r=IntPtr.Zero; EnumChildWindows(d,(h,l)=>{ if(C(h)==cls && Array.IndexOf(ids,GetDlgCtrlID(h))>=0){ r=h; return false; } return true; },IntPtr.Zero); return r; }
  public static string Fill(IntPtr d, string path){ var e=Child(d,"Edit",1152,1148,1001); if(e==IntPtr.Zero) return "no box"; SendMessage(e,0x000C,IntPtr.Zero,path); System.Threading.Thread.Sleep(400); var b=Child(d,"Button",1); if(b==IntPtr.Zero) return "no button"; PostMessage(b,0x00F5,IntPtr.Zero,IntPtr.Zero); return "ok"; }
  // Presses the default button (OK, Next, Install, Finish) of an installer's own window.
  public static string Default(string title){ string did=""; EnumWindows((h,l)=>{ if(IsWindowVisible(h) && C(h)=="#32770" && Title(h).IndexOf(title,StringComparison.OrdinalIgnoreCase)>=0){ var b=Child(h,"Button",1); if(b!=IntPtr.Zero && IsWindowEnabled(b) && IsWindowVisible(b)){ did=Title(b); PostMessage(b,0x00F5,IntPtr.Zero,IntPtr.Zero); return false; } } return true; },IntPtr.Zero); return did; }
  [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr h);
}
