use super::*;

pub const GRAD:&str="org.gnome.shell.extensions.org.pshow.gradienttopbar";
pub const GRAD_ID:&str="gradienttopbar@pshow.org";
const PROFILE:&str=include_str!("../profile.tsv");
pub const MANAGER:&str="com.mattjakeman.ExtensionManager";
pub const GDM:&str="io.github.realmazharhussain.GdmSettings";

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Tool {
    Extension(&'static str),
    Flatpak(&'static str),
    Package(&'static str,&'static str),
}
impl Tool {
    pub fn label(self)->&'static str {
        match self {
            Self::Extension("dash-to-dock@micxgx.gmail.com")=>"Dash to Dock",
            Self::Extension("zentopbar@featuriz.in")=>"Zen Top Bar",
            Self::Extension(GRAD_ID)=>"Gradient Top Bar",
            Self::Extension("unlockDialogBackground@sun.wxg@gmail.com")=>"Lock screen background",
            Self::Extension("screensaver@rmacordeiro")=>"Screen saver",
            Self::Extension("dash-to-panel@jderose9.github.com")=>"Dash to Panel",
            Self::Extension(id)=>id,
            Self::Flatpak(MANAGER)=>"Extension Manager",
            Self::Flatpak(GDM)=>"GDM Settings",
            Self::Flatpak(id)=>id,
            Self::Package(name,_)=>name
        }
    }
    pub fn source(self)->&'static str{
        match self{
            Self::Extension(_)=>"GNOME Extensions · runs inside your shell",
            Self::Flatpak(_)=>"Flathub · current user",
            Self::Package(_,_)=>"System repositories · may require authentication",
        }
    }
    pub fn available(self)->bool{
        if !cfg!(feature="online-setup"){return false}
        match self{
            Self::Extension(id)=>binary("gnome-extensions") && (extension(id).is_some() || binary("gdbus")),
            Self::Flatpak(_)=>binary("flatpak"),
            Self::Package(_,_)=>binary("pkcon"),
        }
    }
    pub fn ready(self)->bool{
        match self{
            Self::Extension(id)=>extension(id).is_some() && enabled(id),
            Self::Flatpak(id)=>app_installed(id) || (id==GDM && binary("gdm-settings")),
            Self::Package(_,exe)=>binary(exe),
        }
    }
    #[cfg(not(feature="online-setup"))]
    pub fn install(self)->Result<(),String>{Err("Optional installer disabled".into())}
    #[cfg(feature="online-setup")]
    pub fn install(self)->Result<(),String>{
        if self.ready(){return Ok(())}
        match self {
            Self::Package(_,exe)=>{
                let package=platform::package(exe,platform::os());
                run_command("pkcon",&["--noninteractive","--plain","install",&package])?;
                if !binary(exe){return Err(format!("{exe} is still missing"))}
            }
            Self::Flatpak(id)=>{
                let remotes=run_command("flatpak",&["remotes","--user","--columns=name"])?;
                if !remotes.lines().any(|r|r.trim()=="flathub"){
                    run_command("flatpak",&["remote-add","--user","--if-not-exists","flathub","https://flathub.org/repo/flathub.flatpakrepo"])?;
                }
                run_command("flatpak",&["install","--user","--noninteractive","-y","flathub",id])?;
                run_command("flatpak",&["info","--user",id])?;
            }
            Self::Extension(id)=>{
                if extension(id).is_none(){
                    let result=run_command("gdbus",&["call","--session","--timeout","180","--dest","org.gnome.Shell.Extensions","--object-path","/org/gnome/Shell/Extensions","--method","org.gnome.Shell.Extensions.InstallRemoteExtension",id])?;
                    if !result.contains("'successful'") && extension(id).is_none(){return Err(format!("GNOME returned {result}"))}
                }
                run_command("gnome-extensions",&["enable",id])?;
                let list=run_command("gnome-extensions",&["list","--enabled"])?;
                if !list.lines().any(|l|l==id){return Err("Check shell compatibility and sign in again".into())}
            }
        }
        Ok(())
    }
}
#[cfg(feature="online-setup")]
fn run_command(bin:&str,args:&[&str])->Result<String,String>{
    let out=Command::new(bin).args(args).stdin(Stdio::null()).output()
        .map_err(|e|format!("{bin} unavailable ({e})"))?;
    if !out.status.success(){
        let text=if out.stderr.is_empty(){&out.stdout}else{&out.stderr};
        let reason=String::from_utf8_lossy(text).lines().filter(|s|!s.trim().is_empty()).last().unwrap_or("installation failed").chars().take(160).collect::<String>();
        return Err(format!("{bin} · {reason}"))
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
fn enabled(id:&str)->bool{
    let spec=Setting{schema:"org.gnome.shell".into(),key:"enabled-extensions".into()};
    unsafe{spec.access(None)}.is_some_and(|(v,_)|v.contains(&format!("'{id}'")))
}
pub fn asset(key:&str,val:&str)->bool {
    let folder=match key{"gtk-theme"=>"themes","icon-theme"|"cursor-theme"=>"icons",_=>return true};
    let name=val.trim_matches('\'');
    [home().join(format!(".{folder}")),data().join(folder),PathBuf::from("/usr/share").join(folder),PathBuf::from("/usr/local/share").join(folder)].iter().any(|p|p.join(name).is_dir())
}
pub type Change=(Setting,String,String,String);
pub fn plan(de:&str,local_only:bool)->(Vec<Change>,usize){
    let mut targets=platform::mapping(de);
    if local_only{targets.retain(|(s,_,_)|*s=="roopantar.local")}
    if de=="GNOME" && !local_only{
        for line in PROFILE.lines(){
            let mut fields=line.splitn(3,'\t');
            let (Some(schema),Some(key),Some(val))=(fields.next(),fields.next(),fields.next()) else {continue};
            let ext=match schema{DOCK=>"dash-to-dock@micxgx.gmail.com",ZEN=>"zentopbar@featuriz.in",GRAD=>GRAD_ID,_=>""};
            if !ext.is_empty() && (!enabled(ext)||extension(ext).is_none()){continue}
            if schema==FILES && !binary("nautilus"){continue}
            if asset(key,val){targets.push((schema,key,val.into()))}
        }
    }
    let mut changes=vec![];
    let mut skipped=0;
    for (schema,key,val) in targets{
        let spec=Setting{schema:schema.into(),key:key.into()};
        let Some((old,true))=(unsafe{spec.access(None)}) else{skipped+=1;continue};
        if old!=val{changes.push((spec,old,val,key.replace('-', " ")))}
    }
    (changes,skipped)
}

pub fn preview(de:&str,local_only:bool)->Page{
    let (changes,skipped)=plan(de,local_only);
    let mut p=Page{xml:String::new(),actions:vec![]};
    p.section(if local_only{"Roopantar preferences"}else{"Review profile changes"});
    let cancel=p.button("Back","choice",Action::Cancel);
    let apply=if changes.is_empty(){String::new()}else{
        p.button(&format!("Apply {}",changes.len()),"selected",Action::Apply(changes.clone()))
    };
    p.xml+=&row(&format!("{} changes · {skipped} unavailable",changes.len()),"Only the listed values will change. Undo is available during this session.",format!("{cancel}{apply}"));
    for (spec,old,val,title) in changes{
        let name=if spec.schema=="roopantar.local"{"Roopantar"}else{&spec.schema};
        p.xml+=&row(&title,&format!("{name}  ·  {}  →  {}",clean(&old),clean(&val)),String::new());
    }
    p
}

pub fn tools(de:&str)->Vec<Tool>{
    use Tool::*;
    let mut list=platform::tools(de);
    if de=="GNOME"{
        list.extend([
            Extension("dash-to-dock@micxgx.gmail.com"),Extension("zentopbar@featuriz.in"),Extension(GRAD_ID),
            Package("GNOME Tweaks","gnome-tweaks"),
            Extension("unlockDialogBackground@sun.wxg@gmail.com"),Extension("screensaver@rmacordeiro"),
        ]);
        if !binary("gnome-extensions-app"){list.push(Flatpak(MANAGER))}
        if platform::file_manager(de)==Some("nautilus"){list.push(Package("Nautilus","nautilus"))}
        if enabled("dash-to-panel@jderose9.github.com"){list.retain(|t|!matches!(t,Extension("dash-to-dock@micxgx.gmail.com")))}
    }
    if de=="GNOME" && manager().starts_with("GDM"){list.push(Flatpak(GDM))}
    list
}
pub fn add_row(p:&mut Page,t:Tool){
    let ready=t.ready();
    if !ready && !cfg!(feature="online-setup"){return}
    let title=t.label();
    let button=if ready{text("✓ Ready","ready")}else if !t.available(){
        text(match t{Tool::Flatpak(_)=>"Needs Flatpak",Tool::Package(_,_)=>"Needs PackageKit",Tool::Extension(_)=>"Needs GNOME extension tools"},"detail")
    }else{
        let label=if matches!(t,Tool::Extension(id) if extension(id).is_some()){"Enable"}else{"Install"};
        p.button(label,"open",Action::Review(t))
    };
    p.xml+=&row(title,t.source(),button);
}
pub fn show(p:&mut Page,de:&str){
    let os=platform::distro();
    p.xml+=&text(&format!("{os}   ·   {de}   ·   {}",env::var("XDG_SESSION_TYPE").unwrap_or_default()),"detail");
    let btn=p.button("Review profile","selected",Action::Profile(false));
    let desc=match de{
        "GNOME"=>"Native dark mode, windows and compatible panel settings",
        "Plasma"=>"Breeze Dark where supported and shortcut bar preferences",
        "Xfce"=>"Animations, pointer, focus and available Thunar settings",
        "Cinnamon"|"MATE"=>"Animations and native folder preferences",
        _=>"Roopantar appearance and shortcut bar preferences only",
    };
    let mut wave=String::from("<child><object class='GtkBox'><property name='spacing'>4</property><property name='valign'>center</property><style><class name='signal'/></style>");
    for height in [9,18,32,20,46,65,39,24,48,35,14,27,16,9]{
        wave+=&format!("<child><object class='GtkBox'><property name='height-request'>{height}</property><property name='valign'>center</property><style><class name='pulse'/></style></object></child>");
    }
    wave+="</object></child>";
    p.xml+=&format!("<child><object class='GtkBox'>{}<property name='spacing'>20</property>{wave}<child><object class='GtkBox'><property name='hexpand'>1</property><property name='orientation'>vertical</property><property name='spacing'>6</property>{}{}{}</object></child>{btn}</object></child>",style("hero"),text("LOCAL PROFILE","kicker"),text("Carbon","hero-title"),text(desc,"hero-note"));
    p.section("Built-in appearance");
    platform::style_controls(p);
    let reset=p.button("Review","open",Action::Profile(true));
    p.xml+=&row("Roopantar defaults","Restore the app and shortcut bar without changing your desktop.",reset);
    if let Some(exe)=platform::control(de){p.launch("Desktop preferences",exe,&[exe])}
    if de!="GNOME" || !enabled("dash-to-dock@micxgx.gmail.com"){
        platform::internal(p,"Shortcut bar","Built in · no installation or background service","--bar")
    }
    if !platform::has_files(de){
        platform::internal(p,"File browser","Built in · read-only","--browse")
    }
    let catalog:Vec<_>=tools(de).into_iter().filter(|t|cfg!(feature="online-setup")||t.ready()).collect();
    let missing=catalog.iter().filter(|t|!t.ready() && t.available()).count();
    if missing!=0{
        let btn=p.button("Review setup","open",Action::All);
        p.xml+=&row(&if missing==1{"1 component needs setup".into()}else{format!("{missing} components need setup")},"Optional software only. Profile changes are reviewed separately.",btn);
    }
    if !catalog.is_empty(){p.section(if cfg!(feature="online-setup"){"Optional components"}else{"Already installed"});}
    for t in catalog{add_row(p,t)}
}
pub fn review(p:&mut Page,t:Tool){
    p.section("Review setup");
    p.xml+=&text(t.label(),"hero-title");
    p.xml+=&text(t.source(),"item");
    p.xml+=&text(&match t{
        Tool::Extension(id)=>format!("GNOME will install and enable {id}. Only continue if you trust this extension."),
        Tool::Package(_,exe)=>format!("PackageKit will install {} and its dependencies from system repositories.",platform::package(exe,platform::os())),
        Tool::Flatpak(id)=>format!("Install {id} and required runtimes for this user. If needed, Roopantar adds the official Flathub user remote. Login settings remain unchanged."),
    },"sub");
    let cancel=p.button("Cancel","choice",Action::Cancel);
    let ok=p.button("Confirm setup","selected",Action::Confirm(vec![t]));
    p.xml+=&row("Software installation","Undo covers preferences only.",format!("{cancel}{ok}"));
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn checked_profile(){
        let mut keys=std::collections::HashSet::new();
        for line in PROFILE.lines(){
            let v:Vec<_>=line.split('\t').collect();
            assert_eq!(v.len(),3);assert!(keys.insert((v[0],v[1])));
            assert!(!v[2].contains('/') && !v[2].contains('@'));
        }
        assert_eq!(keys.len(),42);
    }
    #[test]
    fn isolated_profile(){
        if env::var("GSETTINGS_BACKEND").as_deref()!=Ok("memory"){return}
        let (changes,_)=plan("GNOME",true);
        assert!(changes.iter().all(|c|c.0.schema=="roopantar.local"));
        assert!(preview("GNOME",false).xml.contains("Review profile changes"));
    }
}

pub fn review_all(p:&mut Page,de:&str){
    let list:Vec<_>=tools(de).into_iter().filter(|t|!t.ready() && t.available()).collect();
    p.section("Review missing tools");
    for &t in &list{p.xml+=&row(t.label(),t.source(),String::new())}
    p.xml+=&text("This installs the listed tools and enables listed extensions. It adds a user Flathub remote if required. GNOME extensions run inside your desktop session. System packages may require authentication.","sub");
    let cancel=p.button("Cancel","choice",Action::Cancel);
    let ok=p.button("Install tools","selected",Action::Confirm(list));
    p.xml+=&row("Confirm setup","Undo covers preferences only.",format!("{cancel}{ok}"));
}

#[cfg(all(test,feature="online-setup"))]
mod installer_tests {
    use super::*;
    #[test]
    fn isolated_commands(){
        // Run in a child process with a private PATH so no real installers can run.
        let dir=env::temp_dir().join(format!("roopantar-mock-{}-{}",std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();
        let stub=r#"#!/bin/sh
echo "$0 $*" >> "$HOME/requests"
case "$1" in
  call) echo "('successful',)" ;;
  list) echo 'test-only@example.invalid' ;;
  --noninteractive) /bin/cp "$0" "$HOME/mock-exe" ;;
  install) if [ "$6" = "invalid.app" ]; then echo denied >&2; exit 5; fi ;;
esac
"#;
        for bin in ["flatpak","gdbus","gnome-extensions","pkcon"]{
            let file=dir.join(bin);fs::write(&file,stub).unwrap();
            fs::set_permissions(file,fs::Permissions::from_mode(0o700)).unwrap();
        }
        let result=Command::new(env::current_exe().unwrap()).args(["--exact","hub::setup::installer_tests::child"])
            .env("HOME",&dir).env("PATH",&dir).env("XDG_DATA_HOME",&dir).env("GSETTINGS_BACKEND","memory")
            .env("ROOPANTAR_SIMULATION",&dir).output().unwrap();
        assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stdout));
        let log=fs::read_to_string(dir.join("requests")).unwrap();
        for expected in ["InstallRemoteExtension","enable test-only","--plain install mock-exe","remote-add --user","info --user test.app","install --user --noninteractive -y flathub invalid.app"]{
            assert!(log.contains(expected),"{log}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn child(){
        let Some(mock)=env::var_os("ROOPANTAR_SIMULATION") else{return};
        assert_eq!(env::var_os("PATH").unwrap(),mock);
        Tool::Extension("test-only@example.invalid").install().unwrap();
        Tool::Package("Test","mock-exe").install().unwrap();
        Tool::Flatpak("test.app").install().unwrap();
        assert!(Tool::Flatpak("invalid.app").install().unwrap_err().contains("denied"));
    }
}
