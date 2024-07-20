cmake_minimum_required(VERSION 3.16)
project(GitDolphinPlugin VERSION 1.0.0)

find_package(ECM REQUIRED NO_MODULE)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
# ${QT_MAJOR_VERSION} - Check if we can replace 5/6 with ${QT_MAJOR_VERSION}
find_package(Qt6 REQUIRED COMPONENTS Core Widgets)
set(CMAKE_MODULE_PATH "/usr/share/ECM/find-modules" ${CMAKE_MODULE_PATH})
# find_package(KF6 REQUIRED COMPONENTS I18n Config Widgets KIO)
find_package(KF6 REQUIRED COMPONENTS I18n Config KIO XmlGui)

set(CMAKE_MODULE_PATH "/usr/share/ECM/kde-modules/" ${CMAKE_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings)


# include_directories(${/usr/include/KF6/KXmlGui/})
add_library(gitdolphinplugin SHARED gitdolphinplugin.cpp)
target_link_libraries(gitdolphinplugin Qt6::Core Qt6::Widgets KF6::I18n KF6::ConfigCore KF6::WidgetsAddons KF6::KIOCore KF6::KIOWidgets KF6::XmlGui)

install(TARGETS gitdolphinplugin DESTINATION ${KDE_INSTALL_PLUGINDIR}/kf6/overlayicon)
install(FILES gitdolphinplugin.json DESTINATION ${KDE_INSTALL_DATADIR}/kservices6)
