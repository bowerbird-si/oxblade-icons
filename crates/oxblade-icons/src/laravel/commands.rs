use ::laravel::console::{Console, clap};
use ::laravel::container::Inject;

use crate::Icons;

#[derive(clap::Parser)]
#[command(name = "icons:list")]
/// List the registry's known icon names.
pub(super) struct List;

#[::laravel::console::command]
impl List {
    async fn handle(self, icons: Inject<Icons>, console: &mut Console) -> ::laravel::Result<()> {
        for set in icons.sets() {
            for key in set.keys() {
                let key = key.replace('/', ".");
                if set.prefix().is_empty() {
                    console.line(key);
                } else {
                    console.line(format!("{}-{key}", set.prefix()));
                }
            }
        }
        Ok(())
    }
}

#[derive(clap::Parser)]
#[command(name = "icons:licenses")]
/// Print the licence notices for all registered sets.
pub(super) struct Licences;

#[::laravel::console::command]
impl Licences {
    async fn handle(self, icons: Inject<Icons>, console: &mut Console) -> ::laravel::Result<()> {
        for notice in icons.notices() {
            console.line(format!("{} ({})", notice.title, notice.spdx));
            console.line(notice.text);
        }
        Ok(())
    }
}

#[derive(clap::Parser)]
#[command(name = "icons:check")]
/// Check exact icon names supplied as arguments.
pub(super) struct Check {
    #[arg(required = true)]
    names: Vec<String>,
}

#[::laravel::console::command]
impl Check {
    async fn handle(self, icons: Inject<Icons>, console: &mut Console) -> ::laravel::Result<u8> {
        let missing: Vec<_> = self.names.iter().filter(|name| !icons.has(name)).collect();
        for name in &missing {
            console.line(format!("Icon {name:?} not found"));
        }
        Ok(u8::from(!missing.is_empty()))
    }
}
