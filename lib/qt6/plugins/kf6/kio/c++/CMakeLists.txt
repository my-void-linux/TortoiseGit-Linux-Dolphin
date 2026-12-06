cmake_minimum_required(VERSION 3.16)
project(GitDolphinPlugin VERSION 1.0.0)

find_package(ECM REQUIRED NO_MODULE)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
find_package(Qt6 REQUIRED COMPONENTS Core Widgets)
set(CMAKE_MODULE_PATH "/usr/share/ECM/find-modules" ${CMAKE_MODULE_PATH})
find_package(KF6 REQUIRED COMPONENTS I18n Config KIO XmlGui)

set(CMAKE_MODULE_PATH "/usr/share/ECM/kde-modules/" ${CMAKE_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings)

# Find togit-config library
find_library(TOGIT_CONFIG_LIB togit_config
    PATHS ${CMAKE_SOURCE_DIR}/togit-config
    NO_DEFAULT_PATH
)

if (NOT TOGIT_CONFIG_LIB)
    message(WARNING "togit-config library not found. Settings integration will be disabled.")
endif()

add_library(gitdolphinplugin MODULE gitdolphinplugin.cpp)
target_link_libraries(gitdolphinplugin Qt6::Core Qt6::Widgets KF6::I18n KF6::ConfigCore KF6::WidgetsAddons KF6::KIOCore KF6::KIOWidgets KF6::XmlGui)
if (TOGIT_CONFIG_LIB)
    target_link_libraries(gitdolphinplugin ${TOGIT_CONFIG_LIB})
    target_include_directories(gitdolphinplugin PRIVATE ${CMAKE_SOURCE_DIR}/togit-config)
    target_compile_definitions(gitdolphinplugin PRIVATE TOGIT_CONFIG_AVAILABLE)
endif()
set_target_properties(gitdolphinplugin PROPERTIES PREFIX "")

install(TARGETS gitdolphinplugin DESTINATION ${KDE_INSTALL_PLUGINDIR}/kf6/kfileitemaction)
install(FILES gitdolphinplugin.json DESTINATION ${KDE_INSTALL_PLUGINDIR}/kf6/kfileitemaction)