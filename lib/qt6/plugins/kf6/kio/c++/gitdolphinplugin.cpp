/*
 *    Dynamic Git Dolphin Plugin
 *    This plugin dynamically displays two context menu options in KDE's Dolphin file manager:
 *    - "Git1" when a folder does not contain a .git directory
 *    - "Git2" when a folder or file is selected and contains a .git directory.
 */

#include <KPluginFactory>
#include <KLocalizedString>
#include <KFileItem>
#include <KActionCollection>
#include <QAction>
#include <QDir>
#include <QDebug>

class GitDolphinPlugin : public QObject {
    Q_OBJECT

public:
    GitDolphinPlugin(QObject* parent, const QList<QVariant>& args);
    ~GitDolphinPlugin() override = default;

    void setup(KActionCollection* actionCollection, const QList<KFileItem>& items);

private slots:
    void onGit1ActionTriggered();
    void onGit2ActionTriggered();

private:
    QList<KFileItem> m_items;
    QAction* m_git1Action;
    QAction* m_git2Action;
};

GitDolphinPlugin::GitDolphinPlugin(QObject* parent, const QList<QVariant>& args)
: QObject(parent),
m_git1Action(nullptr),
m_git2Action(nullptr) {
    Q_UNUSED(args);
}

void GitDolphinPlugin::setup(KActionCollection* actionCollection, const QList<KFileItem>& items) {
    m_items = items;

    if (m_items.isEmpty()) {
        return;
    }

    const KFileItem& item = m_items.first();
    QString filePath = item.localPath();
    QDir dir(filePath);
    bool hasGit = dir.exists(".git");

    // Git1 Action
    if (!hasGit && item.isDir()) {
        m_git1Action = new QAction(i18n("Run Git1 Script"), this);
        actionCollection->addAction("git1_action", m_git1Action);
        connect(m_git1Action, &QAction::triggered, this, &GitDolphinPlugin::onGit1ActionTriggered);
    }

    // Git2 Action
    if (hasGit || !item.isDir()) {
        m_git2Action = new QAction(i18n("Run Git2 Script"), this);
        actionCollection->addAction("git2_action", m_git2Action);
        connect(m_git2Action, &QAction::triggered, this, &GitDolphinPlugin::onGit2ActionTriggered);
    }
}

void GitDolphinPlugin::onGit1ActionTriggered() {
    qDebug() << "Git1 Action Triggered for" << m_items.first().localPath();
    // Add your Git1 logic here
}

void GitDolphinPlugin::onGit2ActionTriggered() {
    qDebug() << "Git2 Action Triggered for" << m_items.first().localPath();
    // Add your Git2 logic here
}

K_PLUGIN_CLASS_WITH_JSON(GitDolphinPlugin, "gitdolphinplugin.json")

#include "gitdolphinplugin.moc"
