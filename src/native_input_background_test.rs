use super::*;
use crate::{mapper::{Mapper,PadFrame},profile::{Action,Binding,BindMode,Layer},stream::Phase};
use std::{process::{Child,Command as Process},os::windows::process::CommandExt,ptr::null_mut,time::{Duration,Instant}};
use windows_sys::{core::w,Win32::{Foundation::HWND,UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*}}};

// Run explicitly on an interactive desktop. Input is sent only to a disposable foreground
// window in a separate process; the minimized owner does not paint or process any GUI hotkeys.
#[test]
#[ignore="opens a temporary Windows input target"]
fn minimized_direct_maps_for_transport_without_ui() {unsafe {
    struct Target(Child);
    impl Drop for Target {fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
    struct Owner(HWND);
    impl Drop for Owner {fn drop(&mut self){unsafe{DestroyWindow(self.0);}}}
    fn wait(label:&str,mut f:impl FnMut()->bool){
        let at=Instant::now();while !f(){
            unsafe {let mut m=MSG::default();while PeekMessageW(&mut m,null_mut(),0,0,PM_REMOVE)!=0 {TranslateMessage(&m);DispatchMessageW(&m);}}
            assert!(at.elapsed()<Duration::from_secs(6),"{label}");std::thread::sleep(Duration::from_millis(5));
        }
    }
    let owner=Owner(CreateWindowExW(0,w!("STATIC"),w!("X流柄"),WS_OVERLAPPEDWINDOW|WS_VISIBLE,
        40,40,140,90,null_mut(),null_mut(),null_mut(),std::ptr::null()));
    assert!(!owner.0.is_null());ShowWindow(owner.0,SW_MINIMIZE);
    assert_ne!(IsIconic(owner.0),0);
    let name=format!("XSP preview input test {}",std::process::id());
    let wide:Vec<u16>=name.encode_utf16().chain([0]).collect();
    let target=Target(Process::new("powershell.exe").args(["-NoProfile","-STA","-Command",
        &format!("Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text='{name}';$f.Add_Shown({{$f.Activate()}});[Windows.Forms.Application]::Run($f)")])
        .creation_flags(0x08000000).spawn().unwrap());
    wait("external test window",||!FindWindowW(std::ptr::null(),wide.as_ptr()).is_null());
    let h=FindWindowW(std::ptr::null(),wide.as_ptr());
    let mut pid=0;GetWindowThreadProcessId(h,&mut pid);assert_eq!(pid,target.0.id());
    wait("target visible",||IsWindowVisible(h)!=0);
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThreadId,AttachThreadInput};
        let fg=GetWindowThreadProcessId(GetForegroundWindow(),null_mut());
        let me=GetCurrentThreadId();
        let linked=fg!=0 && fg!=me && AttachThreadInput(me,fg,1)!=0;
        ShowWindow(h,SW_RESTORE);BringWindowToTop(h);SetForegroundWindow(h);
        if linked {AttachThreadInput(me,fg,0);}
    }
    if GetForegroundWindow()!=h {
        use windows_sys::Win32::Foundation::{RECT,POINT};
        SetWindowPos(h,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_SHOWWINDOW);
        let mut r=RECT::default();GetWindowRect(h,&mut r);
        let mut old=POINT::default();GetCursorPos(&mut old);
        let p=POINT{x:(r.left+r.right)/2,y:(r.top+r.bottom)/2};
        assert_eq!(GetAncestor(WindowFromPoint(p),GA_ROOT),h,"only click the test surface");
        SetCursorPos(p.x,p.y);
        mouse_event(MOUSEEVENTF_LEFTDOWN,0,0,0,0);mouse_event(MOUSEEVENTF_LEFTUP,0,0,0,0);
        SetCursorPos(old.x,old.y);
    }
    wait("target foreground",||GetForegroundWindow()==h);
    let send=|event:INPUT|{
        assert_eq!(GetForegroundWindow(),h,"do not send test input to other programs");
        assert_eq!(SendInput(1,&event,std::mem::size_of::<INPUT>() as i32),1);
    };
    let key=|scan,up|send(INPUT{r#type:INPUT_KEYBOARD,Anonymous:INPUT_0{ki:KEYBDINPUT{
        wScan:scan,dwFlags:KEYEVENTF_SCANCODE|if up{KEYEVENTF_KEYUP}else{0},..Default::default()}}});
    let side=|up|send(INPUT{r#type:INPUT_MOUSE,Anonymous:INPUT_0{mi:MOUSEINPUT{
        mouseData:1,dwFlags:if up{MOUSEEVENTF_XUP}else{MOUSEEVENTF_XDOWN},..Default::default()}}});
    let bind=|k:&str,action|Binding{input:k.into(),action,mode:BindMode::Hold,extra_actions:vec![],walk:None,switch_layer:None,label:String::new()};
    let mut p=crate::profile::builtin_profiles().remove(0);
    p.layer_shortcuts.clear();p.mouse.enabled=false;
    p.layers=vec![Layer{name:"Test".into(),bindings:vec![bind("W",Action::LeftStickUp),bind("Mouse3",Action::X)]}];
    let s=Shared::new(Mapper::new(p));s.set_mapping_enabled(false);s.set(Phase::Connected,"preview");
    let driver=NativeInput::start(s.clone(),Arc::new(||{})).unwrap();
    let frame=||s.prepare_frame().0; // pull exactly as the live transport does
    key(0x42,false);wait("F8 enables in background",||s.mapping_enabled());
    key(0x42,false);key(0x42,true);
    key(0x11,false);side(false);
    wait("background worker ticks W and mouse side button",||{let f=frame();f.ly == -1. && f.pressed(Action::X)});
    side(true);key(0x11,true);wait("release returns neutral",||frame()==PadFrame::default());
    key(0x42,false);key(0x42,true);wait("F8 suspends in background",||!s.mapping_enabled());
    key(0x11,false);key(0x11,true);assert_eq!(frame(),PadFrame::default());
    key(0x42,false);key(0x42,true);wait("F8 resumes",||s.mapping_enabled());
    drop(target);wait("leaving target suspends",||!s.mapping_enabled());
    assert_ne!(IsIconic(owner.0),0);drop(driver);
}}
