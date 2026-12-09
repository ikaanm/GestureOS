using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

internal static class GestureOSHotkey
{
    private const int KeyboardLowLevel = 13;
    private const uint KeyDown = 0x0100, KeyUp = 0x0101, SysKeyDown = 0x0104, SysKeyUp = 0x0105;
    private const int F23 = 0x86, C = 0x43, LeftWin = 0x5B, RightWin = 0x5C;
    private const int LeftShift = 0xA0, RightShift = 0xA1, LeftAlt = 0xA4, RightAlt = 0xA5;
    private const uint AltDownFlag = 0x20, InjectedFlag = 0x10;
    private static readonly HookCallback Callback = HandleKey;
    private static IntPtr hook;
    private static string appPath;
    private static bool useWinC;
    private static int capturedKey, launchPending;

    private static int Main(string[] args)
    {
        bool checkOnly = Array.IndexOf(args, "--check") >= 0;
        try
        {
            if (args.Length == 0 || !File.Exists(args[0]))
                throw new FileNotFoundException("Pass the path to the built gestureos.exe.");
            appPath = Path.GetFullPath(args[0]);
            useWinC = Array.IndexOf(args, "--win-c") >= 0;

            using (var mutex = new Mutex(false, @"Local\GestureOS.CopilotHotkey"))
            {
                try { if (!mutex.WaitOne(0)) return checkOnly ? 2 : 0; }
                catch (AbandonedMutexException) { }
                try
                {
                    hook = SetWindowsHookEx(KeyboardLowLevel, Callback, GetModuleHandle(null), 0);
                    if (hook == IntPtr.Zero)
                        throw new Win32Exception(Marshal.GetLastWin32Error(), "Could not install the Copilot keyboard hook.");
                    try
                    {
                        if (checkOnly) return 0;
                        Message message;
                        int result;
                        while ((result = GetMessage(out message, IntPtr.Zero, 0, 0)) > 0) { }
                        if (result == -1) throw new Win32Exception(Marshal.GetLastWin32Error());
                        return 0;
                    }
                    finally { UnhookWindowsHookEx(hook); hook = IntPtr.Zero; }
                }
                finally { mutex.ReleaseMutex(); }
            }
        }
        catch (Exception error)
        {
            if (!checkOnly) ShowError(error.Message);
            return 1;
        }
    }

    private static bool Down(int key) { return GetAsyncKeyState(key) < 0; }

    // Intercept only the configured Copilot chord, not ordinary typing or other shortcuts.
    // Keep the hook callback short; launching on a worker avoids blocking the keyboard.
    private static IntPtr HandleKey(int code, IntPtr wParam, IntPtr lParam)
    {
        if (code < 0) return CallNextHookEx(hook, code, wParam, lParam);
        var data = (KeyboardData)Marshal.PtrToStructure(lParam, typeof(KeyboardData));
        uint message = unchecked((uint)wParam.ToInt64());
        bool down = message == KeyDown || message == SysKeyDown;
        bool up = message == KeyUp || message == SysKeyUp;
        int key = (int)data.VirtualKey;
        if ((data.Flags & InjectedFlag) == 0)
        {
            if (capturedKey == key)
            {
                if (up) capturedKey = 0;
                if (down || up) return new IntPtr(1);
            }
            bool alt = (data.Flags & AltDownFlag) != 0 || Down(LeftAlt) || Down(RightAlt);
            bool win = Down(LeftWin) || Down(RightWin);
            bool shift = Down(LeftShift) || Down(RightShift);
            if (down && alt && win && ((!useWinC && key == F23 && shift) || (useWinC && key == C)))
            {
                capturedKey = key;
                if (Interlocked.CompareExchange(ref launchPending, 1, 0) == 0)
                    ThreadPool.QueueUserWorkItem(delegate(object unused)
                    {
                        try
                        {
                            // The app's single-instance plugin restores an existing window.
                            using (Process.Start(new ProcessStartInfo(appPath) {
                                WorkingDirectory = Path.GetDirectoryName(appPath),
                                UseShellExecute = false
                            })) { }
                        }
                        catch (Exception error) { ShowError(error.Message); }
                        finally { Interlocked.Exchange(ref launchPending, 0); }
                    });
                return new IntPtr(1);
            }
        }
        return CallNextHookEx(hook, code, wParam, lParam);
    }

    private static void ShowError(string message) { MessageBox(IntPtr.Zero, message, "GestureOS Hotkey", 0x10); }

    [StructLayout(LayoutKind.Sequential)]
    private struct KeyboardData
    {
        public uint VirtualKey, ScanCode, Flags, Time;
        public UIntPtr ExtraInfo;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct Message
    {
        public IntPtr Window;
        public uint Id;
        public UIntPtr WParam;
        public IntPtr LParam;
        public uint Time;
        public int X, Y;
        public uint PrivateData;
    }
    private delegate IntPtr HookCallback(int code, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr SetWindowsHookEx(int id, HookCallback callback, IntPtr module, uint thread);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool UnhookWindowsHookEx(IntPtr handle);
    [DllImport("user32.dll")]
    private static extern IntPtr CallNextHookEx(IntPtr handle, int code, IntPtr wParam, IntPtr lParam);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string name);
    [DllImport("user32.dll")]
    private static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern int GetMessage(out Message message, IntPtr window, uint min, uint max);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int MessageBox(IntPtr owner, string text, string caption, uint type);
}
