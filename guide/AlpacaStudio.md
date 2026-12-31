# Alpaca Studio Guide

A program that creates installers for AmigaOS 4, by Richard Gibbs with help from Claude, Anthropic's AI agent.

Alpaca Studio creates installers for AmigaOS 4 software. Choose your files, design the pages, and build one file that your users can double-click to install your program, and to remove it later.

This guide is for beginners. You don't need to know how to program, and you don't need to have made an installer before. If you want to see results quickly, go straight to [Your first installer](#your-first-installer). It takes only a few steps, and you don't need any files of your own to try it.

The guide shows Alpaca Studio on AmigaOS 4. There is also a version for Windows. It has the same window, with the menus below its title, and it builds the same installers. [Using Windows](#using-windows) says how to start it.

## What Alpaca Studio does

If you want to share a program, your users have to get its files into the right places. An **installer** does this work for them. With Alpaca Studio you build one without writing any code:

1. You tell Alpaca Studio which files belong to your program.
2. You write the text of the pages, for example a short welcome.
3. You press **Build** and get one file, for example `Install_My_Program`.

You give this file to your users. They double-click it, and your pages guide them through the installation. They don't need Alpaca Studio, and they don't need to install anything else first to run the installer.

Every installer that you build can also:

- **update** an older version, and keep the settings that the user changed
- **put everything back** if something goes wrong or the user cancels
- **uninstall** the program completely
- **check for missing libraries** and tell the user where to get them
- show its pages in other languages, if you add translations

You can use Alpaca Studio for programs, games, Shell commands, libraries, add-ons and documents.

### Why a drawer is often not enough

Many Amiga programs have always been easy to install: unpack the `.lha` archive, and drag the program's drawer to where you want it. Everything the program needs is in that drawer, which programs know as `PROGDIR:`. To remove the program, you delete the drawer.

That still works, and if your program is one of these, a plain archive is enough. But other programs need files or settings outside their own drawer. That is nothing new. These places have been part of AmigaOS since long before AmigaOS 4:

| What | Where it goes |
|---|---|
| Shared libraries | `LIBS:` |
| Shell commands | `C:` |
| Device drivers | `DEVS:` |
| Handlers and file systems | `L:` |
| Fonts | `FONTS:` |
| Datatypes, gadgets and other classes | `CLASSES:` |
| Translations | `LOCALE:Catalogs`, in a drawer for each language |
| Saved settings | `ENVARC:` |
| Assigns and commands for each start of the Amiga | lines in `S:User-Startup`, or in `S:Network-Startup` and `S:Startup-Sequence` |

AmigaOS 4 added more:

| What | Where it goes |
|---|---|
| Shared objects (`.so` files) | `SOBJS:` |
| Kickstart modules | `SYS:Kickstart`, with a line in `Kicklayout` |
| Dockies for AmiDock | `SYS:Utilities/Dockies` |
| Entries in Workbench's context menu | its settings in `ENVARC:` |

So there is more to get right today than there used to be, and copying by hand makes mistakes easy. A file in the wrong place means that the program doesn't start. An old library copied over a newer one can break other programs. And when the program's drawer is deleted, everything outside it stays behind.

An installer made with Alpaca Studio puts each file in its place, keeps a newer library that is already there (unless you set it to always replace), and remembers what it did. So it can also remove it again.

### Why not use the standard Installer?

AmigaOS has its own installer program, called Installer. It runs a script that the developer writes. It is a good tool, and many programs use it. This is what an installer built with Alpaca does better:

- **No programming.** Installer needs a script in its own language. In Alpaca Studio you choose files and fill in forms. A script is possible, but most programs don't need one.
- **One file.** Installer needs the script and all files unpacked beside it. An Alpaca installer is a single compressed file that the user double-clicks.
- **Better pages.** The text that a script shows in Installer is plain, and lines that don't fit on a page are left out. Alpaca pages have headings, bold text, pictures and links, and long text scrolls. You see every page in the preview while you write it.
- **Everything is put back.** If something goes wrong or the user cancels, Alpaca restores the files and settings that it had changed. After a power cut, the next start of any installer made with Alpaca does this. With Installer, every script has to do this itself.
- **Uninstalling is built in.** Your program can have an Uninstall icon. It removes what was installed, and asks what to do with the user's settings. Installer has no function for this. If everything is in the program's own drawer, no uninstaller is needed: the installer tells the user to delete the drawer.
- **Safe updates.** Alpaca remembers what it installed. An update replaces the old files, removes those that are no longer needed, and keeps files that the user has changed.
- **Every file is checked.** After copying, each file is read again and compared. Later, the user can check the whole installation in the Shell.
- **Clear about what is missing.** Before it changes anything, the installer lists the libraries that the user still needs, and says where to get them.
- **The user stays in control.** Nothing goes into a special drawer such as `LIBS:` or `C:` until the user has seen the list of files and agreed to it. Lines for `S:Startup-Sequence` are shown first too, and the old file is kept.

**When Installer is the better choice:** if your program is also for AmigaOS 3, or for a version before AmigaOS 4.1 Final Edition Update 3. Alpaca's installers don't run there. Installer is also part of AmigaOS, so it adds nothing to your package, while each Alpaca installer has about 800 KB of its own.

## Before you start

### What you need

- AmigaOS 4.1 Final Edition Update 3 or newer
- `clib4.library` 2.6 or newer
- About 40 MB of free disk space

`clib4.library` is a free system library. You can download it from [OS4Depot](https://os4depot.net/?function=showfile&file=development/library/misc/clib4.lha), and the instructions in its archive explain how to install it. Alpaca Studio can't start without it. Only Alpaca Studio needs it: the installers that you build work without it.

### Installing Alpaca Studio

1. Double-click `Install_AlpacaStudio`.
2. Follow the pages. You can choose the drawer and leave out optional parts.
3. One part, the Shell command `alpaca`, goes into the system drawer `C:`. The installer asks for your permission before it puts a file there. If you don't want the command, leave out "alpaca, for the Shell".

To start Alpaca Studio, double-click its icon in the drawer that you chose.

### Using Windows

The Windows version is in the file `AlpacaStudio-Windows.zip`, beside `Install_AlpacaStudio` in the archive that you downloaded. It needs Windows 10 or newer (64-bit) and nothing else.

1. Unpack the `.zip` file into a folder of your choice.
2. Double-click `AlpacaStudio.exe`.

Windows may warn you that it doesn't know the program, because the program has no digital signature. Choose **More info**, and then **Run anyway**.

The installers that you build are for AmigaOS 4. To try one, copy it to an Amiga.

## Your first installer

Follow these steps once, and you will know the most important parts of Alpaca Studio. The example works without any files of your own.

### Step 1: Start a new package

Start Alpaca Studio and press **New installer...**

![The start page of Alpaca Studio](pictures/start.png)

A window opens and asks about your program. Your answers become a **package**: a drawer that holds your settings and texts. You work on the package, and Alpaca Studio builds the installer from it.

### Step 2: Answer the questions

![The questions for a new package](pictures/new.png)

- **Kind:** choose what describes your software best. For now, keep "A single program".
- **Program files:** the drawer that contains your program. For this first try, leave it empty: Alpaca Studio then uses an example file.
- **Name:** enter `My Program`.
- **Version:** keep the version that is there.
- **Identifier:** a unique name that Alpaca uses to recognise your program. For a first try, you can leave it as it is. [Releasing your program](#releasing-your-program) explains how to choose a real one.
- **Licence:** what other people may do with your program. "My own text" is fine for now.
- **Save it in:** the drawer for your package. Press the button beside it, and choose an empty drawer. For a new drawer, type its place and name into the field "Drawer", for example `Work:MyPackage`, and press **OK**. Alpaca Studio creates it.

![Typing the name of a new drawer](pictures/drawer.png)

Now press **Create**. Your package opens.

### Step 3: Write the welcome page

1. Click **Pages** in the list on the left.
2. Choose the page "Welcome".
3. Change the text in the large field. Say in one or two sentences what your program does.

![Writing the welcome page, with the preview beside it](pictures/pages.png)

The **preview** on the right shows the page as your users will see it. It changes while you type.

### Step 4: Look at the whole installer

Press **Preview** in the toolbar, or the F5 key. Use the arrows below the page to go through the installer from the first page to the last. Nothing is installed: this is only a preview. Press **Preview** again to go back.

### Step 5: Build the installer

Press **Build** in the toolbar. Alpaca Studio saves your changes and builds the installer. The result shows where it is.

![The finished installer](pictures/build.png)

### Step 6: Try it

Press **Start it**. This starts the real installer, so it really installs the example on your Amiga. Follow the pages to the end.

![An installer that was built with Alpaca Studio](pictures/installer.png)

To remove the example again, delete the drawer that it was installed in. The installer says so too, because everything is in that drawer. A package that puts something elsewhere gets an **Uninstall** icon.

That's all. For your own program, start again with **New...** and choose the drawer that contains your program in step 2.

## The window

![The window of Alpaca Studio](pictures/window.png)

- **The toolbar** at the top has the actions that you need most: New, Open, Save, Undo, Redo, Check, Build, Preview, Tree and Unpack. If you point at a button, a short help text appears.
- **The settings** on the left are the chapters of your package. Click one to see its settings in the middle.
- **The preview** on the right shows the pages of the installer. The arrows below it go from page to page.
- **The last line** tells you if something is missing. "The settings are complete" means that you can build.

You can undo every step with **Undo**, also after saving.

These are the settings. A simple program only needs the first three.

| Settings | What they are for |
|---|---|
| Program | The program's name and version, and where it is installed |
| Files | What is installed, and what the user can choose |
| Pages | The welcome text, your licence, questions and the last page |
| Licences | Licences of other people's code in your program |
| Pictures and icons | A banner for the installer, and icons for the drawer and the programs |
| Requirements | Libraries, files and memory that your program needs |
| Updating | Older installations, and files that belong to the user |
| System | Assigns, lines in startup files, variables, text files and Shell commands |
| Workbench | The context menu, AmiDock and web addresses |
| Languages | Translations of your texts and pages |
| Script | Advanced: for what the other settings can't do |
| Check and build | Finding missing files, and building the installer |
| All settings | Advanced: the settings file itself |

## Adding your files

Open **Files** in the list on the left.

![The files of a package](pictures/files.png)

### Adding files and drawers

- **Add files...** adds single files.
- **Batch...** adds a whole drawer and everything in it. This is the easiest way for most programs. If you add files to that drawer later, the next installer has them, too.

Alpaca Studio only reads your files. It never changes them.

### Where files go

Each entry has a setting **To**. If it is empty, the files go to the program's own drawer, which is right for most files.

If Alpaca Studio recognises a file that has a usual place on AmigaOS, it suggests that place. For a library, for example, it offers the button "Use LIBS:".

### Special drawers

You can install files anywhere on the system volume `SYS:`. Some drawers are special, because AmigaOS or all other programs use the files in them. These are `C`, `Classes`, `Devs`, `Kickstart`, `L`, `Libs`, `S`, `SObjs` and `System`, and the top level of `SYS:` itself.

If your package puts files there, the installer shows them to the user and asks for permission. This happens automatically, on one page with all of these drawers. If the user doesn't agree, nothing is installed. So put a file there only if your program really needs it.

### Files for some Amigas

Not every Amiga has the same processor. If you have a faster version of your program for AltiVec, or a library for the A1222, put all versions into one installer:

1. Add the usual version, for all Amigas.
2. Add the special version to the same place, with the same name.
3. Select the special version, and tick the Amigas that it is for under **Only for**.

Each Amiga then gets the version that fits. If you tick nothing, a file is for all Amigas. Above the preview you can choose which Amiga it shows.

### Optional parts

A **component** is a part of your package that the user can leave out, for example extra levels or a manual. Press **Add** beside the list of components, give the new component a name, and add its files. "Always installed" is for the parts that nobody can leave out, such as the program itself.

## Designing the pages

Open **Pages** in the list on the left. There are five kinds of pages:

| Kind | What it is for |
|---|---|
| Text | A welcome, or anything that the user should know before the installation |
| Licence | Your licence. You decide whether the user has to agree to it |
| Questions | Text fields, yes or no, or a list of choices. The installer can write the answers into your program's settings |
| Under the progress bar | Something to read while the files are installed |
| Last page | What to do next, for example how to start the program |

Alpaca adds the other pages automatically: for the components, the drawer and the installation.

### Formatting text

A page can have headings, bold text, lists, links and pictures. You type them like this:

| You type | It becomes |
|---|---|
| `# Title` | A large heading |
| `## Heading` | A smaller heading |
| `**bold**` | Bold text |
| `*italic*` | Italic text |
| `- one` | A line of a list |
| `[our page](https://example.org)` | A link to a web page |
| `![](picture.png)` | A PNG picture, from the drawer of the package |

### Everything that can happen

An installation doesn't always go the same way: a library may be missing, or an older version may be there. **Tree** in the toolbar shows all of these cases in one picture. Point at a box to read about it, and double-click a box to see its page.

![The decision tree](pictures/tree.png)

You don't have to do anything for these cases, because Alpaca handles them. The tree helps you to see what your users will see.

## Checking and testing

### Finding missing files

Press **Check** in the toolbar. Alpaca Studio looks into your programs, and lists the libraries and other files that they need but your package doesn't have. For each one, choose one of these:

- Add the file to your package, if its licence allows it.
- Press **The user needs it**. The installer then checks for the file and tells the user if it is missing. In **Requirements** you can add a note that says where to get it.
- Press **It isn't needed**, if you know that your program works without it.

### Testing before a release

Your own Amiga already has everything that your program needs, so problems may not show there. If you can, test on a second Amiga or a freshly installed system:

1. Install the program, and start it.
2. Install it again. Your settings should stay.
3. Uninstall it, and look whether anything is left.

If an installation fails, everything is put back as it was. The installer then writes a report into `RAM:`, with a name that ends in `-problem.txt`. Ask your users for this file if they tell you about a problem.

## Releasing your program

### Before the first release

- **Identifier:** updates and uninstalling need it, so it must be unique, and it must never change. Write a web address that belongs to you backwards, and add the program's name. If your page is `github.com/anna`, use `com.github.anna.myprogram`.
- **Version:** use a new and higher number for each release.
- **Licence:** say what people may do with your program. If you use other people's code, add its licence in **Licences**.
- **Drawer:** the name of the drawer that is created for the program.

### The files that you build

| File | What it is for |
|---|---|
| `Install_My_Program` | The installer. It is complete, and this one file is enough |
| `My-Program-1.0-Install.lha` | An archive with the installer and its icon. Use this for downloads, and for OS4Depot |

A file that comes from the internet without an archive can lose its icon and its protection bits, so users can't always double-click it. The archive avoids this. You choose what is built in **Program**. With "Also in the .lha" you can put more files into the archive, for example a text that people can read before they install.

### Updates with AmiUpdate

Tick **Updates with AmiUpdate** in **Program**, and the archive also gets the script `AutoInstall`. AmiUpdate runs it, and the installer updates the program where it is installed, without any question.

In your program's entry in AmiUpdate's database, give `APPDIR:MyProgram` as its path, with the name of your program's file. It leads to where the user last started the program, also after its drawer was moved. Only something in the system's own drawers, such as `C:` or `LIBS:`, gets its real path.

If the user has to agree to something, AmiUpdate can't do that. This is so for files in special drawers such as `LIBS:`, for assigns, and for lines in startup files. Then the archive gets no `AutoInstall`, and AmiUpdate gives the archive to the user, who installs it by hand. Studio says so under the tick box.

### Lines in startup files

In **System** you can add lines to `S:User-Startup`, `S:Network-Startup` and `S:Startup-Sequence`. Most programs need only the first one, or none.

A wrong line in `S:Startup-Sequence` can keep the user's Amiga from starting. So the installer shows the lines of `S:Network-Startup` and `S:Startup-Sequence`, and the user has to agree. The old file is kept beside the new one, with `.before-alpaca` at the end of its name. In `S:Startup-Sequence` you say which line yours goes before or after. If the user's file doesn't have that line exactly once, the installer doesn't change it, and the last page shows your line.

### Releasing a new version

1. Open the package. **History** in the menu "Project" has the last ones.
2. Change the version in **Program**.
3. Put the new files where the old ones were.
4. Press **Build**.

The new installer finds the old version by its identifier and updates it. Files that the user changed are kept.

## What your users see

- **Installing:** a double-click starts the installer. Your users read your pages, choose a drawer, and press **Install**. Nothing is changed before that.
- **Updating:** they start the new installer. It finds the installed program and suggests an update.
- **Repairing:** they start the same installer again. If installed files were changed or damaged, it offers to put them back.
- **Uninstalling:** they double-click the **Uninstall** icon in the program's drawer. It is there if your package puts something outside its drawer and has an icon for the drawer. They can also start `SYS:Alpaca/Alpaca`. It lists everything that was installed with Alpaca. Uninstalling deletes the program's drawer with everything in it, also files that the user put there. The window says so before, names those files, and tells the user to copy what they want to keep. They can also leave the drawer and delete it themselves later. If you named your program's settings and saved games in **Updating**, it offers to copy them to another place.
- **Changes made by a script:** lines that your script added to other files are taken out, unless somebody has changed them since. Lines that it changed or removed stay as they are, and the user is told.
- **Programs that are only in their own drawer:** if your package puts nothing outside the program's drawer, it has no uninstaller and no Uninstall icon. The installer has a page that tells the user to delete the drawer. If you named settings and saved games in **Updating**, this page lists them, so that the user can copy them first. A package with a script or with commands always has an uninstaller.
- **What else is removed:** for each thing outside the program's drawer, such as a library, a variable or an entry in AmiDock, you can choose in its form what uninstalling does with it: remove it, ask the user, or keep it. Write a reason, because the user reads it beside the question. In **Updating** you can also list files and drawers that your program or an older version made. The user sees all of this in one list and ticks what should go.
- **Unpacking:** the button **Unpack...** gets the files out without installing them. A text file, `Manual installation.txt`, then explains where each file belongs.

The first installer creates the drawer `SYS:Alpaca`. It contains the records that are needed for updating and uninstalling.

## Templates

A **template** is a starting point for a new package. Alpaca Studio has one for each kind of software: for example for a game, for a Shell command, and for a library.

- To use one, choose **Open template...** in the menu "Project".
- To keep your own package as a template, choose **Save as template...**

The templates are in the drawer `Templates`, beside Alpaca Studio.

Two finished examples are in the drawer `Examples`. Open `weather/alpaca.toml` to see a package with questions and a translation, and `pages/alpaca.toml` for one with pictures.

## Questions and answers

### Alpaca Studio doesn't start

If a message says that Alpaca needs `clib4.library`, this library is missing or too old. [Before you start](#before-you-start) says where to get it. After you install a newer version, restart the Amiga.

### The text is too small or too large

On AmigaOS, Alpaca Studio uses the font and the size that you chose for the screen in the preferences program `Font`, in the drawer `Prefs`. Quit Alpaca Studio, change the font there, and start Alpaca Studio again. If it can't use the font, it takes its own in the same size. The preview always shows the standard font, because your users may have other settings.

### Do my users need Alpaca Studio or clib4.library?

No. Each installer is complete.

### May I use it for commercial software?

Yes. Alpaca Studio is under the MIT licence. You can choose any licence for your own program.

### Can I change an installer after I built it?

Change the package and build again. The installer itself can't be changed.

### I only have an old installer, and want its files

Choose **Unpack an installer...** in the menu "Project". It gets the files out of any installer that was built with Alpaca.

### Someone released my program without Alpaca before. Can the installer update it?

Yes. Open **Updating**, switch on "Look for an installation made without Alpaca", and enter the name of the program. The installer then looks for it and suggests to update it.

### Why does the installer ask about a special drawer?

A file in such a drawer can affect the whole Amiga. The user decides whether to allow it. A package can't switch this question off.

### Building takes a long time

Alpaca compresses your files as much as possible, and this takes time for large programs. You can go on using Alpaca Studio meanwhile. **Stop** in the last line ends it.

## Words used in this guide

| Word | Meaning |
|---|---|
| Package | The drawer with your settings, texts and pictures. You work on this |
| Installer | The finished file that you give to your users |
| `alpaca.toml` | The file with the settings of a package. Alpaca Studio writes it for you |
| Component | A part of the package that can be optional |
| Identifier | The unique name of your program, such as `com.github.anna.myprogram` |
| Template | A starting point for a new package |
| Assign | A short name for a drawer, such as `LIBS:` |
| Protection bits | What AmigaOS allows for a file, for example whether it can be started. Alpaca sets them for you |

## For experts: the Shell

The command `alpaca` does the same without a window. This is useful for scripts:

    alpaca new MyGame game
    alpaca build MyGame/alpaca.toml

The first line starts a package from the template "game". The second one builds its installer. Enter `alpaca` alone to see all commands.

Your installers can be used from the Shell, too. An installer that puts files into special drawers needs the word `AGREE` there, because it can't ask:

    Install_MyGame TO Work:Games/MyGame AGREE

`AGREE` also counts for lines in `S:Network-Startup` and `S:Startup-Sequence`. `NOSTARTUP` installs the program without these lines. `UPDATE` only updates a program that is installed already.

[The settings file](../README.md#using-alpaca) explains every line of `alpaca.toml`, and [Scripts](../docs/SCRIPTS.md) explains how to add your own steps to an installation.

## Removing Alpaca Studio

Double-click the **Uninstall** icon in its drawer. It deletes the drawer with everything in it. If you made templates of your own, let it copy them to another place first. On Windows, delete the folder. The packages and installers that you made elsewhere are never touched.

## Licence

Copyright (c) 2026 Richard Gibbs. Alpaca Studio is under the MIT licence. The text is in the file `LICENSE`. Alpaca Studio contains software by other people. The files whose names begin with `LICENCES` list it with its licences, and so does **About...** in the menu "Project".

The source code is on GitHub: [github.com/derfsss/alpaca](https://github.com/derfsss/alpaca).

## Gifts

Alpaca Studio is free. If you would like to send a gift, please use [paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
