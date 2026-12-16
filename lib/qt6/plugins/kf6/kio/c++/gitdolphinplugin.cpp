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
#include <QRegularExpression>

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
    QAction* createAction(const QString& name, const QString& cmd, const char* icon, QWidget* parentWidget);
    QMenu* createSubMenu(const char* name, const char* icon, QWidget* parentWidget);
    void addAction(QMenu* menu, const QString& name, const QString& cmd, const char* icon, QWidget* parentWidget);

    // Config-driven menu building
    void loadConfig();
    bool isActionVisible(const char* actionName) const;
    QString getToolPathByName(const char* key) const;
    QString getActionDisplayName(const char* actionId) const;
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
        // Hard failure, no fallback menu: surface the real load error.
        char* err = togit_config_last_error();
        QString errMsg = err ? QString::fromUtf8(err) : QStringLiteral("unknown error");
        if (err) togit_config_free_string(err);
        showError(QString("Failed to load config ~/.config/togit.ai/config.json: %1").arg(errMsg));
    }
#else
    qWarning() << "togit.ai: togit-config library not available";
    showError(QStringLiteral("togit-config library not available (built without TOGIT_CONFIG_AVAILABLE)"));
#endif
}

bool GitDolphinPlugin::isActionVisible(const char* actionName) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        // Visibility lives in the JSON actions catalogue (visible flag),
        // looked up by action ID — no ID table in code.
        return togit_config_is_action_visible_by_name(m_configHandle, actionName);
    }
#endif
    return true; // Default: visible
}

QString GitDolphinPlugin::getToolPathByName(const char* key) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        char* path = togit_config_get_tool_path_by_name(m_configHandle, key);
        if (path) {
            QString result = QString::fromUtf8(path);
            togit_config_free_string(path);
            return result;
        }
    }
#endif
    return QString();
}

// Display names come from the JSON `actions` catalogue, not code.
// Unlisted IDs fall back to the ID itself.
QString GitDolphinPlugin::getActionDisplayName(const char* actionId) const {
#ifdef TOGIT_CONFIG_AVAILABLE
    if (m_configHandle) {
        char* name = togit_config_get_action_name(m_configHandle, actionId);
        if (name) {
            QString result = QString::fromUtf8(name);
            togit_config_free_string(name);
            if (!result.isEmpty()) {
                return result;
            }
        }
    }
#endif
    return QString::fromUtf8(actionId);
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

QAction* GitDolphinPlugin::createAction(const QString& name, const QString& cmd, const char* icon, QWidget* parentWidget) {
    QAction* a = new QAction(QIcon::fromTheme(icon), i18n(name.toUtf8().constData()), parentWidget);
    connect(a, &QAction::triggered, this, [this, cmd]() { onActionTriggered(cmd, m_path); });
    return a;
}

QMenu* GitDolphinPlugin::createSubMenu(const char* name, const char* icon, QWidget* parentWidget) {
    QMenu* menu = new QMenu(i18n(name), parentWidget);
    menu->setIcon(QIcon::fromTheme(icon));
    return menu;
}

void GitDolphinPlugin::addAction(QMenu* menu, const QString& name, const QString& cmd, const char* icon, QWidget* parentWidget) {
    // Visibility is keyed by action ID (cmd), not the display name.
    if (!isActionVisible(cmd.toUtf8().constData())) {
        return;
    }
    QAction* a = createAction(name, cmd, icon, parentWidget);
    menu->addAction(a);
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

#ifdef TOGIT_CONFIG_AVAILABLE
    // No config -> hard failure already surfaced in loadConfig(); render no menu.
    if (!m_configHandle) {
        return actionList;
    }
#endif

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

    // About placement is user-configured via menus: if "about" appears in any
    // menu group it renders there (categorized style); otherwise it is added
    // top-level after the groups below (the default).
    bool aboutInMenus = false;

    if (menuStyle == 1) { // categorized
        // Non-git folder: flat init/clone
        if (!m_hasGit && m_isDir) {
            addAction(targetMenu, getActionDisplayName("init"), "init", "clone-3", parentWidget);
            addAction(targetMenu, getActionDisplayName("clone"), "clone", "clone-3", parentWidget);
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

                        if (aid == "about") aboutInMenus = true;

                        // Icons by action ID (code); display names come from
                        // the JSON actions catalogue via getActionDisplayName().
                        static const struct { const char* id; const char* icon; } iconMap[] = {
                            {"init", "clone-3"}, {"clone", "clone-3"},
                            {"open", "folder-open"}, {"fetch", "mail-receive"},
                            {"status", "view-refresh"}, {"log", "preferences-system-log"},
                            {"tortoiselog", "preferences-log"},
                            {"commit", "document-save"}, {"pull", "go-down"},
                            {"push", "go-up"}, {"diff", "text-x-generic"},
                            {"repostatus", "view-refresh"}, {"rebase", "edit-redo"},
                            {"stash list", "view-history"}, {"stash push", "list-add"},
                            {"stash pop", "go-previous"}, {"stash drop", "edit-delete"},
                            {"stash apply", "edit-paste"}, {"branch", "bookmark-new"},
                            {"merge", "branch"}, {"cherrypick", "edit-copy"},
                            {"gitignore", "document-properties"}, {"remove", "edit-delete"},
                            {"config", "configure"}, {"revisiongraph", "view-statistics"},
                            {"about", "help-about"}, {"settings", "configure"}
                        };

                        const char* icon = "application-x-executable";
                        for (const auto& entry : iconMap) {
                            if (strcmp(aid.toUtf8().constData(), entry.id) == 0) {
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

                        addAction(subMenu, getActionDisplayName(aid.toUtf8().constData()), aid, icon, parentWidget);
                    }
                    targetMenu->addMenu(subMenu);
                }
            }
#endif
        }
    } else { // flat
        // Flat menu (original style but with all actions)
        if (!m_hasGit && m_isDir) {
            addAction(targetMenu, getActionDisplayName("init"), "init", "clone-3", parentWidget);
            addAction(targetMenu, getActionDisplayName("clone"), "clone", "clone-3", parentWidget);
        }

        if (m_hasGit) {
            if (m_isDir && isRepoRoot(m_path)) {
                addAction(targetMenu, getActionDisplayName("open"), "open", "folder-open", parentWidget);
            }
            addAction(targetMenu, getActionDisplayName("fetch"), "fetch", "mail-receive", parentWidget);
            addAction(targetMenu, getActionDisplayName("status"), "status", "view-refresh", parentWidget);
            addAction(targetMenu, getActionDisplayName("log"), "log", "preferences-system-log", parentWidget);
            addAction(targetMenu, getActionDisplayName("tortoiselog"), "tortoiselog", "preferences-log", parentWidget);
            addAction(targetMenu, getActionDisplayName("commit"), "commit", "document-save", parentWidget);
            addAction(targetMenu, getActionDisplayName("pull"), "pull", "go-down", parentWidget);
            addAction(targetMenu, getActionDisplayName("push"), "push", "go-up", parentWidget);
            
            if (!m_isDir) {
                addAction(targetMenu, getActionDisplayName("diff"), "diff", "text-x-generic", parentWidget);
            } else {
                addAction(targetMenu, getActionDisplayName("repostatus"), "repostatus", "view-refresh", parentWidget);
            }
            
            addAction(targetMenu, getActionDisplayName("rebase"), "rebase", "edit-redo", parentWidget);

            if (m_isDir) {
                addAction(targetMenu, getActionDisplayName("stash list"), "stash list", "view-history", parentWidget);
                addAction(targetMenu, getActionDisplayName("stash push"), "stash push", "list-add", parentWidget);
                addAction(targetMenu, getActionDisplayName("stash pop"), "stash pop", "go-previous", parentWidget);
                addAction(targetMenu, getActionDisplayName("stash drop"), "stash drop", "edit-delete", parentWidget);
                addAction(targetMenu, getActionDisplayName("stash apply"), "stash apply", "edit-paste", parentWidget);
                
                addAction(targetMenu, getActionDisplayName("branch"), "branch", "bookmark-new", parentWidget);
                addAction(targetMenu, getActionDisplayName("merge"), "merge", "branch", parentWidget);
                addAction(targetMenu, getActionDisplayName("cherrypick"), "cherrypick", "edit-copy", parentWidget);
            }

            addAction(targetMenu, getActionDisplayName("settings"), "settings", "configure", parentWidget);
            addAction(targetMenu, getActionDisplayName("revisiongraph"), "revisiongraph", "view-statistics", parentWidget);
            
            if (!m_isDir) {
                addAction(targetMenu, getActionDisplayName("remove"), "remove", "edit-delete", parentWidget);
                addAction(targetMenu, getActionDisplayName("gitignore"), "gitignore", "document-properties", parentWidget);
            }
        }
    }

    // Also show Settings action for non-git directories (flat style)
    if (!m_hasGit && m_isDir && menuStyle == 0) {
        addAction(targetMenu, getActionDisplayName("settings"), "settings", "configure", parentWidget);
    }

    // About: top-level only when the user has not placed it in a menu group
    // (see aboutInMenus above); otherwise it already renders inside that group.
    if (!aboutInMenus) {
        addAction(mainMenu, getActionDisplayName("about"), "about", "help-about", parentWidget);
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
        // Shell-quote substituted values: tool paths contain spaces
        // ("Program Files") and winPath contains backslashes, both of which
        // an unquoted `sh -c` command would split/mangle.
        auto shellQuote = [](const QString& s) {
            return QStringLiteral("'") + QString(s).replace("'", QStringLiteral("'\\''")) + QStringLiteral("'");
        };

        QString finalCmd = actionCmd;

        // Resolve every {tool:<key>} from the toolPaths registry, by name.
        QRegularExpression toolRe(QStringLiteral("\\{tool:([^}]+)\\}"));
        const auto toolMatches = toolRe.globalMatch(actionCmd);
        QList<QString> toolKeys;
        for (const auto& m : toolMatches) {
            toolKeys.append(m.captured(1));
        }
        for (const QString& key : toolKeys) {
            QString toolPath = getToolPathByName(key.toUtf8().constData());
            if (toolPath.isEmpty()) {
                showError(QString("%1: toolPaths.%2 not configured (config: ~/.config/togit.ai/config.json)")
                              .arg(cmd, key));
                return;
            }
            finalCmd.replace(QStringLiteral("{tool:%1}").arg(key), shellQuote(toolPath));
        }

        // {path} is the wine-converted form of the clicked path (only if used).
        if (finalCmd.contains(QStringLiteral("{path}"))) {
            QString winPath = convertPathToWindows(path);
            if (winPath.isEmpty()) {
                showError(QString("%1: failed to convert path for Wine").arg(cmd));
                return;
            }
            finalCmd.replace("{path}", shellQuote(winPath));
        }
        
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