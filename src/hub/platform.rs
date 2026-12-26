//! Desktop-specific preference adapters and a portable shortcut bar.
use super::*;
use std::sync::OnceLock;

fn field<'a>(os:&'a str,key:&str)->Option<&'a str>{
    os.lines().filter_map(|l|l.split_once('=')).find(|(k,_)|*k==key)
        .map(|(_,v)|v.trim().trim_matches(['"', '\'']))
}
pub fn os()->&'static str{
    static OS:OnceLock<String>=OnceLock::new();
    OS.get_or_init(||fs::read_to_string("/etc/os-release").or_else(|_|fs::read_to_string("/usr/lib/os-release")).unwrap_or_default())
}
pub fn distro()->&'static str{field(os(),"NAME").unwrap_or("Linux")}
pub fn package(exe:&str,release:&str)->String{
    let id=field(release,"ID").unwrap_or("");
    let like=field(release,"ID_LIKE").unwrap_or("");
    let family=|s|id==s || like.split_whitespace().any(|x|x==s);
    match exe{
        "xfce4-settings-manager"=>"xfce4-settings",
        "xfconf-query"=>"xfconf",
        "systemsettings5"=>"systemsettings",
        "gnome-extensions" if family("debian")=>"gnome-shell",
        "gnome-extensions" if family("fedora")=>"gnome-extensions-app",
        "thunar" if family("fedora")=>"Thunar",
        "cinnamon-settings"=>"cinnamon",
        "plasma-apply-colorscheme"=>"plasma-workspace",
        "pcmanfm-qt"=>"pcmanfm-qt",
        other=>other,
    }.into()
}

pub fn detect(session:&str)->&'static str{
    let session=session.to_lowercase();
    for (key,label) in [("cinnamon","Cinnamon"),("kde","Plasma"),("plasma","Plasma"),("xfce","Xfce"),("mate","MATE"),("lxqt","LXQt"),("cosmic","COSMIC"),("sway","Sway"),("hyprland","Hyprland"),("unity","Unity"),("gnome","GNOME")] {
        if session.contains(key){return label}
    }
    "Linux"
}

pub fn desktop()->String{
    for var in ["XDG_CURRENT_DESKTOP","XDG_SESSION_DESKTOP","DESKTOP_SESSION"]{
        if let Ok(s)=env::var(var){
            if s.trim().is_empty(){continue}
            let de=detect(&s);
            if de!="Linux"{return de.into()}
            if var=="XDG_CURRENT_DESKTOP"{return "Linux".into()}
        }
    }
    for (var,de) in [("KDE_FULL_SESSION","Plasma"),("SWAYSOCK","Sway"),("HYPRLAND_INSTANCE_SIGNATURE","Hyprland")]{
        if env::var_os(var).is_some(){return de.into()}
    }
    "Linux".into()
}

pub fn first<'a>(names:&[&'a str])->Option<&'a str>{names.iter().copied().find(|n|binary(n))}
pub fn file_manager(de:&str)->Option<&'static str>{
    let native=match de{"Plasma"=>"dolphin","Cinnamon"=>"nemo","MATE"=>"caja","Xfce"=>"thunar","LXQt"=>"pcmanfm-qt","COSMIC"=>"cosmic-files",_=>"nautilus"};
    first(&[native,"nautilus","dolphin","nemo","caja","thunar","pcmanfm-qt","pcmanfm","cosmic-files"])
}
pub fn control(de:&str)->Option<&'static str>{
    match de{
        "Plasma"=>first(&["systemsettings","systemsettings5"]),
        "Xfce"=>first(&["xfce4-settings-manager"]),
        "Cinnamon"=>first(&["cinnamon-settings"]),
        "LXQt"=>first(&["lxqt-config"]),
        "MATE"=>first(&["mate-control-center"]),
        "COSMIC"=>first(&["cosmic-settings"]),
        "GNOME"=>first(&["gnome-control-center"]),
        _=>first(&["nwg-look","lxappearance","qt6ct","qt5ct"])
    }
}
pub fn tools(de:&str)->Vec<Tool>{
    use Tool::Package;
    let mut out=Vec::new();
    if control(de).is_none(){
        match de {
            "Xfce"=>out.push(Package("Xfce settings","xfce4-settings-manager")),
            "MATE"=>out.push(Package("MATE Control Center","mate-control-center")),
            "Plasma"=>out.push(Package("Plasma System Settings","systemsettings")),
            "LXQt"=>out.push(Package("LXQt configuration","lxqt-config")),
            "GNOME"=>out.push(Package("GNOME Settings","gnome-control-center")),
            _=>{}
        }
    }
    if de=="Xfce" && !binary("xfconf-query"){out.push(Package("Xfce preferences","xfconf-query"))}
    if control(de).is_none() && first(&["pavucontrol","pavucontrol-qt","pwvucontrol","kmix","wpctl","pactl"]).is_none(){
        out.push(Package("Volume mixer","pavucontrol"))
    }
    out
}

const LOCAL:&str="roopantar.local";
const XF:&str="roopantar.xfce";
const KDE:&str="roopantar.plasma";
fn config_file(key:&str)->PathBuf{
    env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p|p.is_absolute())
        .unwrap_or_else(||home().join(".config")).join("roopantar").join(key)
}
fn local(key:&str,change:Option<&str>)->Option<(String,bool)>{
    let choices:&[&str]=match key{"bar-size"=>&["43","32","52"],"bar-title"=>&["true","false"],"palette"=>&["midnight","lagoon","ember"],"spacing"=>&["relaxed","compact"],_=>return None};
    let file=config_file(key);
    if !file.is_absolute() || file.parent()?.is_symlink(){return None}
    if let Ok(meta)=fs::symlink_metadata(&file){
        if !meta.is_file() || meta.len()>64{return None}
    }
    // Read a previous installation's preferences only until this key is set here.
    let previous=file.parent()?.parent()?.join("winrust").join(key);
    let source=if file.try_exists().ok()? {&file}
        else if !previous.parent()?.is_symlink() && previous.symlink_metadata().is_ok_and(|m|m.is_file() && m.len()<=64){&previous}
        else{&file};
    let old=match fs::read_to_string(source){
        Ok(v) if choices.contains(&v.trim())=>v.trim().to_string(),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>choices[0].into(),
        _=>return None,
    };
    if let Some(value)=change{
        if !choices.contains(&value){return None}
        fs::create_dir_all(file.parent()?).ok()?;
        let tmp=file.with_extension(format!("tmp-{}",std::process::id()));
        use std::io::Write;
        let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).ok()?;
        if out.write_all(value.as_bytes()).and_then(|_|fs::rename(&tmp,&file)).is_err(){
            let _=fs::remove_file(tmp);return None
        }
    }
    Some((old,true))
}
fn call(exe:&str,args:&[&str])->Option<String>{
    if !binary(exe){return None}
    let mut child=Command::new(exe).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let start=std::time::Instant::now();
    while child.try_wait().ok()?.is_none(){
        if start.elapsed()>std::time::Duration::from_millis(1200){
            let _=child.kill();let _=child.wait();return None
        }
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    let out=child.wait_with_output().ok()?;
    out.status.success().then(||String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
pub fn access(schema:&str,key:&str,change:Option<&str>)->Option<(String,bool)>{
    match schema{
        LOCAL=>local(key,change),
        XF=>{
            let (channel,path)=match key{
                "theme"=>("xsettings","/Net/ThemeName"),
                "cursor"=>("xsettings","/Gtk/CursorThemeSize"),
                "animations"=>("xsettings","/Gtk/EnableAnimations"),
                "focus"=>("xfwm4","/general/click_to_focus"),
                "single"=>("thunar","/misc-single-click"),
                _=>return None,
            };
            let v=call("xfconf-query",&["-c",channel,"-p",path])?;
            if v.is_empty() || v.contains('\n'){return None}
            if let Some(value)=change{
                call("xfconf-query",&["-c",channel,"-p",path,"-s",value])?;
                if call("xfconf-query",&["-c",channel,"-p",path])?!=value{return None}
            }
            Some((v,true))
        }
        KDE if key=="colors"=>{
            let reader=first(&["kreadconfig6","kreadconfig5"])?;
            let name=call(reader,&["--file","kdeglobals","--group","General","--key","ColorScheme"])?;
            if name.is_empty()||!binary("plasma-apply-colorscheme")||name.starts_with('-'){return None}
            if let Some(value)=change{
                if value.starts_with('-'){return None}
                call("plasma-apply-colorscheme",&[value])?;
            }
            Some((name,true))
        }
        _=>None
    }
}
pub unsafe fn decorate(window:W){
    extern "C" {
        fn gtk_settings_get_default()->W;
        fn g_object_get(obj:W,first:*const c_char,...);
    }
    let mut enabled=0i32;
    g_object_get(gtk_settings_get_default(),c("gtk-enable-animations").as_ptr(),&mut enabled as *mut i32,std::ptr::null::<c_char>());
    if enabled!=0 {gtk_widget_add_css_class(window,c("motion").as_ptr())}
    else{gtk_widget_remove_css_class(window,c("motion").as_ptr())}
    for (key,classes) in [("palette",&["midnight","lagoon","ember"][..]),("spacing",&["relaxed","compact"][..])]{
        let current=local(key,None).map(|v|v.0).unwrap_or_default();
        for class in classes{
            if *class==current{gtk_widget_add_css_class(window,c(class).as_ptr())}
            else{gtk_widget_remove_css_class(window,c(class).as_ptr())}
        }
    }
}
pub fn style_controls(p:&mut Page){
    p.setting(LOCAL,"palette","Accent color","Roopantar windows only",&[("midnight","Copper"),("lagoon","Teal"),("ember","Violet")]);
    p.setting(LOCAL,"spacing","Row spacing","Roopantar settings",&[("relaxed","Relaxed"),("compact","Compact")]);
}
pub fn mapping(de:&str)->Vec<(&'static str,&'static str,String)>{
    let mut entries=vec![(LOCAL,"palette","midnight".into()),(LOCAL,"spacing","relaxed".into()),(LOCAL,"bar-size","43".into()),(LOCAL,"bar-title","true".into())];
    match de{
        "Cinnamon"|"MATE"=>{
            let (ui,files)=if de=="MATE"{("org.mate.interface","org.mate.caja.preferences")}else{("org.cinnamon.desktop.interface","org.nemo.preferences")};
            entries.extend([(ui,"enable-animations","true".into()),(files,"click-policy","'double'".into()),(files,"default-folder-viewer","'icon-view'".into())]);
        }
        "Xfce"=>{
            entries.extend([(XF,"cursor","24".into()),(XF,"animations","true".into()),(XF,"focus","true".into()),(XF,"single","false".into())]);
        }
        "Plasma"=>entries.push((KDE,"colors","BreezeDark".into())),
        _=>{}
    }
    entries
}
#[cfg(test)]
fn apply(de:&str,history:&mut Vec<Vec<setup::Change>>)->String{
    let (changes,_)=setup::plan(de,false);
    let (report,groups)=execute(Job::Apply(changes),de);
    history.extend(groups);
    report
}

pub fn add_controls(p:&mut Page,de:&str,i:usize){
    if i==0{p.section("Built-in appearance");style_controls(p)}
    if i==5{sound(p)}
    if i==1{
        p.section("Roopantar shortcut bar");
        p.setting(LOCAL,"bar-size","Icon size","Applies the next time the bar opens",&[("32","32"),("43","43"),("52","52")]);
        p.setting(LOCAL,"bar-title","Shortcut labels","",ON);
        internal(p,"Open shortcut bar","A lightweight window with local shortcuts","--bar");
    }

    if i==0 && de=="Plasma"{p.setting(KDE,"colors","Plasma colors","Breeze color schemes",&[("BreezeLight","Light"),("BreezeDark","Dark")])}
    if de=="Xfce"{
        match i{
            0=>{
                p.setting(XF,"cursor","Pointer size","Pixels",&[("24","24"),("32","32"),("48","48")]);
                p.setting(XF,"animations","Animations","",ON)
            }
            2=>p.setting(XF,"single","Single click","Thunar",ON),
            3=>p.setting(XF,"focus","Click to focus","Xfwm",ON),
            _=>{}
        }
    }
    if matches!(de,"Cinnamon"|"MATE"){
        let (ui,files)=if de=="MATE"{("org.mate.interface","org.mate.caja.preferences")}else{("org.cinnamon.desktop.interface","org.nemo.preferences")};
        if i==0{p.setting(ui,"enable-animations","Animations","",ON)}
        if i==2{
            p.setting(files,"click-policy","Open items","",&[("single","Single"),("double","Double")]);
            p.setting(files,"default-folder-viewer","Folder layout","",&[("icon-view","Grid"),("list-view","List")])
        }
    }
}

pub fn internal(p:&mut Page,title:&str,note:&str,arg:&str){
    if let Ok(path)=env::current_exe(){
        let btn=p.button("Open  ↗","open",Action::Launch(vec![path.to_string_lossy().into_owned(),arg.into()]));
        p.xml+=&row(title,note,btn);
    }
}
pub fn files_command(de:&str)->Vec<String>{
    let dir=home().to_string_lossy().into_owned();
    if has_file_handler(){
        if binary("gio"){return vec!["gio".into(),"open".into(),dir]}
        if binary("xdg-open"){return vec!["xdg-open".into(),dir]}
    }
    if let Some(exe)=file_manager(de){
        return vec![exe.into(),dir]
    }
    vec![env::current_exe().unwrap().to_string_lossy().into_owned(),"--browse".into()]
}

pub unsafe fn bar(smoke:bool){
    let size=local("bar-size",None).map(|v|v.0).unwrap_or_else(||"43".into());
    let titles=local("bar-title",None).is_some_and(|v|v.0=="true");
    let de=desktop();
    let exe=env::current_exe().unwrap().to_string_lossy().into_owned();
    let mut items=vec![
        ("Files","folder-symbolic",files_command(&de)),
        ("Search","system-search-symbolic",vec![exe.clone(),"--search".into()]),
        ("Processes","utilities-system-monitor-symbolic",vec![exe.clone(),"--processes".into()]),
        ("Settings","preferences-system-symbolic",vec![exe.clone()]),
    ];
    if let Some(native)=control(&de){items.push(("Desktop","user-desktop-symbolic",vec![native.into()]))}
    if let Some(term)=first(&["xdg-terminal-exec","ptyxis","kgx","konsole","xfce4-terminal","mate-terminal","qterminal","gnome-terminal","xterm"]){
        items.push(("Terminal","utilities-terminal-symbolic",vec![term.into()]))
    }
    let mut buttons=String::new();
    for (j,(title,image,_)) in items.iter().enumerate(){
        let label=if titles{text(title,"detail")}else{String::new()};
        buttons+=&format!("<child><object class='GtkButton' id='b{j}'><property name='tooltip-text'>{title}</property><child><object class='GtkBox'><property name='orientation'>vertical</property><property name='spacing'>5</property><child><object class='GtkImage'><property name='icon-name'>{image}</property><property name='pixel-size'>{size}</property></object></child>{label}</object></child></object></child>")
    }
    let b=build(&format!("<interface><object class='GtkWindow' id='bar'><property name='title'>Roopantar shortcuts</property><property name='hide-on-close'>1</property><property name='resizable'>0</property><style><class name='hub'/></style><child><object class='GtkBox'><property name='spacing'>6</property><style><class name='shortcuts'/></style>{buttons}</object></child></object></interface>"));
    let w=object(b,"bar");
    decorate(w);
    for j in 0..items.len(){bind(object(b,&format!("b{j}")),j)}
    gtk_window_present(w);
    while !smoke && gtk_widget_get_visible(w)!=0{
        g_main_context_iteration(null_mut(),1);
        for i in EVENTS.with(|q|std::mem::take(&mut *q.borrow_mut())){
            if let Some((_,_,args))=items.get(i){if let Err(error)=launch(args){eprintln!("{error}")}}
        }
    }
    gtk_window_destroy(w);g_object_unref(b);
}

pub fn has_file_handler()->bool{
    extern "C"{fn g_app_info_get_default_for_type(name:*const c_char,uris:i32)->W;}
    unsafe{
        let app=g_app_info_get_default_for_type(c("inode/directory").as_ptr(),0);
        if app.is_null(){return false}
        g_object_unref(app);true
    }
}
pub fn has_files(de:&str)->bool{
    file_manager(de).is_some() || ((binary("gio") || binary("xdg-open")) && has_file_handler())
}

pub fn sound(p:&mut Page){
    let backend=if binary("wpctl"){"wpctl"}else if binary("pactl"){"pactl"}else{return};
    let mut buttons=String::new();
    for (label,wp,pa) in [
        ("− 5%",["set-volume","@DEFAULT_AUDIO_SINK@","5%-"],["set-sink-volume","@DEFAULT_SINK@","-5%"]),
        ("Mute / unmute",["set-mute","@DEFAULT_AUDIO_SINK@","toggle"],["set-sink-mute","@DEFAULT_SINK@","toggle"]),
        ("+ 5%",["set-volume","@DEFAULT_AUDIO_SINK@","5%+"],["set-sink-volume","@DEFAULT_SINK@","+5%"])
    ]{
        let args=if backend=="wpctl"{wp}else{pa};
        let mut cmd=vec![backend.to_string()];
        cmd.extend(args.iter().map(|s|s.to_string()));
        if backend=="wpctl" && label=="+ 5%"{cmd.extend(["--limit".into(),"1.0".into()])}
        buttons+=&p.button(label,"choice",Action::Launch(cmd));
    }
    p.xml+=&row("Output volume",if backend=="wpctl"{"WirePlumber"}else{"PulseAudio"},buttons);
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn desktop_detection_and_packages(){
        for (name,de) in [("ubuntu:GNOME","GNOME"),("X-Cinnamon","Cinnamon"),("KDE","Plasma"),("XFCE","Xfce"),("MATE","MATE"),("LXQt","LXQt"),("COSMIC:GNOME","COSMIC"),("sway","Sway"),("unknown","Linux")]{
            assert_eq!(detect(name),de);
            if de!="GNOME"{
                assert!(mapping(de).iter().all(|(s,_,_)|!s.starts_with("org.gnome.")));
                assert!(setup::tools(de).iter().all(|t|!matches!(t,Tool::Extension(_))));
            }
        }
        assert_eq!(package("thunar","ID=centos\nID_LIKE=\"rhel fedora\""),"Thunar");
        assert_eq!(package("thunar","ID=debian"),"thunar");
        assert_eq!(package("xfce4-settings-manager","ID=arch"),"xfce4-settings");
    }
    #[test]
    fn native_adapters(){
        let dir=env::temp_dir().join(format!("roopantar-adapters-{}-{}",std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();
        let stub=r#"#!/bin/sh
case "$0" in
  */xfconf-query)
     case "$4" in
       /Gtk/CursorThemeSize) file="$HOME/cursor";;
       *) exit 1;;
     esac
     if [ "$5" = "-s" ]; then echo "$6" > "$file"; else /bin/cat "$file"; fi;;
  */kreadconfig6) /bin/cat "$HOME/colors";;
  */plasma-apply-colorscheme) echo "$1" > "$HOME/colors";;
esac
"#;
        for name in ["xfconf-query","kreadconfig6","plasma-apply-colorscheme","systemsettings5","pavucontrol-qt"]{
            let path=dir.join(name);fs::write(&path,stub).unwrap();fs::set_permissions(path,fs::Permissions::from_mode(0o700)).unwrap()
        }
        fs::write(dir.join("cursor"),"32").unwrap();
        fs::write(dir.join("colors"),"BreezeLight").unwrap();
        let result=Command::new(env::current_exe().unwrap()).args(["--exact","hub::platform::tests::adapter_child"])
            .env("HOME",&dir).env("PATH",&dir).env("XDG_CONFIG_HOME",&dir).env("XDG_DATA_HOME",&dir).env("GSETTINGS_BACKEND","memory")
            .env("ROOPANTAR_ADAPTER_SIM",&dir).output().unwrap();
        assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stdout));
        assert_eq!(fs::read_to_string(dir.join("cursor")).unwrap().trim(),"32");
        assert_eq!(fs::read_to_string(dir.join("colors")).unwrap().trim(),"BreezeLight");
        assert_eq!(fs::read_to_string(dir.join("roopantar/bar-size")).unwrap(),"52");
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn adapter_child(){
        let Some(tmp)=env::var_os("ROOPANTAR_ADAPTER_SIM") else{return};
        assert_eq!(env::var_os("PATH").unwrap(),tmp);
        assert_eq!(env::var_os("XDG_CONFIG_HOME").unwrap(),tmp);
        assert!(tools("Plasma").is_empty());
        assert_eq!(control("Plasma"),Some("systemsettings5"));
        assert_eq!(files_command("Linux").last().unwrap(),"--browse");
        assert_eq!(access(XF,"single",None),None);
        assert!(local("bar-size",Some("invalid")).is_none());
        local("bar-size",Some("52")).unwrap();
        assert!(local("palette",Some("../bad")).is_none());
        local("palette",Some("lagoon")).unwrap();
        let (plan,_)=setup::plan("Linux",true);
        assert!(plan.iter().all(|v|v.0.schema==LOCAL));
        local("palette",Some("ember")).unwrap();
        let (_,mut undo)=execute(Job::Apply(plan),"Linux");
        assert_eq!(local("palette",None).unwrap().0,"ember");
        assert_eq!(local("bar-size",None).unwrap().0,"43");
        execute(Job::Undo(undo.pop().unwrap()),"Linux");
        assert_eq!(local("bar-size",None).unwrap().0,"52");
        local("palette",Some("midnight")).unwrap();
        let link=config_file("spacing");
        std::os::unix::fs::symlink(config_file("palette"),&link).unwrap();
        assert!(local("spacing",Some("compact")).is_none());
        fs::remove_file(link).unwrap();
        for (de,schema,key,expected) in [("Xfce",XF,"cursor","24"),("Plasma",KDE,"colors","BreezeDark"),("Linux",LOCAL,"bar-size","43")]{
            let mut history=vec![];
            apply(de,&mut history);
            assert_eq!(access(schema,key,None).unwrap().0,expected);
            let n=history.len();
            apply(de,&mut history);
            assert_eq!(history.len(),n);
            for (spec,old,_,_) in history.pop().unwrap(){
                assert!(unsafe{spec.access(Some(&old))}.is_some());
            }
        }
    }
}
