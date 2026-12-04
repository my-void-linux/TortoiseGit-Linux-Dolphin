/*
 *    Dynamic Git Dolphin Plugin
 *    This plugin dynamically displays context menu options in KDE's Dolphin file manager
 *    based on whether a .git directory exists and what files are selected.
 */

#include <KAbstractFileItemActionPlugin>
#include <KLocalizedString>
#include <KFileItemListProperties>
#include <KPluginFactory>
#include <QAction>
#include <QDir>
#include <QDebug>
#include <QIcon>
#include <QMenu>
#include <QProcess>
#include <QWidget>
#include <QFile>
#include <QTextStream>
#include <QDateTime>

class GitDolphinPlugin : public KAbstractFileItemActionPlugin {
    Q_OBJECT

public:
    GitDolphinPlugin(QObject* parent, const QList<QVariant>& args);
    ~GitDolphinPlugin() override = default;

    QList<QAction*> actions(const KFileItemListProperties& fileItemInfos, QWidget* parentWidget) override;

private slots:
    void onActionTriggered(const QString& cmd, const QString& path);

private:
    QString m_path;
};

GitDolphinPlugin::GitDolphinPlugin(QObject* parent, const QList<QVariant>& args)
: KAbstractFileItemActionPlugin(parent) {
    Q_UNUSED(args);
}

QList<QAction*> GitDolphinPlugin::actions(const KFileItemListProperties& fileItemInfos, QWidget* parentWidget) {
    QList<QAction*> actionList;

    if (fileItemInfos.urlList().size() != 1) {
        return actionList;
    }

    const QUrl url = fileItemInfos.urlList().first();
    if (!url.isLocalFile()) {
        return actionList;
    }

    m_path = url.toLocalFile();
    QDir dir(m_path);
    bool hasGit = dir.exists(".git");
    bool isDir = fileItemInfos.isDirectory();

    QMenu* menu = new QMenu(i18n("togit.ai"), parentWidget);
    menu->setIcon(QIcon::fromTheme("FB81_TortoiseGitProc.0"));

    auto addAction = [&](const char* name, const char* cmd, const char* icon) {
        QAction* a = new QAction(QIcon::fromTheme(icon), i18n(name), parentWidget);
        connect(a, &QAction::triggered, this, [this, cmd]() { onActionTriggered(cmd, m_path); });
        menu->addAction(a);
    };

    if (!hasGit && isDir) {
        addAction("Init Here", "init", "clone-3");
        addAction("Clone", "clone", "clone-3");
    }

    if (hasGit || !isDir) {
        addAction("About", "about", "FB81_TortoiseGitProc.0");
        addAction("Status", "status", "menuupdate-3");
        addAction("Log", "log", "preferences-log");
        addAction("Commit", "commit", "menucommit-3");
        addAction("Pull", "pull", "pull1-4");
        addAction("Push", "push", "Push-3");
        if (!isDir) {
            addAction("Diff", "diff", "OneWayDiff");
        }
        addAction("Rebase", "rebase", "menurebase-2");
        addAction("Stash List", "reflog /ref:refs/stash", "status");
        addAction("Settings", "settings", "menusettings-4");
        addAction("Revision Graph", "revisiongraph", "menurevisiongraph-5");
        addAction("Remove (Keep Locally)", "remove", "menuskip-4");
    }

    if (!menu->actions().isEmpty()) {
        QAction* menuAction = menu->menuAction();
        menuAction->setIcon(QIcon::fromTheme("FB81_TortoiseGitProc.0"));
        actionList.append(menuAction);
    } else {
        delete menu;
    }

    return actionList;
}

void GitDolphinPlugin::onActionTriggered(const QString& cmd, const QString& path) {
    QStringList args = cmd.split(' ', Qt::SkipEmptyParts);
    // Pass the actual file path as second argument (command first, then path)
    args.append(path);
    // Allow override via env var, fallback to executable name (uses PATH)
    QString togitCmd = qEnvironmentVariable("TOGIT_CMD", "togit.ai");
    qDebug() << "togit.ai onActionTriggered:" << cmd << "path:" << path << "togitCmd:" << togitCmd;
    
    // Use directory as working dir (QProcess needs a dir, not file)
    QFileInfo fi(path);
    QString workDir = fi.isFile() ? fi.absolutePath() : path;
    
    bool started = QProcess::startDetached(togitCmd, args, workDir);
    qDebug() << "togit.ai started:" << started << "cmd:" << togitCmd << "args:" << args << "workDir:" << workDir;
    
    // Log to file for debugging from Dolphin
    QString logPath = QDir::homePath() + "/.local/share/togit.ai/plugin.log";
    QDir().mkpath(QFileInfo(logPath).absolutePath());
    QFile logFile(logPath);
    if (logFile.open(QIODevice::Append | QIODevice::Text)) {
        QTextStream out(&logFile);
        out << QDateTime::currentDateTime().toString(Qt::ISODate) 
            << " plugin: cmd=" << cmd << " path=" << path 
            << " togitCmd=" << togitCmd << " args=" << args.join(" ")
            << " workDir=" << workDir << " started=" << started << "\n";
        logFile.close();
    }
}

K_PLUGIN_CLASS_WITH_JSON(GitDolphinPlugin, "gitdolphinplugin.json")

#include "gitdolphinplugin.moc"
