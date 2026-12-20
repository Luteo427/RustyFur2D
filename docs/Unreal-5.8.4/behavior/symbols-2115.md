# Записи 2114001–2114903

[По модулям](README.md) · [Предыдущий том](symbols-2114.md)

<a id="sym-2114001"></a>

## devices_sharing_workspace::get_ws

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3259 · function

```
devices_sharing_workspace::get_ws(device)
```

AST · строки 3259–3260

```
3260 Возвращает (CONFIG.SOURCE_CONTROL_WORKSPACE.get_value(device.name) or '').casefold()
```

<a id="sym-2114002"></a>

## devices_sharing_workspace::get_prj_ws

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3262 · function

```
devices_sharing_workspace::get_prj_ws(device)
```

AST · строки 3262–3263

```
3263 Возвращает (CONFIG.PROJECT_WORKSPACE.get_value(device.name) or '').casefold()
```

<a id="sym-2114003"></a>

## devices_sharing_workspace::predicate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3268 · function

```
devices_sharing_workspace::predicate(device: DeviceUnreal)
```

AST · строки 3268–3274

```
3269 Если self_ws or self_prj_ws
3270   Записывает в same_ws значение (get_ws(device) == self_ws) if self_ws else False
3271   Записывает в same_prj_ws значение (get_prj_ws(device) == self_prj_ws) if self_prj_ws else False
3272   Возвращает same_ws or same_prj_ws
3273 Иначе
3274   Возвращает device is self
```

<a id="sym-2114004"></a>

## on_listener_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3282 · function

```
on_listener_state(self, message)
```

AST · строки 3282–3344

```
3283 Операция — '''
    Message expected to be received upon connection with the listener.

    It contains the state of the listener. Particularly useful when
    Switchboard reconnects.
    '''
3289 Вызывает self.program_start_queue.clear_running_programs()
3291 Записывает в server_version значение version_helpers.listener_ver_from_state_message( message)
3293 Если not server_version
3294   Вызывает LOGGER.error('Unable to parse listener version. Disconnecting...')
3295   Вызывает self.disconnect_listener()
3296   Завершает вызов без значения
3298 Записывает в redeploy_version значение self.listener_watcher.listener_ver
3301 Если not version_helpers.listener_is_compatible(server_version)
3302   Вызывает self._queue_notify_redeploy()
3303 Иначе, если (redeploy_version is not None and server_version < redeploy_version)
3305   Вызывает self._queue_notify_redeploy()
3307 Если not version_helpers.listener_is_compatible(server_version)
3308   Записывает в server_version_str значение version_helpers.version_str(server_version)
3309   Записывает в compat_version_str значение version_helpers.version_str( version_helpers.LISTENER_COMPATIBLE_VERSION)
3311   Вызывает LOGGER.error( f"{self.name}: Listener version {server_version_str} not " f"compatible ({compat_version_str}.x required)")
3314   Вызывает self.disconnect_listener()
3315   Завершает вызов без значения
3317 Записывает в self.os_version_label значение message.get('osVersionLabel', '')
3318 Записывает в self.os_version_label_sub значение message.get('osVersionLabelSub', '')
3319 Записывает в self.os_version_number значение message.get('osVersionNumber', '')
3320 Записывает в self.processor_smt значение message.get('bProcessorSMT', False)
3321 Записывает в self.total_phys_mem значение message.get('totalPhysicalMemory', 0)
3322 Записывает в self.platform_binary_directory значение message.get('platformBinaryDirectory', '')
3325 Цикл — for process in message['runningProcesses']
3326   Записывает в prog значение ProgramStartQueueItem.from_listener_process(process)
3328   Если process['caller'] == self.name
3329     Вызывает LOGGER.warning( f"{self.name} already running {prog.name} {prog.puuid}")
3331     Вызывает self.do_program_running_update(prog=prog)
3334 Записывает в _, msg значение message_protocol.create_set_inactive_timeout_message( DeviceUnreal.csettings['listener_inactive_timeout'].get_value() )
3337 Вызывает self.unreal_client.send_message(msg)
3340 Вызывает self._request_roles_file()
3341 Вызывает self._request_syncstatus()
3343 Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
3344   Вызывает self._request_version_files()
```

<a id="sym-2114005"></a>

## transport_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3346 · function

```
transport_paths(self, device_recording)
```

AST · строки 3346–3350

```
3347 Операция — '''
    Do not transport UE4 paths as they will be checked into source control.
    '''
3350 Возвращает []
```

<a id="sym-2114006"></a>

## log_filename

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3353 · function

```
log_filename(self)
```

AST · строки 3353–3354

```
3354 Возвращает f'{self.name}.log'
```

<a id="sym-2114007"></a>

## compute_runtime_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3356 · function

```
compute_runtime_str(self)
```

AST · строки 3356–3362

```
3357 Операция — """
    Insight tracing requires a unique file name.  We use the current time
    from the start of the build.
    """
3361 Записывает в now значение datetime.now()
3362 Записывает в self.runtime_str значение now.strftime('%Y.%m.%d-%H.%M.%S')
```

<a id="sym-2114008"></a>

## get_log_download_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3365 · function

```
Optional[pathlib.Path] get_log_download_dir(cls)
```

AST · строки 3365–3389

```
3366 Обновляет log_download_dir_setting операцией = \ с DeviceUnreal.csettings['log_download_dir'].get_value().strip()
3369 Если log_download_dir_setting
3370   Записывает в log_download_dir значение pathlib.Path(log_download_dir_setting)
3371   Если log_download_dir.is_dir() and log_download_dir.is_absolute()
3372     Возвращает log_download_dir
3373   Иначе
3374     Вызывает LOGGER.error( f'Invalid log download dir: {log_download_dir_setting}')
3376 Иначе
3377   Записывает в local_project_dir значение pathlib.Path( CONFIG.UPROJECT_PATH.get_value()).parent
3379   Защищённый блок — try
3380     Если local_project_dir.is_dir()
3381       Обновляет log_download_dir операцией = \ с local_project_dir / 'Saved' / 'Logs' / 'Switchboard'
3383       Вызывает log_download_dir.mkdir(parents=True, exist_ok=True)
3384       Возвращает log_download_dir
3385     Обработчик исключения — except OSError as e: # This can happen if the drive is locked (e.g. by Bitlocker)
3387       Вызывает LOGGER.error(e)
3389 Возвращает None
```

<a id="sym-2114009"></a>

## reregister_rsync_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3392 · function

```
reregister_rsync_client(self)
```

AST · строки 3392–3395

```
3393 Вызывает DeviceUnreal.rsync_server.unregister_client(self)
3394 Вызывает DeviceUnreal.rsync_server.register_client( self, self.name, self.address)
```

<a id="sym-2114010"></a>

## backup_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3397 · function

```
backup_file(self, filename)
```

AST · строки 3397–3412

```
3398 Операция — ''' Rotate existing filename to a timestamped backup, a la Unreal. '''
3400 Защищённый блок — try
3401   Записывает в src значение self.make_local_filepath_to_fetch(filename)
3402   Обработчик исключения — except
3403     Завершает вызов без значения
3405 Если not src.is_file()
3406   Завершает вызов без значения
3408 Записывает в modtime значение datetime.fromtimestamp(src.stat().st_mtime)
3409 Записывает в modtime_str значение modtime.strftime('%Y.%m.%d-%H.%M.%S')
3410 Записывает в dest_filename значение f'{src.stem}-backup-{modtime_str}{src.suffix}'
3412 Вызывает src.rename(self.make_local_filepath_to_fetch(dest_filename))
```

<a id="sym-2114011"></a>

## get_remote_log_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3414 · function

```
get_remote_log_path(self)
```

AST · строки 3414–3417

```
3415 Обновляет remote_project_path операцией = \ с pathlib.Path(CONFIG.UPROJECT_PATH.get_value(self.name)).parent
3417 Возвращает remote_project_path / 'Saved' / 'Logs'
```

<a id="sym-2114012"></a>

## get_rsync_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3419 · function

```
get_rsync_path(self)
```

AST · строки 3419–3424

```
3420 Если self._remote_path_uses_windows_separators()
3421   Возвращает pathlib.Path( CONFIG.ENGINE_DIR.get_value(self.name), 'Extras', 'ThirdPartyNotUE', 'cwrsync', 'bin', 'rsync.exe')
3424 Возвращает 'rsync'
```

<a id="sym-2114013"></a>

## fetch_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3426 · function

```
fetch_file(self, remote_path, dest_filename = "")
```

AST · строки 3426–3464

```
3427 Операция — """
    Copies a remote file to the local machine. Optionally renames
    the file if a new name is provided.
    """
3432 Записывает в program_name значение UnrealJobs.Retrieve.value
3434 Записывает в rsync_path значение self.get_rsync_path()
3436 Обновляет remote_cygpath операцией = \ с DeviceUnreal.rsync_server.make_cygdrive_path(remote_path)
3439 Обновляет dest_endpoint операцией = \ с f'{SETTINGS.ADDRESS.get_value()}:{DeviceUnreal.rsync_server.port}'
3441 Записывает в dest_module значение DeviceUnreal.rsync_server.INCOMING_LOGS_MODULE
3442 Записывает в dest_path значение f'rsync://{dest_endpoint}/{dest_module}/{dest_filename}'
3444 Записывает в rsync_args значение f'"{remote_cygpath}" "{dest_path}"'
3446 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=str(rsync_path), prog_args=rsync_args, prog_name=program_name, caller=self.name, hide=True, )
3454 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
3464 Возвращает True
```

<a id="sym-2114014"></a>

## make_local_filepath_to_fetch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3466 · function

```
make_local_filepath_to_fetch(self, filename)
```

AST · строки 3466–3476

```
3467 Операция — """
    Makes the destination path of a file to be fetched
    """
3471 Записывает в log_download_dir значение self.get_log_download_dir()
3473 Если not log_download_dir
3474   Выбрасывает исключение — raise NotADirectoryError
3476 Возвращает log_download_dir / filename
```

<a id="sym-2114015"></a>

## start_retrieve_utrace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3478 · function

```
start_retrieve_utrace(self, unreal_exit_code:int )
```

AST · строки 3478–3496

```
3479 Операция — """
    Retrieve the utrace file if tracing is enabled.
    """
3482 Если not CONFIG.INSIGHTS_TRACE_ENABLE.get_value()
3483   Возвращает False
3485 Записывает в remote_path значение self.get_utrace_filepath()
3487 Записывает в filename значение os.path.basename(remote_path)
3488 Вызывает self.backup_file(filename)
3491 Защищённый блок — try
3492   Вызывает self.last_trace_path.update_value(str(self.make_local_filepath_to_fetch(filename)))
3493   Обработчик исключения — except
3494     Операция — pass
3496 Возвращает self.fetch_file(remote_path)
```

<a id="sym-2114016"></a>

## start_retrieve_log

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3498 · function

```
start_retrieve_log(self, unreal_exit_code: int)
```

AST · строки 3498–3511

```
3499 Операция — """
    Retrieve the log file if logging is enabled.
    """
3502 Вызывает self.backup_file(self.log_filename)
3505 Защищённый блок — try
3506   Вызывает self.last_log_path.update_value(str(self.make_local_filepath_to_fetch(self.log_filename)))
3507   Обработчик исключения — except
3508     Операция — pass
3510 Записывает в remote_log_path значение self.get_remote_log_path() / self.log_filename
3511 Возвращает self.fetch_file(remote_log_path)
```

<a id="sym-2114017"></a>

## transfer_in_progress

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3514 · function

```
bool transfer_in_progress(self)
```

AST · строки 3514–3516

```
3515 Возвращает len( self.program_start_queue.running_puuids_named(UnrealJobs.Retrieve.value)) > 0
```

<a id="sym-2114018"></a>

## get_widget_classes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3518 · function

```
get_widget_classes(self)
```

AST · строки 3518–3526

```
3519 Записывает в widget_classes значение list(self._widget_classes)
3521 Вызывает widget_classes.append(f'status_{self.status.name.lower()}')
3523 Если self.transfer_in_progress
3524   Вызывает widget_classes.append('download')
3526 Возвращает widget_classes
```

<a id="sym-2114019"></a>

## _update_widget_classes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3529 · function

```
_update_widget_classes(self)
```

AST · строки 3529–3539

```
3531 Если threading.current_thread() is not threading.main_thread()
3532   Вызывает QtCore.QMetaObject.invokeMethod( self, '_update_widget_classes', QtCore.Qt.QueuedConnection)
3534   Завершает вызов без значения
3536 Записывает в classes значение self.get_widget_classes()
3537 Вызывает sb_widgets.set_qt_property(self.widget, 'widget_classes', classes, update_box_model=False, recursive_refresh=True)
```

<a id="sym-2114020"></a>

## add_widget_class

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3541 · function

```
add_widget_class(self, widget_class: str)
```

AST · строки 3541–3544

```
3542 Если widget_class not in self._widget_classes
3543   Вызывает self._widget_classes.add(widget_class)
3544   Вызывает self._update_widget_classes()
```

<a id="sym-2114021"></a>

## remove_widget_class

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3546 · function

```
remove_widget_class(self, widget_class: str)
```

AST · строки 3546–3549

```
3547 Если widget_class in self._widget_classes
3548   Вызывает self._widget_classes.remove(widget_class)
3549   Вызывает self._update_widget_classes()
```

<a id="sym-2114022"></a>

## update_settings_menu_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3551 · function

```
update_settings_menu_state(self)
```

AST · строки 3551–3553

```
3552 Записывает в autojoin значение self.widget.autojoin_mu
3553 Вызывает autojoin.set_autojoin_mu(self.autojoin_mu_server.get_value())
```

<a id="sym-2114023"></a>

## on_autojoin_mu_ui_change

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3555 · function

```
on_autojoin_mu_ui_change(self)
```

AST · строки 3555–3558

```
3556 Записывает в autojoin значение self.widget.autojoin_mu
3557 Вызывает self.autojoin_mu_server.update_value(autojoin.is_autojoin_enabled())
3558 Вызывает self.update_settings_menu_state()
```

<a id="sym-2114024"></a>

## on_toggle_exclude_from_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3560 · function

```
on_toggle_exclude_from_build(self)
```

AST · строки 3560–3563

```
3561 Вызывает self.exclude_from_build.update_value( not self.exclude_from_build.get_value())
3563 Вызывает CONFIG.save()
```

<a id="sym-2114025"></a>

## on_toggle_exclude_from_insights

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3565 · function

```
on_toggle_exclude_from_insights(self)
```

AST · строки 3565–3568

```
3566 Вызывает self.exclude_from_insights.update_value( not self.exclude_from_insights.get_value())
3568 Вызывает CONFIG.save()
```

<a id="sym-2114026"></a>

## on_open_last_log

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3570 · function

```
on_open_last_log(self)
```

AST · строки 3570–3575

```
3571 Операция — ''' Opens the last log in your preferred editor '''
3572 Записывает в path_str значение self.last_log_path.get_value()
3573 Если path_str and pathlib.Path(path_str).is_file()
3574   Записывает в url значение QtCore.QUrl.fromLocalFile(path_str)
3575   Вызывает QtGui.QDesktopServices.openUrl(url)
```

<a id="sym-2114027"></a>

## on_open_last_trace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3577 · function

```
on_open_last_trace(self)
```

AST · строки 3577–3587

```
3578 Операция — ''' Opens the last unreal insights trace '''
3580 Записывает в tracepath значение self.last_trace_path.get_value()
3582 Если not pathlib.Path(tracepath).is_file()
3583   Вызывает LOGGER.error(f"Could not find '{tracepath}'")
3584   Завершает вызов без значения
3586 Записывает в insights значение InsightsLauncher()
3587 Вызывает insights.launch(args=[f'"{str(tracepath)}"'], allow_duplicate=True)
```

<a id="sym-2114028"></a>

## on_start_live_log

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3589 · function

```
on_start_live_log(self)
```

AST · строки 3589–3700

```
3590 Операция — ''' Starts live log streaming from the remote device. 

    This ends up being called from the device context menu 
    when the user wants to view the live log
    '''
3598 Если DeviceUnreal.active_live_log_device and DeviceUnreal.active_live_log_device != self
3599   Вызывает LOGGER.info(f"Stopping live log streaming on {DeviceUnreal.active_live_log_device.name} to start on {self.name}")
3600   Вызывает DeviceUnreal.active_live_log_device._stop_live_log_internal()
3604 Если self.live_log_streaming and self.live_log_local_file
3605   Если self.live_log_local_file.exists()
3608     Записывает в existing_process значение log_viewer_watcher.get_process_for_device(self.name)
3610     Если existing_process and existing_process.poll() is None
3611       Вызывает LOGGER.info(f"Log viewer for '{self.name}' is already running.")
3612     Иначе
3613       Вызывает LOGGER.info(f"Launching live log viewer for '{self.name}'.")
3614       Вызывает self._launch_log_viewer()
3615     Завершает вызов без значения
3616   Иначе
3618     Вызывает self._stop_live_log_internal()
3620 Если not self.unreal_client.is_connected
3621   Вызывает LOGGER.error(f"Cannot start live log because device {self.name} is not connected")
3622   Завершает вызов без значения
3624 Если self.status < DeviceStatus.OPEN
3625   Вызывает LOGGER.error(f"Cannot start live log because Unreal is not running on device {self.name}")
3626   Завершает вызов без значения
3630 Записывает в unreal_process_uuid значение None
3631 Записывает в unreal_puuids значение self.program_start_queue.running_puuids_named(UnrealJobs.Unreal.value)
3633 Если unreal_puuids
3635   Записывает в unreal_process_uuid значение str(unreal_puuids[0])
3636 Иначе
3637   Вызывает LOGGER.error("Live log: no running Unreal processes found, can't start the live log")
3638   Завершает вызов без значения
3641 Записывает в remote_log_path значение self.get_remote_log_path() / self.log_filename
3642 Вызывает LOGGER.info(f"Live log: requesting streaming for remote path: {remote_log_path}")
3645 Записывает в start_offset значение None
3646 Если unreal_process_uuid in self.process_log_files
3647   Записывает в existing_log значение self.process_log_files[unreal_process_uuid]
3648   Если existing_log['local_file'].exists()
3650     Записывает в self.live_log_local_file значение existing_log['local_file']
3651     Записывает в start_offset значение existing_log['local_file'].stat().st_size
3652     Вызывает LOGGER.info(f"Resuming live log from existing file {self.live_log_local_file}, offset: {start_offset} bytes")
3653   Иначе
3655     Операция — del self.process_log_files[unreal_process_uuid]
3656     Вызывает LOGGER.info(f"Previous log file was deleted, will create new one")
3659 Если self.live_log_local_file is None or not self.live_log_local_file.exists()
3660   Записывает в log_dir значение DeviceUnreal.get_log_download_dir()
3661   Записывает в timestamp значение datetime.now().strftime("%Y%m%d_%H%M%S")
3662   Записывает в local_filename значение f"live_{self.name}_{timestamp}.log"
3663   Записывает в self.live_log_local_file значение pathlib.Path(log_dir) / local_filename
3666   Защищённый блок — try
3667     Вызывает self.live_log_local_file.parent.mkdir(parents=True, exist_ok=True)
3668     Вызывает self.live_log_local_file.touch()
3669     Записывает в start_offset значение 0
3670     Вызывает LOGGER.info(f"Created new live log file: {self.live_log_local_file}")
3671     Обработчик исключения — except Exception as exception
3672       Вызывает LOGGER.error(f"Failed to create live log file {self.live_log_local_file}: {exception}")
3673       Завершает вызов без значения
3676   Записывает в self.process_log_files[unreal_process_uuid] значение { 'local_file': self.live_log_local_file, 'last_position': 0 }
3683 Записывает в msgid, msg значение message_protocol.create_start_live_log_stream_message( str(remote_log_path), tail_only=False, process_uuid=unreal_process_uuid, start_offset=start_offset)
3686 Защищённый блок — try
3687   Вызывает self.unreal_client.send_message(msg)
3688   Записывает в self.live_log_streaming значение True
3689   Записывает в self.live_log_file_path значение str(remote_log_path)
3690   Записывает в DeviceUnreal.active_live_log_device значение self
3692   Вызывает LOGGER.info(f"Started live log streaming for {self.name} -> {self.live_log_local_file}")
3695   Вызывает self._launch_log_viewer()
3697   Обработчик исключения — except Exception as exception
3698     Вызывает LOGGER.error(f"Failed to start live log streaming: {exception}")
3699     Записывает в self.live_log_streaming значение False
3700     Записывает в self.live_log_file_path значение None
```

<a id="sym-2114029"></a>

## on_live_log_data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3702 · function

```
on_live_log_data(self, message)
```

AST · строки 3702–3748

```
3703 Операция — ''' Handles incoming live log data from the listener '''
3705 Если not self.live_log_streaming or not self.live_log_local_file
3706   Вызывает LOGGER.warning(f"Received live log data but streaming not active or no local file: streaming={self.live_log_streaming}, file={self.live_log_local_file}")
3707   Завершает вызов без значения
3710 Записывает в unreal_puuids значение self.program_start_queue.running_puuids_named(UnrealJobs.Unreal.value)
3711 Если unreal_puuids
3712   Записывает в process_uuid значение str(unreal_puuids[0])
3713   Если process_uuid in self.process_log_files
3715     Записывает в self.process_log_files[process_uuid]['last_position'] значение self.live_log_local_file.stat().st_size
3717 Защищённый блок — try: # Check for compressed content first
3720   Если 'content_compressed_base64' in message
3721     Записывает в compressed_base64 значение message['content_compressed_base64']
3722     Записывает в compressed_bytes значение base64.b64decode(compressed_base64)
3725     Записывает в content_bytes значение zlib.decompress(compressed_bytes)
3733     В контексте — with open(self.live_log_local_file, 'ab') as f
3734       Вызывает f.write(content_bytes)
3736   Иначе, если 'content_base64' in message
3740     Записывает в content_base64 значение message['content_base64']
3741     Записывает в content_bytes значение base64.b64decode(content_base64)
3744     В контексте — with open(self.live_log_local_file, 'ab') as f
3745       Вызывает f.write(content_bytes)
3747   Обработчик исключения — except Exception as e
3748     Вызывает LOGGER.error(f"Failed to write live log data to {self.live_log_local_file}: {e}")
```

<a id="sym-2114030"></a>

## _launch_log_viewer

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3750 · function

```
_launch_log_viewer(self)
```

AST · строки 3750–3755

```
3751 Операция — ''' Launch the log viewer with the live log file '''
3754 Записывает в url значение QtCore.QUrl.fromLocalFile(str(self.live_log_local_file))
3755 Вызывает QtGui.QDesktopServices.openUrl(url)
```

<a id="sym-2114031"></a>

## _stop_live_log_internal

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3757 · function

```
_stop_live_log_internal(self)
```

AST · строки 3757–3788

```
3758 Операция — ''' Stops live log streaming '''
3760 Если not self.live_log_streaming
3761   Завершает вызов без значения
3766 Если self.live_log_file_path and self.unreal_client.is_connected
3769   Записывает в msgid, msg значение message_protocol.create_stop_live_log_stream_message( self.live_log_file_path)
3772   Защищённый блок — try
3773     Вызывает self.unreal_client.send_message(msg)
3774     Вызывает LOGGER.info(f"Stopped live log streaming for {self.name}")
3775     Обработчик исключения — except Exception as e
3776       Вызывает LOGGER.error(f"Failed to send stop live log message: {e}")
3779 Вызывает log_viewer_watcher.terminate_log_viewers_for_device(self.name)
3782 Записывает в self.live_log_streaming значение False
3783 Записывает в self.live_log_file_path значение None
3784 Записывает в self.live_log_local_file значение None
3787 Если DeviceUnreal.active_live_log_device == self
3788   Записывает в DeviceUnreal.active_live_log_device значение None
```

<a id="sym-2114032"></a>

## _on_log_viewer_closed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3791 · function

```
_on_log_viewer_closed(self)
```

AST · строки 3791–3801

```
3792 Операция — '''
    Called by the log viewer watcer when the log viewer process associated with this device terminates,
    e.g. the user closed it. When this happens, we automatically stop the live streaming since nobody is
    watching. Currently there is not support for log viewers different to the default.
    '''
3797 Вызывает LOGGER.info(f"Log viewer closed for device '{self.name}', stopping live log streaming")
3800 Если self.live_log_streaming
3801   Вызывает self._stop_live_log_internal()
```

<a id="sym-2114033"></a>

## on_copy_last_launch_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3806 · function

```
on_copy_last_launch_command(self)
```

AST · строки 3806–3809

```
3807 Операция — ''' Copies the last launch command to the clipboard'''
3808 Вызывает QtGui.QGuiApplication.clipboard().setText( self.last_launch_command.get_value())
```

<a id="sym-2114034"></a>

## all_devices_added

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3812 · function

```
all_devices_added(cls)
```

AST · строки 3812–3821

```
3813 Операция — ''' Device interface implementation '''
3815 Вызывает super().all_devices_added()
3819 Если cls == DeviceUnreal
3820   Если not CONFIG.PROJECTWASINCACHE
3821     Вызывает DeviceUnreal.analyze_project_assets()
```

<a id="sym-2114035"></a>

## analyze_project_assets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3824 · function

```
analyze_project_assets(cls)
```

AST · строки 3824–4027

```
3825 Операция — ''' Traverses project and content plugins and caches a list of assets of interest.
    e.g. nDisplay configs, live link presets, and media profiles.
    '''
3829 Обновляет search_paths операцией : list[pathlib.Path] = с []
3830 Вызывает search_paths.append(pathlib.Path(CONFIG.get_project_content_dir()))
3831 Вызывает search_paths.extend([plugin.plugin_content_path for plugin in CONFIG.get_unreal_content_plugins()])
3834 Обновляет asset_names операцией : list[str] = с []
3835 Обновляет asset_paths операцией : list[str] = с []
3836 Обновляет asset_classnames операцией : list[str] = с []
3838 Записывает в assets значение []
3841 Записывает в progressDiag значение QtWidgets.QProgressDialog( 'Finding assets...', 'Cancel', 0, 0, parent=None)
3844 Вызывает progressDiag.setWindowTitle('Unreal Asset Finder')
3845 Вызывает progressDiag.setModal(True)
3846 Вызывает progressDiag.setMinimumDuration(1000)
3848 Вызывает progressDiag.setWindowFlag(QtCore.Qt.FramelessWindowHint)
3851 Записывает в done_event значение threading.Event()
3855 Вложенное определение — def find_assets_work():
3884 Записывает в thread значение threading.Thread(target=find_assets_work)
3885 Вызывает thread.start()
3888 Цикл с условием — while not done_event.is_set()
3889   Вызывает progressDiag.setValue(progressDiag.value() + 1)
3890   Вызывает QtWidgets.QApplication.processEvents()
3891   Вызывает time.sleep(0.050)
3893 Записывает в find_canceled значение progressDiag.wasCanceled()
3895 Вызывает progressDiag.close()
3897 Вызывает thread.join()
3899 Если find_canceled
3900   Завершает вызов без значения
3905 Записывает в progressDiag значение QtWidgets.QProgressDialog( 'Parsing assets...', 'Cancel', 0, 0, parent=None)
3908 Вызывает progressDiag.setWindowTitle('Unreal Asset Analyzer')
3909 Вызывает progressDiag.setModal(True)
3910 Вызывает progressDiag.setMinimumDuration(1000)
3911 Вызывает progressDiag.setRange(0, len(assets))
3914 Вызывает progressDiag.setWindowFlag(QtCore.Qt.FramelessWindowHint)
3916 Обновляет INTERESTING_CLASS_NAMES операцией = \ с DeviceUnreal.NDISPLAY_CLASS_NAMES \ + DeviceUnreal.LIVELINKPRESET_CLASS_NAMES \ + DeviceUnreal.MEDIAPROFILE_CLASS_NAMES
3921 Вложенное определение — def validateInterestingAsset(asset):
3935 Записывает в numThreads значение 8
3936 Записывает в doneAssetCount значение 0
3938 В контексте — with concurrent.futures.ThreadPoolExecutor( max_workers=numThreads) as executor
3941   Вызывает progressDiag.canceled.connect(lambda: executor.shutdown(cancel_futures=True))
3943   Записывает в futures значение [ executor.submit(validateInterestingAsset, asset) for asset in assets]
3947   Цикл — for future in concurrent.futures.as_completed(futures)
3948     Если progressDiag.wasCanceled()
3949       Завершает вызов без значения
3952     Обновляет doneAssetCount операцией += с 1
3953     Вызывает progressDiag.setValue(doneAssetCount)
3957     Защищённый блок — try
3958       Записывает в asset значение future.result()
3961       Записывает в name значение asset['name']
3962       Записывает в path значение asset['path']
3963       Записывает в classname значение asset['assetdata'].ObjectClassName
3966       Вызывает asset_names.append(name)
3967       Вызывает asset_paths.append(path)
3968       Вызывает asset_classnames.append(classname)
3970       Обработчик исключения — except Exception
3971         Операция — pass
3973 Если progressDiag.wasCanceled()
3974   Завершает вызов без значения
3977 Вызывает progressDiag.close()
3979 Обновляет asset_path_to_game_path операцией : dict[str, Optional[PurePosixPath]] = с { x: CONFIG.resolve_content_path(x) for x in asset_paths }
3983 Вложенное определение — def disambiguate_asset_path(path: str) -> str:
3997 Записывает в asset_names, _ значение sb_dialog.SwitchboardDialog.disambiguated_base_names( asset_paths, disambiguate_asset_path)
4002 Записывает в assets значение []
4004 Записывает в project значение SBCache().query_or_create_project(CONFIG.UPROJECT_PATH.get_value())
4006 Цикл — for idx, asset_name in enumerate(asset_names)
4007   Записывает в gamepath значение asset_path_to_game_path.get(asset_paths[idx])
4008   Если gamepath is None
4009     Переходит к следующей итерации — continue
4011   Записывает в assettype значение SBCache().query_or_create_assettype(asset_classnames[idx])
4013   Записывает в asset значение Asset( id=0, project=project, assettype=assettype, gamepath=str(gamepath), name=asset_name, localpath=asset_paths[idx])
4021   Вызывает assets.append(asset)
4024 Вызывает SBCache().update_project_assets(project=project, assets=assets)
4027 Вызывает cls.static_signals.project_assets_updated_signal.emit()
```

<a id="sym-2114036"></a>

## analyze_project_assets::find_assets_work

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3855 · function

```
analyze_project_assets::find_assets_work()
```

AST · строки 3855–3882

```
3856 Цикл — for path in search_paths
3857   Цикл — for dirpath, _, file_names in os.walk(path)
3858     Цикл — for file_name in file_names
3859       Если progressDiag.wasCanceled()
3860         Вызывает done_event.set()
3861         Завершает вызов без значения
3863       Если not file_name.lower().endswith(('.uasset', '.ndisplay'))
3864         Переходит к следующей итерации — continue
3866       Если file_name not in asset_names
3867         Записывает в asset_path значение os.path.join(dirpath, file_name)
3868         Записывает в ext значение os.path.splitext(file_name)[1]
3872         Если ext.lower() == '.uasset'
3873           Вызывает assets.append({ 'name': file_name, 'path': asset_path, })
3877         Иначе
3878           Вызывает asset_names.append(file_name)
3879           Вызывает asset_paths.append(asset_path)
3880           Вызывает asset_classnames.append(DeviceUnreal.NDISPLAY_CLASS_NAMES[0])
3882 Вызывает done_event.set()
```

<a id="sym-2114037"></a>

## analyze_project_assets::validateInterestingAsset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3921 · function

```
analyze_project_assets::validateInterestingAsset(asset)
```

AST · строки 3921–3933

```
3922 Операция — ''' Returns the asset if it is an interesting asset '''
3924 В контексте — with open(asset['path'], 'rb') as file
3926   Записывает в aparser значение UassetParser(file, allowUnversioned=True)
3928   Цикл — for assetdata in aparser.aregdata
3929     Если assetdata.ObjectClassName in INTERESTING_CLASS_NAMES
3930       Записывает в asset['assetdata'] значение assetdata
3931       Возвращает asset
3933 Выбрасывает исключение — raise ValueError
```

<a id="sym-2114038"></a>

## analyze_project_assets::disambiguate_asset_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3983 · function

```
str analyze_project_assets::disambiguate_asset_path(path: str)
```

AST · строки 3983–3995

```
3984 Если game_path := asset_path_to_game_path[path]
3985   Записывает в file_name значение game_path.stem
3986   Записывает в rel_path значение game_path.parent
3987 Иначе
3988   Вызывает LOGGER.error(f"Couldn't map game path for asset {path}")
3989   Записывает в file_name значение os.path.basename(path)
3990   Записывает в rel_path значение path.removesuffix(file_name)
3992 Если rel_path == "/"
3993   Возвращает f"{file_name}"
3994 Иначе
3995   Возвращает f"{file_name} ({rel_path})"
```

<a id="sym-2114039"></a>

## handle_clipboard_mime_text

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4030 · function

```
handle_clipboard_mime_text(cls, text:str)
```

AST · строки 4030–4161

```
4031 Операция — ''' Catches pasting of content browser assets.
    The main purpose is to auto-add them to switchboard's caches of assets and levels. Expected syntax: /Script/Module.Class'Gamepath.Name' E.g. umap: /Script/Engine.World'/Game/Tests/AA/LLF/L_LLF.L_LLF

    When multiple objects are selected, they are listed one per line.
    '''
4042 Записывает в asset_reference_re значение re.compile(r"""
        ^/Script/                              # /Script/
        (?P<module>[A-Za-z_]\w+)               # Module
        \.                                     # .
        (?P<classname>[A-Za-z_]\w+)            # Class
        '                                      # '
        (?P<gamepath>[A-Za-z0-9_/\-]+)         # Gamepath (allow -)
        \.                                     # .
        (?P<name>[A-Za-z0-9_\-]+)              # Name (allow -)
        '                                      # '
        $""", re.VERBOSE)
4054 Обновляет INTERESTING_CLASS_NAMES операцией = \ с DeviceUnreal.NDISPLAY_CLASS_NAMES \ + DeviceUnreal.LIVELINKPRESET_CLASS_NAMES \ + DeviceUnreal.MEDIAPROFILE_CLASS_NAMES
4059 Записывает в assets значение []
4060 Записывает в levels значение []
4062 Записывает в project значение SBCache().query_or_create_project(CONFIG.UPROJECT_PATH.get_value())
4065 Цикл — for line in text.splitlines()
4067   Записывает в match значение asset_reference_re.match(line)
4069   Если not match
4070     Вызывает LOGGER.warning(f"Invalid asset reference: {line!r}")
4071     Переходит к следующей итерации — continue
4073   Записывает в module значение match.group("module")
4074   Записывает в classname значение match.group("classname")
4075   Записывает в gamepath значение match.group("gamepath")
4076   Записывает в name значение match.group("name")
4078   Записывает в namespaced_classname значение f"/Script/{module}.{classname}"
4080   Если namespaced_classname == "/Script/Engine.World"
4081     Вызывает levels.append(gamepath)
4083   Иначе, если namespaced_classname in INTERESTING_CLASS_NAMES
4084     Записывает в filepath значение CONFIG.ue_plugin_mgr.content_to_file_path(gamepath)
4087     Записывает в uasset_ext значение '.uasset'
4089     Записывает в file_exists значение False
4091     Если filepath
4093       Записывает в filepath значение str(filepath) + uasset_ext
4094       Записывает в file_exists значение os.path.exists(filepath)
4095     Иначе
4096       Записывает в filepath значение ''
4098     Если not file_exists
4100       Записывает в filepath значение ''
4104       Если namespaced_classname in DeviceUnreal.NDISPLAY_CLASS_NAMES
4105         Вызывает LOGGER.warning(f"Skipping nDisplay config '{gamepath}' because its file on disk could not be located")
4106         Переходит к следующей итерации — continue
4107       Иначе
4108         Вызывает LOGGER.warning(f"Could not resolve to an existing filepath for '{gamepath}'")
4110     Записывает в assettype значение SBCache().query_or_create_assettype(namespaced_classname)
4111     Записывает в asset_name значение name + uasset_ext
4113     Записывает в asset значение Asset( id=0, project=project, assettype=assettype, gamepath=str(gamepath), name=asset_name, localpath=filepath )
4122     Вызывает assets.append(asset)
4125 Если len(levels)
4127   Записывает в levels_text значение '\n'.join(levels)
4129   Записывает в reply значение QtWidgets.QMessageBox.question( None, "Add Unreal Maps", f"The following maps will be added:\n\n{levels_text}", QtWidgets.QMessageBox.Ok | QtWidgets.QMessageBox.Cancel )
4136   Если reply == QtWidgets.QMessageBox.Ok
4137     Цикл — for level in levels
4138       Вызывает CONFIG.add_single_level(level)
4139       Вызывает cls.static_signals.clipboard_level_added_signal.emit(level)
4140       Вызывает LOGGER.info(f"Added level '{level}'")
4143 Если len(assets)
4145   Записывает в assets_text значение '\n'.join([asset.name for asset in assets])
4147   Записывает в reply значение QtWidgets.QMessageBox.question( None, "Add Unreal Assets", f"The following assets will be added:\n\n{assets_text}", QtWidgets.QMessageBox.Ok | QtWidgets.QMessageBox.Cancel )
4154   Если reply == QtWidgets.QMessageBox.Ok
4155     Вызывает SBCache().merge_project_assets(project, assets)
4157     Цикл — for asset in assets
4158       Вызывает LOGGER.info(f"Added '{asset.name}'")
4161     Вызывает cls.static_signals.clipboard_assets_added_signal.emit()
```

<a id="sym-2114040"></a>

## parse_unreal_tag_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4164 · function

```
parse_unreal_tag_file(file_content)
```

AST · строки 4164–4175

```
4165 Записывает в tags значение []
4166 Цикл — for line in file_content
4167   Если line.startswith("GameplayTagList")
4168     Если "Tag=" not in line
4169       Вызывает LOGGER.warning(f'Skipping malformed roles entry: {line!r}')
4170       Переходит к следующей итерации — continue
4171     Записывает в tag значение line.split("Tag=")[1]
4172     Записывает в tag значение tag.split(',', 1)[0]
4173     Записывает в tag значение tag.strip('"')
4174     Вызывает tags.append(tag)
4175 Возвращает tags
```

<a id="sym-2114041"></a>

## read_local_roles_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4178 · function

```
Optional[list[str]] read_local_roles_file(uproject_path: str, roles_filename: str)
```

AST · строки 4178–4197

```
4179 Операция — '''
    Parse the VP roles tag file from a project on the local file system.

    Returns None when the file cannot be read to distinguish from "no roles".
    '''
4184 Записывает в uproject_path значение uproject_path.replace('"', '')
4185 Если not uproject_path or not roles_filename
4186   Возвращает None
4188 Записывает в roles_path значение pathlib.Path(uproject_path).parent / 'Config' / 'Tags' / roles_filename
4189 Защищённый блок — try
4190   Записывает в content значение roles_path.read_text(encoding='utf-8-sig')
4191   Обработчик исключения — except FileNotFoundError
4192     Возвращает None
4193   Обработчик исключения — except (OSError, UnicodeError) as exc
4194     Вызывает LOGGER.warning(f'Could not read local roles file {roles_path}: {exc}')
4195     Возвращает None
4197 Возвращает parse_unreal_tag_file(content.splitlines())
```

<a id="sym-2114042"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4214 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 4214–4226

```
4215 Записывает в self._autojoin_visible значение True
4216 Записывает в self._is_engine_synched значение True
4217 Записывает в self._is_project_synched значение True
4218 Записывает в self._needs_rebuild значение False
4219 Записывает в self._exclude_from_build значение False
4220 Записывает в self._desired_build_button_tooltip значение "Build changelist"
4221 Записывает в self.exclude_from_insights значение False
4223 Вызывает super().__init__(name, device_hash, address, icons, parent=parent)
4225 Вызывает CONFIG.P4_ENABLED.signal_setting_changed.connect( lambda _, enabled: self.sync_button.setVisible(enabled))
```

<a id="sym-2114043"></a>

## app_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4229 · function

```
app_name(self)
```

AST · строки 4229–4230

```
4230 Возвращает 'Unreal'
```

<a id="sym-2114044"></a>

## exclude_from_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4233 · function

```
exclude_from_build(self)
```

AST · строки 4233–4234

```
4234 Возвращает self._exclude_from_build
```

<a id="sym-2114045"></a>

## update_exclude_from_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4236 · function

```
update_exclude_from_build(self, exclude_from_build, update_ui=True)
```

AST · строки 4236–4250

```
4237 Записывает в self._exclude_from_build значение exclude_from_build
4238 Если not update_ui
4239   Завершает вызов без значения
4241 Если exclude_from_build
4242   Вызывает self.engine_changelist_label.hide()
4243   Вызывает self._update_build_button_tooltip()
4244   Вызывает sb_widgets.set_qt_property(self.build_button, 'not_built', False)
4245 Иначе
4246   Вызывает self.engine_changelist_label.show()
4247   Вызывает self._refresh_build_info_ui()
4249 Вызывает self.build_button.setDisabled(exclude_from_build)
4250 Вызывает self._update_engine_cl_label()
```

<a id="sym-2114046"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4252 · function

```
_add_control_buttons(self)
```

AST · строки 4252–4324

```
4253 Вызывает super()._add_control_buttons()
4255 Записывает в changelist_layout значение QtWidgets.QVBoxLayout()
4256 Записывает в self.engine_changelist_label значение QtWidgets.QLabel()
4257 Вызывает self.engine_changelist_label.setObjectName('changelist')
4258 Вызывает self.engine_changelist_label.setToolTip(BASE_ENGINE_CL_TOOLTIP)
4259 Вызывает self.engine_changelist_label.setTextInteractionFlags(QtCore.Qt.TextSelectableByMouse)
4260 Вызывает changelist_layout.addWidget(self.engine_changelist_label)
4262 Записывает в self.project_changelist_label значение QtWidgets.QLabel()
4263 Вызывает self.project_changelist_label.setObjectName('changelist')
4264 Вызывает self.project_changelist_label.setToolTip(BASE_PROJECT_CL_TOOLTIP)
4265 Вызывает self.project_changelist_label.setTextInteractionFlags(QtCore.Qt.TextSelectableByMouse)
4266 Вызывает changelist_layout.addWidget(self.project_changelist_label)
4268 Записывает в spacer значение QtWidgets.QSpacerItem( 0, 20, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum)
4272 Вызывает self.layout.addLayout(changelist_layout)
4274 Записывает в CONTROL_BUTTON_ICON_SIZE значение QtCore.QSize(21, 21)
4276 Записывает в self.sync_button значение self.add_control_button( icon_size=CONTROL_BUTTON_ICON_SIZE, checkable=False, tool_tip='Sync changelist', hover_focus=False, name='sync')
4283 Записывает в self.build_button значение self.add_control_button( icon_size=CONTROL_BUTTON_ICON_SIZE, checkable=False, tool_tip='Build changelist', hover_focus=False, name='build')
4290 Вызывает self.layout.addItem(spacer)
4292 Записывает в self.autojoin_mu значение DeviceAutoJoinMUServerUI("")
4293 Записывает в button значение self.autojoin_mu.make_button(self)
4294 Вызывает button.setVisible(self._autojoin_visible)
4295 Вызывает self.layout.setAlignment(button, QtCore.Qt.AlignVCenter)
4296 Вызывает self.add_widget_to_layout(button)
4298 Вызывает self.assign_button_to_name("autojoin_mu", button)
4300 Записывает в self.open_button значение self.add_control_button( icon_size=CONTROL_BUTTON_ICON_SIZE, tool_tip=f'Start {self.app_name}', hover_focus=False, name='open')
4306 Записывает в self.connect_button значение self.add_control_button( icon_size=CONTROL_BUTTON_ICON_SIZE, tool_tip='Connect to listener', hover_focus=False, name='connect')
4312 Вызывает self.sync_button.clicked.connect(self.sync_button_clicked)
4313 Вызывает self.build_button.clicked.connect(self.build_button_clicked)
4314 Вызывает self.connect_button.clicked.connect(self.connect_button_clicked)
4315 Вызывает self.open_button.clicked.connect(self.open_button_clicked)
4318 Вызывает self.open_button.setDisabled(True)
4319 Вызывает self.sync_button.setDisabled(True)
4320 Вызывает self.build_button.setDisabled(True)
4322 Вызывает self.project_changelist_label.hide()
4323 Вызывает self.engine_changelist_label.hide()
4324 Вызывает self.sync_button.hide()
```

<a id="sym-2114047"></a>

## can_sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4326 · function

```
can_sync(self)
```

AST · строки 4326–4327

```
4327 Возвращает self.sync_button.isEnabled()
```

<a id="sym-2114048"></a>

## can_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4329 · function

```
can_build(self)
```

AST · строки 4329–4330

```
4330 Возвращает self.build_button.isEnabled()
```

<a id="sym-2114049"></a>

## _open

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4332 · function

```
_open(self)
```

AST · строки 4332–4336

```
4334 Вызывает self.open_button.setChecked(True)
4336 Вызывает self.signal_device_widget_open.emit(self)
```

<a id="sym-2114050"></a>

## _close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4338 · function

```
_close(self)
```

AST · строки 4338–4342

```
4340 Вызывает self.open_button.setChecked(False)
4342 Вызывает self.signal_device_widget_close.emit(self)
```

<a id="sym-2114051"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4344 · function

```
_connect(self)
```

AST · строки 4344–4348

```
4345 Вызывает self._update_connected_ui()
4348 Вызывает self.signal_device_widget_connect.emit(self)
```

<a id="sym-2114052"></a>

## _disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4350 · function

```
_disconnect(self)
```

AST · строки 4350–4355

```
4351 Операция — ''' Called when user disconnects '''
4352 Вызывает self._update_disconnected_ui()
4355 Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2114053"></a>

## _update_disconnected_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4357 · function

```
_update_disconnected_ui(self)
```

AST · строки 4357–4376

```
4358 Операция — ''' Updates the UI of the device to reflect disconnected status '''
4360 Вызывает self.connect_button.setChecked(False)
4361 Вызывает self.connect_button.setToolTip('Connect to listener')
4364 Вызывает self.project_changelist_label.hide()
4365 Вызывает self.engine_changelist_label.hide()
4366 Вызывает self.sync_button.hide()
4369 Вызывает self.open_button.setDisabled(True)
4370 Вызывает self.sync_button.setDisabled(True)
4371 Вызывает self.build_button.setDisabled(True)
4373 Вызывает sb_widgets.set_qt_property(self.sync_button, 'not_synched', False)
4374 Вызывает sb_widgets.set_qt_property(self.sync_button, 'not_built', False)
4375 Вызывает sb_widgets.set_qt_property(self.build_button, 'not_synched', False)
4376 Вызывает sb_widgets.set_qt_property(self.build_button, 'not_built', False)
```

<a id="sym-2114054"></a>

## _update_connected_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4378 · function

```
_update_connected_ui(self)
```

AST · строки 4378–4386

```
4379 Операция — ''' Updates the UI of the device to reflect connected status. '''
4381 Вызывает self.connect_button.setChecked(True)
4382 Вызывает self.connect_button.setToolTip('Disconnect from listener')
4384 Вызывает self.open_button.setDisabled(False)
4385 Вызывает self.sync_button.setDisabled(False)
4386 Вызывает self.build_button.setDisabled(self.exclude_from_build)
```

<a id="sym-2114055"></a>

## update_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4388 · function

```
update_status(self, status, previous_status, device=None)
```

AST · строки 4388–4450

```
4389 Вызывает super().update_status(status, previous_status, device)
4391 Если status <= DeviceStatus.CONNECTING
4392   Вызывает self._update_disconnected_ui()
4393 Иначе
4394   Вызывает self._update_connected_ui()
4398 Вызывает self.connect_button.setDisabled(False)
4400 Если status == DeviceStatus.CONNECTING
4401   Вызывает self.connect_button.setDisabled(True)
4402   Вызывает self.connect_button.setToolTip('Connecting to listener...')
4403 Иначе, если status == DeviceStatus.CLOSED
4404   Вызывает self.open_button.setDisabled(False)
4405   Вызывает self.open_button.setChecked(False)
4406   Вызывает self.sync_button.setDisabled(False)
4407   Вызывает self.build_button.setDisabled(self.exclude_from_build)
4408   Если self.exclude_from_build
4409     Вызывает self.engine_changelist_label.hide()
4410 Иначе, если status == DeviceStatus.CLOSING
4411   Вызывает self.open_button.setDisabled(True)
4412   Вызывает self.open_button.setChecked(True)
4413   Вызывает self.sync_button.setDisabled(True)
4414   Вызывает self.build_button.setDisabled(True)
4415 Иначе, если status == DeviceStatus.SYNCING
4416   Вызывает self.open_button.setDisabled(True)
4417   Вызывает self.sync_button.setDisabled(True)
4418   Вызывает self.build_button.setDisabled(True)
4419   Вызывает self.engine_changelist_label.hide()
4420   Вызывает self.project_changelist_label.setText('Syncing...')
4421 Иначе, если status == DeviceStatus.BUILDING
4422   Вызывает self.open_button.setDisabled(True)
4423   Вызывает self.sync_button.setDisabled(True)
4424   Вызывает self.build_button.setDisabled(True)
4425   Вызывает self.engine_changelist_label.hide()
4426   Вызывает self.project_changelist_label.setText('Building...')
4427 Иначе, если status == DeviceStatus.OPEN
4428   Вызывает self.open_button.setDisabled(False)
4429   Вызывает self.open_button.setChecked(True)
4430   Вызывает self.sync_button.setDisabled(True)
4431   Вызывает self.build_button.setDisabled(True)
4432 Иначе, если status == DeviceStatus.READY
4433   Вызывает self.open_button.setDisabled(False)
4434   Вызывает self.open_button.setChecked(True)
4435   Вызывает self.sync_button.setDisabled(True)
4436   Вызывает self.build_button.setDisabled(True)
4437 Иначе, если status == DeviceStatus.PACKAGING
4438   Вызывает self.open_button.setDisabled(True)
4439   Вызывает self.sync_button.setDisabled(True)
4440   Вызывает self.build_button.setDisabled(True)
4441   Вызывает self.engine_changelist_label.hide()
4442   Вызывает self.project_changelist_label.setText('Packaging...')
4444 Если self.open_button.isChecked()
4445   Если self.open_button.isEnabled()
4446     Вызывает self.open_button.setToolTip(f'Stop {self.app_name}')
4447   Иначе
4448     Вызывает self.open_button.setToolTip(f'Stopping {self.app_name}...')
4449 Иначе
4450   Вызывает self.open_button.setToolTip(f'Start {self.app_name}')
```

<a id="sym-2114056"></a>

## update_project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4452 · function

```
update_project_changelist(self, required_cl: str | None, current_device_cl: str)
```

AST · строки 4452–4466

```
4453 Вызывает self.project_changelist_label.setText(f'P: {current_device_cl}')
4454 Вызывает self.project_changelist_label.setToolTip('Project CL')
4456 Вызывает self.project_changelist_label.show()
4457 Вызывает self.sync_button.show()
4458 Вызывает self.build_button.show()
4460 Защищённый блок — try
4461   Записывает в required_cl_int значение int(required_cl)
4462   Обработчик исключения — except (TypeError, ValueError)
4463     Вызывает self.sync_button.hide()
4465 Записывает в is_synched значение required_cl is None or str(required_cl) == str(current_device_cl)
4466 Вызывает self._set_project_changelist_is_synched(is_synched)
```

<a id="sym-2114057"></a>

## update_build_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4468 · function

```
update_build_status(self, device, step, percent)
```

AST · строки 4468–4472

```
4469 Вызывает self.project_changelist_label.setText(f'Building...{percent}')
4470 Вызывает self.project_changelist_label.setToolTip(step)
4472 Вызывает self.project_changelist_label.show()
```

<a id="sym-2114058"></a>

## update_sync_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4474 · function

```
update_sync_status(self, device, percent)
```

AST · строки 4474–4479

```
4475 Вызывает self.project_changelist_label.setText(f'Syncing...{percent}')
4476 Вызывает self.project_changelist_label.setToolTip( 'Syncing from Version Control')
4479 Вызывает self.project_changelist_label.show()
```

<a id="sym-2114059"></a>

## update_package_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4482 · function

```
update_package_status(self, device: Device, step: str, percentstr: str)
```

AST · строки 4482–4497

```
4483 Если threading.current_thread() is not threading.main_thread()
4484   Вызывает QtCore.QMetaObject.invokeMethod( self, 'update_package_status', QtCore.Qt.QueuedConnection, QtCore.Q_ARG(Device, device), QtCore.Q_ARG(str, step), QtCore.Q_ARG(str, percentstr) )
4492   Завершает вызов без значения
4494 Вызывает self.project_changelist_label.setText(f'Packaging...{percentstr}')
4495 Вызывает self.project_changelist_label.setToolTip(step)
4497 Вызывает self.project_changelist_label.show()
```

<a id="sym-2114060"></a>

## update_engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4499 · function

```
update_engine_changelist( self, required_cl: str | None, device: DeviceUnreal, )
```

AST · строки 4499–4523

```
4504 Если not CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
4505   Завершает вызов без значения
4507 Записывает в synced_cl значение device.engine_changelist
4509 Вызывает self.engine_changelist_label.setText(f'E: {synced_cl}')
4510 Если not self.exclude_from_build
4511   Вызывает self.engine_changelist_label.show()
4513 Вызывает self.sync_button.show()
4514 Вызывает self.build_button.show()
4516 Защищённый блок — try
4517   Записывает в required_cl_int значение int(required_cl)
4518   Обработчик исключения — except (TypeError, ValueError)
4519     Вызывает self.sync_button.hide()
4521 Записывает в is_synched значение required_cl is None or str(required_cl) == str(synced_cl)
4522 Вызывает self._set_engine_changelist_is_synched(is_synched)
4523 Вызывает self.update_build_info(device)
```

<a id="sym-2114061"></a>

## _set_project_changelist_is_synched

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4525 · function

```
_set_project_changelist_is_synched(self, is_synched: bool)
```

AST · строки 4525–4530

```
4526 Записывает в self._is_project_synched значение is_synched
4527 Вызывает sb_widgets.set_qt_property(self.project_changelist_label, 'not_synched', not is_synched)
4529 Вызывает self._update_cl_widget_tooltip(self.project_changelist_label, BASE_PROJECT_CL_TOOLTIP, self._is_project_synched)
4530 Вызывает self._update_sync_button()
```

<a id="sym-2114062"></a>

## _set_engine_changelist_is_synched

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4532 · function

```
_set_engine_changelist_is_synched(self, is_synched: bool)
```

AST · строки 4532–4537

```
4533 Записывает в self._is_engine_synched значение is_synched
4534 Вызывает self._update_engine_cl_label()
4536 Вызывает self._update_cl_widget_tooltip(self.engine_changelist_label, BASE_ENGINE_CL_TOOLTIP, self._is_engine_synched)
4537 Вызывает self._update_sync_button()
```

<a id="sym-2114063"></a>

## _update_sync_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4539 · function

```
_update_sync_button(self)
```

AST · строки 4539–4541

```
4540 Записывает в needs_resync значение not self._is_project_synched or not self._is_engine_synched
4541 Вызывает sb_widgets.set_qt_property(self.sync_button, 'not_synched', needs_resync)
```

<a id="sym-2114064"></a>

## update_build_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4543 · function

```
update_build_info( self, device: DeviceUnreal, )
```

AST · строки 4543–4579

```
4547 Записывает в self._needs_rebuild значение False
4548 Записывает в details значение ''
4550 Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
4551   Записывает в eng_differs значение device._built_eng_changelist != device._synced_changelist
4552   Записывает в eng_code_differs значение device._built_eng_compatible_cl != device._synced_compatible_cl
4553   Если (eng_differs or eng_code_differs)
4554     Записывает в self._needs_rebuild значение True
4555     Обновляет details операцией += с (f"\nBuilt engine CL: {device._built_eng_changelist}" f" (Code: {device._built_eng_compatible_cl})")
4558   Записывает в proj_differs значение device._built_proj_changelist != device._synced_changelist
4559   Записывает в proj_code_differs значение device._built_proj_compatible_cl != device._synced_compatible_cl
4560   Если (proj_differs or proj_code_differs)
4561     Записывает в self._needs_rebuild значение True
4562     Обновляет details операцией += с (f"\nBuilt project CL: {device._built_proj_changelist}" f" (Code: {device._built_proj_compatible_cl})")
4565 Записывает в desired_tooltip значение 'Build changelist'
4567 Если self._needs_rebuild
4568   Обновляет desired_tooltip операцией += с "\n\nBuild required.\n\n"
4569 Иначе
4570   Обновляет desired_tooltip операцией += с " (not required - built CL matches synced CL)\n\n"
4572 Обновляет desired_tooltip операцией += с (f"Synced CL: {device._synced_changelist} " f"(Code: {device._synced_compatible_cl})")
4575 Обновляет desired_tooltip операцией += с details
4577 Записывает в self._desired_build_button_tooltip значение desired_tooltip
4578 Вызывает self._update_build_button_tooltip()
4579 Вызывает self._refresh_build_info_ui()
```

<a id="sym-2114065"></a>

## _refresh_build_info_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4581 · function

```
_refresh_build_info_ui(self)
```

AST · строки 4581–4587

```
4582 Записывает в should_update_ui значение not self.exclude_from_build
4583 Если should_update_ui
4584   Вызывает sb_widgets.set_qt_property(self.build_button, 'not_built', self._needs_rebuild)
4585   Вызывает self._update_build_button_tooltip()
4586   Вызывает self._update_engine_cl_label()
4587   Вызывает self._update_cl_widget_tooltip(self.engine_changelist_label, BASE_ENGINE_CL_TOOLTIP, self._is_engine_synched)
```

<a id="sym-2114066"></a>

## _update_build_button_tooltip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4589 · function

```
_update_build_button_tooltip(self)
```

AST · строки 4589–4593

```
4590 Если self.exclude_from_build
4591   Вызывает self.build_button.setToolTip("Excluded from build (see device settings)")
4592 Иначе
4593   Вызывает self.build_button.setToolTip(self._desired_build_button_tooltip)
```

<a id="sym-2114067"></a>

## _update_engine_cl_label

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4595 · function

```
_update_engine_cl_label(self)
```

AST · строки 4595–4607

```
4596 Если self.exclude_from_build
4597   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_synched', False)
4598   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_built', False)
4599 Если not self._is_engine_synched
4600   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_synched', True)
4601   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_built', False)
4602 Иначе, если self._needs_rebuild
4603   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_synched', False)
4604   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_built', True)
4605 Иначе
4606   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_synched', False)
4607   Вызывает sb_widgets.set_qt_property(self.engine_changelist_label, 'not_built', False)
```

<a id="sym-2114068"></a>

## _update_cl_widget_tooltip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4609 · function

```
_update_cl_widget_tooltip(self, label: QtWidgets.QLabel, base_tooltip: str, is_synched: bool)
```

AST · строки 4609–4618

```
4610 Записывает в tooltip значение base_tooltip
4612 Если not is_synched
4613   Обновляет tooltip операцией += с "\nNot synced to selected CL"
4615 Если self._needs_rebuild
4616   Обновляет tooltip операцией += с "\nSynced CL not built"
4618 Вызывает label.setToolTip(tooltip)
```

<a id="sym-2114069"></a>

## sync_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4620 · function

```
sync_button_clicked(self)
```

AST · строки 4620–4621

```
4621 Вызывает self.signal_device_widget_sync.emit(self)
```

<a id="sym-2114070"></a>

## build_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4623 · function

```
build_button_clicked(self)
```

AST · строки 4623–4624

```
4624 Вызывает self.signal_device_widget_build.emit(self)
```

<a id="sym-2114071"></a>

## open_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4626 · function

```
open_button_clicked(self)
```

AST · строки 4626–4630

```
4627 Если self.open_button.isChecked()
4628   Вызывает self._open()
4629 Иначе
4630   Вызывает self._close()
```

<a id="sym-2114072"></a>

## connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4632 · function

```
connect_button_clicked(self)
```

AST · строки 4632–4636

```
4633 Если self.connect_button.isChecked()
4634   Вызывает self._connect()
4635 Иначе
4636   Вызывает self._disconnect()
```

<a id="sym-2114073"></a>

## populate_context_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 4638 · function

```
populate_context_menu(self, cmenu: QtWidgets.QMenu)
```

AST · строки 4638–4673

```
4639 Операция — ''' Called to populate the given context menu with any desired actions '''
4642 Вызывает cmenu.addSeparator()
4645 Записывает в exclude_build_action значение cmenu.addAction("Exclude from build")
4646 Вызывает exclude_build_action.setCheckable(True)
4647 Вызывает exclude_build_action.setChecked(self.exclude_from_build)
4648 Вызывает exclude_build_action.triggered.connect(lambda: self.signal_exclude_from_build_toggled.emit())
4650 Записывает в exclude_insights_action значение cmenu.addAction("Exclude from Insights traces")
4651 Вызывает exclude_insights_action.setCheckable(True)
4652 Вызывает exclude_insights_action.setChecked(self.exclude_from_insights)
4653 Вызывает exclude_insights_action.triggered.connect(lambda: self.signal_exclude_from_insights_toggled.emit())
4655 Вызывает cmenu.addSeparator()
4658 Вызывает cmenu.addAction("Open fetched log", lambda: self.signal_open_last_log.emit(self))
4661 Если hasattr(self, '_device') and self._device and self._device.status >= DeviceStatus.OPEN
4662   Вызывает cmenu.addAction("View Live Log", lambda: self.signal_start_live_log.emit(self))
4664 Вызывает cmenu.addAction("Open fetched trace", lambda: self.signal_open_last_trace.emit(self))
4665 Вызывает cmenu.addAction("Copy last launch command", lambda: self.signal_copy_last_launch_command.emit(self))
4667 Вызывает cmenu.addSeparator()
4670 Если self.connect_button.isChecked()
4671   Записывает в fill_ddc_menu значение cmenu.addMenu("Fill DDC (Prepare Shaders)")
4672   Вызывает fill_ddc_menu.addAction("Current Level", lambda: self.signal_device_widget_fill_ddc.emit(self, True))
4673   Вызывает fill_ddc_menu.addAction("All Levels", lambda: self.signal_device_widget_fill_ddc.emit(self, False))
```

<a id="sym-2114074"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 30 · function

```
__init__( self, parent: RedeployListenerDialog, address: str, port: int )
```

AST · строки 30–75

```
36 Вызывает super().__init__(parent)
38 Записывает в self.dlg_parent значение parent
39 Вызывает self.dlg_parent.signal_listener_changed.connect(self.refresh_ui)
41 Записывает в self.address значение address
42 Записывает в self.port значение port
44 Записывает в self.client значение ListenerClient(self.address, self.port, parent=self)
45 Вызывает self.client.listener_qt_handler.listener_connecting.connect( lambda _: self.version_label.setText('Connecting...'))
47 Вызывает self.client.listener_qt_handler.listener_connection_failed.connect( lambda _: self.version_label.setText('Connection failed'))
50 Записывает в self.client.delegates['state'] значение self.on_listener_state
51 Записывает в self.client.delegates['redeploy server status'] значение self.on_redeploy_server_status
55 Записывает в self.client.delegates['program started'] значение lambda _: None
56 Записывает в self.client.delegates['program ended'] значение lambda _: None
57 Записывает в self.client.delegates['program killed'] значение lambda _: None
58 Записывает в self.client.delegates['programstdout'] значение lambda _: None
60 Записывает в self.devices значение []
61 Обновляет self.version операцией : Optional[version_helpers.ListenerVersion] = с None
63 Вызывает self.signal_refresh_ui.connect(self.refresh_ui)
65 Записывает в self.endpoint_label значение QtWidgets.QLabel(f"{self.address}:{self.port}")
66 Вызывает self.endpoint_label.setObjectName('endpoint_label')
68 Записывает в self.devices_label значение QtWidgets.QLabel('')
69 Вызывает self.devices_label.setObjectName('devices_label')
71 Записывает в self.version_label значение QtWidgets.QLabel('')
72 Вызывает self.version_label.setObjectName('version_label')
74 Записывает в self.redeploy_checkbox значение QtWidgets.QCheckBox()
75 Вызывает self.redeploy_checkbox.setObjectName('redeploy_checkbox')
```

<a id="sym-2114075"></a>

## refresh_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 78 · function

```
refresh_ui(self)
```

AST · строки 78–96

```
79 Если not self.version
80   Завершает вызов без значения
82 Записывает в version_str значение version_helpers.version_str(self.version)
83 Если not version_helpers.listener_is_compatible(self.version)
84   Записывает в version_color значение COLOR_RED
85   Вызывает self.redeploy_checkbox.setChecked(True)
86 Иначе, если (self.dlg_parent.listener_ver and self.dlg_parent.listener_ver > self.version)
88   Записывает в version_color значение COLOR_YELLOW
89   Вызывает self.redeploy_checkbox.setChecked(True)
90 Иначе
91   Записывает в version_color значение COLOR_GREEN
92   Вызывает self.redeploy_checkbox.setChecked(False)
94 Записывает в rich_ver значение f'<span style="color: {version_color}">{version_str}</span>'
96 Вызывает self.version_label.setText(f"Version {rich_ver}")
```

<a id="sym-2114076"></a>

## on_redeploy_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 99 · function

```
on_redeploy_clicked(self)
```

AST · строки 99–101

```
100 Если self.redeploy_checkbox.isChecked()
101   Вызывает self.do_redeploy()
```

<a id="sym-2114077"></a>

## do_redeploy

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 103 · function

```
do_redeploy(self)
```

AST · строки 103–112

```
104 Если not version_helpers.listener_supports_redeploy(self.version)
105   Завершает вызов без значения
107 Если not self.dlg_parent.listener_exe_base64 or not self.dlg_parent.listener_exe_sha1sum
108   Вызывает self.signal_result.emit(False, 'Tried to do_redeploy, but listener unavailable')
109   Завершает вызов без значения
111 Записывает в _, req значение message_protocol.create_redeploy_listener_message(self.dlg_parent.listener_exe_base64, self.dlg_parent.listener_exe_sha1sum)
112 Вызывает self.client.send_message(req)
```

<a id="sym-2114078"></a>

## connect_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 115 · function

```
connect_client(self)
```

AST · строки 115–124

```
117 Если threading.current_thread() is not threading.main_thread()
118   Вызывает QtCore.QMetaObject.invokeMethod(self, 'connect_client', QtCore.Qt.QueuedConnection)
119   Завершает вызов без значения
122 Вызывает self.client.disconnect()
123 Записывает в self.client.disconnect_delegate значение self.on_disconnect
124 Вызывает self.client.connect(timeout=CONNECT_TIMEOUT_SECONDS)
```

<a id="sym-2114079"></a>

## on_disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 126 · function

```
on_disconnect(self, unexpected, exception)
```

AST · строки 126–133

```
127 Записывает в self.version значение None
129 Если unexpected
130   Вызывает self.signal_result.emit(False, 'Unexpected disconnect', exception)
132 Вызывает self.signal_refresh_ui.emit()
133 Вызывает self.connect_client()
```

<a id="sym-2114080"></a>

## on_listener_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 135 · function

```
on_listener_state(self, message)
```

AST · строки 135–141

```
136 Записывает в self.version значение version_helpers.listener_ver_from_state_message(message)
137 Если not self.version
138   Вызывает self.signal_result.emit(False, 'Unable to parse listener version')
139   Завершает вызов без значения
141 Вызывает self.signal_refresh_ui.emit()
```

<a id="sym-2114081"></a>

## on_redeploy_server_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 143 · function

```
on_redeploy_server_status(self, message)
```

AST · строки 143–151

```
144 Операция — ''' "redeploy server status" tells us whether the redeploy succeeded from the server's POV '''
145 Если message.get('bAck', False) != True
146   Вызывает self.signal_result.emit(False, f"Server redeploy NACK: {message}")
147   Завершает вызов без значения
150 Записывает в self.client.disconnect_delegate значение None
151 Вызывает self.connect_client()
```

<a id="sym-2114082"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 157 · function

```
__init__(self, devices, listener_watcher, parent=None)
```

AST · строки 157–236

```
158 Вызывает super().__init__(parent=parent, f=QtCore.Qt.WindowCloseButtonHint)
160 Записывает в self.listener_watcher значение listener_watcher
162 Обновляет self.endpoints операцией : Dict[tuple, RedeployListenerEndpoint] = с {}
164 Обновляет self.listener_ver операцией : Optional[version_helpers.ListenerVersion] = с None
165 Обновляет self.listener_exe_base64 операцией : Optional[str] = с None
166 Обновляет self.listener_exe_sha1sum операцией : Optional[str] = с None
168 Вызывает self.setWindowTitle('Listener Redeployer')
170 Вызывает self.finished.connect(self.on_dialog_finished)
172 Записывает в NUM_COLS значение 4
174 Записывает в layout значение QtWidgets.QGridLayout(self)
175 Вызывает self.setLayout(layout)
176 Вызывает layout.setHorizontalSpacing(20)
177 Записывает в row_idx значение 0
180 Вызывает layout.addWidget(QtWidgets.QLabel('<b>Local Listener</b>'), row_idx, 0, 1, NUM_COLS)
181 Обновляет row_idx операцией += с 1
184 Записывает в self.listener_path_label значение QtWidgets.QLabel('')
185 Вызывает layout.addWidget(self.listener_path_label, row_idx, 0, 1, 3)
187 Записывает в self.listener_ver_label значение QtWidgets.QLabel('')
188 Вызывает layout.addWidget(self.listener_ver_label, row_idx, 3)
190 Обновляет row_idx операцией += с 1
193 Вызывает layout.addWidget(QtWidgets.QLabel(''), row_idx, 0, 1, 3)
194 Обновляет row_idx операцией += с 1
197 Вызывает layout.addWidget(QtWidgets.QLabel('<b>Remote Listeners</b>'), row_idx, 0, 1, NUM_COLS)
198 Обновляет row_idx операцией += с 1
201 Цикл — for device in devices
202   Записывает в ep_addr значение (device.unreal_client.address, device.unreal_client.port)
203   Если ep_addr not in self.endpoints
204     Записывает в endpoint значение RedeployListenerEndpoint(self, device.unreal_client.address, device.unreal_client.port)
205     Вызывает endpoint.signal_result.connect(self.on_endpoint_result)
206     Вызывает endpoint.signal_refresh_ui.connect(self.refresh_ui)
207     Вызывает endpoint.redeploy_checkbox.stateChanged.connect( lambda: self.redeploy_btn.setEnabled( any(ep.redeploy_checkbox.isChecked() for ep in self.endpoints.values())) )
212     Вызывает endpoint.client.connect()
213     Вызывает layout.addWidget(endpoint.redeploy_checkbox, row_idx, 0)
214     Вызывает layout.addWidget(endpoint.endpoint_label, row_idx, 1)
215     Вызывает layout.addWidget(endpoint.devices_label, row_idx, 2)
216     Вызывает layout.addWidget(endpoint.version_label, row_idx, 3)
217     Записывает в self.endpoints[ep_addr] значение endpoint
218     Обновляет row_idx операцией += с 1
220   Вызывает self.endpoints[ep_addr].devices.append(device)
223 Вызывает layout.addWidget(QtWidgets.QLabel(''), row_idx, 0, 1, 3)
224 Обновляет row_idx операцией += с 1
227 Записывает в self.redeploy_btn значение QtWidgets.QPushButton('Redeploy Selected')
228 Вызывает self.redeploy_btn.clicked.connect(self.on_redeploy_clicked)
229 Вызывает self.redeploy_btn.setEnabled(False)
230 Вызывает layout.addWidget(self.redeploy_btn, row_idx, 0, 1, NUM_COLS)
232 Цикл — for endpoint in self.endpoints.values()
233   Вызывает endpoint.devices_label.setText(f"{', '.join(d.name for d in endpoint.devices)}")
235 Вызывает self.try_refresh_listener()
236 Вызывает self.listener_watcher.signal_listener_changed.connect(self.on_listener_changed)
```

<a id="sym-2114083"></a>

## try_refresh_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 238 · function

```
try_refresh_listener(self)
```

AST · строки 238–254

```
240 Записывает в self.listener_path значение self.listener_watcher.listener_path
241 Записывает в self.listener_ver значение self.listener_watcher.listener_ver
242 Записывает в self.listener_exe_base64 значение None
243 Записывает в self.listener_exe_sha1sum значение None
244 Если self.listener_ver
245   Защищённый блок — try
246     В контексте — with open(self.listener_path, 'rb') as f
247       Записывает в listener_bytes значение f.read()
248       Записывает в self.listener_exe_base64 значение base64.b64encode(listener_bytes).decode()
249       Записывает в self.listener_exe_sha1sum значение hashlib.sha1(listener_bytes).hexdigest()
250     Обработчик исключения — except BaseException as e
251       Вызывает LOGGER.error(f"Error reading listener from {self.listener_path}", exc_info=e)
253 Вызывает self.signal_listener_changed.emit()
254 Вызывает self.refresh_ui()
```

<a id="sym-2114084"></a>

## redeploy_available

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 256 · function

```
bool redeploy_available(self)
```

AST · строки 256–263

```
257 Если not self.listener_ver or not self.listener_exe_base64 or not self.listener_exe_sha1sum
258   Возвращает False
260 Если not version_helpers.listener_is_compatible(self.listener_ver)
261   Возвращает False
263 Возвращает True
```

<a id="sym-2114085"></a>

## refresh_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 266 · function

```
refresh_ui(self)
```

AST · строки 266–280

```
267 Записывает в listener_path_label_str значение f"<u>{os.path.split(self.listener_path)[1]}</u>"
268 Если not self.listener_ver or not self.listener_exe_base64 or not self.listener_exe_sha1sum
269   Записывает в listener_path_label_str значение (f'<span style="color: {COLOR_RED}">' f'{listener_path_label_str}</span>')
272 Вызывает self.listener_path_label.setText(listener_path_label_str)
273 Вызывает self.listener_path_label.setToolTip(self.listener_path)
275 Записывает в listener_ver_str значение version_helpers.version_str(self.listener_ver) if self.listener_ver else '(N/A)'
276 Если not self.listener_ver or not version_helpers.listener_is_compatible(self.listener_ver)
277   Записывает в listener_ver_str значение (f'<span style="color: {COLOR_RED}">' f'{listener_ver_str}</span>')
280 Вызывает self.listener_ver_label.setText(f"Version {listener_ver_str}")
```

<a id="sym-2114086"></a>

## on_listener_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 283 · function

```
on_listener_changed(self)
```

AST · строки 283–284

```
284 Вызывает self.try_refresh_listener()
```

<a id="sym-2114087"></a>

## on_dialog_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 287 · function

```
on_dialog_finished(self, result: int)
```

AST · строки 287–289

```
288 Цикл — for (ep_addr, endpoint) in self.endpoints.items()
289   Вызывает endpoint.client.disconnect()
```

<a id="sym-2114088"></a>

## on_redeploy_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 292 · function

```
on_redeploy_clicked(self)
```

AST · строки 292–294

```
293 Цикл — for (ep_addr, endpoint) in self.endpoints.items()
294   Вызывает endpoint.on_redeploy_clicked()
```

<a id="sym-2114089"></a>

## on_endpoint_result

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/redeploy_dialog.py, строка 297 · function

```
on_endpoint_result(self, success, details, exc_info: Optional[BaseException])
```

AST · строки 297–301

```
298 Записывает в sender значение self.sender()
299 Операция — assert isinstance(sender, RedeployListenerEndpoint)
300 Записывает в logfn значение LOGGER.info if success else LOGGER.error
301 Вызывает logfn(f"Redeploy endpoint {sender.address}:{sender.port}: {details}", exc_info=exc_info)
```

<a id="sym-2114090"></a>

## print

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 33 · function

```
print(self)
```

AST · строки 33–35

```
34 Операция — from pprint import pprint
35 Вызывает pprint(vars(self))
```

<a id="sym-2114091"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 41 · function

```
__init__(self)
```

AST · строки 41–44

```
42 Записывает в self.ObjectPath значение ''
43 Записывает в self.ObjectClassName значение ''
44 Записывает в self.tags значение {}
```

<a id="sym-2114092"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 54 · function

```
__init__(self)
```

AST · строки 54–57

```
55 Записывает в self.AssetClassName значение ''
56 Записывает в self.ObjectPathWithoutPackageName значение ''
57 Записывает в self.FileOffset значение -1
```

<a id="sym-2114093"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 80 · function

```
__init__(self, fileObj: BinaryIO, allowUnversioned=True)
```

AST · строки 80–90

```
81 Операция — ''' Parses `fileObj` and reads the summary, which has the most basic information about the asset. '''
83 Записывает в self.allowUnversioned значение allowUnversioned
85 Записывает в self.f значение fileObj
87 Вызывает self.f.seek(0, os.SEEK_END)
88 Записывает в self.PackageFileSize значение self.f.tell()
90 Записывает в self.asummary значение self._readUassetSummary()
```

<a id="sym-2114094"></a>

## thumbnailCache

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 93 · function

```
thumbnailCache(self)
```

AST · строки 93–100

```
94 Операция — ''' Lazy read of the thumbnailCache '''
96 Если self._thumbnailCache is not None
97   Возвращает self._thumbnailCache
99 Записывает в self._thumbnailCache значение self._readAssetDataFromThumbnailCache()
100 Возвращает self._thumbnailCache
```

<a id="sym-2114095"></a>

## names

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 103 · function

```
names(self)
```

AST · строки 103–109

```
104 Операция — ''' Lazy read of the "names" of the asset '''
105 Если self._names is not None
106   Возвращает self._names
108 Записывает в self._names значение self._readNames()
109 Возвращает self._names
```

<a id="sym-2114096"></a>

## aregdata

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 112 · function

```
aregdata(self)
```

AST · строки 112–117

```
113 Операция — ''' Lazy read of the asset registry data '''
114 Если self._aregdata is None
115   Записывает в self._aregdata значение self._readAssetRegistryData()
117 Возвращает self._aregdata
```

<a id="sym-2114097"></a>

## readFString

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 119 · function

```
readFString(self)
```

AST · строки 119–142

```
120 Операция — ''' Reads an FString from the current file position '''
121 Записывает в sz, значение struct.unpack('<i',self.f.read(4))
123 Если sz == 0
124   Возвращает ''
126 Записывает в LoadUCS2Char значение False
128 Если sz < 0
129   Записывает в LoadUCS2Char значение True
130   Записывает в sz значение -sz
132 Если LoadUCS2Char
133   Обновляет sz операцией *= с 2
135 Записывает в msg, nullTerminator значение struct.unpack('%dsB' % (sz-1), self.f.read(sz))
137 Если LoadUCS2Char
138   Записывает в msg значение msg[:-1].decode('utf-16')
139 Иначе
140   Записывает в msg значение msg.decode('utf-8')
142 Возвращает msg
```

<a id="sym-2114098"></a>

## skipBytes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 144 · function

```
skipBytes(self,n)
```

AST · строки 144–146

```
145 Операция — ''' Skips the specified number of bytes from current file position '''
146 Вызывает self.f.seek(self.f.tell() + n)
```

<a id="sym-2114099"></a>

## skipTArray

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 148 · function

```
skipTArray(self, typeSz, maxElements=100000)
```

AST · строки 148–155

```
149 Операция — ''' Skips a TArray that holds the specified type size '''
150 Записывает в n значение self.readInt32()
152 Если not (0 <= n <= maxElements)
153   Выбрасывает исключение — raise ValueError("Invalid TArray.Num() == {}".format(n))
155 Вызывает self.skipBytes(n * typeSz)
```

<a id="sym-2114100"></a>

## readBool

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 157 · function

```
readBool(self)
```

AST · строки 157–159

```
158 Записывает в v, значение struct.unpack('<?', self.f.read(1))
159 Возвращает v
```

<a id="sym-2114101"></a>

## readUInt16

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 161 · function

```
readUInt16(self)
```

AST · строки 161–163

```
162 Записывает в v, значение struct.unpack('<H', self.f.read(2))
163 Возвращает v
```

<a id="sym-2114102"></a>

## readUInt32

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 165 · function

```
readUInt32(self)
```

AST · строки 165–167

```
166 Записывает в v, значение struct.unpack('<I', self.f.read(4))
167 Возвращает v
```

<a id="sym-2114103"></a>

## readInt32

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 169 · function

```
readInt32(self)
```

AST · строки 169–171

```
170 Записывает в v, значение struct.unpack('<i', self.f.read(4))
171 Возвращает v
```

<a id="sym-2114104"></a>

## readInt64

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 173 · function

```
readInt64(self)
```

AST · строки 173–175

```
174 Записывает в v, значение struct.unpack('<q', self.f.read(8))
175 Возвращает v
```

<a id="sym-2114105"></a>

## readUInt64

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 177 · function

```
readUInt64(self)
```

AST · строки 177–179

```
178 Записывает в v, значение struct.unpack('<Q', self.f.read(8))
179 Возвращает v
```

<a id="sym-2114106"></a>

## readTArray

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 181 · function

```
readTArray(self, elementreaderfn, maxElements=100000)
```

AST · строки 181–196

```
182 Операция — ''' Reads TArray of any type.

    Args:
        elementreaderfn: A function that reads the element at current file offset.
    '''
187 Записывает в arr значение []
188 Записывает в n значение self.readInt32()
190 Если not (0 <= n <= maxElements)
191   Выбрасывает исключение — raise ValueError("Invalid TArray.Num() == {}".format(n))
193 Цикл — for _ in range(n)
194   Вызывает arr.append(elementreaderfn())
196 Возвращает arr
```

<a id="sym-2114107"></a>

## _readNames

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 198 · function

```
_readNames(self)
```

AST · строки 198–218

```
199 Операция — ''' Read the names of the asset '''
201 Если self.asummary.NameCount <= 0
202   Возвращает []
204 Записывает в fos значение self.asummary.NameOffset
206 Если (fos <= 0) or (fos > self.PackageFileSize)
207   Возвращает []
209 Вызывает self.f.seek(fos)
211 Записывает в names значение []
213 Цикл — for _ in range(self.asummary.NameCount)
214   Записывает в name значение self.readFString()
215   Вызывает self.skipBytes(4)
216   Вызывает names.append(name)
218 Возвращает names
```

<a id="sym-2114108"></a>

## _readAssetRegistryData

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 220 · function

```
_readAssetRegistryData(self)
```

AST · строки 220–260

```
221 Операция — ''' Read the asset registry data. Find code in PackageUtilities.cpp and PackageReader.cpp
    '''
224 Записывает в fos значение self.asummary.AssetRegistryDataOffset
226 Если (fos <= 0) or (fos > self.PackageFileSize)
227   Возвращает []
229 Вызывает self.f.seek(fos)
231 Записывает в DependencyDataOffset значение self.readInt64()
233 Вызывает self.checkFileOffset(DependencyDataOffset)
235 Записывает в nAssets значение self.readInt32()
237 Если nAssets < 0
238   Выбрасывает исключение — raise ValueError('Invalid number of {} AssetRegistryDatas'.format(nAssets))
240 Записывает в assets значение []
242 Цикл — for _ in range(nAssets)
243   Записывает в asset значение AssetRegistryData()
244   Записывает в asset.ObjectPath значение self.readFString()
245   Записывает в asset.ObjectClassName значение self.readFString()
247   Вызывает assets.append(asset)
249   Записывает в nTags значение self.readInt32()
250   Записывает в asset.tags значение {}
252   Цикл — for _ in range(nTags)
253     Защищённый блок — try
254       Записывает в key значение self.readFString()
255       Записывает в val значение self.readFString()
256       Записывает в asset.tags[key] значение val
257       Обработчик исключения — except FStringError
258         Возвращает assets
260 Возвращает assets
```

<a id="sym-2114109"></a>

## checkFileOffset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 262 · function

```
checkFileOffset(self, fos)
```

AST · строки 262–267

```
263 Операция — ''' Convenience function to sanity-check file offsets '''
266 Если (fos < 0) or (fos > self.PackageFileSize)
267   Выбрасывает исключение — raise ValueError('Invalid file offset of {} given file size of {}'.format(fos, self.PackageFileSize))
```

<a id="sym-2114110"></a>

## checkCompressionFlags

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 269 · function

```
checkCompressionFlags(self, flags)
```

AST · строки 269–277

```
270 Операция — ''' Checks the compression flags for invalid values '''
271 Записывает в COMPRESS_DeprecatedFormatFlagsMask значение 0x0F
272 Записывает в COMPRESS_OptionsFlagsMask значение 0xF0
274 Записывает в CompressionFlagsMask значение COMPRESS_DeprecatedFormatFlagsMask | COMPRESS_OptionsFlagsMask
276 Если (flags & (~CompressionFlagsMask))
277   Выбрасывает исключение — raise ValueError("Invalid CompressionFlags")
```

<a id="sym-2114111"></a>

## checkAssetVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 279 · function

```
checkAssetVersion(self, Major, Minor, Patch)
```

AST · строки 279–289

```
280 Операция — ''' Checks the asset version '''
281 Записывает в MinMajor значение 4
282 Записывает в MinMinor значение 27
284 Если Major == 0
285   Если not self.allowUnversioned
286     Выбрасывает исключение — raise ValueError('Unversioned asset parsing not allowed')
287 Иначе, если (Major < MinMajor or (Major == MinMajor and Minor < MinMinor))
288   Выбрасывает исключение — raise ValueError('We cannot parse assets older than {}.{}, and this one was created with {}.{}'.format( MinMajor, MinMinor, Major, Minor))
```

<a id="sym-2114112"></a>

## _readUassetSummary

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 291 · function

```
_readUassetSummary(self)
```

AST · строки 291–409

```
292 Операция — ''' Read the package summary of the asset
    '''
294 Вызывает self.f.seek(0)
296 Записывает в s значение UassetSummary()
298 Записывает в s.Tag значение self.readUInt32()
300 Если s.Tag != 0x9e2a83c1
301   Выбрасывает исключение — raise ValueError('Not a valid uasset!')
303 Записывает в s.LegacyFileVersion значение self.readInt32()
305 Если s.LegacyFileVersion not in [-7,-8,-9]
306   Выбрасывает исключение — raise ValueError('LegacyFileVersion {} is non handled by this parser'.format(s.LegacyFileVersion))
308 Записывает в s.LegacyUE3Version значение self.readInt32()
309 Записывает в s.FileVersionUE4 значение self.readInt32()
311 Если s.LegacyFileVersion <= -8
312   Записывает в s.FileVersionUE5 значение self.readInt32()
313 Иначе
314   Записывает в s.FileVersionUE5 значение 0
316 Записывает в s.FileVersionLicenseeUE4 значение self.readUInt32()
318 Записывает в KNOWN_SUPPORTED_UE5VER значение 1018
319 Если s.FileVersionUE5 > KNOWN_SUPPORTED_UE5VER
320   Вызывает LOGGER.warning(f"{self.f.name}: ObjectUE5Version {s.FileVersionUE5} too new; " f"newest known supported version {KNOWN_SUPPORTED_UE5VER}")
322   Вызывает LOGGER.warning(f"{self.f.name}: Parsing will attempt to continue, but there " "may be errors reading the file")
325 Если s.FileVersionUE5 >= EUnrealEngineObjectUE5Version.PACKAGE_SAVED_HASH
326   Записывает в s.SavedHash значение struct.unpack('<20c', self.f.read(20))
327   Записывает в s.TotalHeaderSize значение self.readInt32()
329 Записывает в s.CustomVersions значение self.readTArray(lambda : self.f.read(5*4))
331 Если s.FileVersionUE5 < EUnrealEngineObjectUE5Version.PACKAGE_SAVED_HASH
332   Записывает в s.TotalHeaderSize значение self.readInt32()
334 Записывает в s.PackageName значение self.readFString()
335 Записывает в s.PackageFlags, s.NameCount, s.NameOffset значение struct.unpack('<Iii', self.f.read(4*3))
337 Если s.FileVersionUE5 >= EUnrealEngineObjectUE5Version.ADD_SOFTOBJECTPATH_LIST
338   Записывает в s.SoftObjectPathsCount значение self.readInt32()
339   Записывает в s.SoftObjectPathsOffset значение self.readInt32()
341 Записывает в s.LocalizationId значение self.readFString()
343 Вложенное определение — def remainingBytesInHeader():
347 Обновляет s.GatherableTextDataCount, s.GatherableTextDataOffset, \ s.ExportCount, s.ExportOffset, s.ImportCount, s.ImportOffset операцией \ = с struct.unpack('<6i', self.f.read(6*4))
351 Если s.FileVersionUE5 >= EUnrealEngineObjectUE5Version.VERSE_CELLS
352   Обновляет s.CellExportCount, s.CellExportOffset, s.CellImportCount, s.CellImportOffset операцией \ = с struct.unpack('<4i', self.f.read(4*4))
355 Если s.FileVersionUE5 >= EUnrealEngineObjectUE5Version.METADATA_SERIALIZATION_OFFSET
356   Записывает в s.MetaDataOffset значение self.readInt32()
358 Обновляет s.DependsOffset, s.SoftPackageReferencesCount, s.SoftPackageReferencesOffset, \ s.SearchableNamesOffset, s.ThumbnailTableOffset операцией \ = с struct.unpack('<5i', self.f.read(5*4))
362 Если s.FileVersionUE5 >= EUnrealEngineObjectUE5Version.IMPORT_TYPE_HIERARCHIES
363   Обновляет s.ImportTypeHierarchiesCount, s.ImportTypeHierarchiesOffset операцией \ = с struct.unpack('<2i', self.f.read(2*4))
366 Если s.FileVersionUE5 < EUnrealEngineObjectUE5Version.PACKAGE_SAVED_HASH
367   Записывает в s.Guid значение struct.unpack('<16s', self.f.read(16))
369 Записывает в s.PersistentGuid значение struct.unpack('<16s', self.f.read(16))
371 Вызывает self.checkFileOffset(s.GatherableTextDataOffset)
372 Вызывает self.checkFileOffset(s.ExportOffset)
373 Вызывает self.checkFileOffset(s.ImportOffset)
374 Вызывает self.checkFileOffset(s.DependsOffset)
375 Вызывает self.checkFileOffset(s.SoftPackageReferencesOffset)
376 Вызывает self.checkFileOffset(s.SearchableNamesOffset)
377 Вызывает self.checkFileOffset(s.ThumbnailTableOffset)
379 Записывает в s.Generations значение self.readTArray(lambda : self.f.read(8), maxElements=remainingBytesInHeader()/20)
381 Записывает в s.SavedByEngineVersionMajor, s.SavedByEngineVersionMinor, s.SavedByEngineVersionPatch, \ s.SavedByEngineVersionChangelist значение struct.unpack('<HHHI', self.f.read(2*3+4))
383 Записывает в s.SavedByEngineVersionName значение self.readFString()
385 Записывает в s.CompatibleEngineVersionMajor, s.CompatibleEngineVersionMinor, s.CompatibleEngineVersionPatch, \ s.CompatibleEngineVersionChangelist значение struct.unpack('<HHHI', self.f.read(2*3+4))
387 Записывает в s.CompatibleEngineVersionName значение self.readFString()
389 Вызывает self.checkAssetVersion(s.SavedByEngineVersionMajor, s.SavedByEngineVersionMinor, s.SavedByEngineVersionPatch)
391 Записывает в s.CompressionFlags значение self.readUInt32()
392 Вызывает self.checkCompressionFlags(s.CompressionFlags)
394 Записывает в self.CompressedChunks значение self.readTArray(lambda : self.f.read(4*4), maxElements=remainingBytesInHeader()/(4*4))
396 Если len(self.CompressedChunks) > 0
397   Выбрасывает исключение — raise ValueError("We can't parse with CompressedChunks")
399 Записывает в s.PackageSource значение self.readUInt32()
401 Записывает в s.AdditionalPackagesToCook значение self.readTArray(self.readFString, maxElements=remainingBytesInHeader())
403 Записывает в s.AssetRegistryDataOffset значение self.readInt32()
404 Записывает в s.BulkDataStartOffset значение self.readInt64()
406 Вызывает self.checkFileOffset(s.AssetRegistryDataOffset)
407 Вызывает self.checkFileOffset(s.BulkDataStartOffset)
409 Возвращает s
```

<a id="sym-2114113"></a>

## _readUassetSummary::remainingBytesInHeader

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 343 · function

```
_readUassetSummary::remainingBytesInHeader()
```

AST · строки 343–345

```
344 Операция — ''' Convenience local function to calculate remaning bytes in header. Useful for sanity checks during parsing '''
345 Возвращает s.TotalHeaderSize - self.f.tell() + 1
```

<a id="sym-2114114"></a>

## _readAssetDataFromThumbnailCache

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 411 · function

```
_readAssetDataFromThumbnailCache(self)
```

AST · строки 411–434

```
412 Операция — ''' Read the asset data from the thumbnail cache.
    '''
414 Записывает в fos значение self.asummary.ThumbnailTableOffset
416 Если (fos <= 0) or (fos > self.PackageFileSize)
417   Возвращает []
419 Вызывает self.f.seek(fos)
421 Записывает в ObjectCount значение self.readInt32()
423 Записывает в AssetDataList значение []
425 Цикл — for _ in range(ObjectCount)
426   Записывает в assetData значение AssetData()
428   Записывает в assetData.AssetClassName значение self.readFString()
429   Записывает в assetData.ObjectPathWithoutPackageName значение self.readFString()
430   Записывает в assetData.FileOffset значение self.readInt32()
432   Вызывает AssetDataList.append(assetData)
434 Возвращает AssetDataList
```

<a id="sym-2114115"></a>

## printAssetData

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/uassetparser.py, строка 436 · function

```
printAssetData(aparser, bAssetRegistry, bTags, bNames, bThumbnailCache)
```

AST · строки 436–462

```
437 Операция — ''' Convenience function to print and visualize the asset data '''
439 Вызывает aparser.asummary.print()
441 Если bAssetRegistry
442   Цикл — for idx,assetdata in enumerate(aparser.aregdata)
443     Вызывает print('\nAssetData {}\n'.format(idx))
444     Вызывает print('ObjectPath     : {}'.format(assetdata.ObjectPath))
445     Вызывает print('ObjectClassName: {}'.format(assetdata.ObjectClassName))
446     Если bTags
447       Вызывает print('Tags')
448       Цикл — for k,v in assetdata.tags.items()
449         Вызывает print('Tag {}: {}'.format(str(k),str(v)))
451 Если bNames
452   Вызывает print('\nNames\n')
453   Цикл — for idx,name in enumerate(aparser.names)
454     Вызывает print('Name {}: {}'.format(idx,name))
456 Если bThumbnailCache
457   Вызывает print('\nThumbnailCache')
458   Цикл — for assetdata in aparser.thumbnailCache
459     Вызывает print()
460     Вызывает print('AssetClassName              : {}'.format(assetdata.AssetClassName))
461     Вызывает print('ObjectPathWithoutPackageName: {}'.format(assetdata.ObjectPathWithoutPackageName))
462     Вызывает print('FileOffset                  : {}'.format(assetdata.FileOffset))
```

<a id="sym-2114116"></a>

## version_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/version_helpers.py, строка 15 · function

```
str version_str(ver_tuple: typing.Tuple[int, ...])
```

AST · строки 15–16

```
16 Возвращает '.'.join(str(i) for i in ver_tuple)
```

<a id="sym-2114117"></a>

## listener_supports_redeploy

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/version_helpers.py, строка 18 · function

```
listener_supports_redeploy(listener_ver: ListenerVersion)
```

AST · строки 18–19

```
19 Возвращает listener_ver >= LISTENER_MIN_REDEPLOY_VERSION
```

<a id="sym-2114118"></a>

## listener_is_compatible

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/version_helpers.py, строка 21 · function

```
listener_is_compatible(listener_ver: ListenerVersion)
```

AST · строки 21–22

```
22 Возвращает listener_ver[:2] == LISTENER_COMPATIBLE_VERSION
```

<a id="sym-2114119"></a>

## listener_ver_from_state_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/version_helpers.py, строка 24 · function

```
typing.Optional[ListenerVersion] listener_ver_from_state_message( state_msg: dict )
```

AST · строки 24–35

```
27 Защищённый блок — try
28   Записывает в version значение int(state_msg['version'])
29   Обработчик исключения — except (KeyError, ValueError)
30     Возвращает None
32 Записывает в major значение (version >> 16) & 0xFF
33 Записывает в minor значение (version >> 8) & 0xFF
34 Записывает в patch значение (version >> 0) & 0xFF
35 Возвращает (major, minor, patch)
```

<a id="sym-2114120"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 37 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 37–42

```
38 Вызывает super().__init__(*args, **kwargs)
40 Обновляет self.client операцией : Optional[ListenerClient] = с None
41 Обновляет self.fingerprint_sha2 операцией : Optional[bytes] = с None
42 Записывает в self.subject_cn значение ''
```

<a id="sym-2114121"></a>

## quic_event_received

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 45 · function

```
None quic_event_received(self, event: QuicEvent)
```

AST · строки 45–57

```
46 Вызывает super().quic_event_received(event)
48 Если isinstance(event, HandshakeCompleted)
49   Записывает в server_cert значение self._quic.tls._peer_certificate
50   Если not server_cert
51     Завершает вызов без значения
53   Записывает в self.fingerprint_sha2 значение server_cert.fingerprint(hashes.SHA256())
55   Записывает в subject значение server_cert.subject
56   Записывает в cn_attrs значение subject.get_attributes_for_oid(NameOID.COMMON_NAME)
57   Записывает в self.subject_cn значение '+'.join([str(attr.value) for attr in cn_attrs])
```

<a id="sym-2114122"></a>

## authenticate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 59 · function

```
bool authenticate(self)
```

AST · строки 59–132

```
60 Операция — assert self.client
61 Операция — assert self.fingerprint_sha2
63 Записывает в fingerprint_str значение self.fingerprint_sha2.hex()
66 Записывает в fingerprint_display_str значение self.fingerprint_sha2[:16].hex(':').upper()
68 Записывает в host значение self.client.address
69 Записывает в credential значение CREDENTIAL_STORE.get(key=host)
70 Записывает в unsaved значение credential is None
72 Если not credential
73   Записывает в password значение await self.client.listener_qt_handler.prompt_password( host, self.subject_cn, fingerprint_display_str)
76   Если password
77     Записывает в credential значение CredentialStore.Credential('', password)
78   Иначе
79     Вызывает logging.error('No credential for %s', host)
80     Возвращает False
82 Если not credential.username
84   Записывает в credential.username значение fingerprint_str
85 Иначе, если credential.username != fingerprint_str
87   Записывает в result значение await self.client.listener_qt_handler.prompt_fp_mismatch( host, self.subject_cn, fingerprint_display_str)
90   Если not result.proceed
91     Возвращает False
93   Если result.remember
94     Записывает в unsaved значение True
95     Записывает в credential.username значение fingerprint_str
97 Обновляет auth_jwt операцией : Optional[str] = с None
98 Обновляет auth_password операцией : Optional[str] = с None
99 Если not unsaved and not CREDENTIAL_STORE.encrypted_at_rest()
100   Записывает в auth_jwt значение credential.blob
101 Иначе
102   Записывает в auth_password значение credential.blob
104 Записывает в msgid, msg значение message_protocol.create_authenticate_message( jwt=auth_jwt, password=auth_password)
107 Записывает в auth_response значение asyncio.get_running_loop().create_future()
108 Вызывает self.client.get_message_response(msgid, msg, future=auth_response)
110 Защищённый блок — try
111   Записывает в response значение await auth_response
112   Записывает в auth_succeeded значение response['bAuthenticated'] == 'true'
114   Если auth_succeeded
115     Если CREDENTIAL_STORE.encrypted_at_rest()
116       Если unsaved and credential
117         Вызывает logging.info(f'Saving password for {host}')
118         Вызывает CREDENTIAL_STORE.set(host, credential)
119     Иначе, если 'jwt' in response
120       Записывает в credential значение CredentialStore.Credential( fingerprint_str, response['jwt'])
122       Вызывает logging.info(f'Saving authentication token for {host}')
123       Вызывает CREDENTIAL_STORE.set(host, credential)
124   Иначе
126     Если not unsaved
127       Вызывает logging.info(f'Forgetting incorrect password for {host}')
128       Вызывает CREDENTIAL_STORE.set(host, None)
130   Возвращает auth_succeeded
131   Обработчик исключения — except (TimeoutError, KeyError)
132     Возвращает False
```

<a id="sym-2114123"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 136 · function

```
__init__(self)
```

AST · строки 136–138

```
137 Обновляет self.proceed операцией : bool = с False
138 Обновляет self.remember операцией : bool = с False
```

<a id="sym-2114124"></a>

## display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 148 · function

```
display(self)
```

AST · строки 148–149

```
149 Операция — pass
```

<a id="sym-2114125"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 152 · function

```
__init__( self, host: str, subject_cn: str, fingerprint_desc: str, )
```

AST · строки 152–161

```
158 Записывает в self.host значение host
159 Записывает в self.subject_cn значение subject_cn
160 Записывает в self.fingerprint_desc значение fingerprint_desc
161 Обновляет self.future операцией : Optional[Future[str]] = с None
```

<a id="sym-2114126"></a>

## display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 163 · function

```
display(self)
```

AST · строки 163–178

```
164 Записывает в blob, ok значение QtWidgets.QInputDialog.getText( None, 'Enter Password', f'Enter password for {self.host} ({self.subject_cn})\n\n' f'(Fingerprint: {self.fingerprint_desc})', QtWidgets.QLineEdit.EchoMode.Password)
171 Если blob and ok
172   Записывает в result значение blob
173 Иначе
174   Записывает в result значение ''
176 Операция — assert self.future
177 Записывает в future значение self.future
178 Вызывает future.get_loop().call_soon_threadsafe(lambda: future.set_result(result))
```

<a id="sym-2114127"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 182 · function

```
__init__( self, host: str, subject_cn: str, fingerprint_desc: str, )
```

AST · строки 182–191

```
188 Записывает в self.host значение host
189 Записывает в self.subject_cn значение subject_cn
190 Записывает в self.fingerprint_desc значение fingerprint_desc
191 Обновляет self.future операцией : Optional[Future[FingerprintMismatchUserAction]] = с None
```

<a id="sym-2114128"></a>

## display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 193 · function

```
display(self)
```

AST · строки 193–239

```
194 Записывает в title значение 'Warning: Potential security breach!'
195 Записывает в text значение ( f'{title}' '\n\n' 'The Switchboard Listener key does not match the key that has ' 'been cached. This means that either another user has changed ' 'the key, or you are actually trying to connect to another ' 'computer pretending to be the device.' '\n\n' 'If the key change was not expected, please contact your ' 'administrator.' '\n\n' 'Details for new key:\n' f'Host: {self.host} ({self.subject_cn})\n' f'Fingerprint: {self.fingerprint_desc}' '\n\n' 'Trust the new key and carry on connecting?\n' )
212 Записывает в check_text значение 'Update cached key for this device'
214 Записывает в dialog значение QMessageBox()
215 Вызывает dialog.setWindowTitle(title)
216 Вызывает dialog.setText(text)
218 Записывает в checkbox значение QtWidgets.QCheckBox(check_text)
219 Вызывает dialog.setCheckBox(checkbox)
221 Вызывает dialog.setIconPixmap(QtGui.QIcon( ':icons/images/alert-triangle-64.svg').pixmap(48, 48))
224 Записывает в ok_btn значение dialog.addButton(QMessageBox.StandardButton.Ok)
225 Вызывает dialog.addButton(QMessageBox.StandardButton.Cancel)
226 Вызывает dialog.setDefaultButton(QMessageBox.StandardButton.NoButton)
228 Вызывает dialog.exec()
230 Записывает в result значение FingerprintMismatchUserAction()
232 Если dialog.checkBox().isChecked()
233   Записывает в result.remember значение True
235 Если dialog.clickedButton() == ok_btn
236   Записывает в result.proceed значение True
238 Операция — assert self.future
239 Вызывает self.future.set_result(result)
```

<a id="sym-2114129"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 241 · function

```
__init__(self, parent=None)
```

AST · строки 241–244

```
242 Вызывает super().__init__(parent)
244 Обновляет self._queued_prompts операцией : list[ListenerQtHandler.Prompt] = с []
```

<a id="sym-2114130"></a>

## prompt_password

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 246 · function

```
str prompt_password( self, host: str, subject_cn: str, fingerprint_desc: str, )
```

AST · строки 246–257

```
252 Записывает в prompt значение ListenerQtHandler.PromptPassword(host, subject_cn, fingerprint_desc)
254 Записывает в prompt.future значение asyncio.get_running_loop().create_future()
255 Вызывает self._queued_prompts.append(prompt)
256 Вызывает self._show_queued_prompts_soon()
257 Возвращает await prompt.future
```

<a id="sym-2114131"></a>

## prompt_fp_mismatch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 259 · function

```
FingerprintMismatchUserAction prompt_fp_mismatch( self, host: str, subject_cn: str, fingerprint_desc: str, )
```

AST · строки 259–270

```
265 Записывает в prompt значение ListenerQtHandler.PromptFingerprintMismatch( host, subject_cn, fingerprint_desc)
267 Записывает в prompt.future значение asyncio.get_running_loop().create_future()
268 Вызывает self._queued_prompts.append(prompt)
269 Вызывает self._show_queued_prompts_soon()
270 Возвращает await prompt.future
```

<a id="sym-2114132"></a>

## _show_queued_prompts_soon

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 273 · function

```
_show_queued_prompts_soon(self)
```

AST · строки 273–283

```
275 Если threading.current_thread() is not threading.main_thread()
276   Вызывает QtCore.QMetaObject.invokeMethod( self, '_show_queued_prompts_soon', QtCore.Qt.QueuedConnection)
278   Завершает вызов без значения
280 Цикл — for prompt in self._queued_prompts
281   Вызывает prompt.display()
283 Вызывает self._queued_prompts.clear()
```

<a id="sym-2114133"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 309 · function

```
__init__(self, address, port, buffer_size=1024, parent=None)
```

AST · строки 309–354

```
310 Вызывает super().__init__(parent)
312 Записывает в self.address значение address
313 Записывает в self.port значение port
314 Записывает в self.buffer_size значение buffer_size
316 Записывает в self.listener_qt_handler значение ListenerQtHandler()
318 Записывает в self.message_queue значение deque()
319 Обновляет self.protocol операцией : Optional[SwitchboardClientProtocol] = с None
320 Обновляет self.loop операцией : Optional[asyncio.AbstractEventLoop] = с None
321 Обновляет self.loop_thread операцией : Optional[threading.Thread] = с None
322 Записывает в self.close_connection значение False
323 Записывает в self.is_authenticated значение False
327 Записывает в self.disconnect_delegate значение None
329 Записывает в self.command_accepted_delegate значение None
330 Записывает в self.command_declined_delegate значение None
332 Записывает в self.vcs_init_completed_delegate значение None
333 Записывает в self.vcs_init_failed_delegate значение None
334 Записывает в self.vcs_report_revision_completed_delegate значение None
335 Записывает в self.vcs_report_revision_failed_delegate значение None
336 Записывает в self.vcs_sync_completed_delegate значение None
337 Записывает в self.vcs_sync_failed_delegate значение None
339 Записывает в self.send_file_completed_delegate значение None
340 Записывает в self.send_file_failed_delegate значение None
341 Записывает в self.receive_file_completed_delegate значение None
342 Записывает в self.receive_file_failed_delegate значение None
344 Обновляет self.delegates операцией : Dict[str, Optional[Callable[[Dict], None]]] = с { "state": None, "get sync status": None, "live log data": None, "start live log stream": None, "stop live log stream": None, }
352 Обновляет self.async_msg_states операцией : dict[uuid.UUID, dict] = с {}
354 Записывает в self.last_activity значение datetime.now()
```

<a id="sym-2114134"></a>

## server_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 357 · function

```
server_address(self)
```

AST · строки 357–360

```
358 Если self.address
359   Возвращает (self.address, self.port)
360 Возвращает None
```

<a id="sym-2114135"></a>

## is_connected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 363 · function

```
is_connected(self)
```

AST · строки 363–364

```
364 Возвращает self.protocol is not None
```

<a id="sym-2114136"></a>

## connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 366 · function

```
connect(self, address=None, *, timeout: Optional[float] = None)
```

AST · строки 366–393

```
367 Операция — '''
    Initiates a connection.

    Calling this function starts the connection setup on a background
    thread. The caller should connect slots to the listener_qt_handler's "listener_connected" and "listener_connection_failed" signals to determine whether the connection was created successfully. '''
375 Вызывает self.disconnect()
377 Если address
378   Записывает в self.address значение address
379 Иначе, если not self.address
380   Вызывает LOGGER.debug('No address has been set. Cannot connect')
381   Вызывает self.listener_qt_handler.listener_connection_failed.emit(self)
382   Возвращает False
384 Записывает в self.close_connection значение False
385 Записывает в self.is_authenticated значение False
386 Записывает в self.last_activity значение datetime.now()
388 Вызывает self.listener_qt_handler.listener_connecting.emit(self)
389 Записывает в self.loop_thread значение threading.Thread(target=self._loop_threadproc, kwargs={'timeout': timeout})
391 Вызывает self.loop_thread.start()
393 Возвращает True
```

<a id="sym-2114137"></a>

## disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 395 · function

```
disconnect(self, unexpected=False, exception=None)
```

AST · строки 395–405

```
396 Если self.protocol and self.loop and (not self.loop.is_closed())
397   Записывает в _, msg значение message_protocol.create_disconnect_message()
398   Вызывает self.send_message(msg)
399   Вызывает self.loop.call_soon_threadsafe(self.protocol.close)
401 Записывает в self.close_connection значение True
403 Если self.loop_thread
404   Вызывает self.loop_thread.join()
405   Записывает в self.loop_thread значение None
```

<a id="sym-2114138"></a>

## update_last_activity

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 407 · function

```
update_last_activity(self)
```

AST · строки 407–414

```
408 Записывает в now значение datetime.now()
409 Записывает в delta_sec значение (now - self.last_activity).total_seconds()
410 Записывает в self.last_activity значение now
411 Если delta_sec > self.HITCH_THRESHOLD_SEC
412   Вызывает LOGGER.warning( f'Hitch detected; {delta_sec:.1f} seconds since last keepalive' f' to {self.address}')
```

<a id="sym-2114139"></a>

## _loop_threadproc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 416 · function

```
_loop_threadproc(self, **kwargs)
```

AST · строки 416–428

```
417 Защищённый блок — try
418   Записывает в _ значение asyncio.run(self._async_main(**kwargs))
419   Обработчик исключения — except Exception as exc
420     Вызывает self.listener_qt_handler.listener_connection_failed.emit(self)
421     Если self.disconnect_delegate
422       Вызывает self.disconnect_delegate(unexpected=True, exception=exc)
424 Записывает в self.reader значение None
425 Записывает в self.writer значение None
426 Записывает в self.protocol значение None
427 Записывает в self.loop значение None
428 Записывает в self.is_authenticated значение False
```

<a id="sym-2114140"></a>

## _async_main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 430 · function

```
_async_main(self, timeout: Optional[float])
```

AST · строки 430–469

```
431 Вызывает LOGGER.info(f"Connecting to {self.address}:{self.port}")
433 Записывает в self.loop значение asyncio.get_event_loop()
435 Записывает в configuration значение QuicConfiguration( alpn_protocols=[SWITCHBOARD_ALPN], is_client=True)
439 Записывает в configuration.idle_timeout значение timeout or self.IDLE_TIMEOUT_SEC
443 Записывает в configuration.verify_mode значение ssl.CERT_NONE
445 В контексте — async with connect( self.address, self.port, configuration=configuration, create_protocol=SwitchboardClientProtocol, ) as protocol
451   Записывает в self.protocol значение cast(SwitchboardClientProtocol, protocol)
452   Записывает в self.protocol.client значение self
454   Записывает в (self.reader, self.writer) значение await protocol.create_stream()
455   Записывает в self.reader._limit значение 10 * (2 ** 20)
456   Записывает в message_recv_task значение asyncio.create_task(self._message_recv_loop())
458   Записывает в self.is_authenticated значение await self.protocol.authenticate()
459   Если self.is_authenticated
460     Вызывает self.listener_qt_handler.listener_connected.emit(self)
461     Операция — await asyncio.wait_for(message_recv_task, timeout=None)
462   Иначе
463     Вызывает LOGGER.error('Authentication failed!')
464     Вызывает self.listener_qt_handler.listener_connection_failed.emit(self)
466 Если self.disconnect_delegate
467   Вызывает self.disconnect_delegate( unexpected=(not self.close_connection), exception=None)
```

<a id="sym-2114141"></a>

## _message_recv_loop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 471 · function

```
_message_recv_loop(self)
```

AST · строки 471–520

```
473 Обновляет read_task операцией : Optional[asyncio.Task] = с None
474 Цикл с условием — while ((not self.close_connection) and (not self.protocol._closed.is_set()))
477   Если not read_task
478     Записывает в read_task значение asyncio.create_task( self.reader.readuntil(b'\x00'))
481   Записывает в done, pending значение await asyncio.wait( [read_task], timeout=self.SELECT_TIMEOUT_SEC)
484   Записывает в now значение datetime.now()
487   Записывает в delta значение now - self.last_activity
488   Если delta.total_seconds() > self.KEEPALIVE_INTERVAL_SEC
489     Записывает в _, msg значение message_protocol.create_keep_alive_message()
490     Вызывает self.send_message(msg)
493   Цикл — for msg_id in list(self.async_msg_states.keys())
494     Записывает в async_state значение self.async_msg_states[msg_id]
495     Если async_state['timeout'] < now
496       Вызывает LOGGER.warning(f'Message timed out: {msg_id}')
497       Вызывает async_state['future'].set_exception(TimeoutError)
498       Вызывает self.async_msg_states.pop(msg_id)
500   Если read_task in done
501     Защищённый блок — try
502       Записывает в message_bytes значение read_task.result()
503       Обработчик исключения — except asyncio.exceptions.IncompleteReadError
504         Вызывает LOGGER.error('Got EOF during message receive')
505         Выходит из ближайшего цикла или switch — break
507     Записывает в read_task значение None
510     Записывает в message значение message_protocol.decode_message( message_bytes[:-1])
513     Защищённый блок — try
514       Вызывает self.route_message(message)
515       Обработчик исключения — except Exception
516         Вызывает LOGGER.error(f"Error while parsing message: \n\n=== Traceback BEGIN ===\n{traceback.format_exc()}=== Traceback END ===\n")
519 Если read_task is not None
520   Вызывает read_task.cancel()
```

<a id="sym-2114142"></a>

## route_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 522 · function

```
route_message(self, message)
```

AST · строки 522–613

```
523 Операция — ''' Routes the received message to its delegate '''
524 Если delegate := self.delegates.get(message['command'], None)
525   Вызывает delegate(message)
526   Завершает вызов без значения
528 Записывает в message_id значение uuid.UUID(message['id']) if 'id' in message else None
531 Если "command accepted" in message
532   Если message['command accepted'] is True
533     Если self.command_accepted_delegate
534       Вызывает self.command_accepted_delegate(message_id)
535   Иначе
536     Если self.command_declined_delegate
537       Вызывает self.command_declined_delegate(message_id, message["error"])
539   Завершает вызов без значения
541 Если async_state := self.async_msg_states.get(message_id)
542   Вызывает async_state['future'].set_result(message)
543   Вызывает self.async_msg_states.pop(message_id)
544   Завершает вызов без значения
547 Если "vcs init complete" in message
548   Если message['vcs init complete'] is True
549     Если self.vcs_init_completed_delegate
550       Вызывает self.vcs_init_completed_delegate()
551   Иначе
552     Если self.vcs_init_failed_delegate
553       Вызывает self.vcs_init_failed_delegate(message['error'])
555 Иначе, если "vcs report revision complete" in message
556   Если message['vcs report revision complete'] is True
557     Если self.vcs_report_revision_completed_delegate
558       Вызывает self.vcs_report_revision_completed_delegate(message['revision'])
559   Иначе
560     Если self.vcs_report_revision_failed_delegate
561       Вызывает self.vcs_report_revision_failed_delegate(message['error'])
563 Иначе, если "vcs sync complete" in message
564   Если message['vcs sync complete'] is True
565     Если self.vcs_sync_completed_delegate
566       Вызывает self.vcs_sync_completed_delegate(message['revision'])
567   Иначе
568     Если self.vcs_sync_failed_delegate
569       Вызывает self.vcs_sync_failed_delegate(message['error'])
571 Иначе, если "send file complete" in message
572   Если message['send file complete'] is True
573     Если self.send_file_completed_delegate
574       Вызывает self.send_file_completed_delegate(message['destination'])
575   Иначе
576     Если self.send_file_failed_delegate
577       Вызывает self.send_file_failed_delegate(message['destination'], message['error'])
580 Иначе, если "receive file complete" in message
581   Если message['receive file complete'] is True
582     Если self.receive_file_completed_delegate
583       Вызывает self.receive_file_completed_delegate(message['source'], message['content'])
585   Иначе
586     Если self.receive_file_failed_delegate
587       Вызывает self.receive_file_failed_delegate(message['source'], message['error'])
590 Иначе, если "start live log stream" in message
591   Если message['start live log stream'] is True
592     Вызывает LOGGER.debug("Live log stream started successfully")
593   Иначе
594     Вызывает LOGGER.warning(f"Failed to start live log stream: {message.get('error', 'Unknown error')}")
596 Иначе, если "stop live log stream" in message
597   Если message['stop live log stream'] is True
598     Вызывает LOGGER.debug("Live log stream stopped successfully")
599   Иначе
601     Вызывает LOGGER.debug(f"Stop live log stream response: {message.get('error', 'Unknown error')}")
603 Иначе, если "live log stream terminated" in message
604   Если message['live log stream terminated'] is True
605     Записывает в log_file_path значение message.get('log_file_path', 'unknown')
606     Записывает в reason значение message.get('reason', 'unknown reason')
607     Вызывает LOGGER.info(f"Live log stream terminated for {log_file_path}: {reason}")
608   Иначе
609     Вызывает LOGGER.warning(f"Live log stream termination notification failed: {message.get('error', 'Unknown error')}")
611 Иначе
612   Вызывает LOGGER.error(f'Unhandled message: {message}')
613   Выбрасывает исключение — raise ValueError
```

<a id="sym-2114143"></a>

## get_message_response

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 615 · function

```
Future[dict[str,str]] get_message_response( self, message_id: uuid.UUID, message_bytes: bytes, *, max_wait=IDLE_TIMEOUT_SEC, future: Optional[Future[dict[str, str]]] = None )
```

AST · строки 615–638

```
623 Если self.loop and self.protocol and self.writer
624   Если not future
625     Записывает в future значение self.loop.create_future()
627   Записывает в timeout значение datetime.now() + timedelta(seconds=max_wait)
629   Операция — assert message_id not in self.async_msg_states
630   Записывает в self.async_msg_states[message_id] значение { 'future': future, 'timeout': timeout }
635   Вызывает self.send_message(message_bytes)
636   Возвращает future
637 Иначе
638   Выбрасывает исключение — raise ConnectionError
```

<a id="sym-2114144"></a>

## send_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/listener_client.py, строка 640 · function

```
send_message(self, message_bytes)
```

AST · строки 640–655

```
641 Если self.loop and self.protocol and self.writer
642   Если threading.current_thread() is not self.loop_thread
643     Вызывает self.loop.call_soon_threadsafe(self.send_message, message_bytes)
645     Завершает вызов без значения
647   Вызывает LOGGER.message(f'Message: Sending ({self.address}): {message_bytes}')
648   Вызывает self.writer.write(message_bytes)
649   Вызывает self.update_last_activity()
650 Иначе
651   Вызывает LOGGER.error(f'Message: Failed to send ({self.address}): ' f'{message_bytes}. No socket connected')
654   Если self.disconnect_delegate
655     Вызывает self.disconnect_delegate(unexpected=True, exception=None)
```

<a id="sym-2114145"></a>

## __contains__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 31 · function

```
__contains__(self, flags)
```

AST · строки 31–33

```
32 Операция — ''' Returns true if the given bit flag is set'''
33 Возвращает (self & flags) == flags
```

<a id="sym-2114146"></a>

## all

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 36 · function

```
all(cls)
```

AST · строки 36–38

```
37 Операция — ''' Returns in intance of this enum with all flags set'''
38 Возвращает reduce(lambda x, y: x | y, cls)
```

<a id="sym-2114147"></a>

## create_authenticate_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 41 · function

```
create_authenticate_message( *, jwt: Optional[str] = None, password: Optional[str] = None, )
```

AST · строки 41–64

```
46 Операция — assert jwt or password
48 Записывает в cmd_id значение uuid.uuid4()
49 Записывает в message значение { 'command': 'authenticate', 'id': str(cmd_id), }
54 Если jwt
55   Записывает в message['jwt'] значение jwt
57 Если password
58   Записывает в message['password'] значение password
61   Записывает в message['token'] значение password
63 Записывает в message_json значение json.dumps(message).encode() + b'\x00'
64 Возвращает (cmd_id, message_json)
```

<a id="sym-2114148"></a>

## create_start_process_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 67 · function

```
create_start_process_message( prog_path: str, prog_args: str, prog_name: str, caller: str, working_dir: str = "", *, update_clients_with_stdout: bool = False, combined_stdout_stderr: bool = True, priority_modifier: int = 0, lock_gpu_clock: bool = False, hide: bool = False, )
```

AST · строки 67–97

```
80 Записывает в cmd_id значение uuid.uuid4()
81 Записывает в start_cmd значение { 'command': 'start', 'id': str(cmd_id), 'exe': prog_path, 'args': prog_args, 'name': prog_name, 'caller': caller, 'working_dir': working_dir, 'bUpdateClientsWithStdout': update_clients_with_stdout, 'bCombinedStdoutStderr': combined_stdout_stderr, 'priority_modifier': priority_modifier, 'bLockGpuClock': lock_gpu_clock, 'bHide': hide, }
96 Записывает в message значение json.dumps(start_cmd).encode() + b'\x00'
97 Возвращает (cmd_id, message)
```

<a id="sym-2114149"></a>

## create_kill_process_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 100 · function

```
create_kill_process_message(program_id, soft_kill_timeout=None)
```

AST · строки 100–106

```
101 Записывает в cmd_id значение uuid.uuid4()
102 Записывает в kill_cmd значение {'command': 'kill', 'id': str(cmd_id), 'uuid': str(program_id)}
103 Если soft_kill_timeout is not None
104   Записывает в kill_cmd['soft_kill_timeout'] значение soft_kill_timeout
105 Записывает в message значение json.dumps(kill_cmd).encode() + b'\x00'
106 Возвращает (cmd_id, message)
```

<a id="sym-2114150"></a>

## create_vcs_init_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 109 · function

```
create_vcs_init_message(provider, vcs_settings)
```

AST · строки 109–113

```
110 Записывает в cmd_id значение uuid.uuid4()
111 Записывает в vcs_init_cmd значение {'command': 'vcs init', 'id': str(cmd_id), 'provider': provider, 'vcs settings': vcs_settings}
112 Записывает в message значение json.dumps(vcs_init_cmd).encode() + b'\x00'
113 Возвращает (cmd_id, message)
```

<a id="sym-2114151"></a>

## create_vcs_report_revision_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 116 · function

```
create_vcs_report_revision_message(path)
```

AST · строки 116–120

```
117 Записывает в cmd_id значение uuid.uuid4()
118 Записывает в vcs_revision_cmd значение {'command': 'vcs report revision', 'id': str(cmd_id), 'path': path}
119 Записывает в message значение json.dumps(vcs_revision_cmd).encode() + b'\x00'
120 Возвращает (cmd_id, message)
```

<a id="sym-2114152"></a>

## create_vcs_sync_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 123 · function

```
create_vcs_sync_message(revision, path)
```

AST · строки 123–127

```
124 Записывает в cmd_id значение uuid.uuid4()
125 Записывает в vcs_sync_cmd значение {'command': 'vcs sync', 'id': str(cmd_id), 'revision': revision, 'path': path}
126 Записывает в message значение json.dumps(vcs_sync_cmd).encode() + b'\x00'
127 Возвращает (cmd_id, message)
```

<a id="sym-2114153"></a>

## create_disconnect_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 130 · function

```
create_disconnect_message()
```

AST · строки 130–134

```
131 Записывает в cmd_id значение uuid.uuid4()
132 Записывает в disconnect_cmd значение {'command': 'disconnect', 'id': str(cmd_id)}
133 Записывает в message значение json.dumps(disconnect_cmd).encode() + b'\x00'
134 Возвращает (cmd_id, message)
```

<a id="sym-2114154"></a>

## create_send_filecontent_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 137 · function

```
create_send_filecontent_message(file_content: bytes, destination_path: str, *, force_overwrite: bool = False)
```

AST · строки 137–149

```
138 Записывает в encoded_content значение base64.b64encode(file_content)
140 Записывает в cmd_id значение uuid.uuid4()
141 Записывает в transfer_file_cmd значение { 'command': 'send file', 'id': str(cmd_id), 'destination': destination_path, 'content': encoded_content.decode(), 'force_overwrite': force_overwrite }
148 Записывает в message значение json.dumps(transfer_file_cmd).encode() + b'\x00'
149 Возвращает (cmd_id, message)
```

<a id="sym-2114155"></a>

## create_send_file_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 152 · function

```
create_send_file_message(path_to_source_file: str, destination_path: str, *, force_overwrite: bool = False)
```

AST · строки 152–155

```
153 В контексте — with open(path_to_source_file, 'rb') as f
154   Записывает в file_content значение f.read()
155 Возвращает create_send_filecontent_message(file_content, destination_path, force_overwrite=force_overwrite)
```

<a id="sym-2114156"></a>

## create_copy_file_from_listener_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 158 · function

```
create_copy_file_from_listener_message(path_on_listener_machine)
```

AST · строки 158–162

```
159 Записывает в cmd_id значение uuid.uuid4()
160 Записывает в copy_file_cmd значение {'command': 'receive file', 'id': str(cmd_id), 'source': path_on_listener_machine}
161 Записывает в message значение json.dumps(copy_file_cmd).encode() + b'\x00'
162 Возвращает (cmd_id, message)
```

<a id="sym-2114157"></a>

## create_keep_alive_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 165 · function

```
create_keep_alive_message()
```

AST · строки 165–169

```
166 Записывает в cmd_id значение uuid.uuid4()
167 Записывает в keep_alive_cmd значение {'command': 'keep alive', 'id': str(cmd_id)}
168 Записывает в message значение json.dumps(keep_alive_cmd).encode() + b'\x00'
169 Возвращает (cmd_id, message)
```

<a id="sym-2114158"></a>

## create_get_sync_status_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 172 · function

```
create_get_sync_status_message(program_id, request_flags: SyncStatusRequestFlags)
```

AST · строки 172–182

```
173 Записывает в cmd_id значение uuid.uuid4()
174 Записывает в cmd значение { 'command': 'get sync status', 'id': str(cmd_id), 'uuid': str(program_id), 'request_flags': int(request_flags), 'bEcho': False }
181 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
182 Возвращает (cmd_id, message)
```

<a id="sym-2114159"></a>

## create_refresh_mosaics_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 185 · function

```
create_refresh_mosaics_message()
```

AST · строки 185–189

```
186 Записывает в cmd_id значение uuid.uuid4()
187 Записывает в cmd значение {'command': 'refresh mosaics', 'id': str(cmd_id)}
188 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
189 Возвращает (cmd_id, message)
```

<a id="sym-2114160"></a>

## create_redeploy_listener_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 192 · function

```
create_redeploy_listener_message(base64listener: str, sha1digest: str)
```

AST · строки 192–197

```
193 Операция — ''' Sends a command to replace the remote server's listener executable. '''
194 Записывает в cmd_id значение uuid.uuid4()
195 Записывает в redeploy_cmd значение {'command': 'redeploy listener', 'id': str(cmd_id), 'sha1': sha1digest, 'content': base64listener}
196 Записывает в message значение json.dumps(redeploy_cmd).encode() + b'\x00'
197 Возвращает (cmd_id, message)
```

<a id="sym-2114161"></a>

## create_free_listener_bin_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 200 · function

```
create_free_listener_bin_message()
```

AST · строки 200–205

```
201 Операция — ''' Sends a command to the listener to move its executable. '''
202 Записывает в cmd_id значение uuid.uuid4()
203 Записывает в rename_proc_cmd значение {'command': 'free binary', 'id': str(cmd_id)}
204 Записывает в message значение json.dumps(rename_proc_cmd).encode() + b'\x00'
205 Возвращает (cmd_id, message)
```

<a id="sym-2114162"></a>

## create_fixExeFlags_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 208 · function

```
create_fixExeFlags_message(puuid)
```

AST · строки 208–212

```
209 Записывает в cmd_id значение uuid.uuid4()
210 Записывает в cmd значение {'command': 'fixExeFlags', 'id': str(cmd_id), 'uuid': str(puuid)}
211 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
212 Возвращает (cmd_id, message)
```

<a id="sym-2114163"></a>

## decode_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 215 · function

```
decode_message(msg_as_bytes: bytes)
```

AST · строки 215–218

```
216 Записывает в msg_as_str значение msg_as_bytes.decode()
217 Записывает в msg_json значение json.loads(msg_as_str)
218 Возвращает msg_json
```

<a id="sym-2114164"></a>

## create_minimize_windows_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 221 · function

```
create_minimize_windows_message()
```

AST · строки 221–225

```
222 Записывает в cmd_id значение uuid.uuid4()
223 Записывает в cmd значение {'command': 'minimize windows', 'id': str(cmd_id)}
224 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
225 Возвращает (cmd_id, message)
```

<a id="sym-2114165"></a>

## create_set_inactive_timeout_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 228 · function

```
create_set_inactive_timeout_message(timeout_seconds: int)
```

AST · строки 228–233

```
229 Записывает в cmd_id значение uuid.uuid4()
230 Записывает в cmd значение {'command': 'set inactive timeout', 'id': str(cmd_id), 'seconds': timeout_seconds}
232 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
233 Возвращает (cmd_id, message)
```

<a id="sym-2114166"></a>

## create_start_live_log_stream_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 236 · function

```
create_start_live_log_stream_message(log_file_path: str, tail_only: bool = False, process_uuid: str = None, start_offset: Optional[int] = None)
```

AST · строки 236–253

```
237 Операция — ''' Creates the message to start SBL streaming the live log of the running Unreal/nDisplay process '''
239 Записывает в cmd_id значение uuid.uuid4()
240 Записывает в cmd значение { 'command': 'start live log stream', 'id': str(cmd_id), 'log_file_path': log_file_path, 'tail_only': tail_only }
246 Если process_uuid
247   Записывает в cmd['process_uuid'] значение process_uuid
249 Если start_offset is not None and start_offset >= 0
250   Записывает в cmd['start_offset'] значение start_offset
252 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
253 Возвращает (cmd_id, message)
```

<a id="sym-2114167"></a>

## create_stop_live_log_stream_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/message_protocol.py, строка 256 · function

```
create_stop_live_log_stream_message(log_file_path: str)
```

AST · строки 256–266

```
257 Операция — ''' Creates the message to stop SBL streaming the live log of the running Unreal/nDisplay process. '''
259 Записывает в cmd_id значение uuid.uuid4()
260 Записывает в cmd значение { 'command': 'stop live log stream', 'id': str(cmd_id), 'log_file_path': log_file_path }
265 Записывает в message значение json.dumps(cmd).encode() + b'\x00'
266 Возвращает (cmd_id, message)
```

<a id="sym-2114168"></a>

## p4_login

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 22 · function

```
p4_login(f)
```

AST · строки 22–32

```
23 Операция — @wraps(f) def wrapped(*args, **kwargs): try: return f(*args, **kwargs) except Exception as e: logging.error(f'{repr(e)}') logging.error('Error running P4 command. Please make sure you are logged into Perforce and environment variables are set') return None
32 Возвращает wrapped
```

<a id="sym-2114169"></a>

## p4_login::wrapped

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 24 · function

```
p4_login::wrapped(*args, **kwargs)
```

AST · строки 24–30

```
25 Защищённый блок — try
26   Возвращает f(*args, **kwargs)
27   Обработчик исключения — except Exception as e
28     Вызывает logging.error(f'{repr(e)}')
29     Вызывает logging.error('Error running P4 command. Please make sure you are logged into Perforce and environment variables are set')
30     Возвращает None
```

<a id="sym-2114170"></a>

## p4_latest_changelists

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 36 · function

```
list[tuple[int,str]] p4_latest_changelists( p4_paths: str | list[str], *, limit: int = 10, exclude_automation: bool = True, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 36–58

```
44 Операция — ''' Return (cl: int, description: str) for `limit` most recent CLs '''
45 Если isinstance(p4_paths, str)
46   Записывает в p4_paths значение [p4_paths]
48 Записывает в changes значение p4_changes(p4_paths, limit=limit, user=user, client=client)
50 Если exclude_automation
51   Записывает в changes значение filter(lambda x: x[b'user'] != b'buildmachine', changes)
55 Записывает в cl_desc_pairs значение [(int(change[b'change']), change[b'desc'].decode()) for change in changes]
58 Возвращает sorted(cl_desc_pairs, reverse=True)[:limit]
```

<a id="sym-2114171"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 61 · function

```
run(cmd, args=[], input=None)
```

AST · строки 61–89

```
62 Операция — ''' Runs the provided p4 command and arguments with -G python marshaling 
    Args:
        cmd(str): The p4 command to run. e.g. clients, where
        args(list): List of extra string arguments to include after cmd.
        input: Python object that you want to marshal into p4, if any.

    Returns:
        list: List of marshalled objects output by p4.
    '''
72 Записывает в c значение "p4 -z tag -G " + cmd + " " + " ".join(args)
74 Записывает в p значение subprocess.Popen(c, stdin=subprocess.PIPE, stdout=subprocess.PIPE, shell=True)
76 Если input
77   Вызывает marshal.dump(input, p.stdin, 0)
78   Вызывает p.stdin.close()
80 Записывает в r значение []
82 Защищённый блок — try
83   Цикл с условием — while True
84     Записывает в x значение marshal.load(p.stdout)
85     Записывает в r значение r + [ x ]
86   Обработчик исключения — except EOFError
87     Операция — pass
89 Возвращает r
```

<a id="sym-2114172"></a>

## valueForMarshalledKey

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 92 · function

```
valueForMarshalledKey(obj: dict, key: str)
```

AST · строки 92–100

```
93 Операция — ''' The P4 marshal is using bytes as keys instead of strings,
    so this makes the conversion and returns the desired value for the given key.

    Args:
        obj: The marshalled object, typically the element of a list returned by a p4 -G command.
        key(str): The key identifying the dict key desired from the object.
    '''
100 Возвращает obj[key.encode('utf-8')].decode()
```

<a id="sym-2114173"></a>

## hasValueForMarshalledKey

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 103 · function

```
hasValueForMarshalledKey(obj: dict, key: str)
```

AST · строки 103–108

```
104 Операция — '''
    Checks whether a key exists.
    See valueForMarshalledKey.
    '''
108 Возвращает key.encode('utf-8') in obj
```

<a id="sym-2114174"></a>

## workspaceInPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 111 · function

```
workspaceInPath(ws, localpath)
```

AST · строки 111–124

```
112 Операция — ''' Validates if the give localpath can correspond to the given workspace.

    Args:
        localpath(str): Local path that we are checkings against
        ws: Workspace, as returned by p4 -G clients

    Returns:
        bool: True if the workspace is the same or a base folder of the give localpath
    '''
121 Записывает в localpath значение pathlib.Path(localpath)
122 Записывает в wsroot значение pathlib.Path(valueForMarshalledKey(ws,'Root'))
124 Возвращает (wsroot == localpath) or (wsroot in localpath.parents)
```

<a id="sym-2114175"></a>

## p4_from_localpath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 127 · function

```
p4_from_localpath(localpath, workspaces, preferredClient)
```

AST · строки 127–165

```
128 Операция — ''' Returns the first client and p4 path that matches the given local path.
    Normally you would pre-filter the workspaces by hostname.

    Args:
        localpath(str): The local path that needs to match the workspace
        workspaces(list): The list of candidate p4 workspaces to consider, as returned by p4 -G clients.
        preferredClient(str): Client to prefer, if there are multiple candidates.

    Returns:
        str,str: The workspace name and matching p4 path.
    '''
141 Записывает в localpath значение pathlib.Path(localpath).as_posix()
144 Записывает в wss значение [ws for ws in workspaces if workspaceInPath(ws, localpath)]
148 Если len(wss) == 0
149   Выбрасывает исключение — raise FileNotFoundError
150 Иначе, если len(wss) == 1
151   Записывает в client значение valueForMarshalledKey(wss[0],'client')
152 Иначе
153   Записывает в client значение next((valueForMarshalledKey(ws, 'client') for ws in wss if valueForMarshalledKey(ws, 'client')==preferredClient), preferredClient)
154   Если not client
155     Записывает в client значение valueForMarshalledKey(wss[0],'client')
158 Записывает в wheres значение run(cmd=f'-c {client} where', args=[localpath])
160 Если not len(wheres)
161   Выбрасывает исключение — raise FileNotFoundError
163 Записывает в p4path значение valueForMarshalledKey(wheres[0], 'depotFile')
165 Возвращает client, p4path
```

<a id="sym-2114176"></a>

## p4_get_env

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 174 · function

```
P4Env p4_get_env(path: pathlib.Path | None)
```

AST · строки 174–194

```
175 Операция — global _cached_p4_envs
177 Если path is None
178   Записывает в path значение pathlib.Path.cwd()
180 Записывает в env значение _cached_p4_envs.get(path)
181 Если env is None
182   Записывает в env значение {}
183   Вызывает logging.debug(f'Querying `p4 set` for path: {path}')
184   Защищённый блок — try
185     Записывает в output значение subprocess.check_output(['p4', 'set', '-q'], cwd=path).decode()
186     Цикл — for line in output.splitlines()
187       Записывает в var_name, _, var_value значение line.partition('=')
188       Записывает в env[var_name] значение var_value
189     Обработчик исключения — except Exception as exc
190       Вызывает logging.exception(f'Querying `p4 set` failed with exception', exc_info=exc)
192   Записывает в _cached_p4_envs[path] значение env
194 Возвращает env
```

<a id="sym-2114177"></a>

## p4_get_var

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 196 · function

```
str|None p4_get_var(var: str, path: pathlib.Path | None)
```

AST · строки 196–202

```
197 Операция — '''
    Look up Perforce variable (e.g. `P4CONFIG`, `p4 set`) key/value pairs.
    '''
201 Записывает в env значение p4_get_env(path)
202 Возвращает env.get(var)
```

<a id="sym-2114178"></a>

## p4

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 205 · function

```
subprocess.Popen p4( cmd: str, cmd_opts: list[str], global_opts: Optional[list[str]] = None, *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 205–233

```
214 Операция — ''' Runs a p4 command and includes some common/required switches. '''
215 Записывает в args значение ['p4', f'-zprog={meta_zprog}', f'-zversion={meta_zversion}', '-ztag', '-G', '-Qutf8']
218 Если port
219   Вызывает args.extend(['-p', port])
220 Если user
221   Вызывает args.extend(['-u', user])
222 Если client
223   Вызывает args.extend(['-c', client])
225 Вызывает args.extend(global_opts or [])
227 Вызывает args.append(cmd)
228 Вызывает args.extend(cmd_opts)
230 Вызывает logging.debug(f'p4(): invoking subprocess: args={args}')
232 Возвращает subprocess.Popen(args, stdout=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo())
```

<a id="sym-2114179"></a>

## p4_get_records

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 236 · function

```
list[dict] p4_get_records( cmd: str, opts: list[str], global_opts: Optional[list[str]] = None, *, include_info: bool = False, include_error: bool = False, log_unreturned: bool = True, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 236–269

```
248 Обновляет results операцией : list[dict] = с []
249 Записывает в proc значение p4(cmd, opts, global_opts=global_opts, port=port, user=user, client=client)
250 Цикл с условием — while True
251   Защищённый блок — try
252     Записывает в record значение marshal.load(proc.stdout)
253     Обработчик исключения — except EOFError
254       Выходит из ближайшего цикла или switch — break
257   Если (record[b'code'] == b'info') and not include_info
258     Если log_unreturned
259       Вызывает logging.debug(f'p4_get_records: info: {record}')
260     Переходит к следующей итерации — continue
261   Иначе, если (record[b'code'] == b'error') and not include_error
262     Если log_unreturned
263       Вызывает logging.error(f'p4_get_records: error: {record}')
264     Переходит к следующей итерации — continue
266   Вызывает results.append(record)
268 Вызывает proc.stdout.close()
269 Возвращает results
```

<a id="sym-2114180"></a>

## p4_get_decoded_records

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 272 · function

```
list[dict] p4_get_decoded_records( cmd: str, opts: list[str], global_opts: Optional[list[str]] = None, *, include_info: bool = False, include_error: bool = False, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 272–289

```
283 Записывает в records значение p4_get_records( cmd, opts, global_opts, include_info=include_info, include_error=include_error, port=port, user=user, client=client)
287 Возвращает [{k.decode(): v.decode() if isinstance(v, bytes) else v for k, v in record.items()} for record in records]
```

<a id="sym-2114181"></a>

## p4_get_login

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 292 · function

```
Optional[str] p4_get_login( *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 292–305

```
298 Операция — ''' Returns the logged in user, or None if there's no valid ticket. '''
299 Записывает в records значение p4_get_decoded_records('login', ['-s'], port=port, user=user, client=client)
302 Если records
303   Возвращает records[0].get('User')
304 Иначе
305   Возвращает None
```

<a id="sym-2114182"></a>

## p4_get_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 308 · function

```
Optional[dict] p4_get_client( get_client_name: str, *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 308–321

```
315 Записывает в records значение p4_get_decoded_records('client', ['-o', get_client_name], port=port, user=user, client=client)
318 Если records
319   Возвращает records[0]
320 Иначе
321   Возвращает None
```

<a id="sym-2114183"></a>

## p4_clients

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 324 · function

```
p4_clients( query_user: str, *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 324–341

```
331 Записывает в records значение p4_get_decoded_records('clients', ['-u', query_user], port=port, user=user, client=client)
334 Обновляет clients операцией : dict[str, dict] = с {}
335 Цикл — for record in records
336   Если record_client := record.get('client')
337     Записывает в clients[record_client] значение record
338   Иначе
339     Вызывает logging.error(f'p4_clients: record missing "client" field: {record}')
341 Возвращает clients
```

<a id="sym-2114184"></a>

## p4_changes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 344 · function

```
list[dict] p4_changes( pathspecs: list[str], *, limit: int = 10, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 344–354

```
352 Записывает в limit значение min(limit, 100)
353 Записывает в opts значение ['-s', 'submitted', '-t', '-L', f'-m{limit}', *pathspecs]
354 Возвращает p4_get_records('changes', opts, port=port, user=user, client=client)
```

<a id="sym-2114185"></a>

## p4_fstat

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 357 · function

```
list[dict] p4_fstat( pathspecs: list[str], *, limit: int = 0, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 357–373

```
365 Обновляет opts операцией : list[str] = с []
367 Если limit > 0
368   Вызывает opts.append(f'-m{limit}')
370 Вызывает opts.extend(pathspecs)
372 Возвращает p4_get_records('fstat', opts, log_unreturned=False, port=port, user=user, client=client)
```

<a id="sym-2114186"></a>

## p4_have

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 376 · function

```
list[dict] p4_have( pathspecs: list[str], *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 376–386

```
383 Записывает в records значение p4_get_decoded_records('have', pathspecs, include_error=True, port=port, user=user, client=client)
386 Возвращает records
```

<a id="sym-2114187"></a>

## is_valid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 395 · function

```
bool is_valid(self)
```

AST · строки 395–400

```
396 Защищённый блок — try
397   Возвращает ((self.stat[b'code'] == b'stat') and (self.contents is not None))
399   Обработчик исключения — except KeyError
400     Возвращает False
```

<a id="sym-2114188"></a>

## text

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 403 · function

```
Optional[str] text(self)
```

AST · строки 403–407

```
404 Если self.contents is not None
405   Возвращает self.contents.decode()
406 Иначе
407   Возвращает None
```

<a id="sym-2114189"></a>

## p4_print

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 410 · function

```
list[P4PrintResult] p4_print( pathspecs: list[str], *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 410–441

```
417 Операция — '''
    Returns a `P4PrintResult` for each path in `pathspecs`.
    If the file does not exist, or is deleted at the specified revision,
    fileContents will be `None`.
    '''
422 Обновляет results операцией : list[P4PrintResult] = с []
423 Записывает в records значение p4_get_records('print', pathspecs, include_info=True, include_error=True, port=port, user=user, client=client)
428 Цикл — for record in records
429   Если (record[b'code'] == b'stat') or (record[b'code'] == b'error')
430     Вызывает results.append(P4PrintResult(record, None))
431     Переходит к следующей итерации — continue
432   Иначе, если record[b'code'] == b'text'
433     Записывает в current_result значение results[-1]
434     Если current_result.contents is None
435       Записывает в current_result.contents значение bytearray()
436     Вызывает current_result.contents.extend(record[b'data'])
437     Переходит к следующей итерации — continue
439   Вызывает logging.warning(f'p4_print(): Unhandled record: {record}')
441 Возвращает results
```

<a id="sym-2114190"></a>

## p4_latest_code_change

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/p4_utils.py, строка 449 · function

```
Optional[int] p4_latest_code_change( paths: list[str], *, in_range: Optional[str] = None, exts: Optional[list[str]] = None, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 449–479

```
458 Операция — '''
    Code CL determination compatible with UGS/precompiled binaries.
    See `WorkspaceUpdate.ExecuteAsync` in `WorkspaceUpdate.cs`
    '''
462 Если exts is None
463   Записывает в exts значение ALL_CODE_EXTS
465 Записывает в rangespec значение f'@{in_range}' if in_range is not None else ''
467 Обновляет code_paths операцией : list[str] = с []
468 Цикл — for path in paths
469   Если path.endswith('...')
470     Вызывает code_paths.extend([f'{path}/*{ext}{rangespec}' for ext in exts])
473 Записывает в code_changes значение p4_changes(code_paths, limit=1, port=port, user=user, client=client)
476 Если len(code_changes) > 0
477   Возвращает max(int(x[b'change']) for x in code_changes)
478 Иначе
479   Возвращает None
```

<a id="sym-2114191"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 36 · function

```
__init__(self, root_dir)
```

AST · строки 36–52

```
37 Вызывает super().__init__()
40 Записывает в self.slate_take_cache значение {}
42 Записывает в self._recordings значение {}
43 Записывает в self._latest_recording значение None
45 Записывает в self._root_dir значение root_dir
48 Вызывает self.load_todays_recordings()
51 Записывает в self._save_stack значение {}
52 Записывает в self.__auto_save_timer значение None
```

<a id="sym-2114192"></a>

## latest_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 55 · function

```
latest_recording(self)
```

AST · строки 55–56

```
56 Возвращает self._latest_recording
```

<a id="sym-2114193"></a>

## latest_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 59 · function

```
latest_recording(self, value)
```

AST · строки 59–60

```
60 Записывает в self._latest_recording значение value
```

<a id="sym-2114194"></a>

## load_todays_recordings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 62 · function

```
load_todays_recordings(self)
```

AST · строки 62–79

```
64 Записывает в save_dir значение self.save_dir()
66 Цикл — for dir_name, sub_dir_names, file_list in os.walk(save_dir)
67   Цикл — for file_name in file_list
68     Записывает в file_path значение os.path.join(dir_name, file_name)
70     Если not file_path.endswith('.json')
71       Переходит к следующей итерации — continue
73     В контексте — with open(file_path) as f
74       Защищённый блок — try
75         Записывает в data значение json.load(f)
76         Записывает в new_recording значение Recording(data=data)
77         Вызывает self.add_recording(new_recording)
78         Обработчик исключения — except json.decoder.JSONDecodeError
79           Вызывает LOGGER.error(f'RecordingManager: Cannot read {file_path}')
```

<a id="sym-2114195"></a>

## save_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 81 · function

```
save_dir(self, sequence=None)
```

AST · строки 81–90

```
82 Записывает в project_dir значение os.path.join(self._root_dir, 'projects')
83 Вызывает os.makedirs(project_dir, exist_ok=True)
85 Записывает в date_string значение switchboard_utils.date_to_string(datetime.date.today())
87 Если sequence
88   Возвращает os.path.join(project_dir, CONFIG.PROJECT_NAME.get_value(), date_string, sequence)
90 Возвращает os.path.join(project_dir, CONFIG.PROJECT_NAME.get_value(), date_string)
```

<a id="sym-2114196"></a>

## add_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 92 · function

```
add_recording(self, recording)
```

AST · строки 92–100

```
94 Записывает в recording_key значение self.recording_key(recording.sequence, recording.slate, recording.take)
95 Записывает в self._recordings[recording_key] значение recording
97 Записывает в slate_take_key значение self.recording_key(recording.sequence, recording.slate)
98 Вызывает self.slate_take_cache.setdefault(slate_take_key, []).append(recording.take)
100 Записывает в self.latest_recording значение recording
```

<a id="sym-2114197"></a>

## add_device_to_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 102 · function

```
add_device_to_recording(self, device_recording, recording)
```

AST · строки 102–107

```
104 Вызывает recording.device_recordings.append(device_recording)
107 Вызывает self.auto_save(recording)
```

<a id="sym-2114198"></a>

## slate_take_available

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 109 · function

```
slate_take_available(self, sequence, slate, take)
```

AST · строки 109–114

```
111 Защищённый блок — try
112   Возвращает take not in self.slate_take_cache[self.recording_key(sequence, slate)]
113   Обработчик исключения — except
114     Возвращает True
```

<a id="sym-2114199"></a>

## auto_save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 116 · function

```
auto_save(self, recording)
```

AST · строки 116–125

```
117 Если self.__auto_save_timer and self.__auto_save_timer.is_alive()
118   Вызывает self.__auto_save_timer.cancel()
121 Вызывает self._save_stack.setdefault(recording._hash, recording)
124 Записывает в self.__auto_save_timer значение threading.Timer(2, self._save)
125 Вызывает self.__auto_save_timer.start()
```

<a id="sym-2114200"></a>

## _save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 127 · function

```
_save(self)
```

AST · строки 127–142

```
129 Цикл — for recording in self._save_stack.values()
130   Записывает в recording_save_path значение self.recording_save_path(recording)
131   Записывает в recording_save_dir значение os.path.dirname(recording_save_path)
134   Вызывает os.makedirs(recording_save_dir, exist_ok=True)
136   В контексте — with open(f'{recording_save_path}', 'w') as f
137     Вызывает json.dump(recording.data(), f, indent=4)
139   Вызывает self.signal_recording_manager_saved.emit(recording)
142 Записывает в self._save_stack значение {}
```

<a id="sym-2114201"></a>

## recording_key

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 145 · function

```
recording_key(sequence, slate, take=None)
```

AST · строки 145–146

```
146 Возвращает '|'.join([x.lower() for x in [sequence, slate, str(take)] if x])
```

<a id="sym-2114202"></a>

## recording_save_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 148 · function

```
recording_save_path(self, recording)
```

AST · строки 148–152

```
150 Записывает в dir_path значение self.save_dir(sequence=recording.sequence)
151 Записывает в file_name значение f'{recording.slate}_T{recording.take}.json'
152 Возвращает os.path.join(dir_path, file_name)
```

<a id="sym-2114203"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 156 · function

```
__init__(self, data={})
```

AST · строки 156–179

```
157 Записывает в self.project значение data.get('project', None)
158 Записывает в self.shoot значение data.get('shoot', 'Default')
159 Записывает в self.sequence значение data.get('sequence', 'Default')
160 Записывает в self.slate_number значение data.get('slate_number', None)
161 Записывает в self.map значение data.get('map', None)
162 Записывает в self.slate значение data.get('slate', None)
163 Записывает в self.take значение data.get('take', None)
164 Записывает в self.description значение data.get('description', None)
165 Записывает в self.date значение data.get('date', None)
166 Записывает в self.changelist значение data.get('changelist', None)
167 Записывает в self.multiuser_session значение data.get('multiuser_session', None)
168 Записывает в self.multiuser_archive значение data.get('multiuser_archive', None)
169 Записывает в self.circle_take значение data.get('circle_take', False)
170 Записывает в self.ng значение data.get('ng', False)
171 Записывает в self.parent_take значение data.get('parent_take', None)
173 Записывает в self.device_recordings значение []
174 Цикл — for device_recording_data in data.get('device_recordings', [])
175   Вызывает self.device_recordings.append(DeviceRecording(data=device_recording_data))
177 Записывает в self.assets значение data.get('assets', [])
179 Записывает в self._hash значение random.getrandbits(64)
```

<a id="sym-2114204"></a>

## data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 181 · function

```
data(self)
```

AST · строки 181–205

```
182 Записывает в data значение {}
183 Записывает в data['project'] значение self.project
184 Записывает в data['shoot'] значение self.shoot
185 Записывает в data['sequence'] значение self.sequence
186 Записывает в data['slate_number'] значение self.slate_number
187 Записывает в data['slate'] значение self.slate
188 Записывает в data['take'] значение self.take
189 Записывает в data['description'] значение self.description
190 Записывает в data['date'] значение self.date
191 Записывает в data['map'] значение self.map
192 Записывает в data['changelist'] значение self.changelist
193 Записывает в data['multiuser_session'] значение self.multiuser_session
194 Записывает в data['multiuser_archive'] значение self.multiuser_archive
195 Записывает в data['circle_take'] значение self.circle_take
196 Записывает в data['ng'] значение self.ng
197 Записывает в data['parent_take'] значение self.parent_take
199 Записывает в data['devices'] значение []
200 Записывает в data['assets'] значение []
202 Цикл — for device_recording in self.device_recordings
203   Вызывает data['devices'].append(device_recording.data())
205 Возвращает data
```

<a id="sym-2114205"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 212 · function

```
__init__(self, data={})
```

AST · строки 212–219

```
213 Записывает в self.device_name значение data.get('device_name', None)
214 Записывает в self.device_type значение data.get('device_type', None)
215 Записывает в self.duration значение data.get('duration', None)
216 Записывает в self.timecode_in значение data.get('timecode_in', None)
217 Записывает в self.timecode_out значение data.get('timecode_out', None)
218 Записывает в self.paths значение data.get('paths', [])
219 Записывает в self.status значение data.get('status', RecordingStatus.NO_DATA)
```

<a id="sym-2114206"></a>

## data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 221 · function

```
data(self)
```

AST · строки 221–231

```
222 Записывает в data значение {}
223 Записывает в data['device_name'] значение self.device_name
224 Записывает в data['device_type'] значение self.device_type
225 Записывает в data['duration'] значение self.duration
226 Записывает в data['timecode_in'] значение self.timecode_in
227 Записывает в data['timecode_out'] значение self.timecode_out
228 Записывает в data['paths'] значение self.paths
229 Записывает в data['status'] значение self.status.name
231 Возвращает data
```

<a id="sym-2114207"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 241 · function

```
__init__(self, root_dir, num_concurrent_jobs=2)
```

AST · строки 241–251

```
242 Вызывает super().__init__()
244 Записывает в self._root_dir значение root_dir
246 Записывает в self.transport_jobs значение {}
247 Записывает в self.active_jobs значение []
249 Вызывает self.load()
251 Записывает в self.num_concurrent_jobs значение num_concurrent_jobs
```

<a id="sym-2114208"></a>

## active_queue_full

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 253 · function

```
active_queue_full(self)
```

AST · строки 253–254

```
254 Возвращает len(self.active_jobs) >= self.num_concurrent_jobs
```

<a id="sym-2114209"></a>

## save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 256 · function

```
save(self)
```

AST · строки 256–259

```
257 В контексте — with open(f'{self.file_path()}', 'w') as f
258   Записывает в data значение [transport_job.data() for transport_job in self.transport_jobs.values()]
259   Вызывает json.dump(data, f, indent=4)
```

<a id="sym-2114210"></a>

## load

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 261 · function

```
load(self)
```

AST · строки 261–275

```
262 Записывает в file_path значение self.file_path()
264 Если not os.path.isfile(file_path)
265   Завершает вызов без значения
267 В контексте — with open(file_path) as f
268   Защищённый блок — try
269     Записывает в data значение json.load(f)
270     Цикл — for d in data
271       Записывает в job_name значение self.job_name(d['slate'], d['take'], d['device_name'])
272       Записывает в transport_job значение TransportJob(d['job_name'], d['device_name'], d['slate'], d['take'], d['date'], d['paths'])
273       Записывает в self.transport_jobs[job_name] значение transport_job
274     Обработчик исключения — except json.decoder.JSONDecodeError
275       Вызывает LOGGER.error(f'TransportQueue: Cannot read {file_path}')
```

<a id="sym-2114211"></a>

## add_transport_job

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 277 · function

```
add_transport_job(self, transport_job)
```

AST · строки 277–281

```
278 Записывает в self.transport_jobs[transport_job.job_name] значение transport_job
279 Вызывает self.save()
281 Вызывает LOGGER.debug(f'add_transport_job {transport_job.job_name}')
```

<a id="sym-2114212"></a>

## run_transport_job

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 283 · function

```
run_transport_job(self, transport_job, device)
```

AST · строки 283–299

```
285 Записывает в take_name значение switchboard_utils.capture_name(transport_job.slate, transport_job.take)
286 Записывает в output_path значение os.path.join(SETTINGS.TRANSPORT_PATH.get_value(), CONFIG.PROJECT_NAME.get_value(), transport_job.date, take_name)
289 Вызывает os.makedirs(output_path, exist_ok=True)
292 Записывает в transport_job.transport_status значение TransportStatus.TRANSPORTING
295 Вызывает self.active_jobs.append(transport_job)
298 Записывает в transport_thread значение threading.Thread(target=self._transport_file, args=[device, transport_job.paths, output_path, transport_job, transport_job.job_name])
299 Вызывает transport_thread.start()
```

<a id="sym-2114213"></a>

## _transport_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 301 · function

```
_transport_file(self, device, device_paths, output_path, transport_job, job_name)
```

AST · строки 301–309

```
302 Вызывает LOGGER.debug('Start Job')
303 Вызывает self.signal_transport_queue_job_started.emit(transport_job)
305 Цикл — for path in device_paths
306   Вызывает LOGGER.debug(f'run_transport_job {path}')
307   Вызывает device.transport_file(path, output_path)
309 Вызывает self._transport_complete(job_name)
```

<a id="sym-2114214"></a>

## _transport_complete

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 311 · function

```
_transport_complete(self, job_name)
```

AST · строки 311–316

```
312 Вызывает LOGGER.debug('End Job')
313 Записывает в transport_job значение self.active_jobs[job_name]
314 Записывает в transport_job.transport_status значение TransportStatus.COMPLETE
316 Вызывает self.signal_transport_queue_job_finished.emit(transport_job)
```

<a id="sym-2114215"></a>

## file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 318 · function

```
file_path(self)
```

AST · строки 318–322

```
319 Записывает в project_dir значение os.path.join(self._root_dir, 'projects', CONFIG.PROJECT_NAME.get_value())
320 Вызывает os.makedirs(project_dir, exist_ok=True)
322 Возвращает os.path.join(project_dir, TRANSPORT_QUEUE_FILE_NAME)
```

<a id="sym-2114216"></a>

## job_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 325 · function

```
job_name(slate, take, device_name)
```

AST · строки 325–326

```
326 Возвращает f'{switchboard_utils.capture_name(slate, take)} {device_name}'
```

<a id="sym-2114217"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 338 · function

```
__init__(self, job_name, device_name, slate, take, date, paths)
```

AST · строки 338–345

```
339 Записывает в self.job_name значение job_name
340 Записывает в self.device_name значение device_name
341 Записывает в self.slate значение slate
342 Записывает в self.take значение take
343 Записывает в self.paths значение paths
344 Записывает в self.date значение date
345 Записывает в self.transport_status значение TransportStatus.READY_FOR_TRANSPORT
```

<a id="sym-2114218"></a>

## data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/recording.py, строка 347 · function

```
data(self)
```

AST · строки 347–356

```
348 Записывает в data значение {}
349 Записывает в data['job_name'] значение self.job_name
350 Записывает в data['device_name'] значение self.device_name
351 Записывает в data['slate'] значение self.slate
352 Записывает в data['take'] значение self.take
353 Записывает в data['date'] значение self.date
354 Записывает в data['paths'] значение self.paths
356 Возвращает data
```

<a id="sym-2114219"></a>

## qInitResources

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/resources.py, строка 7684 · function

```
qInitResources()
```

AST · строки 7684–7685

```
7685 Вызывает QtCore.qRegisterResourceData(0x03, qt_resource_struct, qt_resource_name, qt_resource_data)
```

<a id="sym-2114220"></a>

## qCleanupResources

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/resources.py, строка 7687 · function

```
qCleanupResources()
```

AST · строки 7687–7688

```
7688 Вызывает QtCore.qUnregisterResourceData(0x03, qt_resource_struct, qt_resource_name, qt_resource_data)
```

<a id="sym-2114221"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 13 · function

```
__init__(self, id: int)
```

AST · строки 13–14

```
14 Записывает в self.id значение id
```

<a id="sym-2114222"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 19 · function

```
__init__(self, id: int, path: str)
```

AST · строки 19–21

```
20 Вызывает super().__init__(id)
21 Записывает в self.path значение path
```

<a id="sym-2114223"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 26 · function

```
__init__(self, id: int, project: Project, gamepath: str)
```

AST · строки 26–29

```
27 Вызывает super().__init__(id)
28 Записывает в self.project значение project
29 Записывает в self.gamepath значение gamepath
```

<a id="sym-2114224"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 36 · function

```
__init__(self, id: int, classname: str)
```

AST · строки 36–38

```
37 Вызывает super().__init__(id)
38 Записывает в self.classname значение classname
```

<a id="sym-2114225"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 43 · function

```
__init__( self, id: int, project: Project, assettype: AssetType, gamepath: str, name: str, localpath: str)
```

AST · строки 43–58

```
52 Вызывает super().__init__(id)
54 Записывает в self.project значение project
55 Записывает в self.gamepath значение gamepath
56 Записывает в self.assettype значение assettype
57 Записывает в self.name значение name
58 Записывает в self.localpath значение localpath
```

<a id="sym-2114226"></a>

## __new__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 92 · function

```
__new__(cls)
```

AST · строки 92–96

```
93 Операция — ''' Classic singleton pattern '''
94 Если not hasattr(cls, 'instance')
95   Записывает в cls.instance значение super(SBCache, cls).__new__(cls)
96 Возвращает cls.instance
```

<a id="sym-2114227"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 98 · function

```
__init__(self)
```

AST · строки 98–107

```
100 Записывает в self.con значение None
102 Защищённый блок — try
103   Вызывает self._connect()
104   Вызывает self._verifydb()
105   Обработчик исключения — except (sqlite3.DatabaseError, sqlite3.Error, ValueError)
106     Вызывает self._recreatedb()
107     Вызывает self._verifydb()
```

<a id="sym-2114228"></a>

## _recreatedb

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 109 · function

```
_recreatedb(self)
```

AST · строки 109–122

```
110 Операция — ''' Deletes existing file and re-creates the database '''
112 Если self.con
113   Вызывает self.con.close()
115 Защищённый блок — try
116   Вызывает self._dbfilepath().unlink()
117   Обработчик исключения — except FileNotFoundError
118     Операция — pass
120 Вызывает self._dbfilepath().parent.mkdir(parents=True, exist_ok=True)
121 Вызывает self._connect()
122 Вызывает self._initializedb()
```

<a id="sym-2114229"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 124 · function

```
_connect(self)
```

AST · строки 124–126

```
125 Операция — ''' Connect to the database in the given path '''
126 Записывает в self.con значение sqlite3.connect(str(self._dbfilepath()))
```

<a id="sym-2114230"></a>

## _initializedb

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 128 · function

```
_initializedb(self)
```

AST · строки 128–184

```
129 Операция — ''' Creates required tables '''
132 Вызывает self.con.execute('''
        CREATE TABLE IF NOT EXISTS Metadata (
            Major INTEGER NOT NULL,
            Minor INTEGER NOT NULL,
            Patch INTEGER NOT NULL
        )
        ''')
141 Вызывает self.con.execute('''
        INSERT INTO Metadata (Major, Minor, Patch)
        VALUES (?, ?, ?)
    ''', self.version)
146 Вызывает self.con.execute('''
        CREATE TABLE IF NOT EXISTS Projects (
            ProjectId INTEGER PRIMARY KEY,
            LocalPath TEXT NOT NULL
        )
    ''')
153 Вызывает self.con.execute('''
        CREATE TABLE IF NOT EXISTS Maps (
            MapId INTEGER PRIMARY KEY,
            GamePath TEXT NOT NULL,
            ProjectId INTEGER NOT NULL,
            FOREIGN KEY (ProjectId) REFERENCES Projects (ProjectId)
        )
    ''')
163 Вызывает self.con.execute('''
        CREATE TABLE IF NOT EXISTS AssetTypes (
            AssetTypeId INTEGER PRIMARY KEY,
            ClassName TEXT NOT NULL UNIQUE
        )
    ''')
171 Вызывает self.con.execute('''
        CREATE TABLE IF NOT EXISTS Assets (
            AssetId INTEGER PRIMARY KEY,
            ProjectId INTEGER NOT NULL,
            AssetTypeId INTEGER NOT NULL,
            Name TEXT NOT NULL,
            GamePath TEXT NOT NULL,
            LocalPath TEXT NOT NULL,
            FOREIGN KEY (ProjectId) REFERENCES Projects (ProjectId),
            FOREIGN KEY (AssetTypeId) REFERENCES AssetTypes (AssetTypeId)
        )
    ''')
184 Вызывает self.con.commit()
```

<a id="sym-2114231"></a>

## _verifydb

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 186 · function

```
_verifydb(self)
```

AST · строки 186–199

```
187 Операция — ''' Makes sure that everything needed in the database exists '''
190 Записывает в cur значение self.con.execute('''
        SELECT Major, Minor, Patch FROM Metadata
    ''')
194 Записывает в row значение cur.fetchone()
196 Записывает в dbversion значение (row[0], row[1], row[2])
198 Если dbversion != self.version
199   Выбрасывает исключение — raise ValueError
```

<a id="sym-2114232"></a>

## _dbfilename

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 201 · function

```
str _dbfilename(self)
```

AST · строки 201–203

```
202 Операция — ''' Returns default filename for this database '''
203 Возвращает "sbcache.db"
```

<a id="sym-2114233"></a>

## _dbfilepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 205 · function

```
str _dbfilepath(self)
```

AST · строки 205–207

```
206 Операция — ''' Returns default filepath of this database '''
207 Возвращает ROOT_SBCACHE_PATH / self._dbfilename()
```

<a id="sym-2114234"></a>

## query_or_create_project

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 209 · function

```
Project query_or_create_project(self, filepath: str)
```

AST · строки 209–232

```
210 Операция — ''' Creates or returns the project with the given filepath'''
213 Записывает в cur значение self.con.execute('''
        SELECT ProjectId, LocalPath FROM Projects
        WHERE LocalPath = ?
    ''', (filepath,))
218 Записывает в row значение cur.fetchone()
220 Если row
222   Возвращает Project(row[0], row[1])
223 Иначе
225   Записывает в cur значение self.con.execute('''
            INSERT INTO Projects (LocalPath)
            VALUES (?)
        ''', (filepath,))
230   Вызывает self.con.commit()
232   Возвращает Project(id=cur.lastrowid, path=filepath)
```

<a id="sym-2114235"></a>

## query_project

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 234 · function

```
Project|None query_project(self, filepath: str)
```

AST · строки 234–247

```
235 Операция — ''' Returns the project with the given filepath. None if non-existent'''
237 Записывает в cur значение self.con.execute('''
        SELECT ProjectId, LocalPath FROM Projects
        WHERE LocalPath = ?
    ''', (filepath,))
242 Записывает в row значение cur.fetchone()
244 Если row
245   Возвращает Project(row[0], row[1])
247 Возвращает None
```

<a id="sym-2114236"></a>

## query_maps

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 249 · function

```
list[Map] query_maps(self, project: Project)
```

AST · строки 249–262

```
250 Операция — ''' Returns a list with all the maps of the given project '''
253 Записывает в cur значение self.con.execute('''
        SELECT MapId, GamePath FROM Maps
        WHERE ProjectId = ?
    ''', (project.id,))
258 Записывает в rows значение cur.fetchall()
261 Записывает в maps значение [Map(id=row[0], project=project, gamepath=row[1]) for row in rows]
262 Возвращает maps
```

<a id="sym-2114237"></a>

## update_project_maps

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 264 · function

```
update_project_maps(self, maps: list[Map], project: Project)
```

AST · строки 264–279

```
265 Операция — ''' Replaces all the maps of a project with those in the given list. '''
268 Вызывает self.con.execute('''
        DELETE FROM Maps
        WHERE ProjectId = ?
    ''', (project.id,))
274 Вызывает self.con.executemany('''
        INSERT INTO Maps (GamePath, ProjectId)
        VALUES (?, ?)
    ''', [(map.gamepath, project.id) for map in maps])
279 Вызывает self.con.commit()
```

<a id="sym-2114238"></a>

## query_or_create_assettype

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 281 · function

```
AssetType query_or_create_assettype(self, classname: str)
```

AST · строки 281–309

```
282 Операция — ''' Returns the asset type of the given classname, which should be unique.
    If it doesn't exist, then it creates it. '''
287 Записывает в classname значение self.normalize_classname(classname)
290 Записывает в cur значение self.con.execute('''
        SELECT AssetTypeId, ClassName FROM AssetTypes
        WHERE ClassName = ?
    ''', (classname,))
295 Записывает в row значение cur.fetchone()
297 Если row
299   Возвращает AssetType(row[0], row[1])
300 Иначе
302   Записывает в cur значение self.con.execute('''
            INSERT INTO AssetTypes (ClassName)
            VALUES (?)
        ''', (classname,))
307   Вызывает self.con.commit()
309   Возвращает AssetType(id=cur.lastrowid, classname=classname)
```

<a id="sym-2114239"></a>

## normalize_classname

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 311 · function

```
normalize_classname(self, classname: str)
```

AST · строки 311–317

```
312 Операция — ''' Sometimes classnames are fully namespaced, e.g. /Script/Module.Classname and sometimes they aren't. To avoid duplicate assets due to differing classnames, we opt to drop the namespace. Currently all interesting classes in Switchboard don't have namespace collisions.
    '''
317 Возвращает classname.split('.')[-1]
```

<a id="sym-2114240"></a>

## query_assets_by_classname

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 319 · function

```
list[Asset] query_assets_by_classname(self, project: Project, classnames: Iterable[str])
```

AST · строки 319–352

```
320 Операция — ''' Returns a list of assets that are of any of the given classnames. '''
323 Записывает в assettypes значение [self.query_or_create_assettype(classname) for classname in classnames]
324 Записывает в assettype_ids значение [assettype.id for assettype in assettypes]
327 Записывает в idstring значение ','.join(['?'] * len(assettype_ids))
328 Записывает в cur значение self.con.execute( f'''
        SELECT AssetId, AssetTypeId, GamePath, Name, LocalPath FROM Assets
        WHERE ProjectId = ? AND AssetTypeId IN ({idstring})
        ''', (project.id, *assettype_ids) )
336 Записывает в rows значение cur.fetchall()
340 Записывает в assetype_for_id значение {assettype.id: assettype for assettype in assettypes}
342 Вложенное определение — def AssetFromRow(row):
352 Возвращает [AssetFromRow(row) for row in rows]
```

<a id="sym-2114241"></a>

## query_assets_by_classname::AssetFromRow

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 342 · function

```
query_assets_by_classname::AssetFromRow(row)
```

AST · строки 342–350

```
343 Записывает в assettype значение assetype_for_id[row[1]]
344 Возвращает Asset( id=row[0], project=project, assettype=assettype, gamepath=row[2], name=row[3], localpath=row[4])
```

<a id="sym-2114242"></a>

## update_project_assets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 354 · function

```
None update_project_assets(self, project: Project, assets: list[Asset])
```

AST · строки 354–371

```
355 Операция — ''' Updates all the assets of the given project. Since the project is specified in
    the arguments, the project property of the assets in the list is ignored.
    '''
360 Вызывает self.con.execute('''
        DELETE FROM Assets
        WHERE ProjectId = ?
    ''', (project.id,))
366 Вызывает self.con.executemany('''
        INSERT INTO Assets (ProjectId, AssetTypeId, Name, GamePath, LocalPath)
        VALUES (?, ?, ?, ?, ?)
    ''', [(project.id, asset.assettype.id, asset.name, asset.gamepath, asset.localpath) for asset in assets])
371 Вызывает self.con.commit()
```

<a id="sym-2114243"></a>

## merge_project_assets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/sbcache.py, строка 373 · function

```
None merge_project_assets(self, project: Project, assets: list[Asset])
```

AST · строки 373–407

```
374 Операция — ''' Inserts new assets into the Assets table.
    To resolve conflicts with existing ones (determined by the GamePath alone for the given project), 
    it updates the other fields. Pre-existing assets are left as they were.
    '''
380 Вызывает self.con.execute('''
        CREATE UNIQUE INDEX IF NOT EXISTS idx_assets_project_gamepath
        ON Assets(ProjectId, GamePath)
    ''')
386 Вызывает self.con.executemany('''
        INSERT INTO Assets
        (ProjectId, AssetTypeId, Name, GamePath, LocalPath)
        VALUES (?, ?, ?, ?, ?)
        ON CONFLICT(ProjectId, GamePath) DO UPDATE
        SET AssetTypeId = excluded.AssetTypeId,
            Name        = excluded.Name,
            LocalPath   = excluded.LocalPath
    ''', [ ( project.id, asset.assettype.id, asset.name, asset.gamepath, asset.localpath ) for asset in assets ] )
407 Вызывает self.con.commit()
```

<a id="sym-2114244"></a>

## clear_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 22 · function

```
clear_widgets(layout)
```

AST · строки 22–24

```
23 Цикл — for i in range(layout.count())
24   Вызывает layout.takeAt(0)
```

<a id="sym-2114245"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 38 · function

```
__init__( self, batch_completed_signal: QtCore.Signal, search_settings_fn: Callable)
```

AST · строки 38–63

```
42 Операция — '''
    Initializes the search updater that subscribes to the batch manager's signal. Args: batch_completed_signal (int, bool): Progress signal emitted by the batch manager. The first argument (int) is how many settings were added in this batch. The second argument (bool) is True if there is still work pending. search_settings_fn : The function to call to update the search. '''
52 Если batch_completed_signal is None
53   Выбрасывает исключение — raise ValueError("batch_manager cannot be None")
55 Если search_settings_fn is None
56   Выбрасывает исключение — raise ValueError("search_settings_fn cannot be None")
58 Записывает в self.search_settings_fn значение search_settings_fn
59 Записывает в self.batch_completed_signal значение batch_completed_signal
60 Записывает в self.settings_added_since_last_search_update значение 0
63 Вызывает self.batch_completed_signal.connect(self.update_search_results)
```

<a id="sym-2114246"></a>

## update_search_results

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 65 · function

```
update_search_results(self, settings_added: int, has_pending_work: bool)
```

AST · строки 65–82

```
66 Операция — '''
    Updates the search results incrementally as new settings are added.
    Signature matches batch_completed_signal.

    Args:
        settings_added : Number of settings added during the batch.
        has_pending_work : True if there is more pending work, False otherwise.
    '''
75 Обновляет self.settings_added_since_last_search_update операцией += с settings_added
77 Если not has_pending_work or self.settings_added_since_last_search_update > self.MIN_SETTINGS_ADDED_PER_UPDATE
79   Записывает в self.settings_added_since_last_search_update значение 0
82   Вызывает self.search_settings_fn()
```

<a id="sym-2114247"></a>

## __del__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 84 · function

```
__del__(self)
```

AST · строки 84–86

```
85 Если self.batch_completed_signal and self.update_search_results
86   Вызывает self.batch_completed_signal.disconnect(self.update_search_results)
```

<a id="sym-2114248"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 90 · function

```
__init__(self, settings: UserSettings, in_config: Config)
```

AST · строки 90–125

```
91 Вызывает super().__init__()
92 Записывает в self.plugin_widgets значение {}
93 Записывает в self.config значение in_config
96 Записывает в self.ui значение QtWidgets.QDialog()
97 Вызывает self.ui.resize(800, 800)
98 Записывает в dialog_layout значение QtWidgets.QVBoxLayout(self.ui)
99 Вызывает dialog_layout.setContentsMargins(2, 2, 2, 2)
100 Вызывает self.ui.setWindowTitle("Settings")
101 Вызывает self.ui.finished.connect(self._on_finished)
103 Вызывает self._create_search_area(dialog_layout)
104 Записывает в self.general_settings_list значение [ self._create_config_path_settings(), self._create_switchboard_settings(settings, self.config), self._create_project_settings(self.config), self._create_multi_user_server_settings(self.config) ]
111 Вызывает self._create_tab_widget(dialog_layout)
113 Записывает в self.settings_search значение SettingsSearch([self.ui.all_settings_scroll_area, self.ui.general_settings_scroll_area])
114 Вызывает self.ui.searchBar.textChanged.connect(self._on_search_text_edited)
119 Вложенное определение — def update_search_fn():
124 Записывает в batch_completed_signal значение Setting.get_create_ui_batch_manager().signal_batch_completed
125 Записывает в self.search_updater значение CreateUISearchUpdater(batch_completed_signal, update_search_fn)
```

<a id="sym-2114249"></a>

## __init__::update_search_fn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 119 · function

```
__init__::update_search_fn()
```

AST · строки 119–122

```
120 Операция — '''Helper function to only conduct the search when needed'''
121 Если len(self.ui.searchBar.text()) > 0
122   Вызывает self._search_settings_again()
```

<a id="sym-2114250"></a>

## select_all_tab

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 127 · function

```
select_all_tab(self)
```

AST · строки 127–128

```
128 Вызывает self._on_tab_changed(0)
```

<a id="sym-2114251"></a>

## _on_tab_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 130 · function

```
_on_tab_changed(self, index: int)
```

AST · строки 130–171

```
131 Операция — """
    Because of the All category, widgets need to be re-parented constantly.
    """
134 Вызывает clear_widgets(self.ui.all_settings_scroll_area.layout())
135 Вызывает clear_widgets(self.ui.general_settings_scroll_area.layout())
137 Записывает в is_all_category значение index == 0
138 Если is_all_category
139   Цикл — for general_setting_widget in self.general_settings_list
140     Вызывает self.ui.all_settings_scroll_area.layout().addWidget(general_setting_widget)
142   Цикл — for (group_box, scroll_bar) in self.plugin_widgets.values()
143     Вызывает scroll_bar.takeWidget()
144     Вызывает self.ui.all_settings_scroll_area.layout().addWidget(group_box)
147   Вызывает self.ui.all_settings_scroll_area.layout().addItem( QtWidgets.QSpacerItem(20, 40, QtWidgets.QSizePolicy.Minimum, QtWidgets.QSizePolicy.Expanding) )
152 Записывает в is_general_category значение index == 1
153 Если is_general_category
154   Цикл — for general_setting_widget in self.general_settings_list
155     Вызывает self.ui.general_settings_scroll_area.layout().addWidget(general_setting_widget)
157   Вызывает self.ui.general_settings_scroll_area.layout().addItem( QtWidgets.QSpacerItem(20, 40, QtWidgets.QSizePolicy.Minimum, QtWidgets.QSizePolicy.Expanding) )
162 Записывает в is_plugin значение not is_all_category and not is_general_category
163 Если is_plugin
164   Записывает в plugin_name значение self.ui.tab_widget.tabText(index)
165   Записывает в (group_box, scroll_bar) значение self.plugin_widgets[plugin_name]
166   Записывает в is_plugin_widget_missing значение scroll_bar.widget() is None
167   Если is_plugin_widget_missing
168     Вызывает scroll_bar.setWidget(group_box)
170 Вызывает self._search_settings_again()
171 Завершает вызов без значения
```

<a id="sym-2114252"></a>

## _on_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 173 · function

```
_on_finished(self, result: int)
```

AST · строки 173–196

```
174 Вызывает self.config.P4_ENABLED.signal_setting_changed.disconnect(self._on_source_control_setting_changed)
180 Если (self._changed_config_path in self._config_paths and self._changed_config_path != self._current_config_path)
183   Записывает в rel_config_path значение config.CONFIG_MGR.get_relative_config_path(self._changed_config_path)
184   Записывает в reply значение QtWidgets.QMessageBox.question( self.ui, 'Confirm Overwrite', ('Are you sure you would like to change the config path and ' f'overwrite the existing config file "{rel_config_path}"?'), QtWidgets.QMessageBox.Yes, QtWidgets.QMessageBox.No)
190   Если reply != QtWidgets.QMessageBox.Yes
193     Записывает в self._changed_config_path значение None
196 Записывает в self.search_updater значение None
```

<a id="sym-2114253"></a>

## _search_settings_again

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 198 · function

```
_search_settings_again(self)
```

AST · строки 198–199

```
199 Вызывает self._on_search_text_edited(self.ui.searchBar.text())
```

<a id="sym-2114254"></a>

## _on_search_text_edited

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 201 · function

```
_on_search_text_edited(self, search_string: str)
```

AST · строки 201–202

```
202 Вызывает self.settings_search.search(search_string)
```

<a id="sym-2114255"></a>

## _create_search_area

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 204 · function

```
_create_search_area(self, dialog_layout)
```

AST · строки 204–220

```
205 Записывает в self.ui.search_area значение QtWidgets.QWidget()
206 Записывает в search_layout значение QtWidgets.QHBoxLayout(self.ui.search_area)
207 Вызывает search_layout.setContentsMargins(1, 1, 1, 1)
209 Записывает в self.ui.searchBar значение QtWidgets.QLineEdit()
210 Вызывает self.ui.searchBar.setPlaceholderText("Search")
211 Вызывает search_layout.addWidget(self.ui.searchBar)
213 Записывает в pixmap значение QtGui.QPixmap(":icons/images/view_button.png")
214 Записывает в self.ui.view_options значение DropDownMenuComboBox(QtGui.QIcon(pixmap))
215 Вызывает self.ui.view_options.addItem(COLLAPSE_ALL_TEXT)
216 Вызывает self.ui.view_options.addItem(EXPAND_ALL_TEXT)
218 Вызывает self.ui.view_options.on_select_option.connect(self._on_view_option_selected)
219 Вызывает search_layout.addWidget(self.ui.view_options)
220 Вызывает dialog_layout.addWidget(self.ui.search_area)
```

<a id="sym-2114256"></a>

## _on_view_option_selected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 222 · function

```
_on_view_option_selected(self, selected_item)
```

AST · строки 222–226

```
223 Если selected_item == COLLAPSE_ALL_TEXT
224   Вызывает self._set_categories_expanded(False)
225 Иначе, если selected_item == EXPAND_ALL_TEXT
226   Вызывает self._set_categories_expanded(True)
```

<a id="sym-2114257"></a>

## _set_categories_expanded

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 228 · function

```
_set_categories_expanded(self, should_expand: bool)
```

AST · строки 228–251

```
229 Вложенное определение — def _set_expanded_recursive(widget_or_layout, should_expand: bool):
250 Записывает в active_tab_content значение self.ui.tab_widget.currentWidget()
251 Вызывает _set_expanded_recursive(active_tab_content, should_expand)
```

<a id="sym-2114258"></a>

## _set_categories_expanded::_set_expanded_recursive

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 229 · function

```
_set_categories_expanded::_set_expanded_recursive(widget_or_layout, should_expand: bool)
```

AST · строки 229–248

```
230 Если isinstance(widget_or_layout, CollapsibleGroupBox)
231   Вызывает widget_or_layout.set_expanded(should_expand)
233 Записывает в layout значение widget_or_layout
234 Если isinstance(widget_or_layout, QtWidgets.QWidget)
235   Если isinstance(widget_or_layout, QtWidgets.QScrollArea)
236     Записывает в layout значение widget_or_layout.widget().layout()
237   Иначе
238     Записывает в layout значение widget_or_layout.layout()
240 Если layout is None
241   Завершает вызов без значения
243 Цикл — for i in range(layout.count())
244   Записывает в layout_item значение layout.itemAt(i)
245   Если layout_item.widget()
246     Вызывает _set_expanded_recursive(layout_item.widget(), should_expand)
247   Иначе, если layout_item.layout()
248     Вызывает _set_expanded_recursive(layout_item.layout(), should_expand)
```

<a id="sym-2114259"></a>

## _create_config_path_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 253 · function

```
_create_config_path_settings(self)
```

AST · строки 253–271

```
254 Записывает в self.ui.config_path_layout значение QtWidgets.QWidget()
255 Записывает в layout значение QtWidgets.QHBoxLayout(self.ui.config_path_layout)
257 Записывает в self.ui.config_path_label значение QtWidgets.QLabel()
258 Вызывает self.ui.config_path_label.setText("Config Path")
260 Записывает в self.ui.config_path_line_edit значение QtWidgets.QLineEdit()
261 Вызывает self.ui.config_path_line_edit.textChanged.connect( self.config_path_text_changed)
264 Вызывает layout.addWidget(self.ui.config_path_label)
265 Вызывает layout.addWidget(self.ui.config_path_line_edit)
268 Записывает в self._config_paths значение config.CONFIG_MGR.list_config_paths()
269 Вызывает self.set_config_path(SETTINGS.CONFIG)
271 Возвращает self.ui.config_path_layout
```

<a id="sym-2114260"></a>

## _create_switchboard_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 273 · function

```
_create_switchboard_settings(self, settings: UserSettings, in_config: Config)
```

AST · строки 273–290

```
274 Записывает в self.ui.switchboard_settings_group значение CollapsibleGroupBox()
275 Вызывает self.ui.switchboard_settings_group.setTitle("Switchboard")
276 Записывает в layout значение QtWidgets.QVBoxLayout(self.ui.switchboard_settings_group)
278 Записывает в settings_dict значение { "address": settings.ADDRESS, "transport_path": settings.TRANSPORT_PATH, "listener_exe": in_config.LISTENER_EXE, "sblhelper_exe": in_config.SBLHELPER_EXE, }
285 Записывает в self.ui.switchboard_settings_sub_group значение QtWidgets.QGroupBox()
286 Записывает в form_layout значение QtWidgets.QFormLayout(self.ui.switchboard_settings_sub_group)
287 Вызывает layout.addWidget(self.ui.switchboard_settings_sub_group)
288 Вызывает self._create_settings_section(settings_dict, form_layout)
290 Возвращает self.ui.switchboard_settings_group
```

<a id="sym-2114261"></a>

## _create_project_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 292 · function

```
_create_project_settings(self, in_config: Config)
```

AST · строки 292–301

```
293 Записывает в self.ui.project_settings_group значение CollapsibleGroupBox()
294 Вызывает self.ui.project_settings_group.setTitle("Project Settings")
295 Записывает в layout значение QtWidgets.QVBoxLayout(self.ui.project_settings_group)
297 Вызывает self._create_basic_settings(in_config, layout)
298 Вызывает self._create_osc_settings(in_config, layout)
299 Вызывает self._create_source_control_settings(in_config, layout)
301 Возвращает self.ui.project_settings_group
```

<a id="sym-2114262"></a>

## _create_basic_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 303 · function

```
_create_basic_settings(self, in_config: Config, layout: QtWidgets.QFormLayout)
```

AST · строки 303–307

```
304 Записывает в self.ui.basic_settings_group значение QtWidgets.QGroupBox()
305 Записывает в form_layout значение QtWidgets.QFormLayout(self.ui.basic_settings_group)
306 Вызывает layout.addWidget(self.ui.basic_settings_group)
307 Вызывает self._create_settings_section(in_config.basic_project_settings, form_layout)
```

<a id="sym-2114263"></a>

## _create_osc_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 309 · function

```
_create_osc_settings(self, in_config: Config, layout: QtWidgets.QFormLayout)
```

AST · строки 309–313

```
310 Записывает в self.ui.osc_settings_group значение QtWidgets.QGroupBox("OSC")
311 Записывает в form_layout значение QtWidgets.QFormLayout(self.ui.osc_settings_group)
312 Вызывает layout.addWidget(self.ui.osc_settings_group)
313 Вызывает self._create_settings_section(in_config.osc_settings, form_layout)
```

<a id="sym-2114264"></a>

## _create_source_control_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 315 · function

```
_create_source_control_settings(self, in_config: Config, layout: QtWidgets.QFormLayout)
```

AST · строки 315–336

```
316 Записывает в self.ui.source_control_settings_group значение QtWidgets.QGroupBox("Source Control")
317 Вызывает self.ui.source_control_settings_group.setCheckable(True)
318 Вызывает self.ui.source_control_settings_group.setStyleSheet( 'QGroupBox::indicator:checked:hover {image: url(:icons/images/check_box_checked_hovered.png);}' 'QGroupBox::indicator:checked {image: url(:icons/images/check_box_checked.png);}' 'QGroupBox::indicator:unchecked:hover {image: url(:icons/images/check_box_hovered.png);}' 'QGroupBox::indicator:unchecked {image: url(:icons/images/check_box.png);}' )
324 Записывает в form_layout значение QtWidgets.QFormLayout(self.ui.source_control_settings_group)
325 Вызывает layout.addWidget(self.ui.source_control_settings_group)
328 Вызывает self.ui.source_control_settings_group.setChecked(in_config.P4_ENABLED.get_value())
329 Вызывает self.ui.source_control_settings_group.toggled.connect(self._on_group_source_control_changed)
330 Вызывает in_config.P4_ENABLED.signal_setting_changed.connect(self._on_source_control_setting_changed)
331 Записывает в settings_to_show значение { key: setting for (key, setting) in in_config.source_control_settings.items() if setting != in_config.P4_ENABLED }
336 Вызывает self._create_settings_section(settings_to_show, form_layout)
```

<a id="sym-2114265"></a>

## _on_group_source_control_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 338 · function

```
_on_group_source_control_changed(self)
```

AST · строки 338–340

```
339 Вызывает CONFIG.P4_ENABLED.update_value(self.ui.source_control_settings_group.isChecked())
340 Вызывает CONFIG.save()
```

<a id="sym-2114266"></a>

## _on_source_control_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 342 · function

```
_on_source_control_setting_changed(self, old_value: bool, new_value: bool)
```

AST · строки 342–343

```
343 Вызывает self.ui.source_control_settings_group.setChecked(new_value)
```

<a id="sym-2114267"></a>

## _create_multi_user_server_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 345 · function

```
_create_multi_user_server_settings(self, in_config: Config)
```

AST · строки 345–355

```
346 Записывает в self.ui.multi_user_settings значение CollapsibleGroupBox()
347 Вызывает self.ui.multi_user_settings.setTitle("Multi User Server")
348 Записывает в layout значение QtWidgets.QVBoxLayout(self.ui.multi_user_settings)
350 Записывает в self.ui.multi_user_settings_sub_group значение QtWidgets.QGroupBox()
351 Записывает в form_layout значение QtWidgets.QFormLayout(self.ui.multi_user_settings_sub_group)
352 Вызывает layout.addWidget(self.ui.multi_user_settings_sub_group)
353 Вызывает self._create_settings_section(in_config.mu_settings, form_layout)
355 Возвращает self.ui.multi_user_settings
```

<a id="sym-2114268"></a>

## _create_settings_section

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 357 · function

```
_create_settings_section(self, dict: Dict[str, Setting], layout: QtWidgets.QFormLayout)
```

AST · строки 357–360

```
358 Записывает в setting_list значение [setting for _, setting in dict.items()]
359 Цикл — for setting in setting_list
360   Вызывает setting.create_ui(override_device_name=None, form_layout=layout)
```

<a id="sym-2114269"></a>

## _create_tab_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 362 · function

```
_create_tab_widget(self, parent_layout)
```

AST · строки 362–395

```
363 Записывает в self.ui.tab_widget значение HorizontalTabWidget()
364 Вызывает self.ui.tab_widget.setTabPosition(QtWidgets.QTabWidget.West)
365 Вызывает parent_layout.addWidget(self.ui.tab_widget)
368 Записывает в self.ui.all_tab_root значение QtWidgets.QScrollArea()
369 Вызывает self.ui.all_tab_root.setWidgetResizable(True)
370 Вызывает self.ui.all_tab_root.setSizeAdjustPolicy(QtWidgets.QAbstractScrollArea.AdjustToContents)
371 Вызывает self.ui.all_tab_root.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Expanding)
373 Записывает в self.ui.all_settings_scroll_area значение QtWidgets.QWidget()
374 Записывает в all_layout значение QtWidgets.QVBoxLayout(self.ui.all_settings_scroll_area)
375 Вызывает all_layout.setContentsMargins(2, 2, 2, 2)
376 Вызывает self.ui.all_tab_root.setWidget(self.ui.all_settings_scroll_area)
379 Записывает в self.ui.general_tab_root значение QtWidgets.QScrollArea()
380 Вызывает self.ui.general_tab_root.setWidgetResizable(True)
381 Вызывает self.ui.general_tab_root.setSizeAdjustPolicy(QtWidgets.QAbstractScrollArea.AdjustToContents)
382 Вызывает self.ui.general_tab_root.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Expanding)
384 Записывает в self.ui.general_settings_scroll_area значение QtWidgets.QWidget()
385 Записывает в general_layout значение QtWidgets.QVBoxLayout(self.ui.general_settings_scroll_area)
386 Вызывает general_layout.setContentsMargins(2, 2, 2, 2)
387 Вызывает self.ui.general_tab_root.setWidget(self.ui.general_settings_scroll_area)
390 Вызывает self.ui.tab_widget.addTab(self.ui.all_tab_root, "All")
391 Вызывает self.ui.tab_widget.addTab(self.ui.general_tab_root, "General")
393 Вызывает self.ui.tab_widget.currentChanged.connect( self._on_tab_changed )
```

<a id="sym-2114270"></a>

## config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 397 · function

```
config_path(self)
```

AST · строки 397–401

```
398 Если self._changed_config_path
399   Возвращает self._changed_config_path
401 Возвращает self._current_config_path
```

<a id="sym-2114271"></a>

## set_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 403 · function

```
set_config_path(self, config_path: pathlib.Path)
```

AST · строки 403–418

```
404 Записывает в self._current_config_path значение config_path
405 Записывает в self._changed_config_path значение None
407 Если not config_path
408   Записывает в self._changed_config_path значение config.Config.DEFAULT_CONFIG_PATH
409   Записывает в config_path_str значение self._changed_config_path.stem
410 Иначе
412   Защищённый блок — try
413     Записывает в config_path_str значение str( config.CONFIG_MGR.get_relative_config_path(config_path).with_suffix(''))
415     Обработчик исключения — except ValueError
416       Записывает в config_path_str значение str(config_path)
418 Вызывает self.ui.config_path_line_edit.setText(config_path_str)
```

<a id="sym-2114272"></a>

## config_path_text_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 420 · function

```
config_path_text_changed(self, config_path_str)
```

AST · строки 420–436

```
421 Записывает в config_path значение config.Config.DEFAULT_CONFIG_PATH
423 Вызывает sb_widgets.set_qt_property( self.ui.config_path_line_edit, "input_error", False)
426 Защищённый блок — try
427   Записывает в config_path значение config.CONFIG_MGR.get_absolute_config_path(config_path_str)
428   Обработчик исключения — except Exception as e
429     Вызывает sb_widgets.set_qt_property( self.ui.config_path_line_edit, "input_error", True)
432     Записывает в rect значение self.ui.config_path_line_edit.parent().mapToGlobal( self.ui.config_path_line_edit.geometry().topRight())
434     Вызывает QtWidgets.QToolTip().showText(rect, str(e))
436 Записывает в self._changed_config_path значение config_path
```

<a id="sym-2114273"></a>

## add_plugin_settings_widgets_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 438 · function

```
add_plugin_settings_widgets_to_layout( self, plugin_cls: Device, plugin_settings: list[Setting], layout: QtWidgets.QLayout, stylevariant: str = '', device_name: Optional[str] = None, instance_settings: list[Setting] | None = None, )
```

AST · строки 438–495

```
447 Операция — ''' Organizes plugin_settings into categories group boxes and adds them to the given layout'''
449 Если instance_settings is None
450   Записывает в instance_settings значение []
452 Записывает в all_settings значение instance_settings + plugin_settings
454 Обновляет scategories операцией : dict[str, list[Setting]] = с {}
456 Цикл — for setting in all_settings: # Don't create categories for hidden properties, or you might end up with an empty category
459   Если not setting.show_ui
460     Переходит к следующей итерации — continue
462   Записывает в category значение setting.category
464   Если category not in scategories
465     Записывает в scategories[category] значение []
467   Вызывает scategories[category].append(setting)
470 Записывает в scategories значение plugin_cls.sort_setting_categories(scategories)
473 Цикл — for category, settings in scategories.items()
475   Записывает в scategory_group_box значение QtWidgets.QGroupBox()
476   Вызывает scategory_group_box.setTitle(category)
477   Вызывает scategory_group_box.setLayout(QtWidgets.QVBoxLayout())
478   Вызывает scategory_group_box.setSizePolicy( QtWidgets.QSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Maximum) )
483   Вызывает scategory_group_box.setProperty('stylevariant', stylevariant)
485   Записывает в scategory_layout значение QtWidgets.QFormLayout()
486   Вызывает scategory_group_box.layout().addLayout(scategory_layout)
489   Цикл — for setting in settings: # Instance settings don't specify override_device_name
491     Записывает в override_device_name значение device_name if setting in plugin_settings else None
492     Вызывает setting.create_ui(form_layout=scategory_layout, override_device_name=override_device_name)
495   Вызывает layout.addWidget(scategory_group_box)
```

<a id="sym-2114274"></a>

## add_section_for_plugin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_dialog.py, строка 498 · function

```
add_section_for_plugin( self, plugin_name: str, plugin_cls: Device, plugin_settings: list[Setting], device_settings: list[tuple[str, list[Setting], list[Setting]]] )
```

AST · строки 498–572

```
506 Записывает в any_device_settings значение ( any([device[1] for device in device_settings]) or any([device[2] for device in device_settings]))
510 Если not any_device_settings
511   Завершает вызов без значения
514 Записывает в plugin_group_box значение CollapsibleGroupBox()
515 Вызывает plugin_group_box.setTitle(f'{plugin_name} Settings')
516 Вызывает plugin_group_box.setLayout(QtWidgets.QVBoxLayout())
517 Вызывает plugin_group_box.setSizePolicy( QtWidgets.QSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Maximum) )
522 Записывает в scroll_bar значение QtWidgets.QScrollArea()
523 Вызывает scroll_bar.setWidget(plugin_group_box)
524 Вызывает scroll_bar.setWidgetResizable(True)
525 Вызывает scroll_bar.setSizeAdjustPolicy(QtWidgets.QAbstractScrollArea.AdjustIgnored)
526 Вызывает scroll_bar.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Expanding)
527 Записывает в scroll_layout значение QtWidgets.QVBoxLayout(scroll_bar)
528 Вызывает scroll_layout.setContentsMargins(1, 1, 1, 1)
530 Вызывает self.ui.tab_widget.addTab(scroll_bar, f'{plugin_name}')
531 Записывает в self.plugin_widgets[plugin_name] значение (plugin_group_box, scroll_bar)
536 Вызывает self.settings_search.searched_widgets.append(plugin_group_box)
540 Вызывает plugin_group_box.layout().addLayout(QtWidgets.QVBoxLayout())
542 Вызывает self.add_plugin_settings_widgets_to_layout( plugin_cls=plugin_cls, plugin_settings=plugin_settings, layout=plugin_group_box.layout())
548 Цикл — for device_name, settings, overrides in device_settings: # Each device instance will have its own collapsible group box
551   Записывает в group_box значение CollapsibleGroupBox()
552   Вызывает group_box.setTitle(device_name)
553   Вызывает group_box.setLayout(QtWidgets.QVBoxLayout())
555   Вызывает plugin_group_box.layout().addWidget(group_box)
557   Записывает в layout значение QtWidgets.QVBoxLayout()
558   Вызывает group_box.layout().addLayout(layout)
560   Вызывает self.add_plugin_settings_widgets_to_layout( plugin_cls=plugin_cls, plugin_settings=overrides, layout=layout, stylevariant='device_override', device_name=device_name, instance_settings=settings, )
570 Вызывает plugin_group_box.layout().addItem( QtWidgets.QSpacerItem(0, 0, QtWidgets.QSizePolicy.Minimum, QtWidgets.QSizePolicy.Expanding) )
```

<a id="sym-2114275"></a>

## as_widget_or_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 10 · function

```
as_widget_or_layout(row_item)
```

AST · строки 10–11

```
11 Возвращает row_item.widget() if row_item.widget() else row_item.layout()
```

<a id="sym-2114276"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 16 · function

```
__init__(self, label: QtWidgets.QWidget, field: QtWidgets.QWidget, visible: bool)
```

AST · строки 16–19

```
17 Записывает в self.label значение label
18 Записывает в self.field значение field
19 Записывает в self.visible значение visible
```

<a id="sym-2114277"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 31 · function

```
__init__(self, form: QtWidgets.QFormLayout)
```

AST · строки 31–46

```
32 Записывает в self.form значение form
37 Записывает в self.visible_rows_count значение 0
39 Обновляет self.rows операцией : list[FormLayoutRow] = с []
41 Цикл — for i in range(form.rowCount())
42   Записывает в label значение form.itemAt(i, QtWidgets.QFormLayout.LabelRole)
43   Записывает в field значение form.itemAt(i, QtWidgets.QFormLayout.FieldRole)
44   Если label and field
45     Записывает в row значение FormLayoutRow(as_widget_or_layout(label), as_widget_or_layout(field), True)
46     Вызывает self._append_to_rows(row)
```

<a id="sym-2114278"></a>

## update_rows_cache

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 48 · function

```
update_rows_cache(self)
```

AST · строки 48–71

```
49 Операция — '''
    Updates the internal row cache to include new rows added to the form.
    We expect SettingsBatchManagerToCreateUI to incrementally add rows to form layouts.
    We do not expect or support rows being removed from the form layout.
    '''
54 Цикл — for rowIdx in range(self.form.rowCount())
55   Записывает в label значение as_widget_or_layout(self.form.itemAt(rowIdx, QtWidgets.QFormLayout.LabelRole))
56   Записывает в field значение as_widget_or_layout(self.form.itemAt(rowIdx, QtWidgets.QFormLayout.FieldRole))
58   Записывает в found значение False
60   Цикл — for cached_row in self.rows
61     Если cached_row.label is label and cached_row.field is field
62       Записывает в found значение True
63       Выходит из ближайшего цикла или switch — break
66   Если not found
67     Вызывает self._append_to_rows(FormLayoutRow(label, field, True))
70 Если self.has_form_added_rows_externally()
71   Вызывает LOGGER.error("FormLayoutRowVisibility's row cache was updated but differences were still detected.")
```

<a id="sym-2114279"></a>

## has_form_added_rows_externally

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 73 · function

```
has_form_added_rows_externally(self)
```

AST · строки 73–76

```
74 Операция — ''' Since visible rows should still be in the layout, the number of visible rows 
    should match the number of rows in the form layout unless more rows were added externally'''
76 Возвращает self.form.rowCount() != self.visible_rows_count
```

<a id="sym-2114280"></a>

## _append_to_rows

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 78 · function

```
None _append_to_rows(self, row: FormLayoutRow)
```

AST · строки 78–82

```
79 Операция — ''' Appends to the internal row cache, keeping track of visible row count.'''
80 Вызывает self.rows.append(row)
81 Если row.visible
82   Обновляет self.visible_rows_count операцией += с 1
```

<a id="sym-2114281"></a>

## _replace_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 84 · function

```
None _replace_row(self, index: int, row: FormLayoutRow)
```

AST · строки 84–93

```
85 Операция — ''' Replaces an item of internal row cache, adjusting the visible row count.'''
86 Записывает в old_visible значение self.rows[index].visible
87 Записывает в self.rows[index] значение row
90 Если not old_visible and row.visible
91   Обновляет self.visible_rows_count операцией += с 1
92 Иначе, если old_visible and not row.visible
93   Обновляет self.visible_rows_count операцией -= с 1
```

<a id="sym-2114282"></a>

## row_count

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 95 · function

```
row_count(self)
```

AST · строки 95–96

```
96 Возвращает len(self.rows)
```

<a id="sym-2114283"></a>

## get_label_item

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 98 · function

```
get_label_item(self, index: int)
```

AST · строки 98–99

```
99 Возвращает self.rows[index].label
```

<a id="sym-2114284"></a>

## set_row_visible

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 101 · function

```
set_row_visible(self, index: int, visible: bool)
```

AST · строки 101–106

```
102 Записывает в row значение self.rows[index]
103 Если visible and not row.visible
104   Вызывает self._show_row(index)
105 Иначе, если not visible and row.visible
106   Вызывает self._hide_row(index)
```

<a id="sym-2114285"></a>

## _show_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 108 · function

```
_show_row(self, index: int)
```

AST · строки 108–116

```
109 Записывает в row значение self.rows[index]
110 Записывает в index_to_use значение 0 if index == 0 else self._find_index_to_insert_row(index)
111 Вызывает self.form.insertRow(index_to_use, row.label, row.field)
112 Вызывает self._replace_row(index, FormLayoutRow(row.label, row.field, True))
115 Вызывает self._set_visible_recursive(row.label, True)
116 Вызывает self._set_visible_recursive(row.field, True)
```

<a id="sym-2114286"></a>

## _hide_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 118 · function

```
_hide_row(self, index: int)
```

AST · строки 118–128

```
119 Записывает в row значение self.rows[index]
122 Цикл — for i in range(self.form.rowCount())
123   Записывает в label_item значение self.form.itemAt(i, QtWidgets.QFormLayout.LabelRole)
124   Если row.label == as_widget_or_layout(label_item)
125     Вызывает self._take_row(i)
126     Вызывает self._replace_row(index, FormLayoutRow(row.label, row.field, False))
128     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2114287"></a>

## _take_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 130 · function

```
_take_row(self, index: int)
```

AST · строки 130–145

```
131 Записывает в label_item значение self.form.itemAt(index, QtWidgets.QFormLayout.LabelRole)
132 Записывает в field_item значение self.form.itemAt(index, QtWidgets.QFormLayout.FieldRole)
135 Вызывает self._set_visible_recursive(as_widget_or_layout(label_item), False)
136 Вызывает self._set_visible_recursive(as_widget_or_layout(field_item), False)
139 Вызывает self.form.removeItem(label_item)
140 Вызывает self.form.removeItem(field_item)
141 Вызывает self.form.removeRow(index)
144 Вызывает self.form.invalidate()
145 Вызывает self.form.update()
```

<a id="sym-2114288"></a>

## _find_index_to_insert_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 147 · function

```
_find_index_to_insert_row(self, index: int)
```

AST · строки 147–154

```
148 Записывает в row значение self.rows[index - 1]
149 Цикл — for actual_form_index in range(self.form.rowCount())
150   Записывает в actual_item значение self.form.itemAt(actual_form_index, QtWidgets.QFormLayout.LabelRole)
151   Если as_widget_or_layout(actual_item) is row.label
152     Возвращает actual_form_index + 1
154 Возвращает 0
```

<a id="sym-2114289"></a>

## _set_visible_recursive

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 156 · function

```
_set_visible_recursive(self, element, visible: bool)
```

AST · строки 156–166

```
157 Если isinstance(element, QtWidgets.QWidget)
158   Вызывает element.setVisible(visible)
159   Завершает вызов без значения
161 Цикл — for i in range(element.count())
162   Записывает в child_item значение element.itemAt(i)
163   Если child_item.widget()
164     Вызывает child_item.widget().setVisible(visible)
165   Иначе, если child_item.layout()
166     Вызывает self._set_visible_recursive(child_item.layout(), visible)
```

<a id="sym-2114290"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 170 · function

```
__init__(self, searched_widgets: List[QtWidgets.QWidget])
```

AST · строки 170–174

```
171 Записывает в self.searched_widgets значение searched_widgets
173 Обновляет form_layout_handlers операцией : Dict[QtWidgets.QFormLayout, FormLayoutRowVisibility] = с {}
174 Записывает в self.form_layout_handlers значение form_layout_handlers
```

<a id="sym-2114291"></a>

## search

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 176 · function

```
search(self, search_string: str)
```

AST · строки 176–179

```
177 Записывает в search_term_list значение search_string.split()
178 Цикл — for widget in self.searched_widgets
179   Вызывает self._update_widget_visibility(widget, search_term_list)
```

<a id="sym-2114292"></a>

## _update_widget_visibility

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 181 · function

```
_update_widget_visibility(self, widget: QtWidgets.QWidget, search_term_list)
```

AST · строки 181–210

```
184 Если isinstance(widget, QtWidgets.QLabel)
185   Записывает в matches_search значение self._is_search_match(widget.text(), search_term_list)
186   Вызывает widget.setVisible(matches_search)
187   Возвращает matches_search
189 Если widget.layout()
190   Записывает в is_group_box значение isinstance(widget, QtWidgets.QGroupBox)
191   Записывает в is_match_on_group_box значение is_group_box and self._is_search_match(widget.title(), search_term_list)
194   Если is_match_on_group_box
195     Записывает в search_term_list значение []
198   Записывает в is_any_child_visible значение self._update_layout_visibility(widget.layout(), search_term_list)
201   Записывает в widget_visibility значение is_match_on_group_box or is_any_child_visible
202   Вызывает widget.setVisible(widget_visibility)
205   Если widget_visibility and isinstance(widget, CollapsibleGroupBox)
206     Вызывает widget.set_expanded(True)
208   Возвращает widget_visibility
210 Возвращает False
```

<a id="sym-2114293"></a>

## _update_layout_visibility

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 212 · function

```
_update_layout_visibility(self, layout: QtWidgets.QLayout, search_term_list)
```

AST · строки 212–237

```
214 Записывает в is_match_on_any_child значение False
218 Если isinstance(layout, QtWidgets.QFormLayout)
219   Возвращает self._handle_form_layout(layout, search_term_list)
222 Если isinstance(layout, QtWidgets.QHBoxLayout) and layout.count() == 2
223   Записывает в first значение layout.itemAt(0)
224   Записывает в first_item_is_label значение first and first.widget() and isinstance(first.widget(), QtWidgets.QLabel)
225   Если first_item_is_label
226     Записывает в is_match_on_any_child значение self._update_widget_visibility(first.widget(), search_term_list)
227     Возвращает is_match_on_any_child
230 Цикл — for idx in range(layout.count())
231   Записывает в layout_item значение layout.itemAt(idx)
232   Если layout_item.widget()
233     Обновляет is_match_on_any_child операцией |= с self._update_widget_visibility(layout_item.widget(), search_term_list)
234   Если layout_item.layout()
235     Обновляет is_match_on_any_child операцией |= с self._update_layout_visibility(layout_item.layout(), search_term_list)
237 Возвращает is_match_on_any_child
```

<a id="sym-2114294"></a>

## _handle_form_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 239 · function

```
_handle_form_layout(self, layout: QtWidgets.QFormLayout, search_term_list)
```

AST · строки 239–270

```
240 Операция — '''
    Handles the visibility of rows in a QFormLayout based on a list of search terms.

    This method iterates through each row in the provided QFormLayout, checking if the label
    in each row matches any of the provided search terms. If a match is found, the corresponding
    row is made visible; otherwise, it is hidden. The method returns a boolean indicating whether
    any rows matched the search criteria.

    Args:
        layout (QtWidgets.QFormLayout): The form layout whose rows are to be checked and updated.
        search_term_list (List[str]): A list of search terms used to determine visibility.

    Returns:
        bool: True if any row in the layout matches the search terms, False otherwise.
    '''
256 Записывает в is_match_on_any_child значение False
257 Записывает в form_handler значение self.form_layout_handlers.setdefault(layout, FormLayoutRowVisibility(layout))
260 Если form_handler.has_form_added_rows_externally()
261   Вызывает form_handler.update_rows_cache()
263 Цикл — for idx in range(form_handler.row_count())
264   Записывает в label значение form_handler.get_label_item(idx)
265   Если isinstance(label, QtWidgets.QWidget)
266     Записывает в is_match значение self._update_widget_visibility(label, search_term_list)
267     Обновляет is_match_on_any_child операцией |= с is_match
268     Вызывает form_handler.set_row_visible(idx, is_match)
270 Возвращает is_match_on_any_child
```

<a id="sym-2114295"></a>

## _is_search_match

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/settings_search.py, строка 273 · function

```
_is_search_match(text: str, search_term_list: List[str])
```

AST · строки 273–292

```
274 Операция — '''
    Determines whether the given text matches all search terms in the search term list.

    This method checks if each search term in the provided list appears within the
    given text. Both the text and the search terms are compared in a case-insensitive
    manner. The method returns True only if all search terms are found in the text,
    or search_term_list is empty.

    Args:
        text (str): The text to search within.
        search_term_list (List[str]): A list of search terms to match against the text.

    Returns:
        bool: True if all search terms are found in text or if search_term_list is empty.
    '''
289 Цикл — for search_term in search_term_list
290   Если not search_term.lower() in text.lower()
291     Возвращает False
292 Возвращает True
```

<a id="sym-2114296"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 25 · function

```
__init__(self)
```

AST · строки 25–34

```
26 Записывает в self.server_thread значение None
27 Записывает в self.server значение None
29 Записывает в self.dispatcher значение pythonosc.dispatcher.Dispatcher()
30 Вызывает self.dispatcher.set_default_handler(self._default_callback, True)
33 Записывает в self.internal_client значение None
34 Записывает в self.server_port значение None
```

<a id="sym-2114297"></a>

## address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 36 · function

```
address(self)
```

AST · строки 36–40

```
37 Если not self.server
38   Возвращает None
40 Возвращает self.server.server_address
```

<a id="sym-2114298"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 42 · function

```
launch(self, address, port)
```

AST · строки 42–67

```
44 Защищённый блок — try
45   Записывает в self.server значение pythonosc.osc_server.ThreadingOSCUDPServer( (address, port), self.dispatcher)
47   Обработчик исключения — except OSError as e
48     Если e.errno == 10048
49       Вызывает LOGGER.error( 'OSC Server: Another OSC server is currently using ' f'{address}:{port}. Please kill and relaunch')
52     Иначе, если e.errno == 10049
53       Вызывает LOGGER.error(f"OSC Server: Couldn't bind {address}:{port}. " 'Please check address and relaunch')
56     Записывает в self.server значение None
57     Возвращает False
60 Записывает в self.server_port значение port
62 Вызывает LOGGER.success( f'OSC Server: Receiving on {self.server.server_address}')
64 Записывает в self.server_thread значение threading.Thread(target=self.server.serve_forever)
65 Вызывает self.server_thread.start()
67 Возвращает True
```

<a id="sym-2114299"></a>

## close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 69 · function

```
close(self)
```

AST · строки 69–76

```
70 Если not self.server
71   Завершает вызов без значения
73 Вызывает LOGGER.info('OSC Server: Shutting down')
74 Вызывает self.server.shutdown()
75 Вызывает self.server.server_close()
76 Вызывает self.server_thread.join()
```

<a id="sym-2114300"></a>

## is_running

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 78 · function

```
is_running(self)
```

AST · строки 78–81

```
79 Если not self.server_thread
80   Возвращает False
81 Возвращает self.server_thread.is_alive()
```

<a id="sym-2114301"></a>

## dispatcher_map

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 83 · function

```
dispatcher_map(self, command, method)
```

AST · строки 83–84

```
84 Вызывает self.dispatcher.map(command, method, needs_reply_address=True)
```

<a id="sym-2114302"></a>

## _default_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 86 · function

```
_default_callback(self, client_address, command, *args)
```

AST · строки 86–87

```
87 Вызывает LOGGER.warning(f'Received unhandled OSC message: {command} {args}.')
```

<a id="sym-2114303"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 100 · function

```
__init__(self, args: Union[str, list[str]])
```

AST · строки 100–109

```
101 Если sys.platform.startswith('win')
103   Если isinstance(args, str)
104     Записывает в args значение self.WIN_SLASH_RE.sub(R'\\\\', args)
105   Иначе
106     Цикл — for arg in args
107       Записывает в arg значение self.WIN_SLASH_RE.sub(R'\\\\', arg)
109 Записывает в self.tokens значение self._extract(args)
```

<a id="sym-2114304"></a>

## get_value_for_switch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 111 · function

```
Optional[str] get_value_for_switch(self, switch: str)
```

AST · строки 111–117

```
112 Записывает в switch_re значение re.compile(f'-{switch}=(.*)', re.IGNORECASE)
113 Цикл — for token in self.tokens
114   Если match := switch_re.search(token)
115     Возвращает match.group(1)
117 Возвращает None
```

<a id="sym-2114305"></a>

## _extract

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 119 · function

```
_extract(self, args: Union[str, list[str]])
```

AST · строки 119–129

```
120 Обновляет tokens операцией : list[str] = с []
122 Если isinstance(args, str)
123   Записывает в lex значение self._shlex(args)
124   Записывает в tokens значение list(lex)
125 Иначе
126   Цикл — for arg in args
127     Вызывает tokens.extend(list(self._shlex(arg)))
129 Возвращает tokens
```

<a id="sym-2114306"></a>

## _shlex

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 131 · function

```
shlex.shlex _shlex(self, instream)
```

AST · строки 131–136

```
132 Записывает в lex значение shlex.shlex(instream=instream, posix=True)
133 Записывает в lex.whitespace_split значение True
134 Если sys.platform.startswith('win')
135   Записывает в lex.quotes значение '"'
136 Возвращает lex
```

<a id="sym-2114307"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 140 · function

```
__init__(self)
```

AST · строки 140–146

```
141 Записывает в self.lock значение threading.Lock()
142 Обновляет self._process операцией : Optional[subprocess.Popen] = с None
145 Записывает в self.concert_ignore_cl значение False
146 Вызывает self.clear_process_info()
```

<a id="sym-2114308"></a>

## exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 148 · function

```
exe_path(self)
```

AST · строки 148–149

```
149 Возвращает CONFIG.multiuser_server_path()
```

<a id="sym-2114309"></a>

## exe_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 151 · function

```
exe_name(self)
```

AST · строки 151–152

```
152 Возвращает os.path.split(self.exe_path())[1]
```

<a id="sym-2114310"></a>

## get_mu_server_multicast_arg

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 154 · function

```
get_mu_server_multicast_arg(self)
```

AST · строки 154–158

```
155 Записывает в multicast значение CONFIG.MUSERVER_MULTICAST_ENDPOINT.get_value().strip()
156 Если multicast
157   Возвращает f'-UDPMESSAGING_TRANSPORT_MULTICAST="{multicast}"'
158 Возвращает ''
```

<a id="sym-2114311"></a>

## get_mu_server_endpoint_arg

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 160 · function

```
get_mu_server_endpoint_arg(self)
```

AST · строки 160–164

```
161 Записывает в endpoint значение self.configured_endpoint()
162 Если endpoint
163   Возвращает f'-UDPMESSAGING_TRANSPORT_UNICAST="{endpoint}"'
164 Возвращает ''
```

<a id="sym-2114312"></a>

## process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 167 · function

```
process(self)
```

AST · строки 167–171

```
168 Если self._process and (self._process.poll() is None)
169   Возвращает self._process
170 Иначе
171   Возвращает self.poll_process()
```

<a id="sym-2114313"></a>

## poll_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 173 · function

```
poll_process(self)
```

AST · строки 173–176

```
176 Возвращает sb_utils.PollProcess(self.exe_name())
```

<a id="sym-2114314"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 178 · function

```
launch(self, args: Optional[list[str]] = None)
```

AST · строки 178–240

```
179 Если args is None
180   Записывает в args значение []
182 В контексте — with self.lock
183   Если self.is_running()
184     Возвращает False
186   Если not os.path.exists(self.exe_path())
187     Вызывает LOGGER.error('Could not find multi-user server at ' f'{self.exe_path()}. Has it been built?')
189     Завершает вызов без значения
191   Записывает в creationflags значение 0
193   Если sys.platform.startswith('win')
194     Вызывает args.insert(0, f'"{self.exe_path()}"')
195     Если not CONFIG.MUSERVER_SLATE_MODE.get_value()
196       Записывает в creationflags значение subprocess.CREATE_NEW_CONSOLE
197   Иначе
198     Вызывает args.insert(0, f'{self.exe_path()}')
200   Вызывает args.extend([ f'-CONCERTSERVER="{self.configured_server_name()}"', f'{CONFIG.MUSERVER_COMMAND_LINE_ARGUMENTS.get_value()}', f'-UDPMESSAGING_SHARE_KNOWN_NODES=1', f'{self.get_mu_server_endpoint_arg()}', f'{self.get_mu_server_multicast_arg()}'])
207   Если self.concert_ignore_cl
208     Вызывает args.append('-ConcertIgnore')
210   Записывает в working_dir значение CONFIG.MUSERVER_WORKING_DIR.get_value()
211   Если working_dir
212     Вызывает args.append(f'-ConcertWorkingDir="{working_dir}"')
214   Записывает в archive_dir значение CONFIG.MUSERVER_ARCHIVE_DIR.get_value()
215   Если archive_dir
216     Вызывает args.append(f'-ConcertSavedDir="{archive_dir}"')
218   Если CONFIG.MUSERVER_CLEAN_HISTORY.get_value()
219     Вызывает args.append('-ConcertClean')
221   Если CONFIG.MUSERVER_FILESHARING_ENABLED.get_value() and CONFIG.MUSERVER_FILESHARING_SRV.get_value()
222     Вызывает args.append('-CONCERTFILESHARINGENABLED=1')
223     Записывает в filesharing значение CONFIG.MUSERVER_FILESHARING_SRV.get_value()
224     Вызывает args.append(f'-CONCERTFILESHAREPATH={filesharing}')
226   Записывает в args значение list(filter(None, args))
228   Записывает в launch_cmd_full значение ' '.join(args)
229   Если sys.platform.startswith('win')
235     Записывает в args значение launch_cmd_full
237   Вызывает LOGGER.info(f'Launching Multi-user Server: {launch_cmd_full}')
239   Записывает в self._process значение subprocess.Popen(args, creationflags=creationflags)
240   Возвращает True
```

<a id="sym-2114315"></a>

## extract_process_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 242 · function

```
extract_process_info(self)
```

AST · строки 242–256

```
243 Записывает в pid значение self.process.pid
244 Записывает в args значение self.process.args
246 Если (not args) or (pid == self._running_pid)
247   Завершает вызов без значения
249 Вызывает self.clear_process_info()
250 Записывает в self._running_pid значение pid
252 Записывает в extractor значение CommandLineExtractor(args)
253 Записывает в self._running_endpoint значение extractor.get_value_for_switch( 'UDPMESSAGING_TRANSPORT_UNICAST') or ''
255 Записывает в self._running_name значение extractor.get_value_for_switch( 'CONCERTSERVER') or ''
```

<a id="sym-2114316"></a>

## running_server_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 258 · function

```
running_server_name(self)
```

AST · строки 258–259

```
259 Возвращает self._running_name
```

<a id="sym-2114317"></a>

## running_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 261 · function

```
running_endpoint(self)
```

AST · строки 261–262

```
262 Возвращает self._running_endpoint
```

<a id="sym-2114318"></a>

## configured_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 264 · function

```
configured_endpoint(self)
```

AST · строки 264–270

```
265 Записывает в endpoint_setting значение CONFIG.MUSERVER_ENDPOINT.get_value().strip()
266 Записывает в endpoint значение ""
267 Если endpoint_setting
268   Записывает в addr_setting значение SETTINGS.ADDRESS.get_value().strip()
269   Записывает в endpoint значение sb_utils.expand_endpoint(endpoint_setting, addr_setting)
270 Возвращает endpoint
```

<a id="sym-2114319"></a>

## configured_server_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 272 · function

```
configured_server_name(self)
```

AST · строки 272–285

```
273 Записывает в endpoint значение self.configured_endpoint()
274 Если not endpoint
275   Вызывает LOGGER.warning(f'No configured endpoint for Multi-user server is defined. This can result in name collisions.')
276   Записывает в endpoint значение '127.0.0.1:9030'
278 Записывает в digest значение hashlib.md5(endpoint.encode('utf-8')).digest()
282 Записывает в encoded значение base64.b64encode(digest).decode('utf-8').strip('==')[:12]
284 Записывает в configured_server_name значение CONFIG.MUSERVER_SERVER_NAME.get_value()
285 Возвращает f'{configured_server_name}_{encoded}'
```

<a id="sym-2114320"></a>

## clear_process_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 287 · function

```
clear_process_info(self)
```

AST · строки 287–290

```
288 Записывает в self._running_endpoint значение ""
289 Записывает в self._running_name значение ""
290 Записывает в self._running_pid значение None
```

<a id="sym-2114321"></a>

## is_running

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 292 · function

```
is_running(self)
```

AST · строки 292–298

```
293 Если self.process.poll() is None
294   Вызывает self.extract_process_info()
295   Возвращает True
297 Вызывает self.clear_process_info()
298 Возвращает False
```

<a id="sym-2114322"></a>

## kill

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 300 · function

```
kill(self)
```

AST · строки 300–301

```
301 Вызывает self.process.kill()
```

<a id="sym-2114323"></a>

## get_multi_user_server_instance

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 307 · function

```
get_multi_user_server_instance()
```

AST · строки 307–311

```
308 Операция — global MultiUserServerInstance
309 Если not MultiUserServerInstance
310   Записывает в MultiUserServerInstance значение MultiUserApplication()
311 Возвращает MultiUserServerInstance
```

<a id="sym-2114324"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 342 · function

```
__init__(self)
```

AST · строки 342–361

```
343 Записывает в self.address значение ''
344 Записывает в self.port значение 0
345 Обновляет self.incoming_logs_path операцией : Optional[pathlib.Path] = с None
346 Записывает в self.config_file значение tempfile.NamedTemporaryFile( prefix='sb_rsync', suffix='.conf', mode='wt')
348 Записывает в self.log_file значение tempfile.NamedTemporaryFile( prefix='sb_rsync', suffix='.log', mode='rt')
350 Обновляет self.process операцией : Optional[subprocess.Popen] = с None
351 Обновляет self.allowed_clients операцией : dict[object, RsyncServer.Client] = с {}
353 Записывает в self._shutdown_event значение threading.Event()
354 Обновляет self._monitor_thread операцией : Optional[threading.Thread] = с None
355 Записывает в self._monitor_recoveries значение 0
357 Записывает в self._cleanup_helper значение None
358 Защищённый блок — try
359   Записывает в self._cleanup_helper значение sb_ctypes.CloseSubprocessOnExitHelper()
360   Обработчик исключения — except Exception as exc
361     Вызывает LOGGER.warning('RsyncServer: Error creating cleanup helper')
```

<a id="sym-2114325"></a>

## is_running

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 363 · function

```
bool is_running(self)
```

AST · строки 363–364

```
364 Возвращает (self.process is not None) and (self.process.poll() is None)
```

<a id="sym-2114326"></a>

## register_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 366 · function

```
register_client(self, client: object, name: str, address: str)
```

AST · строки 366–372

```
367 Если client in self.allowed_clients
368   Выбрасывает исключение — raise RuntimeError('Duplicate client key')
371 Записывает в self.allowed_clients[client] значение RsyncServer.Client(name, address)
372 Вызывает self.update_config()
```

<a id="sym-2114327"></a>

## unregister_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 374 · function

```
unregister_client(self, client: object)
```

AST · строки 374–379

```
375 Если client not in self.allowed_clients
376   Выбрасывает исключение — raise RuntimeError('Unknown client key')
378 Операция — del self.allowed_clients[client]
379 Вызывает self.update_config()
```

<a id="sym-2114328"></a>

## set_incoming_logs_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 381 · function

```
set_incoming_logs_path(self, path: pathlib.Path)
```

AST · строки 381–387

```
382 Если path and path.is_dir() and path.is_absolute()
383   Записывает в self.incoming_logs_path значение path
384 Иначе
385   Выбрасывает исключение — raise RuntimeError('Must be absolute path to directory')
387 Вызывает self.update_config()
```

<a id="sym-2114329"></a>

## make_cygdrive_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 389 · function

```
make_cygdrive_path(self, native_path: pathlib.Path)
```

AST · строки 389–397

```
390 Операция — r''' Given "C:\foo\bar.txt", return "/cygdrive/C/foo/bar.txt" '''
391 Если native_path.drive.endswith(':')
392   Возвращает pathlib.PurePosixPath( '/cygdrive/', native_path.drive.rstrip(':'), native_path.relative_to(native_path.anchor))
396 Иначе
397   Возвращает pathlib.PurePosixPath(native_path.as_posix())
```

<a id="sym-2114330"></a>

## update_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 399 · function

```
update_config(self)
```

AST · строки 399–427

```
400 Операция — '''
    Rewrite the rsyncd conf file. (The running server will re-read the file
    upon every incoming connection, so there's no need to relaunch.) '''
404 Если self.incoming_logs_path is not None
405   Записывает в incoming_logs_path_str значение str( self.make_cygdrive_path(self.incoming_logs_path))
407 Иначе
409   Записывает в incoming_logs_path_str значение ''
411 Записывает в allowed_addrs значение { client.address for client in self.allowed_clients.values()}
414 Вызывает allowed_addrs.add(self.address)
415 Вызывает allowed_addrs.add(SETTINGS.ADDRESS.get_value())
416 Вызывает allowed_addrs.discard('0.0.0.0')
418 Записывает в config значение self.CONFIG_TEMPLATE.format( allowed_addrs=', '.join(allowed_addrs), incoming_logs_module=self.INCOMING_LOGS_MODULE, incoming_logs_path=incoming_logs_path_str, )
424 Вызывает self.config_file.seek(0)
425 Вызывает self.config_file.write(config)
426 Вызывает self.config_file.truncate()
427 Вызывает self.config_file.flush()
```

<a id="sym-2114331"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 429 · function

```
bool launch( self, *, address: str = '0.0.0.0', port: int = DEFAULT_PORT )
```

AST · строки 429–476

```
432 Если self.is_running()
433   Вызывает LOGGER.warning('RsyncServer.launch: server already running')
434   Возвращает False
436 Записывает в self.address значение address
437 Записывает в self.port значение port
438 Вызывает self.update_config()
440 Если sys.platform.startswith('win')
441   Записывает в rsync_path значение os.path.normpath(os.path.join( CONFIG.ENGINE_DIR.get_value(), 'Extras', 'ThirdPartyNotUE', 'SwitchboardThirdParty', 'cwrsync', 'bin', 'rsync.exe'))
444 Иначе
445   Записывает в rsync_path значение 'rsync'
447 Записывает в args значение [rsync_path, '--daemon', '--no-detach', f'--address={address}', f'--port={port}', f'--config={self.config_file.name}', f'--log-file={self.log_file.name}']
451 Вызывает LOGGER.debug(f'RsyncServer.launch: {" ".join(args)}')
453 Защищённый блок — try
454   Записывает в self.process значение subprocess.Popen( args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo())
460   Обработчик исключения — except Exception as exc
461     Вызывает LOGGER.error('RsyncServer.launch: ' f'Failed with exception: {exc}', exc_info=exc)
463     Возвращает False
465 Защищённый блок — try
466   Если self._cleanup_helper
467     Вызывает self._cleanup_helper.add_process(self.process.pid)
468   Обработчик исключения — except Exception as exc
469     Вызывает LOGGER.warning('RsyncServer.launch: Error registering process for cleanup', exc_info=exc)
471 Вызывает self._shutdown_event.clear()
472 Записывает в self._monitor_thread значение threading.Thread( target=self._monitor)
474 Вызывает self._monitor_thread.start()
476 Возвращает True
```

<a id="sym-2114332"></a>

## shutdown

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 478 · function

```
shutdown(self)
```

AST · строки 478–485

```
479 Если self.process is None or self._monitor_thread is None
480   Вызывает LOGGER.warning('RsyncServer.shutdown: server not running')
481   Завершает вызов без значения
483 Вызывает LOGGER.debug('RsyncServer.shutdown: requesting shutdown')
484 Вызывает self._shutdown_event.set()
485 Вызывает self._monitor_thread.join(timeout=3)
```

<a id="sym-2114333"></a>

## _monitor

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 487 · function

```
_monitor(self)
```

AST · строки 487–562

```
488 Операция — assert self.process
489 Записывает в POLL_INTERVAL значение 0.1
491 Вложенное определение — def handle_outputs(stdout: Optional[str], stderr: Optional[str]):
503 Записывает в shutdown_requested значение False
504 Записывает в keep_polling значение True
505 Цикл с условием — while keep_polling
506   Если self._shutdown_event.is_set()
507     Записывает в shutdown_requested значение True
508     Записывает в keep_polling значение False
511     Вызывает self.process.terminate()
513     Защищённый блок — try
514       Записывает в GRACEFUL_EXIT_TIMEOUT значение 2.0
515       Вызывает self.process.wait(GRACEFUL_EXIT_TIMEOUT)
516       Обработчик исключения — except subprocess.TimeoutExpired
517         Операция — pass
519   Если self.process.poll()
520     Записывает в keep_polling значение False
522   Обновляет out операцией : Optional[str] = с None
523   Обновляет err операцией : Optional[str] = с None
524   Защищённый блок — try
525     Записывает в out, err значение self.process.communicate(timeout=POLL_INTERVAL)
526     Обработчик исключения — except subprocess.TimeoutExpired
527       Операция — pass
529   Вызывает handle_outputs(out, err)
531 Если shutdown_requested
532   Если self.process.poll() is None
533     Вызывает LOGGER.warning('RsyncServer.monitor: issuing kill')
534     Вызывает self.process.kill()
536   Записывает в self.process значение None
539   Завершает вызов без значения
541 Вызывает LOGGER.error('RsyncServer.monitor: rsync quit unexpectedly ' f'with code {self.process.returncode}')
545 Если self._monitor_recoveries < self.MAX_MONITOR_RECOVERIES
546   Вызывает LOGGER.info('RsyncServer.monitor: restarting...')
548   Если self.process.returncode == RsyncServer.SOCKET_ERROR_EXIT_CODE
552     Обновляет self.port операцией += с 1
554     Вызывает LOGGER.warning( f'RsyncServer.monitor: incrementing port to {self.port}')
557   Обновляет self._monitor_recoveries операцией += с 1
558   Записывает в self.process значение None
559   Вызывает self.launch(address=self.address, port=self.port)
560 Иначе
561   Вызывает LOGGER.error('RsyncServer.monitor: max recoveries exceeded ' f'({self.MAX_MONITOR_RECOVERIES})')
```

<a id="sym-2114334"></a>

## _monitor::handle_outputs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_application.py, строка 491 · function

```
_monitor::handle_outputs(stdout: Optional[str], stderr: Optional[str])
```

AST · строки 491–501

```
492 Цикл — for line in self.log_file.readlines()
493   Вызывает LOGGER.info(f'RsyncServer.monitor: [log] {line.rstrip()}')
495 Если stdout
496   Цикл — for line in stdout.splitlines()
497     Вызывает LOGGER.info(f'RsyncServer.monitor: [stdout] {line}')
499 Если stderr
500   Цикл — for line in stderr.splitlines()
501     Вызывает LOGGER.error(f'RsyncServer.monitor: [stderr] {line}')
```

<a id="sym-2114335"></a>

## falsey_errcheck

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_ctypes.py, строка 16 · function

```
falsey_errcheck(result, func, args)
```

AST · строки 16–21

```
17 Если not result
18   Записывает в last_err значение ctypes.get_last_error()
19   Выбрасывает исключение — raise ctypes.WinError(last_err)
21 Возвращает args
```

<a id="sym-2114336"></a>

## Cred_errcheck

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_ctypes.py, строка 109 · function

```
Cred_errcheck(result, func, args)
```

AST · строки 109–117

```
110 Если not result
111   Записывает в last_err значение ctypes.get_last_error()
112   Если last_err == ERROR_NOT_FOUND
113     Выбрасывает исключение — raise KeyError()
114   Иначе
115     Выбрасывает исключение — raise ctypes.WinError(last_err)
117 Возвращает args
```

<a id="sym-2114337"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_ctypes.py, строка 230 · function

```
__init__(self)
```

AST · строки 230–251

```
231 Если sys.platform.startswith('win')
233   Записывает в self._job_object значение CreateJobObjectW(None, None)
235   Записывает в ext_limit_info значение JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
236   Вызывает QueryInformationJobObject( self._job_object, JobObjectExtendedLimitInformation, ctypes.byref(ext_limit_info), ctypes.sizeof(ext_limit_info), None, )
244   Обновляет ext_limit_info.BasicLimitInformation.LimitFlags операцией |= с JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
246   Вызывает SetInformationJobObject( self._job_object, JobObjectExtendedLimitInformation, ctypes.byref(ext_limit_info), ctypes.sizeof(ext_limit_info), )
```

<a id="sym-2114338"></a>

## add_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_ctypes.py, строка 253 · function

```
add_process(self, pid)
```

AST · строки 253–269

```
254 Операция — ''' Bind the process with the specified PID to terminate when this process does. '''
256 Если sys.platform.startswith('win')
258   Записывает в desired_access значение ctypes.wintypes.DWORD(PROCESS_TERMINATE | PROCESS_SET_QUOTA)
259   Записывает в inherit_handle значение ctypes.wintypes.BOOL(False)
260   Записывает в process_id значение ctypes.wintypes.DWORD(pid)
261   Записывает в process_handle значение kernel32.OpenProcess(desired_access, inherit_handle, process_id)
263   Если not process_handle
264     Выбрасывает исключение — raise ctypes.WinError(ctypes.get_last_error())
267   Вызывает kernel32.AssignProcessToJobObject(self._job_object, process_handle)
269   Вызывает kernel32.CloseHandle(process_handle)
```

<a id="sym-2114339"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 60 · function

```
__init__(self, trace_settings, parent=None)
```

AST · строки 60–79

```
61 Вызывает super().__init__(parent=parent, f=QtCore.Qt.WindowCloseButtonHint)
63 Вызывает self.setWindowTitle("Trace Settings")
65 Записывает в self.arguments_field значение QtWidgets.QLineEdit(self)
66 Вызывает self.arguments_field.setText(trace_settings)
68 Записывает в self.form_layout значение QtWidgets.QFormLayout()
69 Вызывает self.form_layout.addRow("Arguments", self.arguments_field)
71 Записывает в layout значение QtWidgets.QVBoxLayout()
72 Вызывает layout.insertLayout(0, self.form_layout)
74 Записывает в button_box значение QtWidgets.QDialogButtonBox(QtWidgets.QDialogButtonBox.Ok | QtWidgets.QDialogButtonBox.Cancel)
75 Вызывает button_box.accepted.connect(lambda: self.accept())
76 Вызывает button_box.rejected.connect(lambda: self.reject())
77 Вызывает layout.addWidget(button_box)
79 Вызывает self.setLayout(layout)
```

<a id="sym-2114340"></a>

## trace_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 81 · function

```
trace_settings(self)
```

AST · строки 81–85

```
82 Операция — """
    Return the current trace settings.
    """
85 Возвращает self.arguments_field.text()
```

<a id="sym-2114341"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 94 · function

```
__init__(self, name, parent=None)
```

AST · строки 94–96

```
95 Вызывает super().__init__(parent)
96 Записывает в self.name значение name
```

<a id="sym-2114342"></a>

## _update_enable_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 98 · function

```
_update_enable_state(self)
```

AST · строки 98–102

```
99 Операция — """
    The button assigned for the settings UI should be "checked" when the user has traces enabled.
    """
102 Вызывает self._button.setChecked(self.enable_insights_menu().isChecked())
```

<a id="sym-2114343"></a>

## set_insight_trace_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 104 · function

```
set_insight_trace_state(self, is_checked)
```

AST · строки 104–111

```
105 Операция — """
    External setter for the current tracing state.  This is applied by the device one loading the setting from the global
    configuration.
    """
109 Если is_checked is not self.enable_insights_menu().isChecked()
110   Вызывает self.enable_insights_menu().setChecked(is_checked)
111   Вызывает self._update_enable_state()
```

<a id="sym-2114344"></a>

## set_insight_tracing_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 113 · function

```
set_insight_tracing_args(self, value)
```

AST · строки 113–120

```
114 Операция — """
    External setter for tracing arguments. This is applied by the device one loading the setting from the global
    configuration.
    """
118 Если value != self.insight_trace_args
119   Записывает в self.insight_trace_args значение value
120   Вызывает self._update_enable_state()
```

<a id="sym-2114345"></a>

## enable_insights_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 122 · function

```
enable_insights_menu(self)
```

AST · строки 122–123

```
123 Возвращает self._tracing_action
```

<a id="sym-2114346"></a>

## trace_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 125 · function

```
trace_settings(self)
```

AST · строки 125–126

```
126 Возвращает (self.enable_insights_menu().isChecked(), self.insight_trace_args)
```

<a id="sym-2114347"></a>

## _set_tracing

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 128 · function

```
_set_tracing(self, is_checked)
```

AST · строки 128–130

```
129 Вызывает self.signal_device_widget_tracing.emit(self)
130 Вызывает self._update_enable_state()
```

<a id="sym-2114348"></a>

## _set_trace_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 132 · function

```
_set_trace_settings(self, is_checked)
```

AST · строки 132–138

```
133 Вызывает self._tracing_settings.setChecked(False)
134 Записывает в settings значение TraceSettings(self.insight_trace_args)
135 Вызывает settings.exec()
136 Записывает в self.insight_trace_args значение settings.trace_settings()
137 Вызывает self.signal_device_widget_tracing.emit(self)
138 Вызывает self._update_enable_state()
```

<a id="sym-2114349"></a>

## _generate_trace_menu_item

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 140 · function

```
_generate_trace_menu_item(self, menu)
```

AST · строки 140–146

```
141 Записывает в action_item значение QtGui.QAction("Enable Unreal Insights Tracing", menu, checked=DeviceAdditionalSettingsUI.enable_insight_trace, checkable=True)
143 Вызывает action_item.setChecked(DeviceAdditionalSettingsUI.enable_insight_trace)
144 Вызывает action_item.triggered.connect(self._set_tracing)
145 Записывает в self._tracing_action значение action_item
146 Возвращает action_item
```

<a id="sym-2114350"></a>

## _generate_trace_settings_item

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 148 · function

```
_generate_trace_settings_item(self, menu)
```

AST · строки 148–154

```
149 Записывает в action_item значение QtGui.QAction("Unreal Insights Trace Settings...", menu, checked=DeviceAdditionalSettingsUI.enable_insight_trace, checkable=True)
151 Вызывает action_item.setChecked(DeviceAdditionalSettingsUI.enable_insight_trace)
152 Вызывает action_item.triggered.connect(self._set_trace_settings)
153 Записывает в self._tracing_settings значение action_item
154 Возвращает action_item
```

<a id="sym-2114351"></a>

## _generate_settings_menu_items

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 156 · function

```
_generate_settings_menu_items(self, menu)
```

AST · строки 156–158

```
157 Вызывает self.settings_menu.addAction(self._generate_trace_menu_item(menu))
158 Вызывает self.settings_menu.addAction(self._generate_trace_settings_item(menu))
```

<a id="sym-2114352"></a>

## get_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 160 · function

```
get_button(self)
```

AST · строки 160–161

```
161 Возвращает self._button
```

<a id="sym-2114353"></a>

## assign_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 163 · function

```
assign_button(self, button, parent)
```

AST · строки 163–169

```
164 Записывает в self._button значение button
165 Записывает в self.settings_menu значение QtWidgets.QMenu(parent)
166 Вызывает self._generate_settings_menu_items(self.settings_menu)
167 Вызывает self._button.setMenu(self.settings_menu)
168 Вызывает self._button.setStyleSheet("QPushButton::menu-indicator{image:none;}")
169 Вызывает self._button.setDisabled(False)
```

<a id="sym-2114354"></a>

## make_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 171 · function

```
make_button(self, parent)
```

AST · строки 171–182

```
172 Операция — """
    Make a new device setting push button.
    """
175 Записывает в button значение sb_widgets.ControlQPushButton.create( icon_size=QtCore.QSize(21, 21), tool_tip='Change device settings', hover_focus=False, name='settings')
181 Вызывает self.assign_button(button, parent)
182 Возвращает button
```

<a id="sym-2114355"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 191 · function

```
__init__(self)
```

AST · строки 191–194

```
192 Обновляет self.pid операцией : Optional[int] = с None
193 Обновляет self.endpoint операцией : Optional[str] = с None
194 Обновляет self.name операцией : Optional[str] = с None
```

<a id="sym-2114356"></a>

## __eq__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 196 · function

```
__eq__(self, other)
```

AST · строки 196–202

```
197 Если isinstance(other, ProcessMonitor.MuServerStatus)
198   Возвращает ((self.pid == other.pid) and (self.endpoint == other.endpoint) and (self.name == other.name))
201 Иначе
202   Возвращает False
```

<a id="sym-2114357"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 204 · function

```
__init__(self, dialog: SwitchboardDialog)
```

AST · строки 204–212

```
205 Вызывает super().__init__()
207 Записывает в self._dialog значение dialog
208 Записывает в self._exiting значение False
209 Записывает в self._last_mu_status значение ProcessMonitor.MuServerStatus()
211 Записывает в self._thread значение threading.Thread(target=self._run)
212 Вызывает self._thread.start()
```

<a id="sym-2114358"></a>

## exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 214 · function

```
exit(self)
```

AST · строки 214–216

```
215 Записывает в self._exiting значение True
216 Вызывает self._thread.join()
```

<a id="sym-2114359"></a>

## _run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 218 · function

```
_run(self)
```

AST · строки 218–226

```
219 Цикл с условием — while not self._exiting
220   Вызывает self._poll_multiuser_status()
221   Вызывает self._dialog.update_locallistener_menuitem()
222   Вызывает self._dialog.update_localsblhelper_menuitem()
223   Вызывает self._dialog.update_insights_menuitem()
224   Вызывает self._dialog.update_package_game_menuitem()
226   Вызывает time.sleep(1.0)
```

<a id="sym-2114360"></a>

## _poll_multiuser_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 228 · function

```
_poll_multiuser_status(self)
```

AST · строки 228–239

```
229 Записывает в new_status значение ProcessMonitor.MuServerStatus()
231 Записывает в server значение switchboard_application.get_multi_user_server_instance()
232 Если server.is_running()
233   Записывает в new_status.pid значение server._running_pid
234   Записывает в new_status.endpoint значение server.running_endpoint()
235   Записывает в new_status.name значение server.running_server_name()
237 Если new_status != self._last_mu_status
238   Записывает в self._last_mu_status значение new_status
239   Вызывает self.mu_server_status_changed.emit(new_status)
```

<a id="sym-2114361"></a>

## init_stylesheet_watcher

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 249 · function

```
init_stylesheet_watcher(cls)
```

AST · строки 249–257

```
250 Операция — ''' Load Qt stylesheet, and reload it whenever the file is changed. '''
251 Если not cls._stylesheet_watcher
252   Записывает в cls._stylesheet_watcher значение QtCore.QFileSystemWatcher()
253   Вызывает cls._stylesheet_watcher.addPath(cls.STYLESHEET_PATH)
254   Вызывает cls._stylesheet_watcher.fileChanged.connect( lambda: cls.reload_stylesheet())
257   Вызывает cls.reload_stylesheet()
```

<a id="sym-2114362"></a>

## reload_stylesheet

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 260 · function

```
reload_stylesheet(cls)
```

AST · строки 260–263

```
261 В контексте — with open(cls.STYLESHEET_PATH, "r") as styling
262   Записывает в stylesheet значение styling.read()
263   Вызывает QtWidgets.QApplication.instance().setStyleSheet(stylesheet)
```

<a id="sym-2114363"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 265 · function

```
__init__(self, script_manager)
```

AST · строки 265–549

```
266 Вызывает super().__init__()
268 Записывает в self.window значение None
269 Записывает в self.script_manager значение script_manager
271 Записывает в font_dir значение os.path.join(ENGINE_PATH, 'Content/Slate/Fonts')
272 Записывает в font_files значение ['Roboto-Regular.ttf', 'Roboto-Bold.ttf', 'DroidSansMono.ttf']
275 Цикл — for font_file in font_files
276   Записывает в font_path значение os.path.join(font_dir, font_file)
277   Вызывает QtGui.QFontDatabase.addApplicationFont(font_path)
279 Записывает в self.logger_autoscroll значение True
280 Вызывает ConsoleStream.stderr().message_written.connect(self._console_pipe)
283 Обновляет self.window операцией : Ui_switchboard_window = с Ui_switchboard_window()
284 Вызывает self.window.setupUi(self.window)
287 Вызывает QtGui.QShortcut(QtGui.QKeySequence.Paste, self.window).activated.connect(self.on_paste)
290 Вызывает self.window.centralwidget.setFocusPolicy(QtCore.Qt.FocusPolicy.ClickFocus)
293 Вызывает DeviceUnreal.static_signals.clipboard_level_added_signal.connect(self.on_clipboard_level_added)
296 Вызывает self.add_tools_menu()
299 Вызывает self.window.installEventFilter(self)
300 Записывает в self.close_event_counter значение 0
302 Вызывает self.init_stylesheet_watcher()
304 Записывает в self._periodic_runner значение None
305 Записывает в self._shoot значение None
306 Записывает в self._sequence значение None
307 Записывает в self._slate значение None
308 Записывает в self._take значение None
309 Записывает в self._project_changelist значение None
310 Записывает в self._engine_changelist значение None
311 Записывает в self._level значение None
312 Записывает в self._multiuser_session_name значение None
313 Записывает в self._is_recording значение False
314 Обновляет self._recording_start_time операцией : datetime.datetime | None = с None
315 Обновляет self._recording_end_time операцией : datetime.datetime | None = с None
316 Записывает в self._recording_timer значение QtCore.QTimer(self)
317 Вызывает self._recording_timer.timeout.connect(self._on_recording_timer)
318 Вызывает self._update_recording_status()
319 Записывает в self._description значение 'description'
322 Записывает в self.recording_manager значение recording.RecordingManager(CONFIG.SWITCHBOARD_DIR)
323 Вызывает self.recording_manager.signal_recording_manager_saved.connect(self.recording_manager_saved)
326 Записывает в self.device_manager значение DeviceManager()
327 Вызывает self.device_manager.signal_device_added.connect(self.device_added)
330 Вызывает self.init_insights_launcher()
333 Вызывает self.init_listener_launcher()
336 Вызывает self.init_sblhelper_launcher()
339 Вызывает self.register_open_logs_menuitem()
340 Вызывает self.register_zip_logs_menuitem()
343 Если debug_utils.ADD_MENU
344   Записывает в self.debug_menu значение self.window.menu_bar.addMenu("&Debug")
345   Вызывает debug_utils.register_menu_actions(self.debug_menu)
348 Вызывает self.register_redeploy_menuitem()
351 Вызывает self.register_fill_ddc_menuitem()
354 Вызывает self.register_package_game_menuitem()
362 Записывает в self.level_combo_box значение sb_widgets.SearchableComboBox(self.window)
363 Вызывает self.level_combo_box.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Fixed)
365 Записывает в self.refresh_levels_button значение sb_widgets.ControlQPushButton()
366 Вызывает self.refresh_levels_button.setMaximumSize(22, 22)
367 Вызывает self.refresh_levels_button.setIcon(QtGui.QIcon(':/icons/images/icon_refresh.png'))
368 Вызывает self.refresh_levels_button.setProperty("frameless", True)
369 Вызывает self.refresh_levels_button.setToolTip("Refresh level list")
371 Записывает в self.browse_to_level_button значение sb_widgets.ControlQPushButton()
372 Вызывает self.browse_to_level_button.setMaximumSize(18, 22)
373 Вызывает self.browse_to_level_button.setText('...')
374 Записывает в font значение self.browse_to_level_button.font()
375 Вызывает font.setBold(True)
376 Вызывает self.browse_to_level_button.setFont(font)
377 Вызывает self.browse_to_level_button.setToolTip("Browse to level")
379 Вызывает self.window.horizontalLayout_7.addWidget(self.level_combo_box)
380 Вызывает self.window.horizontalLayout_7.addWidget(self.browse_to_level_button)
381 Вызывает self.window.horizontalLayout_7.addWidget(self.refresh_levels_button)
383 Записывает в self.shoot значение 'Default'
384 Записывает в self.sequence значение SETTINGS.CURRENT_SEQUENCE
385 Записывает в self.slate значение SETTINGS.CURRENT_SLATE
386 Записывает в self.take значение SETTINGS.CURRENT_TAKE
389 Обновляет self.device_list_widget операцией : DeviceListWidget = с self.window.device_list_widget
391 Вызывает self.device_list_widget.signal_register_device_widget.connect(self.register_device_widget)
392 Вызывает self.device_list_widget.signal_connect_all_plugin_devices_toggled.connect(self.on_all_plugin_devices_connect_toggled)
393 Вызывает self.device_list_widget.signal_open_all_plugin_devices_toggled.connect(self.on_all_plugin_devices_open_toggled)
396 Вызывает self.device_list_widget.signal_remove_device.connect(self.device_manager.remove_device_by_hash)
397 Вызывает self.device_manager.signal_device_removed.connect(self.on_device_removed)
401 Вызывает CONFIG.push_saving_allowed(False)
402 Защищённый блок — try
403   Вызывает self.device_manager.reset_plugins_settings(CONFIG)
404   Вызывает self.device_manager.add_devices(CONFIG._device_data_from_config)
405 finally
406   Вызывает CONFIG.pop_saving_allowed()
409 Записывает в self.device_add_menu значение QtWidgets.QMenu()
410 Вызывает self.device_add_menu.aboutToShow.connect(lambda: self.show_device_add_menu())
411 Вызывает self.window.device_add_tool_button.setMenu(self.device_add_menu)
412 Вызывает self.window.device_add_tool_button.clicked.connect(lambda: self.show_device_add_menu())
413 Вызывает self.device_add_menu.triggered.connect(self.on_triggered_add_device)
416 Записывает в self.osc_server значение switchboard_application.OscServer()
417 Вызывает self.osc_server.launch(SETTINGS.ADDRESS.get_value(), CONFIG.OSC_SERVER_PORT.get_value())
420 Вызывает self.osc_server.dispatcher_map(osc.TAKE, self.osc_take)
421 Вызывает self.osc_server.dispatcher_map(osc.SLATE, self.osc_slate)
422 Вызывает self.osc_server.dispatcher_map(osc.SLATE_DESCRIPTION, self.osc_slate_description)
423 Вызывает self.osc_server.dispatcher_map(osc.RECORD_START, self.osc_record_start)
424 Вызывает self.osc_server.dispatcher_map(osc.RECORD_STOP, self.osc_record_stop)
425 Вызывает self.osc_server.dispatcher_map(osc.RECORD_CANCEL, self.osc_record_cancel)
426 Вызывает self.osc_server.dispatcher_map(osc.RECORD_START_CONFIRM, self.osc_record_start_confirm)
427 Вызывает self.osc_server.dispatcher_map(osc.RECORD_STOP_CONFIRM, self.osc_record_stop_confirm)
428 Вызывает self.osc_server.dispatcher_map(osc.RECORD_CANCEL_CONFIRM, self.osc_record_cancel_confirm)
429 Вызывает self.osc_server.dispatcher_map(osc.UE4_LAUNCH_CONFIRM, self.osc_ue4_launch_confirm)
430 Вызывает self.osc_server.dispatcher.map(osc.OSC_ADD_SEND_TARGET_CONFIRM, self.osc_add_send_target_confirm, 1, needs_reply_address=True)
431 Вызывает self.osc_server.dispatcher.map(osc.ARSESSION_START_CONFIRM, self.osc_arsession_start_confirm, 1, needs_reply_address=True)
432 Вызывает self.osc_server.dispatcher.map(osc.ARSESSION_STOP_CONFIRM, self.osc_arsession_stop_confirm, 1, needs_reply_address=True)
433 Вызывает self.osc_server.dispatcher_map(osc.BATTERY, self.osc_battery)
434 Вызывает self.osc_server.dispatcher_map(osc.DATA, self.osc_data)
437 Вызывает self.window.multiuser_session_lineEdit.editingFinished.connect(self.on_multiuser_session_lineEdit_editingFinished)
438 Вызывает self.window.slate_line_edit.editingFinished.connect( lambda: self._set_slate(self.window.slate_line_edit.text()))
441 Вызывает self.window.take_spin_box.valueChanged.connect(self._on_take_value_changed)
442 Вызывает self.window.sequence_line_edit.textChanged.connect(self._set_sequence)
443 Вызывает self.level_combo_box.currentIndexChanged.connect(self._on_selected_level_changed)
444 Вызывает self.refresh_levels_button.clicked.connect(self.refresh_levels_incremental)
445 Вызывает self.browse_to_level_button.clicked.connect(self.browse_to_level_and_add_it)
446 Вызывает self.window.project_cl_combo_box.currentTextChanged.connect(self._set_project_changelist)
447 Вызывает self.window.engine_cl_combo_box.currentIndexChanged.connect( lambda _: self._set_engine_changelist(self.window.engine_cl_combo_box.currentText()))
449 Вызывает self.window.engine_cl_combo_box.lineEdit().editingFinished.connect( lambda: self._set_engine_changelist(self.window.engine_cl_combo_box.currentText()))
451 Вызывает self.window.logger_level_comboBox.currentTextChanged.connect(self.logger_level_comboBox_currentTextChanged)
452 Вызывает self.window.logger_autoscroll_checkbox.stateChanged.connect(self.logger_autoscroll_stateChanged)
453 Вызывает self.window.clear_log_button.clicked.connect(self.clear_log_button_clicked)
454 Вызывает self.window.logger_wrap_checkbox.stateChanged.connect(self.logger_wrap_stateChanged)
455 Вызывает self.window.record_button.released.connect(self.record_button_released)
456 Вызывает self.window.sync_all_button.clicked.connect(self.sync_all_button_clicked)
457 Вызывает self.window.build_all_button.clicked.connect(self.build_all_button_clicked)
458 Вызывает self.window.sync_and_build_all_button.clicked.connect(self.sync_and_build_all_button_clicked)
459 Вызывает self.window.refresh_project_cl_button.clicked.connect(self.refresh_project_cl_button_clicked)
460 Вызывает self.window.refresh_engine_cl_button.clicked.connect(self.refresh_engine_cl_button_clicked)
461 Вызывает self.window.connect_all_button.clicked.connect(self.connect_all_button_clicked)
462 Вызывает self.window.launch_all_button.clicked.connect(self.launch_all_button_clicked)
463 Вызывает self.window.settings_button.clicked.connect(self.settings_button_clicked)
465 Записывает в self.window.additional_settings значение DeviceAdditionalSettingsUI("global")
466 Вызывает self.window.additional_settings.assign_button(self.window.device_settings_button, self.window)
468 Вызывает self.window.use_device_autojoin_setting_checkbox.toggled.connect(self.on_device_autojoin_changed)
469 Вызывает self.refresh_muserver_autojoin()
471 Вызывает self.window.muserver_start_stop_button.clicked.connect(self.on_muserver_start_stop_click)
473 Вызывает self.window.additional_settings.signal_device_widget_tracing.connect(self.on_tracing_settings_changed)
474 Вызывает self.refresh_trace_settings()
477 Вызывает self.setup_periodic_tasks_thread()
480 Вызывает self.window.multiuser_session_inc_button.clicked.connect(self.on_multiuser_session_inc)
483 Вложенное определение — def configure_ctrl_btn(btn: sb_widgets.ControlQPushButton, name: str):
487 Вызывает configure_ctrl_btn(self.refresh_levels_button, 'refresh')
488 Вызывает configure_ctrl_btn(self.window.sync_all_button, 'sync')
489 Вызывает configure_ctrl_btn(self.window.build_all_button, 'build')
490 Вызывает configure_ctrl_btn(self.window.sync_and_build_all_button, 'sync_and_build')
491 Вызывает configure_ctrl_btn(self.window.refresh_project_cl_button, 'refresh')
492 Вызывает configure_ctrl_btn(self.window.refresh_engine_cl_button, 'refresh')
493 Вызывает configure_ctrl_btn(self.window.launch_all_button, 'open')
494 Вызывает configure_ctrl_btn(self.window.connect_all_button, 'connect')
503 Вызывает self.window.logger_autoscroll_checkbox.setCheckState(QtCore.Qt.Checked if self.logger_autoscroll else QtCore.Qt.Unchecked)
504 Вызывает self.window.base_console.horizontalScrollBar().sliderPressed.connect(lambda: self.window.logger_autoscroll_checkbox.setCheckState(QtCore.Qt.Unchecked))
505 Вызывает self.window.base_console.verticalScrollBar().sliderPressed.connect(lambda: self.window.logger_autoscroll_checkbox.setCheckState(QtCore.Qt.Unchecked))
507 Вызывает self.window.base_console.document().setMaximumBlockCount(1000)
510 Вызывает self.window.menu_new_config.triggered.connect(self.menu_new_config)
511 Вызывает self.window.menu_save_config_as.triggered.connect(self.menu_save_config_as)
512 Вызывает self.window.menu_delete_config.triggered.connect(self.menu_delete_config)
513 Вызывает self.window.update_settings.triggered.connect(self.menu_update_settings)
516 Вызывает self.window.menu_load_config.aboutToShow.connect( self._on_menu_load_config_about_to_show)
520 Вызывает self.device_manager.plug_into_ui(self.window.menu_bar, self.window.tabs_main)
522 Если CONFIG.file_path
523   Вызывает self.toggle_p4_controls(CONFIG.P4_ENABLED.get_value())
524   Вызывает self.refresh_levels(CONFIG.get_levels())
525 Иначе
526   Вызывает self.menu_new_config()
528 Вызывает self.set_config_hooks()
530 Вызывает self.set_multiuser_session_name(f'{CONFIG.MUSERVER_SESSION_NAME.get_value()}')
535 Вызывает self.update_current_config_text()
536 Вызывает self.update_current_address_text()
537 Вызывает SETTINGS.ADDRESS.signal_setting_changed.connect( lambda: self.update_current_address_text() )
540 Вызывает self.window.current_address_value.editingFinished.connect(self._try_change_address)
542 Вызывает self.refresh_window_title()
544 Вызывает self.script_manager.on_postinit(self)
545 Записывает в self.have_warned_about_muserver значение False
547 Вызывает DeviceUnreal.static_signals.ugs_config_updated_signal.connect( lambda _: self.p4_refresh_project_cl() )
```

<a id="sym-2114364"></a>

## __init__::configure_ctrl_btn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 483 · function

```
__init__::configure_ctrl_btn(btn: sb_widgets.ControlQPushButton, name: str)
```

AST · строки 483–485

```
484 Вызывает btn.setObjectName(name)
485 Записывает в btn.hover_focus значение False
```

<a id="sym-2114365"></a>

## on_paste

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 551 · function

```
on_paste(self)
```

AST · строки 551–560

```
552 Операция — ''' Catches pasting of content browser assets.
    The main purpose is to auto-add them to switchboard's caches of assets and levels. '''
556 Записывает в clipboard значение QtGui.QGuiApplication.clipboard()
557 Записывает в mime значение clipboard.mimeData()
559 Если mime.hasText()
560   Вызывает DeviceUnreal.handle_clipboard_mime_text(mime.text())
```

<a id="sym-2114366"></a>

## on_clipboard_level_added

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 563 · function

```
on_clipboard_level_added(self, gamepath)
```

AST · строки 563–571

```
564 Операция — ''' Called when a new level gets added. This will typically happen via a copy-paste operation from
    UE's content browser. When this happens, this dialog needs to refresh the dropdown, and we are also automatically selecting it in the dropdown, as that is usually what we expect the user to do when they are manually adding a new level. '''
569 Записывает в levels значение CONFIG.get_levels()
570 Вызывает self.refresh_levels(levels)
571 Записывает в self.level значение gamepath
```

<a id="sym-2114367"></a>

## _try_change_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 573 · function

```
_try_change_address(self)
```

AST · строки 573–591

```
574 Записывает в new_value значение self.window.current_address_value.text()
575 Записывает в old_address значение SETTINGS.ADDRESS.get_value()
577 Если not SETTINGS.ADDRESS.possible_values.__contains__(new_value)
578   Вызывает SETTINGS.ADDRESS.possible_values.append(new_value)
580 Вызывает SETTINGS.ADDRESS.update_value(new_value)
581 Вызывает SETTINGS.save()
583 Если self.osc_restart_check(old_address)
585   Если old_address != new_value
586     Вызывает LOGGER.info(f"Updated address to {new_value}")
587 Иначе
588   Вызывает LOGGER.warning(f"Reverting to the previous address ({old_address})")
589   Вызывает SETTINGS.ADDRESS.update_value(old_address)
590   Вызывает SETTINGS.save()
591   Вызывает self.osc_server.launch(SETTINGS.ADDRESS.get_value(), CONFIG.OSC_SERVER_PORT.get_value())
```

<a id="sym-2114368"></a>

## _on_mu_server_status_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 593 · function

```
_on_mu_server_status_changed( self, new_status: ProcessMonitor.MuServerStatus )
```

AST · строки 593–636

```
597 Операция — '''
    Update the status of the Multi-user start/stop button to reflect the status of Multi-user server.
    '''
600 Записывает в server значение switchboard_application.get_multi_user_server_instance()
601 Записывает в expected_name значение server.configured_server_name()
602 Записывает в expected_endpoint значение server.configured_endpoint()
604 Записывает в is_running значение new_status.pid is not None
605 Записывает в actual_name значение new_status.name
606 Записывает в actual_endpoint значение new_status.endpoint
608 Записывает в is_valid значение (is_running and (actual_endpoint == expected_endpoint) and (actual_name == expected_name))
611 Записывает в is_checked значение self.window.muserver_start_stop_button.isChecked()
612 Если is_running and not is_checked
613   Вызывает self.window.muserver_start_stop_button.setChecked(True)
614 Иначе, если not is_running and is_checked
615   Вызывает self.window.muserver_start_stop_button.setChecked(False)
616   Записывает в self.have_warned_about_muserver значение False
619 Вызывает self.window.muserver_start_stop_button.setEnabled(True)
621 Записывает в label значение 'Multi-user Server'
622 Если is_running
623   Обновляет label операцией += с f' ({new_status.name} {new_status.endpoint})'
624   Если not is_valid
625     Обновляет label операцией += с ' (WARNING: RUNNING SERVER DOES NOT MATCH CONFIGURATION)'
626     Если not self.have_warned_about_muserver
627       Вызывает LOGGER.warning( 'The running Multi-user server does not match ' 'Switchboard configuration. Expected ' f'"{expected_name}" with "{expected_endpoint}" but ' f'found "{actual_name}" with "{actual_endpoint}". ' 'Please restart the multi-user server.')
634       Записывает в self.have_warned_about_muserver значение True
636 Вызывает self.window.muserver_label.setText(label)
```

<a id="sym-2114369"></a>

## setup_periodic_tasks_thread

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 638 · function

```
setup_periodic_tasks_thread(self)
```

AST · строки 638–644

```
639 Операция — '''
    Sets up a thread for performing maintenance tasks
    '''
642 Записывает в self._periodic_runner значение ProcessMonitor(self)
643 Вызывает self._periodic_runner.mu_server_status_changed.connect( self._on_mu_server_status_changed)
```

<a id="sym-2114370"></a>

## update_locallistener_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 646 · function

```
update_locallistener_menuitem(self)
```

AST · строки 646–651

```
647 Операция — '''
    Enables/disables the local listener launch menu item depending on whether 
    it is already running or not.
    '''
651 Вызывает self.locallistener_launcher_menuitem.setEnabled(not self.listener_launcher.is_running())
```

<a id="sym-2114371"></a>

## update_localsblhelper_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 653 · function

```
update_localsblhelper_menuitem(self)
```

AST · строки 653–658

```
654 Операция — '''
    Enables/disables the local listener helper launch menu item depending on whether 
    it is already running or not.
    '''
658 Вызывает self.localsblhelper_launcher_menuitem.setEnabled(not self.sblhelper_launcher.is_running())
```

<a id="sym-2114372"></a>

## update_insights_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 660 · function

```
update_insights_menuitem(self)
```

AST · строки 660–665

```
661 Операция — '''
    Enables/disables the UnrealInsights launch menu item depending on whether 
    it is already running or not.
    '''
665 Вызывает self.insights_launcher_menuitem.setEnabled(not self.insights_launcher.is_running())
```

<a id="sym-2114373"></a>

## update_package_game_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 667 · function

```
update_package_game_menuitem(self)
```

AST · строки 667–683

```
668 Операция — ''' Enables/disables the package game menu depending on whether there are any nDisplay devices or not.
    For discoverability of the feature, we don't check if they are connected. Otherwise the user might be clueless as to why the option is disabled. '''
672 Записывает в ndisplay_devices значение [device for device in self.device_manager.devices() if isinstance(device, DevicenDisplay)]
674 Записывает в do_enable значение len(ndisplay_devices) > 0
676 Вызывает self.action_package_development.setEnabled(do_enable)
677 Вызывает self.action_package_shipping.setEnabled(do_enable)
679 Записывает в parent значение self.action_package_development.parent()
680 Цикл с условием — while parent is not None and not isinstance(parent, QMenu)
681   Записывает в parent значение parent.parent()
683 Вызывает parent.setEnabled(do_enable)
```

<a id="sym-2114374"></a>

## on_muserver_start_stop_click

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 685 · function

```
on_muserver_start_stop_click(self)
```

AST · строки 685–696

```
686 Операция — '''
    Handle the multi-user server button click. If we are running we stop the process. If we are not
    running then we launch the multi-user server.
    '''
690 Записывает в ServerInstance значение switchboard_application.get_multi_user_server_instance()
691 Если ServerInstance.is_running()
692   Вызывает ServerInstance.process.kill()
693 Иначе
694   Вызывает ServerInstance.launch()
696   Вызывает self.window.muserver_start_stop_button.setEnabled(False)
```

<a id="sym-2114375"></a>

## init_insights_launcher

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 698 · function

```
init_insights_launcher(self)
```

AST · строки 698–712

```
699 Операция — ''' Initializes insights launcher '''
701 Записывает в self.insights_launcher значение InsightsLauncher()
703 Вложенное определение — def launch_insights():
709 Записывает в action значение self.register_tools_menu_action("&Insights")
710 Вызывает action.triggered.connect(launch_insights)
712 Записывает в self.insights_launcher_menuitem значение action
```

<a id="sym-2114376"></a>

## init_insights_launcher::launch_insights

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 703 · function

```
init_insights_launcher::launch_insights()
```

AST · строки 703–707

```
704 Защищённый блок — try
705   Вызывает self.insights_launcher.launch()
706   Обработчик исключения — except Exception as e
707     Вызывает LOGGER.error(e)
```

<a id="sym-2114377"></a>

## init_listener_launcher

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 714 · function

```
init_listener_launcher(self)
```

AST · строки 714–727

```
715 Операция — ''' Initializes switchboard listener launcher '''
716 Записывает в self.listener_launcher значение ListenerLauncher()
718 Вложенное определение — def launch_listener():
724 Записывает в action значение self.register_tools_menu_action("&Listener")
725 Вызывает action.triggered.connect(launch_listener)
727 Записывает в self.locallistener_launcher_menuitem значение action
```

<a id="sym-2114378"></a>

## init_listener_launcher::launch_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 718 · function

```
init_listener_launcher::launch_listener()
```

AST · строки 718–722

```
719 Защищённый блок — try
720   Вызывает self.listener_launcher.launch()
721   Обработчик исключения — except Exception as e
722     Вызывает LOGGER.error(e)
```

<a id="sym-2114379"></a>

## init_sblhelper_launcher

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 729 · function

```
init_sblhelper_launcher(self)
```

AST · строки 729–746

```
730 Операция — ''' Initializes switchboard listener helper launcher '''
731 Записывает в self.sblhelper_launcher значение SBLHelperLauncher()
733 Вложенное определение — def launch_sblhelper():
740 Если sys.platform in ('win32','linux')
741   Записывает в action значение self.register_tools_menu_action("&Gpu Clocker")
742   Вызывает action.triggered.connect(launch_sblhelper)
743 Иначе
744   Записывает в action значение QWidgetAction(None)
746 Записывает в self.localsblhelper_launcher_menuitem значение action
```

<a id="sym-2114380"></a>

## init_sblhelper_launcher::launch_sblhelper

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 733 · function

```
init_sblhelper_launcher::launch_sblhelper()
```

AST · строки 733–737

```
734 Защищённый блок — try
735   Вызывает self.sblhelper_launcher.launch()
736   Обработчик исключения — except Exception as e
737     Вызывает LOGGER.error(e)
```

<a id="sym-2114381"></a>

## register_open_logs_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 748 · function

```
register_open_logs_menuitem(self)
```

AST · строки 748–751

```
749 Операция — ''' Registers convenience "Open Logs Folder" menu item '''
750 Записывает в action значение self.register_tools_menu_action("&Open Logs Folder")
751 Вызывает action.triggered.connect(collect_logs.open_logs_folder)
```

<a id="sym-2114382"></a>

## register_zip_logs_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 753 · function

```
register_zip_logs_menuitem(self)
```

AST · строки 753–762

```
754 Вложенное определение — def save_logs():
761 Записывает в action значение self.register_tools_menu_action("&Zip Logs")
762 Вызывает action.triggered.connect(save_logs)
```

<a id="sym-2114383"></a>

## register_zip_logs_menuitem::save_logs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 754 · function

```
register_zip_logs_menuitem::save_logs()
```

AST · строки 754–760

```
755 Записывает в status значение collect_logs.execute_zip_logs_workflow( CONFIG, [device for device in self.device_manager.devices() if isinstance(device, DeviceUnreal)] )
759 Если status
760   Вызывает collect_logs.open_logs_folder()
```

<a id="sym-2114384"></a>

## register_redeploy_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 764 · function

```
register_redeploy_menuitem(self)
```

AST · строки 764–771

```
765 Вложенное определение — def show_redeploy_dialog():
770 Записывает в action значение self.register_tools_menu_action("Listener &Redeployer")
771 Вызывает action.triggered.connect(show_redeploy_dialog)
```

<a id="sym-2114385"></a>

## register_redeploy_menuitem::show_redeploy_dialog

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 765 · function

```
register_redeploy_menuitem::show_redeploy_dialog()
```

AST · строки 765–768

```
766 Записывает в dlg значение RedeployListenerDialog(DeviceUnreal.active_unreal_devices, DeviceUnreal.listener_watcher)
768 Вызывает dlg.exec()
```

<a id="sym-2114386"></a>

## register_fill_ddc_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 773 · function

```
register_fill_ddc_menuitem(self)
```

AST · строки 773–789

```
774 Вложенное определение — def fill_ddc(current_level_only):
780 Вложенное определение — def fill_ddc_current_level_action():
783 Вложенное определение — def fill_ddc_all_levels_action():
786 Записывает в current_level_action значение self.register_tools_menu_action("Current Level", ["Fill DDC (Prepare Shaders)"])
787 Вызывает current_level_action.triggered.connect(fill_ddc_current_level_action)
788 Записывает в all_levels_action значение self.register_tools_menu_action("All Levels", ["Fill DDC (Prepare Shaders)"])
789 Вызывает all_levels_action.triggered.connect(fill_ddc_all_levels_action)
```

<a id="sym-2114387"></a>

## register_fill_ddc_menuitem::fill_ddc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 774 · function

```
register_fill_ddc_menuitem::fill_ddc(current_level_only)
```

AST · строки 774–778

```
775 Записывает в unrealdevices значение [device for device in self.device_manager.devices() if isinstance(device, DeviceUnreal)]
776 Цикл — for device in unrealdevices
777   Если not device.is_disconnected
778     Вызывает device.fill_derived_data_cache(current_level_only)
```

<a id="sym-2114388"></a>

## register_fill_ddc_menuitem::fill_ddc_current_level_action

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 780 · function

```
register_fill_ddc_menuitem::fill_ddc_current_level_action()
```

AST · строки 780–781

```
781 Вызывает fill_ddc(True)
```

<a id="sym-2114389"></a>

## register_fill_ddc_menuitem::fill_ddc_all_levels_action

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 783 · function

```
register_fill_ddc_menuitem::fill_ddc_all_levels_action()
```

AST · строки 783–784

```
784 Вызывает fill_ddc(False)
```

<a id="sym-2114390"></a>

## register_package_game_menuitem

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 791 · function

```
None register_package_game_menuitem(self)
```

AST · строки 791–852

```
792 Операция — ''' Registers a menu item to package the nDisplay cluster game'''
794 Вложенное определение — def package_nDisplay_game(clientconfig: PackagingClientConfig) -> None:
836 Записывает в actionname значение "Package nDisplay Game"
838 Записывает в actiontooltip значение '\n'.join([ "Packages the project in all the nDisplay nodes currently connected to.", f"The archive will reside in the location specified by '{DevicenDisplay.csettings['packaged_game_path'].nice_name}'", "The Engine and Project source must be available on the remote machine." ])
844 Записывает в self.action_package_development значение self.register_tools_menu_action( "Development", menunames=[actionname], actiontooltip=actiontooltip )
847 Вызывает self.action_package_development.triggered.connect(lambda: package_nDisplay_game(PackagingClientConfig.Development))
849 Записывает в self.action_package_shipping значение self.register_tools_menu_action( "Shipping", menunames=[actionname], actiontooltip=actiontooltip )
852 Вызывает self.action_package_shipping.triggered.connect(lambda: package_nDisplay_game(PackagingClientConfig.Shipping))
```

<a id="sym-2114391"></a>

## register_package_game_menuitem::package_nDisplay_game

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 794 · function

```
None register_package_game_menuitem::package_nDisplay_game(clientconfig: PackagingClientConfig)
```

AST · строки 794–834

```
795 Операция — ''' Callback to kick off the packaging process '''
796 Записывает в ndisplay_devices значение [device for device in self.device_manager.devices() if isinstance(device, DevicenDisplay) and not device.is_disconnected]
800 Если not len(ndisplay_devices)
801   Вызывает QtWidgets.QMessageBox.information( self.window, "Unable to start packaging", "Please connect to at least one nDisplay node and try again." )
806   Завершает вызов без значения
810 Записывает в unique_addresses значение {device.address for device in ndisplay_devices}
812 Если len(ndisplay_devices) > len(unique_addresses)
813   Вызывает QtWidgets.QMessageBox.information( self.window, "Unable to start packaging", "Please only try to package devices with unique addresses." )
818   Завершает вызов без значения
821 Цикл — for device in ndisplay_devices
822   Защищённый блок — try
823     Вызывает device.package_game(clientconfig=clientconfig, dryrun=True)
824     Обработчик исключения — except Exception as e
825       Вызывает QtWidgets.QMessageBox.information( self.window, "Unable to start packaging", f"nDisplay '{device.name}': {str(e)}" )
830       Завершает вызов без значения
833 Цикл — for device in ndisplay_devices
834   Вызывает device.package_game(clientconfig=clientconfig)
```

<a id="sym-2114392"></a>

## add_tools_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 854 · function

```
add_tools_menu(self)
```

AST · строки 854–857

```
855 Операция — ''' Adds tools menu to menu bar and populates built-in items '''
857 Записывает в self.tools_menu значение self.window.menu_bar.addMenu("&Tools")
```

<a id="sym-2114393"></a>

## register_tools_menu_action

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 859 · function

```
QWidgetAction register_tools_menu_action( self, actionname: str, menunames: List[str] = [], actiontooltip: str = '')
```

AST · строки 859–907

```
864 Операция — ''' Registers a QWidgetAction with the tools menu

    Args:
        actionname: Name of the action to be added
        menunames: Submenu(s) where to place the given action

    Returns:
        QWidgetAction: The action that was created.
    '''
876 Обновляет current_menu операцией : QMenu = с self.tools_menu
879 Цикл — for menuname in menunames
881   Записывает в create_menu значение True
884   Цикл — for current_action in current_menu.actions()
886     Записывает в submenu значение current_action.menu()
888     Если submenu and (menuname == submenu.title())
889       Записывает в current_menu значение submenu
890       Записывает в create_menu значение False
891       Выходит из ближайшего цикла или switch — break
894   Если create_menu
895     Записывает в newmenu значение QMenu(parent=current_menu)
896     Вызывает newmenu.setTitle(menuname)
897     Вызывает current_menu.addMenu(newmenu)
898     Записывает в current_menu значение newmenu
901 Записывает в action значение QWidgetAction(current_menu)
902 Вызывает action.setText(actionname)
903 Вызывает action.setToolTip(actiontooltip)
904 Вызывает current_menu.setToolTipsVisible(True)
905 Вызывает current_menu.addAction(action)
907 Возвращает action
```

<a id="sym-2114394"></a>

## on_device_autojoin_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 909 · function

```
on_device_autojoin_changed(self)
```

AST · строки 909–911

```
910 Вызывает CONFIG.MUSERVER_AUTO_JOIN.update_value( self.window.use_device_autojoin_setting_checkbox.isChecked())
```

<a id="sym-2114395"></a>

## set_config_hooks

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 913 · function

```
set_config_hooks(self)
```

AST · строки 913–925

```
914 Вызывает CONFIG.P4_PROJECT_PATH.signal_setting_changed.connect(lambda: self.p4_refresh_project_cl())
915 Вызывает CONFIG.P4_ENGINE_PATH.signal_setting_changed.connect(lambda: self.p4_refresh_engine_cl())
916 Вызывает CONFIG.ENGINE_SYNC_METHOD.signal_setting_changed.connect(lambda: self.p4_refresh_engine_cl())
917 Вызывает CONFIG.P4_ENABLED.signal_setting_changed.connect(lambda _, enabled: self.toggle_p4_controls(enabled))
918 Вызывает CONFIG.MAPS_PATH.signal_setting_changed.connect(lambda: self.refresh_levels())
919 Вызывает CONFIG.MAPS_FILTER.signal_setting_changed.connect(lambda: self.refresh_levels())
920 Вызывает CONFIG.INSIGHTS_TRACE_ENABLE.signal_setting_changed.connect(lambda: self.refresh_trace_settings())
921 Вызывает CONFIG.INSIGHTS_TRACE_ARGS.signal_setting_changed.connect(lambda: self.refresh_trace_settings())
922 Вызывает CONFIG.INSIGHTS_STAT_EVENTS.signal_setting_changed.connect(lambda: self.refresh_trace_settings())
923 Вызывает CONFIG.MUSERVER_AUTO_JOIN.signal_setting_changed.connect(lambda: self.refresh_muserver_autojoin())
924 Вызывает CONFIG.MUSERVER_SESSION_NAME.signal_setting_changed.connect(lambda: self.refresh_muserver_session_name())
925 Вызывает CONFIG.PROJECT_NAME.signal_setting_changed.connect(lambda: self.refresh_window_title())
```

<a id="sym-2114396"></a>

## refresh_trace_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 927 · function

```
refresh_trace_settings(self)
```

AST · строки 927–929

```
928 Вызывает self.window.additional_settings.set_insight_trace_state(CONFIG.INSIGHTS_TRACE_ENABLE.get_value())
929 Вызывает self.window.additional_settings.set_insight_tracing_args(CONFIG.INSIGHTS_TRACE_ARGS.get_value())
```

<a id="sym-2114397"></a>

## refresh_muserver_autojoin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 931 · function

```
refresh_muserver_autojoin(self)
```

AST · строки 931–932

```
932 Вызывает self.window.use_device_autojoin_setting_checkbox.setChecked(CONFIG.MUSERVER_AUTO_JOIN.get_value())
```

<a id="sym-2114398"></a>

## refresh_muserver_session_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 934 · function

```
refresh_muserver_session_name(self)
```

AST · строки 934–935

```
935 Вызывает self.set_multiuser_session_name(CONFIG.MUSERVER_SESSION_NAME.get_value())
```

<a id="sym-2114399"></a>

## on_tracing_settings_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 937 · function

```
on_tracing_settings_changed(self)
```

AST · строки 937–941

```
938 Записывает в settings значение self.window.additional_settings
939 Записывает в trace_tuple значение settings.trace_settings()
940 Вызывает CONFIG.INSIGHTS_TRACE_ENABLE.update_value(trace_tuple[0])
941 Вызывает CONFIG.INSIGHTS_TRACE_ARGS.update_value(trace_tuple[1])
```

<a id="sym-2114400"></a>

## show_device_add_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 943 · function

```
show_device_add_menu(self)
```

AST · строки 943–950

```
944 Вызывает self.device_add_menu.clear()
945 Записывает в plugins значение sorted(self.device_manager.available_device_plugins().keys(), key=str.lower)
946 Цикл — for plugin in plugins
947   Записывает в icons значение self.device_manager.plugin_icons(plugin)
948   Записывает в icon значение icons["enabled"] if "enabled" in icons.keys() else QtGui.QIcon()
949   Вызывает self.device_add_menu.addAction(icon, plugin)
950 Вызывает self.window.device_add_tool_button.showMenu()
```

<a id="sym-2114401"></a>

## on_triggered_add_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 952 · function

```
on_triggered_add_device(self, action)
```

AST · строки 952–964

```
953 Записывает в device_type значение action.text()
954 Записывает в dialog значение self.device_manager.get_device_add_dialog(device_type)
955 Вызывает dialog.exec()
957 Если dialog.result() == QtWidgets.QDialog.Accepted
958   Цикл — for device in dialog.devices_to_remove(): # this is pretty specific to nDisplay. It will remove all existing nDisplay devices before the devices of a new nDisplay config are added. # this offers a simple way to update nDisplay should the config file have been changed.
961     Вызывает self.device_manager.remove_device(device)
963   Вызывает self.device_manager.add_devices({device_type: dialog.devices_to_add()})
964   Вызывает CONFIG.save()
```

<a id="sym-2114402"></a>

## on_device_removed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 966 · function

```
on_device_removed(self, device_hash, device_type, device_name, update_config)
```

AST · строки 966–968

```
967 Вызывает self.device_list_widget.on_device_removed(device_hash, device_type, device_name, update_config)
968 Вызывает CONFIG.on_device_removed(device_hash, device_type, device_name, update_config)
```

<a id="sym-2114403"></a>

## eventFilter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 970 · function

```
eventFilter(self, obj, event: QtCore.QEvent)
```

AST · строки 970–979

```
971 Если obj == self.window and event.type() == QtCore.QEvent.Close
972   Обновляет self.close_event_counter операцией += с 1
973   Если not self.should_allow_exit(self.close_event_counter)
974     Вызывает event.ignore()
975     Возвращает True
976   Иначе
977     Вызывает self.on_exit()
979 Возвращает self.window.eventFilter(obj, event)
```

<a id="sym-2114404"></a>

## should_allow_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 981 · function

```
bool should_allow_exit(self, close_req_id: int)
```

AST · строки 981–983

```
982 Возвращает all(device.should_allow_exit(close_req_id) for device in self.device_manager.devices())
```

<a id="sym-2114405"></a>

## on_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 985 · function

```
on_exit(self)
```

AST · строки 985–991

```
986 Если self._periodic_runner
987   Вызывает self._periodic_runner.exit()
988 Вызывает self.osc_server.close()
989 Цикл — for device in self.device_manager.devices()
990   Вызывает device.disconnect_listener()
991 Вызывает self.window.removeEventFilter(self)
```

<a id="sym-2114406"></a>

## transport_queue_menu_about_to_show

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 993 · function

```
transport_queue_menu_about_to_show(self)
```

AST · строки 993–1003

```
994 Вызывает self.transport_queue_menu.clear()
996 Записывает в action значение QtWidgets.QWidgetAction(self.transport_queue_menu)
997 Вызывает action.setDefaultWidget(TransportQueueHeaderActionWidget())
998 Вызывает self.transport_queue_menu.addAction(action)
1000 Цикл — for job_name in self.transport_queue.transport_jobs.keys()
1001   Записывает в action значение QtWidgets.QWidgetAction(self.transport_queue_menu)
1002   Вызывает action.setDefaultWidget(TransportQueueActionWidget(job_name))
1003   Вызывает self.transport_queue_menu.addAction(action)
```

<a id="sym-2114407"></a>

## _on_menu_load_config_about_to_show

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1005 · function

```
_on_menu_load_config_about_to_show(self)
```

AST · строки 1005–1059

```
1006 Операция — from functools import partial
1008 Вызывает self.window.menu_load_config.clear()
1013 Записывает в menu_hierarchy значение { config.CONFIG_MGR.config_dir: self.window.menu_load_config }
1017 Вложенное определение — def _get_menu_for_path(path):
1035 Записывает в config_paths значение config.CONFIG_MGR.list_config_paths()
1040 Цикл — for config_path in config_paths
1041   Вызывает _get_menu_for_path(config_path.parent)
1045 Цикл — for config_path in config_paths
1046   Записывает в menu значение _get_menu_for_path(config_path.parent)
1047   Если not menu
1048     Переходит к следующей итерации — continue
1050   Записывает в config_action значение menu.addAction(config_path.stem, partial(self.set_current_config, config_path))
1053   Если config_path == SETTINGS.CONFIG
1054     Вызывает config_action.setEnabled(False)
1057 Записывает в externalconfig_action значение QtGui.QAction("Browse...", self.window.menu_load_config)
1058 Вызывает externalconfig_action.triggered.connect(self._on_open_external_config)
1059 Вызывает self.window.menu_load_config.addAction(externalconfig_action)
```

<a id="sym-2114408"></a>

## _on_menu_load_config_about_to_show::_get_menu_for_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1017 · function

```
_on_menu_load_config_about_to_show::_get_menu_for_path(path)
```

AST · строки 1017–1033

```
1020 Если (path != config.CONFIG_MGR.config_dir and config.CONFIG_MGR.config_dir not in path.parents)
1022   Возвращает None
1024 Записывает в path_menu значение menu_hierarchy.get(path)
1025 Если not path_menu
1026   Записывает в parent_menu значение _get_menu_for_path(path.parent)
1027   Если not parent_menu
1028     Возвращает None
1030   Записывает в path_menu значение parent_menu.addMenu(path.name)
1031   Записывает в menu_hierarchy[path] значение path_menu
1033 Возвращает path_menu
```

<a id="sym-2114409"></a>

## _on_open_external_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1061 · function

```
_on_open_external_config(self)
```

AST · строки 1061–1076

```
1062 Операция — ''' When the user wants to open a config located outside of the designated area
    This is useful when the user keeps the configs somewhere else (e.g. under the project)
    '''
1065 Записывает в config_path, _ значение QtWidgets.QFileDialog.getOpenFileName( self.window, 'Select config file', str(config.CONFIG_MGR.config_dir), f'Config files (*{config.CONFIG_SUFFIX})' )
1072 Если not config_path
1073   Завершает вызов без значения
1076 Вызывает self.set_current_config(config_path)
```

<a id="sym-2114410"></a>

## set_current_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1078 · function

```
set_current_config(self, config_path)
```

AST · строки 1078–1113

```
1081 Вызывает CONFIG.init_with_file_path(config_path)
1083 Записывает в SETTINGS.CONFIG значение config_path
1084 Вызывает SETTINGS.save()
1087 Вызывает CONFIG.push_saving_allowed(False)
1089 Защищённый блок — try: # Remove all devices
1091   Вызывает self.device_manager.clear_device_list()
1092   Вызывает self.device_list_widget.clear_widgets()
1095   Вызывает self.device_manager.reset_plugins_settings(CONFIG)
1098   Вызывает self.set_config_hooks()
1101   Вызывает self.device_manager.add_devices(CONFIG._device_data_from_config)
1102 finally
1104   Вызывает CONFIG.pop_saving_allowed()
1106 Вызывает self.p4_refresh_project_cl()
1107 Вызывает self.p4_refresh_engine_cl()
1108 Вызывает self.refresh_levels(CONFIG.get_levels())
1109 Вызывает self.update_current_config_text()
1110 Вызывает self.refresh_muserver_autojoin()
1111 Вызывает self.refresh_muserver_session_name()
1112 Вызывает self.refresh_trace_settings()
1113 Вызывает self.refresh_window_title()
```

<a id="sym-2114411"></a>

## refresh_window_title

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1115 · function

```
refresh_window_title(self)
```

AST · строки 1115–1136

```
1116 Операция — ''' Updates the window title based on the project name and Unreal Engine version '''
1118 Записывает в title значение ['Switchboard']
1120 Записывает в buildver_data значение ugs_utils.get_sb_buildver()
1121 Записывает в buildver значение [ (f"{buildver_data.get('MajorVersion', '?')}" f".{buildver_data.get('MinorVersion', '?')}" f".{buildver_data.get('PatchVersion', '?')}"), str(buildver_data.get('Changelist', '(unknown CL)')), str(buildver_data.get('BranchName', '(unknown branch)')) ]
1129 Вызывает title.append(f" (Unreal Engine {'-'.join(buildver)})")
1131 Записывает в project_name значение CONFIG.PROJECT_NAME.get_value()
1133 Если project_name
1134   Вызывает title.append(f' - {project_name}')
1136 Вызывает self.window.setWindowTitle(''.join(title))
```

<a id="sym-2114412"></a>

## update_current_config_text

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1138 · function

```
update_current_config_text(self)
```

AST · строки 1138–1144

```
1140 Если SETTINGS.CONFIG is not None
1141   Записывает в file_name значение os.path.basename(SETTINGS.CONFIG)
1142   Вызывает self.window.current_config_file_value.setText(file_name)
1143 Иначе
1144   Вызывает self.window.current_config_file_value.setText("No config loaded")
```

<a id="sym-2114413"></a>

## update_current_address_text

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1146 · function

```
update_current_address_text(self)
```

AST · строки 1146–1147

```
1147 Вызывает self.window.current_address_value.setText(SETTINGS.ADDRESS.get_value())
```

<a id="sym-2114414"></a>

## create_new_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1149 · function

```
create_new_config(self, file_path: Union[str, Path], uproject, engine_dir, p4_settings)
```

AST · строки 1149–1189

```
1150 Операция — ''' Creates a new config file

    Args:
        file_path: Path to the new config file
        uproject: Path to the unreal project (.uproject) file
        engine_dir: Path to the Engine/ directory
        p4_settings: Desired Perforce settings
    '''
1159 Вызывает CONFIG.init_new_config( file_path=file_path, uproject=uproject, engine_dir=engine_dir, p4_settings=p4_settings )
1167 Вызывает CONFIG.push_saving_allowed(False)
1168 Защищённый блок — try: # Remove all devices
1170   Вызывает self.device_manager.clear_device_list()
1171   Вызывает self.device_list_widget.clear_widgets()
1174   Вызывает self.device_manager.reset_plugins_settings(CONFIG)
1177   Вызывает self.set_config_hooks()
1178 finally
1180   Вызывает CONFIG.pop_saving_allowed()
1183 Вызывает self.toggle_p4_controls(CONFIG.P4_ENABLED.get_value())
1184 Вызывает self.refresh_levels(CONFIG.get_levels())
1185 Вызывает self.update_current_config_text()
1186 Вызывает self.refresh_muserver_autojoin()
1187 Вызывает self.refresh_muserver_session_name()
1188 Вызывает self.refresh_trace_settings()
1189 Вызывает self.refresh_window_title()
```

<a id="sym-2114415"></a>

## menu_save_config_as

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1191 · function

```
menu_save_config_as(self)
```

AST · строки 1191–1226

```
1192 Операция — ''' Copy the current config file and move to it '''
1196 Записывает в new_config_path, _ значение QtWidgets.QFileDialog.getSaveFileName( self.window, 'Select config file', str(config.CONFIG_MGR.config_dir), f'Config files (*{config.CONFIG_SUFFIX})' )
1203 Если not new_config_path
1204   Завершает вызов без значения
1207 Если Path(new_config_path).resolve() == Path(SETTINGS.CONFIG).resolve()
1208   Вызывает CONFIG.save()
1209   Завершает вызов без значения
1212 Вызывает CONFIG.save_as(new_config_path)
1215 Записывает в SETTINGS.CONFIG значение new_config_path
1216 Вызывает SETTINGS.save()
1219 Вызывает self.update_current_config_text()
1224 Записывает в mu_server значение switchboard_application.get_multi_user_server_instance()
1225 Если not mu_server.is_running()
1226   Вызывает CONFIG.MUSERVER_SERVER_NAME.update_value(CONFIG.default_mu_server_name())
```

<a id="sym-2114416"></a>

## menu_new_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1228 · function

```
menu_new_config(self)
```

AST · строки 1228–1247

```
1229 Записывает в uproject_search_path значение os.path.dirname(CONFIG.UPROJECT_PATH.get_value().replace('"',''))
1231 Если not os.path.exists(uproject_search_path)
1232   Записывает в uproject_search_path значение SETTINGS.LAST_BROWSED_PATH
1234 Записывает в dialog значение AddConfigDialog( uproject_search_path=uproject_search_path, previous_engine_dir=CONFIG.ENGINE_DIR.get_value(), parent=self.window)
1238 Вызывает dialog.exec()
1240 Если dialog.result() == QtWidgets.QDialog.Accepted
1242   Вызывает self.create_new_config( file_path=dialog.config_path, uproject=dialog.uproject, engine_dir=dialog.engine_dir, p4_settings=dialog.p4_settings() )
```

<a id="sym-2114417"></a>

## menu_delete_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1249 · function

```
menu_delete_config(self)
```

AST · строки 1249–1279

```
1250 Операция — """
    Delete the currently loaded config.

    After deleting, it will load the first config found by
    config.list_config_paths(), or it will create a new config.
    """
1257 Записывает в rel_config_path значение config.CONFIG_MGR.get_relative_config_path(SETTINGS.CONFIG)
1258 Записывает в reply значение QtWidgets.QMessageBox.question( self.window, 'Delete Config', f'Are you sure you would like to delete config "{rel_config_path}"?', QtWidgets.QMessageBox.Yes, QtWidgets.QMessageBox.No)
1264 Если reply == QtWidgets.QMessageBox.Yes
1266   Защищённый блок — try
1267     Вызывает SETTINGS.CONFIG.unlink()
1268     Вызывает self.set_current_config(None)
1269     Обработчик исключения — except FileNotFoundError as e
1270       Вызывает LOGGER.error(f'menu_delete_config: {e}')
1273   Записывает в config_paths значение config.CONFIG_MGR.list_config_paths()
1275   Если config_paths
1276     Вызывает self.set_current_config(config_paths[0])
1277   Иначе
1279     Вызывает self.menu_new_config()
```

<a id="sym-2114418"></a>

## menu_update_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1281 · function

```
menu_update_settings(self)
```

AST · строки 1281–1327

```
1282 Операция — """
    Settings window
    """
1286 Записывает в settings_dialog значение SettingsDialog(SETTINGS, CONFIG)
1288 Цикл — for plugin_name in sorted(self.device_manager.available_device_plugins().keys(), key=str.lower)
1290   Записывает в device_instances значение self.device_manager.devices_of_type(plugin_name)
1292   Записывает в device_settings значение [(device.name, device.device_settings(), device.setting_overrides()) for device in device_instances]
1295   Записывает в plugin_cls значение self.device_manager.available_device_plugins()[plugin_name]
1297   Вызывает settings_dialog.add_section_for_plugin( plugin_name=plugin_name, plugin_cls=plugin_cls, plugin_settings=self.device_manager.plugin_settings(plugin_name), device_settings=device_settings )
1304 Вызывает settings_dialog.select_all_tab()
1306 Записывает в old_address значение SETTINGS.ADDRESS.get_value()
1309 Вызывает CONFIG.push_saving_allowed(False)
1310 Защищённый блок — try: # Show the Settings Dialog
1312   Вызывает settings_dialog.ui.exec()
1313 finally
1315   Вызывает CONFIG.pop_saving_allowed()
1317 Записывает в new_config_path значение settings_dialog.config_path()
1318 Если new_config_path != SETTINGS.CONFIG and new_config_path is not None
1319   Вызывает CONFIG.replace(new_config_path)
1320   Записывает в SETTINGS.CONFIG значение new_config_path
1321   Вызывает SETTINGS.save()
1322 Если old_address != SETTINGS.ADDRESS.get_value() or SETTINGS.TRANSPORT_PATH.get_value()
1323   Вызывает SETTINGS.save()
1325 Вызывает self.osc_restart_check(old_address)
1327 Вызывает CONFIG.save()
```

<a id="sym-2114419"></a>

## osc_restart_check

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1329 · function

```
osc_restart_check(self, old_address)
```

AST · строки 1329–1334

```
1330 Если old_address != SETTINGS.ADDRESS.get_value()
1331   Вызывает self.osc_server.close()
1332   Возвращает self.osc_server.launch(SETTINGS.ADDRESS.get_value(), CONFIG.OSC_SERVER_PORT.get_value())
1333 Иначе
1334   Возвращает True
```

<a id="sym-2114420"></a>

## clear_log_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1336 · function

```
clear_log_button_clicked(self)
```

AST · строки 1336–1338

```
1337 Операция — ''' Called when the "Clear" button of the log window is clicked'''
1338 Вызывает self.window.base_console.clear()
```

<a id="sym-2114421"></a>

## sync_all_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1340 · function

```
sync_all_button_clicked(self)
```

AST · строки 1340–1344

```
1341 Если not CONFIG.P4_ENABLED.get_value()
1342   Завершает вызов без значения
1344 Вызывает self._sync_build_all(do_sync=True, do_build=False)
```

<a id="sym-2114422"></a>

## build_all_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1346 · function

```
build_all_button_clicked(self)
```

AST · строки 1346–1347

```
1347 Вызывает self._sync_build_all(do_sync=False, do_build=True)
```

<a id="sym-2114423"></a>

## sync_and_build_all_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1349 · function

```
sync_and_build_all_button_clicked(self)
```

AST · строки 1349–1353

```
1350 Если not CONFIG.P4_ENABLED.get_value()
1351   Завершает вызов без значения
1353 Вызывает self._sync_build_all(do_sync=True, do_build=True)
```

<a id="sym-2114424"></a>

## _sync_build_all

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1355 · function

```
_sync_build_all(self, *, do_sync: bool, do_build: bool)
```

AST · строки 1355–1395

```
1356 Записывает в actions_str значение ' and '.join(filter( None, ['sync' if do_sync else '', 'build' if do_build else '']))
1359 Обновляет workspace_to_device_map операцией : dict[str, Device] = с {}
1361 Цикл — for device in self.device_list_widget.devices()
1362   Записывает в can_sync значение device.widget.can_sync()
1363   Записывает в can_build значение device.widget.can_build()
1365   Если (do_sync and not can_sync) or (do_build and not can_build)
1366     Переходит к следующей итерации — continue
1368   Записывает в engine_workspace значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value(device.name).casefold()
1369   Записывает в project_workspace значение CONFIG.PROJECT_WORKSPACE.get_value(device.name).casefold()
1371   Записывает в workspaces значение [ws for ws in [engine_workspace, project_workspace] if ws]
1373   Если len(workspaces) == 0
1374     Вызывает LOGGER.info(f'Skipping {actions_str} for {device.name} because it has empty workspaces')
1375     Переходит к следующей итерации — continue
1377   Записывает в already_queued значение False
1378   Цикл — for workspace in workspaces
1379     Если existing_device := workspace_to_device_map.get(workspace)
1380       Вызывает LOGGER.info(f'Skipping {actions_str} for {device.name} ' f'because {existing_device.name} is already ' 'queued using the same workspace')
1383       Записывает в already_queued значение True
1384       Переходит к следующей итерации — continue
1386     Записывает в workspace_to_device_map[workspace] значение device
1388   Если already_queued
1389     Переходит к следующей итерации — continue
1391   Если do_sync
1392     Вызывает device.widget.sync_button_clicked()
1394   Если do_build
1395     Вызывает device.widget.build_button_clicked()
```

<a id="sym-2114425"></a>

## refresh_project_cl_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1397 · function

```
refresh_project_cl_button_clicked(self)
```

AST · строки 1397–1398

```
1398 Вызывает self.p4_refresh_project_cl()
```

<a id="sym-2114426"></a>

## refresh_engine_cl_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1400 · function

```
refresh_engine_cl_button_clicked(self)
```

AST · строки 1400–1401

```
1401 Вызывает self.p4_refresh_engine_cl()
```

<a id="sym-2114427"></a>

## connect_all_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1403 · function

```
connect_all_button_clicked(self, button_state)
```

AST · строки 1403–1405

```
1404 Записывает в devices значение self.device_manager.devices()
1405 Вызывает self.set_device_connection_state(devices, button_state)
```

<a id="sym-2114428"></a>

## launch_all_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1407 · function

```
launch_all_button_clicked(self, button_state)
```

AST · строки 1407–1423

```
1408 Записывает в devices значение self.device_manager.devices()
1409 Если button_state
1411   Вызывает self.set_device_launch_state(devices, button_state)
1412 Иначе
1414   Записывает в devices_by_type значение {}
1415   Цикл — for device in devices
1416     Записывает в device_type значение type(device)
1417     Если device_type not in devices_by_type
1418       Записывает в devices_by_type[device_type] значение []
1419     Вызывает devices_by_type[device_type].append(device)
1422   Цикл — for device_class, device_list in devices_by_type.items()
1423     Вызывает device_class.close_all_devices(device_list)
```

<a id="sym-2114429"></a>

## settings_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1425 · function

```
settings_button_clicked(self, button_state)
```

AST · строки 1425–1426

```
1426 Вызывает self.menu_update_settings()
```

<a id="sym-2114430"></a>

## set_device_launch_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1428 · function

```
set_device_launch_state(self, devices, launch_state)
```

AST · строки 1428–1438

```
1429 Цикл — for device in devices
1430   Защищённый блок — try
1431     Записывает в open_button значение device.widget.open_button
1432     Если open_button.isEnabled()
1433       Если launch_state
1434         Вызывает device.widget._open()
1435       Иначе, если open_button.isChecked()
1436         Вызывает device.widget._close()
1437     Обработчик исключения — except Exception
1438       Операция — pass
```

<a id="sym-2114431"></a>

## set_device_connection_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1440 · function

```
set_device_connection_state(self, devices, connection_state)
```

AST · строки 1440–1448

```
1441 Цикл — for device in devices
1442   Защищённый блок — try
1443     Если connection_state
1444       Вызывает device.widget._connect()
1445     Иначе
1446       Вызывает device.widget._disconnect()
1447     Обработчик исключения — except Exception
1448       Операция — pass
```

<a id="sym-2114432"></a>

## recording_manager_saved

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1451 · function

```
recording_manager_saved(self, recording)
```

AST · строки 1451–1455

```
1452 Операция — """
    When the RecordingManager saves a recording
    """
1455 Операция — pass
```

<a id="sym-2114433"></a>

## transport_queue_resume

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1461 · function

```
transport_queue_resume(self)
```

AST · строки 1461–1485

```
1463 Если self._is_recording
1464   Завершает вызов без значения
1467 Если self.transport_queue.active_queue_full()
1468   Завершает вызов без значения
1470 Цикл — for _, transport_job in self.transport_queue.transport_jobs.items(): # Do not transport if the device is disconnected
1472   Записывает в device значение self.device_manager.device_with_name(transport_job.device_name)
1473   Если device.status < DeviceStatus.OPEN
1474     Переходит к следующей итерации — continue
1477   Если transport_job.transport_status != recording.TransportStatus.READY_FOR_TRANSPORT
1478     Переходит к следующей итерации — continue
1481   Вызывает self.transport_queue.run_transport_job(transport_job, device)
1484   Если self.transport_queue.active_queue_full()
1485     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2114434"></a>

## transport_queue_job_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1488 · function

```
transport_queue_job_finished(self, transport_job)
```

AST · строки 1488–1497

```
1489 Операция — """
    When the TransportQueue finished a job
    """
1492 Вызывает LOGGER.debug(f'transport_queue_job_finished {transport_job.job_name}')
1493 Операция — '''
    # If the device is connected, set that status as READY_FOR_TRANSPORT
    transport_job.transport_status = recording.TransportStatus.READY_FOR_TRANSPORT
    #transport_queue_job_added
    '''
```

<a id="sym-2114435"></a>

## transport_queue_job_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1500 · function

```
transport_queue_job_started(self, transport_job)
```

AST · строки 1500–1505

```
1501 Операция — """
    When the TransportQueue is ready to transport a new job
    Grab the device and send it back to the transport queue
    """
1505 Вызывает LOGGER.debug('transport_queue_job_started')
```

<a id="sym-2114436"></a>

## device_added

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1508 · function

```
device_added(self, device)
```

AST · строки 1508–1525

```
1509 Операция — """
    When a new device is added to the DeviceManger, connect its signals
    """
1512 Вызывает device.device_qt_handler.signal_device_connect_failed.connect(self.device_connect_failed, QtCore.Qt.QueuedConnection)
1513 Вызывает device.device_qt_handler.signal_device_client_disconnected.connect(self.device_client_disconnected, QtCore.Qt.QueuedConnection)
1514 Вызывает device.device_qt_handler.signal_device_project_changelist_changed.connect(self.device_project_changelist_changed, QtCore.Qt.QueuedConnection)
1515 Вызывает device.device_qt_handler.signal_device_engine_changelist_changed.connect(self.device_engine_changelist_changed, QtCore.Qt.QueuedConnection)
1516 Вызывает device.device_qt_handler.signal_device_built_changelist_changed.connect(self.device_built_changelist_changed, QtCore.Qt.QueuedConnection)
1517 Вызывает device.device_qt_handler.signal_device_status_changed.connect(self.device_status_changed, QtCore.Qt.QueuedConnection)
1518 Вызывает device.device_qt_handler.signal_device_sync_failed.connect(self.device_sync_failed, QtCore.Qt.QueuedConnection)
1519 Вызывает device.device_qt_handler.signal_device_is_recording_device_changed.connect(self.device_is_recording_device_changed, QtCore.Qt.QueuedConnection)
1520 Вызывает device.device_qt_handler.signal_device_build_update.connect(self.device_build_update, QtCore.Qt.QueuedConnection)
1521 Вызывает device.device_qt_handler.signal_device_sync_update.connect(self.device_sync_update, QtCore.Qt.QueuedConnection)
1522 Вызывает device.device_qt_handler.signal_device_package_update.connect(self.device_package_update, QtCore.Qt.QueuedConnection)
1525 Вызывает self.device_list_widget.add_device_widget(device)
```

<a id="sym-2114437"></a>

## register_device_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1528 · function

```
register_device_widget(self, device_widget)
```

AST · строки 1528–1560

```
1529 Операция — """
    When a new DeviceWidget is added, connect all the signals
    """
1532 Вызывает device_widget.signal_device_widget_connect.connect(self.device_widget_connect)
1533 Вызывает device_widget.signal_device_widget_disconnect.connect(self.device_widget_disconnect)
1534 Вызывает device_widget.signal_device_widget_open.connect(self.device_widget_open)
1535 Вызывает device_widget.signal_device_widget_close.connect(self.device_widget_close)
1536 Вызывает device_widget.signal_device_widget_sync.connect(self.device_widget_sync)
1537 Вызывает device_widget.signal_device_widget_build.connect(self.device_widget_build)
1538 Если hasattr(device_widget, 'signal_device_widget_fill_ddc')
1539   Вызывает device_widget.signal_device_widget_fill_ddc.connect(self.device_widget_fill_ddc)
1540 Вызывает device_widget.signal_device_widget_trigger_start_toggled.connect(self.device_widget_trigger_start_toggled)
1541 Вызывает device_widget.signal_device_widget_trigger_stop_toggled.connect(self.device_widget_trigger_stop_toggled)
1544 Защищённый блок — try
1545   Вызывает device_widget.signal_device_widget_toggle_display.connect(self.device_widget_toggle_display)
1546   Обработчик исключения — except
1547     Операция — pass
1550 Защищённый блок — try
1551   Вызывает device_widget.signal_device_widget_play.connect(self.device_widget_play)
1552   Вызывает device_widget.signal_device_widget_stop.connect(self.device_widget_stop)
1553   Обработчик исключения — except
1554     Операция — pass
1556 Защищённый блок — try
1557   Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1558   Вызывает device.device_widget_registered(device_widget)
1559   Обработчик исключения — except
1560     Вызывает LOGGER.error(f'Could not find device with hash {device_widget.device_hash} when registering its widget')
```

<a id="sym-2114438"></a>

## device_widget_toggle_display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1562 · function

```
device_widget_toggle_display(self, device_widget)
```

AST · строки 1562–1564

```
1563 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1564 Вызывает device.toggle_display()
```

<a id="sym-2114439"></a>

## on_all_plugin_devices_connect_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1566 · function

```
on_all_plugin_devices_connect_toggled(self, plugin_name, button_state)
```

AST · строки 1566–1568

```
1567 Записывает в devices значение self.device_manager.devices_of_type(plugin_name)
1568 Вызывает self.set_device_connection_state(devices, button_state)
```

<a id="sym-2114440"></a>

## on_all_plugin_devices_open_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1570 · function

```
on_all_plugin_devices_open_toggled(self, plugin_name, button_state)
```

AST · строки 1570–1578

```
1571 Записывает в devices значение self.device_manager.devices_of_type(plugin_name)
1574 Если not button_state and devices
1575   Записывает в device_class значение type(devices[0])
1576   Вызывает device_class.close_all_devices(devices)
1577 Иначе
1578   Вызывает self.set_device_launch_state(devices, button_state)
```

<a id="sym-2114441"></a>

## multiuser_session_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1580 · function

```
multiuser_session_name(self)
```

AST · строки 1580–1581

```
1581 Возвращает self._multiuser_session_name
```

<a id="sym-2114442"></a>

## on_multiuser_session_lineEdit_editingFinished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1583 · function

```
on_multiuser_session_lineEdit_editingFinished(self)
```

AST · строки 1583–1585

```
1584 Записывает в text значение self.window.multiuser_session_lineEdit.text()
1585 Вызывает self.set_multiuser_session_name(text)
```

<a id="sym-2114443"></a>

## _on_take_value_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1587 · function

```
_on_take_value_changed(self, value)
```

AST · строки 1587–1591

```
1588 Операция — ''' This is called when value actually changes (typed input or button clicks)
    '''
1590 Если value != self._take
1591   Вызывает self._set_take(value)
```

<a id="sym-2114444"></a>

## on_multiuser_session_inc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1593 · function

```
on_multiuser_session_inc(self)
```

AST · строки 1593–1620

```
1594 Операция — '''
    Increment the session name by 1, or generate default if empty.
    '''
1597 Записывает в current_name значение self.multiuser_session_name()
1600 Если not current_name or current_name.strip() == ''
1601   Записывает в new_session_name значение CONFIG.default_mu_session_name()
1602   Вызывает self.set_multiuser_session_name(new_session_name)
1603   Завершает вызов без значения
1606 Записывает в match значение re.search(r'\d+$', current_name)
1607 Записывает в basename значение current_name
1608 Записывает в num_as_int значение 1
1609 Записывает в padding значение 0
1610 Если match is not None
1611   Записывает в num_as_str значение match.group()
1612   Записывает в basename значение str.join(num_as_str, current_name.split(num_as_str)[:-1])
1613   Защищённый блок — try
1614     Записывает в num_as_int значение int(num_as_str) + 1
1615     Записывает в padding значение len(num_as_str)
1616     Обработчик исключения — except ValueError: # Do not treat value conversion as an error it will just refer back to default value.
1618       Операция — pass
1619 Записывает в new_num значение f'{num_as_int}'.zfill(padding)
1620 Вызывает self.set_multiuser_session_name(f'{basename}{new_num}')
```

<a id="sym-2114445"></a>

## set_multiuser_session_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1622 · function

```
set_multiuser_session_name(self, value)
```

AST · строки 1622–1633

```
1625 Записывает в value значение value.replace(' ', '_')
1627 Записывает в self._multiuser_session_name значение value
1629 Если self.window.multiuser_session_lineEdit.text() != value
1630   Вызывает self.window.multiuser_session_lineEdit.setText(value)
1632 Если value != CONFIG.MUSERVER_SESSION_NAME.get_value()
1633   Вызывает CONFIG.MUSERVER_SESSION_NAME.update_value(value)
```

<a id="sym-2114446"></a>

## shoot

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1636 · function

```
shoot(self)
```

AST · строки 1636–1637

```
1637 Возвращает self._shoot
```

<a id="sym-2114447"></a>

## shoot

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1640 · function

```
shoot(self, value)
```

AST · строки 1640–1641

```
1641 Записывает в self._shoot значение value
```

<a id="sym-2114448"></a>

## sequence

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1644 · function

```
sequence(self)
```

AST · строки 1644–1645

```
1645 Возвращает self._sequence
```

<a id="sym-2114449"></a>

## sequence

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1648 · function

```
sequence(self, value)
```

AST · строки 1648–1649

```
1649 Вызывает self._set_sequence(value)
```

<a id="sym-2114450"></a>

## _set_sequence

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1651 · function

```
_set_sequence(self, value)
```

AST · строки 1651–1656

```
1652 Записывает в self._sequence значение value
1653 Вызывает self.window.sequence_line_edit.setText(value)
1656 Записывает в self.take значение 1
```

<a id="sym-2114451"></a>

## slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1659 · function

```
slate(self)
```

AST · строки 1659–1660

```
1660 Возвращает self._slate
```

<a id="sym-2114452"></a>

## slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1663 · function

```
slate(self, value)
```

AST · строки 1663–1664

```
1664 Вызывает self._set_slate(value, reset_take=False)
```

<a id="sym-2114453"></a>

## _set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1666 · function

```
_set_slate(self, value, exclude_addresses=[], reset_take=True)
```

AST · строки 1666–1690

```
1667 Операция — """
    Internal setter that allows exclusion of addresses
    """
1671 Если value == ''
1672   Завершает вызов без значения
1674 Если self._slate == value
1675   Завершает вызов без значения
1677 Записывает в self._slate значение value
1678 Записывает в SETTINGS.CURRENT_SLATE значение value
1679 Вызывает SETTINGS.save()
1682 Если reset_take
1683   Записывает в self.take значение 1
1686 Если self.window.slate_line_edit.text() != self._slate
1687   Вызывает self.window.slate_line_edit.setText(self._slate)
1689 Записывает в thread значение threading.Thread(target=self._set_slate_all_devices, args=[value], kwargs={'exclude_addresses':exclude_addresses})
1690 Вызывает thread.start()
```

<a id="sym-2114454"></a>

## _set_slate_all_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1692 · function

```
_set_slate_all_devices(self, value, exclude_addresses=[])
```

AST · строки 1692–1704

```
1693 Операция — """
    Tell all devices the new slate
    """
1696 Цикл — for device in self.device_manager.devices()
1697   Если device.address in exclude_addresses
1698     Переходит к следующей итерации — continue
1701   Если device.is_disconnected
1702     Переходит к следующей итерации — continue
1704   Вызывает device.set_slate(self._slate)
```

<a id="sym-2114455"></a>

## take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1707 · function

```
take(self)
```

AST · строки 1707–1708

```
1708 Возвращает self._take
```

<a id="sym-2114456"></a>

## take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1711 · function

```
take(self, value)
```

AST · строки 1711–1712

```
1712 Вызывает self._set_take(value)
```

<a id="sym-2114457"></a>

## _set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1714 · function

```
_set_take(self, value, exclude_addresses=[])
```

AST · строки 1714–1741

```
1715 Операция — """
    Internal setter that allows exclusion of addresses
    """
1718 Записывает в requested_take значение value
1722 Цикл с условием — while not self.recording_manager.slate_take_available(self._sequence, self._slate, requested_take)
1723   Обновляет requested_take операцией += с 1
1725 Если requested_take == value == self._take
1726   Завершает вызов без значения
1728 Если requested_take != value
1729   Вызывает LOGGER.warning(f'Slate: "{self._slate}" Take: "{value}" have already been used. Auto incremented up to take: "{requested_take}"')
1731   Записывает в exclude_addresses значение []
1733 Записывает в self._take значение requested_take
1734 Записывает в SETTINGS.CURRENT_TAKE значение value
1735 Вызывает SETTINGS.save()
1737 Если self.window.take_spin_box.value() != self._take
1738   Вызывает self.window.take_spin_box.setValue(self._take)
1740 Записывает в thread значение threading.Thread(target=self._set_take_all_devices, args=[value], kwargs={'exclude_addresses':exclude_addresses})
1741 Вызывает thread.start()
```

<a id="sym-2114458"></a>

## _set_take_all_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1743 · function

```
_set_take_all_devices(self, value, exclude_addresses=[])
```

AST · строки 1743–1756

```
1744 Операция — """
    Tell all devices the new take
    """
1748 Цикл — for device in self.device_manager.devices(): # Do not send updates to disconnected devices
1750   Если device.is_disconnected
1751     Переходит к следующей итерации — continue
1753   Если device.address in exclude_addresses
1754     Переходит к следующей итерации — continue
1756   Вызывает device.set_take(self._take)
```

<a id="sym-2114459"></a>

## description

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1759 · function

```
description(self)
```

AST · строки 1759–1760

```
1760 Возвращает self._description
```

<a id="sym-2114460"></a>

## description

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1763 · function

```
description(self, value)
```

AST · строки 1763–1764

```
1764 Записывает в self._description значение f'{self.level} {self.slate} {self.take}\nvalue'
```

<a id="sym-2114461"></a>

## level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1767 · function

```
level(self)
```

AST · строки 1767–1768

```
1768 Возвращает self._level
```

<a id="sym-2114462"></a>

## level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1771 · function

```
level(self, value)
```

AST · строки 1771–1772

```
1772 Вызывает self._set_level(value)
```

<a id="sym-2114463"></a>

## _on_selected_level_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1774 · function

```
_on_selected_level_changed(self, index: int)
```

AST · строки 1774–1776

```
1775 Записывает в full_map_path значение self._get_level_from_combo_box(index)
1776 Вызывает self._set_level(full_map_path)
```

<a id="sym-2114464"></a>

## _get_level_from_combo_box

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1778 · function

```
_get_level_from_combo_box(self, index: int)
```

AST · строки 1778–1780

```
1780 Возвращает self.level_combo_box.itemData(index)
```

<a id="sym-2114465"></a>

## _set_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1782 · function

```
_set_level(self, value)
```

AST · строки 1782–1797

```
1783 Операция — ''' Called when level dropdown text changes
    '''
1785 Записывает в self._level значение value
1787 Если CONFIG.CURRENT_LEVEL != value
1788   Записывает в CONFIG.CURRENT_LEVEL значение value
1789   Вызывает CONFIG.save()
1791 Если self.level_combo_box.currentText() != self._level
1792   Цикл — for index in range(self.level_combo_box.count())
1793     Если self._get_level_from_combo_box(index) == self._level
1794       Вызывает self.level_combo_box.blockSignals(True)
1795       Вызывает self.level_combo_box.setCurrentIndex(index)
1796       Вызывает self.level_combo_box.blockSignals(False)
1797       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2114466"></a>

## project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1800 · function

```
project_changelist(self)
```

AST · строки 1800–1801

```
1801 Возвращает self._project_changelist
```

<a id="sym-2114467"></a>

## project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1804 · function

```
project_changelist(self, value)
```

AST · строки 1804–1805

```
1805 Вызывает self._set_project_changelist(value)
```

<a id="sym-2114468"></a>

## _set_project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1807 · function

```
_set_project_changelist(self, value)
```

AST · строки 1807–1820

```
1808 Записывает в self._project_changelist значение value
1810 Если self.window.project_cl_combo_box.currentText() != self._project_changelist
1811   Вызывает self.window.project_cl_combo_box.setCurrentText(self._project_changelist)
1814 Цикл — for device in self.device_manager.devices()
1815   Если device.project_changelist
1816     Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1817     Вызывает device_widget.update_project_changelist( required_cl=self.project_changelist if self.project_changelist != EMPTY_SYNC_ENTRY else None, current_device_cl=device.project_changelist )
```

<a id="sym-2114469"></a>

## engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1823 · function

```
engine_changelist(self)
```

AST · строки 1823–1824

```
1824 Возвращает self._engine_changelist
```

<a id="sym-2114470"></a>

## engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1827 · function

```
engine_changelist(self, value)
```

AST · строки 1827–1828

```
1828 Вызывает self._set_engine_changelist(value)
```

<a id="sym-2114471"></a>

## _set_engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1830 · function

```
_set_engine_changelist(self, changelist_value)
```

AST · строки 1830–1843

```
1831 Записывает в self._engine_changelist значение changelist_value
1833 Если self.window.engine_cl_combo_box.currentText() != self._engine_changelist
1834   Вызывает self.window.engine_cl_combo_box.setCurrentText(self._engine_changelist)
1837 Цикл — for device in self.device_manager.devices()
1838   Если device.engine_changelist
1839     Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1840     Вызывает device_widget.update_engine_changelist( required_cl=self.engine_changelist if self.engine_changelist != EMPTY_SYNC_ENTRY else None, device=device )
```

<a id="sym-2114472"></a>

## device_widget_connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1846 · function

```
device_widget_connect(self, device_widget)
```

AST · строки 1846–1854

```
1847 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1848 Если not device
1849   Завершает вызов без значения
1851 Если device.device_type == 'LiveLinkFace'
1852   Записывает в device.look_for_device значение True
1853 Иначе
1854   Вызывает device.connect_listener()
```

<a id="sym-2114473"></a>

## device_connect_failed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1857 · function

```
device_connect_failed(self, device)
```

AST · строки 1857–1865

```
1858 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1860 Если not device_widget
1861   Завершает вызов без значения
1863 Вызывает device_widget._disconnect()
1865 Вызывает LOGGER.warning(f'{device.name}: Could not connect to device')
```

<a id="sym-2114474"></a>

## device_widget_disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1868 · function

```
device_widget_disconnect(self, device_widget)
```

AST · строки 1868–1876

```
1869 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1870 Если not device
1871   Завершает вызов без значения
1873 Если device.device_type == 'LiveLinkFace'
1874   Записывает в device.look_for_device значение False
1875 Иначе
1876   Вызывает device.disconnect_listener()
```

<a id="sym-2114475"></a>

## device_client_disconnected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1879 · function

```
device_client_disconnected(self, device)
```

AST · строки 1879–1883

```
1880 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1882 Вызывает device_widget._disconnect()
1883 Вызывает LOGGER.warning(f'{device.name}: Client disconnected')
```

<a id="sym-2114476"></a>

## device_widget_open

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1886 · function

```
device_widget_open(self, device_widget)
```

AST · строки 1886–1889

```
1887 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1889 Вызывает device.launch(self.level)
```

<a id="sym-2114477"></a>

## device_widget_close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1892 · function

```
device_widget_close(self, device_widget)
```

AST · строки 1892–1894

```
1893 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1894 Вызывает device.close(force=True)
```

<a id="sym-2114478"></a>

## device_widget_sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1897 · function

```
device_widget_sync(self, device_widget)
```

AST · строки 1897–1914

```
1898 Если not CONFIG.P4_ENABLED.get_value()
1899   Завершает вызов без значения
1900 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1901 Записывает в project_cl значение None if self.project_changelist == EMPTY_SYNC_ENTRY else self.project_changelist
1902 Записывает в engine_cl значение None if self.engine_changelist == EMPTY_SYNC_ENTRY else self.engine_changelist
1904 Записывает в workspace значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value(device.name)
1905 Записывает в project_workspace значение CONFIG.PROJECT_WORKSPACE.get_value(device.name)
1909 Если project_cl and project_workspace and (project_workspace != workspace)
1910   Записывает в puuid значение device.sync(engine_cl=engine_cl, project_cl=None)
1911   Вызывает device.sync(engine_cl=None, project_cl=project_cl, puuid_dependency=puuid)
1912 Иначе
1914   Вызывает device.sync(engine_cl, project_cl)
```

<a id="sym-2114479"></a>

## device_widget_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1917 · function

```
device_widget_build(self, device_widget)
```

AST · строки 1917–1919

```
1918 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1919 Вызывает device.build()
```

<a id="sym-2114480"></a>

## device_widget_fill_ddc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1922 · function

```
device_widget_fill_ddc(self, device_widget, current_level_only)
```

AST · строки 1922–1924

```
1923 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1924 Вызывает device.fill_derived_data_cache(current_level_only)
```

<a id="sym-2114481"></a>

## device_widget_play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1927 · function

```
device_widget_play(self, device_widget)
```

AST · строки 1927–1929

```
1928 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1929 Вызывает device.play()
```

<a id="sym-2114482"></a>

## device_widget_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1932 · function

```
device_widget_stop(self, device_widget)
```

AST · строки 1932–1934

```
1933 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
1934 Вызывает device.stop()
```

<a id="sym-2114483"></a>

## device_sync_failed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1937 · function

```
device_sync_failed(self, device)
```

AST · строки 1937–1940

```
1940 Операция — pass
```

<a id="sym-2114484"></a>

## device_build_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1943 · function

```
device_build_update(self, device, step, percent)
```

AST · строки 1943–1945

```
1944 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1945 Вызывает device_widget.update_build_status(device, step, percent)
```

<a id="sym-2114485"></a>

## device_sync_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1948 · function

```
device_sync_update(self, device, progress)
```

AST · строки 1948–1950

```
1949 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1950 Вызывает device_widget.update_sync_status(device, progress)
```

<a id="sym-2114486"></a>

## device_package_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1953 · function

```
device_package_update(self, device, step, percent)
```

AST · строки 1953–1955

```
1954 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1955 Вызывает device_widget.update_package_status(device, step, percent)
```

<a id="sym-2114487"></a>

## device_project_changelist_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1958 · function

```
device_project_changelist_changed(self, device)
```

AST · строки 1958–1969

```
1959 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1960 Вызывает device_widget.update_project_changelist( required_cl=self.project_changelist if self.project_changelist != EMPTY_SYNC_ENTRY else None, current_device_cl=device.project_changelist )
1965 Записывает в cl значение device.project_changelist
1966 Записывает в address значение device.address
1967 Цикл — for device in self.device_manager.devices()
1968   Если device.address == address and device.project_changelist and device.project_changelist != cl
1969     Записывает в device.project_changelist значение cl
```

<a id="sym-2114488"></a>

## device_engine_changelist_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1972 · function

```
device_engine_changelist_changed(self, device)
```

AST · строки 1972–1983

```
1973 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1974 Вызывает device_widget.update_engine_changelist( required_cl=self.engine_changelist if self.engine_changelist != EMPTY_SYNC_ENTRY else None, device=device )
1979 Записывает в cl значение device.engine_changelist
1980 Записывает в address значение device.address
1981 Цикл — for device in self.device_manager.devices()
1982   Если device.address == address and device.engine_changelist and device.engine_changelist != cl
1983     Записывает в device.engine_changelist значение cl
```

<a id="sym-2114489"></a>

## device_built_changelist_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1986 · function

```
device_built_changelist_changed(self, device)
```

AST · строки 1986–1988

```
1987 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
1988 Вызывает device_widget.update_build_info(device)
```

<a id="sym-2114490"></a>

## device_status_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 1991 · function

```
device_status_changed(self, device, previous_status)
```

AST · строки 1991–2010

```
1993 Вызывает device.widget.update_status(device.status, previous_status, device)
1995 Записывает в devices значение self.device_manager.devices_of_type(device.device_type)
1996 Вызывает self.device_list_widget.update_category_status(device.category_name, devices)
1997 Вызывает self.update_connect_and_open_button_states()
1999 Если previous_status != device.status
2000   Вызывает LOGGER.debug(f'{device.name}: device status change: {device.status.name}')
2002 Если previous_status == DeviceStatus.RECORDING and device.status >= DeviceStatus.OPEN
2003   Вызывает self.device_record_stop_confirm(device)
2004 Иначе, если previous_status == DeviceStatus.READY and device.status >= DeviceStatus.RECORDING
2005   Вызывает self.device_record_start_confirm(device)
2008 Если previous_status <= DeviceStatus.OPEN and device.status >= DeviceStatus.READY
2009   Вызывает device.set_take(self.take)
2010   Вызывает device.set_slate(self.slate)
```

<a id="sym-2114491"></a>

## update_connect_and_open_button_states

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2012 · function

```
update_connect_and_open_button_states(self)
```

AST · строки 2012–2020

```
2013 Операция — """ Refresh states of connect-all and start-all buttons. """
2014 Обновляет connect_checked, connect_enabled, open_checked, open_enabled операцией = \ с self.device_list_widget.get_connect_and_open_all_button_states()
2017 Вызывает self.update_connect_all_button_state(checked=connect_checked, enabled=connect_enabled)
2019 Вызывает self.update_start_all_button_state(checked=open_checked, enabled=open_enabled)
```

<a id="sym-2114492"></a>

## update_connect_all_button_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2022 · function

```
update_connect_all_button_state(self, checked, enabled)
```

AST · строки 2022–2029

```
2023 Операция — """ Refresh state of connect-all button. """
2024 Вызывает self.window.connect_all_button.setChecked(checked)
2025 Вызывает self.window.connect_all_button.setEnabled(enabled)
2026 Если checked
2027   Вызывает self.window.connect_all_button.setToolTip("Disconnect all connected devices")
2028 Иначе
2029   Вызывает self.window.connect_all_button.setToolTip("Connect all devices")
```

<a id="sym-2114493"></a>

## update_start_all_button_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2031 · function

```
update_start_all_button_state(self, checked, enabled)
```

AST · строки 2031–2038

```
2032 Операция — """ Refresh state of start-all button. """
2033 Вызывает self.window.launch_all_button.setChecked(checked)
2034 Вызывает self.window.launch_all_button.setEnabled(enabled)
2035 Если checked
2036   Вызывает self.window.launch_all_button.setToolTip("Stop all running devices")
2037 Иначе
2038   Вызывает self.window.launch_all_button.setToolTip("Start all connected devices")
```

<a id="sym-2114494"></a>

## device_is_recording_device_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2041 · function

```
device_is_recording_device_changed(self, device, is_recording_device)
```

AST · строки 2041–2046

```
2042 Операция — """
    When the is_recording_device bool changes, fresh the device status to force the repositioning
    of the device in the UI
    """
2046 Вызывает self.device_status_changed(device, DeviceStatus.OPEN)
```

<a id="sym-2114495"></a>

## device_record_start_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2048 · function

```
device_record_start_confirm(self, device)
```

AST · строки 2048–2052

```
2049 Операция — """
    Callback when the device has started recording
    """
2052 Вызывает LOGGER.info(f'{device.name}: Recording started')
```

<a id="sym-2114496"></a>

## device_record_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2054 · function

```
device_record_stop_confirm(self, device)
```

AST · строки 2054–2085

```
2055 Операция — """
    Callback when the device has stopped recording
    """
2058 Вызывает LOGGER.info(f'{device.name}: Recording stopped')
2060 Записывает в latest_recording значение self.recording_manager.latest_recording
2061 Записывает в device_recording значение device.get_device_recording()
2064 Вызывает self.recording_manager.add_device_to_recording(device_recording, latest_recording)
2065 Операция — '''
    # TransportJob
    # If the device produces transport paths, create a transport job
    paths = device.transport_paths(device_recording)
    if not paths:
        return

    # If the status is not on device, do not create jobs
    if device_recording.status != recording.RecordingStatus.ON_DEVICE:
        return

    device_name = device_recording.device_name
    slate = latest_recording.slate
    take = latest_recording.take
    date = latest_recording.date
    job_name = self.transport_queue.job_name(slate, take, device_name)

    # Create a transport job
    transport_job = recording.TransportJob(job_name, device_name, slate, take, date, paths)
    self.transport_queue.add_transport_job(transport_job)
    '''
```

<a id="sym-2114497"></a>

## device_widget_trigger_start_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2088 · function

```
device_widget_trigger_start_toggled(self, device_widget, value)
```

AST · строки 2088–2090

```
2089 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
2090 Записывает в device.trigger_start значение value
```

<a id="sym-2114498"></a>

## device_widget_trigger_stop_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2093 · function

```
device_widget_trigger_stop_toggled(self, device_widget, value)
```

AST · строки 2093–2095

```
2094 Записывает в device значение self.device_manager.device_with_hash(device_widget.device_hash)
2095 Записывает в device.trigger_stop значение value
```

<a id="sym-2114499"></a>

## _console_pipe

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2097 · function

```
_console_pipe(self, msg)
```

AST · строки 2097–2107

```
2098 Операция — """
    Pipes the emiting message from the QtHandler to the base_console widget.
    Scrolls on each emit signal.
    :param msg: This is a built in event, QT Related, not given.
    """
2103 Если self.window
2104   Вызывает self.window.base_console.appendHtml(msg)
2106 Если self.logger_autoscroll
2107   Вызывает self.logger_scroll_to_end()
```

<a id="sym-2114500"></a>

## logger_scroll_to_end

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2109 · function

```
logger_scroll_to_end(self)
```

AST · строки 2109–2113

```
2111 Если self.window
2112   Вызывает self.window.base_console.moveCursor(QtGui.QTextCursor.End)
2113   Вызывает self.window.base_console.moveCursor(QtGui.QTextCursor.StartOfLine)
```

<a id="sym-2114501"></a>

## logger_level_comboBox_currentTextChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2116 · function

```
logger_level_comboBox_currentTextChanged(self)
```

AST · строки 2116–2126

```
2117 Записывает в value значение self.window.logger_level_comboBox.currentText()
2119 Если value == 'Message'
2120   Вызывает switchboard_logging.QT_HANDLER.setLevel(switchboard_logging.SBLevels.MESSAGE)
2121 Иначе, если value == 'OSC'
2122   Вызывает switchboard_logging.QT_HANDLER.setLevel(switchboard_logging.SBLevels.OSC)
2123 Иначе, если value == 'Debug'
2124   Вызывает switchboard_logging.QT_HANDLER.setLevel(logging.DEBUG)
2125 Иначе
2126   Вызывает switchboard_logging.QT_HANDLER.setLevel(logging.INFO)
```

<a id="sym-2114502"></a>

## logger_autoscroll_stateChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2128 · function

```
logger_autoscroll_stateChanged(self, value)
```

AST · строки 2128–2133

```
2129 Если QtCore.Qt.CheckState(value) == QtCore.Qt.Checked
2130   Записывает в self.logger_autoscroll значение True
2131   Вызывает self.logger_scroll_to_end()
2132 Иначе
2133   Записывает в self.logger_autoscroll значение False
```

<a id="sym-2114503"></a>

## logger_wrap_stateChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2135 · function

```
logger_wrap_stateChanged(self, value)
```

AST · строки 2135–2142

```
2136 Если QtCore.Qt.CheckState(value) == QtCore.Qt.Checked
2137   Вызывает self.window.base_console.setLineWrapMode(QtWidgets.QPlainTextEdit.LineWrapMode.WidgetWidth)
2138 Иначе
2139   Вызывает self.window.base_console.setLineWrapMode(QtWidgets.QPlainTextEdit.LineWrapMode.NoWrap)
2141 Если self.logger_autoscroll
2142   Вызывает self.logger_scroll_to_end()
```

<a id="sym-2114504"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2151 · function

```
__init__(self, paths: list[str], client: str | None = None)
```

AST · строки 2151–2155

```
2152 Вызывает super().__init__()
2153 Записывает в self.paths значение paths
2154 Записывает в self.client значение client
2155 Записывает в self.signals значение self.Signals()
```

<a id="sym-2114505"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2157 · function

```
run(self)
```

AST · строки 2157–2159

```
2158 Записывает в cl_desc_pairs значение p4_utils.p4_latest_changelists(self.paths, client=self.client)
2159 Вызывает self.signals.result.emit(cl_desc_pairs)
```

<a id="sym-2114506"></a>

## p4_refresh_project_cl

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2165 · function

```
p4_refresh_project_cl(self)
```

AST · строки 2165–2221

```
2166 Если not CONFIG.P4_ENABLED.get_value()
2167   Завершает вызов без значения
2169 Если self._project_cl_runnable
2170   Завершает вызов без значения
2172 Записывает в sync_method значение CONFIG.ENGINE_SYNC_METHOD.get_value()
2175 Записывает в use_ugs значение ENABLE_UGS_SUPPORT and (sync_method in (EngineSyncMethod.Sync_PCBs.value, EngineSyncMethod.Sync_From_UGS.value))
2178 Если CONFIG.P4_PROJECT_PATH.get_value() or use_ugs
2179   Вызывает self.window.project_cl_label.setEnabled(True)
2180   Вызывает self.window.project_cl_combo_box.setEnabled(True)
2181   Вызывает self.window.refresh_project_cl_button.setEnabled(True)
2182 Иначе
2183   Вызывает self.window.project_cl_label.setEnabled(False)
2184   Вызывает self.window.project_cl_combo_box.setEnabled(False)
2185   Вызывает self.window.refresh_project_cl_button.setEnabled(False)
2186   Завершает вызов без значения
2188 Записывает в client значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value()
2189 Записывает в project_client значение CONFIG.PROJECT_WORKSPACE.get_value()
2191 Если project_client
2192   Записывает в client значение project_client
2194 Если use_ugs
2195   Вызывает LOGGER.info("Using UnrealGameSync to refresh project changelists.")
2196   Если changelists := ugs_utils.latest_chagelists(Path(CONFIG.UPROJECT_PATH.get_value()), client=client)
2197     Вызывает self._on_project_changelists_refreshed(list([(cl, "") for cl in changelists]))
2198     Завершает вызов без значения
2199   Иначе
2200     Вызывает LOGGER.error("UnrealGameSync failed to get the project's latest changelists. " "Falling back to using p4 commands directly.")
2203 Вызывает LOGGER.info("Refreshing p4 project changelists")
2204 Записывает в paths значение [f'{CONFIG.P4_PROJECT_PATH.get_value()}/...']
2206 Если DeviceUnreal.ugs_config
2207   Если addpaths := DeviceUnreal.ugs_config.try_get( 'Perforce', 'AdditionalPathsToSync' )
2210     Вызывает paths.extend([f'//{client}{x}' for x in addpaths])
2213 Вызывает self.window.project_cl_combo_box.clear()
2214 Вызывает self._set_project_changelist('...')
2215 Вызывает self.window.refresh_project_cl_button.setEnabled(False)
2216 Вызывает self.window.sync_all_button.setEnabled(False)
2217 Вызывает self.window.sync_and_build_all_button.setEnabled(False)
2219 Записывает в self._project_cl_runnable значение SwitchboardDialog.ChangelistRunnable(paths, client=client)
2220 Вызывает self._project_cl_runnable.signals.result.connect(self._on_project_changelists_refreshed)
2221 Вызывает QtCore.QThreadPool.globalInstance().start(self._project_cl_runnable)
```

<a id="sym-2114507"></a>

## _on_project_changelists_refreshed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2224 · function

```
_on_project_changelists_refreshed(self, cl_desc_pairs: list[tuple[int, str]])
```

AST · строки 2224–2241

```
2225 Если self._project_cl_runnable
2226   Вызывает self._project_cl_runnable.signals.result.disconnect(self._on_project_changelists_refreshed)
2227   Записывает в self._project_cl_runnable значение None
2229 Вызывает self.window.project_cl_combo_box.clear()
2230 Вызывает self.window.refresh_project_cl_button.setEnabled(True)
2231 Записывает в no_pending_refresh значение (self._project_cl_runnable is None) and (self._engine_cl_runnable is None)
2232 Вызывает self.window.sync_all_button.setEnabled(no_pending_refresh)
2233 Вызывает self.window.sync_and_build_all_button.setEnabled(no_pending_refresh)
2235 Цикл — for (idx, (cl, desc)) in zip(count(), cl_desc_pairs)
2236   Вызывает self.window.project_cl_combo_box.addItem(str(cl))
2237   Вызывает self.window.project_cl_combo_box.setItemData(idx, desc, QtCore.Qt.ItemDataRole.ToolTipRole)
2239 Вызывает self.window.project_cl_combo_box.setCurrentIndex(0)
2240 Вызывает self.window.project_cl_combo_box.addItem(EMPTY_SYNC_ENTRY)
2241 Вызывает self.window.project_cl_combo_box.setCurrentText(self._project_changelist)
```

<a id="sym-2114508"></a>

## p4_refresh_engine_cl

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2243 · function

```
p4_refresh_engine_cl(self)
```

AST · строки 2243–2284

```
2244 Если not CONFIG.P4_ENABLED.get_value()
2245   Завершает вызов без значения
2247 Если self._engine_cl_runnable
2248   Завершает вызов без значения
2250 Вызывает self.window.engine_cl_combo_box.clear()
2252 Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
2253   Вызывает LOGGER.info("Refreshing p4 engine changelists")
2254   Вызывает self.window.engine_cl_label.setEnabled(True)
2255   Вызывает self.window.engine_cl_combo_box.setEnabled(True)
2256   Вызывает self.window.engine_cl_combo_box.setToolTip("Select changelist to sync the engine to")
2257   Вызывает self.window.refresh_engine_cl_button.setEnabled(True)
2258   Вызывает self.window.refresh_engine_cl_button.setToolTip("Click to refresh changelists")
2260   Записывает в engine_p4_path значение CONFIG.P4_ENGINE_PATH.get_value()
2261   Если engine_p4_path
2263     Вызывает self.window.engine_cl_combo_box.clear()
2264     Вызывает self._set_engine_changelist('...')
2265     Вызывает self.window.refresh_engine_cl_button.setEnabled(False)
2266     Вызывает self.window.sync_all_button.setEnabled(False)
2267     Вызывает self.window.sync_and_build_all_button.setEnabled(False)
2269     Записывает в client значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value()
2270     Записывает в self._engine_cl_runnable значение SwitchboardDialog.ChangelistRunnable([engine_p4_path+'/...'], client=client)
2271     Вызывает self._engine_cl_runnable.signals.result.connect(self._on_engine_changelists_refreshed)
2272     Вызывает QtCore.QThreadPool.globalInstance().start(self._engine_cl_runnable)
2273   Иначе
2274     Вызывает LOGGER.warning('"Build Engine" is enabled in the settings but the engine does not seem to be under perforce control.')
2275     Вызывает LOGGER.warning("Please check your perforce settings.")
2276 Иначе
2278   Вызывает self.window.engine_cl_label.setEnabled(False)
2279   Вызывает self.window.engine_cl_combo_box.setEnabled(False)
2280   Записывает в tool_tip значение "Engine is not build from source. To use this make sure the Engine is on p4 and 'Build Engine' "
2281   Обновляет tool_tip операцией += с "is enabled in the Settings."
2282   Вызывает self.window.engine_cl_combo_box.setToolTip(tool_tip)
2283   Вызывает self.window.refresh_engine_cl_button.setEnabled(False)
2284   Вызывает self.window.refresh_engine_cl_button.setToolTip(tool_tip)
```

<a id="sym-2114509"></a>

## _on_engine_changelists_refreshed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2287 · function

```
_on_engine_changelists_refreshed(self, cl_desc_pairs: list[tuple[int, str]])
```

AST · строки 2287–2304

```
2288 Если self._engine_cl_runnable
2289   Вызывает self._engine_cl_runnable.signals.result.disconnect(self._on_engine_changelists_refreshed)
2290   Записывает в self._engine_cl_runnable значение None
2292 Вызывает self.window.engine_cl_combo_box.clear()
2293 Вызывает self.window.refresh_engine_cl_button.setEnabled(True)
2294 Записывает в no_pending_refresh значение (self._project_cl_runnable is None) and (self._engine_cl_runnable is None)
2295 Вызывает self.window.sync_all_button.setEnabled(no_pending_refresh)
2296 Вызывает self.window.sync_and_build_all_button.setEnabled(no_pending_refresh)
2298 Цикл — for (idx, (cl, desc)) in zip(count(), cl_desc_pairs)
2299   Вызывает self.window.engine_cl_combo_box.addItem(str(cl))
2300   Вызывает self.window.engine_cl_combo_box.setItemData(idx, desc, QtCore.Qt.ItemDataRole.ToolTipRole)
2302 Вызывает self.window.engine_cl_combo_box.setCurrentIndex(0)
2303 Вызывает self.window.engine_cl_combo_box.addItem(EMPTY_SYNC_ENTRY)
2304 Вызывает self.window.engine_cl_combo_box.setCurrentText(self._engine_changelist)
```

<a id="sym-2114510"></a>

## refresh_levels

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2306 · function

```
refresh_levels(self, levels: Optional[List[str]] = None)
```

AST · строки 2306–2329

```
2308 Если levels is None or len(levels) == 0
2309   Записывает в levels значение CONFIG.find_levels()
2311 Записывает в current_level значение CONFIG.CURRENT_LEVEL
2315 Вызывает CONFIG.push_saving_allowed(False)
2318 Защищённый блок — try
2319   Вызывает self.level_combo_box.clear()
2320   Вызывает self._update_level_list(self.level_combo_box, levels)
2322   Если current_level and current_level in levels
2323     Записывает в self.level значение current_level
2324 finally
2325   Вызывает CONFIG.pop_saving_allowed()
2328 Если self.level != current_level
2329   Вызывает CONFIG.save()
```

<a id="sym-2114511"></a>

## disambiguated_base_names

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2332 · function

```
tuple[list[str],dict[str,str]] disambiguated_base_names( cls, path_list: list[str], disambiguating_function: Callable[[str], str], )
```

AST · строки 2332–2357

```
2337 Операция — '''
    By default, shorten each path in `path_list` to its basename.
    If a given basename appears more than once, `disambiguating_function`
    is called to generate an alternative label (e.g. "A (/Other/Path/)").
    '''
2342 Обновляет name_counts операцией : dict[str, int] = с {}
2343 Цикл — for path in path_list
2344   Записывает в file_name значение os.path.basename(path)
2345   Записывает в name_counts[file_name] значение name_counts.get(file_name, 0) + 1
2348 Обновляет short_name_list операцией : list[str] = с []
2349 Обновляет short_name_to_path операцией : dict[str, str] = с {}
2350 Цикл — for path in path_list
2351   Записывает в file_name значение os.path.basename(path)
2352   Записывает в short_name значение (file_name if name_counts[file_name] == 1 else disambiguating_function(path))
2354   Вызывает short_name_list.append(short_name)
2355   Записывает в short_name_to_path[short_name] значение path
2357 Возвращает short_name_list, short_name_to_path
```

<a id="sym-2114512"></a>

## _update_level_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2359 · function

```
_update_level_list(self, level_combo_box: sb_widgets.SearchableComboBox, level_path_list: List[str])
```

AST · строки 2359–2388

```
2360 Вложенное определение — def compare_file_names(path_a: str, path_b: str):
2364 Вложенное определение — def disambiguate_level_path(path: str) -> str:
2372 Записывает в short_name_list, short_name_to_path значение SwitchboardDialog.disambiguated_base_names( level_path_list, disambiguate_level_path)
2375 Операция — from functools import cmp_to_key
2376 Записывает в short_name_list значение sorted(short_name_list, key=cmp_to_key(compare_file_names))
2377 Вызывает level_combo_box.addItems([DEFAULT_MAP_TEXT] + short_name_list)
2379 Если len(level_path_list) == 0
2380   Завершает вызов без значения
2383 Вызывает level_combo_box.setItemData(0, DEFAULT_MAP_TEXT)
2384 Вызывает level_combo_box.setItemData(0, "Default level", QtCore.Qt.ToolTipRole)
2385 Цикл — for short_name_index in range(len(short_name_list))
2386   Записывает в short_name значение short_name_list[short_name_index]
2387   Вызывает level_combo_box.setItemData(short_name_index + 1, short_name_to_path[short_name])
2388   Вызывает level_combo_box.setItemData(short_name_index + 1, short_name_to_path[short_name], QtCore.Qt.ToolTipRole)
```

<a id="sym-2114513"></a>

## _update_level_list::compare_file_names

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2360 · function

```
_update_level_list::compare_file_names(path_a: str, path_b: str)
```

AST · строки 2360–2362

```
2361 Возвращает -1 if path_a.lower() < path_b.lower() \ else 1 if path_a.lower() > path_b.lower() else 0
```

<a id="sym-2114514"></a>

## _update_level_list::disambiguate_level_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2364 · function

```
str _update_level_list::disambiguate_level_path(path: str)
```

AST · строки 2364–2370

```
2365 Записывает в file_name значение os.path.basename(path)
2366 Записывает в path значение path.removesuffix(file_name)
2367 Если path == "/"
2368   Возвращает f"{file_name}"
2369 Иначе
2370   Возвращает f"{file_name} ({path})"
```

<a id="sym-2114515"></a>

## get_current_level_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2390 · function

```
get_current_level_list(self)
```

AST · строки 2390–2392

```
2391 Записывает в level_combo значение self.level_combo_box
2392 Возвращает [self._get_level_from_combo_box(i) for i in range(1, level_combo.count())]
```

<a id="sym-2114516"></a>

## browse_to_level_and_add_it

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2394 · function

```
Optional[Path] browse_to_level_and_add_it(self)
```

AST · строки 2394–2439

```
2395 Операция — """
    Show a file‐open dialog for .umap files, then add & select the chosen level.

    Returns:
        The gamepath to the chosen .umap if one was picked, otherwise None.
    """
2402 Записывает в maps_path значение os.path.normpath( os.path.join( CONFIG.get_project_content_dir(), CONFIG.MAPS_PATH.get_value()) )
2408 Записывает в file_path, _ значение QtWidgets.QFileDialog.getOpenFileName( parent=None, caption="Browse to Level", dir=maps_path, filter="Unreal Level Files (*.umap)", selectedFilter="", options=QtWidgets.QFileDialog.Options() )
2417 Если not file_path
2418   Возвращает None
2420 Записывает в umap_filepath значение Path(file_path)
2423 Если umap_filepath.suffix.lower() != ".umap"
2424   Вызывает LOGGER.warning(f"Selected file isn’t a .umap: {umap_filepath}")
2425   Возвращает None
2427 Записывает в umap_gamepath значение CONFIG.deduce_umap_gamepath_from_filepath(umap_filepath)
2429 Если not umap_gamepath
2430   Возвращает None
2432 Записывает в levels значение CONFIG.add_single_level(umap_gamepath)
2436 Вызывает self.refresh_levels(levels)
2437 Записывает в self.level значение umap_gamepath
2439 Возвращает umap_gamepath
```

<a id="sym-2114517"></a>

## refresh_levels_incremental

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2441 · function

```
refresh_levels_incremental(self)
```

AST · строки 2441–2470

```
2442 Операция — ''' Wrapper around `refresh_levels` with the following differences:
        - Only resaves config if the selected level was removed (as opposed
          to always generating 2-3 change events/config saves).
        - Logs messages indicating which levels were added/removed.
    '''
2448 Обновляет current_level операцией : str = с CONFIG.CURRENT_LEVEL
2449 Обновляет prev_levels_list операцией : List[str] = с self.get_current_level_list()
2450 Обновляет updated_levels_list операцией : List[str] = с CONFIG.find_levels()
2452 Обновляет prev_levels операцией : Set[str] = с set(prev_levels_list)
2453 Обновляет updated_levels операцией : Set[str] = с set(updated_levels_list)
2454 Записывает в levels_added значение updated_levels - prev_levels
2455 Записывает в levels_removed значение prev_levels - updated_levels
2457 Если not (levels_added or levels_removed)
2458   Завершает вызов без значения
2460 Если levels_added
2461   Вызывает LOGGER.info(f'Levels added: {", ".join(levels_added)}')
2463 Если levels_removed
2464   Вызывает LOGGER.info(f'Levels removed: {", ".join(levels_removed)}')
2466 Если current_level in levels_removed
2467   Вызывает LOGGER.warning(f'Selected level "{current_level}" was removed; reverting to default')
2468   Записывает в self.level значение DEFAULT_MAP_TEXT
2470 Вызывает self.refresh_levels(updated_levels_list)
```

<a id="sym-2114518"></a>

## toggle_p4_controls

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2472 · function

```
toggle_p4_controls(self, enabled)
```

AST · строки 2472–2485

```
2473 Вызывает self.window.engine_cl_label.setEnabled(enabled)
2474 Вызывает self.window.engine_cl_combo_box.setEnabled(enabled)
2475 Вызывает self.window.refresh_engine_cl_button.setEnabled(enabled)
2477 Вызывает self.window.project_cl_label.setEnabled(enabled)
2478 Вызывает self.window.project_cl_combo_box.setEnabled(enabled)
2479 Вызывает self.window.refresh_project_cl_button.setEnabled(enabled)
2481 Вызывает self.window.sync_all_button.setEnabled(enabled)
2482 Вызывает self.window.sync_and_build_all_button.setEnabled(enabled)
2483 Если enabled
2484   Вызывает self.p4_refresh_engine_cl()
2485   Вызывает self.p4_refresh_project_cl()
```

<a id="sym-2114519"></a>

## osc_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2487 · function

```
osc_take(self, address, command, value)
```

AST · строки 2487–2493

```
2488 Записывает в device значение self._osc_device_from_address(address, command, value=value)
2490 Если not device
2491   Завершает вызов без значения
2493 Вызывает self._set_take(value, exclude_addresses=[device.address])
```

<a id="sym-2114520"></a>

## osc_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2496 · function

```
osc_slate(self, address, command, value)
```

AST · строки 2496–2501

```
2497 Записывает в device значение self._osc_device_from_address(address, command, value=value)
2498 Если not device
2499   Завершает вызов без значения
2501 Вызывает self._set_slate(value, exclude_addresses=[device.address], reset_take=False)
```

<a id="sym-2114521"></a>

## osc_slate_description

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2504 · function

```
osc_slate_description(self, address, command, value)
```

AST · строки 2504–2505

```
2505 Записывает в self.description значение value
```

<a id="sym-2114522"></a>

## record_button_released

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2507 · function

```
record_button_released(self)
```

AST · строки 2507–2517

```
2508 Операция — """
    User press record button
    """
2511 Если self._is_recording
2512   Вызывает LOGGER.debug('Record stop button pressed')
2513   Вызывает self._record_stop(1)
2514   Вызывает self.window.take_spin_box.setValue(self.window.take_spin_box.value() + 1)
2515 Иначе
2516   Вызывает LOGGER.debug('Record start button pressed')
2517   Вызывает self._record_start(self.slate, self.take, self.description)
```

<a id="sym-2114523"></a>

## _osc_device_from_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2519 · function

```
_osc_device_from_address(self, address, command, value='')
```

AST · строки 2519–2537

```
2520 Обновляет device операцией : Device | None = с None
2522 Цикл — for check_device in self.device_manager.devices()
2523   Если (check_device.address == address[0]) and (check_device.osc_client is not None)
2524     Записывает в device значение check_device
2525     Выходит из ближайшего цикла или switch — break
2527 Если not device
2528   Вызывает LOGGER.warning(f'{address} is not registered with an OSC device in Switchboard')
2529   Возвращает None
2532 Если device.is_disconnected
2533   Вызывает LOGGER.warning(f'{device.name}: is sending OSC commands but is not connected. Ignoring "{command} {value}"')
2534   Возвращает None
2536 Вызывает LOGGER.osc(f'OSC Server: Received "{command} {value}" from {device.name} ({device.address})')
2537 Возвращает device
```

<a id="sym-2114524"></a>

## osc_record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2540 · function

```
osc_record_start(self, address, command, slate, take, description)
```

AST · строки 2540–2558

```
2541 Операция — '''
    OSC message Recieved /RecordStart
    '''
2544 Записывает в device значение self._osc_device_from_address(address, command, value=[slate, take, description])
2545 Если not device
2546   Завершает вызов без значения
2550 Если not slate or slate == 'None'
2551   Вызывает LOGGER.critical(f'Slate is None, using {self.slate}')
2552 Иначе
2553   Записывает в self.slate значение slate
2555 Записывает в self.take значение take
2556 Записывает в self.description значение description
2558 Вызывает self._record_start(self.slate, self.take, self.description, exclude_address=device.address)
```

<a id="sym-2114525"></a>

## _on_recording_timer

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2560 · function

```
_on_recording_timer(self)
```

AST · строки 2560–2561

```
2561 Вызывает self._update_recording_status()
```

<a id="sym-2114526"></a>

## _fmt_rec_duration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2563 · function

```
str _fmt_rec_duration(self, timedelta: datetime.timedelta)
```

AST · строки 2563–2572

```
2564 Записывает в mm, ss значение divmod(int(timedelta.total_seconds() + 0.5), 60)
2565 Записывает в hh, mm значение divmod(mm, 60)
2566 Записывает в result значение ''
2567 Если hh
2568   Обновляет result операцией += с f'{hh:02}' + (' hours, ' if hh != 1 else ' hour, ')
2569 Если mm or hh
2570   Обновляет result операцией += с f'{mm:02}' + (' mins, ' if mm != 1 else ' min, ')
2571 Обновляет result операцией += с f'{ss:02}' + (' secs ' if ss != 1 else ' sec ')
2572 Возвращает result
```

<a id="sym-2114527"></a>

## _update_recording_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2574 · function

```
_update_recording_status(self)
```

AST · строки 2574–2585

```
2575 Вызывает self.window.recording_status.setStyleSheet('')
2577 Если not self._recording_start_time
2578   Вызывает self.window.recording_status.setText('Not Recording ')
2579 Иначе, если self._recording_end_time
2580   Записывает в recording_duration значение self._recording_end_time - self._recording_start_time
2581   Вызывает self.window.recording_status.setText('Last Recording: ' + self._fmt_rec_duration(recording_duration))
2582 Иначе
2583   Записывает в recording_duration значение datetime.datetime.now() - self._recording_start_time
2584   Вызывает self.window.recording_status.setText('Recording Duration: ' + self._fmt_rec_duration(recording_duration))
2585   Вызывает self.window.recording_status.setStyleSheet('color: #e52d00;')
```

<a id="sym-2114528"></a>

## _record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2587 · function

```
_record_start(self, slate, take, description, exclude_address=None)
```

AST · строки 2587–2633

```
2588 Вызывает LOGGER.success(f'Record Start: "{self.slate}" {self.take}')
2591 Записывает в pixmap значение QtGui.QPixmap(":/icons/images/record_start.png")
2592 Вызывает self.window.record_button.setIcon(QtGui.QIcon(pixmap))
2598 Записывает в self._is_recording значение True
2599 Записывает в self._recording_start_time значение datetime.datetime.now()
2600 Записывает в self._recording_end_time значение None
2601 Вызывает self._recording_timer.start(1000)
2602 Вызывает self._update_recording_status()
2607 Записывает в new_recording значение recording.Recording()
2608 Записывает в new_recording.project значение CONFIG.PROJECT_NAME.get_value()
2609 Записывает в new_recording.shoot значение self.shoot
2610 Записывает в new_recording.sequence значение self.sequence
2611 Записывает в new_recording.slate значение self.slate
2612 Записывает в new_recording.take значение self.take
2613 Записывает в new_recording.description значение self.description
2614 Записывает в new_recording.date значение switchboard_utils.date_to_string(self._recording_start_time.date())
2615 Записывает в new_recording.map значение self.level
2616 Записывает в new_recording.multiuser_session значение self.multiuser_session_name()
2617 Записывает в new_recording.changelist значение self.project_changelist
2619 Вызывает self.recording_manager.add_recording(new_recording)
2622 Записывает в devices значение self.device_manager.devices()
2623 Цикл — for device in devices: # Do not send a start record message to whichever device sent it
2625   Если exclude_address and exclude_address == device.address
2626     Переходит к следующей итерации — continue
2629   Если device.is_disconnected
2630     Переходит к следующей итерации — continue
2632   Вызывает LOGGER.debug(f'Record Start {device.name}')
2633   Вызывает device.record_start(slate, take, description)
```

<a id="sym-2114529"></a>

## _record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2635 · function

```
_record_stop(self, exclude_address=None)
```

AST · строки 2635–2671

```
2636 Вызывает LOGGER.success(f'Record Stop: "{self.slate}" {self.take}')
2638 Записывает в pixmap значение QtGui.QPixmap(":/icons/images/record_stop.png")
2639 Вызывает self.window.record_button.setIcon(QtGui.QIcon(pixmap))
2645 Записывает в self._is_recording значение False
2646 Записывает в self._recording_end_time значение datetime.datetime.now()
2647 Вызывает self._recording_timer.stop()
2648 Вызывает self._update_recording_status()
2651 Записывает в new_recording значение self.recording_manager.latest_recording
2653 Вызывает self.recording_manager.auto_save(new_recording)
2659 Записывает в devices значение self.device_manager.devices()
2662 Цикл — for device in devices: # Do not send a start record message to whichever device sent it
2664   Если exclude_address and exclude_address == device.address
2665     Переходит к следующей итерации — continue
2668   Если device.is_disconnected
2669     Переходит к следующей итерации — continue
2671   Вызывает device.record_stop()
```

<a id="sym-2114530"></a>

## _record_cancel

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2673 · function

```
_record_cancel(self, exclude_address=None)
```

AST · строки 2673–2674

```
2674 Вызывает self._record_stop(exclude_address=exclude_address)
```

<a id="sym-2114531"></a>

## osc_record_start_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2680 · function

```
osc_record_start_confirm(self, address, command, timecode)
```

AST · строки 2680–2685

```
2681 Записывает в device значение self._osc_device_from_address(address, command, value=timecode)
2682 Если not device
2683   Завершает вызов без значения
2685 Вызывает device.record_start_confirm(timecode)
```

<a id="sym-2114532"></a>

## osc_record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2687 · function

```
osc_record_stop(self, address, command)
```

AST · строки 2687–2692

```
2688 Записывает в device значение self._osc_device_from_address(address, command)
2689 Если not device
2690   Завершает вызов без значения
2692 Вызывает self._record_stop(exclude_address=device.address)
```

<a id="sym-2114533"></a>

## osc_record_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2694 · function

```
osc_record_stop_confirm(self, address, command, timecode, *paths)
```

AST · строки 2694–2701

```
2695 Записывает в device значение self._osc_device_from_address(address, command, value=timecode)
2696 Если not device
2697   Завершает вызов без значения
2699 Если not paths
2700   Записывает в paths значение None
2701 Вызывает device.record_stop_confirm(timecode, paths=paths)
```

<a id="sym-2114534"></a>

## osc_record_cancel

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2703 · function

```
osc_record_cancel(self, address, command)
```

AST · строки 2703–2712

```
2704 Операция — """
    This is called when record has been pressed and stopped before the countdown in take recorder
    has finished
    """
2708 Записывает в device значение self._osc_device_from_address(address, command)
2709 Если not device
2710   Завершает вызов без значения
2712 Вызывает self._record_cancel(exclude_address=device.address)
```

<a id="sym-2114535"></a>

## osc_record_cancel_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2714 · function

```
osc_record_cancel_confirm(self, address, command, timecode)
```

AST · строки 2714–2715

```
2715 Операция — pass
```

<a id="sym-2114536"></a>

## osc_ue4_launch_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2722 · function

```
osc_ue4_launch_confirm(self, address, command)
```

AST · строки 2722–2732

```
2723 Записывает в device значение self._osc_device_from_address(address, command)
2724 Если not device
2725   Завершает вызов без значения
2728 Если device.status == DeviceStatus.READY
2729   Завершает вызов без значения
2732 Записывает в device.status значение DeviceStatus.READY
```

<a id="sym-2114537"></a>

## osc_add_send_target_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2734 · function

```
osc_add_send_target_confirm(self, address, command, value)
```

AST · строки 2734–2739

```
2735 Записывает в device значение self.device_manager.device_with_address(address[0])
2736 Если not device
2737   Завершает вызов без значения
2739 Вызывает device.osc_add_send_target_confirm()
```

<a id="sym-2114538"></a>

## osc_arsession_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2741 · function

```
osc_arsession_stop_confirm(self, address, command, value)
```

AST · строки 2741–2742

```
2742 Вызывает LOGGER.debug(f'osc_arsession_stop_confirm {value}')
```

<a id="sym-2114539"></a>

## osc_arsession_start_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2744 · function

```
osc_arsession_start_confirm(self, address, command, value)
```

AST · строки 2744–2749

```
2745 Записывает в device значение self._osc_device_from_address(address, command, value=value)
2746 Если not device
2747   Завершает вызов без значения
2749 Вызывает device.connect_listener()
```

<a id="sym-2114540"></a>

## osc_battery

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2751 · function

```
osc_battery(self, address, command, value)
```

AST · строки 2751–2763

```
2753 Записывает в device значение self.device_manager.device_with_address(address[0])
2755 Если not device
2756   Завершает вызов без значения
2759 Записывает в device.battery значение value
2762 Записывает в device_widget значение self.device_list_widget.device_widget_by_hash(device.device_hash)
2763 Вызывает device_widget.set_battery(value)
```

<a id="sym-2114541"></a>

## osc_data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2765 · function

```
osc_data(self, address, command, value)
```

AST · строки 2765–2768

```
2766 Записывает в device значение self._osc_device_from_address(address, command)
2767 Если not device
2768   Завершает вызов без значения
```

<a id="sym-2114542"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2772 · function

```
__init__(self, parent=None)
```

AST · строки 2772–2787

```
2773 Вызывает super().__init__(parent)
2775 Записывает в self.layout значение QtWidgets.QHBoxLayout()
2776 Вызывает self.layout.setContentsMargins(0, 0, 0, 0)
2777 Вызывает self.setLayout(self.layout)
2779 Вложенное определение — def __label(label_text):
2785 Записывает в self.name_label значение __label('Transport Queue')
2787 Вызывает self.layout.addWidget(self.name_label)
```

<a id="sym-2114543"></a>

## __init__::__label

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2779 · function

```
__init__::__label(label_text)
```

AST · строки 2779–2783

```
2780 Записывает в label значение QtWidgets.QLabel()
2781 Вызывает label.setText(label_text)
2782 Вызывает label.setObjectName('widget_header')
2783 Возвращает label
```

<a id="sym-2114544"></a>

## paintEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2789 · function

```
paintEvent(self, event)
```

AST · строки 2789–2793

```
2790 Записывает в opt значение QtWidgets.QStyleOption()
2791 Вызывает opt.initFrom(self)
2792 Записывает в painter значение QtGui.QPainter(self)
2793 Вызывает self.style().drawPrimitive(QtWidgets.QStyle.PE_Widget, opt, painter, self)
```

<a id="sym-2114545"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2797 · function

```
__init__(self, name, parent=None)
```

AST · строки 2797–2830

```
2798 Вызывает super().__init__(parent)
2800 Записывает в self.layout значение QtWidgets.QHBoxLayout()
2801 Вызывает self.layout.setContentsMargins(20, 2, 20, 2)
2802 Вызывает self.layout.setSpacing(2)
2803 Вызывает self.setLayout(self.layout)
2806 Записывает в label значение QtWidgets.QLabel(name)
2807 Вызывает self.layout.addWidget(label)
2809 Записывает в spacer значение QtWidgets.QSpacerItem(0, 20, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum)
2810 Вызывает self.layout.addItem(spacer)
2813 Записывает в button значение sb_widgets.ControlQPushButton()
2814 Вызывает sb_widgets.set_qt_property(button, 'no_background', True)
2816 Записывает в icon значение QtGui.QIcon()
2817 Записывает в pixmap значение QtGui.QPixmap(f":/icons/images/icon_close_disabled.png")
2818 Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Normal, QtGui.QIcon.Off)
2819 Записывает в pixmap значение QtGui.QPixmap(f":/icons/images/icon_close.png")
2820 Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Normal, QtGui.QIcon.On)
2821 Записывает в pixmap значение QtGui.QPixmap(f":/icons/images/icon_close_hover.png")
2822 Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Active, QtGui.QIcon.Off)
2824 Вызывает button.setIcon(icon)
2825 Вызывает button.setIconSize(pixmap.rect().size()*0.75)
2826 Вызывает button.setMinimumSize(QtCore.QSize(20, 20))
2828 Вызывает button.setCheckable(False)
2830 Вызывает self.layout.addWidget(button)
```

<a id="sym-2114546"></a>

## test

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2832 · function

```
test(self)
```

AST · строки 2832–2833

```
2833 Вызывает LOGGER.debug('BOOM!')
```

<a id="sym-2114547"></a>

## paintEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_dialog.py, строка 2835 · function

```
paintEvent(self, event)
```

AST · строки 2835–2839

```
2836 Записывает в opt значение QtWidgets.QStyleOption()
2837 Вызывает opt.initFrom(self)
2838 Записывает в painter значение QtGui.QPainter(self)
2839 Вызывает self.style().drawPrimitive(QtWidgets.QStyle.PE_Widget, opt, painter, self)
```

<a id="sym-2114548"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 29 · function

```
__init__(self)
```

AST · строки 29–31

```
30 Вызывает super().__init__()
31 Записывает в self.formatter значение logging.Formatter()
```

<a id="sym-2114549"></a>

## emit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 33 · function

```
emit(self, record: logging.LogRecord)
```

AST · строки 33–41

```
36 Если record.name in ('quic', 'asyncio') and record.levelno < logging.WARNING
37   Завершает вызов без значения
39 Записывает в html_record значение self.format(record)
40 Вызывает ConsoleStream.stdout().write(html_record)
41 Вызывает ConsoleStream.stderr().write(html_record)
```

<a id="sym-2114550"></a>

## format

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 43 · function

```
format(self, record: logging.LogRecord)
```

AST · строки 43–90

```
44 Операция — match record.levelno: case logging.DEBUG: initial = 'D' color = '#66D9EF' case logging.INFO: initial = 'I' color = 'white' case logging.WARNING: initial = 'W' color = 'yellow' # E6DB74 case logging.CRITICAL: initial = 'C' color = '#FD971F' case logging.ERROR: initial = 'D' color = '#F92672' case SBLevels.OSC: initial = 'O' color = '#4F86C6' case SBLevels.MESSAGE: initial = 'M' color = '#7b92ad' case SBLevels.SUCCESS: initial = 'S' color = '#A6E22E' case _: initial = '?' color = '#ff00ff'
73 Записывает в time_str значение datetime.datetime.now().strftime('%H:%M:%S')
74 Записывает в msg значение self.formatter.format(record) if self.formatter else record.getMessage()
77 Записывает в msg значение re.sub(self.LEADING_SPACES_RE, lambda m: '&nbsp;' * len(m.group(1)), msg)
78 Записывает в msg значение msg.replace('<', '&lt;')
79 Записывает в msg значение msg.replace('\n', '<br>')
81 Записывает в logger_name значение f" &lt;{record.name}>" if record.name != DEFAULT_LOGGER_NAME else ""
83 Возвращает f"""
    <span style="margin: 0px; display: block">
        <font color="grey">
            [{time_str}] [{initial}]{logger_name}:
        </font>
        <font color="{color}">{msg}</font>
    </span>
    """
```

<a id="sym-2114551"></a>

## write

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 98 · function

```
write(self, message)
```

AST · строки 98–100

```
99 Если not self.signalsBlocked()
100   Вызывает self.message_written.emit(message)
```

<a id="sym-2114552"></a>

## stdout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 103 · function

```
stdout()
```

AST · строки 103–107

```
104 Если not ConsoleStream._stdout
105   Записывает в ConsoleStream._stdout значение ConsoleStream()
106   Записывает в sys.stdout значение ConsoleStream._stdout
107 Возвращает ConsoleStream._stdout
```

<a id="sym-2114553"></a>

## stderr

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 110 · function

```
stderr()
```

AST · строки 110–114

```
111 Если not ConsoleStream._stderr
112   Записывает в ConsoleStream._stderr значение ConsoleStream()
113   Записывает в sys.stdout значение ConsoleStream._stderr
114 Возвращает ConsoleStream._stderr
```

<a id="sym-2114554"></a>

## flush

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 116 · function

```
flush(self)
```

AST · строки 116–117

```
117 Операция — pass
```

<a id="sym-2114555"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 123 · function

```
__init__(self, name: str, level: int = logging.NOTSET)
```

AST · строки 123–127

```
124 Вызывает super().__init__(name, level)
126 Обновляет self.file_handler операцией : Optional[logging.FileHandler] = с None
127 Обновляет self.log_path операцией : Optional[str] = с None
```

<a id="sym-2114556"></a>

## success

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 129 · function

```
success(self, message, *args, **kwargs)
```

AST · строки 129–130

```
130 Вызывает self.log(SBLevels.SUCCESS, message, *args, **kwargs)
```

<a id="sym-2114557"></a>

## osc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 132 · function

```
osc(self, message, *args, **kwargs)
```

AST · строки 132–133

```
133 Вызывает self.log(SBLevels.OSC, message, *args, **kwargs)
```

<a id="sym-2114558"></a>

## message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 135 · function

```
message(self, message, *args, **kwargs)
```

AST · строки 135–136

```
136 Вызывает self.log(SBLevels.MESSAGE, message, *args, **kwargs)
```

<a id="sym-2114559"></a>

## make_log_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_logging.py, строка 139 · function

```
str make_log_path(timestamp: datetime.datetime | None = None)
```

AST · строки 139–146

```
140 Записывает в DEFAULT_LOG_DIR значение os.path.join(tempfile.gettempdir(), 'switchboard')
141 Если not os.path.isdir(DEFAULT_LOG_DIR)
142   Вызывает os.makedirs(DEFAULT_LOG_DIR)
143 Если not timestamp
144   Записывает в timestamp значение datetime.datetime.now()
145 Записывает в datetime_suffix значение timestamp.strftime('%Y-%m-%d_%H-%M-%S')
146 Возвращает os.path.join(DEFAULT_LOG_DIR, f"switchboard_{datetime_suffix}.log")
```

<a id="sym-2114560"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 18 · function

```
__init__(self, scriptargs)
```

AST · строки 18–19

```
19 Записывает в self.scriptargs значение scriptargs
```

<a id="sym-2114561"></a>

## on_preinit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 21 · function

```
on_preinit(self)
```

AST · строки 21–23

```
22 Операция — ''' Called before SB UI initializes'''
23 Операция — pass
```

<a id="sym-2114562"></a>

## on_postinit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 25 · function

```
on_postinit(self, app: SwitchboardDialog)
```

AST · строки 25–27

```
26 Операция — ''' Called after SB UI initializes'''
27 Операция — pass
```

<a id="sym-2114563"></a>

## on_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 29 · function

```
on_exit(self)
```

AST · строки 29–31

```
30 Операция — ''' Called right before the application exits'''
31 Операция — pass
```

<a id="sym-2114564"></a>

## add_script_from_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 38 · function

```
add_script_from_path(self, scriptpath, scriptargs)
```

AST · строки 38–64

```
41 Записывает в path значение Path(scriptpath)
43 Если not path.is_file()
44   Выбрасывает исключение — raise FileNotFoundError
47 Записывает в script_directory значение str(path.parents[0].absolute())
48 Вызывает sys.path.insert(0, script_directory)
51 Записывает в scriptmod значение importlib.import_module(path.stem)
55 Цикл — for name, scriptclass in inspect.getmembers(scriptmod)
56   Если inspect.isclass(scriptclass) and scriptclass in SwitchboardScriptBase.__subclasses__()
58     Защищённый блок — try
59       Записывает в script значение scriptclass(scriptargs)
60       Обработчик исключения — except Exception as e
61         Вызывает LOGGER.error(f"Could not initialize script '{name}': {e}")
62         Выбрасывает исключение — raise
64     Вызывает self.scripts.append(script)
```

<a id="sym-2114565"></a>

## on_preinit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 66 · function

```
on_preinit(self)
```

AST · строки 66–72

```
68 Цикл — for script in self.scripts
69   Защищённый блок — try
70     Вызывает script.on_preinit()
71     Обработчик исключения — except Exception as e
72       Вызывает LOGGER.error(e)
```

<a id="sym-2114566"></a>

## on_postinit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 74 · function

```
on_postinit(self, app)
```

AST · строки 74–80

```
76 Цикл — for script in self.scripts
77   Защищённый блок — try
78     Вызывает script.on_postinit(app)
79     Обработчик исключения — except Exception as e
80       Вызывает LOGGER.error(e)
```

<a id="sym-2114567"></a>

## on_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_scripting.py, строка 82 · function

```
on_exit(self)
```

AST · строки 82–88

```
84 Цикл — for script in self.scripts
85   Защищённый блок — try
86     Вызывает script.on_exit()
87     Обработчик исключения — except Exception as e
88       Вызывает LOGGER.error(e)
```

<a id="sym-2114568"></a>

## get_hidden_sp_startupinfo

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 24 · function

```
get_hidden_sp_startupinfo()
```

AST · строки 24–33

```
25 Операция — ''' Returns subprocess.startupinfo and avoids extra cmd line window in Windows. '''
26 Записывает в startupinfo значение None
28 Если hasattr(subprocess, 'STARTUPINFO') and hasattr(subprocess, 'STARTF_USESHOWWINDOW')
29   Записывает в startupinfo значение subprocess.STARTUPINFO()
30   Обновляет startupinfo.dwFlags операцией |= с subprocess.STARTF_USESHOWWINDOW
31   Записывает в startupinfo.wShowWindow значение subprocess.SW_HIDE
33 Возвращает startupinfo
```

<a id="sym-2114569"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 40 · function

```
__init__(self, interval, timeout, function, *args, **kwargs)
```

AST · строки 40–60

```
41 Записывает в self.interval значение interval
42 Записывает в self.timeout значение datetime.timedelta(seconds=timeout)
43 Записывает в self.function значение function
44 Записывает в self.args значение args
45 Записывает в self.kwargs значение kwargs
47 Записывает в self.results_function значение None
49 Записывает в self.finish_function значение None
50 Записывает в self.finish_args значение None
51 Записывает в self.finish_kwargs значение None
53 Записывает в self.timeout_function значение None
54 Записывает в self.timeout_args значение None
55 Записывает в self.timeout_kwargs значение None
57 Записывает в self.start_time значение None
58 Записывает в self._started значение False
60 Записывает в self._stop значение False
```

<a id="sym-2114570"></a>

## add_finish_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 62 · function

```
add_finish_callback(self, function, *args, **kwargs)
```

AST · строки 62–66

```
64 Записывает в self.finish_function значение function
65 Записывает в self.finish_args значение args
66 Записывает в self.finish_kwargs значение kwargs
```

<a id="sym-2114571"></a>

## add_timeout_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 68 · function

```
add_timeout_callback(self, function, *args, **kwargs)
```

AST · строки 68–71

```
69 Записывает в self.timeout_function значение function
70 Записывает в self.timeout_args значение args
71 Записывает в self.timeout_kwargs значение kwargs
```

<a id="sym-2114572"></a>

## start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 73 · function

```
start(self, results_function=None)
```

AST · строки 73–77

```
74 Записывает в self.start_time значение datetime.datetime.now()
75 Записывает в self.results_function значение results_function
77 Вызывает self._run()
```

<a id="sym-2114573"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 79 · function

```
stop(self)
```

AST · строки 79–80

```
80 Записывает в self._stop значение True
```

<a id="sym-2114574"></a>

## _run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 82 · function

```
_run(self)
```

AST · строки 82–105

```
83 Если self._stop
84   Завершает вызов без значения
86 Записывает в time_delta значение (datetime.datetime.now() - self.start_time)
88 Если time_delta > self.timeout and self._started
89   Если self.timeout_function
90     Вызывает self.timeout_function(*self.timeout_args, **self.timeout_kwargs)
91   Завершает вызов без значения
94 Записывает в self._started значение True
97 Записывает в results значение self.function(*self.args, **self.kwargs)
99 Если results and self.results_function
100   Если self.results_function(results)
101     Если self.finish_function
102       Вызывает self.finish_function(*self.finish_args, **self.finish_kwargs)
103     Завершает вызов без значения
105 Вызывает threading.Timer(self.interval, self._run).start()
```

<a id="sym-2114575"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 113 · function

```
__init__(self, task_name: str)
```

AST · строки 113–114

```
114 Записывает в self.task_name значение task_name
```

<a id="sym-2114576"></a>

## args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 117 · function

```
str args(self)
```

AST · строки 117–124

```
118 Записывает в get_commandline_cmd значение f"wmic process where caption=\"{self.task_name}\" get commandline /format:csv"
119 Защищённый блок — try
120   Записывает в output значение subprocess.check_output(get_commandline_cmd, startupinfo=get_hidden_sp_startupinfo()).decode()
121   Записывает в dictobj значение next(csv.DictReader(io.StringIO(output.strip())))
122   Возвращает dictobj['CommandLine'] if dictobj else ''
123   Обработчик исключения — except
124     Возвращает ""
```

<a id="sym-2114577"></a>

## pid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 127 · function

```
Optional[int] pid(self)
```

AST · строки 127–135

```
128 Записывает в pid_cmd значение f"tasklist /FI \"IMAGENAME eq {self.task_name}\" /FO csv"
129 Защищённый блок — try
130   Записывает в output значение subprocess.check_output(pid_cmd, startupinfo=get_hidden_sp_startupinfo()).decode()
131   Записывает в dictobj значение next(csv.DictReader(io.StringIO(output)))
132   Если dictobj
133     Возвращает int(dictobj['PID'])
134   Обработчик исключения — except
135     Возвращает None
```

<a id="sym-2114578"></a>

## poll

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 137 · function

```
poll(self)
```

AST · строки 137–149

```
139 Записывает в tasklist_cmd значение f"tasklist /FI \"IMAGENAME eq {self.task_name}\" /FO list"
140 Защищённый блок — try: # Figure out what is happening here OSError: [WinError 6] The handle is invalid
141   Записывает в tasklist_output значение subprocess.check_output(tasklist_cmd, startupinfo=get_hidden_sp_startupinfo()).decode()
145   Если os.path.splitext(self.task_name)[0].lower() in tasklist_output.lower()
146     Возвращает None
147   Возвращает True
148   Обработчик исключения — except
149     Возвращает True
```

<a id="sym-2114579"></a>

## kill

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 151 · function

```
kill(self)
```

AST · строки 151–155

```
152 Защищённый блок — try
153   Вызывает subprocess.check_output(f"taskkill.exe /F /IM {self.task_name}", startupinfo=get_hidden_sp_startupinfo())
154   Обработчик исключения — except
155     Операция — pass
```

<a id="sym-2114580"></a>

## download_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 158 · function

```
download_file(url, local_filename)
```

AST · строки 158–166

```
159 Операция — import requests
160 В контексте — with requests.get(url, stream=True) as r
161   Вызывает r.raise_for_status()
162   В контексте — with open(local_filename, 'wb') as f
163     Цикл — for chunk in r.iter_content(chunk_size=8192)
164       Если chunk
165         Вызывает f.write(chunk)
166 Возвращает local_filename
```

<a id="sym-2114581"></a>

## capture_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 169 · function

```
capture_name(slate, take)
```

AST · строки 169–170

```
170 Возвращает f'{slate}_T{take}'
```

<a id="sym-2114582"></a>

## date_to_string

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 173 · function

```
date_to_string(date)
```

AST · строки 173–174

```
174 Возвращает date.strftime("%y%m%d")
```

<a id="sym-2114583"></a>

## remove_prefix

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 177 · function

```
remove_prefix(str, prefix)
```

AST · строки 177–180

```
178 Если str.startswith(prefix)
179   Возвращает str[len(prefix):]
180 Возвращает str
```

<a id="sym-2114584"></a>

## expand_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_utils.py, строка 183 · function

```
str expand_endpoint( endpoint: str, default_addr: str = '0.0.0.0', default_port: int = 0)
```

AST · строки 183–198

```
186 Операция — '''
    Given an endpoint where either address or port was omitted, use
    the provided defaults.
    '''
190 Записывает в addr_str, _, port_str значение endpoint.partition(':')
192 Если not addr_str
193   Записывает в addr_str значение default_addr
195 Если not port_str
196   Записывает в port_str значение str(default_port)
198 Возвращает f'{addr_str}:{port_str}'
```

<a id="sym-2114585"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 20 · function

```
__init__(self, parent=None)
```

AST · строки 20–22

```
21 Вызывает super().__init__(parent=parent)
22 Вызывает self.installEventFilter(self)
```

<a id="sym-2114586"></a>

## enterEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 24 · function

```
enterEvent(self, event)
```

AST · строки 24–26

```
25 Вызывает self.onHoverScrollBox.emit()
26 Вызывает super().enterEvent(event)
```

<a id="sym-2114587"></a>

## eventFilter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 28 · function

```
eventFilter(self, obj, event)
```

AST · строки 28–32

```
29 Если obj == self and event.type() == QtCore.QEvent.Wheel
30   Вызывает event.ignore()
31   Возвращает True
32 Возвращает False
```

<a id="sym-2114588"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 40 · function

```
__init__(self, parent=None)
```

AST · строки 40–61

```
41 Вызывает super().__init__(parent=parent)
42 Вызывает self.model().itemChanged.connect(self.on_stateChanged)
45 Вызывает self.setEditable(True)
46 Вызывает self.lineEdit().setReadOnly(True)
47 Вызывает self.lineEdit().selectionChanged.connect(lambda: self.lineEdit().setSelection(0, 0))
50 Вызывает self.lineEdit().installEventFilter(self)
52 Вызывает super().addItem("")
53 Записывает в item значение self.model().item(0, 0)
54 Вызывает item.setEnabled(False)
59 Записывает в self.last_time_popup_was_triggered значение time.time()
60 Записывает в self.popup_toggle_min_interval значение 0.2
61 Записывает в self.popup_is_showing значение False
```

<a id="sym-2114589"></a>

## add_items

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 63 · function

```
add_items(self, selected_entries, all_entries)
```

AST · строки 63–80

```
64 Цикл — for entry in all_entries
65   Вызывает self.addItem(str(entry), entry)
66   Записывает в item значение self.model().item(self.count()-1, 0)
67   Вызывает item.setFlags(QtCore.Qt.ItemIsUserCheckable | QtCore.Qt.ItemIsEnabled)
68   Записывает в state значение QtCore.Qt.Checked if entry in selected_entries else QtCore.Qt.Unchecked
69   Вызывает item.setCheckState(state)
71 Записывает в invalid_entries значение [entry for entry in selected_entries if entry not in all_entries]
72 Цикл — for entry in invalid_entries
73   Вызывает self.addItem(str(entry), entry)
74   Записывает в item значение self.model().item(self.count()-1, 0)
75   Вызывает item.setFlags(QtCore.Qt.ItemIsUserCheckable | QtCore.Qt.ItemIsEnabled)
76   Вызывает item.setCheckState(QtCore.Qt.Checked)
78   Записывает в brush значение item.foreground()
79   Вызывает brush.setColor(QtCore.Qt.red)
80   Вызывает item.setForeground(brush)
```

<a id="sym-2114590"></a>

## eventFilter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 82 · function

```
eventFilter(self, obj, event)
```

AST · строки 82–94

```
83 Если obj == self.lineEdit() and event.type() == QtCore.QEvent.MouseButtonPress
85   Если self.popup_is_showing
86     Вызывает self.hidePopup()
87   Иначе
88     Вызывает self.showPopup()
89   Вызывает event.accept()
90   Возвращает True
91 Иначе, если obj == self and event.type() == QtCore.QEvent.Wheel
92   Вызывает event.ignore()
93   Возвращает True
94 Возвращает False
```

<a id="sym-2114591"></a>

## wheelEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 96 · function

```
wheelEvent(self, event)
```

AST · строки 96–98

```
97 Вызывает event.ignore()
98 Возвращает True
```

<a id="sym-2114592"></a>

## showPopup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 100 · function

```
showPopup(self)
```

AST · строки 100–106

```
101 Записывает в now значение time.time()
102 Записывает в diff значение abs(now - self.last_time_popup_was_triggered)
103 Если diff > self.popup_toggle_min_interval
104   Вызывает super().showPopup()
105   Записывает в self.popup_is_showing значение True
106   Записывает в self.last_time_popup_was_triggered значение now
```

<a id="sym-2114593"></a>

## hidePopup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 108 · function

```
hidePopup(self)
```

AST · строки 108–114

```
109 Записывает в now значение time.time()
110 Записывает в diff значение abs(now - self.last_time_popup_was_triggered)
111 Если diff > self.popup_toggle_min_interval
112   Вызывает super().hidePopup()
113   Записывает в self.popup_is_showing значение False
114   Записывает в self.last_time_popup_was_triggered значение now
```

<a id="sym-2114594"></a>

## on_stateChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 116 · function

```
on_stateChanged(self, item)
```

AST · строки 116–129

```
118 Вызывает self.setCurrentIndex(0)
120 Записывает в selected_values значение []
121 Записывает в selected_strings значение []
122 Цикл — for i in range(self.count())
123   Записывает в item значение self.model().item(i, 0)
124   Если item.checkState() == QtCore.Qt.Checked
125     Вызывает selected_values.append(self.itemData(i))
126     Вызывает selected_strings.append(self.itemText(i))
128 Вызывает self.setEditText(self.separator.join(selected_strings))
129 Вызывает self.signal_selection_changed.emit(selected_values)
```

<a id="sym-2114595"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 136 · function

```
__init__(self, icon: QtGui.QIcon = None, icon_size: int = 25, parent=None)
```

AST · строки 136–149

```
137 Вызывает super().__init__(parent=parent)
139 Записывает в drop_down_arrow_size значение 15
140 Если icon is not None
141   Вызывает self.addItem(icon, "")
142   Вызывает self.setFixedWidth(icon_size + drop_down_arrow_size)
143 Иначе
144   Вызывает self.addItem("")
145   Вызывает self.setFixedWidth(drop_down_arrow_size)
147 Вызывает self.model().setData(self.model().index(0, 0), QtCore.QSize(100, 100), QtCore.Qt.SizeHintRole)
148 Вызывает self.view().setRowHidden(0, True)
149 Вызывает self.currentIndexChanged.connect(self._on_index_changed)
```

<a id="sym-2114596"></a>

## _on_index_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 151 · function

```
_on_index_changed(self, index: int)
```

AST · строки 151–155

```
152 Записывает в selected_item значение self.itemText(index)
153 Вызывает self.on_select_option.emit(selected_item)
155 Вызывает self.setCurrentIndex(0)
```

<a id="sym-2114597"></a>

## showPopup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 157 · function

```
showPopup(self)
```

AST · строки 157–159

```
158 Вызывает self.view().setMinimumWidth(self.view().sizeHintForColumn(0))
159 Вызывает super().showPopup()
```

<a id="sym-2114598"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 163 · function

```
__init__(self, parent = None, *, hover_focus: bool = True)
```

AST · строки 163–172

```
164 Вызывает super().__init__(parent)
167 Вызывает self.setFocusPolicy(QtCore.Qt.TabFocus)
172 Записывает в self.hover_focus значение hover_focus
```

<a id="sym-2114599"></a>

## enterEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 174 · function

```
enterEvent(self, event)
```

AST · строки 174–177

```
175 Вызывает super().enterEvent(event)
176 Если self.hover_focus
177   Вызывает self.setFocus()
```

<a id="sym-2114600"></a>

## leaveEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 179 · function

```
leaveEvent(self, event)
```

AST · строки 179–182

```
180 Вызывает super().leaveEvent(event)
181 Если self.hover_focus
182   Вызывает self.clearFocus()
```

<a id="sym-2114601"></a>

## create

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 185 · function

```
create( cls, icon_off=None, icon_on=None, icon_hover_on=None, icon_hover=None, icon_disabled_on=None, icon_disabled=None, icon_size=None, checkable=True, checked=False, tool_tip=None, *, hover_focus: bool = True, name: Optional[str] = None )
```

AST · строки 185–248

```
197 Записывает в button значение ControlQPushButton(hover_focus=hover_focus)
199 Если name
200   Вызывает button.setObjectName(name)
202 Вызывает set_qt_property(button, 'no_background', True)
204 Записывает в icon значение QtGui.QIcon()
205 Обновляет pixmap операцией : Optional[QtGui.QPixmap] = с None
207 Если icon_off
208   Записывает в pixmap значение QtGui.QPixmap(icon_off)
209   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Normal, QtGui.QIcon.Off)
211 Если icon_on
212   Записывает в pixmap значение QtGui.QPixmap(icon_on)
213   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Normal, QtGui.QIcon.On)
215 Если icon_hover
216   Записывает в pixmap значение QtGui.QPixmap(icon_hover)
217   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Active, QtGui.QIcon.Off)
219 Если icon_hover_on
220   Записывает в pixmap значение QtGui.QPixmap(icon_hover_on)
221   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Active, QtGui.QIcon.On)
223 Если icon_disabled
224   Записывает в pixmap значение QtGui.QPixmap(icon_disabled)
225   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Disabled, QtGui.QIcon.Off)
227 Если icon_disabled_on
228   Записывает в pixmap значение QtGui.QPixmap(icon_disabled)
229   Вызывает icon.addPixmap(pixmap, QtGui.QIcon.Disabled, QtGui.QIcon.On)
231 Вызывает button.setIcon(icon)
233 Если pixmap and not icon_size
234   Записывает в icon_size значение pixmap.rect().size()
236 Если icon_size
237   Вызывает button.setIconSize(icon_size)
239 Вызывает button.setMinimumSize(25, 35)
241 Если tool_tip
242   Вызывает button.setToolTip(tool_tip)
244 Если checkable
245   Вызывает button.setCheckable(checkable)
246   Вызывает button.setChecked(checked)
248 Возвращает button
```

<a id="sym-2114602"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 252 · function

```
__init__(self, parent=None)
```

AST · строки 252–259

```
253 Вызывает super().__init__(parent)
255 Если not self.isReadOnly()
256   Вызывает set_qt_property(self, "frameless", True)
258 Записывает в self.current_text значение None
259 Записывает в self.is_valid значение True
```

<a id="sym-2114603"></a>

## enterEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 261 · function

```
enterEvent(self, event)
```

AST · строки 261–265

```
262 Вызывает super().enterEvent(event)
264 Если not self.isReadOnly()
265   Вызывает set_qt_property(self, "frameless", False)
```

<a id="sym-2114604"></a>

## leaveEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 267 · function

```
leaveEvent(self, event)
```

AST · строки 267–274

```
268 Вызывает super().leaveEvent(event)
270 Если self.hasFocus()
271   Завершает вызов без значения
273 Если not self.isReadOnly()
274   Вызывает set_qt_property(self, "frameless", True)
```

<a id="sym-2114605"></a>

## focusInEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 276 · function

```
focusInEvent(self, e)
```

AST · строки 276–283

```
277 Вызывает super().focusInEvent(e)
280 Записывает в self.current_text значение self.text()
282 Если not self.isReadOnly()
283   Вызывает set_qt_property(self, "frameless", False)
```

<a id="sym-2114606"></a>

## focusOutEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 285 · function

```
focusOutEvent(self, e)
```

AST · строки 285–295

```
286 Вызывает super().focusOutEvent(e)
288 Если not self.isReadOnly()
289   Вызывает set_qt_property(self, "frameless", True)
291 Если not self.is_valid
292   Вызывает self.setText(self.current_text)
293   Записывает в self.is_valid значение True
295   Вызывает set_qt_property(self, "error", False)
```

<a id="sym-2114607"></a>

## keyPressEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 297 · function

```
keyPressEvent(self, e)
```

AST · строки 297–305

```
298 Вызывает super().keyPressEvent(e)
300 Если e.key() == QtCore.Qt.Key_Return or e.key() == QtCore.Qt.Key_Enter
301   Если self.is_valid
302     Вызывает self.clearFocus()
303 Иначе, если e.key() == QtCore.Qt.Key_Escape
304   Вызывает self.setText(self.current_text)
305   Вызывает self.clearFocus()
```

<a id="sym-2114608"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 309 · function

```
__init__(self)
```

AST · строки 309–321

```
310 Вызывает super().__init__()
312 Вызывает self.setCheckable(True)
313 Вызывает self.setStyleSheet( 'QGroupBox::indicator:checked:hover {image: url(:icons/images/tree_arrow_expanded_hovered.png);}' 'QGroupBox::indicator:checked {image: url(:icons/images/tree_arrow_expanded.png);}' 'QGroupBox::indicator:unchecked:hover {image: url(:icons/images/tree_arrow_collapsed_hovered.png);}' 'QGroupBox::indicator:unchecked {image: url(:icons/images/tree_arrow_collapsed.png);}' )
320 Вызывает self.toggled.connect(self._on_set_expanded)
321 Вызывает self.setChecked(True)
```

<a id="sym-2114609"></a>

## is_expanded

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 324 · function

```
is_expanded(self)
```

AST · строки 324–325

```
325 Возвращает self.isChecked()
```

<a id="sym-2114610"></a>

## set_expanded

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 327 · function

```
set_expanded(self, value: bool)
```

AST · строки 327–332

```
328 Если value and not self.is_expanded or not value and self.is_expanded
329   Вызывает self._on_set_expanded(value)
330   Вызывает self.blockSignals(True)
331   Вызывает self.setChecked(value)
332   Вызывает self.blockSignals(False)
```

<a id="sym-2114611"></a>

## _on_set_expanded

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 334 · function

```
_on_set_expanded(self, should_expand: bool)
```

AST · строки 334–341

```
335 Если should_expand
336   Вызывает self.setMaximumHeight(self._original_maximum_height)
337 Иначе
338   Записывает в self._original_maximum_height значение self.maximumHeight()
340   Записывает в safety_margin значение 6
341   Вызывает self.setMaximumHeight(self.fontMetrics().height() + safety_margin)
```

<a id="sym-2114612"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 347 · function

```
__init__(self, parent)
```

AST · строки 347–348

```
348 Вызывает super().__init__(parent)
```

<a id="sym-2114613"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 351 · function

```
__init__(self, parent)
```

AST · строки 351–369

```
352 Вызывает super().__init__(parent)
354 Записывает в self.HEIGHT значение 15
356 Записывает в self.item_list значение self.CustomQList(self)
357 Вызывает self.item_list.setViewportMargins(0, self.HEIGHT, 0, 0)
358 Вызывает self.setView(self.item_list)
359 Вызывает self.setModel(self.item_list.model())
360 Вызывает self.resize(300,self.size().height())
361 Записывает в self.search_line значение QtWidgets.QLineEdit(self.view())
362 Вызывает self.search_line.setVisible(False)
363 Вызывает self.search_line.setPlaceholderText("Search")
365 Вызывает self.search_line.textChanged.connect(self.text_changed)
366 Записывает в self.wheel_only_on_focus значение True
369 Обновляет self._item_index_map операцией : Optional[Dict[str, int]] = с None
```

<a id="sym-2114614"></a>

## showPopup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 371 · function

```
showPopup(self)
```

AST · строки 371–385

```
372 Вызывает super().showPopup()
374 Записывает в MARGIN значение 10
375 Записывает в XPOS значение MARGIN/2
376 Записывает в YPOS значение 2
378 Вызывает self.search_line.setGeometry( XPOS, YPOS, self.view().width() - MARGIN*2.5, self.HEIGHT)
380 Вызывает self.search_line.setVisible(True)
382 Записывает в self.CB_item_text значение [self.itemText(i) for i in range(self.count())]
385 Записывает в self._item_index_map значение None
```

<a id="sym-2114615"></a>

## hidePopup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 387 · function

```
hidePopup(self)
```

AST · строки 387–391

```
388 Вызывает super().hidePopup()
390 Вызывает self.search_line.setVisible(False)
391 Вызывает self.search_line.clear()
```

<a id="sym-2114616"></a>

## text_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 393 · function

```
text_changed(self, text: str)
```

AST · строки 393–429

```
396 Если not text
397   Цикл — for i in range(len(self.CB_item_text))
398     Вызывает self.view().setRowHidden(i, False)
399   Завершает вызов без значения
401 Записывает в text_lower значение text.lower()
404 Если self._item_index_map is None
405   Записывает в self._item_index_map значение {item: i for i, item in enumerate(self.CB_item_text)}
408 Записывает в visibility_changes значение []
410 Цикл — for item in self.CB_item_text
411   Записывает в index значение self._item_index_map.get(item)
414   Если index is None
415     Вызывает LOGGER.warning(f"SearchableComboBox: Item '{item}' unexpectedly not found in index map, rebuilding map")
416     Записывает в self._item_index_map значение {item: i for i, item in enumerate(self.CB_item_text)}
417     Записывает в index значение self._item_index_map[item]
419   Записывает в should_show значение text_lower in item.lower()
420   Записывает в current_hidden значение self.view().isRowHidden(index)
422   Если should_show and current_hidden
423     Вызывает visibility_changes.append((index, False))
424   Иначе, если not should_show and not current_hidden
425     Вызывает visibility_changes.append((index, True))
428 Цикл — for index, hidden in visibility_changes
429   Вызывает self.view().setRowHidden(index, hidden)
```

<a id="sym-2114617"></a>

## wheelEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 431 · function

```
None wheelEvent(self, event)
```

AST · строки 431–437

```
433 Если self.wheel_only_on_focus
434   Если self.hasFocus()
435     Вызывает super().wheelEvent(event)
436 Иначе
437   Вызывает super().wheelEvent(event)
```

<a id="sym-2114618"></a>

## fixup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 445 · function

```
fixup(self, input: str)
```

AST · строки 445–446

```
446 Возвращает self.INVALID_CHARS_RE.sub('', input)
```

<a id="sym-2114619"></a>

## validate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 448 · function

```
validate(self, input: str, pos: int)
```

AST · строки 448–460

```
449 Записывает в input_len значение len(input)
450 Если input_len == 0 or input_len > 255
451   Возвращает QtGui.QValidator.Intermediate
453 Если input[-1] == '.'
454   Записывает в input значение input[:-1]
456 Цикл — for segment in input.split('.')
457   Если not self.VALID_SEGMENT_RE.match(segment)
458     Возвращает QtGui.QValidator.Intermediate
460 Возвращает QtGui.QValidator.Acceptable
```

<a id="sym-2114620"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 474 · function

```
__init__(self, name: str)
```

AST · строки 474–477

```
475 Вызывает super().__init__()
476 Записывает в self.name значение name
477 Записывает в self.signals значение self.Signals()
```

<a id="sym-2114621"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 479 · function

```
run(self)
```

AST · строки 479–485

```
480 Записывает в addrs значение list[str]()
481 Защищённый блок — try
482   Записывает в (_, _, addrs) значение socket.gethostbyname_ex(self.name)
483   Обработчик исключения — except socket.gaierror
484     Операция — pass
485 Вызывает self.signals.result.emit(addrs)
```

<a id="sym-2114622"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 487 · function

```
__init__(self, parent=None)
```

AST · строки 487–499

```
488 Вызывает super().__init__(parent=parent)
490 Записывает в self.runnable значение AddressComboBox.ResolverRunnable('')
491 Записывает в self.resolving значение False
492 Записывает в self.debounce значение QtCore.QTimer()
493 Вызывает self.debounce.setSingleShot(True)
494 Вызывает self.debounce.timeout.connect(self.on_text_settled)
496 Вызывает self.setEditable(True)
497 Вызывает self.lineEdit().setValidator(HostnameValidator())
498 Вызывает self.lineEdit().textChanged.connect(self.on_text_changed)
499 Вызывает self.lineEdit().editingFinished.connect(self.on_editing_finished)
```

<a id="sym-2114623"></a>

## start_resolve

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 501 · function

```
start_resolve(self)
```

AST · строки 501–510

```
502 Если self.resolving
503   Возвращает False
505 Записывает в name значение self.lineEdit().text()
506 Записывает в self.runnable значение AddressComboBox.ResolverRunnable(name)
507 Вызывает self.runnable.signals.result.connect(self.on_resolver_result)
508 Вызывает QtCore.QThreadPool.globalInstance().start(self.runnable)
509 Записывает в self.resolving значение True
510 Возвращает True
```

<a id="sym-2114624"></a>

## on_text_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 512 · function

```
on_text_changed(self, new_text: str)
```

AST · строки 512–522

```
513 Если not self.lineEdit().hasAcceptableInput()
514   Вызывает set_qt_property(self, 'validation', 'invalid')
515   Вызывает self.debounce.stop()
516   Завершает вызов без значения
518 Вызывает set_qt_property(self, 'validation', 'intermediate')
521 Записывает в SETTLE_WAIT_MILLISEC значение 1000
522 Вызывает self.debounce.start(SETTLE_WAIT_MILLISEC)
```

<a id="sym-2114625"></a>

## on_editing_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 524 · function

```
on_editing_finished(self)
```

AST · строки 524–532

```
525 Вызывает self.debounce.stop()
527 Если not self.lineEdit().hasAcceptableInput()
528   Вызывает set_qt_property(self, 'validation', 'invalid')
529   Завершает вызов без значения
531 Вызывает set_qt_property(self, 'validation', 'intermediate')
532 Вызывает self.start_resolve()
```

<a id="sym-2114626"></a>

## on_text_settled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 534 · function

```
on_text_settled(self)
```

AST · строки 534–535

```
535 Вызывает self.start_resolve()
```

<a id="sym-2114627"></a>

## on_resolver_result

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 537 · function

```
on_resolver_result(self, addrs: list[str])
```

AST · строки 537–551

```
538 Записывает в self.resolving значение False
540 Записывает в current_text значение self.lineEdit().text()
541 Записывает в last_resolved значение self.runnable.name
543 Если current_text != last_resolved
545   Вызывает self.start_resolve()
546   Завершает вызов без значения
548 Если len(addrs) == 0
549   Вызывает set_qt_property(self, 'validation', 'invalid')
550 Иначе
551   Вызывает set_qt_property(self, 'validation', 'succeeded')
```

<a id="sym-2114628"></a>

## set_qt_property

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 554 · function

```
set_qt_property( widget: QtWidgets.QWidget, prop, value, *, update_box_model: bool = True, recursive_refresh: bool = False )
```

AST · строки 554–573

```
559 Операция — '''
    Set a dynamic property on the specified widget, and also recalculate its
    styling to take the property change into account.

    Args:
        widget: The widget for which to trigger a style refresh.
        prop: The name of the dynamic property to set.
        value: The new value of the dynamic property `prop`.
        update_box_model: Whether to trigger the more expensive update steps
            required for style changes that impact the box model of the widget.
        recursive: Whether to also refresh the styling of all child widgets.
    '''
571 Вызывает widget.setProperty(prop, value)
572 Вызывает refresh_qt_styles(widget, update_box_model=update_box_model, recursive=recursive_refresh)
```

<a id="sym-2114629"></a>

## refresh_qt_styles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/switchboard_widgets.py, строка 576 · function

```
refresh_qt_styles( widget: QtWidgets.QWidget, *, update_box_model: bool = True, recursive: bool = False )
```

AST · строки 576–602

```
581 Операция — '''
    Recalculate a Qt widget's styling (and optionally its children's styling).

    Args:
        widget: The widget for which to trigger a style refresh.
        update_box_model: Whether to perform the more expensive update steps
            required for style changes that impact the box model of the widget.
        recursive: Whether to also refresh the styling of all child widgets.
    '''
590 Вызывает widget.style().unpolish(widget)
591 Вызывает widget.style().polish(widget)
593 Если update_box_model
594   Записывает в style_change_event значение QtCore.QEvent(QtCore.QEvent.StyleChange)
595   Вызывает QtWidgets.QApplication.sendEvent(widget, style_change_event)
596   Вызывает widget.update()
597   Вызывает widget.updateGeometry()
599 Если recursive
600   Цикл — for child in widget.findChildren(QtWidgets.QWidget)
601     Вызывает refresh_qt_styles(child, recursive=True, update_box_model=update_box_model)
```

<a id="sym-2114630"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 15 · function

```
__init__(self, name: str)
```

AST · строки 15–19

```
16 Записывает в self.lock значение threading.Lock()
17 Обновляет self.process операцией : Optional[subprocess.Popen] = с None
18 Записывает в self.name значение name
19 Записывает в self.requires_elevation значение False
```

<a id="sym-2114631"></a>

## exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 21 · function

```
exe_path(self)
```

AST · строки 21–23

```
22 Операция — ''' Returns the expected executable path. Extension not included '''
23 Возвращает ""
```

<a id="sym-2114632"></a>

## exe_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 25 · function

```
exe_name(self)
```

AST · строки 25–26

```
26 Возвращает os.path.split(self.exe_path())[1]
```

<a id="sym-2114633"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 28 · function

```
launch( self, args: Optional[list[str]] = None, allow_duplicate: bool = False )
```

AST · строки 28–58

```
33 Операция — ''' Launches this application with the given arguments '''
34 Если args is None
35   Записывает в args значение []
37 Вызывает args.insert(0, self.exe_path())
38 Записывает в cmdline значение ' '.join(args)
40 В контексте — with self.lock
41   Если (not allow_duplicate) and self.is_running()
42     Возвращает False
44   Если not os.path.exists(self.exe_path())
45     Вызывает LOGGER.error( f"Could not find '{self.name}' at '{self.exe_path()}'. " "Has it been built?")
48     Возвращает False
50   Вызывает LOGGER.debug(f"Launching '{cmdline}' ...")
52   Записывает в shell значение True if self.requires_elevation else False
53   Записывает в creationflags значение 0
54   Если hasattr(subprocess, 'CREATE_NEW_CONSOLE')
55     Записывает в creationflags значение subprocess.CREATE_NEW_CONSOLE
56   Вызывает subprocess.Popen(cmdline, shell=shell, creationflags=creationflags)
58 Возвращает True
```

<a id="sym-2114634"></a>

## poll_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 60 · function

```
poll_process(self)
```

AST · строки 60–61

```
61 Возвращает sb_utils.PollProcess(self.exe_name())
```

<a id="sym-2114635"></a>

## is_running

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 63 · function

```
is_running(self)
```

AST · строки 63–69

```
64 Если self.process and (self.process.poll() is None)
65   Возвращает True
66 Иначе, если self.poll_process().poll() is None
67   Возвращает True
69 Возвращает False
```

<a id="sym-2114636"></a>

## terminate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/application_launcher.py, строка 71 · function

```
terminate(self, bypolling=False)
```

AST · строки 71–75

```
72 Если not bypolling and self.process
73   Вызывает self.process.terminate()
74 Иначе
75   Вызывает self.poll_process().kill()
```

<a id="sym-2114637"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/insights_launcher.py, строка 9 · function

```
__init__(self, name:str = 'UnrealInsights')
```

AST · строки 9–10

```
10 Вызывает super().__init__(name)
```

<a id="sym-2114638"></a>

## exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/insights_launcher.py, строка 13 · function

```
exe_path(self)
```

AST · строки 13–14

```
14 Возвращает CONFIG.engine_exe_path(CONFIG.ENGINE_DIR.get_value(), "UnrealInsights")
```

<a id="sym-2114639"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/listener_launcher.py, строка 9 · function

```
__init__(self, name:str = 'SwitchboardListener')
```

AST · строки 9–10

```
10 Вызывает super().__init__(name)
```

<a id="sym-2114640"></a>

## exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/listener_launcher.py, строка 13 · function

```
exe_path(self)
```

AST · строки 13–14

```
14 Возвращает CONFIG.listener_path()
```

<a id="sym-2114641"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/sblhelper_launcher.py, строка 9 · function

```
__init__(self, name:str = 'SwitchboardListenerHelper')
```

AST · строки 9–13

```
10 Вызывает super().__init__(name)
13 Записывает в self.requires_elevation значение True
```

<a id="sym-2114642"></a>

## exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/tools/sblhelper_launcher.py, строка 16 · function

```
exe_path(self)
```

AST · строки 16–17

```
17 Возвращает CONFIG.sblhelper_path()
```

<a id="sym-2114643"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 44 · function

```
__init__(self)
```

AST · строки 44–63

```
45 Обновляет self._engine_plugin_paths операцией : list[Path] = с []
46 Обновляет self._project_plugin_paths операцией : list[Path] = с []
47 Обновляет self._external_plugin_paths операцией : list[Path] = с []
49 Обновляет self._engine_dir операцией : Optional[Path] = с None
50 Обновляет self._uproject_path операцией : Optional[Path] = с None
53 Обновляет self._addl_plugin_dirs операцией : list[PurePath] = с []
54 Обновляет self._disabled_plugins операцией : set[str] = с set()
57 Обновляет self._plugin_map операцией : dict[str, UnrealPlugin] = с {}
60 Обновляет self._content_dir_map операцией : dict[Path, UnrealPlugin] = с {}
63 Обновляет self._enabled_project_plugins операцией : list[UnrealPlugin] = с []
```

<a id="sym-2114644"></a>

## engine_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 66 · function

```
Optional[Path] engine_dir(self)
```

AST · строки 66–67

```
67 Возвращает self._engine_dir
```

<a id="sym-2114645"></a>

## uproject_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 70 · function

```
Optional[Path] uproject_path(self)
```

AST · строки 70–71

```
71 Возвращает self._uproject_path
```

<a id="sym-2114646"></a>

## set_engine_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 73 · function

```
set_engine_dir(self, in_dir: Optional[Path])
```

AST · строки 73–83

```
74 Если self._engine_dir == in_dir
75   Завершает вызов без значения
77 Вызывает self._engine_plugin_paths.clear()
78 Записывает в self._engine_dir значение in_dir
79 Если in_dir
80   Записывает в self._engine_plugin_paths значение self.find_plugins_in_dir( in_dir / 'Plugins')
83 Вызывает self._refresh_plugin_map()
```

<a id="sym-2114647"></a>

## set_uproject_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 85 · function

```
set_uproject_path(self, in_path: Optional[Path])
```

AST · строки 85–158

```
86 Если self.uproject_path == in_path
87   Завершает вызов без значения
89 Вызывает self._project_plugin_paths.clear()
90 Вызывает self._external_plugin_paths.clear()
92 Вызывает self._addl_plugin_dirs.clear()
93 Вызывает self._disabled_plugins.clear()
94 Вызывает self._enabled_project_plugins.clear()
96 Записывает в self._uproject_path значение in_path
97 Если not self._uproject_path
98   Завершает вызов без значения
100 Защищённый блок — try
101   В контексте — with open(self._uproject_path, encoding='utf-8') as f
102     Обновляет uproj операцией : dict[str, Any] = с json.load(f)
103   Обработчик исключения — except Exception as exc
104     Вызывает logging.error('Error parsing .uproject JSON for %s', self._uproject_path, exc_info=exc)
106     Записывает в self._uproject_path значение None
107     Завершает вызов без значения
109 Записывает в proj_dir значение self._uproject_path.parent
110 Записывает в proj_plugin_path значение proj_dir / 'Plugins'
111 Записывает в self._project_plugin_paths значение self.find_plugins_in_dir(proj_plugin_path)
114 Записывает в self._addl_plugin_dirs значение [ PurePath(x) for x in uproj.get('AdditionalPluginDirectories', []) ]
119 Цикл — for addl_dir in self._addl_plugin_dirs
120   Записывает в addl_plugins значение self.find_plugins_in_dir(proj_dir / addl_dir)
121   Вызывает self._external_plugin_paths.extend(addl_plugins)
124 Обновляет proj_plugin_refs операцией : list[dict[str, Any]] = с uproj.get('Plugins', [])
125 Цикл — for ref in proj_plugin_refs
126   Обновляет ref_name операцией : Optional[str] = с ref.get('Name')
127   Если ref_name is None
128     Вызывает logging.error('Error parsing %s: ' 'Plugin references must have a "Name" field', in_path)
131     Переходит к следующей итерации — continue
133   Обновляет ref_enabled операцией : Optional[bool] = с ref.get('Enabled')
134   Если ref_enabled is None
135     Вызывает logging.error('Error parsing %s: ' 'Plugin references must have an "Enabled" field', in_path)
138     Переходит к следующей итерации — continue
140   Если not ref_enabled
141     Вызывает self._disabled_plugins.add(ref_name)
144 Вызывает self._refresh_plugin_map()
147 Цикл — for plugin_path in (self._project_plugin_paths + self._external_plugin_paths)
149   Записывает в plugin_name значение plugin_path.stem
151   Если plugin_name in self._disabled_plugins
152     Переходит к следующей итерации — continue
154   Если plugin := self.get_plugin_by_name(plugin_name)
155     Вызывает self._enabled_project_plugins.append(plugin)
156   Иначе
157     Вызывает logging.warning("Couldn't find enabled project plugin %s", plugin_path)
```

<a id="sym-2114648"></a>

## content_to_file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 160 · function

```
Optional[Path] content_to_file_path( self, path: Union[UnrealPath, str] )
```

AST · строки 160–193

```
164 Операция — '''
    Given an Unreal content path beginning with e.g. `/Game/...` or
    `/PluginName/...` map it to the corresponding local file or directory.
    '''
169 Если isinstance(path, str)
170   Записывает в path значение UnrealPath(path)
172 Если not path.is_absolute() or len(path.parts) < 2
173   Вызывает logging.error('Not an absolute path: %s', path)
174   Возвращает None
176 Записывает в mount_name значение path.parts[1]
177 Записывает в rest значение path.relative_to(f'/{mount_name}/')
179 Если rest.name
181   Если (dot_idx := rest.name.find('.')) != -1
182     Записывает в rest значение rest.parent / rest.name[:dot_idx]
184 Если mount_name == PROJECT_CONTENT_MOUNT_NAME
185   Операция — assert self._uproject_path
186   Возвращает self._uproject_path.parent / 'Content' / rest
187 Иначе
188   Записывает в plugin значение self.get_plugin_by_name(mount_name)
189   Если plugin is None
190     Вызывает logging.warning('Unknown mount point for path %s', path)
191     Возвращает None
193   Возвращает plugin.plugin_content_path / rest
```

<a id="sym-2114649"></a>

## file_to_content_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 195 · function

```
Optional[UnrealPath] file_to_content_path( self, path: Union[Path, str] )
```

AST · строки 195–230

```
199 Операция — '''
    Given a file or directory path, map it to the corresponding Unreal
    content path (relative to the project or plugin content mount point).
    '''
204 Если isinstance(path, str)
205   Записывает в path значение Path(path)
207 Операция — assert self._uproject_path
208 Записывает в project_content_path значение self._uproject_path.parent / 'Content'
210 Если path.is_relative_to(project_content_path)
211   Записывает в rest значение path.relative_to(project_content_path)
214   Если rest.suffix
215     Записывает в rest значение rest.with_suffix('')
217   Возвращает UnrealPath(PROJECT_CONTENT_MOUNT_POINT) / rest
219 Цикл — for parent in path.parents
220   Если plugin := self.get_plugin_by_content_dir(parent)
221     Записывает в rest значение path.relative_to(parent)
224     Если rest.suffix
225       Записывает в rest значение rest.with_suffix('')
227     Возвращает plugin.mounted_path / rest
229 Вызывает logging.warning('Failed to resolve content path "%s"', path)
230 Возвращает None
```

<a id="sym-2114650"></a>

## get_plugin_by_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 232 · function

```
Optional[UnrealPlugin] get_plugin_by_name(self, name: str)
```

AST · строки 232–233

```
233 Возвращает self._plugin_map.get(name)
```

<a id="sym-2114651"></a>

## get_plugin_by_content_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 235 · function

```
Optional[UnrealPlugin] get_plugin_by_content_dir( self, in_dir: Path )
```

AST · строки 235–239

```
239 Возвращает self._content_dir_map.get(in_dir)
```

<a id="sym-2114652"></a>

## find_plugins_in_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 241 · function

```
list[Path] find_plugins_in_dir(self, in_path: Path)
```

AST · строки 241–269

```
242 Вызывает logging.debug('Discovering plugins in path "%s"', in_path)
244 Записывает в start_time значение time.perf_counter()
247 Записывает в skip_dirs значение {'content'}
249 Обновляет found_plugins операцией : list[Path] = с []
250 Записывает в suffix значение '.uplugin'
252 Цикл — for dirpath, dirs, files in os.walk(in_path, topdown=True): # prune subtrees whose name is in skip_dirs
254   Записывает в dirs[:] значение [d for d in dirs if d.lower() not in skip_dirs]
256   Цикл — for fname in files
257     Если fname.lower().endswith(suffix)
258       Вызывает found_plugins.append(Path(dirpath) / fname)
261       Вызывает dirs.clear()
262       Выходит из ближайшего цикла или switch — break
264 Записывает в end_time значение time.perf_counter()
266 Вызывает logging.debug('Discovered %i plugins in %.2f seconds', len(found_plugins), end_time - start_time)
269 Возвращает found_plugins
```

<a id="sym-2114653"></a>

## enabled_project_plugins

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 272 · function

```
list[UnrealPlugin] enabled_project_plugins(self)
```

AST · строки 272–273

```
273 Возвращает self._enabled_project_plugins
```

<a id="sym-2114654"></a>

## addl_plugin_dirs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 276 · function

```
list[PurePath] addl_plugin_dirs(self)
```

AST · строки 276–278

```
277 Операция — ''' Returns the relative path fragments from the uproject JSON. '''
278 Возвращает self._addl_plugin_dirs
```

<a id="sym-2114655"></a>

## _refresh_plugin_map

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 280 · function

```
_refresh_plugin_map(self)
```

AST · строки 280–305

```
281 Вызывает self._plugin_map.clear()
282 Вызывает self._content_dir_map.clear()
285 Обновляет plugin_lists операцией : list[tuple[list[Path], UnrealPluginType]] = с [ (self._engine_plugin_paths, UnrealPluginType.Engine), (self._external_plugin_paths, UnrealPluginType.External), (self._project_plugin_paths, UnrealPluginType.Project), ]
291 Цикл — for plugin_list, plugin_type in plugin_lists
292   Цикл — for plugin_path in plugin_list
293     Записывает в plugin_name значение plugin_path.stem
296     Если existing := self._plugin_map.get(plugin_name)
297       Вызывает logging.warning('Plugin at "%s" superceded by "%s"', existing.uplugin_file_path, plugin_path)
300     Записывает в plugin значение UnrealPlugin(plugin_path, plugin_type=plugin_type)
302     Записывает в self._plugin_map[plugin_name] значение plugin
304 Записывает в self._content_dir_map значение {x.plugin_content_path: x for x in self._plugin_map.values()}
```

<a id="sym-2114656"></a>

## from_plugin_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 315 · function

```
Optional[UnrealPlugin] from_plugin_path( cls, plugin_path: Union[Path, str] )
```

AST · строки 315–360

```
319 Операция — '''
    Get an UnrealPlugin object based on the given file system path.

    The provided path can be either a file path to an Unreal Engine
    ".uplugin" file or a path to the plugin directory that contains
    a ".uplugin" file. In the latter case, the directory will be
    searched for the ".uplugin" file.
    '''
327 Если not isinstance(plugin_path, Path)
328   Записывает в plugin_path значение Path(plugin_path)
330 Если not plugin_path.exists()
331   Вызывает logging.warning( 'Cannot find uplugin file or plugin directory at ' f'path: {plugin_path}')
334   Возвращает None
336 Если (plugin_path.is_file() and plugin_path.suffix.casefold() == '.uplugin')
338   Возвращает cls(plugin_path)
340 Если not plugin_path.is_dir()
341   Вызывает logging.warning(f'Plugin path is not a directory: {plugin_path}')
342   Возвращает None
344 Записывает в uplugin_file_paths значение list(plugin_path.glob('*.uplugin'))
345 Если not uplugin_file_paths
346   Вызывает logging.warning( f'No .uplugin files found in plugin directory: {plugin_path}')
348   Возвращает None
350 Если len(uplugin_file_paths) > 1
351   Записывает в msg значение ( 'Multiple .uplugin files found in plugin directory: ' f'{plugin_path}\n    ')
354   Обновляет msg операцией += с '\n    '.join([str(p) for p in uplugin_file_paths])
355   Вызывает logging.warning(msg)
356   Возвращает None
358 Записывает в uplugin_file_path значение Path(uplugin_file_paths[0])
360 Возвращает cls(uplugin_file_path)
```

<a id="sym-2114657"></a>

## from_path_filters

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 363 · function

```
list[UnrealPlugin] from_path_filters( cls, uproject_path: Union[Path, str], filter_patterns: list[str] )
```

AST · строки 363–415

```
368 Операция — '''
    Get a list of Unreal Engine plugins matching the given path-based
    filter patterns.

    The provided path patterns can be absolute or relative. For relative
    path patterns, patterns resembling a directory name (i.e. no path
    separators) will be assumed to refer to plugin directories inside the
    Unreal Engine project (in its "Plugins" subdirectory). Otherwise,
    relative path patterns are assumed to be relative project directory
    (the directory containing the .uproject file).
    '''
379 Если not isinstance(uproject_path, Path)
380   Записывает в uproject_path значение Path(uproject_path)
382 Записывает в plugin_paths значение set()
384 Цикл — for filter_pattern in filter_patterns
385   Записывает в path_pattern значение Path(filter_pattern)
387   Если path_pattern.is_absolute()
388     Записывает в plugin_filter значение path_pattern
389   Иначе
390     Записывает в path_pattern_parts значение path_pattern.parts
391     Если len(path_pattern_parts) < 1
392       Переходит к следующей итерации — continue
394     Если len(path_pattern_parts) == 1
398       Записывает в plugin_filter значение (uproject_path.parent / 'Plugins' / path_pattern)
400     Иначе
403       Записывает в plugin_filter значение uproject_path.parent / path_pattern
405   Цикл — for plugin_path in glob.glob(str(plugin_filter))
406     Записывает в plugin_path значение Path(plugin_path).resolve()
407     Вызывает plugin_paths.add(plugin_path)
409 Обновляет unreal_plugins операцией : list[UnrealPlugin] = с []
410 Цикл — for plugin_path in sorted(list(plugin_paths))
411   Записывает в unreal_plugin значение cls.from_plugin_path(plugin_path)
412   Если unreal_plugin
413     Вызывает unreal_plugins.append(unreal_plugin)
415 Возвращает unreal_plugins
```

<a id="sym-2114658"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 417 · function

```
__init__( self, uplugin_file_path: Union[Path, str], plugin_type: UnrealPluginType = UnrealPluginType.Project, )
```

AST · строки 417–426

```
422 Если not isinstance(uplugin_file_path, Path)
423   Записывает в uplugin_file_path значение Path(uplugin_file_path)
425 Записывает в self._uplugin_file_path значение uplugin_file_path
426 Записывает в self._plugin_type значение plugin_type
```

<a id="sym-2114659"></a>

## __repr__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 428 · function

```
str __repr__(self)
```

AST · строки 428–429

```
429 Возвращает f'{self.__class__.__name__}("{self._uplugin_file_path}")'
```

<a id="sym-2114660"></a>

## uplugin_file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 432 · function

```
Path uplugin_file_path(self)
```

AST · строки 432–436

```
433 Операция — '''
    The file system path to the plugin's .uplugin file. '''
436 Возвращает self._uplugin_file_path
```

<a id="sym-2114661"></a>

## name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 439 · function

```
str name(self)
```

AST · строки 439–443

```
440 Операция — '''
    The name of the plugin.
    '''
443 Возвращает self._uplugin_file_path.stem
```

<a id="sym-2114662"></a>

## plugin_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 446 · function

```
Path plugin_dir(self)
```

AST · строки 446–450

```
447 Операция — '''
    The file system path to the root directory of the plugin.
    '''
450 Возвращает self._uplugin_file_path.parents[0]
```

<a id="sym-2114663"></a>

## plugin_content_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 453 · function

```
Path plugin_content_path(self)
```

AST · строки 453–459

```
454 Операция — '''
    The file system path to the plugin's "Content" directory. This is the directory that gets mounted in Unreal Engine. '''
459 Возвращает self.plugin_dir / 'Content'
```

<a id="sym-2114664"></a>

## mounted_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 462 · function

```
UnrealPath mounted_path(self)
```

AST · строки 462–470

```
463 Операция — '''
    The root content path of the plugin when its "Content" directory is
    mounted in Unreal Engine.
    '''
470 Возвращает UnrealPath(f'/{self.name}')
```

<a id="sym-2114665"></a>

## plugin_type

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ue_plugin_utils.py, строка 473 · function

```
UnrealPluginType plugin_type(self)
```

AST · строки 473–475

```
474 Операция — ''' The type of this plugin. '''
475 Возвращает self._plugin_type
```

<a id="sym-2114666"></a>

## get_sb_buildver

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 27 · function

```
get_sb_buildver(*, force_refresh=False)
```

AST · строки 27–53

```
28 Операция — ''' Return the JSON dict of Build.version in the Switchboard source tree. '''
29 Операция — global _CACHED_SB_BUILDVER
31 Если _CACHED_SB_BUILDVER is None or force_refresh
37   Записывает в sbmod_dir значение pathlib.Path(os.path.dirname(sys.modules['switchboard'].__file__))
39   Цикл — for parent in sbmod_dir.parents
40     Если parent.name == 'Engine'
41       Записывает в buildver_path значение parent / 'Build' / 'Build.version'
42       Защищённый блок — try
43         В контексте — with open(buildver_path, 'r', encoding='utf-8') as f
44           Записывает в _CACHED_SB_BUILDVER значение json.load(f)
45         Обработчик исключения — except Exception as e
46           Вызывает logging.warning(f'Error while reading {buildver_path}: {e}', exc_info=True)
48       Выходит из ближайшего цикла или switch — break
50 Если _CACHED_SB_BUILDVER is None
51   Записывает в _CACHED_SB_BUILDVER значение {}
53 Возвращает _CACHED_SB_BUILDVER
```

<a id="sym-2114667"></a>

## find_bin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 56 · function

```
Optional[pathlib.Path] find_bin( dir_to_look_under: Optional[pathlib.Path] = None )
```

AST · строки 56–89

```
59 Записывает в ugs_dir значение dir_to_look_under
61 Если not ugs_dir
62   Записывает в env_ugs_path значение shutil.which('ugs')
63   Если env_ugs_path
64     Записывает в ugs_dir значение pathlib.Path(env_ugs_path).parent
65   Иначе, если sys.platform.startswith('win')
66     Записывает в ugs_dir значение os.path.join('${LOCALAPPDATA}', 'UnrealGameSync', 'Latest')
72 Записывает в INSTALL_PATH_SUGGESTION значение ( 'Ensure that UGS is installed on the target device. If it is already ' 'installed, then either make sure the `ugs` command is globally ' 'available, or specify the directory explicitly.' )
78 Если not ugs_dir
79   Вызывает logging.error('Could not determine where to find the UnrealGameSync ' 'library (ugs.dll). ' + INSTALL_PATH_SUGGESTION)
81   Возвращает None
83 Записывает в ugs_bin_path значение os.path.join(os.path.expandvars(ugs_dir), 'ugs.dll')
84 Если not os.path.exists(ugs_bin_path)
85   Вызывает logging.error(f"Failed to find '{ugs_bin_path}'. " + INSTALL_PATH_SUGGESTION)
87   Возвращает None
89 Возвращает pathlib.Path(ugs_bin_path)
```

<a id="sym-2114668"></a>

## setup_dependencies

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 92 · function

```
int setup_dependencies( ue_engine_dir: pathlib.Path )
```

AST · строки 92–133

```
95 Вызывает logging.debug('Verifying UnrealGameSync dependencies.')
97 Если sys.platform.startswith('win')
98   Записывает в script_name значение 'GetDotnetPath.bat'
99   Записывает в dotnet_setup_script значение os.path.join(ue_engine_dir, 'Build', 'BatchFiles', script_name)
101   Записывает в dotnet_setup_args значение [dotnet_setup_script]
102 Иначе
103   Если sys.platform.startswith('darwin')
104     Записывает в platform_dirname значение 'Mac'
105   Иначе
106     Записывает в platform_dirname значение 'Linux'
108   Записывает в platform_scripts_dir значение os.path.join(ue_engine_dir, 'Build', 'BatchFiles', platform_dirname)
111   Записывает в script_name значение 'SetupEnvironment.sh'
112   Записывает в dotnet_setup_script значение os.path.join(platform_scripts_dir, script_name)
113   Записывает в dotnet_setup_args значение [dotnet_setup_script, '-dotnet', platform_scripts_dir]
116 Защищённый блок — try
117   В контексте — with subprocess.Popen(dotnet_setup_args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo() ) as proc
121     Цикл — for line in proc.stdout
122       Вызывает logging.debug(f'{script_name}> {line.decode().rstrip()}')
123   Обработчик исключения — except Exception as exc
124     Вызывает logging.error('setup_ugs_dependencies(): exception running Popen: ' f'{dotnet_setup_args}', exc_info=exc)
126     Возвращает -1
128 Если proc.returncode != 0
129   Вызывает logging.error('Unable to find a install of Dotnet SDK. Please ensure ' 'you have it installed and that `dotnet` is a globally ' 'available command.')
133 Возвращает proc.returncode
```

<a id="sym-2114669"></a>

## _find_engine_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 136 · function

```
Optional[pathlib.Path] _find_engine_dir( uproj_path: pathlib.Path )
```

AST · строки 136–147

```
139 Записывает в iter_dir значение uproj_path.parent
140 Цикл с условием — while not iter_dir.samefile(iter_dir.anchor)
141   Записывает в candidate значение iter_dir / 'Engine'
142   Если candidate.is_dir()
143     Возвращает candidate
144   Записывает в iter_dir значение iter_dir.parent
147 Возвращает None
```

<a id="sym-2114670"></a>

## _get_active_ugs_context

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 150 · function

```
Optional[dict[str,str]] _get_active_ugs_context( ugs_dll_path: pathlib.Path, cwd: Optional[pathlib.Path] = None )
```

AST · строки 150–185

```
157 Записывает в ugs_state значение {}
158 Записывает в status_args значение ['dotnet', str(ugs_dll_path), 'status']
159 Защищённый блок — try
160   В контексте — with subprocess.Popen(status_args, cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo() ) as status_proc
164     Цикл — for status_line in status_proc.stdout
165       Записывает в status_line_str значение status_line.decode().rstrip()
166       Вызывает logging.debug(f'ugs> {status_line_str}')
167       Если 'Project:' in status_line_str
168         Записывает в match значение re.match(r"Project:\s*//(\S+?)/(\S+)", status_line_str)
170         Если match
171           Записывает в ugs_state['client'] значение match.group(1)
172           Записывает в ugs_state['project'] значение match.group(2)
173       Если 'User:' in status_line_str
174         Записывает в match значение re.match(r"User:\s*(\S+)", status_line_str)
175         Если match
176           Записывает в ugs_state['user'] значение match.group(1)
177   Обработчик исключения — except Exception as exc
178     Вызывает logging.error('_get_ugs_state(): exception running Popen: ' f'{status_args}', exc_info=exc)
180     Возвращает None
182 Если not ugs_state
183   Возвращает None
185 Возвращает ugs_state
```

<a id="sym-2114671"></a>

## _set_active_ugs_context

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 188 · function

```
int _set_active_ugs_context( ugs_dll_path: pathlib.Path, ugs_settings: dict[str, str], cwd: Optional[pathlib.Path] = None )
```

AST · строки 188–212

```
196 Записывает в init_args значение ['dotnet', str(ugs_dll_path), 'init']
197 Защищённый блок — try
198   Цикл — for key, val in ugs_settings.items()
199     Вызывает init_args.append(f'-{key}={val}')
201   В контексте — with subprocess.Popen(init_args, cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo() ) as init_proc
205     Цикл — for init_line in init_proc.stdout
206       Вызывает logging.info(f'ugs> {init_line.decode().rstrip()}')
207   Обработчик исключения — except Exception as exc
208     Вызывает logging.error('_set_active_ugs_context(): exception running Popen: ' f'{init_args}', exc_info=exc)
210     Возвращает -1
212 Возвращает 0
```

<a id="sym-2114672"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 215 · function

```
int run( ugs_args: Union[str, list[str]], uproj_path: pathlib.Path, ugs_bin_dir: Optional[pathlib.Path] = None, user: Optional[str] = None, client: Optional[str] = None, output_handling_fn: Optional[Callable[[str], int]] = None, )
```

AST · строки 215–312

```
225 Если isinstance(ugs_args, str)
226   Записывает в ugs_args значение ugs_args.split()
227 Записывает в args_str значение ' '.join(ugs_args)
229 Записывает в ugs_bin_path значение find_bin(ugs_bin_dir)
230 Если not ugs_bin_path
231   Вызывает logging.error("Failed to find 'ugs.dll'. Aborting UnrealGameSync " f"command: `ugs {args_str}`")
233   Возвращает -1
235 Записывает в ue_engine_dir значение _find_engine_dir(uproj_path)
236 Если not ue_engine_dir
237   Вызывает logging.warning("Failed to locate the Unreal '/Engine/' directory. " "As a result we are unable to validate UGS " "dependencies. Ignoring and continuing on as if they " "were setup.")
242 Иначе, если setup_dependencies(ue_engine_dir) != 0
243   Вызывает logging.warning('Failed to validate UnrealGameSync dependencies. ' 'Ignoring and continuing on as if they were setup.')
246 Записывает в cwd значение uproj_path.parent
248 Вызывает logging.info("Capturing UnrealGameSync's current state.")
249 Записывает в ugs_state_to_restore значение _get_active_ugs_context(ugs_bin_path, cwd=cwd)
250 Если not ugs_state_to_restore
251   Вызывает logging.warning('Failed to capture the current state of ' 'UnrealGameSync. Will not be able to restore it after ' 'completing our operation.')
255 Вызывает logging.info('Setting UnrealGameSync context.')
257 Если ue_engine_dir
258   Записывает в sanitized_proj_path значение os.path.relpath(uproj_path, ue_engine_dir.parent)
259 Иначе
260   Записывает в sanitized_proj_path значение str(uproj_path)
262 Записывает в sanitized_proj_path значение sanitized_proj_path.replace('\\', '/')
263 Записывает в op_context_params значение {'project': sanitized_proj_path}
264 Если user
265   Записывает в op_context_params['user'] значение user
266 Если client
267   Записывает в op_context_params['client'] значение client
269 Записывает в init_result значение _set_active_ugs_context(ugs_bin_path, op_context_params, cwd=cwd)
271 Если init_result != 0
272   Вызывает logging.error("Failed to initialize UnrealGameSync. Aborting " f"UnrealGameSync command: `ugs {args_str}`")
274   Возвращает init_result
276 Вызывает logging.info(f'Executing UnrealGameSync command: `ugs {args_str}`.')
277 Записывает в ugs_cmd значение ['dotnet', ugs_bin_path] + ugs_args
279 Защищённый блок — try
280   В контексте — with subprocess.Popen(ugs_cmd, cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, startupinfo=sb_utils.get_hidden_sp_startupinfo() ) as ugs_proc
284     Цикл — for line in ugs_proc.stdout
285       Записывает в line_str значение f'{line.decode().rstrip()}'
287       Записывает в invalid_arg_match значение re.match(r"Invalid argument:\s*(\S+)", line_str)
289       Если invalid_arg_match
290         Вызывает logging.error(f'ugs> {line_str}')
291         Вызывает logging.error('The current version of UnrealGameSync does ' 'not support the ' f'`{invalid_arg_match.group(1)}`' 'argument. Please ensure UGS is up to date.')
295         Вызывает ugs_proc.terminate()
296       Иначе, если output_handling_fn
297         Если output_handling_fn(line_str) != 0
298           Вызывает ugs_proc.terminate()
299       Иначе
300         Вызывает logging.info(f'ugs> {line_str}')
301   Обработчик исключения — except Exception as exc
302     Вызывает logging.error(f'ugs.run(): exception running Popen: {ugs_cmd}', exc_info=exc)
304     Возвращает -1
306 Если ugs_state_to_restore
307   Вызывает logging.info('Restoring previous UnrealGameSync state.')
308   Если _set_active_ugs_context(ugs_bin_path, ugs_state_to_restore, cwd=cwd) != 0
310     Вызывает logging.warning("Failed to restore UnrealGameSync's state.")
312 Возвращает ugs_proc.returncode
```

<a id="sym-2114673"></a>

## sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 315 · function

```
int sync( uproj_path: pathlib.Path, sync_cl: Optional[int] = None, sync_pcbs: Optional[bool] = False, ugs_bin_dir: Optional[pathlib.Path] = None, user: Optional[str] = None, client: Optional[str] = None )
```

AST · строки 315–339

```
324 Записывает в sync_args значение ['sync']
325 Если sync_cl
326   Вызывает sync_args.append(f'{sync_cl}')
327 Иначе
328   Вызывает sync_args.append('latest')
330 Если sync_pcbs
331   Вызывает sync_args.append('-binaries')
333 Возвращает run( sync_args, uproj_path, ugs_bin_dir=ugs_bin_dir, user=user, client=client )
```

<a id="sym-2114674"></a>

## latest_chagelists

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 342 · function

```
Optional[list[int]] latest_chagelists( uproj_path: pathlib.Path, ugs_bin_dir: Optional[pathlib.Path] = None, user: Optional[str] = None, client: Optional[str] = None )
```

AST · строки 342–370

```
349 Записывает в changelist_list значение []
351 Вложенное определение — def changes_output_handler(output_str: str,
358 Записывает в run_result значение run( 'changes', uproj_path, ugs_bin_dir=ugs_bin_dir, user=user, client=client, output_handling_fn=changes_output_handler )
367 Если run_result != 0
368   Возвращает None
370 Возвращает changelist_list
```

<a id="sym-2114675"></a>

## latest_chagelists::changes_output_handler

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 351 · function

```
int latest_chagelists::changes_output_handler(output_str: str, changes_out=changelist_list)
```

AST · строки 351–356

```
353 Записывает в cl_desc_match значение re.match(r"^\s*(\d+).*", output_str)
354 Если cl_desc_match
355   Вызывает changes_out.append(cl_desc_match.group(1))
356 Возвращает 0
```

<a id="sym-2114676"></a>

## get_depot_config_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 373 · function

```
list[str] get_depot_config_paths( engine_dir: Optional[Union[str, pathlib.Path]], project_dir: Optional[Union[str, pathlib.Path]] )
```

AST · строки 373–402

```
378 Записывает в engine_dir значение str(engine_dir) if engine_dir else None
379 Записывает в project_dir значение str(project_dir) if project_dir else None
381 Обновляет config_paths операцией : list[str] = с []
383 Вложенное определение — def add_platform_dirs(base: str, filename: str):
389 Вложенное определение — def add_platform_extensions(base: str, rel: str, filename: str):
394 Если engine_dir
395   Вызывает add_platform_extensions(engine_dir, '/Programs/UnrealGameSync', 'UnrealGameSync.ini')
398 Если project_dir
399   Вызывает add_platform_extensions(project_dir, '/Build', 'UnrealGameSync.ini')
402 Возвращает config_paths
```

<a id="sym-2114677"></a>

## get_depot_config_paths::add_platform_dirs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 383 · function

```
get_depot_config_paths::add_platform_dirs(base: str, filename: str)
```

AST · строки 383–387

```
384 Вызывает config_paths.extend([ f'{base}/{filename}', f'{base}/*/{filename}' ])
```

<a id="sym-2114678"></a>

## get_depot_config_paths::add_platform_extensions

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 389 · function

```
get_depot_config_paths::add_platform_extensions(base: str, rel: str, filename: str)
```

AST · строки 389–392

```
390 Вызывает add_platform_dirs(f'{base}{rel}', filename)
391 Вызывает add_platform_dirs(f'{base}/Platforms/*{rel}', filename)
392 Вызывает add_platform_dirs(f'{base}/Restricted/*{rel}', filename)
```

<a id="sym-2114679"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 411 · function

```
__init__(self, name: str)
```

AST · строки 411–413

```
412 Записывает в self.name значение name
413 Обновляет self.pairs операцией : dict[str, str] = с {}
```

<a id="sym-2114680"></a>

## set_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 415 · function

```
set_value(self, key: str, value: str)
```

AST · строки 415–416

```
416 Записывает в self.pairs[key] значение value
```

<a id="sym-2114681"></a>

## append_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 418 · function

```
append_value(self, key: str, value: str)
```

AST · строки 418–422

```
419 Если key in self.pairs
420   Обновляет self.pairs[key] операцией += с f'\n{value}'
421 Иначе
422   Записывает в self.pairs[key] значение value
```

<a id="sym-2114682"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 424 · function

```
__init__(self)
```

AST · строки 424–425

```
425 Обновляет self.sections операцией : dict[str, IniParser.Section] = с {}
```

<a id="sym-2114683"></a>

## read_string

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 427 · function

```
read_string(self, string: str, source: str)
```

AST · строки 427–429

```
428 Записывает в sfile значение io.StringIO(string)
429 Вызывает self.read_file(sfile, source)
```

<a id="sym-2114684"></a>

## read_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 431 · function

```
read_file(self, file: TextIO, source: Optional[str] = None)
```

AST · строки 431–438

```
432 Если source is None
433   Защищённый блок — try
434     Записывает в source значение file.name
435     Обработчик исключения — except AttributeError
436       Записывает в source значение '<???>'
438 Вызывает self._read(file, source)
```

<a id="sym-2114685"></a>

## try_get

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 440 · function

```
Optional[list[str]] try_get(self, section_name: str, key: str)
```

AST · строки 440–442

```
441 Записывает в value значение self.try_get_raw(section_name, key)
442 Возвращает value.splitlines() if value is not None else None
```

<a id="sym-2114686"></a>

## try_get_raw

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 444 · function

```
Optional[str] try_get_raw(self, section_name: str, key: str)
```

AST · строки 444–452

```
445 Операция — ''' Multiple/appended values will be returned separated by '\\n' '''
446 Записывает в section значение self.sections.get(section_name)
447 Если section is None
448   Возвращает None
449 Записывает в value значение section.pairs.get(key)
450 Если value is None
451   Возвращает None
452 Возвращает value
```

<a id="sym-2114687"></a>

## _read

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 454 · function

```
_read(self, file: TextIO, source: str)
```

AST · строки 454–493

```
456 Обновляет current_section операцией : Optional[IniParser.Section] = с None
457 Цикл — for line_num, line in enumerate(file, start=1)
458   Записывает в line значение line.rstrip('\r\n')
459   Записывает в strip_line значение line.strip()
461   Если len(strip_line) == 0
462     Переходит к следующей итерации — continue
464   Если strip_line.startswith(';')
465     Переходит к следующей итерации — continue
467   Если strip_line.startswith('[') and strip_line.endswith(']')
468     Записывает в section_name значение strip_line[1:-1]
469     Записывает в current_section значение self.sections.get(section_name)
470     Если current_section is None
471       Записывает в new_section значение IniParser.Section(section_name)
472       Записывает в self.sections[section_name] значение new_section
473       Записывает в current_section значение new_section
474     Переходит к следующей итерации — continue
476   Если current_section is None
477     Вызывает logging.warning(f'{source}:{line_num}: error: ' 'current_section is None')
479     Вызывает logging.warning(f'\t{line}')
480     Переходит к следующей итерации — continue
482   Записывает в equals_idx значение strip_line.find('=')
483   Если equals_idx != -1
484     Записывает в value значение line[equals_idx+1:].lstrip()
485     Если strip_line.startswith('+')
486       Записывает в key значение strip_line[1:equals_idx].strip()
487       Вызывает current_section.append_value(key, value)
488     Иначе
489       Записывает в key значение strip_line[0:equals_idx].rstrip()
490       Вызывает current_section.set_value(key, value)
491   Иначе
492     Вызывает logging.warning(f'{source}:{line_num}: error: missing =')
493     Вызывает logging.warning(f'\t{line}')
```

<a id="sym-2114688"></a>

## dump

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 495 · function

```
dump(self)
```

AST · строки 495–506

```
496 Операция — ''' Write parsed state to `logging.info`. '''
497 Цикл — for name, section in self.sections.items()
498   Вызывает logging.info(f'[{name}]')
499   Цикл — for key, value in section.pairs.items()
500     Записывает в value_lines значение value.splitlines()
501     Если len(value_lines) == 1
502       Вызывает logging.info(f'{key}={value}')
503     Иначе
504       Вызывает logging.info(f'{key}=')
505       Цикл — for line in value_lines
506         Вызывает logging.info(f'\t{line}')
```

<a id="sym-2114689"></a>

## parse_depot_ugs_configs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 509 · function

```
IniParser parse_depot_ugs_configs( engine_dir: Optional[Union[str, pathlib.Path]], project_dir: Optional[Union[str, pathlib.Path]], *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 509–586

```
517 Операция — '''
    Given local or depot engine and/or project paths, search the Perforce depot
    for UnrealGameSync.ini configs at known locations, coalesce their contents,
    and return an `IniParser` populated with the results.
    '''
522 Записывает в parser значение IniParser()
524 Записывает в p4kwargs значение {'port': port, 'user': user, 'client': client}
528 Записывает в mixed_config_paths значение get_depot_config_paths(engine_dir, project_dir)
529 Если not mixed_config_paths
530   Вызывает logging.debug('No paths to check for UnrealGameSync configuration')
531   Возвращает parser
533 Вызывает logging.debug('Parsing UnrealGameSync configuration from depot')
535 Записывает в config_fstats значение p4_utils.p4_fstat(mixed_config_paths, **p4kwargs)
537 Обновляет config_contents_map операцией : dict[str, Optional[str]] = с {}
541 Цикл — for record in config_fstats
542   Обновляет action операцией : Optional[bytes] = с record.get(b'action')
543   Обновляет head_action операцией : Optional[bytes] = с record.get(b'headAction')
544   Если record[b'code'] == b'stat'
545     Если (b'clientFile' in record) and (b'action' in record)
547       Записывает в client_path значение pathlib.Path(record[b'clientFile'].decode())
548       Если client_path.exists() and action == b'edit'
549         Записывает в local_contents значение client_path.read_text(encoding='utf-8')
550         Записывает в config_contents_map[str(client_path)] значение local_contents
551         Переходит к следующей итерации — continue
552       Иначе, если action == b'delete'
553         Переходит к следующей итерации — continue
555     Если head_action == b'delete'
556       Переходит к следующей итерации — continue
558     Если b'depotFile' in record
559       Записывает в depot_file значение record[b'depotFile'].decode()
560       Записывает в config_contents_map[depot_file] значение None
561       Переходит к следующей итерации — continue
563   Вызывает logging.warning(f'Unhandled fstat record: {record}')
566 Записывает в depot_print_paths значение [k for k, v in config_contents_map.items() if v is None]
569 Записывает в config_prints значение p4_utils.p4_print(depot_print_paths, **p4kwargs)
571 Цикл — for depot_path, record in zip(depot_print_paths, config_prints)
572   Если record.is_valid
573     Записывает в config_contents_map[depot_path] значение record.text
574   Иначе, если b'delete' in record.stat.get(b'action', b'')
575     Операция — del config_contents_map[depot_path]
576   Иначе
577     Вызывает logging.warning(f'Invalid P4PrintResult for {depot_path}')
579 Цикл — for path, contents in config_contents_map.items()
580   Если contents is None
581     Вызывает logging.warning(f'No contents for {path}')
582     Переходит к следующей итерации — continue
584   Вызывает parser.read_string(contents, path)
586 Возвращает parser
```

<a id="sym-2114690"></a>

## supported

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 607 · function

```
supported(cls)
```

AST · строки 607–613

```
608 Операция — '''
    If this method returns False, only basic parsing of configured
    categories is available. Other important methods, such as
    `includes_path` and `exclude_category` will raise an exception.
    '''
613 Возвращает P4PYTHON_AVAILABLE
```

<a id="sym-2114691"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 619 · function

```
__init__(self, catid: uuid.UUID, name: str, paths: list[str])
```

AST · строки 619–625

```
620 Записывает в self.catid значение catid
621 Записывает в self.name значение name
622 Записывает в self.paths значение paths
624 Записывает в self.hidden значение False
625 Обновляет self.requires операцией : Optional[uuid.UUID] = с None
```

<a id="sym-2114692"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 627 · function

```
__init__(self)
```

AST · строки 627–633

```
628 Обновляет self.categories операцией : dict[uuid.UUID, SyncFilters.Category] = с {}
629 Обновляет self.excluded_categories операцией : set[uuid.UUID] = с set()
631 Если P4PYTHON_AVAILABLE
632   Записывает в self.map значение P4.Map()
633   Вызывает self._reset_map()
```

<a id="sym-2114693"></a>

## _reset_map

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 635 · function

```
_reset_map(self)
```

AST · строки 635–637

```
636 Вызывает self.map.clear()
637 Вызывает self.map.insert('...')
```

<a id="sym-2114694"></a>

## read_categories_from_ini_parser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 639 · function

```
read_categories_from_ini_parser(self, config: IniParser)
```

AST · строки 639–643

```
640 Записывает в categories_raw значение config.try_get_raw('Options', 'SyncCategory')
641 Если categories_raw
642   Записывает в sfile значение io.StringIO(categories_raw)
643   Вызывает self._read(sfile)
```

<a id="sym-2114695"></a>

## exclude_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 645 · function

```
exclude_category(self, catid: uuid.UUID)
```

AST · строки 645–657

```
646 Если not P4PYTHON_AVAILABLE
647   Выбрасывает исключение — raise RuntimeError('This method currently requires P4PYTHON')
649 Если catid in self.excluded_categories
650   Завершает вызов без значения
652 Записывает в category значение self.categories.get(catid)
653 Если category is None
654   Вызывает logging.warning(f'exclude_category: no such category {catid}')
655   Завершает вызов без значения
657 Вызывает self._map_exclusion(category)
```

<a id="sym-2114696"></a>

## includes_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 659 · function

```
bool includes_path(self, path: str)
```

AST · строки 659–663

```
660 Если not P4PYTHON_AVAILABLE
661   Выбрасывает исключение — raise RuntimeError('This method currently requires P4PYTHON')
663 Возвращает self.map.includes(path)
```

<a id="sym-2114697"></a>

## _read

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 665 · function

```
_read(self, file: TextIO)
```

AST · строки 665–690

```
666 Записывает в category_lines значение [line.strip('()\r\n') for line in file]
667 Записывает в category_reader значение csv.reader(category_lines, SyncFilters.CsvDialect)
668 Цикл — for category_fields in category_reader
669   Обновляет category_dict операцией : dict[str, str] = с {}
670   Цикл — for field in category_fields
671     Записывает в key, _, value значение field.partition('=')
672     Записывает в value значение value.strip('"')
673     Записывает в category_dict[key] значение value
675   Записывает в catid значение uuid.UUID(hex=category_dict['UniqueId'])
676   Записывает в name значение category_dict['Name']
677   Записывает в paths значение category_dict['Paths'].split(';')
678   Записывает в paths значение [path.lstrip() for path in paths]
680   Записывает в hidden значение category_dict.get('Hidden', '').lower() == 'true'
681   Записывает в requires значение category_dict.get('Requires')
682   Записывает в requires значение uuid.UUID(requires) if requires else None
684   Если catid not in self.categories
685     Записывает в category значение self.create_category(catid, name, paths)
686     Записывает в category.hidden значение hidden
687     Записывает в category.requires значение requires
688   Иначе
690     Вызывает self.categories[catid].paths.extend(paths)
```

<a id="sym-2114698"></a>

## create_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 692 · function

```
create_category(self, catid: uuid.UUID, name: str, paths: list[str])
```

AST · строки 692–695

```
693 Записывает в category значение SyncFilters.Category(catid, name, paths)
694 Записывает в self.categories[catid] значение category
695 Возвращает category
```

<a id="sym-2114699"></a>

## _map_exclusion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ugs_utils.py, строка 699 · function

```
_map_exclusion(self, category: Category)
```

AST · строки 699–706

```
700 Вызывает self.excluded_categories.add(category.catid)
701 Цикл — for path in category.paths
702   Вызывает self.map.insert(f'-{path}')
704   Если not self.DIR_REGEX.search(path)
706     Вызывает self.map.insert(f'-.../{path}')
```

<a id="sym-2114700"></a>

## paintEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/horizontal_tabs.py, строка 8 · function

```
paintEvent(self, event)
```

AST · строки 8–16

```
9 Записывает в painter значение QtWidgets.QStylePainter(self)
10 Записывает в option значение QtWidgets.QStyleOptionTab()
11 Цикл — for index in range(self.count())
12   Вызывает self.initStyleOption(option, index)
13   Вызывает painter.drawControl(QtWidgets.QStyle.CE_TabBarTabShape, option)
14   Вызывает painter.drawText(self.tabRect(index), QtCore.Qt.AlignCenter | QtCore.Qt.TextDontClip, self.tabText(index))
```

<a id="sym-2114701"></a>

## tabSizeHint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/horizontal_tabs.py, строка 18 · function

```
tabSizeHint(self, index)
```

AST · строки 18–23

```
19 Записывает в size значение QtWidgets.QTabBar.tabSizeHint(self, index)
20 Если size.width() < size.height()
21   Вызывает size.transpose()
22 Вызывает size.setHeight(30)
23 Возвращает size
```

<a id="sym-2114702"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/horizontal_tabs.py, строка 27 · function

```
__init__(self, parent=None)
```

AST файла · строки 27–29

```
28 Вызывает QtWidgets.QTabWidget.__init__(self, parent)
29 Вызывает self.setTabBar(HorizontalTabBar())
```

<a id="sym-2114703"></a>

## setupUi

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/switchboard_ui.py, строка 42 · function

```
setupUi(self, switchboard_window)
```

AST · строки 42–768

```
43 Если not switchboard_window.objectName()
44   Вызывает switchboard_window.setObjectName(u"switchboard_window")
45 Вызывает switchboard_window.resize(1280, 952)
46 Вызывает switchboard_window.setMinimumSize(QSize(900, 500))
47 Записывает в icon значение QIcon()
48 Вызывает icon.addFile(u":/icons/images/switchboard.png", QSize(), QIcon.Normal, QIcon.Off)
49 Вызывает switchboard_window.setWindowIcon(icon)
50 Записывает в self.menu_p4_refresh_cl значение QAction(switchboard_window)
51 Вызывает self.menu_p4_refresh_cl.setObjectName(u"menu_p4_refresh_cl")
52 Записывает в self.actionMinimal_Sync значение QAction(switchboard_window)
53 Вызывает self.actionMinimal_Sync.setObjectName(u"actionMinimal_Sync")
54 Записывает в self.update_settings значение QAction(switchboard_window)
55 Вызывает self.update_settings.setObjectName(u"update_settings")
56 Записывает в self.actionAsd значение QAction(switchboard_window)
57 Вызывает self.actionAsd.setObjectName(u"actionAsd")
58 Записывает в self.menu_new_config значение QAction(switchboard_window)
59 Вызывает self.menu_new_config.setObjectName(u"menu_new_config")
60 Записывает в self.menu_save_config_as значение QAction(switchboard_window)
61 Вызывает self.menu_save_config_as.setObjectName(u"menu_save_config_as")
62 Записывает в self.menu_delete_config значение QAction(switchboard_window)
63 Вызывает self.menu_delete_config.setObjectName(u"menu_delete_config")
64 Записывает в self.actionTest значение QAction(switchboard_window)
65 Вызывает self.actionTest.setObjectName(u"actionTest")
66 Записывает в self.centralwidget значение QWidget(switchboard_window)
67 Вызывает self.centralwidget.setObjectName(u"centralwidget")
68 Записывает в sizePolicy значение QSizePolicy(QSizePolicy.Preferred, QSizePolicy.Preferred)
69 Вызывает sizePolicy.setHorizontalStretch(0)
70 Вызывает sizePolicy.setVerticalStretch(0)
71 Вызывает sizePolicy.setHeightForWidth(self.centralwidget.sizePolicy().hasHeightForWidth())
72 Вызывает self.centralwidget.setSizePolicy(sizePolicy)
73 Записывает в self.verticalLayout_3 значение QVBoxLayout(self.centralwidget)
74 Вызывает self.verticalLayout_3.setObjectName(u"verticalLayout_3")
75 Вызывает self.verticalLayout_3.setContentsMargins(-1, -1, -1, 2)
76 Записывает в self.horizontalLayout значение QHBoxLayout()
77 Вызывает self.horizontalLayout.setSpacing(15)
78 Вызывает self.horizontalLayout.setObjectName(u"horizontalLayout")
79 Записывает в self.label_4 значение QLabel(self.centralwidget)
80 Вызывает self.label_4.setObjectName(u"label_4")
81 Вызывает self.label_4.setMinimumSize(QSize(50, 0))
82 Записывает в font значение QFont()
83 Вызывает font.setFamilies([u"Roboto"])
84 Вызывает font.setPointSize(9)
85 Вызывает font.setBold(True)
86 Вызывает self.label_4.setFont(font)
87 Вызывает self.label_4.setAlignment(Qt.AlignRight|Qt.AlignTrailing|Qt.AlignVCenter)
89 Вызывает self.horizontalLayout.addWidget(self.label_4)
91 Записывает в self.sequence_line_edit значение FramelessQLineEdit(self.centralwidget)
92 Вызывает self.sequence_line_edit.setObjectName(u"sequence_line_edit")
93 Записывает в sizePolicy1 значение QSizePolicy(QSizePolicy.MinimumExpanding, QSizePolicy.Fixed)
94 Вызывает sizePolicy1.setHorizontalStretch(0)
95 Вызывает sizePolicy1.setVerticalStretch(0)
96 Вызывает sizePolicy1.setHeightForWidth(self.sequence_line_edit.sizePolicy().hasHeightForWidth())
97 Вызывает self.sequence_line_edit.setSizePolicy(sizePolicy1)
98 Вызывает self.sequence_line_edit.setMinimumSize(QSize(300, 0))
99 Вызывает self.sequence_line_edit.setMaximumSize(QSize(16777215, 16777215))
100 Записывает в font1 значение QFont()
101 Вызывает font1.setPointSize(20)
102 Вызывает self.sequence_line_edit.setFont(font1)
103 Вызывает self.sequence_line_edit.setProperty("recording", True)
105 Вызывает self.horizontalLayout.addWidget(self.sequence_line_edit)
107 Записывает в self.slate_label значение QLabel(self.centralwidget)
108 Вызывает self.slate_label.setObjectName(u"slate_label")
109 Вызывает self.slate_label.setEnabled(True)
110 Записывает в sizePolicy2 значение QSizePolicy(QSizePolicy.Fixed, QSizePolicy.Preferred)
111 Вызывает sizePolicy2.setHorizontalStretch(0)
112 Вызывает sizePolicy2.setVerticalStretch(0)
113 Вызывает sizePolicy2.setHeightForWidth(self.slate_label.sizePolicy().hasHeightForWidth())
114 Вызывает self.slate_label.setSizePolicy(sizePolicy2)
115 Вызывает self.slate_label.setFont(font)
116 Вызывает self.slate_label.setAlignment(Qt.AlignCenter)
117 Вызывает self.slate_label.setWordWrap(True)
119 Вызывает self.horizontalLayout.addWidget(self.slate_label)
121 Записывает в self.slate_line_edit значение FramelessQLineEdit(self.centralwidget)
122 Вызывает self.slate_line_edit.setObjectName(u"slate_line_edit")
123 Вызывает sizePolicy1.setHeightForWidth(self.slate_line_edit.sizePolicy().hasHeightForWidth())
124 Вызывает self.slate_line_edit.setSizePolicy(sizePolicy1)
125 Вызывает self.slate_line_edit.setMinimumSize(QSize(0, 0))
126 Вызывает self.slate_line_edit.setMaximumSize(QSize(16777215, 16777215))
127 Записывает в font2 значение QFont()
128 Вызывает font2.setFamilies([u"Roboto"])
129 Вызывает font2.setPointSize(20)
130 Вызывает self.slate_line_edit.setFont(font2)
131 Вызывает self.slate_line_edit.setAlignment(Qt.AlignLeading|Qt.AlignLeft|Qt.AlignVCenter)
133 Вызывает self.horizontalLayout.addWidget(self.slate_line_edit)
135 Записывает в self.take_label значение QLabel(self.centralwidget)
136 Вызывает self.take_label.setObjectName(u"take_label")
137 Вызывает self.take_label.setEnabled(True)
138 Вызывает sizePolicy2.setHeightForWidth(self.take_label.sizePolicy().hasHeightForWidth())
139 Вызывает self.take_label.setSizePolicy(sizePolicy2)
140 Вызывает self.take_label.setFont(font)
141 Вызывает self.take_label.setAlignment(Qt.AlignCenter)
142 Вызывает self.take_label.setWordWrap(True)
144 Вызывает self.horizontalLayout.addWidget(self.take_label)
146 Записывает в self.take_spin_box значение TakeSpinBox(self.centralwidget)
147 Вызывает self.take_spin_box.setObjectName(u"take_spin_box")
148 Записывает в sizePolicy3 значение QSizePolicy(QSizePolicy.Fixed, QSizePolicy.Fixed)
149 Вызывает sizePolicy3.setHorizontalStretch(0)
150 Вызывает sizePolicy3.setVerticalStretch(0)
151 Вызывает sizePolicy3.setHeightForWidth(self.take_spin_box.sizePolicy().hasHeightForWidth())
152 Вызывает self.take_spin_box.setSizePolicy(sizePolicy3)
153 Вызывает self.take_spin_box.setMinimumSize(QSize(80, 0))
154 Вызывает self.take_spin_box.setMaximumSize(QSize(16777215, 16777215))
155 Вызывает self.take_spin_box.setFont(font2)
156 Вызывает self.take_spin_box.setAlignment(Qt.AlignCenter)
157 Вызывает self.take_spin_box.setMinimum(1)
158 Вызывает self.take_spin_box.setMaximum(999)
160 Вызывает self.horizontalLayout.addWidget(self.take_spin_box)
162 Записывает в self.record_button значение QPushButton(self.centralwidget)
163 Вызывает self.record_button.setObjectName(u"record_button")
164 Вызывает self.record_button.setEnabled(True)
165 Вызывает sizePolicy3.setHeightForWidth(self.record_button.sizePolicy().hasHeightForWidth())
166 Вызывает self.record_button.setSizePolicy(sizePolicy3)
167 Вызывает self.record_button.setMinimumSize(QSize(75, 75))
168 Вызывает self.record_button.setMaximumSize(QSize(75, 75))
169 Вызывает self.record_button.setBaseSize(QSize(0, 0))
170 Записывает в icon1 значение QIcon()
171 Вызывает icon1.addFile(u":/icons/images/record_stop.png", QSize(), QIcon.Normal, QIcon.On)
172 Вызывает self.record_button.setIcon(icon1)
173 Вызывает self.record_button.setIconSize(QSize(60, 60))
174 Вызывает self.record_button.setCheckable(True)
175 Вызывает self.record_button.setChecked(False)
176 Вызывает self.record_button.setProperty("no_background", True)
177 Вызывает self.record_button.setProperty("no_border", True)
179 Вызывает self.horizontalLayout.addWidget(self.record_button)
182 Вызывает self.verticalLayout_3.addLayout(self.horizontalLayout)
184 Записывает в self.line значение QFrame(self.centralwidget)
185 Вызывает self.line.setObjectName(u"line")
186 Вызывает self.line.setFrameShape(QFrame.HLine)
187 Вызывает self.line.setFrameShadow(QFrame.Sunken)
189 Вызывает self.verticalLayout_3.addWidget(self.line)
191 Записывает в self.horizontalLayout_4 значение QHBoxLayout()
192 Вызывает self.horizontalLayout_4.setObjectName(u"horizontalLayout_4")
193 Записывает в self.device_widget значение QWidget(self.centralwidget)
194 Вызывает self.device_widget.setObjectName(u"device_widget")
195 Вызывает self.device_widget.setMaximumSize(QSize(600, 16777215))
196 Записывает в self.verticalLayout значение QVBoxLayout(self.device_widget)
197 Вызывает self.verticalLayout.setSpacing(6)
198 Вызывает self.verticalLayout.setObjectName(u"verticalLayout")
199 Вызывает self.verticalLayout.setContentsMargins(-1, 0, -1, 0)
200 Записывает в self.horizontalLayout_7 значение QHBoxLayout()
201 Вызывает self.horizontalLayout_7.setObjectName(u"horizontalLayout_7")
202 Записывает в self.settings_button значение QPushButton(self.device_widget)
203 Вызывает self.settings_button.setObjectName(u"settings_button")
204 Вызывает self.settings_button.setMinimumSize(QSize(0, 0))
205 Вызывает self.settings_button.setStyleSheet(u"QPushButton { background-color: transparent; border: 0px }")
206 Записывает в icon2 значение QIcon()
207 Вызывает icon2.addFile(u":/icons/images/Settings_40x.png", QSize(), QIcon.Normal, QIcon.On)
208 Вызывает self.settings_button.setIcon(icon2)
210 Вызывает self.horizontalLayout_7.addWidget(self.settings_button)
212 Записывает в self.device_add_tool_button значение QToolButton(self.device_widget)
213 Вызывает self.device_add_tool_button.setObjectName(u"device_add_tool_button")
214 Вызывает self.device_add_tool_button.setPopupMode(QToolButton.MenuButtonPopup)
215 Вызывает self.device_add_tool_button.setToolButtonStyle(Qt.ToolButtonTextOnly)
216 Вызывает self.device_add_tool_button.setArrowType(Qt.DownArrow)
218 Вызывает self.horizontalLayout_7.addWidget(self.device_add_tool_button)
220 Записывает в self.horizontalSpacer_2 значение QSpacerItem(50, 20, QSizePolicy.Minimum, QSizePolicy.Minimum)
222 Вызывает self.horizontalLayout_7.addItem(self.horizontalSpacer_2)
224 Записывает в self.label_2 значение QLabel(self.device_widget)
225 Вызывает self.label_2.setObjectName(u"label_2")
226 Вызывает self.label_2.setMinimumSize(QSize(0, 0))
227 Записывает в font3 значение QFont()
228 Вызывает font3.setFamilies([u"Roboto"])
229 Вызывает font3.setBold(True)
230 Вызывает self.label_2.setFont(font3)
231 Вызывает self.label_2.setAlignment(Qt.AlignRight|Qt.AlignTrailing|Qt.AlignVCenter)
233 Вызывает self.horizontalLayout_7.addWidget(self.label_2)
236 Вызывает self.verticalLayout.addLayout(self.horizontalLayout_7)
238 Записывает в self.horizontalLayout_3 значение QHBoxLayout()
239 Вызывает self.horizontalLayout_3.setSpacing(2)
240 Вызывает self.horizontalLayout_3.setObjectName(u"horizontalLayout_3")
241 Вызывает self.horizontalLayout_3.setContentsMargins(-1, 6, 0, 0)
242 Записывает в self.verticalLayout_6 значение QVBoxLayout()
243 Вызывает self.verticalLayout_6.setObjectName(u"verticalLayout_6")
244 Записывает в self.horizontalLayout_10 значение QHBoxLayout()
245 Вызывает self.horizontalLayout_10.setObjectName(u"horizontalLayout_10")
246 Записывает в self.engine_cl_label значение QLabel(self.device_widget)
247 Вызывает self.engine_cl_label.setObjectName(u"engine_cl_label")
248 Вызывает self.engine_cl_label.setMinimumSize(QSize(60, 0))
249 Записывает в font4 значение QFont()
250 Вызывает font4.setFamilies([u"Roboto"])
251 Вызывает font4.setBold(False)
252 Вызывает self.engine_cl_label.setFont(font4)
253 Вызывает self.engine_cl_label.setAlignment(Qt.AlignLeading|Qt.AlignLeft|Qt.AlignVCenter)
255 Вызывает self.horizontalLayout_10.addWidget(self.engine_cl_label)
257 Записывает в self.engine_cl_combo_box значение QComboBox(self.device_widget)
258 Вызывает self.engine_cl_combo_box.setObjectName(u"engine_cl_combo_box")
259 Вызывает self.engine_cl_combo_box.setMinimumSize(QSize(80, 0))
260 Вызывает self.engine_cl_combo_box.setEditable(True)
261 Вызывает self.engine_cl_combo_box.setMaxVisibleItems(11)
263 Вызывает self.horizontalLayout_10.addWidget(self.engine_cl_combo_box)
265 Записывает в self.refresh_engine_cl_button значение ControlQPushButton(self.device_widget)
266 Вызывает self.refresh_engine_cl_button.setObjectName(u"refresh_engine_cl_button")
267 Вызывает self.refresh_engine_cl_button.setMaximumSize(QSize(22, 22))
268 Записывает в icon3 значение QIcon()
269 Вызывает icon3.addFile(u":/icons/images/icon_refresh.png", QSize(), QIcon.Normal, QIcon.Off)
270 Вызывает icon3.addFile(u":/icons/images/icon_refresh_disabled.png", QSize(), QIcon.Disabled, QIcon.Off)
271 Вызывает icon3.addFile(u":/icons/images/icon_refresh_hover.png", QSize(), QIcon.Active, QIcon.Off)
272 Вызывает self.refresh_engine_cl_button.setIcon(icon3)
273 Вызывает self.refresh_engine_cl_button.setIconSize(QSize(18, 18))
274 Вызывает self.refresh_engine_cl_button.setProperty("frameless", True)
276 Вызывает self.horizontalLayout_10.addWidget(self.refresh_engine_cl_button)
279 Вызывает self.verticalLayout_6.addLayout(self.horizontalLayout_10)
281 Записывает в self.horizontalLayout_9 значение QHBoxLayout()
282 Вызывает self.horizontalLayout_9.setObjectName(u"horizontalLayout_9")
283 Записывает в self.project_cl_label значение QLabel(self.device_widget)
284 Вызывает self.project_cl_label.setObjectName(u"project_cl_label")
285 Вызывает self.project_cl_label.setMinimumSize(QSize(60, 0))
286 Вызывает self.project_cl_label.setFont(font4)
287 Вызывает self.project_cl_label.setAlignment(Qt.AlignLeading|Qt.AlignLeft|Qt.AlignVCenter)
289 Вызывает self.horizontalLayout_9.addWidget(self.project_cl_label)
291 Записывает в self.project_cl_combo_box значение QComboBox(self.device_widget)
292 Вызывает self.project_cl_combo_box.addItem("")
293 Вызывает self.project_cl_combo_box.setObjectName(u"project_cl_combo_box")
294 Записывает в sizePolicy4 значение QSizePolicy(QSizePolicy.Preferred, QSizePolicy.Fixed)
295 Вызывает sizePolicy4.setHorizontalStretch(0)
296 Вызывает sizePolicy4.setVerticalStretch(0)
297 Вызывает sizePolicy4.setHeightForWidth(self.project_cl_combo_box.sizePolicy().hasHeightForWidth())
298 Вызывает self.project_cl_combo_box.setSizePolicy(sizePolicy4)
299 Вызывает self.project_cl_combo_box.setMinimumSize(QSize(80, 0))
300 Вызывает self.project_cl_combo_box.setMaximumSize(QSize(16777215, 16777215))
301 Записывает в font5 значение QFont()
302 Вызывает font5.setFamilies([u"Roboto"])
303 Вызывает self.project_cl_combo_box.setFont(font5)
304 Вызывает self.project_cl_combo_box.setLayoutDirection(Qt.LeftToRight)
305 Вызывает self.project_cl_combo_box.setEditable(True)
306 Вызывает self.project_cl_combo_box.setMaxVisibleItems(11)
308 Вызывает self.horizontalLayout_9.addWidget(self.project_cl_combo_box)
310 Записывает в self.refresh_project_cl_button значение ControlQPushButton(self.device_widget)
311 Вызывает self.refresh_project_cl_button.setObjectName(u"refresh_project_cl_button")
312 Вызывает sizePolicy4.setHeightForWidth(self.refresh_project_cl_button.sizePolicy().hasHeightForWidth())
313 Вызывает self.refresh_project_cl_button.setSizePolicy(sizePolicy4)
314 Вызывает self.refresh_project_cl_button.setMaximumSize(QSize(22, 22))
315 Вызывает self.refresh_project_cl_button.setIcon(icon3)
316 Вызывает self.refresh_project_cl_button.setIconSize(QSize(18, 18))
317 Вызывает self.refresh_project_cl_button.setProperty("frameless", True)
319 Вызывает self.horizontalLayout_9.addWidget(self.refresh_project_cl_button)
322 Вызывает self.verticalLayout_6.addLayout(self.horizontalLayout_9)
325 Вызывает self.horizontalLayout_3.addLayout(self.verticalLayout_6)
327 Записывает в self.sync_all_button значение ControlQPushButton(self.device_widget)
328 Вызывает self.sync_all_button.setObjectName(u"sync_all_button")
329 Вызывает sizePolicy4.setHeightForWidth(self.sync_all_button.sizePolicy().hasHeightForWidth())
330 Вызывает self.sync_all_button.setSizePolicy(sizePolicy4)
331 Вызывает self.sync_all_button.setMinimumSize(QSize(25, 30))
332 Записывает в icon4 значение QIcon()
333 Вызывает icon4.addFile(u":/icons/images/icon_sync.png", QSize(), QIcon.Normal, QIcon.On)
334 Вызывает icon4.addFile(u":/icons/images/icon_sync_disabled.png", QSize(), QIcon.Disabled, QIcon.On)
335 Вызывает icon4.addFile(u":/icons/images/icon_sync_hover.png", QSize(), QIcon.Active, QIcon.On)
336 Вызывает self.sync_all_button.setIcon(icon4)
337 Вызывает self.sync_all_button.setIconSize(QSize(21, 21))
338 Вызывает self.sync_all_button.setProperty("frameless", True)
340 Вызывает self.horizontalLayout_3.addWidget(self.sync_all_button)
342 Записывает в self.build_all_button значение ControlQPushButton(self.device_widget)
343 Вызывает self.build_all_button.setObjectName(u"build_all_button")
344 Вызывает sizePolicy4.setHeightForWidth(self.build_all_button.sizePolicy().hasHeightForWidth())
345 Вызывает self.build_all_button.setSizePolicy(sizePolicy4)
346 Вызывает self.build_all_button.setMinimumSize(QSize(25, 30))
347 Записывает в icon5 значение QIcon()
348 Вызывает icon5.addFile(u":/icons/images/icon_build.png", QSize(), QIcon.Normal, QIcon.On)
349 Вызывает icon5.addFile(u":/icons/images/icon_build_hover.png", QSize(), QIcon.Active, QIcon.On)
350 Вызывает self.build_all_button.setIcon(icon5)
351 Вызывает self.build_all_button.setIconSize(QSize(21, 21))
352 Вызывает self.build_all_button.setProperty("frameless", True)
354 Вызывает self.horizontalLayout_3.addWidget(self.build_all_button)
356 Записывает в self.sync_and_build_all_button значение ControlQPushButton(self.device_widget)
357 Вызывает self.sync_and_build_all_button.setObjectName(u"sync_and_build_all_button")
358 Вызывает sizePolicy4.setHeightForWidth(self.sync_and_build_all_button.sizePolicy().hasHeightForWidth())
359 Вызывает self.sync_and_build_all_button.setSizePolicy(sizePolicy4)
360 Вызывает self.sync_and_build_all_button.setMinimumSize(QSize(25, 30))
361 Записывает в icon6 значение QIcon()
362 Вызывает icon6.addFile(u":/icons/images/icon_sync_and_build.png", QSize(), QIcon.Normal, QIcon.On)
363 Вызывает icon6.addFile(u":/icons/images/icon_sync_and_build_disabled.png", QSize(), QIcon.Disabled, QIcon.On)
364 Вызывает icon6.addFile(u":/icons/images/icon_sync_and_build_hover.png", QSize(), QIcon.Active, QIcon.On)
365 Вызывает self.sync_and_build_all_button.setIcon(icon6)
366 Вызывает self.sync_and_build_all_button.setIconSize(QSize(21, 21))
367 Вызывает self.sync_and_build_all_button.setProperty("frameless", True)
369 Вызывает self.horizontalLayout_3.addWidget(self.sync_and_build_all_button)
371 Записывает в self.horizontalSpacer значение QSpacerItem(10, 20, QSizePolicy.Expanding, QSizePolicy.Minimum)
373 Вызывает self.horizontalLayout_3.addItem(self.horizontalSpacer)
375 Записывает в self.device_settings_button значение ControlQPushButton(self.device_widget)
376 Вызывает self.device_settings_button.setObjectName(u"device_settings_button")
377 Вызывает self.device_settings_button.setEnabled(False)
378 Вызывает sizePolicy4.setHeightForWidth(self.device_settings_button.sizePolicy().hasHeightForWidth())
379 Вызывает self.device_settings_button.setSizePolicy(sizePolicy4)
380 Вызывает self.device_settings_button.setMinimumSize(QSize(25, 30))
381 Записывает в icon7 значение QIcon()
382 Вызывает icon7.addFile(u":/icons/images/icon_settings_disabled.png", QSize(), QIcon.Normal, QIcon.Off)
383 Вызывает icon7.addFile(u":/icons/images/icon_settings.png", QSize(), QIcon.Normal, QIcon.On)
384 Вызывает icon7.addFile(u":/icons/images/icon_settings_hover.png", QSize(), QIcon.Active, QIcon.On)
385 Вызывает self.device_settings_button.setIcon(icon7)
386 Вызывает self.device_settings_button.setIconSize(QSize(21, 21))
387 Вызывает self.device_settings_button.setCheckable(True)
388 Вызывает self.device_settings_button.setProperty("frameless", True)
390 Вызывает self.horizontalLayout_3.addWidget(self.device_settings_button)
392 Записывает в self.launch_all_button значение ControlQPushButton(self.device_widget)
393 Вызывает self.launch_all_button.setObjectName(u"launch_all_button")
394 Вызывает self.launch_all_button.setEnabled(False)
395 Вызывает sizePolicy4.setHeightForWidth(self.launch_all_button.sizePolicy().hasHeightForWidth())
396 Вызывает self.launch_all_button.setSizePolicy(sizePolicy4)
397 Вызывает self.launch_all_button.setMinimumSize(QSize(25, 30))
398 Записывает в icon8 значение QIcon()
399 Вызывает icon8.addFile(u":/icons/images/icon_open.png", QSize(), QIcon.Normal, QIcon.Off)
400 Вызывает icon8.addFile(u":/icons/images/icon_close.png", QSize(), QIcon.Normal, QIcon.On)
401 Вызывает icon8.addFile(u":/icons/images/icon_open_disabled.png", QSize(), QIcon.Disabled, QIcon.Off)
402 Вызывает icon8.addFile(u":/icons/images/icon_open_hover.png", QSize(), QIcon.Active, QIcon.Off)
403 Вызывает icon8.addFile(u":/icons/images/icon_close_hover.png", QSize(), QIcon.Active, QIcon.On)
404 Вызывает self.launch_all_button.setIcon(icon8)
405 Вызывает self.launch_all_button.setIconSize(QSize(21, 21))
406 Вызывает self.launch_all_button.setCheckable(True)
407 Вызывает self.launch_all_button.setProperty("frameless", True)
409 Вызывает self.horizontalLayout_3.addWidget(self.launch_all_button)
411 Записывает в self.connect_all_button значение ControlQPushButton(self.device_widget)
412 Вызывает self.connect_all_button.setObjectName(u"connect_all_button")
413 Вызывает sizePolicy4.setHeightForWidth(self.connect_all_button.sizePolicy().hasHeightForWidth())
414 Вызывает self.connect_all_button.setSizePolicy(sizePolicy4)
415 Вызывает self.connect_all_button.setMinimumSize(QSize(25, 30))
416 Записывает в icon9 значение QIcon()
417 Вызывает icon9.addFile(u":/icons/images/icon_connect.png", QSize(), QIcon.Normal, QIcon.Off)
418 Вызывает icon9.addFile(u":/icons/images/icon_connected.png", QSize(), QIcon.Normal, QIcon.On)
419 Вызывает icon9.addFile(u":/icons/images/icon_connect_hover.png", QSize(), QIcon.Active, QIcon.Off)
420 Вызывает icon9.addFile(u":/icons/images/icon_connected_hover.png", QSize(), QIcon.Active, QIcon.On)
421 Вызывает self.connect_all_button.setIcon(icon9)
422 Вызывает self.connect_all_button.setIconSize(QSize(21, 21))
423 Вызывает self.connect_all_button.setCheckable(True)
424 Вызывает self.connect_all_button.setProperty("frameless", True)
426 Вызывает self.horizontalLayout_3.addWidget(self.connect_all_button)
429 Вызывает self.verticalLayout.addLayout(self.horizontalLayout_3)
431 Записывает в self.device_list_widget значение DeviceListWidget(self.device_widget)
432 Вызывает self.device_list_widget.setObjectName(u"device_list_widget")
433 Записывает в sizePolicy5 значение QSizePolicy(QSizePolicy.Expanding, QSizePolicy.Expanding)
434 Вызывает sizePolicy5.setHorizontalStretch(0)
435 Вызывает sizePolicy5.setVerticalStretch(0)
436 Вызывает sizePolicy5.setHeightForWidth(self.device_list_widget.sizePolicy().hasHeightForWidth())
437 Вызывает self.device_list_widget.setSizePolicy(sizePolicy5)
438 Вызывает self.device_list_widget.setMinimumSize(QSize(0, 0))
439 Вызывает self.device_list_widget.setVerticalScrollBarPolicy(Qt.ScrollBarAsNeeded)
440 Вызывает self.device_list_widget.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
442 Вызывает self.verticalLayout.addWidget(self.device_list_widget)
444 Записывает в self.line_3 значение QFrame(self.device_widget)
445 Вызывает self.line_3.setObjectName(u"line_3")
446 Вызывает self.line_3.setFrameShape(QFrame.HLine)
447 Вызывает self.line_3.setFrameShadow(QFrame.Sunken)
449 Вызывает self.verticalLayout.addWidget(self.line_3)
451 Записывает в self.muserver_label значение QLabel(self.device_widget)
452 Вызывает self.muserver_label.setObjectName(u"muserver_label")
454 Вызывает self.verticalLayout.addWidget(self.muserver_label)
456 Записывает в self.verticalLayout_8 значение QVBoxLayout()
457 Вызывает self.verticalLayout_8.setObjectName(u"verticalLayout_8")
458 Вызывает self.verticalLayout_8.setContentsMargins(2, 2, 2, 2)
459 Записывает в self.horizontalLayout_5 значение QHBoxLayout()
460 Вызывает self.horizontalLayout_5.setObjectName(u"horizontalLayout_5")
461 Вызывает self.horizontalLayout_5.setContentsMargins(0, 0, 0, 0)
462 Записывает в self.muserver_start_stop_button значение ControlQPushButton(self.device_widget)
463 Вызывает self.muserver_start_stop_button.setObjectName(u"muserver_start_stop_button")
464 Вызывает self.muserver_start_stop_button.setEnabled(True)
465 Вызывает self.muserver_start_stop_button.setIcon(icon8)
466 Вызывает self.muserver_start_stop_button.setCheckable(True)
467 Вызывает self.muserver_start_stop_button.setProperty("frameless", True)
469 Вызывает self.horizontalLayout_5.addWidget(self.muserver_start_stop_button)
471 Записывает в self.use_device_autojoin_setting_checkbox значение QCheckBox(self.device_widget)
472 Вызывает self.use_device_autojoin_setting_checkbox.setObjectName(u"use_device_autojoin_setting_checkbox")
473 Вызывает self.use_device_autojoin_setting_checkbox.setLayoutDirection(Qt.RightToLeft)
474 Вызывает self.use_device_autojoin_setting_checkbox.setChecked(True)
476 Вызывает self.horizontalLayout_5.addWidget(self.use_device_autojoin_setting_checkbox)
478 Записывает в self.line_4 значение QFrame(self.device_widget)
479 Вызывает self.line_4.setObjectName(u"line_4")
480 Вызывает self.line_4.setFrameShape(QFrame.VLine)
481 Вызывает self.line_4.setFrameShadow(QFrame.Sunken)
483 Вызывает self.horizontalLayout_5.addWidget(self.line_4)
485 Записывает в self.label значение QLabel(self.device_widget)
486 Вызывает self.label.setObjectName(u"label")
487 Записывает в font6 значение QFont()
488 Вызывает font6.setBold(True)
489 Вызывает self.label.setFont(font6)
491 Вызывает self.horizontalLayout_5.addWidget(self.label)
493 Записывает в self.multiuser_session_lineEdit значение FramelessQLineEdit(self.device_widget)
494 Вызывает self.multiuser_session_lineEdit.setObjectName(u"multiuser_session_lineEdit")
495 Вызывает sizePolicy1.setHeightForWidth(self.multiuser_session_lineEdit.sizePolicy().hasHeightForWidth())
496 Вызывает self.multiuser_session_lineEdit.setSizePolicy(sizePolicy1)
497 Вызывает self.multiuser_session_lineEdit.setMinimumSize(QSize(0, 0))
498 Вызывает self.multiuser_session_lineEdit.setMaximumSize(QSize(16777215, 16777215))
499 Записывает в font7 значение QFont()
500 Вызывает font7.setPointSize(8)
501 Вызывает self.multiuser_session_lineEdit.setFont(font7)
502 Вызывает self.multiuser_session_lineEdit.setProperty("recording", True)
504 Вызывает self.horizontalLayout_5.addWidget(self.multiuser_session_lineEdit)
506 Записывает в self.multiuser_session_inc_button значение QPushButton(self.device_widget)
507 Вызывает self.multiuser_session_inc_button.setObjectName(u"multiuser_session_inc_button")
508 Вызывает self.multiuser_session_inc_button.setEnabled(True)
509 Записывает в sizePolicy6 значение QSizePolicy(QSizePolicy.Minimum, QSizePolicy.Preferred)
510 Вызывает sizePolicy6.setHorizontalStretch(0)
511 Вызывает sizePolicy6.setVerticalStretch(0)
512 Вызывает sizePolicy6.setHeightForWidth(self.multiuser_session_inc_button.sizePolicy().hasHeightForWidth())
513 Вызывает self.multiuser_session_inc_button.setSizePolicy(sizePolicy6)
514 Записывает в icon10 значение QIcon()
515 Вызывает icon10.addFile(u":/icons/images/icon_add_disabled.png", QSize(), QIcon.Normal, QIcon.Off)
516 Вызывает icon10.addFile(u":/icons/images/icon_add.png", QSize(), QIcon.Normal, QIcon.On)
517 Вызывает self.multiuser_session_inc_button.setIcon(icon10)
518 Вызывает self.multiuser_session_inc_button.setProperty("frameless", True)
520 Вызывает self.horizontalLayout_5.addWidget(self.multiuser_session_inc_button)
523 Вызывает self.verticalLayout_8.addLayout(self.horizontalLayout_5)
526 Вызывает self.verticalLayout.addLayout(self.verticalLayout_8)
528 Записывает в self.horizontalLayout_2 значение QHBoxLayout()
529 Вызывает self.horizontalLayout_2.setSpacing(3)
530 Вызывает self.horizontalLayout_2.setObjectName(u"horizontalLayout_2")
532 Вызывает self.verticalLayout.addLayout(self.horizontalLayout_2)
535 Вызывает self.horizontalLayout_4.addWidget(self.device_widget)
537 Записывает в self.frame_right значение QFrame(self.centralwidget)
538 Вызывает self.frame_right.setObjectName(u"frame_right")
539 Вызывает self.frame_right.setMinimumSize(QSize(100, 0))
540 Вызывает self.frame_right.setFrameShape(QFrame.StyledPanel)
541 Вызывает self.frame_right.setFrameShadow(QFrame.Raised)
542 Записывает в self.verticalLayout_2 значение QVBoxLayout(self.frame_right)
543 Вызывает self.verticalLayout_2.setSpacing(6)
544 Вызывает self.verticalLayout_2.setObjectName(u"verticalLayout_2")
545 Вызывает self.verticalLayout_2.setContentsMargins(0, 0, 0, 0)
546 Записывает в self.splitter значение QSplitter(self.frame_right)
547 Вызывает self.splitter.setObjectName(u"splitter")
548 Вызывает self.splitter.setOrientation(Qt.Vertical)
549 Записывает в self.tabs_main значение QTabWidget(self.splitter)
550 Вызывает self.tabs_main.setObjectName(u"tabs_main")
551 Вызывает self.splitter.addWidget(self.tabs_main)
552 Записывает в self.frame_logger значение QFrame(self.splitter)
553 Вызывает self.frame_logger.setObjectName(u"frame_logger")
554 Вызывает self.frame_logger.setMinimumSize(QSize(0, 100))
555 Вызывает self.frame_logger.setFrameShape(QFrame.StyledPanel)
556 Вызывает self.frame_logger.setFrameShadow(QFrame.Raised)
557 Записывает в self.verticalLayout_4 значение QVBoxLayout(self.frame_logger)
558 Вызывает self.verticalLayout_4.setSpacing(4)
559 Вызывает self.verticalLayout_4.setObjectName(u"verticalLayout_4")
560 Вызывает self.verticalLayout_4.setContentsMargins(0, 0, 0, 0)
561 Записывает в self.logger_options значение QHBoxLayout()
562 Вызывает self.logger_options.setObjectName(u"logger_options")
563 Записывает в self.logger_level_comboBox значение QComboBox(self.frame_logger)
564 Вызывает self.logger_level_comboBox.addItem("")
565 Вызывает self.logger_level_comboBox.addItem("")
566 Вызывает self.logger_level_comboBox.addItem("")
567 Вызывает self.logger_level_comboBox.addItem("")
568 Вызывает self.logger_level_comboBox.setObjectName(u"logger_level_comboBox")
569 Записывает в sizePolicy7 значение QSizePolicy(QSizePolicy.Preferred, QSizePolicy.Fixed)
570 Вызывает sizePolicy7.setHorizontalStretch(1)
571 Вызывает sizePolicy7.setVerticalStretch(0)
572 Вызывает sizePolicy7.setHeightForWidth(self.logger_level_comboBox.sizePolicy().hasHeightForWidth())
573 Вызывает self.logger_level_comboBox.setSizePolicy(sizePolicy7)
575 Вызывает self.logger_options.addWidget(self.logger_level_comboBox)
577 Записывает в self.logger_options_spacer_0 значение QSpacerItem(40, 20, QSizePolicy.Expanding, QSizePolicy.Minimum)
579 Вызывает self.logger_options.addItem(self.logger_options_spacer_0)
581 Записывает в self.logger_wrap_checkbox значение QCheckBox(self.frame_logger)
582 Вызывает self.logger_wrap_checkbox.setObjectName(u"logger_wrap_checkbox")
584 Вызывает self.logger_options.addWidget(self.logger_wrap_checkbox)
586 Записывает в self.logger_wrap_label значение QLabel(self.frame_logger)
587 Вызывает self.logger_wrap_label.setObjectName(u"logger_wrap_label")
589 Вызывает self.logger_options.addWidget(self.logger_wrap_label)
591 Записывает в self.logger_options_spacer_1 значение QSpacerItem(20, 20, QSizePolicy.Expanding, QSizePolicy.Minimum)
593 Вызывает self.logger_options.addItem(self.logger_options_spacer_1)
595 Записывает в self.logger_autoscroll_checkbox значение QCheckBox(self.frame_logger)
596 Вызывает self.logger_autoscroll_checkbox.setObjectName(u"logger_autoscroll_checkbox")
598 Вызывает self.logger_options.addWidget(self.logger_autoscroll_checkbox)
600 Записывает в self.logger_autoscroll_label значение QLabel(self.frame_logger)
601 Вызывает self.logger_autoscroll_label.setObjectName(u"logger_autoscroll_label")
603 Вызывает self.logger_options.addWidget(self.logger_autoscroll_label)
605 Записывает в self.logger_options_spacer_2 значение QSpacerItem(20, 0, QSizePolicy.Expanding, QSizePolicy.Minimum)
607 Вызывает self.logger_options.addItem(self.logger_options_spacer_2)
609 Записывает в self.clear_log_button значение QPushButton(self.frame_logger)
610 Вызывает self.clear_log_button.setObjectName(u"clear_log_button")
612 Вызывает self.logger_options.addWidget(self.clear_log_button)
615 Вызывает self.verticalLayout_4.addLayout(self.logger_options)
617 Записывает в self.base_console значение QPlainTextEdit(self.frame_logger)
618 Вызывает self.base_console.setObjectName(u"base_console")
619 Записывает в palette значение QPalette()
620 Записывает в brush значение QBrush(QColor(177, 177, 177, 255))
621 Вызывает brush.setStyle(Qt.SolidPattern)
622 Вызывает palette.setBrush(QPalette.Active, QPalette.WindowText, brush)
623 Записывает в brush1 значение QBrush(QColor(36, 36, 36, 255))
624 Вызывает brush1.setStyle(Qt.SolidPattern)
625 Вызывает palette.setBrush(QPalette.Active, QPalette.Button, brush1)
626 Вызывает palette.setBrush(QPalette.Active, QPalette.Text, brush)
627 Вызывает palette.setBrush(QPalette.Active, QPalette.ButtonText, brush)
628 Вызывает palette.setBrush(QPalette.Active, QPalette.Base, brush1)
629 Вызывает palette.setBrush(QPalette.Active, QPalette.Window, brush1)
630 Записывает в gradient значение QLinearGradient(0, 0, 0, 1)
631 Вызывает gradient.setSpread(QGradient.PadSpread)
632 Вызывает gradient.setCoordinateMode(QGradient.ObjectBoundingMode)
633 Вызывает gradient.setColorAt(0, QColor(255, 160, 47, 255))
634 Вызывает gradient.setColorAt(1, QColor(215, 128, 26, 255))
635 Записывает в brush2 значение QBrush(gradient)
636 Вызывает palette.setBrush(QPalette.Active, QPalette.Highlight, brush2)
637 Вызывает palette.setBrush(QPalette.Inactive, QPalette.WindowText, brush)
638 Вызывает palette.setBrush(QPalette.Inactive, QPalette.Button, brush1)
639 Вызывает palette.setBrush(QPalette.Inactive, QPalette.Text, brush)
640 Вызывает palette.setBrush(QPalette.Inactive, QPalette.ButtonText, brush)
641 Вызывает palette.setBrush(QPalette.Inactive, QPalette.Base, brush1)
642 Вызывает palette.setBrush(QPalette.Inactive, QPalette.Window, brush1)
643 Записывает в gradient1 значение QLinearGradient(0, 0, 0, 1)
644 Вызывает gradient1.setSpread(QGradient.PadSpread)
645 Вызывает gradient1.setCoordinateMode(QGradient.ObjectBoundingMode)
646 Вызывает gradient1.setColorAt(0, QColor(255, 160, 47, 255))
647 Вызывает gradient1.setColorAt(1, QColor(215, 128, 26, 255))
648 Записывает в brush3 значение QBrush(gradient1)
649 Вызывает palette.setBrush(QPalette.Inactive, QPalette.Highlight, brush3)
650 Записывает в brush4 значение QBrush(QColor(64, 64, 64, 255))
651 Вызывает brush4.setStyle(Qt.SolidPattern)
652 Вызывает palette.setBrush(QPalette.Disabled, QPalette.WindowText, brush4)
653 Записывает в brush5 значение QBrush(QColor(50, 50, 50, 255))
654 Вызывает brush5.setStyle(Qt.SolidPattern)
655 Вызывает palette.setBrush(QPalette.Disabled, QPalette.Button, brush5)
656 Вызывает palette.setBrush(QPalette.Disabled, QPalette.Text, brush4)
657 Вызывает palette.setBrush(QPalette.Disabled, QPalette.ButtonText, brush4)
658 Вызывает palette.setBrush(QPalette.Disabled, QPalette.Base, brush5)
659 Вызывает palette.setBrush(QPalette.Disabled, QPalette.Window, brush5)
660 Записывает в gradient2 значение QLinearGradient(0, 0, 0, 1)
661 Вызывает gradient2.setSpread(QGradient.PadSpread)
662 Вызывает gradient2.setCoordinateMode(QGradient.ObjectBoundingMode)
663 Вызывает gradient2.setColorAt(0, QColor(255, 160, 47, 255))
664 Вызывает gradient2.setColorAt(1, QColor(215, 128, 26, 255))
665 Записывает в brush6 значение QBrush(gradient2)
666 Вызывает palette.setBrush(QPalette.Disabled, QPalette.Highlight, brush6)
667 Вызывает self.base_console.setPalette(palette)
668 Записывает в font8 значение QFont()
669 Вызывает font8.setFamilies([u"DroidSansMono"])
670 Вызывает self.base_console.setFont(font8)
671 Вызывает self.base_console.setUndoRedoEnabled(False)
672 Вызывает self.base_console.setLineWrapMode(QPlainTextEdit.NoWrap)
673 Вызывает self.base_console.setReadOnly(True)
674 Вызывает self.base_console.setCenterOnScroll(False)
676 Вызывает self.verticalLayout_4.addWidget(self.base_console)
678 Записывает в self.horizontalLayout_6 значение QHBoxLayout()
679 Вызывает self.horizontalLayout_6.setObjectName(u"horizontalLayout_6")
680 Записывает в self.horizontalSpacer_3 значение QSpacerItem(40, 20, QSizePolicy.Expanding, QSizePolicy.Minimum)
682 Вызывает self.horizontalLayout_6.addItem(self.horizontalSpacer_3)
684 Записывает в self.recording_status значение QLabel(self.frame_logger)
685 Вызывает self.recording_status.setObjectName(u"recording_status")
687 Вызывает self.horizontalLayout_6.addWidget(self.recording_status)
689 Записывает в self.line_6 значение QFrame(self.frame_logger)
690 Вызывает self.line_6.setObjectName(u"line_6")
691 Вызывает self.line_6.setFrameShape(QFrame.VLine)
692 Вызывает self.line_6.setFrameShadow(QFrame.Sunken)
694 Вызывает self.horizontalLayout_6.addWidget(self.line_6)
696 Записывает в self.current_address_value значение QLineEdit(self.frame_logger)
697 Вызывает self.current_address_value.setObjectName(u"current_address_value")
698 Вызывает sizePolicy4.setHeightForWidth(self.current_address_value.sizePolicy().hasHeightForWidth())
699 Вызывает self.current_address_value.setSizePolicy(sizePolicy4)
700 Вызывает self.current_address_value.setStyleSheet(u"border: 0px; background-color: rgba(0, 0, 0, 0)")
701 Вызывает self.current_address_value.setAlignment(Qt.AlignRight|Qt.AlignTrailing|Qt.AlignVCenter)
703 Вызывает self.horizontalLayout_6.addWidget(self.current_address_value)
705 Записывает в self.line_5 значение QFrame(self.frame_logger)
706 Вызывает self.line_5.setObjectName(u"line_5")
707 Вызывает self.line_5.setFrameShape(QFrame.VLine)
708 Вызывает self.line_5.setFrameShadow(QFrame.Sunken)
710 Вызывает self.horizontalLayout_6.addWidget(self.line_5)
712 Записывает в self.current_config_file_value значение QLabel(self.frame_logger)
713 Вызывает self.current_config_file_value.setObjectName(u"current_config_file_value")
715 Вызывает self.horizontalLayout_6.addWidget(self.current_config_file_value)
718 Вызывает self.verticalLayout_4.addLayout(self.horizontalLayout_6)
720 Вызывает self.splitter.addWidget(self.frame_logger)
722 Вызывает self.verticalLayout_2.addWidget(self.splitter)
725 Вызывает self.horizontalLayout_4.addWidget(self.frame_right)
727 Записывает в self.line_2 значение QFrame(self.centralwidget)
728 Вызывает self.line_2.setObjectName(u"line_2")
729 Вызывает self.line_2.setFrameShape(QFrame.VLine)
730 Вызывает self.line_2.setFrameShadow(QFrame.Sunken)
732 Вызывает self.horizontalLayout_4.addWidget(self.line_2)
735 Вызывает self.verticalLayout_3.addLayout(self.horizontalLayout_4)
737 Вызывает switchboard_window.setCentralWidget(self.centralwidget)
738 Вызывает self.line.raise_()
739 Записывает в self.statusbar значение QStatusBar(switchboard_window)
740 Вызывает self.statusbar.setObjectName(u"statusbar")
741 Вызывает switchboard_window.setStatusBar(self.statusbar)
742 Записывает в self.menu_bar значение QMenuBar(switchboard_window)
743 Вызывает self.menu_bar.setObjectName(u"menu_bar")
744 Вызывает self.menu_bar.setGeometry(QRect(0, 0, 1192, 21))
745 Записывает в self.menu_configs значение QMenu(self.menu_bar)
746 Вызывает self.menu_configs.setObjectName(u"menu_configs")
747 Записывает в self.menuConfigs значение QMenu(self.menu_bar)
748 Вызывает self.menuConfigs.setObjectName(u"menuConfigs")
749 Записывает в self.menu_load_config значение QMenu(self.menuConfigs)
750 Вызывает self.menu_load_config.setObjectName(u"menu_load_config")
751 Вызывает switchboard_window.setMenuBar(self.menu_bar)
753 Вызывает self.menu_bar.addAction(self.menuConfigs.menuAction())
754 Вызывает self.menu_bar.addAction(self.menu_configs.menuAction())
755 Вызывает self.menu_configs.addAction(self.update_settings)
756 Вызывает self.menuConfigs.addAction(self.menu_new_config)
757 Вызывает self.menuConfigs.addAction(self.menu_save_config_as)
758 Вызывает self.menuConfigs.addAction(self.menu_delete_config)
759 Вызывает self.menuConfigs.addSeparator()
760 Вызывает self.menuConfigs.addAction(self.menu_load_config.menuAction())
762 Вызывает self.retranslateUi(switchboard_window)
764 Вызывает self.tabs_main.setCurrentIndex(-1)
765 Вызывает self.logger_level_comboBox.setCurrentIndex(2)
768 Вызывает QMetaObject.connectSlotsByName(switchboard_window)
```

<a id="sym-2114704"></a>

## retranslateUi

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/switchboard_ui.py, строка 771 · function

```
retranslateUi(self, switchboard_window)
```

AST · строки 771–867

```
772 Вызывает switchboard_window.setWindowTitle(QCoreApplication.translate("switchboard_window", u"Switchboard", None))
773 Вызывает self.menu_p4_refresh_cl.setText(QCoreApplication.translate("switchboard_window", u"Refresh CL", None))
774 Вызывает self.actionMinimal_Sync.setText(QCoreApplication.translate("switchboard_window", u"Minimal Sync", None))
775 Вызывает self.update_settings.setText(QCoreApplication.translate("switchboard_window", u"Settings", None))
776 Вызывает self.actionAsd.setText(QCoreApplication.translate("switchboard_window", u"asd", None))
777 Вызывает self.menu_new_config.setText(QCoreApplication.translate("switchboard_window", u"New Config", None))
778 Вызывает self.menu_save_config_as.setText(QCoreApplication.translate("switchboard_window", u"Save Config As...", None))
779 Вызывает self.menu_delete_config.setText(QCoreApplication.translate("switchboard_window", u"Delete Current Config", None))
780 Вызывает self.actionTest.setText(QCoreApplication.translate("switchboard_window", u"Test", None))
781 Вызывает self.label_4.setText(QCoreApplication.translate("switchboard_window", u"Sequence", None))
782 Вызывает self.sequence_line_edit.setText(QCoreApplication.translate("switchboard_window", u"Default", None))
783 Вызывает self.slate_label.setText(QCoreApplication.translate("switchboard_window", u"Slate", None))
784 Вызывает self.slate_line_edit.setText(QCoreApplication.translate("switchboard_window", u"SLATE", None))
785 Вызывает self.slate_line_edit.setPlaceholderText("")
786 Вызывает self.take_label.setText(QCoreApplication.translate("switchboard_window", u"Take", None))
787 Вызывает self.record_button.setText("")
788 Вызывает self.settings_button.setText("")
789 Вызывает self.device_add_tool_button.setText(QCoreApplication.translate("switchboard_window", u"Add Device", None))
790 Вызывает self.label_2.setText(QCoreApplication.translate("switchboard_window", u"Level: ", None))
791 Вызывает self.engine_cl_label.setText(QCoreApplication.translate("switchboard_window", u"Engine CL", None))
792 Вызывает self.engine_cl_combo_box.setCurrentText(QCoreApplication.translate("switchboard_window", u"-- None --", None))
793 Вызывает self.refresh_engine_cl_button.setText("")
794 Вызывает self.project_cl_label.setText(QCoreApplication.translate("switchboard_window", u"Project CL", None))
795 Вызывает self.project_cl_combo_box.setItemText(0, QCoreApplication.translate("switchboard_window", u"5435842", None))
797 Вызывает self.project_cl_combo_box.setCurrentText(QCoreApplication.translate("switchboard_window", u"5435842", None))
799 Вызывает self.refresh_project_cl_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Refresh Changelists", None))
801 Вызывает self.refresh_project_cl_button.setText("")
803 Вызывает self.sync_all_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Sync all devices", None))
805 Вызывает self.sync_all_button.setText("")
807 Вызывает self.build_all_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Build on all devices", None))
809 Вызывает self.build_all_button.setText("")
811 Вызывает self.sync_and_build_all_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Sync all devices and immediately build after completion", None))
813 Вызывает self.sync_and_build_all_button.setText("")
815 Вызывает self.device_settings_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Configure Unreal Insights capture", None))
817 Вызывает self.device_settings_button.setText("")
819 Вызывает self.launch_all_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Start all connected devices", None))
821 Вызывает self.launch_all_button.setText("")
823 Вызывает self.connect_all_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Connect all devices", None))
825 Вызывает self.connect_all_button.setText("")
826 Вызывает self.muserver_label.setText(QCoreApplication.translate("switchboard_window", u"Multi-user Server", None))
828 Вызывает self.muserver_start_stop_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Start / stop Unreal Multi-user Server", None))
831 Вызывает self.use_device_autojoin_setting_checkbox.setToolTip(QCoreApplication.translate("switchboard_window", u"If this setting is checked then devices will join a Multi-user session based on their individual auto-join setting.", None))
833 Вызывает self.use_device_autojoin_setting_checkbox.setText(QCoreApplication.translate("switchboard_window", u"Auto-join", None))
834 Вызывает self.label.setText(QCoreApplication.translate("switchboard_window", u"Session:", None))
835 Вызывает self.multiuser_session_lineEdit.setText(QCoreApplication.translate("switchboard_window", u"SessionName", None))
837 Вызывает self.multiuser_session_inc_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Increment the multi-user server session name.", None))
839 Вызывает self.logger_level_comboBox.setItemText(0, QCoreApplication.translate("switchboard_window", u"Message", None))
840 Вызывает self.logger_level_comboBox.setItemText(1, QCoreApplication.translate("switchboard_window", u"OSC", None))
841 Вызывает self.logger_level_comboBox.setItemText(2, QCoreApplication.translate("switchboard_window", u"Debug", None))
842 Вызывает self.logger_level_comboBox.setItemText(3, QCoreApplication.translate("switchboard_window", u"Info", None))
845 Вызывает self.logger_wrap_checkbox.setToolTip(QCoreApplication.translate("switchboard_window", u"If checked, long lines are wrapped to fit within view. Otherwise, you may need to scroll horizontally to read long lines.", None))
848 Вызывает self.logger_wrap_label.setToolTip(QCoreApplication.translate("switchboard_window", u"If checked, long lines are wrapped to fit within view. Otherwise, you may need to scroll horizontally to read long lines.", None))
850 Вызывает self.logger_wrap_label.setText(QCoreApplication.translate("switchboard_window", u"Line Wrap", None))
852 Вызывает self.logger_autoscroll_checkbox.setToolTip(QCoreApplication.translate("switchboard_window", u"If checked, the log view will automatically scroll to the end any time new output is appended.", None))
855 Вызывает self.logger_autoscroll_label.setToolTip(QCoreApplication.translate("switchboard_window", u"If checked, the log view will automatically scroll to the end any time new output is appended.", None))
857 Вызывает self.logger_autoscroll_label.setText(QCoreApplication.translate("switchboard_window", u"Auto Scroll", None))
858 Вызывает self.clear_log_button.setText(QCoreApplication.translate("switchboard_window", u"Clear", None))
860 Вызывает self.clear_log_button.setToolTip(QCoreApplication.translate("switchboard_window", u"Clear the log window", None))
862 Вызывает self.recording_status.setText(QCoreApplication.translate("switchboard_window", u"Recording Status", None))
863 Вызывает self.current_address_value.setText(QCoreApplication.translate("switchboard_window", u"Address", None))
864 Вызывает self.current_config_file_value.setText(QCoreApplication.translate("switchboard_window", u"TextLabel", None))
865 Вызывает self.menu_configs.setTitle(QCoreApplication.translate("switchboard_window", u"Settings", None))
866 Вызывает self.menuConfigs.setTitle(QCoreApplication.translate("switchboard_window", u"Configs", None))
867 Вызывает self.menu_load_config.setTitle(QCoreApplication.translate("switchboard_window", u"Load Config", None))
```

<a id="sym-2114705"></a>

## set_qt_property

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 8 · function

```
set_qt_property(widget, prop, value)
```

AST · строки 8–13

```
9 Операция — ''' Sets Qt property and refreshes the styles '''
10 Вызывает widget.setProperty(prop, value)
11 Вызывает widget.style().unpolish(widget)
12 Вызывает widget.style().polish(widget)
13 Вызывает widget.update()
```

<a id="sym-2114706"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 26 · function

```
__init__(self, parent=None)
```

AST · строки 26–81

```
27 Вызывает super().__init__(parent)
28 Записывает в self._value значение 1
29 Записывает в self._minimum значение 1
30 Записывает в self._maximum значение 999
33 Записывает в self._layout значение QHBoxLayout(self)
34 Вызывает self._layout.setSpacing(0)
35 Вызывает self._layout.setContentsMargins(0, 0, 0, 0)
39 Записывает в line_edit_width значение 60
40 Записывает в self._line_edit значение QLineEdit(self)
41 Вызывает self._line_edit.setAlignment(Qt.AlignCenter)
42 Вызывает self._line_edit.setText(str(self._value))
43 Вызывает self._line_edit.setFixedWidth(line_edit_width)
44 Вызывает self._line_edit.editingFinished.connect(self._on_editing_finished)
46 Вызывает set_qt_property(self._line_edit, "frameless", True)
49 Вызывает self._line_edit.installEventFilter(self)
52 Записывает в self._button_widget значение QWidget(self)
53 Записывает в self._button_layout значение QVBoxLayout(self._button_widget)
54 Вызывает self._button_layout.setSpacing(0)
55 Вызывает self._button_layout.setContentsMargins(0, 0, 0, 0)
57 Записывает в buttons_width значение 20
60 Записывает в self._up_button значение QPushButton("▲", self._button_widget)
61 Вызывает self._up_button.setFixedSize(buttons_width, 13)
62 Вызывает self._up_button.setFont(QFont("Arial", 7))
63 Вызывает self._up_button.clicked.connect(self._increment)
66 Записывает в self._down_button значение QPushButton("▼", self._button_widget)
67 Вызывает self._down_button.setFixedSize(buttons_width, 13)
68 Вызывает self._down_button.setFont(QFont("Arial", 7))
69 Вызывает self._down_button.clicked.connect(self._decrement)
72 Вызывает self._button_layout.addWidget(self._up_button)
73 Вызывает self._button_layout.addWidget(self._down_button)
76 Вызывает self._layout.addWidget(self._line_edit)
77 Вызывает self._layout.addWidget(self._button_widget)
80 Вызывает self.setSizePolicy(QSizePolicy.Fixed, QSizePolicy.Fixed)
81 Вызывает self.setFixedWidth(line_edit_width + buttons_width)
```

<a id="sym-2114707"></a>

## value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 83 · function

```
value(self)
```

AST · строки 83–84

```
84 Возвращает self._value
```

<a id="sym-2114708"></a>

## setValue

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 86 · function

```
setValue(self, value)
```

AST · строки 86–91

```
87 Записывает в value значение max(self._minimum, min(self._maximum, int(value)))
88 Если value != self._value
89   Записывает в self._value значение value
90   Вызывает self._line_edit.setText(str(value))
91   Вызывает self.valueChanged.emit(value)
```

<a id="sym-2114709"></a>

## setMinimum

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 93 · function

```
setMinimum(self, minimum)
```

AST · строки 93–94

```
94 Записывает в self._minimum значение minimum
```

<a id="sym-2114710"></a>

## setMaximum

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 96 · function

```
setMaximum(self, maximum)
```

AST · строки 96–97

```
97 Записывает в self._maximum значение maximum
```

<a id="sym-2114711"></a>

## minimum

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 99 · function

```
minimum(self)
```

AST · строки 99–100

```
100 Возвращает self._minimum
```

<a id="sym-2114712"></a>

## maximum

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 102 · function

```
maximum(self)
```

AST · строки 102–103

```
103 Возвращает self._maximum
```

<a id="sym-2114713"></a>

## setAlignment

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 105 · function

```
setAlignment(self, alignment)
```

AST · строки 105–106

```
106 Вызывает self._line_edit.setAlignment(alignment)
```

<a id="sym-2114714"></a>

## setFont

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 108 · function

```
setFont(self, font)
```

AST · строки 108–109

```
109 Вызывает self._line_edit.setFont(font)
```

<a id="sym-2114715"></a>

## _on_editing_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 111 · function

```
_on_editing_finished(self)
```

AST · строки 111–126

```
112 Защищённый блок — try
113   Записывает в value значение int(self._line_edit.text())
114   Записывает в value значение max(self._minimum, min(self._maximum, value))
116   Если value != self._value
117     Записывает в self._value значение value
118     Вызывает self._line_edit.setText(str(value))
119     Вызывает self.valueChanged.emit(value)
121   Вызывает self.editingFinished.emit()
123   Обработчик исключения — except ValueError: # Reset to current value if input is invalid
125     Вызывает self._line_edit.setText(str(self._value))
126     Вызывает self.editingFinished.emit()
```

<a id="sym-2114716"></a>

## _increment

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 128 · function

```
_increment(self)
```

AST · строки 128–131

```
129 Записывает в new_value значение min(self._maximum, self._value + 1)
130 Если new_value != self._value
131   Вызывает self.setValue(new_value)
```

<a id="sym-2114717"></a>

## _decrement

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 133 · function

```
_decrement(self)
```

AST · строки 133–136

```
134 Записывает в new_value значение max(self._minimum, self._value - 1)
135 Если new_value != self._value
136   Вызывает self.setValue(new_value)
```

<a id="sym-2114718"></a>

## eventFilter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/ui/take_spin_box.py, строка 138 · function

```
eventFilter(self, source, event)
```

AST файла · строки 138–159

```
139 Операция — ''' Handle hover events for frameless styling and key press events '''
140 Если source == self._line_edit
141   Если event.type() == event.Type.Enter
143     Вызывает set_qt_property(self._line_edit, "frameless", False)
144     Возвращает False
145   Иначе, если event.type() == event.Type.Leave
147     Если not self._line_edit.hasFocus()
148       Вызывает set_qt_property(self._line_edit, "frameless", True)
149     Возвращает False
150   Иначе, если event.type() == event.Type.KeyPress
152     Если event.key() in (Qt.Key_Return, Qt.Key_Enter)
153       Вызывает self._line_edit.clearFocus()
154       Вызывает set_qt_property(self._line_edit, "frameless", True)
155       Возвращает False
156   Иначе, если event.type() == event.Type.FocusOut
157     Вызывает set_qt_property(self._line_edit, "frameless", True)
158     Возвращает False
159 Возвращает super().eventFilter(source, event)
```

<a id="sym-2114719"></a>

## open_logs_folder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 19 · function

```
open_logs_folder()
```

AST · строки 19–23

```
20 Записывает в path значение DeviceUnreal.get_log_download_dir()
21 Если path and path.is_dir()
22   Записывает в url значение QtCore.QUrl.fromLocalFile(str(path))
23   Вызывает QtGui.QDesktopServices.openUrl(url)
```

<a id="sym-2114720"></a>

## execute_zip_logs_workflow

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 26 · function

```
execute_zip_logs_workflow(config: Config, devices: typing.List[DeviceUnreal])
```

AST · строки 26–73

```
27 Операция — """ Zip up all important log files asking the user about preferences in certain edge cases. """
28 Вложенное определение — def should_skip_because_running_devices():
46 Вложенное определение — def ask_log_zip_name():
65 Если should_skip_because_running_devices()
66   Возвращает False
68 Записывает в zip_destination значение ask_log_zip_name()
69 Если zip_destination is not None
70   Вызывает zip_logs(zip_destination=zip_destination, config=config, devices=devices)
71   Возвращает True
73 Возвращает False
```

<a id="sym-2114721"></a>

## execute_zip_logs_workflow::should_skip_because_running_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 28 · function

```
execute_zip_logs_workflow::should_skip_because_running_devices()
```

AST · строки 28–44

```
29 Записывает в running_devices значение [device for device in devices if device.status in [DeviceStatus.CONNECTING, DeviceStatus.OPEN, DeviceStatus.CLOSING]]
31 Если len(running_devices) > 0
32   Записывает в pretty_devices_str значение ""
33   Цикл — for name in list(map(lambda device: device.name, running_devices))
34     Обновляет pretty_devices_str операцией += с f" - {name}\n"
35   Записывает в continue_answer значение QtWidgets.QMessageBox.question( None, "Devices still running", f"The following devices are still running:\n{pretty_devices_str}" "\nThese devices should be closed to have their latest logs included.\nDo you want to continue anyway?", QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No )
43   Возвращает True if continue_answer == QtWidgets.QMessageBox.No else False
44 Возвращает False
```

<a id="sym-2114722"></a>

## execute_zip_logs_workflow::ask_log_zip_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 46 · function

```
execute_zip_logs_workflow::ask_log_zip_name()
```

AST · строки 46–63

```
47 Записывает в modtime значение datetime.now()
48 Записывает в default_name значение f"Logs-{modtime.strftime('%Y.%m.%d-%H.%M.%S')}"
49 Записывает в result значение QtWidgets.QInputDialog.getText( None, "Name .zip file", "New .zip file name:", QtWidgets.QLineEdit.Normal, default_name )
57 Если not result[1]
58   Возвращает None
60 Записывает в file_path значение os.path.join(DeviceUnreal.get_log_download_dir(), result[0])
61 Если not file_path.endswith(".zip")
62   Обновляет file_path операцией += с ".zip"
63 Возвращает file_path
```

<a id="sym-2114723"></a>

## zip_logs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 76 · function

```
zip_logs(zip_destination: str, config: Config, devices: typing.List[DeviceUnreal])
```

AST · строки 76–121

```
77 Операция — """ Collects all relevant logs and saves them.
    """
79 Вложенное определение — def process_log_file(abs_file_path: str, zip_path_name: str, zip_file: ZipFile):
89 Вложенное определение — def copy_db_file(abs_file_path: str, zip_path_name: str, zip_file: ZipFile):
105 Записывает в files_to_remove значение []
106 В контексте — with ZipFile(zip_destination, "w") as zip_file
107   Вызывает iterate_log_files( config, devices, lambda abs_file_path, zip_path_name, zip_file=zip_file: process_log_file(abs_file_path, zip_path_name, zip_file) )
113 Цикл — for file_to_remove in files_to_remove
114   Защищённый блок — try
115     Вызывает os.remove(file_to_remove)
116     Обработчик исключения — except FileNotFoundError: # Backup never created (e.g. sqlite3.connect failed); nothing to clean up.
118       Операция — pass
119     Обработчик исключения — except OSError as e: # Defensive: any lingering OS lock (Windows WinError 32) or permission issue.
121       Вызывает LOGGER.warning(f"Failed to remove temporary file {file_to_remove}: {e}")
```

<a id="sym-2114724"></a>

## zip_logs::process_log_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 79 · function

```
zip_logs::process_log_file(abs_file_path: str, zip_path_name: str, zip_file: ZipFile)
```

AST · строки 79–87

```
81 Если abs_file_path.endswith(".db")
82   Вызывает copy_db_file(abs_file_path, zip_path_name, zip_file)
84 Иначе, если abs_file_path.endswith(".db-shm") or abs_file_path.endswith(".db-wal")
85   Завершает вызов без значения
86 Иначе
87   Вызывает zip_file.write(abs_file_path, zip_path_name)
```

<a id="sym-2114725"></a>

## zip_logs::copy_db_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 89 · function

```
zip_logs::copy_db_file(abs_file_path: str, zip_path_name: str, zip_file: ZipFile)
```

AST · строки 89–103

```
90 Записывает в copy_path значение os.path.join(os.path.dirname(zip_destination), os.path.basename(zip_path_name))
94 Вызывает files_to_remove.append(copy_path)
95 Защищённый блок — try
96   В контексте — with contextlib.closing(sqlite3.connect(abs_file_path)) as original, \ contextlib.closing(sqlite3.connect(copy_path)) as copy
98     Вызывает original.backup(copy)
99   Вызывает zip_file.write(copy_path, zip_path_name)
100   Обработчик исключения — except sqlite3.Error
101     Вызывает LOGGER.error(f"Failed to access database file {abs_file_path}")
102   Обработчик исключения — except (OSError, IOError)
103     Вызывает LOGGER.error(f"Failed to create temporary file {copy_path} while backing up original {abs_file_path}")
```

<a id="sym-2114726"></a>

## iterate_log_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 124 · function

```
iterate_log_files(config: Config, devices: typing.List[DeviceUnreal], consumer: typing.Callable[[str, str], None])
```

AST · строки 124–158

```
125 Операция — """
        Passes the abolute files paths of all important log files:
        - all latest .log files in Switchboard log folder
        - all latest .utrace files in Switchboard log folder
        - all multiuser session files in Programs/UnrealMultiUserServerIntermediateMultiUser
        - multiuser log file ProgramsUnrealMultiUserServerSavedLogsUnrealMultiUserServer.log

        The arguments of the consumer:
            1 The absolute file path of the file
            2 A short unique relative file path (includes file name), useful for zipping
    """
136 Вложенное определение — def iterate_file_list(files: typing.Iterable[str]):
141 Вложенное определение — def iterate_mu_session_files():
149 Записывает в latest_log_file_names значение map(lambda device: device.last_log_path.get_value(), devices)
150 Вызывает iterate_file_list(latest_log_file_names)
152 Записывает в latest_trace_paths значение map(lambda device: device.last_trace_path.get_value(), devices)
153 Вызывает iterate_file_list(latest_trace_paths)
155 Вызывает iterate_mu_session_files()
156 Вызывает consumer(config.multiuser_server_log_path(), os.path.join("MultiUserServer", "UnrealMultiUserServer.log"))
158 Вызывает consumer(FILE_HANDLER.baseFilename, "Switchboard.log")
```

<a id="sym-2114727"></a>

## iterate_log_files::iterate_file_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 136 · function

```
iterate_log_files::iterate_file_list(files: typing.Iterable[str])
```

AST · строки 136–139

```
137 Цикл — for file_path in files
138   Если os.path.isfile(file_path)
139     Вызывает consumer(file_path, os.path.join("Devices", os.path.basename(file_path)))
```

<a id="sym-2114728"></a>

## iterate_log_files::iterate_mu_session_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/util/collect_logs.py, строка 141 · function

```
iterate_log_files::iterate_mu_session_files()
```

AST · строки 141–147

```
142 Цикл — for current_dir, _, files in os.walk(config.multiuser_server_session_directory_path())
143   Цикл — for file in files
144     Записывает в abs_path значение os.path.join(current_dir, file)
145     Записывает в root_mu_path значение pathlib.Path(config.multiuser_server_session_directory_path())
146     Записывает в relative_path значение pathlib.Path(abs_path).relative_to(root_mu_path)
147     Вызывает consumer(abs_path, os.path.join("MultiUserServer", relative_path))
```

<a id="sym-2114729"></a>

## _extractor

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 12 · function

```
_extractor(self, args: Union[str, list[str]])
```

AST · строки 12–13

```
13 Возвращает switchboard_application.CommandLineExtractor(args)
```

<a id="sym-2114730"></a>

## _tokens

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 15 · function

```
_tokens(self, args: Union[str, list[str]])
```

AST · строки 15–16

```
16 Возвращает self._extractor(args).tokens
```

<a id="sym-2114731"></a>

## _mu_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 19 · function

```
_mu_path(self)
```

AST · строки 19–25

```
20 Если sys.platform.startswith('win')
21   Возвращает (R'C:\Program Files\Epic Games\UE_5.2' R'\Engine\Binaries\Win64\UnrealMultiUserSlateServer.EXE')
23 Иначе
24   Возвращает ('/home/epic/UE 5.2/' 'Engine/Binaries/Linux/UnrealMultiUserSlateServer')
```

<a id="sym-2114732"></a>

## _test_multiuser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 27 · function

```
_test_multiuser(self)
```

AST · строки 27–64

```
28 Операция — ''' Inner test, called with varying `sys.platform` mock patches. '''
30 Вызывает self.assertEqual( self._tokens(f'"{self._mu_path}"'), [self._mu_path], 'argv[0] containing spaces and/or backslashes')
35 Записывает в TRANSPORT_UNICAST значение '127.0.0.1:9030'
36 Записывает в SERVER_NAME значение 'MU_Server-001'
38 Записывает в EXPECTED_TOKENS значение [ self._mu_path, f'-CONCERTSERVER={SERVER_NAME}', f'-UDPMESSAGING_TRANSPORT_UNICAST={TRANSPORT_UNICAST}']
42 Вызывает self.assertEqual( self._tokens( f'"{self._mu_path}"' f' -CONCERTSERVER={SERVER_NAME}' f' -UDPMESSAGING_TRANSPORT_UNICAST={TRANSPORT_UNICAST}'), EXPECTED_TOKENS, 'argv[0] token should be unquoted')
50 Вызывает self.assertEqual( self._tokens( f'"{self._mu_path}"' f' -CONCERTSERVER="{SERVER_NAME}"' f' -UDPMESSAGING_TRANSPORT_UNICAST="{TRANSPORT_UNICAST}"'), EXPECTED_TOKENS, 'argv[1:] quoted value quotes removed')
58 Вызывает self.assertEqual( self._tokens( f'"{self._mu_path}"' f' "-CONCERTSERVER={SERVER_NAME}"' f' "-UDPMESSAGING_TRANSPORT_UNICAST={TRANSPORT_UNICAST}"'), EXPECTED_TOKENS, 'argv[1:] enclosing quotes removed')
```

<a id="sym-2114733"></a>

## test_tokenization

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 66 · function

```
test_tokenization(self)
```

AST · строки 66–80

```
67 Вызывает self.assertEqual( self._tokens('foo'), ['foo'], 'Base case')
72 Вызывает self.assertEqual( self._tokens('foo bar baz'), ['foo', 'bar', 'baz'], 'Unquoted spaces split tokens')
77 Вызывает self.assertEqual( self._tokens('foo "bar baz"'), ['foo', 'bar baz'], 'Quoted token containing space')
```

<a id="sym-2114734"></a>

## test_get_value_for_switch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 82 · function

```
test_get_value_for_switch(self)
```

AST · строки 82–94

```
83 Записывает в extractor значение self._extractor( '"argv0"' ' -foo=bar' R' -baz="forty \"two\""')
88 Вызывает self.assertEqual( extractor.get_value_for_switch('foo'), 'bar')
92 Вызывает self.assertEqual( extractor.get_value_for_switch('baz'), 'forty "two"')
```

<a id="sym-2114735"></a>

## test_multiuser_windows

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 97 · function

```
test_multiuser_windows(self)
```

AST · строки 97–100

```
98 В контексте — with self.subTest("Multi-user (sys.platform == 'win32')")
99   Вызывает self.assertTrue(self._mu_path.startswith('C:\\'))
100   Вызывает self._test_multiuser()
```

<a id="sym-2114736"></a>

## test_multiuser_linux

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_command_line_extractor.py, строка 103 · function

```
test_multiuser_linux(self)
```

AST · строки 103–106

```
104 В контексте — with self.subTest("Multi-user (sys.platform == 'linux')")
105   Вызывает self.assertTrue(self._mu_path.startswith('/home/'))
106   Вызывает self._test_multiuser()
```

<a id="sym-2114737"></a>

## setUp

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 16 · function

```
setUp(self)
```

AST · строки 16–17

```
17 Записывает в self.parser значение ugs_utils.IniParser()
```

<a id="sym-2114738"></a>

## add_ini_sources

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 19 · function

```
add_ini_sources(self, sources: dict[str, str])
```

AST · строки 19–22

```
21 Цикл — for source_name, source_contents in sources.items()
22   Вызывает self.parser.read_string(source_contents, source_name)
```

<a id="sym-2114739"></a>

## test_basic

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 24 · function

```
test_basic(self)
```

AST · строки 24–44

```
25 Вызывает self.add_ini_sources({ 'Basic.ini': '[Section]\n' 'Key=Value\n', })
31 Вызывает self.assertEqual( self.parser.try_get('Section', 'Key'), ['Value'] )
36 Вызывает self.assertEqual( self.parser.try_get('Section', 'NonexistentKey'), None )
41 Вызывает self.assertEqual( self.parser.try_get('NonexistentSection', 'Key'), None )
```

<a id="sym-2114740"></a>

## test_append

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 46 · function

```
test_append(self)
```

AST · строки 46–68

```
47 Вызывает self.add_ini_sources({ 'AppendOne.ini': '[Section]\n' '+SingleSourceKey=ValueA\n' '+SingleSourceKey=ValueB\n' 'TwoSourceKey=ValueOne', 'AppendTwo.ini': '[Section]\n' '+TwoSourceKey=ValueTwo', })
58 Вызывает self.assertEqual( self.parser.try_get('Section', 'SingleSourceKey'), ['ValueA', 'ValueB'], 'Appending a value within the same file' )
64 Вызывает self.assertEqual( self.parser.try_get('Section', 'TwoSourceKey'), ['ValueOne', 'ValueTwo'], 'Appending a value from a subsequent file' )
```

<a id="sym-2114741"></a>

## test_overwrite

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 70 · function

```
test_overwrite(self)
```

AST · строки 70–84

```
71 Вызывает self.add_ini_sources({ 'Original.ini': '[Section]\n' 'Key=OriginalValue\n', 'Overwrite.ini': '[Section]\n' 'Key=OverwrittenValue\n', })
80 Вызывает self.assertEqual( self.parser.try_get('Section', 'Key'), ['OverwrittenValue'], 'Overwrite.ini value should replace Original.ini value' )
```

<a id="sym-2114742"></a>

## setUpClass

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 89 · function

```
setUpClass(cls)
```

AST · строки 89–91

```
90 Если not ugs_utils.SyncFilters.supported()
91   Выбрасывает исключение — raise RuntimeError('SyncFilters not available')
```

<a id="sym-2114743"></a>

## setUp

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 93 · function

```
setUp(self)
```

AST · строки 93–94

```
94 Записывает в self.sync_filters значение ugs_utils.SyncFilters()
```

<a id="sym-2114744"></a>

## add_new_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 96 · function

```
uuid.UUID add_new_category(self, name: str, paths: list[str])
```

AST · строки 96–99

```
97 Записывает в id значение uuid.uuid4()
98 Вызывает self.sync_filters.create_category(id, name, paths)
99 Возвращает id
```

<a id="sym-2114745"></a>

## test_exclusions

Plugins/VirtualProduction/Switchboard/Source/Switchboard/tests/test_ugs_utils.py, строка 101 · function

```
test_exclusions(self)
```

AST · строки 101–123

```
102 Записывает в DEPOT значение [ '/GenerateProjectFiles.bat', '/Engine/Content/Maps/Entry.umap', '/Engine/Source/UnrealEditor.Target.cs', ]
108 Цикл — for path in DEPOT
109   Вызывает self.assertTrue(self.sync_filters.includes_path(path))
111 Записывает в content_id значение self.add_new_category('Content', ['*.uasset', '*.umap'])
112 Вызывает self.sync_filters.exclude_category(content_id)
114 Вызывает self.assertEqual(list(map(self.sync_filters.includes_path, DEPOT)), [True, False, True], 'Should exclude only the umap file')
118 Записывает в source_id значение self.add_new_category('Source', ['/Engine/Source/...'])
119 Вызывает self.sync_filters.exclude_category(source_id)
121 Вызывает self.assertEqual(list(map(self.sync_filters.includes_path, DEPOT)), [True, False, False], 'Should now exclude the umap and source files')
```

<a id="sym-2114746"></a>

## __init__

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 13 · function

```
__init__(self)
```

AST · строки 13–15

```
14 Записывает в self.schedule значение deque()
15 Записывает в self._delegate_handle значение unreal.register_slate_post_tick_callback(self._callback)
```

<a id="sym-2114747"></a>

## _callback

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 17 · function

```
_callback(self, _)
```

AST · строки 17–49

```
20 Если not self._lock.acquire(False)
21   Завершает вызов без значения
23 Если self._current is None
24   Если self.schedule
25     Записывает в self._current значение self.schedule.popleft()
27   Иначе
28     Вызывает print ('Done jobs')
29     Вызывает unreal.unregister_slate_post_tick_callback(self._delegate_handle)
30     Вызывает self._lock.release()
31     Завершает вызов без значения
33 Защищённый блок — try
34   Записывает в task значение next(self._current)
36   Если task is not None and isinstance(task, Iterable)
38     Вызывает self.schedule.appendleft(self._current)
39     Записывает в self._current значение task
41   Обработчик исключения — except StopIteration
42     Записывает в self._current значение None
44   Обработчик исключения — except
45     Записывает в self._current значение None
46     Выбрасывает исключение — raise
48 finally
49   Вызывает self._lock.release()
```

<a id="sym-2114748"></a>

## __init__

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 54 · function

```
__init__( self )
```

AST · строки 54–57

```
55 Записывает в self.camera_binding значение None
56 Записывает в self.camera_subsection значение None
57 Вызывает self._find_camera_binding()
```

<a id="sym-2114749"></a>

## run

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 59 · function

```
run( self, filter_width=20)
```

AST · строки 59–62

```
60 Записывает в py_tick значение PyTick()
61 Вызывает py_tick.schedule.append( self._prep() )
62 Вызывает py_tick.schedule.append( self._run(filter_width) )
```

<a id="sym-2114750"></a>

## reset

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 64 · function

```
reset( self )
```

AST · строки 64–72

```
66 Записывает в binding значение self._get_camera_component_binding()
69 Вызывает self._check_transform_tracks(binding)
72 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_level_sequence(True)
```

<a id="sym-2114751"></a>

## _prep

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 75 · function

```
_prep( self )
```

AST · строки 75–87

```
76 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_level_sequence(False)
79 Записывает в self.binding значение self._get_camera_component_binding()
82 Записывает в source_track значение self._check_transform_tracks(self.binding)
85 Записывает в self.target_section значение self._duplicate_track(self.binding, source_track)
87 Передаёт управление итератору — yield
```

<a id="sym-2114752"></a>

## _run

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 89 · function

```
_run( self, filter_width )
```

AST · строки 89–92

```
91 Вызывает self._apply_filter(self.binding, self.target_section, filter_width)
92 Передаёт управление итератору — yield
```

<a id="sym-2114753"></a>

## _find_camera_binding

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 94 · function

```
_find_camera_binding( self )
```

AST · строки 94–127

```
95 Записывает в ls значение unreal.LevelSequenceEditorBlueprintLibrary.get_current_level_sequence()
96 Записывает в tracks значение ls.find_tracks_by_type(unreal.MovieSceneCameraCutTrack)
97 Если not tracks
98   Выбрасывает исключение — raise RuntimeError('Camera Cut Track Not Found')
99 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_parent_sequence()
100 Записывает в bid значение tracks[0].get_sections()[0].get_camera_binding_id()
101 Записывает в camera_actor значение unreal.LevelSequenceEditorBlueprintLibrary.get_bound_objects(bid)[0]
104 Цикл — for track in ls.get_tracks()
105   Если isinstance(track, unreal.MovieSceneSubTrack)
106     Записывает в subsection значение track.get_sections()[0]
107     Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_level_sequence(subsection)
108     Записывает в subseq значение subsection.get_sequence()
109     Цикл — for binding in subseq.get_bindings()
110       Записывает в bid значение ls.get_portable_binding_id(subseq, binding)
111       Записывает в bound_objects значение unreal.LevelSequenceEditorBlueprintLibrary.get_bound_objects(bid)
112       Если len(bound_objects) > 0 and bound_objects[0] == camera_actor
113         Записывает в self.camera_binding значение binding
114         Записывает в self.camera_subsection значение subsection
115         Выходит из ближайшего цикла или switch — break
116     Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_parent_sequence()
118 Если self.camera_binding
119   Завершает вызов без значения
122 Цикл — for binding in ls.get_bindings()
123   Записывает в bid значение ls.get_portable_binding_id(ls, binding)
124   Записывает в bound_objects значение unreal.LevelSequenceEditorBlueprintLibrary.get_bound_objects(bid)
125   Если len(bound_objects) > 0 and bound_objects[0] == camera_actor
126     Записывает в self.camera_binding значение binding
127     Завершает вызов без значения
```

<a id="sym-2114754"></a>

## _lock_camera_sequence

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 130 · function

```
_lock_camera_sequence( self, locked )
```

AST · строки 130–135

```
131 Если self.camera_subsection
132   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_level_sequence(self.camera_subsection)
133 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.set_lock_level_sequence( locked )
134 Если self.camera_subsection
135   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_parent_sequence()
```

<a id="sym-2114755"></a>

## _get_camera_component_binding

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 137 · function

```
_get_camera_component_binding( self )
```

AST · строки 137–140

```
138 Цикл — for child in self.camera_binding.get_child_possessables()
139   Если child.get_possessed_object_class().get_name() == 'CineCameraComponent'
140     Возвращает child
```

<a id="sym-2114756"></a>

## _check_transform_tracks

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 142 · function

```
_check_transform_tracks( self, camera_component_binding )
```

AST · строки 142–164

```
143 Записывает в active_tracks значение []
144 Записывает в inactive_tracks значение []
145 Цикл — for track in camera_component_binding.get_tracks()
146   Если isinstance(track, unreal.MovieScene3DTransformTrack)
147     Если track.get_sections()[0].is_active()
148       Вызывает active_tracks.append(track)
149     Иначе
150       Вызывает inactive_tracks.append(track)
155 Если active_tracks and not inactive_tracks
156   Возвращает active_tracks[0]
157 Иначе, если not active_tracks and inactive_tracks
158   Вызывает inactive_tracks[0].get_sections()[0].set_is_active(True)
159   Возвращает inactive_tracks[0]
160 Иначе, если active_tracks and inactive_tracks
161   Цикл — for track in active_tracks
162     Вызывает camera_component_binding.remove_track(track)
163   Вызывает inactive_tracks[0].get_sections()[0].set_is_active(True)
164   Возвращает inactive_tracks[0]
```

<a id="sym-2114757"></a>

## _duplicate_track

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 166 · function

```
_duplicate_track( self, binding, source_track )
```

AST · строки 166–175

```
167 Записывает в ss значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
168 Записывает в copied значение ss.copy_tracks([source_track])
169 Записывает в target_tracks значение ss.paste_tracks(copied, unreal.MovieScenePasteTracksParams(sequence=binding.sequence, bindings=[binding]))
170 Записывает в target_track значение target_tracks[0]
171 Записывает в source_section значение source_track.get_sections()[0]
172 Записывает в target_section значение target_track.get_sections()[0]
173 Вызывает source_section.set_is_active(False)
174 Вызывает target_section.set_is_active(True)
175 Возвращает target_section
```

<a id="sym-2114758"></a>

## _apply_filter

Plugins/VirtualProduction/VirtualCamera/Content/Python/VCamSmooth.py, строка 177 · function

```
_apply_filter( self, binding, target_section, filter_width=5 )
```

AST файла · строки 177–201

```
178 Записывает в ses значение unreal.get_editor_subsystem(unreal.LevelSequenceEditorSubsystem)
179 Записывает в curve_editor значение ses.get_curve_editor()
180 Если not curve_editor.is_curve_editor_open()
180   Вызывает curve_editor.open_curve_editor()
182 Если self.camera_subsection
183   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_level_sequence(self.camera_subsection)
185 Цикл — for channel in target_section.get_all_channels()
186   Записывает в sc значение unreal.SequencerChannelProxy()
187   Записывает в sc.section значение target_section
188   Записывает в sc.channel_name значение channel.channel_name
190   Записывает в numkeys значение channel.get_num_keys()
191   Вызывает curve_editor.show_curve( sc, True )
192   Вызывает curve_editor.select_keys( sc, list(range(numkeys)))
194 Записывает в bake значение unreal.CurveEditorBakeFilter()
195 Вызывает curve_editor.apply_filter(bake)
197 Записывает в gauss значение unreal.CurveEditorGaussianFilter()
198 Записывает в gauss.gaussian_params.kernel_width значение filter_width
199 Вызывает curve_editor.apply_filter(gauss)
201 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.focus_parent_sequence()
```

<a id="sym-2114759"></a>

## MakeIcon

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Resources/Windows/make_ico.py, строка 5 · function

```
MakeIcon(folder, output)
```

AST · строки 5–13

```
6 Записывает в sizes значение [256, 48, 32, 24, 16]
7 Записывает в images значение []
8 Цикл — for size in sizes
9   Вызывает print(f"Loading {folder}/icon_{size}x{size}.png")
10   Записывает в image значение Image.open(f"{folder}/icon_{size}x{size}.png")
11   Вызывает images.append(image)
12 Вызывает print(f"Creating {output}")
13 Вызывает images[0].save(f"{output}", append_images=images)
```

<a id="sym-2114760"></a>

## intercept

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 19 · function

```
intercept(fd)
```

AST · строки 19–27

```
20 Записывает в line значение fd.readline()
21 Если b"HTTP/1.1" not in line
22   Возвращает False
23 Защищённый блок — try
24   Записывает в headers значение http.client.parse_headers(fd)
25   Обработчик исключения — except http.client.HTTPException
26     Возвращает 413
27 Возвращает line, headers
```

<a id="sym-2114761"></a>

## make_preamble

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 29 · function

```
make_preamble(line, headers)
```

AST · строки 29–34

```
30 Записывает в msg значение line
31 Цикл — for k, v in headers.items()
32   Обновляет msg операцией += с (k + ": " + v + "\r\n").encode()
33 Обновляет msg операцией += с b"\r\n"
34 Возвращает msg
```

<a id="sym-2114762"></a>

## proxy_impl

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 36 · function

```
proxy_impl(client, httpd)
```

AST · строки 36–109

```
38 Записывает в req значение intercept(client)
39 Если not req
40   Возвращает False
41 Если isinstance(req, int)
42   Вызывает client.write(f"HTTP/1.1 {req} IasTestServerProxyError\r\n".encode())
43   Вызывает client.write(b"Content-Length: 0\r\n\r\n")
44   Возвращает False
45 Записывает в line, headers значение req
46 Если not (line or headers)
47   Возвращает False
48 Записывает в close значение (headers.get("Connection", "").lower() == "close")
49 Записывает в msg значение make_preamble(line, headers)
50 Вызывает httpd.write(msg)
51 Вызывает httpd.flush()
54 Записывает в method, path, proto значение line.split(b" ")
56 Если b"?" in path
57   Записывает в _, query значение path.split(b"?", 1)
58   Записывает в query значение {k:v for k,v in parse_qsl(query)}
59 Иначе
60   Записывает в query значение {}
63 Записывает в tamper значение float(query.get(b"tamper", 0)) / 100.0
64 Записывает в disconnect значение b"disconnect" in query
65 Записывает в stall значение b"stall" in query
66 Записывает в slowly значение b"slowly" in query
69 Записывает в line, headers значение intercept(httpd)
70 Записывает в close значение close or (headers.get("Connection", "").lower() == "close")
73 Записывает в data значение make_preamble(line, headers)
74 Если method != b"HEAD"
75   Записывает в content_len значение int(headers.get("Content-Length", "0"))
76   Обновляет data операцией += с httpd.read(content_len)
77 Записывает в data_size значение len(data)
79 Если stall
80   Записывает в data значение data[:-1]
81 Иначе, если disconnect
82   Записывает в trunc значение int(data_size * random.random())
83   Записывает в data значение data[:trunc]
85 Если tamper > 0
86   Записывает в data значение bytearray(data)
87   Цикл — for i in range(data_size)
88     Записывает в c значение data[i] if random.random() > tamper else (int(random.random() * 0x4567) & 0xff)
89     Записывает в data[i] значение c
92 Записывает в send_time значение (0.75 + (random.random() * 0.75)) if slowly else 0
93 Цикл с условием — while data
94   Записывает в percent значение 0.02 + (random.random() * 0.08)
95   Записывает в send_size значение max(int(data_size * percent), 1)
96   Записывает в piece значение data[:send_size]
97   Записывает в data значение data[send_size:]
99   Вызывает client.write(piece)
100   Вызывает client.flush()
102   Если send_time
103     Вызывает time.sleep(send_time * percent)
106 Если stall
107   Вызывает time.sleep(2)
109 Возвращает not (close or disconnect or stall)
```

<a id="sym-2114763"></a>

## proxy_client

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 111 · function

```
proxy_client(client, httpd_port)
```

AST · строки 111–121

```
112 Записывает в client_fd значение client.makefile("rwb")
113 В контексте — with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as httpd
114   Вызывает httpd.connect(("127.0.0.1", httpd_port))
115   Записывает в httpd_fd значение httpd.makefile("rwb")
116   Защищённый блок — try
117     Цикл с условием — while proxy_impl(client_fd, httpd_fd)
118       Операция — pass
119     Обработчик исключения — except ConnectionError
120       Операция — pass
121 Вызывает client.close()
```

<a id="sym-2114764"></a>

## proxy_loop

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 123 · function

```
proxy_loop(httpd_port)
```

AST · строки 123–132

```
124 Записывает в port значение 9493
125 Вызывает print(f"clear-text proxy: {port}")
126 В контексте — with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock
127   Вызывает sock.bind(("", port))
128   Вызывает sock.listen(16)
129   Вызывает sock.setblocking(True)
130   Цикл с условием — while True
131     Записывает в client, address значение sock.accept()
132     Вызывает threading.Thread(target=proxy_client, args=(client, httpd_port), daemon=True).start()
```

<a id="sym-2114765"></a>

## tls_proxy_loop

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 138 · function

```
tls_proxy_loop(httpd_port, root_cert, *server_pems)
```

AST · строки 138–171

```
139 Записывает в port значение 4939
140 Вызывает print(f"tls proxy: {port}")
142 Записывает в temp_dir_obj значение tempfile.TemporaryDirectory(prefix="iastestserver_")
143 Записывает в temp_dir значение Path(temp_dir_obj.name)
145 Записывает в cert_path значение temp_dir / "server_kc"
146 В контексте — with cert_path.open("wb") as out
147   Цикл — for pem in server_pems
148     Вызывает out.write(pem)
151 Записывает в ca_path значение temp_dir / "server_ca"
152 В контексте — with ca_path.open("wb") as out
153   Вызывает out.write(root_cert)
155 Операция — import ssl
156 Записывает в ssl_ctx значение ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
158 Вызывает ssl_ctx.load_cert_chain(cert_path)
160 В контексте — with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock
161   Вызывает sock.bind(("", port))
162   Вызывает sock.listen(16)
163   Вызывает sock.setblocking(True)
164   Цикл с условием — while True
165     Защищённый блок — try
166       Записывает в client, address значение sock.accept()
167       Записывает в client значение ssl_ctx.wrap_socket(client, server_side=True)
168       Обработчик исключения — except (ssl.SSLError, Exception) as e
169         Вызывает print("ERR:", str(e))
170         Переходит к следующей итерации — continue
171     Вызывает threading.Thread(target=proxy_client, args=(client, httpd_port), daemon=True).start()
```

<a id="sym-2114766"></a>

## _make_payload

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 179 · function

```
_make_payload(size)
```

AST · строки 179–191

```
180 Записывает в size значение int(size)
181 Если size <= 0
182   Записывает в size значение int(random.random() * (8 << 10)) + 16
183 Записывает в size значение min(size, len(payload_data))
185 Записывает в ret значение payload_data[-size:]
187 Записывает в ret_hash значение 0x493
188 Цикл — for c in ret
189   Записывает в ret_hash значение ((ret_hash + c) * 0x493) & 0xFFffFFff
191 Возвращает ret, ret_hash
```

<a id="sym-2114767"></a>

## http_seed

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 193 · function

```
http_seed(handler, value=0)
```

AST · строки 193–197

```
194 Вызывает handler.send_response(200)
195 Вызывает handler.send_header("Content-Length", 0)
196 Вызывает handler.end_headers()
197 Вызывает random.seed(value)
```

<a id="sym-2114768"></a>

## http_data

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 199 · function

```
http_data(handler, payload_size=0)
```

AST · строки 199–219

```
200 Записывает в payload, payload_hash значение _make_payload(payload_size)
202 Вызывает handler.send_response(200)
204 Записывает в mega_size значение int(random.random() * (4 << 10))
205 Цикл — for i in range(1024)
206   Записывает в key значение "X-MegaHeader-%04d" % i
207   Записывает в value значение payload_data[:int(random.random() * 64)]
208   Записывает в value значение base64.b64encode(value)
209   Вызывает handler.send_header(key, value.decode())
210   Обновляет mega_size операцией -= с len(key) + len(value) + 4
211   Если mega_size <= 0
212     Выходит из ближайшего цикла или switch — break
214 Вызывает handler.send_header("X-TestServer-Hash", payload_hash)
215 Вызывает handler.send_header("Content-Length", len(payload))
216 Вызывает handler.send_header("Content-Type", "application/octet-stream")
217 Вызывает handler.end_headers()
218 Вызывает handler.wfile.write(payload)
219 Вызывает handler.wfile.flush()
```

<a id="sym-2114769"></a>

## http_chunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 221 · function

```
http_chunked(handler, payload_size=0, *options)
```

AST · строки 221–263

```
222 Записывает в ext_payload значение b""
223 Если "ext" in options
224   Записывает в n значение int(random.random() * 32)
225   Записывает в ext_payload значение "".join(random.choices("Trigrams; Diner", k=n))
226   Записывает в ext_payload значение b";" + ext_payload.encode()
228 Записывает в trailer_payload значение b"X-TestServer-Trailer" if "trailer" in options else b""
230 Записывает в get_crlf значение lambda: b"\r\n"
231 Если "tamper" in options
232   Записывает в get_crlf значение lambda: "".join(random.choices("XX\r\r\n", k=2)).encode()
234 Записывает в payload, payload_hash значение _make_payload(payload_size)
236 Вызывает handler.send_response(200)
237 Вызывает handler.send_header("Transfer-Encoding", "chunked")
238 Вызывает handler.send_header("X-TestServer-Hash", payload_hash)
239 Вызывает handler.send_header("X-TestServer-Size", len(payload))
240 Вызывает handler.send_header("Content-Type", "application/octet-stream")
241 Если trailer_payload
242   Вызывает handler.send_header("Trailer:", trailer_payload)
243 Вызывает handler.end_headers()
245 Записывает в max_chunk_size значение int(random.random() * 1024) + 1
246 Цикл с условием — while True
247   Записывает в chunk_size значение int(random.random() * max_chunk_size) + 1
248   Записывает в piece значение payload[:chunk_size]
250   Записывает в header значение b"%x" % len(piece)
251   Если piece and piece[0] & 0b0100
252     Записывает в header значение header.upper()
253   Обновляет header операцией += с ext_payload + get_crlf()
255   Вызывает handler.wfile.write(header)
256   Вызывает handler.wfile.write(piece)
257   Если trailer_payload and not piece
258     Вызывает handler.wfile.write(trailer_payload + b": true\r\n")
259   Вызывает handler.wfile.write(get_crlf())
261   Если not piece
262     Выходит из ближайшего цикла или switch — break
263   Записывает в payload значение payload[chunk_size:]
```

<a id="sym-2114770"></a>

## http_chunked::get_crlf

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 230 · function

```
http_chunked::get_crlf()
```

Лямбда Python · строки 230–230

```
230 При вызове возвращает результат выражения b'\r\n'
```

<a id="sym-2114771"></a>

## http_chunked::get_crlf

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 232 · function

```
http_chunked::get_crlf()
```

Лямбда Python · строки 232–232

```
232 При вызове возвращает результат выражения ''.join(random.choices('XX\r\r\n', k=2)).encode()
```

<a id="sym-2114772"></a>

## http_redirect

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 265 · function

```
http_redirect(handler, style="abs", code=302, *dest)
```

AST · строки 265–277

```
266 Записывает в loc значение "/" + "/".join(dest)
267 Если style.startswith("abs")
268   Записывает в proto значение "https://" if style == "abs_s" else "http://"
269   Записывает в port значение 4939 if style == "abs_s" else 9493
270   Записывает в host значение handler.headers.get("Host")
271   Если host.startswith("localhost")
272     Записывает в host значение "127.0.49.3"
273   Записывает в loc значение f"{proto}{host}:{port}{loc}"
274 Вызывает handler.send_response(int(code))
275 Вызывает handler.send_header("Content-Length", "0")
276 Вызывает handler.send_header("Location", loc)
277 Вызывает handler.end_headers()
```

<a id="sym-2114773"></a>

## _preroll

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 282 · function

```
_preroll(self)
```

AST · строки 282–292

```
283 Записывает в self.protocol_version значение "HTTP/1.1"
285 Записывает в conn_value значение self.headers.get("Connection", "").lower()
286 Записывает в self.close_connection значение (conn_value == "close")
288 Записывает в parts значение [x for x in self.path.split("/") if x]
289 Если len(parts) >= 1
290   Возвращает parts
292 Вызывает self.send_error(404)
```

<a id="sym-2114774"></a>

## parse_request

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 294 · function

```
parse_request(self)
```

AST · строки 294–300

```
295 Записывает в ret значение super().parse_request()
297 Если self.corpus_thunk
298   Вызывает self.corpus_thunk(self.path, self.wfile)
300 Возвращает ret
```

<a id="sym-2114775"></a>

## do_HEAD

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 302 · function

```
do_HEAD(self)
```

AST · строки 302–310

```
303 Записывает в parts значение self._preroll()
304 Если not parts
305   Завершает вызов без значения
307 Вызывает self.send_response(200)
308 Если random.random() < 0.75
309   Вызывает self.send_header("Content-Length", 0)
310 Вызывает self.end_headers()
```

<a id="sym-2114776"></a>

## end_headers

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 312 · function

```
end_headers(self)
```

AST · строки 312–315

```
313 Если self.close_connection
314   Вызывает self.send_header("Connection", "close")
315 Вызывает super().end_headers()
```

<a id="sym-2114777"></a>

## do_GET

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 317 · function

```
do_GET(self)
```

AST · строки 317–360

```
318 Записывает в parts значение self._preroll()
319 Если not parts
320   Возвращает self.send_error(404)
322 Если query := parts[-1].split("?")
323   Записывает в parts[-1] значение query[0]
325 Если parts[0] == "port"
326   Записывает в payload значение str(self.server.server_address[1]).encode()
327   Вызывает self.send_response(200)
328   Вызывает self.send_header("Content-Length", len(payload))
329   Вызывает self.end_headers()
330   Вызывает self.wfile.write(payload)
331   Завершает вызов без значения
333 Если parts[0] == "ca"
334   Записывает в ca_pem значение self.server.ca_pem
335   Вызывает self.send_response(200)
336   Вызывает self.send_header("Content-Length", len(ca_pem))
337   Вызывает self.end_headers()
338   Вызывает self.wfile.write(ca_pem)
339   Завершает вызов без значения
341 Если parts[0] == "hello"
342   Вызывает self.send_response(200)
343   Вызывает self.send_header("Content-Length", 5)
344   Вызывает self.end_headers()
345   Вызывает self.wfile.write(b"hello")
346   Завершает вызов без значения
348 Если parts[0] == "redirect"
349   Возвращает http_redirect(self, *parts[1:])
351 Если parts[0] == "data"
352   Возвращает http_data(self, *parts[1:])
354 Если parts[0] == "chunked"
355   Возвращает http_chunked(self, *parts[1:])
357 Если parts[0] == "seed"
358   Возвращает http_seed(self, *parts[1:])
360 Возвращает self.send_error(404, f"not found '{self.path}'")
```

<a id="sym-2114778"></a>

## plain_httpd_loop

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 362 · function

```
plain_httpd_loop(port, root_pem, corpus_thunk)
```

AST · строки 362–369

```
363 Записывает в Handler.corpus_thunk значение corpus_thunk
365 Вызывает print(f"httpd: {port}")
366 Вызывает print("corpus: ", corpus_thunk.__name__ if corpus_thunk else "")
367 Записывает в server значение http.server.ThreadingHTTPServer(("", port), Handler)
368 Записывает в server.ca_pem значение root_pem
369 Вызывает server.serve_forever()
```

<a id="sym-2114779"></a>

## gen_test_certs

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 375 · function

```
gen_test_certs(openssl_bin)
```

AST · строки 375–434

```
376 Записывает в temp_dir_obj значение tempfile.TemporaryDirectory(prefix="iastestserver_")
377 Записывает в temp_dir значение Path(temp_dir_obj.name)
379 Записывает в empty_cnf значение temp_dir / "empty.cnf"
380 В контексте — with empty_cnf.open("wb") as out
381   Вызывает out.write(b"[req]\n")
382   Вызывает out.write(b"distinguished_name=ridgers\n")
383   Вызывает out.write(b"[ridgers]\n")
385 Записывает в root_key_path значение temp_dir / "root_k"
386 В контексте — with root_key_path.open("wb") as out
387   Вызывает sp.run((openssl_bin, "genrsa", "2048"), stdout=out)
389 Записывает в root_path значение temp_dir / "root_c"
390 В контексте — with root_path.open("wb") as out
391   Вызывает sp.run((openssl_bin, "req", "-new", "-x509", "-nodes", "-sha256", "-key", str(root_key_path), "-subj", "/C=SE/ST=SE/L=Stockholm/O=IasRoot/CN=localhost", "-days", "10", "-config", str(empty_cnf)), stdout=out )
402 Записывает в key_path значение temp_dir / "server_k"
403 В контексте — with key_path.open("wb") as out
404   Вызывает sp.run((openssl_bin, "genrsa", "2048"), stdout=out)
406 Записывает в req_path значение temp_dir / "server_r"
407 В контексте — with req_path.open("wb") as out
408   Вызывает sp.run((openssl_bin, "req", "-new", "-nodes", "-sha256", "-key", str(key_path), "-subj", "/C=SE/ST=SE/L=Stockholm/O=Ias/CN=localhost", "-config", str(empty_cnf)), stdout=out )
418 Записывает в cert_path значение temp_dir / "server_c"
419 В контексте — with cert_path.open("wb") as out
420   Вызывает sp.run((openssl_bin, "x509", "-req", "-sha256", "-in", str(req_path), "-days", "10", "-set_serial", "493", "-CA", str(root_path), "-CAkey", str(root_key_path)), stdout=out )
431 В контексте — with root_path.open("rb") as inp
431   Записывает в r значение inp.read()
432 В контексте — with cert_path.open("rb") as inp
432   Записывает в s значение inp.read()
433 В контексте — with key_path.open("rb") as inp
433   Записывает в k значение inp.read()
434 Возвращает r, s, k
```

<a id="sym-2114780"></a>

## setup_corpus

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 440 · function

```
setup_corpus(args)
```

AST · строки 440–473

```
441 Если not (corpus_dir := args.corpusdir[0])
442   Завершает вызов без значения
444 Вызывает corpus_dir.mkdir(parents=True, exist_ok=True)
445 Цикл — for item in corpus_dir.glob("*.iax")
446   Вызывает item.unlink()
448 Вложенное определение — def corpus_collector(self, path, writer):
473 Возвращает corpus_collector
```

<a id="sym-2114781"></a>

## setup_corpus::corpus_collector

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 448 · function

```
setup_corpus::corpus_collector(self, path, writer)
```

AST · строки 448–471

```
449 Если random.random() > args.corpuschance[0]
450   Завершает вызов без значения
452 Записывает в path значение path[1:]
453 Записывает в path значение path.replace("/", "-")
454 Записывает в path значение path.replace("?", "-")
455 Записывает в path значение path.replace(":", "-")
457 Записывает в name значение "test_%08x_%s.iax" % (random.randrange(0, 0x7fffffff), path)
458 Записывает в out значение (corpus_dir / name).open("wb")
460 Если not (orig_writer := getattr(writer, "orig_writer", None))
461   Записывает в writer.orig_writer значение orig_writer = writer.write
463 Вложенное определение — def write(data):
467 Вложенное определение — def close():
470 Записывает в writer.write значение write
471 Записывает в writer.close значение close
```

<a id="sym-2114782"></a>

## setup_corpus.corpus_collector::write

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 463 · function

```
setup_corpus.corpus_collector::write(data)
```

AST · строки 463–465

```
464 Вызывает out.write(data)
465 Возвращает orig_writer(data)
```

<a id="sym-2114783"></a>

## setup_corpus.corpus_collector::close

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 467 · function

```
setup_corpus.corpus_collector::close()
```

AST · строки 467–468

```
468 Вызывает out.close()
```

<a id="sym-2114784"></a>

## main

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 475 · function

```
main(args)
```

AST · строки 475–510

```
476 Цикл — for item in Path(__file__).parents
477   Если (item / "GenerateProjectFiles.bat").is_file()
478     Вызывает os.chdir(item)
479     Записывает в with_tls значение True
480     Выходит из ближайшего цикла или switch — break
481 else
482   Записывает в with_tls значение False
484 Если with_tls
485   Вызывает print("\n## generating certificates")
486   Записывает в openssl_bin значение args.opensslbin[0] or os.getenv("OPENSSL_BIN", "openssl")
487   Если (x := Path(".") / "Engine/Binaries/DotNET/IOS/openssl.exe").is_file()
488     Записывает в openssl_bin значение str(x)
489   Записывает в root_cert, server_cert, server_key значение gen_test_certs(openssl_bin)
490 Иначе
491   Записывает в root_cert значение None
493 Записывает в httpd_port значение args.port[0] or int(os.getenv("IasTestServerPort", 0))
494 Записывает в httpd_port значение httpd_port or (int(random.random() * 0x8000) + 0x4000)
496 Вложенное определение — def start_svc(target, *args):
499 Записывает в corpus_thunk значение setup_corpus(args)
501 Вызывает print("\n## starting servers")
502 Вызывает start_svc(proxy_loop, httpd_port)
503 Вызывает start_svc(plain_httpd_loop, httpd_port, root_cert, corpus_thunk)
504 Если with_tls
505   Вызывает start_svc(tls_proxy_loop, httpd_port, root_cert, server_key, server_cert)
507 Вызывает time.sleep(0.25)
508 Вызывает print("\n## ready")
509 Цикл с условием — while True
510   Вызывает time.sleep(3600)
```

<a id="sym-2114785"></a>

## main::start_svc

Source/Runtime/Experimental/IoStore/HttpClient/Private/TestServer.py, строка 496 · function

```
main::start_svc(target, *args)
```

AST · строки 496–497

```
497 Вызывает threading.Thread(target=target, args=args, daemon=True).start()
```

<a id="sym-2114786"></a>

## GenerateTable

Source/Runtime/Solaris/uLangCore/Private/GenerateUnicodeLookup.py, строка 13 · function

```
GenerateTable(Categories, ExtraCodePoints, Range, Format, MaxPerLine)
```

AST · строки 13–25

```
14 Вызывает print("    ", end="")
15 Записывает в CurPerLine значение 0
16 Записывает в WasMatch значение False
17 Цикл — for CodePoint in Range
18   Записывает в IsMatch значение (unicodedata.category(chr(CodePoint)) in Categories) or (CodePoint in ExtraCodePoints)
19   Если IsMatch != WasMatch
20     Вызывает print(Format % CodePoint, end="")
21     Записывает в WasMatch значение IsMatch
22     Обновляет CurPerLine операцией += с 1
23     Если CurPerLine == MaxPerLine
24       Вызывает print("\n    ", end="")
25       Записывает в CurPerLine значение 0
```

<a id="sym-2114787"></a>

## _spam_header

Source/Runtime/TraceLog/create_standalone.py, строка 10 · function

```
_spam_header(*args, **kwargs)
```

AST · строки 10–11

```
11 Вызывает _spam("\x1b[96m##", *args, "\x1b[0m", **kwargs)
```

<a id="sym-2114788"></a>

## _spam

Source/Runtime/TraceLog/create_standalone.py, строка 13 · function

```
_spam(*args, **kwargs)
```

AST · строки 13–14

```
14 Вызывает print(*args, **kwargs)
```

<a id="sym-2114789"></a>

## __init__

Source/Runtime/TraceLog/create_standalone.py, строка 18 · function

```
__init__(self, path)
```

AST · строки 18–23

```
19 Записывает в self.path значение path
20 Записывает в self.is_include значение (path.suffix == ".h")
21 Записывает в self.lines значение []
22 Записывает в self.deps значение []
23 Записывает в self.ext_deps значение []
```

<a id="sym-2114790"></a>

## __eq__

Source/Runtime/TraceLog/create_standalone.py, строка 25 · function

```
__eq__(self, rhs)
```

AST · строки 25–26

```
26 Возвращает rhs.samefile(self.path)
```

<a id="sym-2114791"></a>

## __hash__

Source/Runtime/TraceLog/create_standalone.py, строка 28 · function

```
__hash__(self)
```

AST · строки 28–29

```
29 Возвращает hash(self.path)
```

<a id="sym-2114792"></a>

## _parse_include

Source/Runtime/TraceLog/create_standalone.py, строка 32 · function

```
_parse_include(line)
```

AST · строки 32–34

```
33 Записывает в m значение re.match(r'\s*#\s*include\s+\"([^"]+)\"', line)
34 Возвращает None if not m else Path(m.group(1))
```

<a id="sym-2114793"></a>

## _exclude_line

Source/Runtime/TraceLog/create_standalone.py, строка 36 · function

```
_exclude_line(line)
```

AST · строки 36–41

```
37 Записывает в line значение line.strip()
39 Если "#pragma once" in line
39   Возвращает True
40 Если line.startswith("//")
40   Возвращает True
41 Если not line
41   Возвращает True
```

<a id="sym-2114794"></a>

## _collect_source

Source/Runtime/TraceLog/create_standalone.py, строка 44 · function

```
_collect_source(src_dir, predicate=None)
```

AST · строки 44–54

```
45 Записывает в files значение [x for x in src_dir.glob("Public/**/*")]
46 Обновляет files операцией += с [x for x in src_dir.glob("Private/**/*")]
47 Записывает в files значение [x for x in files if x.suffix in (".h", ".cpp", ".inl")]
48 Вызывает _spam("Found %d files" % len(files))
50 Если predicate
51   Записывает в files значение [x for x in files if predicate(x)]
52   Вызывает _spam("Filtered down to %d files" % len(files))
54 Возвращает [_SourceFile(x) for x in files]
```

<a id="sym-2114795"></a>

## _finalize_source

Source/Runtime/TraceLog/create_standalone.py, строка 57 · function

```
_finalize_source(source_files, include_dirs)
```

AST · строки 57–109

```
59 Вызывает _spam("Loading code")
60 Цикл — for source_file in source_files
61   Записывает в file значение source_file.path
62   Цикл — for line in file.open("rt", encoding="utf-8-sig")
63     Записывает в include значение _parse_include(line)
64     Если not include
65       Если not _exclude_line(line)
66         Вызывает source_file.lines.append(line)
67       Переходит к следующей итерации — continue
69     Цикл — for include_dir in (file.parent, *include_dirs)
70       Записывает в candidate значение include_dir / include
71       Если candidate.is_file()
72         Вызывает source_file.deps.append(candidate)
73         Выходит из ближайшего цикла или switch — break
74     else
75       Вызывает source_file.ext_deps.append(include)
78 Вызывает _spam("Resolving include dependencies")
79 Цикл — for source_file in source_files
80   Записывает в new_deps значение []
81   Цикл — for dep in source_file.deps
82     Защищённый блок — try
82       Записывает в index значение source_files.index(dep)
83       Обработчик исключения — except ValueError
83         Операция — pass
84     Записывает в dep значение source_files[index]
85     Вызывает new_deps.append(dep)
86   Записывает в source_file.deps значение new_deps
89 Вызывает _spam("Sorting")
90 Записывает в visited значение set()
91 Записывает в topo_sorted значение []
92 Вложенное определение — def visit(source_file):
102 Цикл — for x in source_files
103   Вызывает visit(x)
106 Записывает в ext_key значение lambda x: 1 if x.path.suffix == ".cpp" else 0
107 Записывает в source_files значение sorted(topo_sorted, key=ext_key)
109 Возвращает source_files
```

<a id="sym-2114796"></a>

## _finalize_source::visit

Source/Runtime/TraceLog/create_standalone.py, строка 92 · function

```
_finalize_source::visit(source_file)
```

AST · строки 92–100

```
93 Если source_file in visited
94   Завершает вызов без значения
96 Цикл — for x in source_file.deps
97   Вызывает visit(x)
99 Вызывает topo_sorted.append(source_file)
100 Вызывает visited.add(source_file)
```

<a id="sym-2114797"></a>

## _finalize_source::ext_key

Source/Runtime/TraceLog/create_standalone.py, строка 106 · function

```
_finalize_source::ext_key(x)
```

Лямбда Python · строки 106–106

```
106 При вызове возвращает результат выражения 1 if x.path.suffix == '.cpp' else 0
```

<a id="sym-2114798"></a>

## _main_trace

Source/Runtime/TraceLog/create_standalone.py, строка 112 · function

```
_main_trace(src_dir, dest_dir, thin, analysis)
```

AST · строки 112–183

```
113 Записывает в dest_dir значение dest_dir.resolve()
114 Записывает в src_dir значение Path(__file__).parent
116 Вызывает _spam("Source dir:", src_dir)
117 Вызывает _spam("Dest dir:", dest_dir)
120 Вложенное определение — def predicate(path):
123 Записывает в source_files значение _collect_source(src_dir, predicate)
125 Записывает в analysis_dir значение None
126 Если analysis
127   Записывает в analysis_dir значение Path(__file__).parent
128   Записывает в analysis_dir значение analysis_dir.parent.parent / "Developer/TraceAnalysis"
129   Вызывает _spam("Analysis dir:", analysis_dir)
131   Вложенное определение — def predicate(path):
147   Обновляет source_files операцией += с _collect_source(analysis_dir, predicate)
149 Вызывает _spam_header("Topological sort")
150 Записывает в include_dirs значение (src_dir / "Public",)
151 Если analysis_dir
152   Записывает в include_dirs значение (*include_dirs, analysis_dir / "Public")
153 Записывает в source_files значение _finalize_source(source_files, include_dirs)
156 Записывает в prologue значение _SourceFile(src_dir / "standalone_prologue.h.src")
157 Вызывает source_files.insert(0, prologue)
158 Записывает в prologue.lines значение [x for x in prologue.path.open("rt") if x]
160 Записывает в epilogue значение _SourceFile(src_dir / "standalone_epilogue.h.src")
161 Вызывает source_files.append(epilogue)
162 Записывает в epilogue.lines значение [x for x in epilogue.path.open("rt") if x]
165 Вызывает _spam_header("Output")
166 Вызывает _spam(dest_dir / "trace.h")
167 В контексте — with (dest_dir / "trace.h").open("wt") as out
168   Вызывает print("// Copyright Epic Games, Inc. All Rights Reserved.", file=out)
169   Вызывает print("#pragma once", file=out)
171   Если analysis_dir
172     Вызывает print("#define TRACE_HAS_ANALYSIS", file=out)
174   Вложенное определение — class State(object): pass
175   Записывает в state значение State()
176   Записывает в state.out значение out
177   Записывает в state.dest_dir значение dest_dir
178   Записывает в state.src_dir значение src_dir
179   Записывает в state.analysis_dir значение analysis_dir
180   Записывает в state.source_files значение source_files
181   Возвращает _thin(state) if thin else _fat(state)
183 Вызывает _spam("...done!")
```

<a id="sym-2114799"></a>

## _main_trace::predicate

Source/Runtime/TraceLog/create_standalone.py, строка 120 · function

```
_main_trace::predicate(path)
```

AST · строки 120–122

```
121 Если path.stem.startswith("lz4")
121   Возвращает False
122 Возвращает True
```

<a id="sym-2114800"></a>

## _main_trace::predicate

Source/Runtime/TraceLog/create_standalone.py, строка 131 · function

```
_main_trace::predicate(path)
```

AST · строки 131–146

```
132 Если path.parent.name == "Store"
132   Возвращает False
133 Иначе, если path.parent.name == "Asio"
133   Возвращает False
134 Иначе, если path.name.startswith("Store")
134   Возвращает False
135 Иначе, если path.name.startswith("Control")
135   Возвращает False
136 Записывает в excludes значение ( "Analysis.h", "Context.cpp", "DataStream.h", "DataStream.cpp", "EventToCbor.cpp", "Processor.cpp", "Processor.h", "TraceAnalysisModule.cpp", )
146 Возвращает path.name not in excludes
```

<a id="sym-2114801"></a>

## _fat

Source/Runtime/TraceLog/create_standalone.py, строка 186 · function

```
_fat(state)
```

AST · строки 186–201

```
187 Записывает в out значение state.out
188 Записывает в cpp_started значение False
189 Цикл — for source_file in state.source_files
190   Если not cpp_started
191     Если source_file.path.suffix == ".cpp"
192       Вызывает print("#if TRACE_IMPLEMENT", file=out)
193       Записывает в cpp_started значение True
194   Иначе, если source_file.path.suffix != ".cpp"
195     Вызывает print("#endif // TRACE_IMPLEMENT", file=out)
196     Записывает в cpp_started значение False
198   Вызывает print("/* {{{1", source_file.path.name, "*/", file=out)
199   Вызывает print(file=out)
200   Цикл — for line in source_file.lines
201     Вызывает out.write(line)
```

<a id="sym-2114802"></a>

## _thin

Source/Runtime/TraceLog/create_standalone.py, строка 204 · function

```
_thin(state)
```

AST · строки 204–247

```
206 Вложенное определение — def write_include(source_file):
210 Записывает в out значение state.out
211 Вызывает write_include(state.source_files[0])
212 Вызывает print("#if TRACE_IMPLEMENT", file=out)
213 Цикл — for source_file in state.source_files[1:-1]
214   Если source_file.path.suffix == ".cpp"
215     Вызывает write_include(source_file)
216 Вызывает print("#endif // TRACE_IMPLEMENT", file=out)
217 Вызывает write_include(state.source_files[-1])
220 Записывает в ext_deps значение set()
221 Цикл — for source_file in state.source_files
222   Цикл — for dep in source_file.ext_deps
223     Вызывает ext_deps.add(dep)
225 Записывает в stubs_dir значение state.dest_dir / "include"
226 Цикл — for dep in ext_deps
227   Вызывает (stubs_dir / dep).parent.mkdir(parents=True, exist_ok=True)
228   Вызывает (stubs_dir / dep).open("wt").close()
231 Вложенное определение — def symlink_posix(fr, to):
235 Вложенное определение — def symlink_nt(fr, to):
242 Записывает в symlink значение symlink_nt if os.name == "nt" else symlink_posix
244 Вызывает (state.dest_dir / "src").mkdir(parents=True, exist_ok=True)
245 Вызывает symlink("trace", state.src_dir)
246 Если state.analysis_dir
247   Вызывает symlink("analysis", state.analysis_dir)
```

<a id="sym-2114803"></a>

## _thin::write_include

Source/Runtime/TraceLog/create_standalone.py, строка 206 · function

```
_thin::write_include(source_file)
```

AST · строки 206–208

```
207 Записывает в path значение str(source_file.path).replace("\\", "/")
208 Вызывает print(fr'#include "{path}"', file=state.out)
```

<a id="sym-2114804"></a>

## _thin::symlink_posix

Source/Runtime/TraceLog/create_standalone.py, строка 231 · function

```
_thin::symlink_posix(fr, to)
```

AST · строки 231–233

```
232 Записывает в fr значение state.dest_dir / "src" / fr
233 Вызывает fr.symlink_to(to.resolve())
```

<a id="sym-2114805"></a>

## _thin::symlink_nt

Source/Runtime/TraceLog/create_standalone.py, строка 235 · function

```
_thin::symlink_nt(fr, to)
```

AST · строки 235–240

```
236 Записывает в fr значение state.dest_dir / "src" / fr
237 Вызывает subprocess.run( ("cmd.exe", "/c", "mklink", "/j", fr, to.resolve()), stderr=subprocess.DEVNULL )
```

<a id="sym-2114806"></a>

## main

Source/Runtime/TraceLog/create_standalone.py, строка 250 · function

```
main()
```

AST · строки 250–258

```
251 Записывает в desc значение "Amalgamate TraceLog into a standalone single-file library"
252 Записывает в parser значение argparse.ArgumentParser(description=desc)
253 Вызывает parser.add_argument("outdir", help="Directory to write output file(s) to")
254 Вызывает parser.add_argument("--thin", action="store_true", help="#include everything instead of blitting")
255 Вызывает parser.add_argument("--analysis", action="store_true", help="Amalgamate TraceAnalysis too")
256 Записывает в args значение parser.parse_args()
258 Вызывает _main_trace(Path(__file__).parent, Path(args.outdir), args.thin, args.analysis)
```

<a id="sym-2114807"></a>

## configure_and_build

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/ConfigureTestsCommon.py, строка 15 · function

```
configure_and_build(source_path: str, project_path: str, options: List[Tuple[str, str]])
```

AST · строки 15–49

```
16 Записывает в base_configure_cmd значение ['cmake', '-B{}'.format(project_path), '-S{}'.format(source_path), '-DCMAKE_BUILD_TYPE=Debug', '-DCATCH_DEVELOPMENT_BUILD=ON']
21 Цикл — for option, value in options
22   Вызывает base_configure_cmd.append('-D{}={}'.format(option, value))
23 Защищённый блок — try
24   Вызывает subprocess.run(base_configure_cmd, stdout = subprocess.PIPE, stderr = subprocess.STDOUT, check = True)
28   Обработчик исключения — except subprocess.SubprocessError as ex
29     Вызывает print("Could not configure build to '{}' from '{}'".format(project_path, source_path))
30     Вызывает print("Return code: {}".format(ex.returncode))
31     Вызывает print("output: {}".format(ex.output))
32     Выбрасывает исключение — raise
33 Вызывает print('Configuring {} finished'.format(project_path))
35 Записывает в build_cmd значение ['cmake', '--build', '{}'.format(project_path), # For now we assume that we only need Debug config '--config', 'Debug']
39 Защищённый блок — try
40   Вызывает subprocess.run(build_cmd, stdout = subprocess.PIPE, stderr = subprocess.STDOUT, check = True)
44   Обработчик исключения — except subprocess.SubprocessError as ex
45     Вызывает print("Could not build project in '{}'".format(project_path))
46     Вызывает print("Return code: {}".format(ex.returncode))
47     Вызывает print("output: {}".format(ex.output))
48     Выбрасывает исключение — raise
49 Вызывает print('Building {} finished'.format(project_path))
```

<a id="sym-2114808"></a>

## run_and_return_output

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/ConfigureTestsCommon.py, строка 51 · function

```
Tuple[str,str] run_and_return_output(base_path: str, binary_name: str, other_options: List[str])
```

AST · строки 51–75

```
55 Записывает в config_path значение "Debug" if os.name == 'nt' else ""
56 Записывает в full_path значение os.path.join(base_path, config_path, binary_name)
58 Записывает в base_cmd значение [full_path]
59 Вызывает base_cmd.extend(other_options)
61 Защищённый блок — try
62   Записывает в ret значение subprocess.run(base_cmd, stdout = subprocess.PIPE, stderr = subprocess.PIPE, check = True, universal_newlines = True)
67   Обработчик исключения — except subprocess.SubprocessError as ex
68     Вызывает print('Could not run "{}"'.format(base_cmd))
69     Вызывает print('Args: "{}"'.format(other_options))
70     Вызывает print('Return code: {}'.format(ex.returncode))
71     Вызывает print('stdout: {}'.format(ex.stdout))
72     Вызывает print('stderr: {}'.format(ex.stdout))
73     Выбрасывает исключение — raise
75 Возвращает (ret.stdout, ret.stderr)
```

<a id="sym-2114809"></a>

## get_cmake_version

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 22 · function

```
get_cmake_version()
```

AST · строки 22–34

```
23 Записывает в result значение subprocess.run(['cmake', '--version'], capture_output = True, check = True, text = True)
27 Записывает в version_match значение cmake_version_regex.match(result.stdout)
28 Если not version_match
29   Вызывает print('Could not find cmake version in output')
30   Вызывает print(f"output: '{result.stdout}'")
31   Вызывает exit(4)
32 Возвращает (int(version_match.group(1)), int(version_match.group(2)), int(version_match.group(3)))
```

<a id="sym-2114810"></a>

## build_project

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 36 · function

```
build_project(sources_dir, output_base_path, catch2_path)
```

AST · строки 36–64

```
37 Записывает в build_dir значение os.path.join(output_base_path, 'ctest-registration-test')
38 Записывает в config_cmd значение ['cmake', '-B', build_dir, '-S', sources_dir, f'-DCATCH2_PATH={catch2_path}', '-DCMAKE_BUILD_TYPE=Debug']
44 Записывает в build_cmd значение ['cmake', '--build', build_dir, '--config', 'Debug']
48 Защищённый блок — try
49   Вызывает subprocess.run(config_cmd, capture_output = True, check = True, text = True)
53   Вызывает subprocess.run(build_cmd, capture_output = True, check = True, text = True)
57   Обработчик исключения — except subprocess.CalledProcessError as err
58     Вызывает print('Error when building the test project')
59     Вызывает print(f'cmd: {err.cmd}')
60     Вызывает print(f'stderr: {err.stderr}')
61     Вызывает print(f'stdout: {err.stdout}')
62     Вызывает exit(3)
64 Возвращает build_dir
```

<a id="sym-2114811"></a>

## get_test_names

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 68 · function

```
List[TestInfo] get_test_names(build_path: str)
```

AST · строки 68–92

```
72 Записывает в config_path значение "Debug" if os.name == 'nt' else ""
73 Записывает в full_path значение os.path.join(build_path, config_path, 'tests')
76 Записывает в cmd значение [full_path, '--reporter', 'json', '--list-tests']
77 Записывает в result значение subprocess.run(cmd, capture_output = True, check = True, text = True)
82 Записывает в test_listing значение json.loads(result.stdout)
84 Операция — assert test_listing['version'] == 1
86 Записывает в tests значение []
87 Цикл — for test in test_listing['listings']['tests']
88   Записывает в test_name значение test['name']
89   Записывает в tags значение test['tags']
90   Вызывает tests.append(TestInfo(test_name, tags))
92 Возвращает tests
```

<a id="sym-2114812"></a>

## get_ctest_listing

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 94 · function

```
get_ctest_listing(build_path)
```

AST · строки 94–104

```
95 Записывает в old_path значение os.getcwd()
96 Вызывает os.chdir(build_path)
98 Записывает в cmd значение ['ctest', '-C', 'debug', '--show-only=json-v1']
99 Записывает в result значение subprocess.run(cmd, capture_output = True, check = True, text = True)
103 Вызывает os.chdir(old_path)
104 Возвращает result.stdout
```

<a id="sym-2114813"></a>

## extract_tests_from_ctest

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 106 · function

```
List[TestInfo] extract_tests_from_ctest(ctest_output)
```

AST · строки 106–124

```
107 Записывает в ctest_response значение json.loads(ctest_output)
108 Записывает в tests значение ctest_response['tests']
109 Записывает в test_infos значение []
110 Цикл — for test in tests
111   Записывает в test_command значение test['command']
115   Операция — assert len(test_command) == 2
116   Записывает в test_name значение test_command[1]
117   Записывает в labels значение []
118   Цикл — for prop in test['properties']
119     Если prop['name'] == 'LABELS'
120       Записывает в labels значение prop['value']
122   Вызывает test_infos.append(TestInfo(test_name, labels))
124 Возвращает test_infos
```

<a id="sym-2114814"></a>

## check_DL_PATHS

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 126 · function

```
check_DL_PATHS(ctest_output)
```

AST · строки 126–133

```
127 Записывает в ctest_response значение json.loads(ctest_output)
128 Записывает в tests значение ctest_response['tests']
129 Цикл — for test in tests
130   Записывает в properties значение test['properties']
131   Цикл — for property in properties
132     Если property['name'] == 'ENVIRONMENT_MODIFICATION'
133       Операция — assert len(property['value']) == 2, f"The test provides 2 arguments to DL_PATHS, but instead found {len(property['value'])}"
```

<a id="sym-2114815"></a>

## escape_catch2_test_names

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/DiscoverTests/VerifyRegistration.py, строка 135 · function

```
escape_catch2_test_names(infos: List[TestInfo])
```

AST · строки 135–142

```
136 Записывает в escaped значение []
137 Цикл — for info in infos
138   Записывает в name значение info.name
139   Цикл — for char in ('\\', ',', '[', ']')
140     Записывает в name значение name.replace(char, f"\\{char}")
141   Вызывает escaped.append(TestInfo(name, info.tags))
142 Возвращает escaped
```

<a id="sym-2114816"></a>

## generate_path_suffix

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testBazelExitGuardFile.py, строка 14 · function

```
str generate_path_suffix()
```

AST · строки 14–15

```
15 Возвращает os.urandom(16).hex()[:16]
```

<a id="sym-2114817"></a>

## run_common

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testBazelExitGuardFile.py, строка 18 · function

```
run_common(cmd, env = None)
```

AST · строки 18–36

```
19 Записывает в cmd_env значение env if env is not None else os.environ.copy()
20 Вызывает print('Running:', cmd)
22 Защищённый блок — try
23   Записывает в ret значение subprocess.run( cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, universal_newlines=True, env=cmd_env )
31   Обработчик исключения — except subprocess.SubprocessError as ex
32     Вызывает print('Could not run "{}"'.format(cmd))
33     Вызывает print("Return code: {}".format(ex.returncode))
34     Вызывает print("stdout: {}".format(ex.stdout))
35     Вызывает print("stderr: {}".format(ex.stderr))
36     Выбрасывает исключение — raise
```

<a id="sym-2114818"></a>

## test_bazel_env_vars

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testBazelExitGuardFile.py, строка 39 · function

```
test_bazel_env_vars(bin_path, guard_path)
```

AST · строки 39–43

```
40 Записывает в env значение os.environ.copy()
41 Записывает в env["TEST_PREMATURE_EXIT_FILE"] значение guard_path
42 Записывает в env["BAZEL_TEST"] значение '1'
43 Вызывает run_common([bin_path], env)
```

<a id="sym-2114819"></a>

## test_cli_parameter

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testBazelExitGuardFile.py, строка 45 · function

```
test_cli_parameter(bin_path, guard_path)
```

AST · строки 45–51

```
46 Записывает в cmd значение [ bin_path, '--premature-exit-guard-file', guard_path ]
51 Вызывает run_common(cmd)
```

<a id="sym-2114820"></a>

## test_no_crash

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testBazelExitGuardFile.py, строка 53 · function

```
test_no_crash(bin_path, guard_path)
```

AST · строки 53–61

```
54 Записывает в cmd значение [ bin_path, '--premature-exit-guard-file', guard_path, # Disable the quick-exit test '~[quick_exit]' ]
61 Вызывает run_common(cmd)
```

<a id="sym-2114821"></a>

## get_test_output

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testPartialTestCaseEvent.py, строка 49 · function

```
List[str] get_test_output(test_exe: str, sections: bool)
```

AST · строки 49–63

```
50 Записывает в cmd значение [test_exe, '--reporter', 'partial']
51 Если sections
52   Вызывает cmd.append('section')
53 Иначе
54   Вызывает cmd.append('generator')
56 Записывает в ret значение subprocess.run(cmd, stdout = subprocess.PIPE, stderr = subprocess.PIPE, timeout = 10, check = True, universal_newlines = True)
63 Возвращает ret.stdout
```

<a id="sym-2114822"></a>

## main

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testPartialTestCaseEvent.py, строка 65 · function

```
main()
```

AST · строки 65–74

```
66 Записывает в test_exe, значение sys.argv[1:]
67 Записывает в actual_section_output значение get_test_output(test_exe, sections = True)
69 Операция — assert actual_section_output == expected_section_output, ( 'Sections\nActual:\n{}\nExpected:\n{}\n'.format(actual_section_output, expected_section_output))
72 Записывает в actual_generator_output значение get_test_output(test_exe, sections = False)
73 Операция — assert actual_generator_output == expected_generator_output, ( 'Generators\nActual:\n{}\nExpected:\n{}\n'.format(actual_generator_output, expected_generator_output))
```

<a id="sym-2114823"></a>

## none_to_empty_str

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testRandomOrder.py, строка 23 · function

```
none_to_empty_str(e)
```

AST · строки 23–27

```
24 Если e is None
25   Возвращает ""
26 Операция — assert type(e) is str
27 Возвращает e
```

<a id="sym-2114824"></a>

## list_tests

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testRandomOrder.py, строка 29 · function

```
list_tests(self_test_exe, tags, rng_seed)
```

AST · строки 29–49

```
30 Записывает в cmd значение [self_test_exe, '--reporter', 'xml', '--list-tests', '--order', 'rand', '--rng-seed', str(rng_seed)]
32 Записывает в tags_arg значение ','.join('[{}]~[.]'.format(t) for t in tags)
33 Если tags_arg
34   Вызывает cmd.append(tags_arg)
35 Записывает в process значение subprocess.Popen( cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
37 Записывает в stdout, stderr значение process.communicate()
38 Если stderr
39   Выбрасывает исключение — raise RuntimeError("Unexpected error output:\n" + process.stderr)
41 Записывает в root значение ET.fromstring(stdout)
42 Записывает в result значение [(none_to_empty_str(tc.find('Name').text), none_to_empty_str(tc.find('Tags').text), none_to_empty_str(tc.find('ClassName').text)) for tc in root.findall('./TestCase')]
46 Если len(result) < 2
47   Выбрасывает исключение — raise RuntimeError("Unexpectedly few tests listed (got {})".format( len(result)))
49 Возвращает result
```

<a id="sym-2114825"></a>

## check_is_sublist_of

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testRandomOrder.py, строка 51 · function

```
check_is_sublist_of(shorter, longer)
```

AST · строки 51–59

```
52 Операция — assert len(shorter) < len(longer)
53 Операция — assert len(set(longer)) == len(longer)
55 Записывает в indexes_in_longer значение {s: i for i, s in enumerate(longer)}
56 Цикл — for s1, s2 in zip(shorter, shorter[1:])
57   Операция — assert indexes_in_longer[s1] < indexes_in_longer[s2], ( '{} comes before {} in longer list.\n' 'Longer: {}\nShorter: {}'.format(s2, s1, longer, shorter))
```

<a id="sym-2114826"></a>

## main

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testRandomOrder.py, строка 61 · function

```
main()
```

AST · строки 61–74

```
62 Записывает в self_test_exe, значение sys.argv[1:]
66 Записывает в seed значение random.randint(1, 2 ** 32 - 1)
68 Записывает в list_one_tag значение list_tests(self_test_exe, ['generators'], seed)
69 Записывает в list_two_tags значение list_tests(self_test_exe, ['generators', 'matchers'], seed)
70 Записывает в list_all значение list_tests(self_test_exe, [], seed)
73 Вызывает check_is_sublist_of(list_two_tags, list_all)
74 Вызывает check_is_sublist_of(list_one_tag, list_two_tags)
```

<a id="sym-2114827"></a>

## make_base_commandline

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 30 · function

```
make_base_commandline(self_test_exe)
```

AST · строки 30–37

```
31 Возвращает [ self_test_exe, '--reporter', 'xml', '--order', 'rand', '--rng-seed', str(seed), "[generators]~[benchmarks]~[.]" ]
```

<a id="sym-2114828"></a>

## list_tests

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 40 · function

```
list_tests(self_test_exe: str, extra_args: List[str] = None)
```

AST · строки 40–66

```
41 Записывает в cmd значение make_base_commandline(self_test_exe) + ['--list-tests']
42 Если extra_args
43   Вызывает cmd.extend(extra_args)
45 Защищённый блок — try
46   Записывает в ret значение subprocess.run(cmd, stdout = subprocess.PIPE, stderr = subprocess.PIPE, timeout = 10, check = True, universal_newlines = True)
52   Обработчик исключения — except subprocess.CalledProcessError as ex
53     Вызывает print('Could not list tests:\n{}'.format(ex.stderr))
55 Если ret.stderr
56   Выбрасывает исключение — raise RuntimeError("Unexpected error output:\n" + ret.stderr)
58 Записывает в root значение ET.fromstring(ret.stdout)
59 Записывает в result значение [elem.text for elem in root.findall('./TestCase/Name')]
61 Если len(result) < 2
62   Выбрасывает исключение — raise RuntimeError("Unexpectedly few tests listed (got {})".format( len(result)))
66 Возвращает result
```

<a id="sym-2114829"></a>

## execute_tests

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 69 · function

```
execute_tests(self_test_exe: str, extra_args: List[str] = None)
```

AST · строки 69–94

```
70 Записывает в cmd значение make_base_commandline(self_test_exe)
71 Если extra_args
72   Вызывает cmd.extend(extra_args)
74 Защищённый блок — try
75   Записывает в ret значение subprocess.run(cmd, stdout = subprocess.PIPE, stderr = subprocess.PIPE, timeout = 10, check = True, universal_newlines = True)
81   Обработчик исключения — except subprocess.CalledProcessError as ex
82     Вызывает print('Could not list tests:\n{}'.format(ex.stderr))
84 Если ret.stderr
85   Выбрасывает исключение — raise RuntimeError("Unexpected error output:\n" + process.stderr)
87 Записывает в root значение ET.fromstring(ret.stdout)
88 Записывает в result значение [elem.attrib["name"] for elem in root.findall('./TestCase')]
90 Если len(result) < 2
91   Выбрасывает исключение — raise RuntimeError("Unexpectedly few tests listed (got {})".format( len(result)))
94 Возвращает result
```

<a id="sym-2114830"></a>

## test_sharded_listing

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 97 · function

```
Dict[int,List[str]] test_sharded_listing(self_test_exe: str)
```

AST · строки 97–138

```
98 Операция — """
    Asks the test binary for list of all tests, and also for lists of
    tests from shards.

    The combination of shards is then checked whether it corresponds to
    the full list of all tests.

    Returns the dictionary of shard-index => listed tests for later use.
    """
107 Записывает в all_tests значение list_tests(self_test_exe)
108 Записывает в big_shard_tests значение list_tests(self_test_exe, ['--shard-count', '1', '--shard-index', '0'])
110 Операция — assert all_tests == big_shard_tests, ( "No-sharding test list does not match the listing of big shard:\nNo shard:\n{}\n\nWith shard:\n{}\n".format( '\n'.join(all_tests), '\n'.join(big_shard_tests) ) )
117 Записывает в shard_listings значение dict()
118 Цикл — for shard_idx in range(number_of_shards)
119   Записывает в shard_listings[shard_idx] значение list_tests(self_test_exe, ['--shard-count', str(number_of_shards), '--shard-index', str(shard_idx)])
121 Записывает в shard_sizes значение [len(v) for v in shard_listings.values()]
122 Операция — assert len(all_tests) == sum(shard_sizes)
126 Записывает в differences значение [abs(x1 - x2) for x1, x2 in zip(shard_sizes, shard_sizes[1:])]
127 Операция — assert all(diff <= 1 for diff in differences), "A shard has weird size: {}".format(shard_sizes)
129 Записывает в combined_shards значение [inner for outer in shard_listings.values() for inner in outer]
130 Операция — assert all_tests == combined_shards, ( "All tests and combined shards disagree.\nNo shard:\n{}\n\nCombined:\n{}\n\n".format( '\n'.join(all_tests), '\n'.join(combined_shards) ) )
136 Записывает в shard_listings[-1] значение all_tests
138 Возвращает shard_listings
```

<a id="sym-2114831"></a>

## test_sharded_execution

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 141 · function

```
test_sharded_execution(self_test_exe: str, listings: Dict[int, List[str]])
```

AST · строки 141–156

```
142 Операция — """
    Runs the test binary and checks that the executed tests match the
    previously listed tests.

    Also does this for various shard indices, and that the combination
    of all shards matches the full run/listing.
    """
149 Записывает в all_tests значение execute_tests(self_test_exe)
150 Записывает в big_shard_tests значение execute_tests(self_test_exe, ['--shard-count', '1', '--shard-index', '0'])
151 Операция — assert all_tests == big_shard_tests
153 Операция — assert listings[-1] == all_tests
155 Цикл — for shard_idx in range(number_of_shards)
156   Операция — assert listings[shard_idx] == execute_tests(self_test_exe, ['--shard-count', str(number_of_shards), '--shard-index', str(shard_idx)])
```

<a id="sym-2114832"></a>

## main

Source/ThirdParty/Catch2/v3.11.0/tests/TestScripts/testSharding.py, строка 159 · function

```
main()
```

AST · строки 159–162

```
160 Записывает в self_test_exe, значение sys.argv[1:]
161 Записывает в listings значение test_sharded_listing(self_test_exe)
162 Вызывает test_sharded_execution(self_test_exe, listings)
```

<a id="sym-2114833"></a>

## get_rawResultsPath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 34 · function

```
get_rawResultsPath(baseName)
```

AST · строки 34–35

```
35 Возвращает os.path.join(outputDirPath, '_{0}.tmp'.format(baseName))
```

<a id="sym-2114834"></a>

## get_baselinesPath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 37 · function

```
get_baselinesPath(baseName)
```

AST · строки 37–38

```
38 Возвращает os.path.join(rootPath, '{0}.approved.txt'.format(baseName))
```

<a id="sym-2114835"></a>

## _get_unapprovedPath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 40 · function

```
_get_unapprovedPath(path, baseName)
```

AST · строки 40–41

```
41 Возвращает os.path.join(path, '{0}.unapproved.txt'.format(baseName))
```

<a id="sym-2114836"></a>

## get_filteredResultsPath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 43 · function

```
get_filteredResultsPath(baseName)
```

AST · строки 43–44

```
44 Возвращает _get_unapprovedPath(outputDirPath, baseName)
```

<a id="sym-2114837"></a>

## get_unapprovedResultsPath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 46 · function

```
get_unapprovedResultsPath(baseName)
```

AST · строки 46–47

```
47 Возвращает _get_unapprovedPath(rootPath, baseName)
```

<a id="sym-2114838"></a>

## diffFiles

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 83 · function

```
diffFiles(fileA, fileB)
```

AST · строки 83–93

```
84 В контексте — with io.open(fileA, 'r', encoding='utf-8', errors='surrogateescape') as file
85   Записывает в aLines значение [line.rstrip() for line in file.readlines()]
86 В контексте — with io.open(fileB, 'r', encoding='utf-8', errors='surrogateescape') as file
87   Записывает в bLines значение [line.rstrip() for line in file.readlines()]
89 Записывает в shortenedFilenameA значение fileA.rsplit(os.sep, 1)[-1]
90 Записывает в shortenedFilenameB значение fileB.rsplit(os.sep, 1)[-1]
92 Записывает в diff значение difflib.unified_diff(aLines, bLines, fromfile=shortenedFilenameA, tofile=shortenedFilenameB, n=0)
93 Возвращает [line for line in diff if line[0] in ('+', '-')]
```

<a id="sym-2114839"></a>

## normalizeFilepath

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 96 · function

```
normalizeFilepath(line)
```

AST · строки 96–116

```
100 Записывает в forwardSlashPath значение catchPath.replace('\\', '/')
101 Если forwardSlashPath in line
102   Записывает в line значение line.replace(forwardSlashPath + '/', '')
103 Записывает в backwardSlashPath значение catchPath.replace('/', '\\')
104 Если backwardSlashPath in line
105   Записывает в line значение line.replace(backwardSlashPath + '\\', '')
107 Записывает в m значение langFilenameParser.match(line)
108 Если m
109   Записывает в filepath значение m.group(0)
111   Записывает в filepath значение filepath.replace('\\', '/')
113   Записывает в filepath значение filepath.replace('../', '')
114   Записывает в line значение line[:m.start()] + filepath + line[m.end():]
116 Возвращает line
```

<a id="sym-2114840"></a>

## filterLine

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 118 · function

```
filterLine(line, isCompact)
```

AST · строки 118–153

```
119 Записывает в line значение normalizeFilepath(line)
124 Записывает в line значение filelocParser.sub(r'\g<filename>:<line number>', line)
126 Записывает в line значение lineNumberParser.sub(" ", line)
128 Если isCompact
129   Записывает в line значение line.replace(': FAILED', ': failed')
130   Записывает в line значение line.replace(': PASSED', ': passed')
133 Записывает в line значение tapTestNumParser.sub(r"\g<1> {test-number} -", line)
136 Записывает в line значение versionParser.sub("<version>", line)
139 Записывает в line значение nullParser.sub("0", line)
142 Записывает в line значение exeNameParser.sub("<exe-name>", line)
145 Записывает в line значение hexParser.sub("0x<hex digits>", line)
148 Записывает в line значение junitDurationsParser.sub(' time="{duration}"', line)
149 Записывает в line значение durationParser.sub(' duration="{duration}"', line)
150 Записывает в line значение timestampsParser.sub('{iso8601-timestamp}', line)
151 Записывает в line значение specialCaseParser.sub(r'file:\g<1>', line)
152 Записывает в line значение sinceEpochParser.sub('{since-epoch-report}', line)
153 Возвращает line
```

<a id="sym-2114841"></a>

## run_test

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 156 · function

```
run_test(baseName, args)
```

AST · строки 156–165

```
157 Записывает в args[0:0] значение [cmdPath]
158 Если not os.path.exists(cmdPath)
159   Выбрасывает исключение — raise Exception("Executable doesn't exist at " + cmdPath)
161 Вызывает print(args)
162 Записывает в rawResultsPath значение get_rawResultsPath(baseName)
163 Записывает в f значение open(rawResultsPath, 'w')
164 Вызывает subprocess.call(args, stdout=f, stderr=f)
165 Вызывает f.close()
```

<a id="sym-2114842"></a>

## check_outputs

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 168 · function

```
check_outputs(baseName)
```

AST · строки 168–197

```
169 Операция — global overallResult
170 Записывает в rawResultsPath значение get_rawResultsPath(baseName)
171 Записывает в baselinesPath значение get_baselinesPath(baseName)
172 Записывает в filteredResultsPath значение get_filteredResultsPath(baseName)
174 Записывает в rawFile значение io.open(rawResultsPath, 'r', encoding='utf-8', errors='surrogateescape')
175 Записывает в filteredFile значение io.open(filteredResultsPath, 'w', encoding='utf-8', errors='surrogateescape')
176 Цикл — for line in rawFile
177   Вызывает filteredFile.write(filterLine(line, 'compact' in baseName).rstrip() + "\n")
178 Вызывает filteredFile.close()
179 Вызывает rawFile.close()
181 Вызывает os.remove(rawResultsPath)
182 Вызывает print()
183 Вызывает print(baseName + ":")
184 Если not os.path.exists(baselinesPath)
185   Вызывает print( 'first approval')
186   Обновляет overallResult операцией += с 1
187   Завершает вызов без значения
189 Записывает в diffResult значение diffFiles(baselinesPath, filteredResultsPath)
190 Если diffResult
191   Вызывает print('\n'.join(diffResult))
192   Вызывает print("  \n****************************\n  \033[91mResults differed\033[0m")
193   Обновляет overallResult операцией += с 1
194   Вызывает shutil.move(filteredResultsPath, get_unapprovedResultsPath(baseName))
195 Иначе
196   Вызывает os.remove(filteredResultsPath)
197   Вызывает print("  \033[92mResults matched\033[0m")
```

<a id="sym-2114843"></a>

## approve

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approvalTests.py, строка 200 · function

```
approve(baseName, args)
```

AST · строки 200–202

```
201 Вызывает run_test(baseName, args)
202 Вызывает check_outputs(baseName)
```

<a id="sym-2114844"></a>

## approveFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/approve.py, строка 17 · function

```
approveFile( approvedFile, unapprovedFile )
```

AST · строки 17–25

```
18 Записывает в justFilename значение unapprovedFile[len(rootPath)+1:]
19 Если os.path.exists( unapprovedFile )
20   Если os.path.exists( approvedFile )
21     Вызывает os.remove( approvedFile )
22   Вызывает os.rename( unapprovedFile, approvedFile )
23   Вызывает print( "approved " + justFilename )
24 Иначе
25   Вызывает print( "approval file " + justFilename + " does not exist" )
```

<a id="sym-2114845"></a>

## normalized_path

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 23 · function

```
normalized_path(path)
```

AST · строки 23–25

```
24 Операция — r"""Replaces \ in paths on Windows with /"""
25 Возвращает path.replace('\\', '/')
```

<a id="sym-2114846"></a>

## normalized_paths

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 27 · function

```
normalized_paths(paths)
```

AST · строки 27–29

```
28 Операция — r"""Replaces \ with / in every path"""
29 Возвращает [normalized_path(path) for path in paths]
```

<a id="sym-2114847"></a>

## headers_in_folder

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 37 · function

```
headers_in_folder(folder)
```

AST · строки 37–38

```
38 Возвращает glob(folder + '/*.hpp')
```

<a id="sym-2114848"></a>

## folders_in_folder

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 40 · function

```
folders_in_folder(folder)
```

AST · строки 40–41

```
41 Возвращает [x for x in os.scandir(folder) if x.is_dir()]
```

<a id="sym-2114849"></a>

## collated_includes

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 43 · function

```
collated_includes(folder)
```

AST · строки 43–50

```
44 Записывает в base значение headers_in_folder(folder)
45 Цикл — for subfolder in folders_in_folder(folder)
46   Если subfolder.name in internal_dirs
47     Вызывает base.extend(headers_in_folder(subfolder.path))
48   Иначе
49     Вызывает base.append(subfolder.path + '/catch_{}_all.hpp'.format(subfolder.name))
50 Возвращает normalized_paths(sorted(base))
```

<a id="sym-2114850"></a>

## includes_from_file

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 52 · function

```
includes_from_file(header)
```

AST · строки 52–61

```
53 Записывает в includes значение []
54 В контексте — with open(header, 'r', encoding = 'utf-8') as file
55   Цикл — for line in file
56     Если not line.startswith('#include')
57       Переходит к следующей итерации — continue
58     Записывает в match значение include_parser.match(line)
59     Если match
60       Вызывает includes.append(match.group(1))
61 Возвращает normalized_paths(includes)
```

<a id="sym-2114851"></a>

## normalize_includes

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 63 · function

```
normalize_includes(includes)
```

AST · строки 63–65

```
64 Операция — """Returns """
65 Возвращает [include[len(catchPath)+5:] for include in includes]
```

<a id="sym-2114852"></a>

## get_duplicates

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 67 · function

```
get_duplicates(xs)
```

AST · строки 67–74

```
68 Записывает в seen значение set()
69 Записывает в duplicated значение []
70 Цикл — for x in xs
71   Если x in seen
72     Вызывает duplicated.append(x)
73   Вызывает seen.add(x)
74 Возвращает duplicated
```

<a id="sym-2114853"></a>

## verify_convenience_header

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 76 · function

```
verify_convenience_header(folder)
```

AST · строки 76–133

```
77 Операция — """
    Performs the actual checking of convenience header for specific folder.
    Checks that
    1) The header even exists
    2) That all includes in the header are sorted
    3) That there are no duplicated includes
    4) That all includes that should be in the header are actually present in the header
    5) That there are no superfluous includes that should not be in the header
    """
86 Операция — global errors_found
88 Записывает в path значение normalized_path(folder.path)
90 Операция — assert path.startswith(source_path), '{} does not start with {}'.format(path, source_path)
91 Записывает в stripped_path значение path[len(source_path) + 1:]
92 Записывает в path_pieces значение stripped_path.split('/')
94 Если path == source_path
95   Записывает в header_name значение 'catch_all.hpp'
96 Иначе
97   Записывает в header_name значение 'catch_{}_all.hpp'.format('_'.join(path_pieces))
100 Записывает в full_path значение path + '/' + header_name
101 Если not os.path.isfile(full_path)
102   Записывает в errors_found значение True
103   Вызывает print('Missing convenience header: {}'.format(full_path))
104   Завершает вызов без значения
105 Записывает в file_incs значение includes_from_file(path + '/' + header_name)
107 Если sorted(file_incs) != file_incs
108   Записывает в errors_found значение True
109   Вызывает print("'{}': Includes are not in sorted order!".format(header_name))
112 Записывает в duplicated значение get_duplicates(file_incs)
113 Цикл — for duplicate in duplicated
114   Записывает в errors_found значение True
115   Вызывает print("'{}': Duplicated include: '{}'".format(header_name, duplicate))
117 Записывает в target_includes значение normalize_includes(collated_includes(path))
119 Записывает в target_includes значение [x for x in target_includes if header_name not in x]
121 Записывает в file_incs_set значение set(file_incs)
122 Цикл — for include in target_includes
123   Если (include not in file_incs_set and include != 'catch2/internal/catch_windows_h_proxy.hpp')
125     Записывает в errors_found значение True
126     Вызывает print("'{}': missing include '{}'".format(header_name, include))
129 Записывает в desired_set значение set(target_includes)
130 Цикл — for include in file_incs
131   Если include not in desired_set
132     Записывает в errors_found значение True
133     Вызывает print("'{}': superfluous include '{}'".format(header_name, include))
```

<a id="sym-2114854"></a>

## walk_source_folders

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkConvenienceHeaders.py, строка 137 · function

```
walk_source_folders(current)
```

AST · строки 137–142

```
138 Вызывает verify_convenience_header(current)
139 Цикл — for folder in folders_in_folder(current.path)
140   Записывает в fname значение folder.name
141   Если fname not in internal_dirs
142     Вызывает walk_source_folders(folder)
```

<a id="sym-2114855"></a>

## check_licence_in_file

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkLicense.py, строка 16 · function

```
bool check_licence_in_file(filename: str)
```

AST · строки 16–23

```
17 В контексте — with open(filename, 'r') as f
18   Записывает в file_preamble значение ''.join(f.readlines()[:7])
20 Если correct_licence != file_preamble
21   Вызывает print('File {} does not have proper licence'.format(filename))
22   Возвращает False
23 Возвращает True
```

<a id="sym-2114856"></a>

## check_licences_in_path

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkLicense.py, строка 25 · function

```
int check_licences_in_path(path: str)
```

AST · строки 25–32

```
26 Записывает в failed значение 0
27 Записывает в files_to_check значение glob.glob(path + '/**/*.cpp', recursive=True) \ + glob.glob(path + '/**/*.hpp', recursive=True)
29 Цикл — for file in files_to_check
30   Если not check_licence_in_file(file)
31     Обновляет failed операцией += с 1
32 Возвращает failed
```

<a id="sym-2114857"></a>

## check_licences

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/checkLicense.py, строка 34 · function

```
check_licences()
```

AST · строки 34–43

```
35 Записывает в failed значение 0
37 Записывает в roots значение ['src/catch2', 'tests', 'examples', 'fuzzing']
38 Цикл — for root in roots
39   Обновляет failed операцией += с check_licences_in_path(root)
41 Если failed
42   Вызывает print('{} files are missing licence'.format(failed))
43   Вызывает sys.exit(1)
```

<a id="sym-2114858"></a>

## create_introduced_in_text

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/extractFeaturesFromReleaseNotes.py, строка 27 · function

```
create_introduced_in_text(version, bug_number = None)
```

AST · строки 27–33

```
28 Операция — """Generate text to paste in to documentation file"""
29 Если bug_number
30   Возвращает '> [Introduced](https://github.com/catchorg/Catch2/issues/%s) in Catch %s.' % (bug_number, version)
31 Иначе
33   Возвращает '> Introduced in Catch %s.' % version
```

<a id="sym-2114859"></a>

## link_to_changes_in_release

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/extractFeaturesFromReleaseNotes.py, строка 36 · function

```
link_to_changes_in_release(release, releases)
```

AST · строки 36–51

```
37 Операция — """
    Markdown text for a hyperlink showing all edits in a release, or empty string

    :param release: A release version, as a string 
    :param releases: A container of releases, in descending order - newest to oldest
    :return: Markdown text for a hyperlink showing the differences between the give release and the prior one,
             or empty string, if the previous release is not known
    """
46 Если release == releases[-1]
48   Возвращает ''
49 Записывает в index значение releases.index(release)
50 Записывает в previous_release значение releases[index + 1]
51 Возвращает '\n[Changes in %s](https://github.com/catchorg/Catch2/compare/v%s...v%s)' % (release, previous_release, release)
```

<a id="sym-2114860"></a>

## write_recent_release_notes_with_introduced_text

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/extractFeaturesFromReleaseNotes.py, строка 54 · function

```
write_recent_release_notes_with_introduced_text()
```

AST · строки 54–88

```
55 Записывает в current_version значение None
56 Записывает в release_toc_regex значение r'\[(\d.\d.\d)\]\(#\d+\)<br>'
57 Записывает в issue_number_regex значение r'#[0-9]+'
58 Записывает в releases значение []
59 В контексте — with open('../docs/release-notes.md') as release_notes
60   Цикл — for line in release_notes
61     Записывает в line значение line[:-1]
62     Вызывает print(line)
65     Записывает в match значение re.search(release_toc_regex, line)
66     Если match
67       Записывает в release_name значение match.group(1)
68       Вызывает releases.append(release_name)
70     Если line.startswith('## ')
72       Записывает в current_version значение line.replace('## ', '')
75       Если current_version == 'Older versions'
76         Выходит из ближайшего цикла или switch — break
78       Вызывает print(create_introduced_in_text(current_version))
79       Вызывает print(link_to_changes_in_release(current_version, releases))
83     Если not current_version
84       Переходит к следующей итерации — continue
86     Цикл — for bug_link in re.findall(issue_number_regex, line)
87       Записывает в bug_number значение bug_link.replace('#', '')
88       Вызывает print(create_introduced_in_text(current_version, bug_number))
```

<a id="sym-2114861"></a>

## isSourceFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/fixWhitespace.py, строка 6 · function

```
isSourceFile( path )
```

AST · строки 6–7

```
7 Возвращает path.endswith( ".cpp" ) or path.endswith( ".h" ) or path.endswith( ".hpp" )
```

<a id="sym-2114862"></a>

## fixAllFilesInDir

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/fixWhitespace.py, строка 9 · function

```
fixAllFilesInDir( dir )
```

AST · строки 9–19

```
10 Записывает в changedFiles значение 0
11 Цикл — for f in os.listdir( dir )
12   Записывает в path значение os.path.join( dir,f )
13   Если os.path.isfile( path )
14     Если isSourceFile( path )
15       Если fixFile( path )
16         Обновляет changedFiles операцией += с 1
17   Иначе
18     Вызывает fixAllFilesInDir( path )
19 Возвращает changedFiles
```

<a id="sym-2114863"></a>

## fixFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/fixWhitespace.py, строка 21 · function

```
fixFile( path )
```

AST · строки 21–45

```
22 Записывает в f значение open( path, 'r' )
23 Записывает в lines значение []
24 Записывает в changed значение 0
25 Цикл — for line in f
26   Записывает в trimmed значение line.rstrip() + "\n"
27   Записывает в trimmed значение trimmed.replace('\t', '    ')
28   Если trimmed != line
29     Записывает в changed значение changed +1
30   Вызывает lines.append( trimmed )
31 Вызывает f.close()
32 Если changed > 0
33   Операция — global changedFiles
34   Записывает в changedFiles значение changedFiles + 1
35   Вызывает print( path + ":" )
36   Вызывает print( " - fixed " + str(changed) + " line(s)" )
37   Записывает в altPath значение path + ".backup"
38   Вызывает os.rename( path, altPath )
39   Записывает в f2 значение open( path, 'w' )
40   Цикл — for line in lines
41     Вызывает f2.write( line )
42   Вызывает f2.close()
43   Вызывает os.remove( altPath )
44   Возвращает True
45 Возвращает False
```

<a id="sym-2114864"></a>

## formatted_file_header

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/generateAmalgamatedFiles.py, строка 53 · function

```
formatted_file_header(version)
```

AST · строки 53–55

```
54 Возвращает file_header.format(version_string=version.getVersionString(), generation_time=datetime.datetime.now())
```

<a id="sym-2114865"></a>

## concatenate_file

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/generateAmalgamatedFiles.py, строка 63 · function

```
int concatenate_file(out, filename: str, expand_headers: bool)
```

AST · строки 63–104

```
65 Записывает в concatenated значение 1
66 В контексте — with open(filename, mode='r', encoding='utf-8') as input
67   Цикл — for line in input
68     Если line in copyright_lines
69       Переходит к следующей итерации — continue
70     Записывает в m значение internal_include_parser.match(line)
73     Если not m
74       Вызывает out.write(line)
75       Переходит к следующей итерации — continue
83     Если not expand_headers
84       Переходит к следующей итерации — continue
86     Записывает в next_header значение m.group(1)
90     Если next_header in concatenated_headers
91       Переходит к следующей итерации — continue
97     Если next_header == 'catch2/catch_user_config.hpp'
98       Вызывает concatenated_headers.add(next_header)
99       Переходит к следующей итерации — continue
101     Вызывает concatenated_headers.add(next_header)
102     Обновляет concatenated операцией += с concatenate_file(out, os.path.join(root_path, next_header), expand_headers)
104 Возвращает concatenated
```

<a id="sym-2114866"></a>

## generate_header

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/generateAmalgamatedFiles.py, строка 107 · function

```
generate_header()
```

AST · строки 107–113

```
108 В контексте — with open(output_header, mode='w', encoding='utf-8') as header
109   Вызывает header.write(formatted_file_header(Version()))
110   Вызывает header.write('#ifndef CATCH_AMALGAMATED_HPP_INCLUDED\n')
111   Вызывает header.write('#define CATCH_AMALGAMATED_HPP_INCLUDED\n')
112   Вызывает print('Concatenated {} headers'.format(concatenate_file(header, starting_header, True)))
113   Вызывает header.write('#endif // CATCH_AMALGAMATED_HPP_INCLUDED\n')
```

<a id="sym-2114867"></a>

## generate_cpp

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/generateAmalgamatedFiles.py, строка 115 · function

```
generate_cpp()
```

AST · строки 115–124

```
116 Операция — from glob import glob
117 Записывает в cpp_files значение sorted(glob(os.path.join(root_path, 'catch2', '**/*.cpp'), recursive=True))
118 В контексте — with open(output_cpp, mode='w', encoding='utf-8') as cpp
119   Вызывает cpp.write(formatted_file_header(Version()))
120   Вызывает cpp.write('\n#include "catch_amalgamated.hpp"\n')
121   Вызывает concatenate_file(cpp, os.path.join(root_path, 'catch2/internal/catch_windows_h_proxy.hpp'), False)
122   Цикл — for file in cpp_files
123     Вызывает concatenate_file(cpp, file, False)
124 Вызывает print('Concatenated {} cpp files'.format(len(cpp_files)))
```

<a id="sym-2114868"></a>

## __init__

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 17 · function

```
__init__(self)
```

AST · строки 17–28

```
18 Записывает в f значение open( versionPath, 'r' )
19 Цикл — for line in f
20   Записывает в m значение versionParser.match( line )
21   Если m
22     Записывает в self.variableDecl значение m.group(1)
23     Записывает в self.majorVersion значение int(m.group(2))
24     Записывает в self.minorVersion значение int(m.group(3))
25     Записывает в self.patchNumber значение int(m.group(4))
26     Записывает в self.branchName значение m.group(5)
27     Записывает в self.buildNumber значение int(m.group(6))
28 Вызывает f.close()
```

<a id="sym-2114869"></a>

## nonDevelopRelease

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 30 · function

```
nonDevelopRelease(self)
```

AST · строки 30–33

```
31 Если self.branchName != ""
32   Записывает в self.branchName значение ""
33   Записывает в self.buildNumber значение 0
```

<a id="sym-2114870"></a>

## developBuild

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 34 · function

```
developBuild(self)
```

AST · строки 34–37

```
35 Если self.branchName == ""
36   Записывает в self.branchName значение "develop"
37   Записывает в self.buildNumber значение 0
```

<a id="sym-2114871"></a>

## incrementBuildNumber

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 39 · function

```
incrementBuildNumber(self)
```

AST · строки 39–41

```
40 Вызывает self.developBuild()
41 Записывает в self.buildNumber значение self.buildNumber+1
```

<a id="sym-2114872"></a>

## incrementPatchNumber

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 43 · function

```
incrementPatchNumber(self)
```

AST · строки 43–45

```
44 Вызывает self.nonDevelopRelease()
45 Записывает в self.patchNumber значение self.patchNumber+1
```

<a id="sym-2114873"></a>

## incrementMinorVersion

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 47 · function

```
incrementMinorVersion(self)
```

AST · строки 47–50

```
48 Вызывает self.nonDevelopRelease()
49 Записывает в self.patchNumber значение 0
50 Записывает в self.minorVersion значение self.minorVersion+1
```

<a id="sym-2114874"></a>

## incrementMajorVersion

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 52 · function

```
incrementMajorVersion(self)
```

AST · строки 52–56

```
53 Вызывает self.nonDevelopRelease()
54 Записывает в self.patchNumber значение 0
55 Записывает в self.minorVersion значение 0
56 Записывает в self.majorVersion значение self.majorVersion+1
```

<a id="sym-2114875"></a>

## getVersionString

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 58 · function

```
getVersionString(self)
```

AST · строки 58–62

```
59 Записывает в versionString значение '{0}.{1}.{2}'.format( self.majorVersion, self.minorVersion, self.patchNumber )
60 Если self.branchName != ""
61   Записывает в versionString значение versionString + '-{0}.{1}'.format( self.branchName, self.buildNumber )
62 Возвращает versionString
```

<a id="sym-2114876"></a>

## updateVersionFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 64 · function

```
updateVersionFile(self)
```

AST · строки 64–76

```
65 Записывает в f значение open( versionPath, 'r' )
66 Записывает в lines значение []
67 Цикл — for line in f
68   Записывает в m значение versionParser.match( line )
69   Если m
70     Вызывает lines.append( '{0}( {1}, {2}, {3}, "{4}", {5} );'.format( self.variableDecl, self.majorVersion, self.minorVersion, self.patchNumber, self.branchName, self.buildNumber ) )
71   Иначе
72     Вызывает lines.append( line.rstrip() )
73 Вызывает f.close()
74 Записывает в f значение open( versionPath, 'w' )
75 Цикл — for line in lines
76   Вызывает f.write( line + "\n" )
```

<a id="sym-2114877"></a>

## updateCmakeFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 79 · function

```
updateCmakeFile(version)
```

AST · строки 79–86

```
80 В контексте — with open(cmakePath, 'rb') as file
81   Записывает в lines значение file.readlines()
82 Записывает в replacementRegex значение re.compile(b'''VERSION (\\d+.\\d+.\\d+) # CML version placeholder, don't delete''')
83 Записывает в replacement значение '''VERSION {0} # CML version placeholder, don't delete'''.format(version.getVersionString()).encode('ascii')
84 В контексте — with open(cmakePath, 'wb') as file
85   Цикл — for line in lines
86     Вызывает file.write(replacementRegex.sub(replacement, line))
```

<a id="sym-2114878"></a>

## updateMesonFile

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 89 · function

```
updateMesonFile(version)
```

AST · строки 89–96

```
90 В контексте — with open(mesonPath, 'rb') as file
91   Записывает в lines значение file.readlines()
92 Записывает в replacementRegex значение re.compile(b'''version\\s*:\\s*'(\\d+.\\d+.\\d+)', # CML version placeholder, don't delete''')
93 Записывает в replacement значение '''version: '{0}', # CML version placeholder, don't delete'''.format(version.getVersionString()).encode('ascii')
94 В контексте — with open(mesonPath, 'wb') as file
95   Цикл — for line in lines
96     Вызывает file.write(replacementRegex.sub(replacement, line))
```

<a id="sym-2114879"></a>

## updateVersionDefine

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 99 · function

```
updateVersionDefine(version)
```

AST · строки 99–111

```
101 Записывает в replacementRegexes значение [(re.compile(b'#define CATCH_VERSION_MAJOR \\d+'),'#define CATCH_VERSION_MAJOR {}'.format(version.majorVersion).encode('ascii')), (re.compile(b'#define CATCH_VERSION_MINOR \\d+'),'#define CATCH_VERSION_MINOR {}'.format(version.minorVersion).encode('ascii')), (re.compile(b'#define CATCH_VERSION_PATCH \\d+'),'#define CATCH_VERSION_PATCH {}'.format(version.patchNumber).encode('ascii')), ]
105 В контексте — with open(definePath, 'rb') as file
106   Записывает в lines значение file.readlines()
107 В контексте — with open(definePath, 'wb') as file
108   Цикл — for line in lines
109     Цикл — for replacement in replacementRegexes
110       Записывает в line значение replacement[0].sub(replacement[1], line)
111     Вызывает file.write(line)
```

<a id="sym-2114880"></a>

## updateVersionPlaceholder

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 114 · function

```
updateVersionPlaceholder(filename, version)
```

AST · строки 114–121

```
115 В контексте — with open(filename, 'rb') as file
116   Записывает в lines значение file.readlines()
117 Записывает в placeholderRegex значение re.compile(b'Catch[0-9]? v?X.Y.Z')
118 Записывает в replacement значение 'Catch2 {}.{}.{}'.format(version.majorVersion, version.minorVersion, version.patchNumber).encode('ascii')
119 В контексте — with open(filename, 'wb') as file
120   Цикл — for line in lines
121     Вызывает file.write(placeholderRegex.sub(replacement, line))
```

<a id="sym-2114881"></a>

## updateDocumentationVersionPlaceholders

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 124 · function

```
updateDocumentationVersionPlaceholders(version)
```

AST · строки 124–130

```
125 Вызывает print('Updating version placeholder in documentation')
126 Записывает в docsPath значение os.path.join(catchPath, 'docs/')
127 Цикл — for basePath, _, files in os.walk(docsPath)
128   Цикл — for file in files
129     Если fnmatch.fnmatch(file, "*.md") and "contributing.md" != file
130       Вызывает updateVersionPlaceholder(os.path.join(basePath, file), version)
```

<a id="sym-2114882"></a>

## performUpdates

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/releaseCommon.py, строка 133 · function

```
performUpdates(version)
```

AST · строки 133–143

```
134 Вызывает version.updateVersionFile()
135 Вызывает updateVersionDefine(version)
137 Операция — import generateAmalgamatedFiles
138 Вызывает generateAmalgamatedFiles.generate_header()
139 Вызывает generateAmalgamatedFiles.generate_cpp()
141 Вызывает updateCmakeFile(version)
142 Вызывает updateMesonFile(version)
143 Вызывает updateDocumentationVersionPlaceholders(version)
```

<a id="sym-2114883"></a>

## readLines

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 40 · function

```
readLines(in_file)
```

AST · строки 40–45

```
41 Операция — """Returns a list of lines from a input markdown file."""
43 В контексте — with open(in_file, 'r') as inf
44   Записывает в in_contents значение inf.read().split('\n')
45 Возвращает in_contents
```

<a id="sym-2114884"></a>

## removeLines

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 47 · function

```
removeLines(lines, remove=('[[back to top]', '<a class="mk-toclify"'))
```

AST · строки 47–58

```
48 Операция — """Removes existing [back to top] links and <a id> tags."""
50 Если not remove
51   Возвращает lines[:]
53 Записывает в out значение []
54 Цикл — for l in lines
55   Если l.startswith(remove)
56     Переходит к следующей итерации — continue
57   Вызывает out.append(l)
58 Возвращает out
```

<a id="sym-2114885"></a>

## removeToC

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 60 · function

```
removeToC(lines)
```

AST · строки 60–73

```
61 Операция — """Removes existing table of contents starting at index contentLineNdx."""
62 Если not lines[contentLineNdx ].startswith(contentTitle)
63   Возвращает lines[:]
65 Записывает в result_top значение lines[:contentLineNdx]
67 Записывает в pos значение contentLineNdx + 1
68 Цикл с условием — while lines[pos].startswith('[')
69   Записывает в pos значение pos + 1
71 Записывает в result_bottom значение lines[pos + 1:]
73 Возвращает result_top + result_bottom
```

<a id="sym-2114886"></a>

## dashifyHeadline

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 75 · function

```
dashifyHeadline(line)
```

AST · строки 75–107

```
76 Операция — """
    Takes a header line from a Markdown document and
    returns a tuple of the
        '#'-stripped version of the head line,
        a string version for <a id=''></a> anchor tags,
        and the level of the headline as integer.
    E.g.,
    >>> dashifyHeadline('### some header lvl3')
    ('Some header lvl3', 'some-header-lvl3', 3)

    """
87 Записывает в stripped_right значение line.rstrip('#')
88 Записывает в stripped_both значение stripped_right.lstrip('#')
89 Записывает в level значение len(stripped_right) - len(stripped_both)
90 Записывает в stripped_wspace значение stripped_both.strip()
97 Записывает в dashified значение ''
98 Цикл — for c in stripped_wspace
99   Если c in VALIDS
100     Обновляет dashified операцией += с c.lower()
101   Иначе, если c.isspace()
102     Обновляет dashified операцией += с '-'
103   Иначе
105     Переходит к следующей итерации — continue
107 Возвращает [stripped_wspace, dashified, level]
```

<a id="sym-2114887"></a>

## tagAndCollect

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 109 · function

```
tagAndCollect(lines, id_tag=True, back_links=False, exclude_h=None)
```

AST · строки 109–175

```
110 Операция — """
    Gets headlines from the markdown document and creates anchor tags.

    Keyword arguments:
        lines: a list of sublists where every sublist
            represents a line from a Markdown document.
        id_tag: if true, creates inserts a the <a id> tags (not req. by GitHub)
        back_links: if true, adds "back to top" links below each headline
        exclude_h: header levels to exclude. E.g., [2, 3]
            excludes level 2 and 3 headings.

    Returns a tuple of 2 lists:
        1st list:
            A modified version of the input list where
            <a id="some-header"></a> anchor tags where inserted
            above the header lines (if github is False).

        2nd list:
            A list of 3-value sublists, where the first value
            represents the heading, the second value the string
            that was inserted assigned to the IDs in the anchor tags,
            and the third value is an integer that represents the headline level.
            E.g.,
            [['some header lvl3', 'some-header-lvl3', 3], ...]

    """
136 Записывает в out_contents значение []
137 Записывает в headlines значение []
138 Цикл — for l in lines
139   Записывает в saw_headline значение False
141   Записывает в orig_len значение len(l)
142   Записывает в l_stripped значение l.lstrip()
144   Если l_stripped.startswith(('# ', '## ', '### ', '#### ', '##### ', '###### '))
149     Если not l.lstrip('#').startswith(' ')
150       Переходит к следующей итерации — continue
152     Если len(l) - len(l.lstrip('#')) > 6
153       Переходит к следующей итерации — continue
155     Если orig_len - len(l_stripped) > 3
156       Переходит к следующей итерации — continue
159     Если not set(l) - {'#', ' '}
160       Переходит к следующей итерации — continue
162     Записывает в saw_headline значение True
163     Записывает в dashified значение dashifyHeadline(l)
165     Если not exclude_h or not dashified[-1] in exclude_h
166       Если id_tag
167         Записывает в id_tag значение '<a class="mk-toclify" id="%s"></a>'\ % (dashified[1])
169         Вызывает out_contents.append(id_tag)
170       Вызывает headlines.append(dashified)
172   Вызывает out_contents.append(l)
173   Если back_links and saw_headline
174     Вызывает out_contents.append('[[back to top](#table-of-contents)]')
175 Возвращает out_contents, headlines
```

<a id="sym-2114888"></a>

## positioningHeadlines

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 177 · function

```
positioningHeadlines(headlines)
```

AST · строки 177–189

```
178 Операция — """
    Strips unnecessary whitespaces/tabs if first header is not left-aligned
    """
181 Записывает в left_just значение False
182 Цикл — for row in headlines
183   Если row[-1] == 1
184     Записывает в left_just значение True
185     Выходит из ближайшего цикла или switch — break
186 Если not left_just
187   Цикл — for row in headlines
188     Обновляет row[-1] операцией -= с 1
189 Возвращает headlines
```

<a id="sym-2114889"></a>

## createToc

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 191 · function

```
createToc(headlines, hyperlink=True, top_link=False, no_toc_header=False)
```

AST · строки 191–223

```
192 Операция — """
    Creates the table of contents from the headline list
    that was returned by the tagAndCollect function.

    Keyword Arguments:
        headlines: list of lists
            e.g., ['Some header lvl3', 'some-header-lvl3', 3]
        hyperlink: Creates hyperlinks in Markdown format if True,
            e.g., '- [Some header lvl1](#some-header-lvl1)'
        top_link: if True, add a id tag for linking the table
            of contents itself (for the back-to-top-links)
        no_toc_header: suppresses TOC header if True.

    Returns  a list of headlines for a table of contents
    in Markdown format,
    e.g., ['        - [Some header lvl3](#some-header-lvl3)', ...]

    """
210 Записывает в processed значение []
211 Если not no_toc_header
212   Если top_link
213     Вызывает processed.append('<a class="mk-toclify" id="table-of-contents"></a>\n')
214   Вызывает processed.append(contentTitle + '<br>')
216 Цикл — for line in headlines
217   Если hyperlink
218     Записывает в item значение '[%s](#%s)' % (line[0], line[1])
219   Иначе
220     Записывает в item значение '%s- %s' % ((line[2]-1)*'    ', line[0])
221   Вызывает processed.append(item + '<br>')
222 Вызывает processed.append('\n')
223 Возвращает processed
```

<a id="sym-2114890"></a>

## buildMarkdown

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 225 · function

```
buildMarkdown(toc_headlines, body, spacer=0, placeholder=None)
```

AST · строки 225–257

```
226 Операция — """
    Returns a string with the Markdown output contents incl.
    the table of contents.

    Keyword arguments:
        toc_headlines: lines for the table of contents
            as created by the createToc function.
        body: contents of the Markdown file including
            ID-anchor tags as returned by the
            tagAndCollect function.
        spacer: Adds vertical space after the table
            of contents. Height in pixels.
        placeholder: If a placeholder string is provided, the placeholder
            will be replaced by the TOC instead of inserting the TOC at
            the top of the document

    """
243 Если spacer
244   Записывает в spacer_line значение ['\n<div style="height:%spx;"></div>\n' % (spacer)]
245   Записывает в toc_markdown значение "\n".join(toc_headlines + spacer_line)
246 Иначе
247   Записывает в toc_markdown значение "\n".join(toc_headlines)
249 Если placeholder
250   Записывает в body_markdown значение "\n".join(body)
251   Записывает в markdown значение body_markdown.replace(placeholder, toc_markdown)
252 Иначе
253   Записывает в body_markdown_p1 значение "\n".join(body[:contentLineNdx ]) + '\n'
254   Записывает в body_markdown_p2 значение "\n".join(body[ contentLineNdx:])
255   Записывает в markdown значение body_markdown_p1 + toc_markdown + body_markdown_p2
257 Возвращает markdown
```

<a id="sym-2114891"></a>

## outputMarkdown

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 259 · function

```
outputMarkdown(markdown_cont, output_file)
```

AST · строки 259–266

```
260 Операция — """
    Writes to an output file if `outfile` is a valid path.

    """
264 Если output_file
265   В контексте — with open(output_file, 'w') as out
266     Вызывает out.write(markdown_cont)
```

<a id="sym-2114892"></a>

## markdownToclify

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 268 · function

```
markdownToclify( input_file, output_file=None, min_toc_len=2, github=False, back_to_top=False, nolink=False, no_toc_header=False, spacer=0, placeholder=None, exclude_h=None)
```

AST · строки 268–353

```
279 Операция — """ Function to add table of contents to markdown files.

    Parameters
    -----------
      input_file: str
        Path to the markdown input file.

      output_file: str (default: None)
        Path to the markdown output file.

      min_toc_len: int (default: 2)
        Minimum number of entries to create a table of contents for.

      github: bool (default: False)
        Uses GitHub TOC syntax if True.

      back_to_top: bool (default: False)
        Inserts back-to-top links below headings if True.

      nolink: bool (default: False)
        Creates the table of contents without internal links if True.

      no_toc_header: bool (default: False)
        Suppresses the Table of Contents header if True

      spacer: int (default: 0)
        Inserts horizontal space (in pixels) after the table of contents.

      placeholder: str (default: None)
        Inserts the TOC at the placeholder string instead
        of inserting the TOC at the top of the document.

      exclude_h: list (default None)
        Excludes header levels, e.g., if [2, 3], ignores header
        levels 2 and 3 in the TOC.

    Returns
    -----------
    changed: Boolean
      True if the file has been updated, False otherwise.

    """
321 Записывает в cleaned_contents значение removeLines( removeToC(readLines(input_file)), remove=('[[back to top]', '<a class="mk-toclify"'))
325 Записывает в processed_contents, raw_headlines значение tagAndCollect( cleaned_contents, id_tag=not github, back_links=back_to_top, exclude_h=exclude_h)
332 Если len(raw_headlines) < min_toc_len
333   Записывает в processed_headlines значение []
334 Иначе
335   Записывает в leftjustified_headlines значение positioningHeadlines(raw_headlines)
337   Записывает в processed_headlines значение createToc( leftjustified_headlines, hyperlink=not nolink, top_link=not nolink and not github, no_toc_header=no_toc_header)
343 Если nolink
344   Записывает в processed_contents значение cleaned_contents
346 Записывает в cont значение buildMarkdown( toc_headlines=processed_headlines, body=processed_contents, spacer=spacer, placeholder=placeholder)
352 Если output_file
353   Вызывает outputMarkdown(cont, output_file)
```

<a id="sym-2114893"></a>

## isReleaseNotes

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 355 · function

```
isReleaseNotes(f)
```

AST · строки 355–356

```
356 Возвращает os.path.basename(f) == releaseNotesName
```

<a id="sym-2114894"></a>

## excludeHeadingsFor

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 358 · function

```
excludeHeadingsFor(f)
```

AST · строки 358–359

```
359 Возвращает headingExcludeRelease if isReleaseNotes(f) else headingExcludeDefault
```

<a id="sym-2114895"></a>

## updateSingleDocumentToC

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 361 · function

```
updateSingleDocumentToC(input_file, min_toc_len, verbose=False)
```

AST · строки 361–387

```
362 Операция — """Add or update table of contents in specified file. Return 1 if file changed, 0 otherwise."""
363 Если verbose
364   Вызывает print( 'file: {}'.format(input_file))
366 Записывает в output_file значение input_file + '.tmp'
368 Вызывает markdownToclify( input_file=input_file, output_file=output_file, min_toc_len=min_toc_len, github=True, back_to_top=False, nolink=False, no_toc_header=False, spacer=False, placeholder=False, exclude_h=excludeHeadingsFor(input_file))
381 Если sys.version_info >= (3, 3)
382   Вызывает os.replace(output_file, input_file)
383 Иначе
384   Вызывает os.remove(input_file)
385   Вызывает os.rename(output_file, input_file)
387 Возвращает 1
```

<a id="sym-2114896"></a>

## updateDocumentToC

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 389 · function

```
updateDocumentToC(paths, min_toc_len, verbose)
```

AST · строки 389–396

```
390 Операция — """Add or update table of contents to specified paths. Return number of changed files"""
391 Записывает в n значение 0
392 Цикл — for g in paths
393   Цикл — for f in glob.glob(g)
394     Если os.path.isfile(f)
395       Записывает в n значение n + updateSingleDocumentToC(input_file=f, min_toc_len=min_toc_len, verbose=verbose)
396 Возвращает n
```

<a id="sym-2114897"></a>

## updateDocumentToCMain

Source/ThirdParty/Catch2/v3.11.0/tools/scripts/updateDocumentToC.py, строка 398 · function

```
updateDocumentToCMain()
```

AST · строки 398–442

```
399 Операция — """Add or update table of contents to specified paths."""
401 Записывает в parser значение argparse.ArgumentParser( description='Add or update table of contents in markdown documents.', epilog="""""", formatter_class=argparse.RawTextHelpFormatter)
406 Вызывает parser.add_argument( 'Input', metavar='file', type=str, nargs=argparse.REMAINDER, help='files to process, at default: docs/*.md')
413 Вызывает parser.add_argument( '-v', '--verbose', action='store_true', help='report the name of the file being processed')
418 Вызывает parser.add_argument( '--min-toc-entries', dest='minTocEntries', default=minTocEntries, type=int, metavar='N', help='the minimum number of entries to create a table of contents for [{default}]'.format(default=minTocEntries))
426 Вызывает parser.add_argument( '--remove-toc', action='store_const', dest='minTocEntries', const=99, help='remove all tables of contents')
433 Записывает в args значение parser.parse_args()
435 Записывает в paths значение args.Input if args.Input else [documentsDefault]
437 Записывает в changedFiles значение updateDocumentToC(paths=paths, min_toc_len=args.minTocEntries, verbose=args.verbose)
439 Если changedFiles > 0
440   Вызывает print( "Processed table of contents in " + str(changedFiles) + " file(s)" )
441 Иначе
442   Вызывает print( "No table of contents added or updated" )
```

<a id="sym-2114898"></a>

## test_swappy_initialized

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/lib_test_swappy.py, строка 17 · function

```
str test_swappy_initialized(logcat: List[bytes])
```

AST · строки 17–36

```
18 Операция — """Verify whether Swappy initialized successfully

  Takes logcat data argument and searches for FrameStatistics blocks like this
  example:

  Args:
    logcat: Logcat data.

  Returns:
    The Swappy backend name or an empty string if Swappy is not initialized.
  """
29 Записывает в choreographer_re значение re.compile(rb'Using (\S+) Choreographer')
30 Записывает в choreographer_backend значение ''
31 Цикл — for line in logcat
32   Записывает в match значение choreographer_re.search(line)
33   Если match
34     Записывает в choreographer_backend значение match.group(1)
36 Возвращает choreographer_backend
```

<a id="sym-2114899"></a>

## test_swappy_frame_stats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/lib_test_swappy.py, строка 39 · function

```
bool test_swappy_frame_stats(logcat: List[bytes])
```

AST · строки 39–75

```
40 Операция — """Verify whether Swappy is producing frame statistics.

  Takes logcat data argument and searches for FrameStatistics blocks like this
  example:

  12-02 00:24:47.630: I/FrameStatistics(15134): == Frame statistics ==
  12-02 00:24:47.630: I/FrameStatistics(15134): total frames: 123
  12-02 00:24:47.630: I/FrameStatistics(15134): Buckets:                      [0] [1] [2] [3] [4] [5]
  12-02 00:24:47.630: I/FrameStatistics(15134): idle frames:                   116   7   0   0   0   0
  12-02 00:24:47.630: I/FrameStatistics(15134): late frames:                   121   1   1   0   0   0
  12-02 00:24:47.630: I/FrameStatistics(15134): offset from previous frame:    122   0   0   0   0   0
  12-02 00:24:47.630: I/FrameStatistics(15134): frame latency:                 0   121   1   1   0   0

  A basic consistency check is applied: successive "total frames" values should
  never decrease. If not even a single block is found, Swappy is deemed to be
  off.

  Args:
    logcat: Logcat data.

  Returns:
    True if it looks like Swappy is on
  """
64 Записывает в frame_stats_re значение re.compile(rb'I/FrameStatistics\(\d+\): total frames: (\d+)')
65 Записывает в total_frames значение -1
66 Цикл — for line in logcat
67   Записывает в match значение frame_stats_re.search(line)
68   Если match
69     Записывает в new_total_frames значение int(match.group(1))
70     Если new_total_frames < total_frames
71       Возвращает False
72     Записывает в total_frames значение new_total_frames
74 Вызывает print(dict(total_frames=total_frames))
75 Возвращает True if total_frames > -1 else False
```

<a id="sym-2114900"></a>

## test_swappy_working

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/lib_test_swappy.py, строка 78 · function

```
bool test_swappy_working( logcat: List[bytes], systrace_path: str, latency_thr_ms: float)
```

AST · строки 78–151

```
80 Операция — """Verify whether Swappy seems to be working correctly.

  For more details on this algorithm please see: http://go/swappy-systrace.

  Args:
    logcat: Logcat data.
    systrace_path: Path to the systrace file.
    latency_thr_ms: Maximum average queue latency expected if Swappy is working.

  Returns:
    True if it looks like Swappy is working correctly.
  """
94 Записывает в sf_pid значение get_surfaceflinger_pid(logcat)
95 Если sf_pid is None
96   Вызывает print("Couldn't find surface flinger pid in logcat")
98 Записывает в trace_data значение get_trace_data(systrace_path)
99 Записывает в soup значение bs4.BeautifulSoup(trace_data, features='html.parser')
100 Записывает в script_tags значение soup.find_all('script', attrs={'class': 'trace-data'})
105 Записывает в trace_tag значение max([(len(tag.string), tag) for tag in script_tags])[1]
106 Записывает в data значение trace_tag.string.split('\n')
107 Записывает в data значение [line.strip() for line in data if line.strip() and line[0] != '#']
117 Если sf_pid is not None
118   Записывает в event_re_str значение ( r' (?P<time>\d+\.\d{6}): tracing_mark_write: C\|' + str(sf_pid) + r'\|SurfaceView - .*\|(?P<value>\d+)')
122 Иначе
123   Записывает в event_re_str значение ( r' (?P<time>\d+\.\d{6}): tracing_mark_write: C\|\d+\|SurfaceView - .*\|(?P<value>\d+)')
125 Записывает в event_re значение re.compile(event_re_str)
127 Записывает в current_time_s значение None
128 Записывает в current_depth значение None
129 Записывает в enqueued_frames значение 0
130 Записывает в total_queuing_time_s значение decimal.Decimal(0)
131 Цикл — for line in data
132   Записывает в match значение event_re.search(line)
133   Если match
134     Записывает в new_time_s значение decimal.Decimal(match.group('time'))
135     Записывает в new_depth значение int(match.group('value'))
136     Если current_depth is not None
137       Если new_depth > current_depth
138         Обновляет enqueued_frames операцией += с new_depth - current_depth
139       Если current_depth > 0
140         Обновляет total_queuing_time_s операцией += с current_depth * (new_time_s - current_time_s)
141     Записывает в current_time_s значение new_time_s
142     Записывает в current_depth значение new_depth
144 Записывает в total_queuing_time_ms значение total_queuing_time_s * 1000
145 Записывает в avg_queue_latency_ms значение total_queuing_time_ms / enqueued_frames
146 Вызывает print(dict( enqueued_frames=enqueued_frames, total_queuing_time_ms=float(total_queuing_time_ms), latency_thr_ms=latency_thr_ms, avg_queue_latency_ms=float(avg_queue_latency_ms)))
151 Возвращает avg_queue_latency_ms < latency_thr_ms
```

<a id="sym-2114901"></a>

## get_surfaceflinger_pid

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/lib_test_swappy.py, строка 153 · function

```
int get_surfaceflinger_pid(logcat: List[bytes])
```

AST · строки 153–183

```
154 Операция — """Obtain the surfaceflinger PID from the logcat.

  All instances of the PID in the file must be the same, or an AssertionError
  will be raised.

  Args:
    logcat: Logcat data.

  Returns:
    surfaceflinger PID number
  """
167 Записывает в sf_pid_re значение re.compile( rb'\d\d-\d\d \d\d:\d\d:\d\d\.\d\d\d: [WIDE]\/SurfaceFlinger\((\d+)\): ')
171 Записывает в sf_pid_2_re значение re.compile(rb'\d\d-\d\d \d\d:\d\d:\d\d\.\d\d\d\s+(\d+)\s+(\d+)\s+[WIDE]\s+SurfaceFlinger')
172 Записывает в sf_pid значение None
173 Цикл — for line in logcat
174   Записывает в match значение sf_pid_re.search(line)
175   Если not match
176     Записывает в match значение sf_pid_2_re.search(line)
177   Если match
178     Записывает в this_pid значение int(match.group(1))
179     Если sf_pid is None
180       Записывает в sf_pid значение this_pid
181     Иначе
182       Операция — assert sf_pid == this_pid
183 Возвращает sf_pid
```

<a id="sym-2114902"></a>

## get_trace_data

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/lib_test_swappy.py, строка 186 · function

```
bytes get_trace_data(systrace_path: str)
```

AST · строки 186–194

```
187 Операция — """Open file and get just the trace data (ignoring HTML data and etc.)."""
188 В контексте — with open(systrace_path, 'rb') as f
189   Записывает в file_data значение f.read()
190 Записывает в start_marker значение b'<!-- BEGIN TRACE -->'
191 Записывает в end_marker значение b'<!-- END TRACE -->'
192 Записывает в start_pos значение file_data.index(start_marker) + len(start_marker)
193 Записывает в end_pos значение file_data.index(end_marker)
194 Возвращает file_data[start_pos:end_pos]
```

<a id="sym-2114903"></a>

## main

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/tools/test_swappy.py, строка 24 · function

```
main()
```

AST · строки 24–54

```
25 Операция — """
  Main function
  """
28 Записывает в parser значение argparse.ArgumentParser(description='Check Swappy logcat and systrace output')
29 Вызывает parser.add_argument('--logcat', type=str, help='logcat file', required=True)
30 Вызывает parser.add_argument('--systrace', type=str, help='systrace file')
31 Вызывает parser.add_argument('--latency_thr_ms', type=float, default=25.0, help='Latency threshold in milliseconds')
33 Вызывает parser.add_argument('--no_frame_stats', action='store_true', help="Don't check frame statistics")
35 Записывает в args значение parser.parse_args()
37 Вызывает print('logcat:', args.logcat)
38 Вызывает print('systrace:', args.systrace)
40 В контексте — with open(args.logcat, 'rb') as logcat_file
41   Записывает в logcat значение logcat_file.readlines()
43 Записывает в swappy_backend значение lib_test_swappy.test_swappy_initialized(logcat)
44 Если not swappy_backend
45   Вызывает sys.exit(RET_CODE_SWAPPY_NOT_ON)
46 Вызывает print("Swappy choreographer backend = %s" % swappy_backend)
48 Если not args.no_frame_stats
49   Если not lib_test_swappy.test_swappy_frame_stats(logcat)
50     Вызывает sys.exit(RET_CODE_SWAPPY_NO_FRAME_STATS)
52 Если args.systrace
53   Если not lib_test_swappy.test_swappy_working(logcat, args.systrace, args.latency_thr_ms)
54     Вызывает sys.exit(RET_CODE_SWAPPY_NOT_WORKING)
```

