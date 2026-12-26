//! Native desktop preference hub. GTK and GIO are only called on the main thread.
use super::*;
mod setup;
mod platform;
use platform::desktop;
use setup::Tool;
use std::{fs,process::{Command,Stdio},os::unix::fs::PermissionsExt};

#[link(name="libgio-2.0.so.0",kind="dylib",modifiers="+verbatim")]
extern "C" {
    fn g_settings_schema_source_get_default()->W;
    fn g_settings_schema_source_new_from_directory(dir:*const c_char,parent:W,trusted:i32,err:W)->W;
    fn g_settings_schema_source_lookup(source:W,name:*const c_char,recursive:i32)->W;
    fn g_settings_schema_source_unref(source:W);
    fn g_settings_schema_has_key(schema:W,key:*const c_char)->i32;
    fn g_settings_schema_get_path(schema:W)->*const c_char;
    fn g_settings_schema_unref(schema:W);
    fn g_settings_new_full(schema:W,backend:W,path:*const c_char)->W;
    fn g_settings_get_value(settings:W,key:*const c_char)->W;
    fn g_settings_is_writable(settings:W,key:*const c_char)->i32;
    fn g_settings_set_value(settings:W,key:*const c_char,value:W)->i32;
    fn g_settings_schema_get_key(schema:W,key:*const c_char)->W;
    fn g_settings_schema_key_range_check(key:W,value:W)->i32;
    fn g_settings_schema_key_unref(key:W);
    fn g_settings_sync();
}
extern "C" {
    fn g_variant_get_type(value:W)->W;
    fn g_variant_parse(kind:W,text:*const c_char,limit:W,end:W,error:W)->W;
    fn g_variant_print(value:W,annotate:i32)->*mut c_char;
    fn g_variant_unref(value:W);
    fn g_free(p:W);
    fn g_object_unref(p:W);
    fn gtk_css_provider_new()->W;
    fn gtk_css_provider_load_from_data(provider:W,data:*const c_char,len:isize);
    fn gdk_display_get_default()->W;
    fn gtk_style_context_add_provider_for_display(display:W,provider:W,priority:u32);
    fn gtk_box_append(parent:W,child:W);
    fn gtk_box_remove(parent:W,child:W);
    fn gtk_widget_add_css_class(w:W,name:*const c_char);
    fn gtk_widget_remove_css_class(w:W,name:*const c_char);
    fn gtk_widget_set_sensitive(w:W,s:i32);
    fn gtk_window_destroy(w:W);
    fn gtk_scrolled_window_get_vadjustment(w:W)->W;
    fn gtk_adjustment_set_value(w:W,v:f64);
}

const UI:&str="org.gnome.desktop.interface";
const WM:&str="org.gnome.desktop.wm.preferences";
const FILES:&str="org.gnome.nautilus.preferences";
const DOCK:&str="org.gnome.shell.extensions.dash-to-dock";
const ZEN:&str="org.gnome.shell.extensions.zen-top-bar";
const ON:&[(&str,&str)]=&[("false","Off"),("true","On")];
const PAGES:[(&str,&str,&str);8]=[
 ("Appearance","applications-graphics-symbolic","Choose your colors, wallpaper and motion."),
 ("Panel & dock","view-grid-symbolic","Arrange your clock, indicators and favorite apps."),
 ("Files","folder-symbolic","Set how your existing file manager opens folders."),
 ("Windows","focus-windows-symbolic","Adjust title bars, workspaces and window behavior."),
 ("Lock & login","system-lock-screen-symbolic","Personal lock settings and system sign-in tools."),
 ("Input & sound","input-keyboard-symbolic","Fine-tune your pointer, keyboard and audio."),
 ("System","preferences-system-symbolic","Manage displays, power, applications and diagnostics."),
 ("Desktop setup","preferences-desktop-symbolic","Your default profile and connected tools."),
];

fn binary(name:&str)->bool {
    env::split_paths(&env::var_os("PATH").unwrap_or_default()).any(|d| d.is_absolute() &&
        d.join(name).metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}
fn home()->PathBuf { env::var_os("HOME").map(PathBuf::from).unwrap_or_default() }
fn data()->PathBuf { env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")) }
fn extension(id:&str)->Option<PathBuf>{
    [data(),PathBuf::from("/usr/share"),PathBuf::from("/usr/local/share")].into_iter()
        .map(|p|p.join("gnome-shell/extensions").join(id)).find(|p|p.join("metadata.json").is_file())
}
fn manager()->String {
    let s=fs::read_link("/etc/systemd/system/display-manager.service").unwrap_or_default();
    let name=s.file_stem().unwrap_or_default().to_string_lossy().to_uppercase();
    if name.is_empty() {"System sign-in".into()} else {name}
}
fn app_installed(id:&str)->bool {
    [data(),PathBuf::from("/usr/share"),PathBuf::from("/var/lib/flatpak/exports/share"),data().join("flatpak/exports/share")]
        .iter().any(|p|p.join(format!("applications/{id}.desktop")).is_file())
}

#[derive(Clone)]
struct Setting {schema:String,key:String}
impl Setting {
    // Validate both schema and key before constructing a GSettings object.
    // Only values matching the installed type and range can be written.
    unsafe fn access(&self,change:Option<&str>)->Option<(String,bool)> {
        if self.schema.starts_with("roopantar."){return platform::access(&self.schema,&self.key,change)}
        let default=g_settings_schema_source_get_default();
        if default.is_null(){return None}
        let ext=match self.schema.as_str(){ setup::GRAD=>setup::GRAD_ID,DOCK=>"dash-to-dock@micxgx.gmail.com",ZEN=>"zentopbar@featuriz.in",_=>"" };
        let mut local=null_mut();
        if !ext.is_empty(){
            if let Some(dir)=extension(ext){
                local=g_settings_schema_source_new_from_directory(c(&dir.join("schemas").to_string_lossy()).as_ptr(),default,0,null_mut());
            }
        }
        let schema=g_settings_schema_source_lookup(if local.is_null(){default}else{local},c(&self.schema).as_ptr(),1);
        if !local.is_null(){g_settings_schema_source_unref(local)}
        if schema.is_null(){return None}
        let key=c(&self.key);
        let k=key.as_ptr();
        if g_settings_schema_has_key(schema,k)==0 || g_settings_schema_get_path(schema).is_null(){
            g_settings_schema_unref(schema);return None
        }
        let obj=g_settings_new_full(schema,null_mut(),null_mut());
        let v=g_settings_get_value(obj,k);
        let printed=g_variant_print(v,0);
        let old=CStr::from_ptr(printed).to_string_lossy().into_owned();
        g_free(printed.cast());
        let writable=g_settings_is_writable(obj,k)!=0;
        let mut ok=true;
        if let Some(value)=change {
            let new=g_variant_parse(g_variant_get_type(v),c(value).as_ptr(),null_mut(),null_mut(),null_mut());
            let spec=g_settings_schema_get_key(schema,k);
            ok=writable && !new.is_null() && g_settings_schema_key_range_check(spec,new)!=0 && g_settings_set_value(obj,k,new)!=0;
            if !new.is_null(){g_variant_unref(new)}
            g_settings_schema_key_unref(spec);
        }
        g_variant_unref(v);
        g_object_unref(obj);
        g_settings_schema_unref(schema);
        ok.then_some((old,writable))
    }
}
#[derive(Clone)]
enum Action { Profile(bool), Apply(Batch), All, Review(Tool), Confirm(Vec<Tool>), Cancel, Set(Setting,String,String), Launch(Vec<String>) }
struct Page { xml:String,actions:Vec<Action> }
fn esc(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")}
fn style(class:&str)->String{format!("<style><class name='{class}'/></style>")}
fn text(s:&str,class:&str)->String {
    format!("<child><object class='GtkLabel'>{}<property name='xalign'>0</property><property name='wrap'>1</property><property name='label'>{}</property></object></child>",style(class),esc(s))
}
fn icon(name:&str)->String {format!("<child><object class='GtkImage'><property name='icon-name'>{name}</property><property name='pixel-size'>18</property></object></child>")}
fn row(title:&str,desc:&str,controls:String)->String{
    let detail=if desc.is_empty(){String::new()}else{text(desc,"detail")};
    format!("<child><object class='GtkBox'>{}<property name='spacing'>12</property><child><object class='GtkBox'><property name='orientation'>vertical</property><property name='hexpand'>1</property><property name='valign'>center</property><property name='spacing'>3</property>{}{detail}</object></child>{controls}</object></child>",style("row"),text(title,"item"))
}
impl Page {
    fn button(&mut self,title:&str,kind:&str,action:Action)->String{
        let id=self.actions.len(); self.actions.push(action);
        format!("<child><object class='GtkButton' id='action{id}'>{}<property name='valign'>center</property><property name='label'>{}</property></object></child>",style(kind),esc(title))
    }
    fn section(&mut self,name:&str){self.xml+=&text(name,"section")}
    fn setting(&mut self,schema:&str,key:&str,title:&str,desc:&str,values:&[(&str,&str)]){
        let spec=Setting{schema:schema.into(),key:key.into()};
        let Some((old,writable))=(unsafe{spec.access(None)}) else{return};
        let mut controls=String::new();
        if writable {
            for &(val,label) in values {
                let val=if old.starts_with('\''){format!("'{val}'")}else{val.to_owned()};
                let class=if old==val{"selected"}else{"choice"};
                let action=Action::Set(spec.clone(),val,title.into());
                if key=="accent-color" {
                    let hue=label.to_ascii_lowercase();
                    let mark=if class=="selected" {"✓"}else{""};
                    let button=self.button(mark,"swatch",action).replace("<class name='swatch'/>",&format!("<class name='swatch'/><class name='{hue}'/>")).replace("<property name='valign'>",&format!("<property name='tooltip-text'>{label}</property><property name='valign'>"));
                    controls+=&button;
                } else if key=="color-scheme" {
                    let id=self.actions.len();self.actions.push(action);
                    let theme=label.to_ascii_lowercase();
                    let check=if class=="selected"{"  ✓"}else{""};
                    controls+=&format!("<child><object class='GtkButton' id='action{id}'><style><class name='theme'/><class name='{class}'/></style><child><object class='GtkBox'><property name='orientation'>vertical</property><property name='spacing'>5</property><child><object class='GtkBox'><style><class name='mini'/><class name='{theme}'/></style><child><object class='GtkBox'>{}</object></child><child><object class='GtkBox'>{}</object></child></object></child><child><object class='GtkLabel'><property name='label'>{label}{check}</property></object></child></object></child></object></child>",style("mini-rail"),style("mini-pane"));
                } else {controls+=&self.button(label,class,action);}
            }
        } else {controls=text("Managed","detail")}
        let unknown=!values.iter().any(|(v,_)|*v==old.trim_matches('\''));
        let note=if unknown{format!("Current value  {}",old.trim_matches('\''))}else{desc.to_owned()};
        self.xml+=&row(title,&note,format!("<child><object class='GtkBox'><property name='spacing'>3</property>{controls}</object></child>"));
    }
    fn launch(&mut self,title:&str,desc:&str,args:&[&str]){
        if !binary(args[0]){
            if args[0]=="gnome-tweaks"{setup::add_row(self,Tool::Package("GNOME Tweaks","gnome-tweaks"))}
            return
        }
        let btn=self.button("Open  ↗","open",Action::Launch(args.iter().map(|s|s.to_string()).collect()));
        self.xml+=&row(title,desc,btn)
    }
    fn ext(&mut self,id:&'static str,title:&str){
        if extension(id).is_some_and(|p|p.join("prefs.js").exists()){
            self.launch(title,"Extension preferences",&["gnome-extensions","prefs",id]);
        } else {setup::add_row(self,Tool::Extension(id))}
    }
    fn gnome(&mut self,i:usize){
        let toggle=|p:&mut Page,s:&str,k:&str,t:&str,d:&str|p.setting(s,k,t,d,ON);
        match i {
            0=>{
                self.section("Desktop style");
                self.setting(UI,"color-scheme","Appearance","For apps that follow the desktop",&[("default","Default"),("prefer-light","Light"),("prefer-dark","Dark")]);
                self.setting(UI,"accent-color","Accent","",&[("blue","Blue"),("teal","Teal"),("green","Green"),("yellow","Yellow"),("orange","Orange"),("red","Red"),("pink","Pink"),("purple","Purple"),("slate","Slate")]);
                toggle(self,UI,"enable-animations","Animations","Turn off for instant transitions");
                self.section("Wallpaper & type");
                self.launch("Wallpaper","Choose a background image",&["gnome-control-center","background"]);
                self.setting("org.gnome.desktop.background","picture-options","Image fit","",&[("zoom","Fill"),("scaled","Fit"),("centered","Center"),("spanned","Span")]);
                self.setting(UI,"cursor-size","Pointer size","Pixels",&[("24","24"),("32","32"),("48","48"),("64","64")]);
                self.launch("Fonts, icons & cursors","GNOME Tweaks",&["gnome-tweaks"]);
            }
            1=>{
                self.section("Top bar");
                self.setting(UI,"clock-format","Clock","",&[("12h","12 hour"),("24h","24 hour")]);
                toggle(self,UI,"clock-show-weekday","Day of the week","");
                toggle(self,UI,"clock-show-seconds","Show seconds","");
                toggle(self,UI,"show-battery-percentage","Battery percentage","");
                toggle(self,ZEN,"show-indicator","Auto-hide top bar","Zen Top Bar");
                self.ext("zentopbar@featuriz.in","Zen Top Bar");
                self.ext("gradienttopbar@pshow.org","Gradient Top Bar");
                self.section("Dock & extensions");
                self.setting(DOCK,"dock-position","Dock position","Dash to Dock",&[("LEFT","Left"),("BOTTOM","Bottom"),("RIGHT","Right"),("TOP","Top")]);
                self.setting(DOCK,"dash-max-icon-size","Icon size","Pixels",&[("24","24"),("32","32"),("48","48"),("64","64")]);
                toggle(self,DOCK,"extend-height","Full length dock","");
                toggle(self,DOCK,"show-trash","Show trash","");
                self.ext("dash-to-dock@micxgx.gmail.com","Dash to Dock");
                self.ext("dash-to-panel@jderose9.github.com","Dash to Panel");
                if app_installed("com.mattjakeman.ExtensionManager"){self.launch("Extension Manager","Installed extensions",&["gtk-launch","com.mattjakeman.ExtensionManager"])}
                if !app_installed(setup::MANAGER){setup::add_row(self,Tool::Flatpak(setup::MANAGER))}
                self.launch("GNOME Extensions","Manage your shell extensions",&["gnome-extensions-app"]);
            }
            2=>{
                self.section("Nautilus preferences");
                self.setting(FILES,"default-folder-viewer","Folder layout","New folders",&[("icon-view","Grid"),("list-view","List")]);
                self.setting(FILES,"click-policy","Open items","",&[("single","Single click"),("double","Double click")]);
                toggle(self,FILES,"show-hidden-files","Hidden files","Show names starting with a dot");
                toggle(self,FILES,"always-use-location-entry","Editable path","Use a path instead of breadcrumbs");
                self.setting(FILES,"show-image-thumbnails","Thumbnails","",&[("never","Never"),("local-only","Local"),("always","Always")]);
                self.launch("Default applications","Change file associations",&["gnome-control-center","applications"]);
            }
            3=>{
                self.section("Window controls");
                self.setting(WM,"button-layout","Title bar buttons","Apps with standard title bars",&[(":close","Close only"),(":minimize,maximize,close","Right"),("close,minimize,maximize:","Left")]);
                self.setting(WM,"focus-mode","Window focus","",&[("click","Click"),("sloppy","Hover")]);
                toggle(self,UI,"enable-hot-corners","Hot corners","");
                toggle(self,"org.gnome.mutter","dynamic-workspaces","Dynamic workspaces","");
                self.launch("Multitasking","Workspaces, displays and switching",&["gnome-control-center","multitasking"]);
            }
            4=>{
                self.section("Personal lock screen");
                toggle(self,"org.gnome.desktop.notifications","show-in-lock-screen","Lock screen notifications","May reveal private messages");
                self.ext("unlockDialogBackground@sun.wxg@gmail.com","Lock screen background");
                self.ext("screensaver@rmacordeiro","Screen saver");
                self.launch("Screen lock & privacy","Lock timing and privacy controls",&["gnome-control-center","privacy"]);
                self.launch("Accounts & sign-in","User photo and login options",&["gnome-control-center","system","users"]);
            }
            5=>{
                self.section("Pointer & touchpad");
                toggle(self,"org.gnome.desktop.peripherals.mouse","natural-scroll","Natural mouse scrolling","");
                toggle(self,"org.gnome.desktop.peripherals.touchpad","tap-to-click","Tap to click","");
                toggle(self,"org.gnome.desktop.peripherals.touchpad","natural-scroll","Natural touchpad scrolling","");
                toggle(self,UI,"locate-pointer","Find pointer","Press Ctrl to highlight");
                self.launch("Mouse & touchpad","Speed and gestures",&["gnome-control-center","mouse"]);
                self.launch("Keyboard","Shortcuts and input sources",&["gnome-control-center","keyboard"]);
                self.launch("Sound","Devices and volume",&["gnome-control-center","sound"]);
            }
            _=>{
                self.section("System settings");
                for (title,panel) in [("Displays","display"),("Power & sleep","power"),("Notifications","notifications"),("Default applications","applications"),("Accessibility","universal-access"),("Network","network"),("Bluetooth","bluetooth"),("System details","system")]{
                    self.launch(title,"",&["gnome-control-center",panel]);
                }
            }
        }
    }
}

fn native(p:&mut Page,de:&str,i:usize) {
    let (tool,panels):(&str,[&str;7])=match de{
        "Plasma" => (if binary("systemsettings"){"systemsettings"}else{"systemsettings5"},["kcm_lookandfeel","","kcm_componentchooser","kcm_kwinoptions","kcm_screenlocker","kcm_keyboard",""]),
        "Cinnamon"=>("cinnamon-settings",["themes","panel","preferred","windows","screensaver","keyboard",""]),
        "Xfce"=>("xfce4-settings-manager",["xfce4-appearance-settings","xfce4-panel","thunar-settings","xfwm4-settings","xfce4-screensaver-preferences","xfce4-keyboard-settings","xfce4-settings-manager"]),
        "MATE"=>("mate-control-center",["mate-appearance-properties","","caja","mate-window-properties","mate-screensaver-preferences","mate-keyboard-properties","mate-control-center"]),
        "LXQt"=>("lxqt-config",["lxqt-config-appearance","lxqt-config-session","pcmanfm-qt","openbox-configuration-manager","xscreensaver-settings","lxqt-config-input","lxqt-config"]),
        _=>("",["";7])
    };
    let panel=panels[i];
    if !panel.is_empty(){
        if matches!(de,"Plasma"|"Cinnamon") {p.launch(PAGES[i].0,de,&[tool,panel])}
        else if panel=="xfce4-panel"{p.launch("Panel preferences",de,&[panel,"--preferences"])}
        else{p.launch(PAGES[i].0,de,&[panel])}
    }
    if de=="Plasma" && i==1 {p.xml+=&row("Panel layout","Right-click the Plasma panel and choose Enter Edit Mode.",String::new())}
    if i==0{
        for a in ["lxappearance","qt6ct","qt5ct","nwg-look","nitrogen"]{p.launch(a,"Appearance settings",&[a]);}
    }
    if i==5 {if let Some(a)=platform::first(&["pavucontrol","pavucontrol-qt","pwvucontrol","kmix"]){p.launch("Volume mixer","Audio devices",&[a])}}
    if i==6 && env::var("XDG_SESSION_TYPE").as_deref()==Ok("x11"){p.launch("Display layout","Monitor configuration",&["arandr"])}
    if !tool.is_empty(){p.launch("All settings",de,&[tool]);}
    else {
        if let Some(a)=platform::control(de){p.launch("Desktop settings",a,&[a])}
    }
}
fn page(de:&str,i:usize)->Page {
    let mut p=Page{xml:String::new(),actions:vec![]};
    if i==7 {setup::show(&mut p,de);return p}
    if i==2 && platform::has_files(de) {
        let btn=p.button("Open  ↗","open",Action::Launch(platform::files_command(de)));
        p.xml+=&row("Open file manager","Your existing desktop file manager",btn);
    }
    platform::add_controls(&mut p,de,i);
    if de=="GNOME" {p.gnome(i)} else {native(&mut p,de,i)}
    if i==4{
        let dm=manager();
        p.section(&format!("System sign-in  ·  {dm}"));
        let before=p.actions.len();
        if dm.starts_with("GDM"){
            if binary("gdm-settings"){p.launch("Login Screen Settings","System-wide GDM preferences",&["gdm-settings"])}
            else if app_installed("io.github.realmazharhussain.GdmSettings"){
                p.launch("Login Screen Settings","System-wide GDM preferences",&["gtk-launch","io.github.realmazharhussain.GdmSettings"]);
            }
            else {setup::add_row(&mut p,Tool::Flatpak(setup::GDM))}
        }else if dm.starts_with("SDDM"){
            for a in ["kcmshell6","kcmshell5"]{if binary(a){p.launch("Login screen","SDDM settings",&[a,"kcm_sddm"]);break}}
        }else if dm.starts_with("LIGHTDM"){
            for a in ["lightdm-gtk-greeter-settings","lightdm-settings"]{p.launch("Login screen","LightDM preferences",&[a])}
        }
        if before==p.actions.len(){
            p.xml+=&row("Login theme unavailable","No supported sign-in editor was detected. Your personal lock screen is separate from the system login screen.",String::new())
        }
    }
    if i==6{
        p.section("Local utilities");
        let btn=p.button("Open  ↗","open",Action::Launch(vec![env::current_exe().unwrap().to_string_lossy().into_owned(),"--tools".into()]));
        p.xml+=&row("System tools","Files, disk usage, processes and network",btn);
    }
    if p.actions.is_empty(){p.xml+=&row("No compatible tool found","Use your desktop’s own settings for this section.",String::new())}
    p
}

unsafe fn build(xml:&str)->W{gtk_builder_new_from_string(xml.as_ptr().cast(),xml.len() as isize)}
unsafe fn object(b:W,id:&str)->W{
    let w=gtk_builder_get_object(b,c(id).as_ptr());assert!(!w.is_null(),"Missing {id}");w
}
unsafe fn bind(w:W,i:usize){
    g_signal_connect_data(w,c("clicked").as_ptr(),click as *const (),i as W,null_mut(),0);
}
unsafe fn shell(de:&str)->W{
    let mut nav=String::new();
    for i in [7,0,1,2,3,4,5,6]{
        let (title,image,_)=PAGES[i];
        nav+=&format!("<child><object class='GtkButton' id='nav{i}'>{}<child><object class='GtkBox'><property name='spacing'>12</property>{}{}</object></child></object></child>",style("nav"),icon(image),text(title,"navtitle"));
    }
    let session=env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let brand=format!("{}   ·   {}",de,session.to_uppercase());
    let xml=include_str!("hub.ui").replace("<!--NAV-->",&nav).replace("SESSION_NAME",&esc(&brand));
    let b=build(&xml);
    for i in 0..8{bind(object(b,&format!("nav{i}")),i);}
    bind(object(b,"undo"),8);bind(object(b,"refresh"),9);
    b
}
fn launch(args:&[String])->Result<(),String>{
    let mut child=Command::new(&args[0]).args(&args[1..]).stdin(Stdio::null()).spawn().map_err(|e|e.to_string())?;
    std::thread::spawn(move||{let _=child.wait();});
    Ok(())
}
type Batch=Vec<setup::Change>;
enum Job { Apply(Batch), Setup(Vec<Tool>), Undo(Batch), Set(Setting,String,String) }
fn execute(job:Job,_de:&str)->(String,Vec<Batch>){
    let mut history=Vec::new();
    let message=match job{
        Job::Apply(changes)=>{
            let total=changes.len();
            let mut batch=vec![];
            for (spec,old,new,title) in changes{
                // Never replace a value changed since the preview was built.
                unsafe{
                    if !spec.access(None).is_some_and(|(v,writable)|writable && v==old){continue}
                    if let Some((before,_))=spec.access(Some(&new)){
                        batch.push((spec,before,new,title));
                    }
                }
            }
            let n=batch.len();
            if n>0{history.push(batch)}
            format!("{n} applied  ·  {} skipped because the value changed or was unavailable",total-n)
        }
        Job::Setup(tools)=>tools.into_iter().map(|tool|match tool.install(){
            Ok(())=>format!("{} ready",tool.label()),
            Err(e)=>format!("{} · {e}",tool.label())
        }).collect::<Vec<_>>().join("  /  "),
        Job::Undo(group)=>{
            let count=group.len();
            let mut restored=0;
            for (spec,old,expected,_) in group.into_iter().rev(){
                unsafe{
                    if spec.access(None).is_some_and(|(v,_)|v==expected) && spec.access(Some(&old)).is_some(){
                        restored+=1;
                    }
                }
            }
            format!("Restored {restored} of {count} preferences")
        }
        Job::Set(spec,val,title)=>unsafe{
            if spec.access(None).is_some_and(|(v,_)|v==val){format!("{title} already selected")}
            else if let Some((old,_))=spec.access(Some(&val)){
                history.push(vec![(spec,old,val,title.clone())]);
                format!("Applied  ·  {title}")
            }else{"This setting is unavailable or managed by your administrator".into()}
        }
    };
    unsafe{g_settings_sync()}
    (message,history)
}
extern "C" fn page_complete(_:W)->i32{click(null_mut(),11 as W);0}
extern "C" fn setup_complete(_:W)->i32{click(null_mut(),10 as W);0}
pub unsafe fn load_style(){
    let css=gtk_css_provider_new();
    let data=include_str!("hub.css");
    gtk_css_provider_load_from_data(css,data.as_ptr().cast(),data.len() as isize);
    gtk_style_context_add_provider_for_display(gdk_display_get_default(),css,810);
    g_object_unref(css);
}
pub unsafe fn tool_style(w:W){platform::decorate(w)}
pub unsafe fn highlight(w:W,active:bool){
    if active{gtk_widget_add_css_class(w,c("active").as_ptr())}
    else{gtk_widget_remove_css_class(w,c("active").as_ptr())}
}
pub unsafe fn run(){
    if env::args().any(|a|a=="--bar"||a=="--check-bar"){
        platform::bar(env::args().any(|a|a=="--check-bar"));return
    }
    let de=desktop();
    let smoke=env::args().any(|s|s=="--check-hub");
    let b=shell(&de);
    let get=|id:&str|object(b,id);
    let label=|id:&str,s:&str|gtk_label_set_text(get(id),c(s).as_ptr());
    let window=get("window");
    platform::decorate(window);
    let mut history:Vec<Vec<setup::Change>>=vec![];
    let mut active=7;
    let mut review:Option<Option<Tool>>=None;
    let mut profile=None;
    let mut running=false;
    let (send,recv)=mpsc::channel::<(String,Vec<Batch>)>();
    let (page_tx,page_rx)=mpsc::channel::<(usize,Page)>();
    let mut revision=0usize;
    let mut actions=Vec::new();
    let mut body:W=null_mut();
    let mut seq=0usize;
    let mut message=String::new();
    click(null_mut(),7 as W);
    gtk_window_present(window);
    while gtk_widget_get_visible(window)!=0{
        let events=EVENTS.with(|q|std::mem::take(&mut *q.borrow_mut()));
        for e in events{
            let previous=active;
            let mut job=None;
            let mut prepared=None;
            match e {
                0..=7=>{active=e;profile=None;review=None;message.clear();}
                8=>{if !running{job=history.pop().map(Job::Undo)}}
                9=>message="Settings refreshed".into(),
                10=>{
                    let Ok((report,changes))=recv.try_recv() else {continue};
                    running=false;
                    history.extend(changes);
                    platform::decorate(window);
                    message=report;
                    review=None;
                }
                11=>{
                    let Ok((id,ready))=page_rx.try_recv() else{continue};
                    if id!=revision{continue}
                    prepared=Some(ready);
                }
                _=>{
                    if e<seq {continue}
                    match actions.get(e-seq).cloned(){
                        Some(Action::Cancel)=>{profile=None;review=None;message.clear();}
                        Some(Action::Review(t))=>{review=Some(Some(t));message.clear();}
                        Some(Action::All)=>{review=Some(None);message.clear();}
                        Some(Action::Profile(local))=>{profile=Some(local);message.clear();}
                        Some(Action::Apply(changes))=>job=Some(Job::Apply(changes)),
                        Some(Action::Confirm(tools))=>job=Some(Job::Setup(tools)),
                        Some(Action::Launch(args))=>{
                            match launch(&args){Ok(())=>label("note","Requested the installed tool"),Err(err)=>label("note",&err)}
                            continue;
                        }
                        Some(Action::Set(spec,val,title))=>job=Some(Job::Set(spec,val,title)),
                        None=>continue
                    }
                }
            }
            if let Some(task)=job{
                if running{continue}
                running=true;
                profile=None;
                review=None;
                let tx=send.clone();
                let desktop=de.clone();
                std::thread::spawn(move||{
                    let _=tx.send(execute(task,&desktop));
                    g_idle_add(setup_complete,null_mut());
                });
            }
            for i in 0..8{
                let w=get(&format!("nav{i}"));
                if i==active{gtk_widget_add_css_class(w,c("active").as_ptr())}
                else{gtk_widget_remove_css_class(w,c("active").as_ptr())}
            }
            label("title",PAGES[active].0);
            label("subtitle",PAGES[active].2);
            gtk_widget_set_sensitive(get("undo"),(!running && !history.is_empty()) as i32);
            let slow=(de=="Xfce" && matches!(active,0|2|3)) || (de=="Plasma" && active==0);
            revision+=1;
            let mut loading=false;
            let p=if let Some(ready)=prepared{ready}else if let Some(task)=review{
                let mut p=Page{xml:String::new(),actions:vec![]};
                if let Some(t)=task{setup::review(&mut p,t)}else{setup::review_all(&mut p,&de)}
                p
            }else if slow || profile.is_some(){
                let pending_profile=profile;
                let desktop=de.clone();
                let tx=page_tx.clone();
                loading=true;
                std::thread::spawn(move||{
                    let ready=if let Some(local)=pending_profile{setup::preview(&desktop,local)}else{page(&desktop,active)};
                    let _=tx.send((revision,ready));
                    g_idle_add(page_complete,null_mut());
                });
                Page{xml:text("Reading desktop preferences…","detail"),actions:vec![]}
            }else{page(&de,active)};
            seq+=actions.len()+100;
            actions=p.actions;
            let xml=format!("<interface><object class='GtkBox' id='page'><property name='orientation'>vertical</property><property name='spacing'>6</property>{}</object></interface>",p.xml);
            let pb=build(&xml);
            if !body.is_null(){gtk_box_remove(get("container"),body)}
            body=object(pb,"page");
            if !loading && (e<=7 || e==11 || review.is_some() || profile.is_some()){
                gtk_widget_add_css_class(body,c("arrive").as_ptr());
            }
            gtk_box_append(get("container"),body);
            for (j,a) in actions.iter().enumerate(){
                let w=object(pb,&format!("action{j}"));
                bind(w,seq+j);
                if running && !matches!(a,Action::Launch(_)){gtk_widget_set_sensitive(w,0)}
            }
            g_object_unref(pb);
            if active!=previous || review.is_some() || profile.is_some(){gtk_adjustment_set_value(gtk_scrolled_window_get_vadjustment(get("scroll")),0.)}
            label("note",if running{"Working…  Keep this window open and check for system prompts."}else if !message.is_empty(){&message}else if active==7{"Local preferences  ·  Undo is available during this session"}else{"Changes apply immediately  ·  Undo during this session"});
            if smoke && !loading {
                println!("{} / {}  {} controls",de,PAGES[active].0,actions.len());
                if active==6{gtk_window_destroy(window);g_object_unref(b);return}
                click(null_mut(),((active+1)%8) as W);g_idle_add(wake,null_mut());
            }
        }
        g_main_context_iteration(null_mut(),1);
    }
    g_settings_sync();
    gtk_window_destroy(window);
    g_object_unref(b);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_settings_roundtrip(){
        if env::var("GSETTINGS_BACKEND").as_deref()!=Ok("memory"){return}
        unsafe {
            let s=Setting{schema:UI.into(),key:"enable-animations".into()};
            let Some((old,_))=s.access(None) else{return};
            let new=if old=="true"{"false"}else{"true"};
            assert_eq!(s.access(Some(new)).unwrap().0,old);
            assert_eq!(s.access(None).unwrap().0,new);
            assert_eq!(s.access(Some(&old)).unwrap().0,new);
            assert_eq!(s.access(None).unwrap().0,old);
            assert!(s.access(Some("42")).is_none());
            let theme=Setting{schema:UI.into(),key:"color-scheme".into()};
            if theme.access(None).is_some(){
                assert!(theme.access(Some("'unsupported'")).is_none());
                assert!(theme.access(Some("'prefer-dark'")).is_some());
                assert_eq!(theme.access(None).unwrap().0,"'prefer-dark'");
            }
            let invalid=Setting{schema:UI.into(),key:"no-such-key".into()};
            assert!(invalid.access(None).is_none());
        }
    }
}

#[cfg(all(test,not(feature="online-setup")))]
mod offline_tests{
    use super::*;
    #[test]
    fn no_install_actions_or_duplicate_browser(){
        for de in ["GNOME","Plasma","Xfce","Cinnamon","MATE","LXQt","Linux"]{
            for i in 0..8{
                let p=page(de,i);
                assert!(!p.actions.iter().any(|a|matches!(a,Action::Confirm(_)|Action::Review(_)|Action::All)));
                if i==2 {assert!(!p.xml.contains("Browse with Roopantar"));}
            }
        }
        assert!(Tool::Flatpak(setup::GDM).install().is_err());
    }
}
