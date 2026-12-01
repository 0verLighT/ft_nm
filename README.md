# ft_nm

Rempelement the UNIX command `nm` for `x86_64` architecture.

> [!tip]
> If you're not on `x86_64` architecture, Refer you to [emulate x86_64](## Emulate) section.

## Emulate

You can use to system for emulate this project in x86_64 architecture. This project have two system : [Devcontainer](https://containers.dev/) and [Orbstack Only on MacOS](https://orbstack.dev/)

### Devcontainer (docker)

Work with docker with devcontainer CLI or it's support by Zed / Vscode with the devcontainer extenstion.

### Orbstack

> [!warning]
> This sectoin is only if you're on MacOS Apple silicon

You can use the makefile and run `make orb` and it will create an Ubuntu machine, You can acess with `ssh ft-nm@orb` and `cd <Your Mac path>` (e.g /Users/nm/Documents/code/ft_nm) 
