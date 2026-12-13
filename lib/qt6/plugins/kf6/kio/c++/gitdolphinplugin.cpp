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
#include <QFileInfo>

#ifdef TOGIT_CONFIG_AVAILABLE
extern "C" {
#include "togit_config.h"
}
#endif

class GitDolphinPlugin : public KAbstractFileItemActionPlugin {
    Q_OBJECT

public:
    GitDolphinPlugin(QObject* parent, const QList<QVariant>& args);
    ~GitDolphinPlugin() override;

    QList<QAction*> actions(const KFileItemListProperties& fileItemInfos, QWidget* parentWidget) override;

private slots:
    void onActionTriggered(const QString& cmd, const QString& path);

private:
    QString m_path;
    bool m_hasGit = false;
    bool m_isDir = false;

#ifdef TOGIT_CONFIG_AVAILABLE
    ConfigHandle* m_configHandle = nullptr;
    int m_menuStyle = 1; // 0=flat, 1=categorized
    QString m_groupName;
#endif

    // Helper methods for context detection
    bool isInGitRepo(const QString& path) const;
    bool isRepoRoot(const QString& path) const;

    // Menu building helpers
    QAction* createAction(const char* name, const QString& cmd, const char* icon, QWidget* parentWidget);
    QMenu* createSubMenu(const char* name, const char* icon, QWidget* parentWidget);
    void addAction(QMenu* menu, const char* name, const QString& cmd, const char* icon, QWidget* parentWidget);

    // Menu section builders
    void addRepositoryActions(QMenu* menu, QWidget* parentWidget);
    void addStashActions(QMenu* menu, QWidget* parentWidget);
    void addBranchActions(QMenu* menu, QWidget* parentWidget);
    void addSettingsActions(QMenu* menu, QWidget* parentWidget);

    // Config-driven menu building
    void loadConfig();
    bool isActionVisible(const char* actionName) const;
    const char* getToolPath(int tool) const;
    int getMenuStyle() const;
    QString getActionCommand(const char* actionId) const;
    QString convertPathToWindows(const QString& path) const;
    void showError(const QString& message) const;
};

GitDolphinPlugin::GitDolphinPlugin(QObject* parent, const QList<QVariant>& args)
: KAbstractFileItemActionPlugin(parent) {
    Q_UNUSED(args);
    loadConfig();
}

GitDolphinPlugin::~GitDolphinPlugin() {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        togit_config_free(m_configHandle);
    }
#endif
}

void GitDolphinPlugin::loadConfig() {
#ifdef TOGIT_CONFIG_AVAILABLE
    m_configHandle = togit_config_load();
    if (m_configHandle) {
        m_menuStyle = togit_config_get_menu_style(m_configHandle);
        char* groupName = togit_config_get_group_name(m_configHandle);
        if (groupName) {
            m_groupName = QString::fromUtf8(groupName);
            togit_config_free_string(groupName);
        }
        qDebug() << "togit.ai: Config loaded, menuStyle=" << (m_menuStyle == 0 ? "flat" : "categorized") << "groupName=" << m_groupName;
    } else {
        qWarning() << "togit.ai: Failed to load config, using defaults";
        m_menuStyle = 1; // categorized default
    }
#else
    qWarning() << "togit.ai: togit-config library not available, using defaults";
    m_menuStyle = 1;
#endif
}

bool GitDolphinPlugin::isActionVisible(const char* actionName) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        // Map action names to indices
        static const struct { const char* name; int index; } actionMap[] = {
            {"init", 0}, {"clone", 1}, {"open", 2}, {"fetch", 3}, {"status", 4},
            {"log", 5}, {"commit", 6}, {"pull", 7}, {"push", 8}, {"diff", 9},
            {"repostatus", 10}, {"rebase", 11}, {"stash list", 12}, {"stash push", 13},
            {"stash pop", 14}, {"stash drop", 15}, {"stash apply", 16}, {"branch", 17},
            {"merge", 18}, {"cherrypick", 19}, {"gitignore", 20}, {"remove", 21},
            {"config", 22}, {"revisiongraph", 23}, {"about", 24}, {"settings", 25}
        };

        for (const auto& entry : actionMap) {
            if (strcmp(actionName, entry.name) == 0) {
                return togit_config_is_action_visible(m_configHandle, entry.index);
            }
        }
    }
#endif
    return true; // Default: visible
}

const char* GitDolphinPlugin::getToolPath(int tool) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        const char* path = togit_config_get_tool_path(m_configHandle, tool);
        return path;
    }
#endif
    return nullptr;
}

int GitDolphinPlugin::getMenuStyle() const {
    return m_menuStyle;
}

QString GitDolphinPlugin::getActionCommand(const char* actionId) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        char* cmd = togit_config_get_action_command(m_configHandle, actionId);
        if (cmd) {
            QString result = QString::fromUtf8(cmd);
            togit_config_free_string(cmd);
            return result;
        }
    }
#endif
    return QString();
}

QString GitDolphinPlugin::convertPathToWindows(const QString& path) const {
    QProcess winepath;
    winepath.start("winepath", QStringList() << "-w" << path);
    if (winepath.waitForFinished(5000)) {
        QString result = QString::fromUtf8(winepath.readAllStandardOutput()).trimmed();
        if (!result.isEmpty()) {
            return result;
        }
    }
    return QString();
}

void GitDolphinPlugin::showError(const QString& message) const {
    const QString logPath = QDir::homePath() + "/.config/togit.ai/logs/error.log";
    QDir().mkpath(QFileInfo(logPath).absolutePath());
    QFile logFile(logPath);
    if (logFile.open(QIODevice::Append | QIODevice::Text)) {
        QTextStream out(&logFile);
        out << QDateTime::currentDateTime().toString(Qt::ISODate) << " ERROR: " << message << "\n";
        logFile.close();
    }
    qWarning() << "togit.ai ERROR:" << message << "(logged to" << logPath << ")";
    QProcess::startDetached("notify-send", QStringList() << "-u" << "critical" << "togit.ai Error" << message);
}

bool GitDolphinPlugin::isInGitRepo(const QString& path) const {
    QDir dir(path);
    while (!dir.path().isEmpty() && dir.path() != "/") {
        if (dir.exists(".git")) {
            return true;
        }
        dir.cdUp();
    }
    return false;
}

bool GitDolphinPlugin::isRepoRoot(const QString& path) const {
    QDir dir(path);
    return dir.exists(".git");
}

QAction* GitDolphinPlugin::createAction(const char* name, const QString& cmd, const char* icon, QWidget* parentWidget) {
    QAction* a = new QAction(QIcon::fromTheme(icon), i18n(name), parentWidget);
    connect(a, &QAction::triggered, this, [this, cmd]() { onActionTriggered(cmd, m_path); });
    return a;
}

QMenu* GitDolphinPlugin::createSubMenu(const char* name, const char* icon, QWidget* parentWidget) {
    QMenu* menu = new QMenu(i18n(name), parentWidget);
    menu->setIcon(QIcon::fromTheme(icon));
    return menu;
}

void GitDolphinPlugin::addAction(QMenu* menu, const char* name, const QString& cmd, const char* icon, QWidget* parentWidget) {
    if (!isActionVisible(name)) {
        return;
    }
    QAction* a = createAction(name, cmd, icon, parentWidget);
    menu->addAction(a);
}

void GitDolphinPlugin::addRepositoryActions(QMenu* menu, QWidget* parentWidget) {
    if (m_isDir && isRepoRoot(m_path)) {
        addAction(menu, "Open Repo", "open", "folder-open", parentWidget);
    }
    menu->addSeparator();
    addAction(menu, "Fetch", "fetch", "mail-receive", parentWidget);
    addAction(menu, "Status", "status", "view-refresh", parentWidget);
    addAction(menu, "Log (gitk)", "log", "preferences-system-log", parentWidget);
    addAction(menu, "Log (tortoise)", "tortoiselog", "preferences-log", parentWidget);
    addAction(menu, "Commit", "commit", "document-save", parentWidget);
    addAction(menu, "Pull", "pull", "go-down", parentWidget);
    addAction(menu, "Push", "push", "go-up", parentWidget);
    if (!m_isDir) {
        addAction(menu, "Diff", "diff", "text-x-generic", parentWidget);
    } else {
        addAction(menu, "Diff", "repostatus", "view-refresh", parentWidget);
    }
    addAction(menu, "Rebase", "rebase", "edit-redo", parentWidget);
}

void GitDolphinPlugin::addStashActions(QMenu* menu, QWidget* parentWidget) {
    addAction(menu, "Stash List", "stash list", "view-history", parentWidget);
    addAction(menu, "Stash Push", "stash push", "list-add", parentWidget);
    addAction(menu, "Stash Pop", "stash pop", "go-previous", parentWidget);
    addAction(menu, "Stash Drop", "stash drop", "edit-delete", parentWidget);
    addAction(menu, "Stash Apply", "stash apply", "edit-paste", parentWidget);
}

void GitDolphinPlugin::addBranchActions(QMenu* menu, QWidget* parentWidget) {
    addAction(menu, "Branch/Tag", "branch", "bookmark-new", parentWidget);
    addAction(menu, "Merge", "merge", "branch", parentWidget);
    addAction(menu, "Cherry Pick", "cherrypick", "edit-copy", parentWidget);
}

void GitDolphinPlugin::addSettingsActions(QMenu* menu, QWidget* parentWidget) {
    addAction(menu, "Settings", "settings", "configure", parentWidget);
    addAction(menu, "Revision Graph", "revisiongraph", "view-statistics", parentWidget);
    if (!m_isDir) {
        addAction(menu, "Delete", "remove", "edit-delete", parentWidget);
        addAction(menu, "Add to .gitignore", "gitignore", "document-properties", parentWidget);
    }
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
    QFileInfo fileInfo(m_path);
    m_isDir = fileInfo.isDir();
    m_hasGit = isInGitRepo(m_path);

    QMenu* mainMenu = new QMenu(i18n("togit.ai"), parentWidget);
    mainMenu->setIcon(QIcon::fromTheme("FB81_TortoiseGitProc.0"));

    // Determine target menu for actions (group or main)
    QMenu* targetMenu = mainMenu;
#ifdef TOGIT_CONFIG_AVAILABLE
    if (!m_groupName.isEmpty()) {
        QMenu* groupMenu = createSubMenu(m_groupName.toStdString().c_str(), "FB81_TortoiseGitProc.0", parentWidget);
        mainMenu->addMenu(groupMenu);
        targetMenu = groupMenu;
    }
#endif

    int menuStyle = getMenuStyle();

    if (menuStyle == 1) { // categorized
        // Non-git folder: flat init/clone
        if (!m_hasGit && m_isDir) {
            addAction(targetMenu, "Init Here", "init", "clone-3", parentWidget);
            addAction(targetMenu, "Clone", "clone", "clone-3", parentWidget);
        }

        if (m_hasGit) {
            // Build menus dynamically from config
#ifdef TOGIT_CONFIG_AVAILABLE
            if (m_configHandle) {
                int groupCount = togit_config_get_menu_groups_count(m_configHandle);
                for (int g = 0; g < groupCount; g++) {
                    char* groupName = togit_config_get_menu_group_name(m_configHandle, g);
                    if (!groupName) continue;
                    QString gName = QString::fromUtf8(groupName);
                    togit_config_free_string(groupName);

                    // Stash/Branch only for folders
                    if ((gName == "Stash" || gName == "Branch") && !m_isDir) continue;

                    QMenu* subMenu = createSubMenu(gName.toStdString().c_str(), "package-x-generic", parentWidget);
                    int actionCount = togit_config_get_menu_group_action_count(m_configHandle, gName.toUtf8().constData());
                    for (int a = 0; a < actionCount; a++) {
                        char* actionId = togit_config_get_menu_group_action(m_configHandle, gName.toUtf8().constData(), a);
                        if (!actionId) continue;
                        QString aid = QString::fromUtf8(actionId);
                        togit_config_free_string(actionId);

                        if (!isActionVisible(aid.toUtf8().constData())) continue;

                        // Map action ID to display name + icon
                        struct ActionInfo { const char* name; const char* icon; };
                        static const struct { const char* id; const char* name; const char* icon; } actionMap[] = {
                            {"init", "Init Here", "clone-3"}, {"clone", "Clone", "clone-3"},
                            {"open", "Open Repo", "folder-open"}, {"fetch", "Fetch", "mail-receive"},
                            {"status", "Status", "view-refresh"}, {"log", "Log (gitk)", "preferences-system-log"},
                            {"tortoiselog", "Log (tortoise)", "preferences-log"},
                            {"commit", "Commit", "document-save"}, {"pull", "Pull", "go-down"},
                            {"push", "Push", "go-up"}, {"diff", "Diff", "text-x-generic"},
                            {"repostatus", "Diff", "view-refresh"}, {"rebase", "Rebase", "edit-redo"},
                            {"stash list", "Stash List", "view-history"}, {"stash push", "Stash Push", "list-add"},
                            {"stash pop", "Stash Pop", "go-previous"}, {"stash drop", "Stash Drop", "edit-delete"},
                            {"stash apply", "Stash Apply", "edit-paste"}, {"branch", "Branch/Tag", "bookmark-new"},
                            {"merge", "Merge", "branch"}, {"cherrypick", "Cherry Pick", "edit-copy"},
                            {"gitignore", "Add to .gitignore", "document-properties"}, {"remove", "Delete", "edit-delete"},
                            {"config", "Config", "configure"}, {"revisiongraph", "Revision Graph", "view-statistics"},
                            {"about", "About", "help-about"}, {"settings", "Settings", "configure"}
                        };

                        const char* displayName = aid.toUtf8().constData();
                        const char* icon = "application-x-executable";
                        for (const auto& entry : actionMap) {
                            if (strcmp(aid.toUtf8().constData(), entry.id) == 0) {
                                displayName = entry.name;
                                icon = entry.icon;
                                break;
                            }
                        }

                        // Special: open only at repo root, remove/gitignore only for files
                        if (aid == "open" && !(m_isDir && isRepoRoot(m_path))) continue;
                        if ((aid == "remove" || aid == "gitignore") && m_isDir) continue;
                        if (aid == "diff" && m_isDir) {
                            // use repostatus instead for directories - skip diff, handled by repostatus
                        }

                        addAction(subMenu, displayName, aid, icon, parentWidget);
                    }
                    targetMenu->addMenu(subMenu);
                }
            } else
#endif
            {
                // Fallback: hardcoded groups
                QMenu* repoMenu = createSubMenu("Repository", "package-x-generic", parentWidget);
                addRepositoryActions(repoMenu, parentWidget);
                targetMenu->addMenu(repoMenu);
                if (m_isDir) {
                    QMenu* stashMenu = createSubMenu("Stash", "package-x-generic", parentWidget);
                    addStashActions(stashMenu, parentWidget);
                    targetMenu->addMenu(stashMenu);
                    QMenu* branchMenu = createSubMenu("Branch", "bookmark-new", parentWidget);
                    addBranchActions(branchMenu, parentWidget);
                    targetMenu->addMenu(branchMenu);
                }
                QMenu* settingsMenu = createSubMenu("Settings", "configure", parentWidget);
                addSettingsActions(settingsMenu, parentWidget);
                targetMenu->addMenu(settingsMenu);
            }
        }
    } else { // flat
        // Flat menu (original style but with all actions)
        if (!m_hasGit && m_isDir) {
            addAction(targetMenu, "Init Here", "init", "clone-3", parentWidget);
            addAction(targetMenu, "Clone", "clone", "clone-3", parentWidget);
        }

        if (m_hasGit) {
            if (m_isDir && isRepoRoot(m_path)) {
                addAction(targetMenu, "Open Repo", "open", "folder-open", parentWidget);
            }
            addAction(targetMenu, "Fetch", "fetch", "mail-receive", parentWidget);
            addAction(targetMenu, "Status", "status", "view-refresh", parentWidget);
            addAction(targetMenu, "Log (gitk)", "log", "preferences-system-log", parentWidget);
            addAction(targetMenu, "Log (tortoise)", "tortoiselog", "preferences-log", parentWidget);
            addAction(targetMenu, "Commit", "commit", "document-save", parentWidget);
            addAction(targetMenu, "Pull", "pull", "go-down", parentWidget);
            addAction(targetMenu, "Push", "push", "go-up", parentWidget);
            
            if (!m_isDir) {
                addAction(targetMenu, "Diff", "diff", "text-x-generic", parentWidget);
            } else {
                addAction(targetMenu, "Diff", "repostatus", "view-refresh", parentWidget);
            }
            
            addAction(targetMenu, "Rebase", "rebase", "edit-redo", parentWidget);

            if (m_isDir) {
                addAction(targetMenu, "Stash List", "stash list", "view-history", parentWidget);
                addAction(targetMenu, "Stash Push", "stash push", "list-add", parentWidget);
                addAction(targetMenu, "Stash Pop", "stash pop", "go-previous", parentWidget);
                addAction(targetMenu, "Stash Drop", "stash drop", "edit-delete", parentWidget);
                addAction(targetMenu, "Stash Apply", "stash apply", "edit-paste", parentWidget);
                
                addAction(targetMenu, "Branch/Tag", "branch", "bookmark-new", parentWidget);
                addAction(targetMenu, "Merge", "merge", "branch", parentWidget);
                addAction(targetMenu, "Cherry Pick", "cherrypick", "edit-copy", parentWidget);
            }

            addAction(targetMenu, "Settings", "settings", "configure", parentWidget);
            addAction(targetMenu, "Revision Graph", "revisiongraph", "view-statistics", parentWidget);
            
            if (!m_isDir) {
                addAction(targetMenu, "Delete", "remove", "edit-delete", parentWidget);
                addAction(targetMenu, "Add to .gitignore", "gitignore", "document-properties", parentWidget);
            }
            addAction(mainMenu, "About", "about", "help-about", parentWidget);
        }
    }

    // Also show Settings action for non-git directories (flat style)
    if (!m_hasGit && m_isDir && menuStyle == 0) {
        addAction(targetMenu, "Settings", "settings", "configure", parentWidget);
    }

    if (!mainMenu->actions().isEmpty()) {
        QAction* menuAction = mainMenu->menuAction();
        menuAction->setIcon(QIcon::fromTheme("FB81_TortoiseGitProc.0"));
        actionList.append(menuAction);
    } else {
        delete mainMenu;
    }

    return actionList;
}

void GitDolphinPlugin::onActionTriggered(const QString& cmd, const QString& path) {
    // Check if this action has a configured command template
    QString actionCmd = getActionCommand(cmd.toUtf8().constData());
    
    if (!actionCmd.isEmpty()) {
        // Get tool path for {toolPath} placeholder
        QString toolPath;
        if (cmd == "revisiongraph" || cmd == "tortoiselog") {
            const char* tp = getToolPath(2); // 2 = revisiongraph
            if (tp) {
                toolPath = QString::fromUtf8(tp);
            }
        }
        
        // Validate tool path
        if (toolPath.isEmpty()) {
            showError(QString("%1: toolPaths.%1 not configured").arg(cmd));
            return;
        }
        
        // Convert path to Windows path
        QString winPath = convertPathToWindows(path);
        if (winPath.isEmpty()) {
            showError(QString("%1: failed to convert path for Wine").arg(cmd));
            return;
        }
        
        // Substitute placeholders, shell-quoted: toolPath contains spaces
        // ("Program Files") and winPath contains backslashes, both of which
        // an unquoted `sh -c` command would split/mangle.
        auto shellQuote = [](const QString& s) {
            return QStringLiteral("'") + QString(s).replace("'", QStringLiteral("'\\''")) + QStringLiteral("'");
        };
        QString finalCmd = actionCmd;
        finalCmd.replace("{toolPath}", shellQuote(toolPath));
        finalCmd.replace("{path}", shellQuote(winPath));
        
        qDebug() << "togit.ai executing command template:" << finalCmd;

        // Run captured (not detached) so a failing command cannot fail silently:
        // non-zero exit / start failure -> showError() notifies the user and logs
        // to ~/.config/togit.ai/logs/error.log
        auto* proc = new QProcess(this);
        proc->setWorkingDirectory(path);
        auto* output = new QString();
        connect(proc, &QProcess::readyRead, proc, [proc, output]() {
            *output += QString::fromUtf8(proc->readAll());
            *output += QString::fromUtf8(proc->readAllStandardError());
        });
        connect(proc, &QProcess::finished, this, [this, proc, output, cmd, finalCmd](int exitCode, QProcess::ExitStatus status) {
            *output += QString::fromUtf8(proc->readAll());
            *output += QString::fromUtf8(proc->readAllStandardError());
            if (status != QProcess::NormalExit || exitCode != 0) {
                QString err = output->trimmed();
                if (err.size() > 1500) err = err.right(1500);
                showError(QString("%1 failed (exit %2): %3\n%4")
                              .arg(cmd).arg(exitCode).arg(finalCmd, err.isEmpty() ? QStringLiteral("(no output)") : err));
            }
            delete output;
            proc->deleteLater();
        });
        connect(proc, &QProcess::errorOccurred, this, [this, proc, output, cmd, finalCmd](QProcess::ProcessError error) {
            if (error == QProcess::FailedToStart) {
                showError(QString("%1 failed to start: %2\ncommand: %3").arg(cmd, proc->errorString(), finalCmd));
                delete output;
                proc->deleteLater();
            }
        });
        proc->start("sh", QStringList() << "-c" << finalCmd);
        bool started = proc->waitForStarted(5000);
        qDebug() << "togit.ai started:" << started << "cmd:" << finalCmd << "workDir:" << path;
        
        // Log to file
        QString logPath = QDir::homePath() + "/.local/share/togit.ai/plugin.log";
        QDir().mkpath(QFileInfo(logPath).absolutePath());
        QFile logFile(logPath);
        if (logFile.open(QIODevice::Append | QIODevice::Text)) {
            QTextStream out(&logFile);
            out << QDateTime::currentDateTime().toString(Qt::ISODate) 
                << " plugin: cmd=" << cmd << " path=" << path 
                << " template=" << actionCmd
                << " finalCmd=" << finalCmd
                << " workDir=" << path << " started=" << started << "\n";
            logFile.close();
        }
        return;
    }
    
    // Fallback: call togit.ai wrapper (for other actions)
    QStringList args = cmd.split(' ', Qt::SkipEmptyParts);
    args.append(path);
    QString togitCmd = qEnvironmentVariable("TOGIT_CMD", "togit.ai");
    qDebug() << "togit.ai onActionTriggered:" << cmd << "path:" << path << "togitCmd:" << togitCmd;
    
    QFileInfo fi(path);
    QString workDir = fi.isFile() ? fi.absolutePath() : path;
    
    bool started = QProcess::startDetached(togitCmd, args, workDir);
    qDebug() << "togit.ai started:" << started << "cmd:" << togitCmd << "args:" << args << "workDir:" << workDir;
    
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