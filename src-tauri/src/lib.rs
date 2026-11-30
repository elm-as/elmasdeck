mod admin_portal;
mod audit;
mod calendar;
mod cloud;
mod dashboard;
mod data_source;
mod discovery;
mod docs;
mod embedded_view;
mod focus;
mod git_ops;
mod health;
mod inventory;
mod issues;
mod media;
mod netlify;
mod runner;
mod settings;
mod spotify;
mod studio;
mod workspace_db;

use audit::AuditStore;
use dashboard::DashboardCache;
use data_source::DataSourceRegistry;
use discovery::DiscoveryState;
use media::audio_spectrum::AudioSpectrumState;
use runner::RunnerState;
use spotify::SpotifyState;
use workspace_db::WorkspaceDbStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AudioSpectrumState::default())
        .manage(RunnerState::default())
        .manage(SpotifyState::new())
        .manage(AuditStore::new())
        .manage(DashboardCache::default())
        .manage(DataSourceRegistry::new())
        .manage(DiscoveryState::default())
        .manage(WorkspaceDbStore::new())
        .invoke_handler(tauri::generate_handler![
            admin_portal::open_admin_window,
            admin_portal::probe_admin_urls,
            audit::list_audit_logs,
            cloud::save_cloud_api_key,
            cloud::fetch_cloud_overview,
            cloud::trigger_render_deploy,
            dashboard::fetch_project_dashboard,
            dashboard::fetch_project_tab_summary,
            issues::list_issues_snapshot,
            issues::create_issue,
            issues::update_issue,
            issues::delete_issue,
            issues::create_issue_cycle,
            issues::update_issue_cycle_status,
            issues::delete_issue_cycle,
            docs::list_doc_pages,
            docs::get_doc_page,
            docs::create_doc_page,
            docs::update_doc_page,
            docs::save_doc_blocks,
            docs::delete_doc_page,
            calendar::list_calendar_snapshot,
            calendar::create_calendar_event_type,
            calendar::toggle_calendar_event_type,
            calendar::delete_calendar_event_type,
            calendar::create_calendar_booking,
            calendar::update_calendar_booking_status,
            calendar::delete_calendar_booking,
            calendar::save_calendar_availability,
            focus::fetch_focus_summary,
            focus::log_focus_session,
            focus::delete_focus_session,
            data_source::list_connections,
            data_source::test_connection_candidate,
            data_source::connect_data_source,
            data_source::remove_data_source,
            data_source::fetch_command_center_summary,
            data_source::introspect_data_source,
            data_source::query_data_source,
            data_source::reveal_sensitive_cell,
            discovery::scan_workspace_databases,
            discovery::import_env_file,
            discovery::pick_env_file,
            embedded_view::mount_embedded_view,
            embedded_view::resize_embedded_view,
            embedded_view::navigate_embedded_view,
            embedded_view::hide_all_embedded_views,
            embedded_view::close_embedded_view,
            git_ops::git_repo_status,
            git_ops::git_commit_and_push,
            git_ops::git_pull_rebase,
            git_ops::git_publish_repo,
            inventory::scan_workspace_projects,
            media::fetch_now_playing,
            media::send_media_command,
            media::audio_spectrum::set_audio_spectrum_active,
            netlify::fetch_netlify_overview,
            netlify::fetch_netlify_deploys,
            netlify::trigger_netlify_build,
            health::check_sites_health,
            health::list_active_ports,
            runner::start_project_runner,
            runner::stop_project_runner,
            runner::list_running_projects,
            runner::open_project_folder,
            runner::open_project_in_ide,
            runner::detect_installed_ides,
            settings::load_app_settings,
            settings::save_app_settings,
            settings::pick_workspace_folder,
            spotify::spotify_status,
            spotify::spotify_ensure_desktop,
            spotify::spotify_connect,
            spotify::spotify_disconnect,
            spotify::spotify_playback,
            spotify::spotify_player_action,
            spotify::spotify_playlists,
            spotify::spotify_saved_tracks,
            spotify::spotify_search,
            spotify::spotify_queue,
            spotify::spotify_devices,
            studio::load_studio_data,
            studio::save_project_meta,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
