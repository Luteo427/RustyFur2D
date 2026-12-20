# Записи 1789001–1790000

[По модулям](README.md) · [Предыдущий том](symbols-1789.md) · [Следующий том](symbols-1791.md)

<a id="sym-1789001"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_sanctions_types.h, строка 104 · prototype

```
EOS_ENUM(EOS_ESanctionAppealReason,EOS_SAR_Invalid=0,EOS_SAR_IncorrectSanction=1,EOS_SAR_CompromisedAccount=2,EOS_SAR_UnfairPunishment=3,EOS_SAR_AppealForForgiveness=4)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Sanction appeal reason codes
```

<a id="sym-1789002"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sanctions_types.h, строка 150 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sanctions_CreatePlayerSanctionAppealCallback,const EOS_Sanctions_CreatePlayerSanctionAppealCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function definition for callbacks passed to EOS_Sanctions_CreatePlayerSanctionAppeal.
@param Data - EOS_Sanctions_CreatePlayerSanctionAppealCallbackInfo containing the output information and result.
```

<a id="sym-1789003"></a>

## EOS_Platform_Tick

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 49 · prototype

```
void EOS_Platform_Tick(EOS_HPlatform Handle)
```

Комментарий исходника

```
Notify the platform instance to do work. This function must be called frequently in order for the services provided by the SDK to properly
function. For tick-based applications, it is usually desirable to call this once per-tick.
```

<a id="sym-1789004"></a>

## EOS_Platform_GetMetricsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 58 · prototype

```
EOS_HMetrics EOS_Platform_GetMetricsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Metrics Interface.
@return EOS_HMetrics handle

@see eos_metrics.h
@see eos_metrics_types.h
```

<a id="sym-1789005"></a>

## EOS_Platform_GetAuthInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 67 · prototype

```
EOS_HAuth EOS_Platform_GetAuthInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Auth Interface.
@return EOS_HAuth handle

@see eos_auth.h
@see eos_auth_types.h
```

<a id="sym-1789006"></a>

## EOS_Platform_GetConnectInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 76 · prototype

```
EOS_HConnect EOS_Platform_GetConnectInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Connect Interface.
@return EOS_HConnect handle

@see eos_connect.h
@see eos_connect_types.h
```

<a id="sym-1789007"></a>

## EOS_Platform_GetEcomInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 85 · prototype

```
EOS_HEcom EOS_Platform_GetEcomInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Ecom Interface.
@return EOS_HEcom handle

@see eos_ecom.h
@see eos_ecom_types.h
```

<a id="sym-1789008"></a>

## EOS_Platform_GetUIInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 94 · prototype

```
EOS_HUI EOS_Platform_GetUIInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the UI Interface.
@return EOS_HUI handle

@see eos_ui.h
@see eos_ui_types.h
```

<a id="sym-1789009"></a>

## EOS_Platform_GetFriendsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 103 · prototype

```
EOS_HFriends EOS_Platform_GetFriendsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Friends Interface.
@return EOS_HFriends handle

@see eos_friends.h
@see eos_friends_types.h
```

<a id="sym-1789010"></a>

## EOS_Platform_GetPresenceInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 112 · prototype

```
EOS_HPresence EOS_Platform_GetPresenceInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Presence Interface.
@return EOS_HPresence handle

@see eos_presence.h
@see eos_presence_types.h
```

<a id="sym-1789011"></a>

## EOS_Platform_GetSessionsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 121 · prototype

```
EOS_HSessions EOS_Platform_GetSessionsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Sessions Interface.
@return EOS_HSessions handle

@see eos_sessions.h
@see eos_sessions_types.h
```

<a id="sym-1789012"></a>

## EOS_Platform_GetLobbyInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 130 · prototype

```
EOS_HLobby EOS_Platform_GetLobbyInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Lobby Interface.
@return EOS_HLobby handle

@see eos_lobby.h
@see eos_lobby_types.h
```

<a id="sym-1789013"></a>

## EOS_Platform_GetUserInfoInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 139 · prototype

```
EOS_HUserInfo EOS_Platform_GetUserInfoInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the UserInfo Interface.
@return EOS_HUserInfo handle

@see eos_userinfo.h
@see eos_userinfo_types.h
```

<a id="sym-1789014"></a>

## EOS_Platform_GetP2PInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 148 · prototype

```
EOS_HP2P EOS_Platform_GetP2PInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Peer-to-Peer Networking Interface.
@return EOS_HP2P handle

@see eos_p2p.h
@see eos_p2p_types.h
```

<a id="sym-1789015"></a>

## EOS_Platform_GetRTCInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 159 · prototype

```
EOS_HRTC EOS_Platform_GetRTCInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Real Time Communications Interface (RTC).
From the RTC interface you can retrieve the handle to the audio interface (RTCAudio), which is a component of RTC.
@return EOS_HRTC handle

@see EOS_RTC_GetAudioInterface
@see eos_rtc.h
@see eos_rtc_types.h
```

<a id="sym-1789016"></a>

## EOS_Platform_GetRTCAdminInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 168 · prototype

```
EOS_HRTCAdmin EOS_Platform_GetRTCAdminInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the RTC Admin interface
@return EOS_HRTCAdmin handle

@see eos_rtc_admin.h
@see eos_rtc_admin_types.h
```

<a id="sym-1789017"></a>

## EOS_Platform_GetPlayerDataStorageInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 177 · prototype

```
EOS_HPlayerDataStorage EOS_Platform_GetPlayerDataStorageInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the PlayerDataStorage Interface.
@return EOS_HPlayerDataStorage handle

@see eos_playerdatastorage.h
@see eos_playerdatastorage_types.h
```

<a id="sym-1789018"></a>

## EOS_Platform_GetTitleStorageInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 186 · prototype

```
EOS_HTitleStorage EOS_Platform_GetTitleStorageInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the TitleStorage Interface.
@return EOS_HTitleStorage handle

@see eos_titlestorage.h
@see eos_titlestorage_types.h
```

<a id="sym-1789019"></a>

## EOS_Platform_GetAchievementsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 195 · prototype

```
EOS_HAchievements EOS_Platform_GetAchievementsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Achievements Interface.
@return EOS_HAchievements handle

@see eos_achievements.h
@see eos_achievements_types.h
```

<a id="sym-1789020"></a>

## EOS_Platform_GetStatsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 204 · prototype

```
EOS_HStats EOS_Platform_GetStatsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Stats Interface.
@return EOS_HStats handle

@see eos_stats.h
@see eos_stats_types.h
```

<a id="sym-1789021"></a>

## EOS_Platform_GetLeaderboardsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 213 · prototype

```
EOS_HLeaderboards EOS_Platform_GetLeaderboardsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Leaderboards Interface.
@return EOS_HLeaderboards handle

@see eos_leaderboards.h
@see eos_leaderboards_types.h
```

<a id="sym-1789022"></a>

## EOS_Platform_GetModsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 222 · prototype

```
EOS_HMods EOS_Platform_GetModsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Mods Interface.
@return EOS_HMods handle

@see eos_mods.h
@see eos_mods_types.h
```

<a id="sym-1789023"></a>

## EOS_Platform_GetAntiCheatClientInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 231 · prototype

```
EOS_HAntiCheatClient EOS_Platform_GetAntiCheatClientInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Anti-Cheat Client Interface.
@return EOS_HAntiCheatClient handle

@see eos_anticheatclient.h
@see eos_anticheatclient_types.h
```

<a id="sym-1789024"></a>

## EOS_Platform_GetAntiCheatServerInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 240 · prototype

```
EOS_HAntiCheatServer EOS_Platform_GetAntiCheatServerInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Anti-Cheat Server Interface.
@return EOS_HAntiCheatServer handle

@see eos_anticheatserver.h
@see eos_anticheatserver_types.h
```

<a id="sym-1789025"></a>

## EOS_Platform_GetProgressionSnapshotInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 249 · prototype

```
EOS_HProgressionSnapshot EOS_Platform_GetProgressionSnapshotInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the ProgressionSnapshot Interface.
@return EOS_HProgressionSnapshot handle

@see eos_progressionsnapshot.h
@see eos_progressionsnapshot_types.h
```

<a id="sym-1789026"></a>

## EOS_Platform_GetReportsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 258 · prototype

```
EOS_HReports EOS_Platform_GetReportsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Reports Interface.
@return EOS_HReports handle

@see eos_reports.h
@see eos_reports_types.h
```

<a id="sym-1789027"></a>

## EOS_Platform_GetSanctionsInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 267 · prototype

```
EOS_HSanctions EOS_Platform_GetSanctionsInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Sanctions Interface.
@return EOS_HSanctions handle

@see eos_sanctions.h
@see eos_sanctions_types.h
```

<a id="sym-1789028"></a>

## EOS_Platform_GetKWSInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 276 · prototype

```
EOS_HKWS EOS_Platform_GetKWSInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Kids Web Service Interface.
@return EOS_HKWS handle

@see eos_kws.h
@see eos_kws_types.h
```

<a id="sym-1789029"></a>

## EOS_Platform_GetCustomInvitesInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 285 · prototype

```
EOS_HCustomInvites EOS_Platform_GetCustomInvitesInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Custom Invites Interface.
@return EOS_HCustomInvites handle

@see eos_custominvites.h
@see eos_custominvites_types.h
```

<a id="sym-1789030"></a>

## EOS_Platform_GetIntegratedPlatformInterface

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 294 · prototype

```
EOS_HIntegratedPlatform EOS_Platform_GetIntegratedPlatformInterface(EOS_HPlatform Handle)
```

Комментарий исходника

```
Get a handle to the Integrated Platform Interface.
@return EOS_HIntegratedPlatform handle

@see eos_integratedplatform.h
@see eos_integratedplatform_types.h
```

<a id="sym-1789031"></a>

## EOS_Platform_GetActiveCountryCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 315 · prototype

```
EOS_EResult EOS_Platform_GetActiveCountryCode(EOS_HPlatform Handle,EOS_EpicAccountId LocalUserId,char * OutBuffer,int32_t * InOutBufferLength)
```

Комментарий исходника

```
This only will return the value set as the override otherwise EOS_NotFound is returned.
This is not currently used for anything internally.

@param LocalUserId The account to use for lookup if no override exists.
@param OutBuffer The buffer into which the character data should be written.  The buffer must be long enough to hold a string of EOS_COUNTRYCODE_MAX_LENGTH.
@param InOutBufferLength The size of the OutBuffer in characters.
                         The input buffer should include enough space to be null-terminated.
                         When the function returns, this parameter will be filled with the length of the string copied into OutBuffer.

@return An EOS_EResult that indicates whether the active country code string was copied into the OutBuffer.
- EOS_Success if the information is available and passed out in OutBuffer
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if there is not an override country code for the user.
- EOS_LimitExceeded - The OutBuffer is not large enough to receive the country code string. InOutBufferLength contains the required minimum length to perform the operation successfully.

@see eos_ecom.h
@see EOS_COUNTRYCODE_MAX_LENGTH
```

<a id="sym-1789032"></a>

## EOS_Platform_GetActiveLocaleCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 337 · prototype

```
EOS_EResult EOS_Platform_GetActiveLocaleCode(EOS_HPlatform Handle,EOS_EpicAccountId LocalUserId,char * OutBuffer,int32_t * InOutBufferLength)
```

Комментарий исходника

```
Get the active locale code that the SDK will send to services which require it.
This returns the override value otherwise it will use the locale code of the given user.
This is used for localization. This follows ISO 639.

@param LocalUserId The account to use for lookup if no override exists.
@param OutBuffer The buffer into which the character data should be written.  The buffer must be long enough to hold a string of EOS_LOCALECODE_MAX_LENGTH.
@param InOutBufferLength The size of the OutBuffer in characters.
                         The input buffer should include enough space to be null-terminated.
                         When the function returns, this parameter will be filled with the length of the string copied into OutBuffer.

@return An EOS_EResult that indicates whether the active locale code string was copied into the OutBuffer.
- EOS_Success if the information is available and passed out in OutBuffer
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if there is neither an override nor an available locale code for the user.
- EOS_LimitExceeded - The OutBuffer is not large enough to receive the locale code string. InOutBufferLength contains the required minimum length to perform the operation successfully.

@see eos_ecom.h
@see EOS_LOCALECODE_MAX_LENGTH
```

<a id="sym-1789033"></a>

## EOS_Platform_GetOverrideCountryCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 356 · prototype

```
EOS_EResult EOS_Platform_GetOverrideCountryCode(EOS_HPlatform Handle,char * OutBuffer,int32_t * InOutBufferLength)
```

Комментарий исходника

```
Get the override country code that the SDK will send to services which require it.
This is not currently used for anything internally.

@param OutBuffer The buffer into which the character data should be written.  The buffer must be long enough to hold a string of EOS_COUNTRYCODE_MAX_LENGTH.
@param InOutBufferLength The size of the OutBuffer in characters.
                         The input buffer should include enough space to be null-terminated.
                         When the function returns, this parameter will be filled with the length of the string copied into OutBuffer.

@return An EOS_EResult that indicates whether the override country code string was copied into the OutBuffer.
- EOS_Success if the information is available and passed out in OutBuffer
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_LimitExceeded - The OutBuffer is not large enough to receive the country code string. InOutBufferLength contains the required minimum length to perform the operation successfully.

@see eos_ecom.h
@see EOS_COUNTRYCODE_MAX_LENGTH
```

<a id="sym-1789034"></a>

## EOS_Platform_GetOverrideLocaleCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 375 · prototype

```
EOS_EResult EOS_Platform_GetOverrideLocaleCode(EOS_HPlatform Handle,char * OutBuffer,int32_t * InOutBufferLength)
```

Комментарий исходника

```
Get the override locale code that the SDK will send to services which require it.
This is used for localization. This follows ISO 639.

@param OutBuffer The buffer into which the character data should be written.  The buffer must be long enough to hold a string of EOS_LOCALECODE_MAX_LENGTH.
@param InOutBufferLength The size of the OutBuffer in characters.
                         The input buffer should include enough space to be null-terminated.
                         When the function returns, this parameter will be filled with the length of the string copied into OutBuffer.

@return An EOS_EResult that indicates whether the override locale code string was copied into the OutBuffer.
- EOS_Success if the information is available and passed out in OutBuffer
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_LimitExceeded - The OutBuffer is not large enough to receive the locale code string. InOutBufferLength contains the required minimum length to perform the operation successfully.

@see eos_ecom.h
@see EOS_LOCALECODE_MAX_LENGTH
```

<a id="sym-1789035"></a>

## EOS_Platform_SetOverrideCountryCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 388 · prototype

```
EOS_EResult EOS_Platform_SetOverrideCountryCode(EOS_HPlatform Handle,const char * NewCountryCode)
```

Комментарий исходника

```
Set the override country code that the SDK will send to services which require it.
This is not currently used for anything internally.

@return An EOS_EResult that indicates whether the override country code string was saved.
- EOS_Success if the country code was overridden
- EOS_InvalidParameters if you pass an invalid country code

@see eos_ecom.h
@see EOS_COUNTRYCODE_MAX_LENGTH
```

<a id="sym-1789036"></a>

## EOS_Platform_SetOverrideLocaleCode

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 401 · prototype

```
EOS_EResult EOS_Platform_SetOverrideLocaleCode(EOS_HPlatform Handle,const char * NewLocaleCode)
```

Комментарий исходника

```
Set the override locale code that the SDK will send to services which require it.
This is used for localization. This follows ISO 639.

@return An EOS_EResult that indicates whether the override locale code string was saved.
- EOS_Success if the locale code was overridden
- EOS_InvalidParameters if you pass an invalid locale code

@see eos_ecom.h
@see EOS_LOCALECODE_MAX_LENGTH
```

<a id="sym-1789037"></a>

## EOS_Platform_CheckForLauncherAndRestart

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 419 · prototype

```
EOS_EResult EOS_Platform_CheckForLauncherAndRestart(EOS_HPlatform Handle)
```

Комментарий исходника

```
Checks if the app was launched through the Epic Games Launcher, and relaunches it through the Epic Games Launcher if it wasn't.

NOTE: During the call to EOS_Platform_Create, the command line that was used to launch the app is inspected, and if it is
recognized as coming from the Epic Games Launcher, an environment variable is set to 1. The name of the environment variable
is defined by EOS_PLATFORM_CHECKFORLAUNCHERANDRESTART_ENV_VAR.

You can force the EOS_Platform_CheckForLauncherAndRestart API to relaunch the title by
explicitly unsetting this environment variable before calling EOS_Platform_CheckForLauncherAndRestart.

@return An EOS_EResult is returned to indicate success or an error.

EOS_Success is returned if the app is being restarted. You should quit your process as soon as possible.
EOS_NoChange is returned if the app was already launched through the Epic Launcher, and no action needs to be taken.
EOS_UnexpectedError is returned if the LauncherCheck module failed to initialize, or the module tried and failed to restart the app.
```

<a id="sym-1789038"></a>

## EOS_Platform_GetDesktopCrossplayStatus

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 441 · prototype

```
EOS_EResult EOS_Platform_GetDesktopCrossplayStatus(EOS_HPlatform Handle,const EOS_Platform_GetDesktopCrossplayStatusOptions * Options,EOS_Platform_DesktopCrossplayStatusInfo * OutDesktopCrossplayStatusInfo)
```

Комментарий исходника

```
Windows only.
Checks that the application is ready to use desktop crossplay functionality, with the necessary prerequisites having been met.

This function verifies that the application was launched through the Bootstrapper application,
the redistributable service has been installed and is running in the background,
and that the overlay has been loaded successfully.

On Windows, the desktop crossplay functionality is required to use Epic accounts login
with applications that are distributed outside the Epic Games Store.

@param Options input structure that specifies the API version.
@param OutDesktopCrossplayStatusInfo output structure to receive the desktop crossplay status information.

@return An EOS_EResult is returned to indicate success or an error.
- EOS_NotImplemented is returned on non-Windows platforms.

@see EOS_Platform_GetDesktopCrossplayStatusOptions
@see EOS_Platform_DesktopCrossplayStatusInfo
```

<a id="sym-1789039"></a>

## EOS_Platform_SetApplicationStatus

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 455 · prototype

```
EOS_EResult EOS_Platform_SetApplicationStatus(EOS_HPlatform Handle,const EOS_EApplicationStatus NewStatus)
```

Комментарий исходника

```
Notify a change in application state.

@note Calling SetApplicationStatus must happen before Tick when foregrounding for the cases where we won't get the background notification.

@param NewStatus The new status for the application.

@return An EOS_EResult that indicates whether we changed the application status successfully.
- EOS_Success if the application was changed successfully.
- EOS_InvalidParameters if the value of NewStatus is invalid.
- EOS_NotImplemented if EOS_AS_BackgroundConstrained or EOS_AS_BackgroundUnconstrained are attempted to be set on platforms that do not have such application states.
```

<a id="sym-1789040"></a>

## EOS_Platform_GetApplicationStatus

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 462 · prototype

```
EOS_EApplicationStatus EOS_Platform_GetApplicationStatus(EOS_HPlatform Handle)
```

Комментарий исходника

```
Retrieves the current application state as told to the SDK by the application.

@return The current application status.
```

<a id="sym-1789041"></a>

## EOS_Platform_SetNetworkStatus

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 473 · prototype

```
EOS_EResult EOS_Platform_SetNetworkStatus(EOS_HPlatform Handle,const EOS_ENetworkStatus NewStatus)
```

Комментарий исходника

```
Notify a change in network state.

@param NewStatus The new network status.

@return An EOS_EResult that indicates whether we changed the network status successfully.
- EOS_Success if the network was changed successfully.
- EOS_InvalidParameters if the value of NewStatus is invalid.
```

<a id="sym-1789042"></a>

## EOS_Platform_GetNetworkStatus

Source/ThirdParty/EOSSDK/SDK/Include/eos_sdk.h, строка 480 · prototype

```
EOS_ENetworkStatus EOS_Platform_GetNetworkStatus(EOS_HPlatform Handle)
```

Комментарий исходника

```
Retrieves the current network state as told to the SDK by the application.

@return The current network status.
```

<a id="sym-1789043"></a>

## EOS_Sessions_CreateSessionModification

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 29 · prototype

```
EOS_EResult EOS_Sessions_CreateSessionModification(EOS_HSessions Handle,const EOS_Sessions_CreateSessionModificationOptions * Options,EOS_HSessionModification * OutSessionModificationHandle)
```

Комментарий исходника

```
Creates a session modification handle (EOS_HSessionModification).  The session modification handle is used to build a new session and can be applied with EOS_Sessions_UpdateSession
The EOS_HSessionModification must be released by calling EOS_SessionModification_Release once it no longer needed.

@param Options Required fields for the creation of a session such as a name, bucketid, and max players
@param OutSessionModificationHandle Pointer to a Session Modification Handle only set if successful
@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if we successfully created the Session Modification Handle pointed at in OutSessionModificationHandle, or an error result if the input data was invalid

@see EOS_Sessions_CreateSessionModificationOptions
@see EOS_SessionModification_Release
@see EOS_Sessions_UpdateSession
@see EOS_HSessionModification
```

<a id="sym-1789044"></a>

## EOS_Sessions_UpdateSessionModification

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 46 · prototype

```
EOS_EResult EOS_Sessions_UpdateSessionModification(EOS_HSessions Handle,const EOS_Sessions_UpdateSessionModificationOptions * Options,EOS_HSessionModification * OutSessionModificationHandle)
```

Комментарий исходника

```
Creates a session modification handle (EOS_HSessionModification). The session modification handle is used to modify an existing session and can be applied with EOS_Sessions_UpdateSession.
The EOS_HSessionModification must be released by calling EOS_SessionModification_Release once it is no longer needed.

@param Options Required fields such as session name
@param OutSessionModificationHandle Pointer to a Session Modification Handle only set if successful
@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if we successfully created the Session Modification Handle pointed at in OutSessionModificationHandle, or an error result if the input data was invalid

@see EOS_Sessions_UpdateSessionModificationOptions
@see EOS_SessionModification_Release
@see EOS_Sessions_UpdateSession
@see EOS_HSessionModification
```

<a id="sym-1789045"></a>

## EOS_Sessions_UpdateSession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 58 · prototype

```
void EOS_Sessions_UpdateSession(EOS_HSessions Handle,const EOS_Sessions_UpdateSessionOptions * Options,void * ClientData,const EOS_Sessions_OnUpdateSessionCallback CompletionDelegate)
```

Комментарий исходника

```
Update a session given a session modification handle created by EOS_Sessions_CreateSessionModification or EOS_Sessions_UpdateSessionModification

@param Options Structure containing information about the session to be updated
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the update operation completes, either successfully or in error

@see EOS_Sessions_UpdateSessionOptions
@see EOS_Sessions_OnUpdateSessionCallback
```

<a id="sym-1789046"></a>

## EOS_Sessions_DestroySession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 70 · prototype

```
void EOS_Sessions_DestroySession(EOS_HSessions Handle,const EOS_Sessions_DestroySessionOptions * Options,void * ClientData,const EOS_Sessions_OnDestroySessionCallback CompletionDelegate)
```

Комментарий исходника

```
Destroy a session given a session name

@param Options Structure containing information about the session to be destroyed
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the destroy operation completes, either successfully or in error

@see EOS_Sessions_DestroySessionOptions
@see EOS_Sessions_OnDestroySessionCallback
```

<a id="sym-1789047"></a>

## EOS_Sessions_JoinSession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 82 · prototype

```
void EOS_Sessions_JoinSession(EOS_HSessions Handle,const EOS_Sessions_JoinSessionOptions * Options,void * ClientData,const EOS_Sessions_OnJoinSessionCallback CompletionDelegate)
```

Комментарий исходника

```
Join a session, creating a local session under a given session name.  Backend will validate various conditions to make sure it is possible to join the session.

@param Options Structure containing information about the session to be joined
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the join operation completes, either successfully or in error

@see EOS_Sessions_JoinSessionOptions
@see EOS_Sessions_OnJoinSessionCallback
```

<a id="sym-1789048"></a>

## EOS_Sessions_StartSession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 94 · prototype

```
void EOS_Sessions_StartSession(EOS_HSessions Handle,const EOS_Sessions_StartSessionOptions * Options,void * ClientData,const EOS_Sessions_OnStartSessionCallback CompletionDelegate)
```

Комментарий исходника

```
Mark a session as started, making it unable to find if session properties indicate "join in progress" is not available

@param Options Structure containing information about the session to be started
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the start operation completes, either successfully or in error

@see EOS_Sessions_StartSessionOptions
@see EOS_Sessions_OnStartSessionCallback
```

<a id="sym-1789049"></a>

## EOS_Sessions_EndSession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 106 · prototype

```
void EOS_Sessions_EndSession(EOS_HSessions Handle,const EOS_Sessions_EndSessionOptions * Options,void * ClientData,const EOS_Sessions_OnEndSessionCallback CompletionDelegate)
```

Комментарий исходника

```
Mark a session as ended, making it available to find if "join in progress" was disabled.  The session may be started again if desired

@param Options Structure containing information about the session to be ended
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the end operation completes, either successfully or in error

@see EOS_Sessions_EndSessionOptions
@see EOS_Sessions_OnEndSessionCallback
```

<a id="sym-1789050"></a>

## EOS_Sessions_RegisterPlayers

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 118 · prototype

```
void EOS_Sessions_RegisterPlayers(EOS_HSessions Handle,const EOS_Sessions_RegisterPlayersOptions * Options,void * ClientData,const EOS_Sessions_OnRegisterPlayersCallback CompletionDelegate)
```

Комментарий исходника

```
Register a group of players with the session, allowing them to invite others or otherwise indicate they are part of the session for determining a full session

@param Options Structure containing information about the session and players to be registered
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the registration operation completes, either successfully or in error

@see EOS_Sessions_RegisterPlayersOptions
@see EOS_Sessions_OnRegisterPlayersCallback
```

<a id="sym-1789051"></a>

## EOS_Sessions_UnregisterPlayers

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 130 · prototype

```
void EOS_Sessions_UnregisterPlayers(EOS_HSessions Handle,const EOS_Sessions_UnregisterPlayersOptions * Options,void * ClientData,const EOS_Sessions_OnUnregisterPlayersCallback CompletionDelegate)
```

Комментарий исходника

```
Unregister a group of players with the session, freeing up space for others to join

@param Options Structure containing information about the session and players to be unregistered
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the unregistration operation completes, either successfully or in error

@see EOS_Sessions_UnregisterPlayersOptions
@see EOS_Sessions_OnUnregisterPlayersCallback
```

<a id="sym-1789052"></a>

## EOS_Sessions_SendInvite

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 142 · prototype

```
void EOS_Sessions_SendInvite(EOS_HSessions Handle,const EOS_Sessions_SendInviteOptions * Options,void * ClientData,const EOS_Sessions_OnSendInviteCallback CompletionDelegate)
```

Комментарий исходника

```
Send an invite to another player.  User must have created the session or be registered in the session or else the call will fail

@param Options Structure containing information about the session and player to invite
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the send invite operation completes, either successfully or in error

@see EOS_Sessions_SendInviteOptions
@see EOS_Sessions_OnSendInviteCallback
```

<a id="sym-1789053"></a>

## EOS_Sessions_RejectInvite

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 154 · prototype

```
void EOS_Sessions_RejectInvite(EOS_HSessions Handle,const EOS_Sessions_RejectInviteOptions * Options,void * ClientData,const EOS_Sessions_OnRejectInviteCallback CompletionDelegate)
```

Комментарий исходника

```
Reject an invite from another player.

@param Options Structure containing information about the invite to reject
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the reject invite operation completes, either successfully or in error

@see EOS_Sessions_RejectInviteOptions
@see EOS_Sessions_OnRejectInviteCallback
```

<a id="sym-1789054"></a>

## EOS_Sessions_QueryInvites

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 166 · prototype

```
void EOS_Sessions_QueryInvites(EOS_HSessions Handle,const EOS_Sessions_QueryInvitesOptions * Options,void * ClientData,const EOS_Sessions_OnQueryInvitesCallback CompletionDelegate)
```

Комментарий исходника

```
Retrieve all existing invites for a single user

@param Options Structure containing information about the invites to query
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the query invites operation completes, either successfully or in error

@see EOS_Sessions_QueryInvitesOptions
@see EOS_Sessions_OnQueryInvitesCallback
```

<a id="sym-1789055"></a>

## EOS_Sessions_GetInviteCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 177 · prototype

```
uint32_t EOS_Sessions_GetInviteCount(EOS_HSessions Handle,const EOS_Sessions_GetInviteCountOptions * Options)
```

Комментарий исходника

```
Get the number of known invites for a given user

@param Options the Options associated with retrieving the current invite count

@return number of known invites for a given user or 0 if there is an error

@see EOS_Sessions_GetInviteCountOptions
```

<a id="sym-1789056"></a>

## EOS_Sessions_GetInviteIdByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 194 · prototype

```
EOS_EResult EOS_Sessions_GetInviteIdByIndex(EOS_HSessions Handle,const EOS_Sessions_GetInviteIdByIndexOptions * Options,char * OutBuffer,int32_t * InOutBufferLength)
```

Комментарий исходника

```
Retrieve an invite ID from a list of active invites for a given user

@param Options Structure containing the input parameters

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the input is valid and an invite ID was returned
- EOS_InvalidParameters if any of the options are incorrect
- EOS_NotFound if the invite doesn't exist

@see EOS_Sessions_GetInviteIdByIndexOptions
@see EOS_Sessions_GetInviteCount
@see EOS_Sessions_CopySessionHandleByInviteId
```

<a id="sym-1789057"></a>

## EOS_Sessions_CreateSessionSearch

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 213 · prototype

```
EOS_EResult EOS_Sessions_CreateSessionSearch(EOS_HSessions Handle,const EOS_Sessions_CreateSessionSearchOptions * Options,EOS_HSessionSearch * OutSessionSearchHandle)
```

Комментарий исходника

```
Create a session search handle.  This handle may be modified to include various search parameters.
Searching is possible in three methods, all mutually exclusive
- set the session ID to find a specific session
- set the target user ID to find a specific user
- set session parameters to find an array of sessions that match the search criteria

@param Options Structure containing required parameters such as the maximum number of search results
@param OutSessionSearchHandle The new search handle or null if there was an error creating the search handle

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the search creation completes successfully
- EOS_InvalidParameters if any of the options are incorrect

@see EOS_Sessions_CreateSessionSearchOptions
```

<a id="sym-1789058"></a>

## EOS_Sessions_CopyActiveSessionHandle

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 230 · prototype

```
EOS_EResult EOS_Sessions_CopyActiveSessionHandle(EOS_HSessions Handle,const EOS_Sessions_CopyActiveSessionHandleOptions * Options,EOS_HActiveSession * OutSessionHandle)
```

Комментарий исходника

```
Create a handle to an existing active session.

@param Options Structure containing information about the active session to retrieve
@param OutSessionHandle The new active session handle or null if there was an error

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the session handle was created successfully
- EOS_InvalidParameters if any of the options are incorrect
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the active session doesn't exist

@see EOS_Sessions_CopyActiveSessionHandleOptions
```

<a id="sym-1789059"></a>

## EOS_Sessions_AddNotifySessionInviteReceived

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 245 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifySessionInviteReceived(EOS_HSessions Handle,const EOS_Sessions_AddNotifySessionInviteReceivedOptions * Options,void * ClientData,const EOS_Sessions_OnSessionInviteReceivedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive session invites.
@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifySessionInviteReceived when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the session invite notification
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param NotificationFn A callback that is fired when a session invite for a user has been received

@return handle representing the registered callback

@see EOS_Sessions_AddNotifySessionInviteReceivedOptions
@see EOS_Sessions_OnSessionInviteReceivedCallback
```

<a id="sym-1789060"></a>

## EOS_Sessions_RemoveNotifySessionInviteReceived

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 252 · prototype

```
void EOS_Sessions_RemoveNotifySessionInviteReceived(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving session invites.

@param InId Handle representing the registered callback
```

<a id="sym-1789061"></a>

## EOS_Sessions_AddNotifySessionInviteAccepted

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 267 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifySessionInviteAccepted(EOS_HSessions Handle,const EOS_Sessions_AddNotifySessionInviteAcceptedOptions * Options,void * ClientData,const EOS_Sessions_OnSessionInviteAcceptedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications when a user accepts a session invite via the social overlay.
@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifySessionInviteAccepted when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param NotificationFn A callback that is fired when a a notification is received.

@return handle representing the registered callback

@see EOS_Sessions_AddNotifySessionInviteAcceptedOptions
@see EOS_Sessions_OnSessionInviteAcceptedCallback
```

<a id="sym-1789062"></a>

## EOS_Sessions_RemoveNotifySessionInviteAccepted

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 274 · prototype

```
void EOS_Sessions_RemoveNotifySessionInviteAccepted(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving notifications when a user accepts a session invite via the social overlay.

@param InId Handle representing the registered callback
```

<a id="sym-1789063"></a>

## EOS_Sessions_AddNotifySessionInviteRejected

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 289 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifySessionInviteRejected(EOS_HSessions Handle,const EOS_Sessions_AddNotifySessionInviteRejectedOptions * Options,void * ClientData,const EOS_Sessions_OnSessionInviteRejectedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications when a user rejects a session invite.
@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifySessionInviteRejected when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param NotificationFn A callback that is fired when a notification is received.

@return handle representing the registered callback

@see EOS_Sessions_AddNotifySessionInviteRejectedOptions
@see EOS_Sessions_OnSessionInviteRejectedCallback
```

<a id="sym-1789064"></a>

## EOS_Sessions_RemoveNotifySessionInviteRejected

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 296 · prototype

```
void EOS_Sessions_RemoveNotifySessionInviteRejected(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving notifications when a user rejects a session invite via the social overlay.

@param InId Handle representing the registered callback
```

<a id="sym-1789065"></a>

## EOS_Sessions_AddNotifyJoinSessionAccepted

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 311 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifyJoinSessionAccepted(EOS_HSessions Handle,const EOS_Sessions_AddNotifyJoinSessionAcceptedOptions * Options,void * ClientData,const EOS_Sessions_OnJoinSessionAcceptedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications when a user accepts a session join game via the social overlay.
@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifyJoinSessionAccepted when you no longer wish to have your NotificationHandler called

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param NotificationFn A callback that is fired when a notification is received.

@return handle representing the registered callback

@see EOS_Sessions_AddNotifyJoinSessionAcceptedOptions
@see EOS_Sessions_OnJoinSessionAcceptedCallback
```

<a id="sym-1789066"></a>

## EOS_Sessions_RemoveNotifyJoinSessionAccepted

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 318 · prototype

```
void EOS_Sessions_RemoveNotifyJoinSessionAccepted(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving notifications when a user accepts a session join game via the social overlay.

@param InId Handle representing the registered callback
```

<a id="sym-1789067"></a>

## EOS_Sessions_CopySessionHandleByInviteId

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 338 · prototype

```
EOS_EResult EOS_Sessions_CopySessionHandleByInviteId(EOS_HSessions Handle,const EOS_Sessions_CopySessionHandleByInviteIdOptions * Options,EOS_HSessionDetails * OutSessionHandle)
```

Комментарий исходника

```
EOS_Sessions_CopySessionHandleByInviteId is used to immediately retrieve a handle to the session information from after notification of an invite
If the call returns an EOS_Success result, the out parameter, OutSessionHandle, must be passed to EOS_SessionDetails_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionHandle out parameter used to receive the session handle

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionHandle
- EOS_InvalidParameters if you pass an invalid invite ID or a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the invite ID cannot be found

@see EOS_Sessions_CopySessionHandleByInviteIdOptions
@see EOS_HSessionDetails
@see EOS_SessionDetails_Release
```

<a id="sym-1789068"></a>

## EOS_Sessions_CopySessionHandleByUiEventId

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 358 · prototype

```
EOS_EResult EOS_Sessions_CopySessionHandleByUiEventId(EOS_HSessions Handle,const EOS_Sessions_CopySessionHandleByUiEventIdOptions * Options,EOS_HSessionDetails * OutSessionHandle)
```

Комментарий исходника

```
EOS_Sessions_CopySessionHandleByUiEventId is used to immediately retrieve a handle to the session information from after notification of a join game event.
If the call returns an EOS_Success result, the out parameter, OutSessionHandle, must be passed to EOS_SessionDetails_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionHandle out parameter used to receive the session handle

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionHandle
- EOS_InvalidParameters if you pass an invalid invite ID or a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the invite ID cannot be found

@see EOS_Sessions_CopySessionHandleByUiEventIdOptions
@see EOS_HSessionDetails
@see EOS_SessionDetails_Release
```

<a id="sym-1789069"></a>

## EOS_Sessions_CopySessionHandleForPresence

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 378 · prototype

```
EOS_EResult EOS_Sessions_CopySessionHandleForPresence(EOS_HSessions Handle,const EOS_Sessions_CopySessionHandleForPresenceOptions * Options,EOS_HSessionDetails * OutSessionHandle)
```

Комментарий исходника

```
EOS_Sessions_CopySessionHandleForPresence is used to immediately retrieve a handle to the session information which was marked with bPresenceEnabled on create or join.
If the call returns an EOS_Success result, the out parameter, OutSessionHandle, must be passed to EOS_SessionDetails_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionHandle out parameter used to receive the session handle

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionHandle
- EOS_InvalidParameters if you pass an invalid invite ID or a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if there is no session with bPresenceEnabled

@see EOS_Sessions_CopySessionHandleForPresenceOptions
@see EOS_HSessionDetails
@see EOS_SessionDetails_Release
```

<a id="sym-1789070"></a>

## EOS_Sessions_IsUserInSession

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 396 · prototype

```
EOS_EResult EOS_Sessions_IsUserInSession(EOS_HSessions Handle,const EOS_Sessions_IsUserInSessionOptions * Options)
```

Комментарий исходника

```
EOS_Sessions_IsUserInSession returns whether or not a given user can be found in a specified session

@param Options Structure containing the input parameters

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the user is found in the specified session
- EOS_NotFound if the user is not found in the specified session
- EOS_InvalidParameters if you pass an invalid invite ID or a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_Invalid_ProductUserID if an invalid target user is specified
- EOS_Sessions_InvalidSession if the session specified is invalid

@see EOS_Sessions_IsUserInSessionOptions
```

<a id="sym-1789071"></a>

## EOS_Sessions_DumpSessionState

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 411 · prototype

```
EOS_EResult EOS_Sessions_DumpSessionState(EOS_HSessions Handle,const EOS_Sessions_DumpSessionStateOptions * Options)
```

Комментарий исходника

```
Dump the contents of active sessions that exist locally to the log output, purely for debug purposes

@param Options Options related to dumping session state such as the session name

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the output operation completes successfully
- EOS_NotFound if the session specified does not exist
- EOS_InvalidParameters if any of the options are incorrect

@see EOS_Sessions_DumpSessionStateOptions
```

<a id="sym-1789072"></a>

## EOS_Sessions_AddNotifyLeaveSessionRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 427 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifyLeaveSessionRequested(EOS_HSessions Handle,const EOS_Sessions_AddNotifyLeaveSessionRequestedOptions * Options,void * ClientData,const EOS_Sessions_OnLeaveSessionRequestedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications about leave session requests performed by local user via the overlay.
When user requests to leave the session in the social overlay, the SDK does not automatically leave the session, it is up to the game to perform any necessary cleanup and call the EOS_Sessions_DestroySession method using the SessionName sent in the notification function.
@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifyLeaveSessionRequested when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param NotificationFn A callback that is fired when a notification is received.

@return handle representing the registered callback

@see EOS_Sessions_AddNotifyLeaveSessionRequestedOptions
@see EOS_Sessions_OnLeaveSessionRequestedCallback
```

<a id="sym-1789073"></a>

## EOS_Sessions_RemoveNotifyLeaveSessionRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 434 · prototype

```
void EOS_Sessions_RemoveNotifyLeaveSessionRequested(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving notifications when a user performs a leave lobby action via the overlay.

@param InId Handle representing the registered callback
```

<a id="sym-1789074"></a>

## EOS_Sessions_AddNotifySendSessionNativeInviteRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 456 · prototype

```
EOS_NotificationId EOS_Sessions_AddNotifySendSessionNativeInviteRequested(EOS_HSessions Handle,const EOS_Sessions_AddNotifySendSessionNativeInviteRequestedOptions * Options,void * ClientData,const EOS_Sessions_OnSendSessionNativeInviteRequestedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications about a session "INVITE" performed by a local user via the overlay.
This is only needed when a configured integrated platform has EOS_IPMF_DisableSDKManagedSessions set.  The EOS SDK will
then use the state of EOS_IPMF_PreferEOSIdentity and EOS_IPMF_PreferIntegratedIdentity to determine when the NotificationFn is
called.

@note If the returned NotificationId is valid, you must call EOS_Sessions_RemoveNotifySendSessionNativeInviteRequested when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param NotificationFn A callback that is fired when a notification is received.

@return handle representing the registered callback

@see EOS_Sessions_AddNotifySendSessionNativeInviteRequestedOptions
@see EOS_Sessions_OnSendSessionNativeInviteRequestedCallback
@see EOS_IPMF_DisableSDKManagedSessions
@see EOS_IPMF_PreferEOSIdentity
@see EOS_IPMF_PreferIntegratedIdentity
```

<a id="sym-1789075"></a>

## EOS_Sessions_RemoveNotifySendSessionNativeInviteRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 463 · prototype

```
void EOS_Sessions_RemoveNotifySendSessionNativeInviteRequested(EOS_HSessions Handle,EOS_NotificationId InId)
```

Комментарий исходника

```
Unregister from receiving notifications when a user requests a send invite via the overlay.

@param InId Handle representing the registered callback
```

<a id="sym-1789076"></a>

## EOS_SessionModification_SetBucketId

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 486 · prototype

```
EOS_EResult EOS_SessionModification_SetBucketId(EOS_HSessionModification Handle,const EOS_SessionModification_SetBucketIdOptions * Options)
```

Комментарий исходника

```
Set the bucket ID associated with this session.
Values such as region, game mode, etc can be combined here depending on game need.
Setting this is strongly recommended to improve search performance.

@param Options Options associated with the bucket ID of the session

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_InvalidParameters if the bucket ID is invalid or null
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetBucketIdOptions
```

<a id="sym-1789077"></a>

## EOS_SessionModification_SetHostAddress

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 505 · prototype

```
EOS_EResult EOS_SessionModification_SetHostAddress(EOS_HSessionModification Handle,const EOS_SessionModification_SetHostAddressOptions * Options)
```

Комментарий исходника

```
Set the host address associated with this session
Setting this is optional, if the value is not set the SDK will fill the value in from the service.
It is useful to set if other addressing mechanisms are desired or if LAN addresses are preferred during development

@note No validation of this value occurs to allow for flexibility in addressing methods

@param Options Options associated with the host address of the session

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_InvalidParameters if the host ID is an empty string
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetHostAddressOptions
```

<a id="sym-1789078"></a>

## EOS_SessionModification_SetPermissionLevel

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 520 · prototype

```
EOS_EResult EOS_SessionModification_SetPermissionLevel(EOS_HSessionModification Handle,const EOS_SessionModification_SetPermissionLevelOptions * Options)
```

Комментарий исходника

```
Set the session permissions associated with this session.
The permissions range from "public" to "invite only" and are described by EOS_EOnlineSessionPermissionLevel

@param Options Options associated with the permission level of the session

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetPermissionLevelOptions
```

<a id="sym-1789079"></a>

## EOS_SessionModification_SetJoinInProgressAllowed

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 535 · prototype

```
EOS_EResult EOS_SessionModification_SetJoinInProgressAllowed(EOS_HSessionModification Handle,const EOS_SessionModification_SetJoinInProgressAllowedOptions * Options)
```

Комментарий исходника

```
Set whether or not join in progress is allowed
Once a session is started, it will no longer be visible to search queries unless this flag is set or the session returns to the pending or ended state

@param Options Options associated with setting the join in progress state the session

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetJoinInProgressAllowedOptions
```

<a id="sym-1789080"></a>

## EOS_SessionModification_SetMaxPlayers

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 550 · prototype

```
EOS_EResult EOS_SessionModification_SetMaxPlayers(EOS_HSessionModification Handle,const EOS_SessionModification_SetMaxPlayersOptions * Options)
```

Комментарий исходника

```
Set the maximum number of players allowed in this session.
When updating the session, it is not possible to reduce this number below the current number of existing players

@param Options Options associated with max number of players in this session

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetMaxPlayersOptions
```

<a id="sym-1789081"></a>

## EOS_SessionModification_SetInvitesAllowed

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 565 · prototype

```
EOS_EResult EOS_SessionModification_SetInvitesAllowed(EOS_HSessionModification Handle,const EOS_SessionModification_SetInvitesAllowedOptions * Options)
```

Комментарий исходника

```
Allows enabling or disabling invites for this session.
The session will also need to have `bPresenceEnabled` true.

@param Options Options associated with invites allowed flag for this session.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_SetInvitesAllowedOptions
```

<a id="sym-1789082"></a>

## EOS_SessionModification_SetAllowedPlatformIds

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 580 · prototype

```
EOS_EResult EOS_SessionModification_SetAllowedPlatformIds(EOS_HSessionModification Handle,const EOS_SessionModification_SetAllowedPlatformIdsOptions * Options)
```

Комментарий исходника

```
Set the Allowed Platform IDs for the session.

@param Options Options associated with allowed Platform IDs for this session.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_InvalidParameters if the attribution is missing information or otherwise invalid

@see EOS_SessionModification_SetAllowedPlatformIdsOptions
```

<a id="sym-1789083"></a>

## EOS_SessionModification_AddAttribute

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 597 · prototype

```
EOS_EResult EOS_SessionModification_AddAttribute(EOS_HSessionModification Handle,const EOS_SessionModification_AddAttributeOptions * Options)
```

Комментарий исходника

```
Associate an attribute with this session
An attribute is something that may or may not be advertised with the session.
If advertised, it can be queried for in a search, otherwise the data remains local to the client

@param Options Options to set the attribute and its advertised state

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this parameter was successful
- EOS_InvalidParameters if the attribution is missing information or otherwise invalid
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_AddAttributeOptions
```

<a id="sym-1789084"></a>

## EOS_SessionModification_RemoveAttribute

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 612 · prototype

```
EOS_EResult EOS_SessionModification_RemoveAttribute(EOS_HSessionModification Handle,const EOS_SessionModification_RemoveAttributeOptions * Options)
```

Комментарий исходника

```
Remove an attribute from this session

@param Options Specify the key of the attribute to remove

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if removing this parameter was successful
- EOS_InvalidParameters if the key is null or empty
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionModification_RemoveAttributeOptions
```

<a id="sym-1789085"></a>

## EOS_ActiveSession_CopyInfo

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 635 · prototype

```
EOS_EResult EOS_ActiveSession_CopyInfo(EOS_HActiveSession Handle,const EOS_ActiveSession_CopyInfoOptions * Options,EOS_ActiveSession_Info ** OutActiveSessionInfo)
```

Комментарий исходника

```
EOS_ActiveSession_CopyInfo is used to immediately retrieve a copy of active session information
If the call returns an EOS_Success result, the out parameter, OutActiveSessionInfo, must be passed to EOS_ActiveSession_Info_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutActiveSessionInfo Out parameter used to receive the EOS_ActiveSession_Info structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutActiveSessionInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_ActiveSession_Info
@see EOS_ActiveSession_CopyInfoOptions
@see EOS_ActiveSession_Info_Release
```

<a id="sym-1789086"></a>

## EOS_ActiveSession_GetRegisteredPlayerCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 646 · prototype

```
uint32_t EOS_ActiveSession_GetRegisteredPlayerCount(EOS_HActiveSession Handle,const EOS_ActiveSession_GetRegisteredPlayerCountOptions * Options)
```

Комментарий исходника

```
Get the number of registered players associated with this active session

@param Options the Options associated with retrieving the registered player count

@return number of registered players in the active session or 0 if there is an error

@see EOS_ActiveSession_GetRegisteredPlayerCountOptions
```

<a id="sym-1789087"></a>

## EOS_ActiveSession_GetRegisteredPlayerByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 658 · prototype

```
EOS_ProductUserId EOS_ActiveSession_GetRegisteredPlayerByIndex(EOS_HActiveSession Handle,const EOS_ActiveSession_GetRegisteredPlayerByIndexOptions * Options)
```

Комментарий исходника

```
EOS_ActiveSession_GetRegisteredPlayerByIndex is used to immediately retrieve individual players registered with the active session.

@param Options Structure containing the input parameters

@return the product user ID for the registered player at a given index or null if that index is invalid

@see EOS_ActiveSession_GetRegisteredPlayerCount
@see EOS_ActiveSession_GetRegisteredPlayerByIndexOptions
```

<a id="sym-1789088"></a>

## EOS_SessionDetails_CopyInfo

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 683 · prototype

```
EOS_EResult EOS_SessionDetails_CopyInfo(EOS_HSessionDetails Handle,const EOS_SessionDetails_CopyInfoOptions * Options,EOS_SessionDetails_Info ** OutSessionInfo)
```

Комментарий исходника

```
EOS_SessionDetails_CopyInfo is used to immediately retrieve a copy of session information from a given source such as a active session or a search result.
If the call returns an EOS_Success result, the out parameter, OutSessionInfo, must be passed to EOS_SessionDetails_Info_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionInfo Out parameter used to receive the EOS_SessionDetails_Info structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionDetails_Info
@see EOS_SessionDetails_CopyInfoOptions
@see EOS_SessionDetails_Info_Release
```

<a id="sym-1789089"></a>

## EOS_SessionDetails_GetSessionAttributeCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 694 · prototype

```
uint32_t EOS_SessionDetails_GetSessionAttributeCount(EOS_HSessionDetails Handle,const EOS_SessionDetails_GetSessionAttributeCountOptions * Options)
```

Комментарий исходника

```
Get the number of attributes associated with this session

@param Options the Options associated with retrieving the attribute count

@return number of attributes on the session or 0 if there is an error

@see EOS_SessionDetails_GetSessionAttributeCountOptions
```

<a id="sym-1789090"></a>

## EOS_SessionDetails_CopySessionAttributeByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 713 · prototype

```
EOS_EResult EOS_SessionDetails_CopySessionAttributeByIndex(EOS_HSessionDetails Handle,const EOS_SessionDetails_CopySessionAttributeByIndexOptions * Options,EOS_SessionDetails_Attribute ** OutSessionAttribute)
```

Комментарий исходника

```
EOS_SessionDetails_CopySessionAttributeByIndex is used to immediately retrieve a copy of session attribution from a given source such as a active session or a search result.
If the call returns an EOS_Success result, the out parameter, OutSessionAttribute, must be passed to EOS_SessionDetails_Attribute_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionAttribute Out parameter used to receive the EOS_SessionDetails_Attribute structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionAttribute
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionDetails_Attribute
@see EOS_SessionDetails_CopySessionAttributeByIndexOptions
@see EOS_SessionDetails_Attribute_Release
```

<a id="sym-1789091"></a>

## EOS_SessionDetails_CopySessionAttributeByKey

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 732 · prototype

```
EOS_EResult EOS_SessionDetails_CopySessionAttributeByKey(EOS_HSessionDetails Handle,const EOS_SessionDetails_CopySessionAttributeByKeyOptions * Options,EOS_SessionDetails_Attribute ** OutSessionAttribute)
```

Комментарий исходника

```
EOS_SessionDetails_CopySessionAttributeByKey is used to immediately retrieve a copy of session attribution from a given source such as a active session or a search result.
If the call returns an EOS_Success result, the out parameter, OutSessionAttribute, must be passed to EOS_SessionDetails_Attribute_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionAttribute Out parameter used to receive the EOS_SessionDetails_Attribute structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionAttribute
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionDetails_Attribute
@see EOS_SessionDetails_CopySessionAttributeByKeyOptions
@see EOS_SessionDetails_Attribute_Release
```

<a id="sym-1789092"></a>

## EOS_SessionSearch_SetSessionId

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 752 · prototype

```
EOS_EResult EOS_SessionSearch_SetSessionId(EOS_HSessionSearch Handle,const EOS_SessionSearch_SetSessionIdOptions * Options)
```

Комментарий исходника

```
Set a session ID to find and will return at most one search result.  Setting TargetUserId or SearchParameters will result in EOS_SessionSearch_Find failing

@param Options A specific session ID for which to search

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this session ID was successful
- EOS_InvalidParameters if the session ID is invalid or null
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_SetSessionIdOptions
```

<a id="sym-1789093"></a>

## EOS_SessionSearch_SetTargetUserId

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 768 · prototype

```
EOS_EResult EOS_SessionSearch_SetTargetUserId(EOS_HSessionSearch Handle,const EOS_SessionSearch_SetTargetUserIdOptions * Options)
```

Комментарий исходника

```
Set a target user ID to find and will return at most one search result.  Setting SessionId or SearchParameters will result in EOS_SessionSearch_Find failing
@note a search result will only be found if this user is in a public session

@param Options a specific target user ID to find

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this target user ID was successful
- EOS_InvalidParameters if the target user ID is invalid or null
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_SetTargetUserIdOptions
```

<a id="sym-1789094"></a>

## EOS_SessionSearch_SetParameter

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 785 · prototype

```
EOS_EResult EOS_SessionSearch_SetParameter(EOS_HSessionSearch Handle,const EOS_SessionSearch_SetParameterOptions * Options)
```

Комментарий исходника

```
Add a parameter to an array of search criteria combined via an implicit AND operator.  Setting SessionId or TargetUserId will result in EOS_SessionSearch_Find failing

@param Options a search parameter and its comparison op

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting this search parameter was successful
- EOS_InvalidParameters if the search criteria is invalid or null
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_SetParameterOptions
@see EOS_Sessions_AttributeData
@see EOS_EComparisonOp
```

<a id="sym-1789095"></a>

## EOS_SessionSearch_RemoveParameter

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 801 · prototype

```
EOS_EResult EOS_SessionSearch_RemoveParameter(EOS_HSessionSearch Handle,const EOS_SessionSearch_RemoveParameterOptions * Options)
```

Комментарий исходника

```
Remove a parameter from the array of search criteria.

@params Options a search parameter key name to remove

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if removing this search parameter was successful
- EOS_InvalidParameters if the search key is invalid or null
- EOS_NotFound if the parameter was not a part of the search criteria
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_RemoveParameterOptions
```

<a id="sym-1789096"></a>

## EOS_SessionSearch_SetMaxResults

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 816 · prototype

```
EOS_EResult EOS_SessionSearch_SetMaxResults(EOS_HSessionSearch Handle,const EOS_SessionSearch_SetMaxResultsOptions * Options)
```

Комментарий исходника

```
Set the maximum number of search results to return in the query, can't be more than EOS_SESSIONS_MAX_SEARCH_RESULTS

@param Options maximum number of search results to return in the query

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if setting the max results was successful
- EOS_InvalidParameters if the number of results requested is invalid
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_SetMaxResultsOptions
```

<a id="sym-1789097"></a>

## EOS_SessionSearch_Find

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 829 · prototype

```
void EOS_SessionSearch_Find(EOS_HSessionSearch Handle,const EOS_SessionSearch_FindOptions * Options,void * ClientData,const EOS_SessionSearch_OnFindCallback CompletionDelegate)
```

Комментарий исходника

```
Find sessions matching the search criteria setup via this session search handle.
When the operation completes, this handle will have the search results that can be parsed

@param Options Structure containing information about the search criteria to use
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate A callback that is fired when the search operation completes, either successfully or in error

@see EOS_SessionSearch_FindOptions
@see EOS_SessionSearch_OnFindCallback
```

<a id="sym-1789098"></a>

## EOS_SessionSearch_GetSearchResultCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 840 · prototype

```
uint32_t EOS_SessionSearch_GetSearchResultCount(EOS_HSessionSearch Handle,const EOS_SessionSearch_GetSearchResultCountOptions * Options)
```

Комментарий исходника

```
Get the number of search results found by the search parameters in this search

@param Options Options associated with the search count

@return return the number of search results found by the query or 0 if search is not complete

@see EOS_SessionSearch_GetSearchResultCountOptions
```

<a id="sym-1789099"></a>

## EOS_SessionSearch_CopySearchResultByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions.h, строка 859 · prototype

```
EOS_EResult EOS_SessionSearch_CopySearchResultByIndex(EOS_HSessionSearch Handle,const EOS_SessionSearch_CopySearchResultByIndexOptions * Options,EOS_HSessionDetails * OutSessionHandle)
```

Комментарий исходника

```
EOS_SessionSearch_CopySearchResultByIndex is used to immediately retrieve a handle to the session information from a given search result.
If the call returns an EOS_Success result, the out parameter, OutSessionHandle, must be passed to EOS_SessionDetails_Release to release the memory associated with it.

@param Options Structure containing the input parameters
@param OutSessionHandle out parameter used to receive the session handle

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutSessionHandle
- EOS_InvalidParameters if you pass an invalid index or a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect

@see EOS_SessionSearch_CopySearchResultByIndexOptions
@see EOS_HSessionDetails
@see EOS_SessionDetails_Release
```

<a id="sym-1789100"></a>

## EOS_SessionModification_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 30 · prototype

```
void EOS_SessionModification_Release(EOS_HSessionModification SessionModificationHandle)
```

Комментарий исходника

```
Release the memory associated with session modification.
This must be called on data retrieved from EOS_Sessions_CreateSessionModification or EOS_Sessions_UpdateSessionModification

@param SessionModificationHandle - The session modification handle to release

@see EOS_Sessions_CreateSessionModification
@see EOS_Sessions_UpdateSessionModification
```

<a id="sym-1789101"></a>

## EOS_ActiveSession_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 40 · prototype

```
void EOS_ActiveSession_Release(EOS_HActiveSession ActiveSessionHandle)
```

Комментарий исходника

```
Release the memory associated with an active session.
This must be called on data retrieved from EOS_Sessions_CopyActiveSessionHandle

@param ActiveSessionHandle - The active session handle to release

@see EOS_Sessions_CopyActiveSessionHandle
```

<a id="sym-1789102"></a>

## EOS_SessionDetails_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 49 · prototype

```
void EOS_SessionDetails_Release(EOS_HSessionDetails SessionHandle)
```

Комментарий исходника

```
Release the memory associated with a single session. This must be called on data retrieved from EOS_SessionSearch_CopySearchResultByIndex.

@param SessionHandle - The session handle to release

@see EOS_SessionSearch_CopySearchResultByIndex
```

<a id="sym-1789103"></a>

## EOS_SessionSearch_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 58 · prototype

```
void EOS_SessionSearch_Release(EOS_HSessionSearch SessionSearchHandle)
```

Комментарий исходника

```
Release the memory associated with a session search. This must be called on data retrieved from EOS_Sessions_CreateSessionSearch.

@param SessionSearchHandle - The session search handle to release

@see EOS_Sessions_CreateSessionSearch
```

<a id="sym-1789104"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 62 · prototype

```
EOS_ENUM(EOS_EOnlineSessionState,EOS_OSS_NoSession=0,EOS_OSS_Creating=1,EOS_OSS_Pending=2,EOS_OSS_Starting=3,EOS_OSS_InProgress=4,EOS_OSS_Ending=5,EOS_OSS_Ended=6,EOS_OSS_Destroying=7)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
All possible states of an existing named session
```

<a id="sym-1789105"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 82 · prototype

```
EOS_ENUM(EOS_ESessionAttributeAdvertisementType,EOS_SAAT_DontAdvertise=0,EOS_SAAT_Advertise=1)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Advertisement properties for a single attribute associated with a session
```

<a id="sym-1789106"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 218 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnSendInviteCallback,const EOS_Sessions_SendInviteCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_SendInvite
@param Data A EOS_Sessions_SendInviteCallbackInfo containing the output information and result
```

<a id="sym-1789107"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 249 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnRejectInviteCallback,const EOS_Sessions_RejectInviteCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_RejectInvite
@param Data A EOS_Sessions_RejectInviteCallbackInfo containing the output information and result
```

<a id="sym-1789108"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 280 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnQueryInvitesCallback,const EOS_Sessions_QueryInvitesCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_QueryInvites
@param Data A EOS_Sessions_QueryInvites CallbackInfo containing the output information and result
```

<a id="sym-1789109"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 354 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnUpdateSessionCallback,const EOS_Sessions_UpdateSessionCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_UpdateSession
@param Data A EOS_Sessions_UpdateSessionCallbackInfo containing the output information and result
```

<a id="sym-1789110"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 383 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnDestroySessionCallback,const EOS_Sessions_DestroySessionCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_DestroySession
@param Data A EOS_Sessions_DestroySessionCallbackInfo containing the output information and result
```

<a id="sym-1789111"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 432 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnJoinSessionCallback,const EOS_Sessions_JoinSessionCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_JoinSession
@param Data A EOS_Sessions_JoinSessionCallbackInfo containing the output information and result
```

<a id="sym-1789112"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 461 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnStartSessionCallback,const EOS_Sessions_StartSessionCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_StartSession
@param Data A EOS_Sessions_StartSessionCallbackInfo containing the output information and result
```

<a id="sym-1789113"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 490 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnEndSessionCallback,const EOS_Sessions_EndSessionCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_EndSession
@param Data A EOS_Sessions_EndSessionCallbackInfo containing the output information and result
```

<a id="sym-1789114"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 531 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnRegisterPlayersCallback,const EOS_Sessions_RegisterPlayersCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_RegisterPlayers
@param Data A EOS_Sessions_RegisterPlayersCallbackInfo containing the output information and result
```

<a id="sym-1789115"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 568 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnUnregisterPlayersCallback,const EOS_Sessions_UnregisterPlayersCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Sessions_UnregisterPlayers
@param Data A EOS_Sessions_UnregisterPlayersCallbackInfo containing the output information and result
```

<a id="sym-1789116"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 597 · prototype

```
EOS_ENUM(EOS_EOnlineSessionPermissionLevel,EOS_OSPF_PublicAdvertised=0,EOS_OSPF_JoinViaPresence=1,EOS_OSPF_InviteOnly=2)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Permission level gets more restrictive further down
```

<a id="sym-1789117"></a>

## EOS_SessionDetails_Attribute_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 780 · prototype

```
void EOS_SessionDetails_Attribute_Release(EOS_SessionDetails_Attribute * SessionAttribute)
```

Комментарий исходника

```
Release the memory associated with a session attribute. This must be called on data retrieved from EOS_SessionDetails_CopySessionAttributeByIndex.

@param SessionAttribute - The session attribute to release

@see EOS_SessionDetails_CopySessionAttributeByIndex
```

<a id="sym-1789118"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 854 · prototype

```
EOS_DECLARE_CALLBACK(EOS_SessionSearch_OnFindCallback,const EOS_SessionSearch_FindCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_SessionSearch_Find
@param Data A EOS_SessionSearch_FindCallbackInfo containing the output information and result
```

<a id="sym-1789119"></a>

## EOS_SessionDetails_Info_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1003 · prototype

```
void EOS_SessionDetails_Info_Release(EOS_SessionDetails_Info * SessionInfo)
```

Комментарий исходника

```
Release the memory associated with an EOS_SessionDetails_Info structure. This must be called on data retrieved from EOS_SessionDetails_CopyInfo.

@param SessionInfo - The session details structure to be released

@see EOS_SessionDetails_Info
@see EOS_SessionDetails_CopyInfo
```

<a id="sym-1789120"></a>

## EOS_ActiveSession_Info_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1085 · prototype

```
void EOS_ActiveSession_Info_Release(EOS_ActiveSession_Info * ActiveSessionInfo)
```

Комментарий исходника

```
Release the memory associated with an EOS_ActiveSession_Info structure. This must be called on data retrieved from EOS_ActiveSession_CopyInfo.

@param ActiveSessionInfo - The active session structure to be released

@see EOS_ActiveSession_Info
@see EOS_ActiveSession_CopyInfo
```

<a id="sym-1789121"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1130 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnSessionInviteReceivedCallback,const EOS_Sessions_SessionInviteReceivedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that come from EOS_Sessions_AddNotifySessionInviteReceived

@param Data A EOS_Sessions_SessionInviteReceivedCallbackInfo containing the output information and result
```

<a id="sym-1789122"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1169 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnSessionInviteAcceptedCallback,const EOS_Sessions_SessionInviteAcceptedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that come from EOS_Sessions_AddNotifySessionInviteAccepted

@param Data A EOS_Sessions_SessionInviteAcceptedCallbackInfo containing the output information and result

@note The session for the invite must be joined.

@see EOS_Sessions_CopySessionHandleByInviteId
@see EOS_Sessions_JoinSession
```

<a id="sym-1789123"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1206 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnSessionInviteRejectedCallback,const EOS_Sessions_SessionInviteRejectedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that come from EOS_Sessions_AddNotifySessionInviteRejected

@param Data A EOS_Sessions_SessionInviteRejectedCallbackInfo containing the output information and result

@see EOS_Sessions_CopySessionHandleByInviteId
@see EOS_Sessions_JoinSession
```

<a id="sym-1789124"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1245 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnJoinSessionAcceptedCallback,const EOS_Sessions_JoinSessionAcceptedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that come from EOS_Sessions_AddNotifyJoinSessionAccepted

@param Data A EOS_Sessions_JoinSessionAcceptedCallbackInfo containing the output information and result

@note The session for the join game must be joined.

@see EOS_Sessions_CopySessionHandleByUiEventId
@see EOS_Sessions_JoinSession
```

<a id="sym-1789125"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1343 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnLeaveSessionRequestedCallback,const EOS_Sessions_LeaveSessionRequestedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that comes from EOS_Sessions_AddNotifyLeaveSessionRequested.

@param Data A pointer to EOS_Sessions_LeaveSessionRequestedCallbackInfo containing the output information.
```

<a id="sym-1789126"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_sessions_types.h, строка 1389 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Sessions_OnSendSessionNativeInviteRequestedCallback,const EOS_Sessions_SendSessionNativeInviteRequestedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for notifications that comes from EOS_Sessions_AddNotifySendSessionNativeInviteRequested

@param Data A EOS_Sessions_SendSessionNativeInviteRequestedCallbackInfo containing the output information and result

@note After processing the callback EOS_UI_AcknowledgeEventId must be called.

@see EOS_UI_AcknowledgeEventId
```

<a id="sym-1789127"></a>

## EOS_Stats_IngestStat

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats.h, строка 27 · prototype

```
void EOS_Stats_IngestStat(EOS_HStats Handle,const EOS_Stats_IngestStatOptions * Options,void * ClientData,const EOS_Stats_OnIngestStatCompleteCallback CompletionDelegate)
```

Комментарий исходника

```
Ingest a stat by the amount specified in Options.
When the operation is complete and the delegate is triggered the stat will be uploaded to the backend to be processed.
The stat may not be updated immediately and an achievement using the stat may take a while to be unlocked once the stat has been uploaded.

@param Options Structure containing information about the stat we're ingesting.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param CompletionDelegate This function is called when the ingest stat operation completes.

@see EOS_Stats_IngestStatOptions
@see EOS_Stats_OnIngestStatCompleteCallback
```

<a id="sym-1789128"></a>

## EOS_Stats_QueryStats

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats.h, строка 39 · prototype

```
void EOS_Stats_QueryStats(EOS_HStats Handle,const EOS_Stats_QueryStatsOptions * Options,void * ClientData,const EOS_Stats_OnQueryStatsCompleteCallback CompletionDelegate)
```

Комментарий исходника

```
Query for a list of stats for a specific player.

@param Options Structure containing information about the player whose stats we're retrieving.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate This function is called when the query player stats operation completes.

@see EOS_Stats_QueryStatsOptions
@see EOS_Stats_OnQueryStatsCompleteCallback
```

<a id="sym-1789129"></a>

## EOS_Stats_GetStatsCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats.h, строка 51 · prototype

```
uint32_t EOS_Stats_GetStatsCount(EOS_HStats Handle,const EOS_Stats_GetStatCountOptions * Options)
```

Комментарий исходника

```
Fetch the number of stats that are cached locally.

@param Options The Options associated with retrieving the stat count

@see EOS_Stats_GetStatCountOptions
@see EOS_Stats_CopyStatByIndex

@return Number of stats or 0 if there is an error
```

<a id="sym-1789130"></a>

## EOS_Stats_CopyStatByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats.h, строка 69 · prototype

```
EOS_EResult EOS_Stats_CopyStatByIndex(EOS_HStats Handle,const EOS_Stats_CopyStatByIndexOptions * Options,EOS_Stats_Stat ** OutStat)
```

Комментарий исходника

```
Fetches a stat from a given index. Use EOS_Stats_Stat_Release when finished with the data.

@param Options Structure containing the Product User ID and index being accessed
@param OutStat The stat data for the given index, if it exists and is valid

@see EOS_Stats_CopyStatByIndexOptions
@see EOS_Stats_Stat
@see EOS_Stats_Stat_Release

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutStat
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if the stat is not found
```

<a id="sym-1789131"></a>

## EOS_Stats_CopyStatByName

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats.h, строка 87 · prototype

```
EOS_EResult EOS_Stats_CopyStatByName(EOS_HStats Handle,const EOS_Stats_CopyStatByNameOptions * Options,EOS_Stats_Stat ** OutStat)
```

Комментарий исходника

```
Fetches a stat from cached stats by name. Use EOS_Stats_Stat_Release when finished with the data.

@param Options Structure containing the Product User ID and name being accessed
@param OutStat The stat data for the given name, if it exists and is valid

@see EOS_Stats_CopyStatByNameOptions
@see EOS_Stats_Stat
@see EOS_Stats_Stat_Release

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutStat
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if the stat is not found
```

<a id="sym-1789132"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats_types.h, строка 72 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Stats_OnIngestStatCompleteCallback,const EOS_Stats_IngestStatCompleteCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Stats_IngestStat
@param Data A EOS_Stats_IngestStatCompleteCallbackInfo containing the output information and result
```

<a id="sym-1789133"></a>

## EOS_Stats_Stat_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats_types.h, строка 178 · prototype

```
void EOS_Stats_Stat_Release(EOS_Stats_Stat * Stat)
```

Комментарий исходника

```
Release the memory associated with a stat. This must be called on data retrieved from EOS_Stats_CopyStatByIndex or EOS_Stats_CopyStatByName.

@param Stat - The stat data to release.

@see EOS_Stats_Stat
@see EOS_Stats_CopyStatByIndex
@see EOS_Stats_CopyStatByName
```

<a id="sym-1789134"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_stats_types.h, строка 201 · prototype

```
EOS_DECLARE_CALLBACK(EOS_Stats_OnQueryStatsCompleteCallback,const EOS_Stats_OnQueryStatsCompleteCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_Stats_QueryStats

@param Data A EOS_Stats_OnQueryStatsCompleteCallbackInfo containing the output information and result

@see EOS_Stats_Stat_Release
```

<a id="sym-1789135"></a>

## EOS_TitleStorage_QueryFile

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 24 · prototype

```
void EOS_TitleStorage_QueryFile(EOS_HTitleStorage Handle,const EOS_TitleStorage_QueryFileOptions * Options,void * ClientData,const EOS_TitleStorage_OnQueryFileCompleteCallback CompletionCallback)
```

Комментарий исходника

```
Query a specific file's metadata, such as file names, size, and a MD5 hash of the data. This is not required before a file may be opened. Once a file has
been queried, its metadata will be available by the EOS_TitleStorage_CopyFileMetadataAtIndex and EOS_TitleStorage_CopyFileMetadataByFilename functions.

@param Options Object containing properties related to which user is querying files, and what file is being queried
@param ClientData Optional pointer to help clients track this request, that is returned in the completion callback
@param CompletionCallback This function is called when the query operation completes

@see EOS_TitleStorage_QueryFileOptions
@see EOS_TitleStorage_OnQueryFileCompleteCallback
@see EOS_TitleStorage_GetFileMetadataCount
@see EOS_TitleStorage_CopyFileMetadataAtIndex
@see EOS_TitleStorage_CopyFileMetadataByFilename
```

<a id="sym-1789136"></a>

## EOS_TitleStorage_QueryFileList

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 40 · prototype

```
void EOS_TitleStorage_QueryFileList(EOS_HTitleStorage Handle,const EOS_TitleStorage_QueryFileListOptions * Options,void * ClientData,const EOS_TitleStorage_OnQueryFileListCompleteCallback CompletionCallback)
```

Комментарий исходника

```
Query the file metadata, such as file names, size, and a MD5 hash of the data, for all files available for current user based on their settings (such as game role) and tags provided.
This is not required before a file can be downloaded by name.

@param Options Object containing properties related to which user is querying files and the list of tags
@param ClientData Optional pointer to help clients track this request, that is returned in the completion callback
@param CompletionCallback This function is called when the query operation completes

@see EOS_TitleStorage_QueryFileListOptions
@see EOS_TitleStorage_OnQueryFileListCompleteCallback
@see EOS_TitleStorage_GetFileMetadataCount
@see EOS_TitleStorage_CopyFileMetadataAtIndex
@see EOS_TitleStorage_CopyFileMetadataByFilename
```

<a id="sym-1789137"></a>

## EOS_TitleStorage_CopyFileMetadataByFilename

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 53 · prototype

```
EOS_EResult EOS_TitleStorage_CopyFileMetadataByFilename(EOS_HTitleStorage Handle,const EOS_TitleStorage_CopyFileMetadataByFilenameOptions * Options,EOS_TitleStorage_FileMetadata ** OutMetadata)
```

Комментарий исходника

```
Create a cached copy of a file's metadata by filename. The metadata will be for the last retrieved or successfully saved version, and will not include any changes that have not
completed writing. The returned pointer must be released by the user when no longer needed.

@param Options Object containing properties related to which user is requesting metadata, and for which filename
@param OutMetadata A copy of the FileMetadata structure will be set if successful.  This data must be released by calling EOS_TitleStorage_FileMetadata_Release.
@return EOS_Success if the metadata is currently cached, otherwise an error result explaining what went wrong

@see EOS_TitleStorage_CopyFileMetadataByFilenameOptions
@see EOS_TitleStorage_FileMetadata
```

<a id="sym-1789138"></a>

## EOS_TitleStorage_GetFileMetadataCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 64 · prototype

```
uint32_t EOS_TitleStorage_GetFileMetadataCount(EOS_HTitleStorage Handle,const EOS_TitleStorage_GetFileMetadataCountOptions * Options)
```

Комментарий исходника

```
Get the count of files we have previously queried information for and files we have previously read from / written to.

@param Options Object containing properties related to which user is requesting the metadata count
@return If successful, the count of metadata currently cached. Returns 0 on failure.

@see EOS_TitleStorage_GetFileMetadataCountOptions
@see EOS_TitleStorage_CopyFileMetadataAtIndex
```

<a id="sym-1789139"></a>

## EOS_TitleStorage_CopyFileMetadataAtIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 78 · prototype

```
EOS_EResult EOS_TitleStorage_CopyFileMetadataAtIndex(EOS_HTitleStorage Handle,const EOS_TitleStorage_CopyFileMetadataAtIndexOptions * Options,EOS_TitleStorage_FileMetadata ** OutMetadata)
```

Комментарий исходника

```
Get the cached copy of a file's metadata by index. The metadata will be for the last retrieved version. The returned pointer must be released by the user when no longer needed.

@param Options Object containing properties related to which user is requesting metadata, and at what index
@param OutMetadata A copy of the FileMetadata structure will be set if successful.  This data must be released by calling EOS_TitleStorage_FileMetadata_Release.
@return EOS_Success if the requested metadata is currently cached, otherwise an error result explaining what went wrong.

@see EOS_TitleStorage_CopyFileMetadataAtIndexOptions
@see EOS_TitleStorage_FileMetadata
@see EOS_TitleStorage_GetFileMetadataCount
@see EOS_TitleStorage_FileMetadata_Release
```

<a id="sym-1789140"></a>

## EOS_TitleStorage_ReadFile

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 99 · prototype

```
EOS_HTitleStorageFileTransferRequest EOS_TitleStorage_ReadFile(EOS_HTitleStorage Handle,const EOS_TitleStorage_ReadFileOptions * Options,void * ClientData,const EOS_TitleStorage_OnReadFileCompleteCallback CompletionCallback)
```

Комментарий исходника

```
Retrieve the contents of a specific file, potentially downloading the contents if we do not have a local copy, from the cloud. This request will occur asynchronously, potentially over
multiple frames. All callbacks for this function will come from the same thread that the SDK is ticked from. If specified, the FileTransferProgressCallback will always be called at
least once if the request is started successfully.

@param Options Object containing properties related to which user is opening the file, what the file's name is, and related mechanisms for copying the data
@param ClientData Optional pointer to help clients track this request, that is returned in associated callbacks
@param CompletionCallback This function is called when the read operation completes
@return A valid Title Storage File Request handle if successful, or NULL otherwise. Data contained in the completion callback will have more detailed information about issues with the request in failure cases. This handle must be released when it is no longer needed

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the file is exists and the read operation completes successfully
- EOS_NotFound if no file is found

@see EOS_TitleStorage_ReadFileOptions
@see EOS_TitleStorage_OnReadFileCompleteCallback
@see EOS_TitleStorageFileTransferRequest_Release
```

<a id="sym-1789141"></a>

## EOS_TitleStorage_DeleteCache

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 113 · prototype

```
EOS_EResult EOS_TitleStorage_DeleteCache(EOS_HTitleStorage Handle,const EOS_TitleStorage_DeleteCacheOptions * Options,void * ClientData,const EOS_TitleStorage_OnDeleteCacheCompleteCallback CompletionCallback)
```

Комментарий исходника

```
Clear previously cached file data. This operation will be done asynchronously. All cached files except those corresponding to the transfers in progress will be removed.
Warning: Use this with care. Cache system generally tries to clear old and unused cached files from time to time. Unnecessarily clearing cache can degrade performance as SDK will have to re-download data.

@param Options Object containing properties related to which user is deleting cache
@param ClientData Optional pointer to help clients track this request, that is returned in associated callbacks
@param CompletionCallback This function is called when the delete cache operation completes
@return EOS_Success if the operation was started correctly, otherwise an error result explaining what went wrong

@see EOS_TitleStorage_DeleteCacheOptions
@see EOS_TitleStorage_OnDeleteCacheCompleteCallback
```

<a id="sym-1789142"></a>

## EOS_TitleStorageFileTransferRequest_GetFileRequestState

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 127 · prototype

```
EOS_EResult EOS_TitleStorageFileTransferRequest_GetFileRequestState(EOS_HTitleStorageFileTransferRequest Handle)
```

Комментарий исходника

```
Get the current state of a file request.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if complete and successful
- EOS_RequestInProgress if the request is still in progress, or another state for failure.
```

<a id="sym-1789143"></a>

## EOS_TitleStorageFileTransferRequest_GetFilename

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 139 · prototype

```
EOS_EResult EOS_TitleStorageFileTransferRequest_GetFilename(EOS_HTitleStorageFileTransferRequest Handle,uint32_t FilenameStringBufferSizeBytes,char * OutStringBuffer,int32_t * OutStringLength)
```

Комментарий исходника

```
Get the file name of the file this request is for. OutStringLength will always be set to the string length of the file name if it is not NULL.

@param FilenameStringBufferSizeBytes The maximum number of bytes that can be written to OutStringBuffer
@param OutStringBuffer The buffer to write the NULL-terminated utf8 file name into, if successful
@param OutStringLength How long the file name is (not including null terminator)
@return EOS_Success if the file name was successfully written to OutFilenameBuffer, a failure result otherwise

@see EOS_TITLESTORAGE_FILENAME_MAX_LENGTH_BYTES
```

<a id="sym-1789144"></a>

## EOS_TitleStorageFileTransferRequest_CancelRequest

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage.h, строка 150 · prototype

```
EOS_EResult EOS_TitleStorageFileTransferRequest_CancelRequest(EOS_HTitleStorageFileTransferRequest Handle)
```

Комментарий исходника

```
Attempt to cancel this file request in progress. This is a best-effort command and is not guaranteed to be successful if the request has completed before this function is called.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if cancel is successful
- EOS_NoChange if request had already completed (can't be canceled)
- EOS_AlreadyPending if it's already been canceled before (this is a final state for canceled request and won't change over time).
```

<a id="sym-1789145"></a>

## EOS_TitleStorage_FileMetadata_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 36 · prototype

```
void EOS_TitleStorage_FileMetadata_Release(EOS_TitleStorage_FileMetadata * FileMetadata)
```

Комментарий исходника

```
Free the memory used by the file metadata
```

<a id="sym-1789146"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 70 · prototype

```
EOS_DECLARE_CALLBACK(EOS_TitleStorage_OnQueryFileCompleteCallback,const EOS_TitleStorage_QueryFileCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Callback for when EOS_TitleStorage_QueryFile completes
```

<a id="sym-1789147"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 108 · prototype

```
EOS_DECLARE_CALLBACK(EOS_TitleStorage_OnQueryFileListCompleteCallback,const EOS_TitleStorage_QueryFileListCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Callback for when EOS_TitleStorage_QueryFileList completes
```

<a id="sym-1789148"></a>

## EOS_TitleStorageFileTransferRequest_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 168 · prototype

```
void EOS_TitleStorageFileTransferRequest_Release(EOS_HTitleStorageFileTransferRequest TitleStorageFileTransferHandle)
```

Комментарий исходника

```
Free the memory used by a cloud-storage file request handle. This will not cancel a request in progress.
```

<a id="sym-1789149"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 189 · prototype

```
EOS_DECLARE_CALLBACK(EOS_TitleStorage_OnFileTransferProgressCallback,const EOS_TitleStorage_FileTransferProgressCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Callback for when there is a progress update for a file transfer in progress
```

<a id="sym-1789150"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 194 · prototype

```
EOS_ENUM(EOS_TitleStorage_EReadResult,EOS_TS_RR_ContinueReading=1,EOS_TS_RR_FailRequest=2,EOS_TS_RR_CancelRequest=3)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Return results for EOS_TitleStorage_OnReadFileDataCallback callbacks
```

<a id="sym-1789151"></a>

## EOS_DECLARE_CALLBACK_RETVALUE

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 229 · prototype

```
EOS_DECLARE_CALLBACK_RETVALUE(EOS_TitleStorage_EReadResult,EOS_TitleStorage_OnReadFileDataCallback,const EOS_TitleStorage_ReadFileDataCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-520)

Комментарий исходника

```
Callback for when we have data ready to be read from the requested file. It is undefined how often this will be called during a single tick.

@param Data Struct containing a chunk of data to read, as well as some metadata for the file being read
@return The result of the read operation. If this value is not EOS_TS_RR_ContinueReading, this callback will not be called again for the same request
```

<a id="sym-1789152"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 271 · prototype

```
EOS_DECLARE_CALLBACK(EOS_TitleStorage_OnReadFileCompleteCallback,const EOS_TitleStorage_ReadFileCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Callback for when EOS_TitleStorage_ReadFile completes
```

<a id="sym-1789153"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_titlestorage_types.h, строка 303 · prototype

```
EOS_DECLARE_CALLBACK(EOS_TitleStorage_OnDeleteCacheCompleteCallback,const EOS_TitleStorage_DeleteCacheCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Callback for when EOS_TitleStorage_DeleteCache completes
```

<a id="sym-1789154"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 26 · prototype

```
EOS_ENUM(EOS_ERTCBackgroundMode,EOS_RTCBM_LeaveRooms=0,EOS_RTCBM_KeepRoomsAlive=1)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
All background modes supported by the RTC components
```

<a id="sym-1789155"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 168 · prototype

```
EOS_ENUM(EOS_EApplicationStatus,EOS_AS_BackgroundConstrained=0,EOS_AS_BackgroundUnconstrained=1,EOS_AS_BackgroundSuspended=2,EOS_AS_Foreground=3)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
All possible states of the application.
```

<a id="sym-1789156"></a>

## EOS_EApplicationStatus_ToString

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 209 · prototype

```
const char * EOS_EApplicationStatus_ToString(EOS_EApplicationStatus ApplicationStatus)
```

Комментарий исходника

```
Gets the string representation of an EOS_EApplicationStatus value.

Example: EOS_EApplicationStatus_ToString(EOS_EApplicationStatus::EOS_AS_Foreground) returns "EOS_AS_Foreground".

@param ApplicationStatus EOS_EApplicationStatus value to get as string.

@return Pointer to a static string representing the input enum value.
        The returned string is guaranteed to be non-null, and must not be freed by the application.
```

<a id="sym-1789157"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 214 · prototype

```
EOS_ENUM(EOS_ENetworkStatus,EOS_NS_Disabled=0,EOS_NS_Offline=1,EOS_NS_Online=2)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
All possible states of the network.
```

<a id="sym-1789158"></a>

## EOS_ENetworkStatus_ToString

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 239 · prototype

```
const char * EOS_ENetworkStatus_ToString(EOS_ENetworkStatus NetworkStatus)
```

Комментарий исходника

```
Gets the string representation of an EOS_ENetworkStatus value.

Example: EOS_ENetworkStatus_ToString(EOS_ENetworkStatus::EOS_NS_Online) returns "EOS_NS_Online".

@param NetworkStatus EOS_ENetworkStatus value to get as string.

@return Pointer to a static string representing the input enum value.
        The returned string is guaranteed to be non-null, and must not be freed by the application.
```

<a id="sym-1789159"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_types.h, строка 246 · prototype

```
EOS_ENUM(EOS_EDesktopCrossplayStatus,EOS_DCS_OK=0,EOS_DCS_ApplicationNotBootstrapped=1,EOS_DCS_ServiceNotInstalled=2,EOS_DCS_ServiceStartFailed=3,EOS_DCS_ServiceNotRunning=4,EOS_DCS_OverlayDisabled=5,EOS_DCS_OverlayNotInstalled=6,EOS_DCS_OverlayTrustCheckFailed=7,EOS_DCS_OverlayLoadFailed=8)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Possible statuses for the availability of desktop crossplay functionality.

@see EOS_Platform_GetDesktopCrossplayStatus
```

<a id="sym-1789160"></a>

## EOS_UI_ShowFriends

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 24 · prototype

```
void EOS_UI_ShowFriends(EOS_HUI Handle,const EOS_UI_ShowFriendsOptions * Options,void * ClientData,const EOS_UI_OnShowFriendsCallback CompletionDelegate)
```

Комментарий исходника

```
Opens the Social Overlay with a request to show the friends list.

@param Options Structure containing the Epic Account ID of the friends list to show.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param CompletionDelegate A callback that is fired when the request to show the friends list has been sent to the Social Overlay, or on an error.

@see EOS_UI_ShowFriendsOptions
@see EOS_UI_OnShowFriendsCallback
```

<a id="sym-1789161"></a>

## EOS_UI_HideFriends

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 36 · prototype

```
void EOS_UI_HideFriends(EOS_HUI Handle,const EOS_UI_HideFriendsOptions * Options,void * ClientData,const EOS_UI_OnHideFriendsCallback CompletionDelegate)
```

Комментарий исходника

```
Hides the active Social Overlay.

@param Options Structure containing the Epic Account ID of the browser to close.
@param ClientData Arbitrary data that is passed back to you in the CompletionDelegate.
@param CompletionDelegate A callback that is fired when the request to hide the friends list has been processed, or on an error.

@see EOS_UI_HideFriendsOptions
@see EOS_UI_OnHideFriendsCallback
```

<a id="sym-1789162"></a>

## EOS_UI_GetFriendsVisible

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 47 · prototype

```
EOS_Bool EOS_UI_GetFriendsVisible(EOS_HUI Handle,const EOS_UI_GetFriendsVisibleOptions * Options)
```

Комментарий исходника

```
Gets the friends overlay visibility.

@param Options Structure containing the Epic Account ID of the friends Social Overlay owner.

@return EOS_TRUE If the overlay is visible.

@see EOS_UI_GetFriendsVisibleOptions
```

<a id="sym-1789163"></a>

## EOS_UI_GetFriendsExclusiveInput

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 58 · prototype

```
EOS_Bool EOS_UI_GetFriendsExclusiveInput(EOS_HUI Handle,const EOS_UI_GetFriendsExclusiveInputOptions * Options)
```

Комментарий исходника

```
Gets the friends overlay exclusive input state.

@param Options Structure containing the Epic Account ID of the friends Social Overlay owner.

@return EOS_TRUE If the overlay has exclusive input.

@see EOS_UI_GetFriendsExclusiveInputOptions
```

<a id="sym-1789164"></a>

## EOS_UI_AddNotifyDisplaySettingsUpdated

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 74 · prototype

```
EOS_NotificationId EOS_UI_AddNotifyDisplaySettingsUpdated(EOS_HUI Handle,const EOS_UI_AddNotifyDisplaySettingsUpdatedOptions * Options,void * ClientData,const EOS_UI_OnDisplaySettingsUpdatedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications when the overlay display settings are updated.
Newly registered handlers will always be called the next tick with the current state.
@note If the returned NotificationId is valid, you must call EOS_UI_RemoveNotifyDisplaySettingsUpdated when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param NotificationFn A callback that is fired when the overlay display settings are updated.

@return handle representing the registered callback

@see EOS_UI_AddNotifyDisplaySettingsUpdatedOptions
@see EOS_UI_OnDisplaySettingsUpdatedCallback
```

<a id="sym-1789165"></a>

## EOS_UI_RemoveNotifyDisplaySettingsUpdated

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 81 · prototype

```
void EOS_UI_RemoveNotifyDisplaySettingsUpdated(EOS_HUI Handle,EOS_NotificationId Id)
```

Комментарий исходника

```
Unregister from receiving notifications when the overlay display settings are updated.

@param Id Handle representing the registered callback
```

<a id="sym-1789166"></a>

## EOS_UI_SetToggleFriendsKey

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 102 · prototype

```
EOS_EResult EOS_UI_SetToggleFriendsKey(EOS_HUI Handle,const EOS_UI_SetToggleFriendsKeyOptions * Options)
```

Комментарий исходника

```
Updates the current Toggle Friends Key. This key can be used by the user to toggle the friends
overlay when available. The default value represents `Shift + F3` as `((int32_t)EOS_UIK_Shift | (int32_t)EOS_UIK_F3)`.
The provided key should satisfy EOS_UI_IsValidKeyCombination. The value EOS_UIK_None is specially handled
by resetting the key binding to the system default.

@param Options Structure containing the key combination to use.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the overlay has been notified about the request.
- EOS_IncompatibleVersion if the API version passed in is incorrect.
- EOS_InvalidParameters If any of the options are incorrect.
- EOS_NotConfigured If the overlay is not properly configured.
- EOS_NoChange If the key combination did not change.

@see EOS_UI_SetToggleFriendsKeyOptions
@see EOS_UI_IsValidKeyCombination
```

<a id="sym-1789167"></a>

## EOS_UI_GetToggleFriendsKey

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 114 · prototype

```
EOS_UI_EKeyCombination EOS_UI_GetToggleFriendsKey(EOS_HUI Handle,const EOS_UI_GetToggleFriendsKeyOptions * Options)
```

Комментарий исходника

```
Returns the current Toggle Friends Key. This key can be used by the user to toggle the friends
overlay when available. The default value represents `Shift + F3` as `((int32_t)EOS_UIK_Shift | (int32_t)EOS_UIK_F3)`.

@param Options Structure containing any options that are needed to retrieve the key.
@return A valid key combination which represent a single key with zero or more modifier keys.
- EOS_UIK_None will be returned if any error occurs.

@see EOS_UI_GetToggleFriendsKeyOptions
```

<a id="sym-1789168"></a>

## EOS_UI_IsValidKeyCombination

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 124 · prototype

```
EOS_Bool EOS_UI_IsValidKeyCombination(EOS_HUI Handle,EOS_UI_EKeyCombination KeyCombination)
```

Комментарий исходника

```
Determine if a key combination is valid. A key combinations must have a single key and at least one modifier.
The single key must be one of the following: F1 through F12, Space, Backspace, Escape, or Tab.
The modifier key must be one or more of the following: Shift, Control, or Alt.

@param KeyCombination The key to test.
@return EOS_TRUE if the provided key combination is valid.
```

<a id="sym-1789169"></a>

## EOS_UI_SetToggleFriendsButton

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 152 · prototype

```
EOS_EResult EOS_UI_SetToggleFriendsButton(EOS_HUI Handle,const EOS_UI_SetToggleFriendsButtonOptions * Options)
```

Комментарий исходника

```
Updates the current Toggle Friends Button. This button can be used by the user to toggle the friends
overlay when available.

The default value is EOS_UISBF_None.
The provided button must satisfy EOS_UI_IsValidButtonCombination.

On PC the EOS Overlay automatically listens to gamepad input and routes it to the overlay when appropriate. If this button is configured, the user may open the overlay using either this button or the toggle friends key.
On console platforms, the game must be calling EOS_UI_ReportInputState to route gamepad input to the EOS Overlay.

Note: If you do not have a button mapped, it'll suppress the part of the toast notification that prompts the user to press it.

@param Options Structure containing the button combination to use.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the overlay has been notified about the request.
- EOS_IncompatibleVersion if the API version passed in is incorrect.
- EOS_InvalidParameters If any of the options are incorrect.
- EOS_NotConfigured If the overlay is not properly configured.
- EOS_NoChange If the button combination did not change.

@see EOS_UI_SetToggleFriendsButtonOptions
@see EOS_UI_IsValidButtonCombination
@see EOS_UI_ReportInputState
```

<a id="sym-1789170"></a>

## EOS_UI_GetToggleFriendsButton

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 164 · prototype

```
EOS_UI_EInputStateButtonFlags EOS_UI_GetToggleFriendsButton(EOS_HUI Handle,const EOS_UI_GetToggleFriendsButtonOptions * Options)
```

Комментарий исходника

```
Returns the current Toggle Friends Button.  This button can be used by the user to toggle the friends
overlay when available. The default value is EOS_UISBF_None.

@param Options Structure containing any options that are needed to retrieve the button.
@return A valid button combination which represents any number of buttons.
- EOS_UISBF_None will be returned if any error occurs.

@see EOS_UI_GetToggleFriendsButtonOptions
```

<a id="sym-1789171"></a>

## EOS_UI_IsValidButtonCombination

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 172 · prototype

```
EOS_Bool EOS_UI_IsValidButtonCombination(EOS_HUI Handle,EOS_UI_EInputStateButtonFlags ButtonCombination)
```

Комментарий исходника

```
Determine if a button combination is valid.

@param ButtonCombination The button to test.
@return EOS_TRUE if the provided button combination is valid.
```

<a id="sym-1789172"></a>

## EOS_UI_SetDisplayPreference

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 188 · prototype

```
EOS_EResult EOS_UI_SetDisplayPreference(EOS_HUI Handle,const EOS_UI_SetDisplayPreferenceOptions * Options)
```

Комментарий исходника

```
Define any preferences for any display settings.

@param Options Structure containing any options that are needed to set
@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the overlay has been notified about the request.
- EOS_IncompatibleVersion if the API version passed in is incorrect.
- EOS_InvalidParameters If any of the options are incorrect.
- EOS_NotConfigured If the overlay is not properly configured.
- EOS_NoChange If the preferences did not change.

@see EOS_UI_SetDisplayPreferenceOptions
```

<a id="sym-1789173"></a>

## EOS_UI_GetNotificationLocationPreference

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 194 · prototype

```
EOS_UI_ENotificationLocation EOS_UI_GetNotificationLocationPreference(EOS_HUI Handle)
```

Комментарий исходника

```
Returns the current notification location display preference.
@return The current notification location display preference.
```

<a id="sym-1789174"></a>

## EOS_UI_AcknowledgeEventId

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 207 · prototype

```
EOS_EResult EOS_UI_AcknowledgeEventId(EOS_HUI Handle,const EOS_UI_AcknowledgeEventIdOptions * Options)
```

Комментарий исходника

```
Lets the SDK know that the given UI event ID has been acknowledged and should be released.

@return An EOS_EResult is returned to indicate success or an error.

EOS_Success is returned if the UI event ID has been acknowledged.
EOS_NotFound is returned if the UI event ID does not exist.

@see EOS_UI_AcknowledgeEventIdOptions
@see EOS_Presence_JoinGameAcceptedCallbackInfo
```

<a id="sym-1789175"></a>

## EOS_UI_ReportInputState

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 225 · prototype

```
EOS_EResult EOS_UI_ReportInputState(EOS_HUI Handle,const EOS_UI_ReportInputStateOptions * Options)
```

Комментарий исходника

```
Pushes platform agnostic input state to the SDK. The state is passed to the EOS Overlay on console platforms.
This function has an empty implementation (i.e. returns EOS_NotImplemented) on all non-consoles platforms.

@param Options Structure containing the input state

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the Social Overlay has been notified about the request.
- EOS_IncompatibleVersion if the API version passed in is incorrect.
- EOS_NotConfigured If the Social Overlay is not properly configured.
- EOS_ApplicationSuspended If the application is suspended.
- EOS_NotImplemented If this function is not implemented on the current platform.

@see EOS_UI_ReportInputStateOptions
```

<a id="sym-1789176"></a>

## EOS_UI_PrePresent

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 241 · prototype

```
EOS_EResult EOS_UI_PrePresent(EOS_HUI Handle,const EOS_UI_PrePresentOptions * Options)
```

Комментарий исходника

```
Gives the Overlay the chance to issue its own drawing commands on console platforms.
Issued by the hosting application after it has finished the backbuffer and is ready to trigger presenting it.
As this process can be involved and rather varied depending on platform we do not plan to make the call
replace the standard "present" call, but rather expect it to be issued "just before" that call.
This function has an empty implementation (i.e. returns EOS_NotImplemented) on all non-consoles platforms.

@param Options will vary from platform to platform.
       Main difference will be due to a platforms ability to provide multiple rendering queues.

@return An EOS_EResult is returned to indicate success or an error.

@see EOS_UI_PrePresentOptions
```

<a id="sym-1789177"></a>

## EOS_UI_ShowBlockPlayer

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 252 · prototype

```
void EOS_UI_ShowBlockPlayer(EOS_HUI Handle,const EOS_UI_ShowBlockPlayerOptions * Options,void * ClientData,const EOS_UI_OnShowBlockPlayerCallback CompletionDelegate)
```

Комментарий исходника

```
Requests that the Social Overlay open and display the "Block User" flow for the specified user.

@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param CompletionDelegate A callback that is fired when the user exits the Block UI.

@see EOS_UI_ShowBlockPlayerOptions
@see EOS_UI_OnShowBlockPlayerCallback
```

<a id="sym-1789178"></a>

## EOS_UI_ShowReportPlayer

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 263 · prototype

```
void EOS_UI_ShowReportPlayer(EOS_HUI Handle,const EOS_UI_ShowReportPlayerOptions * Options,void * ClientData,const EOS_UI_OnShowReportPlayerCallback CompletionDelegate)
```

Комментарий исходника

```
Requests that the Social Overlay open and display the "Report User" flow for the specified user.

@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param CompletionDelegate A callback that is fired when the user exits the Report UI.

@see EOS_UI_ShowReportPlayerOptions
@see EOS_UI_OnShowReportPlayerCallback
```

<a id="sym-1789179"></a>

## EOS_UI_PauseSocialOverlay

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 281 · prototype

```
EOS_EResult EOS_UI_PauseSocialOverlay(EOS_HUI Handle,const EOS_UI_PauseSocialOverlayOptions * Options)
```

Комментарий исходника

```
Sets the bIsPaused state of the overlay.
While true then all notifications will be delayed until after the bIsPaused is false again.
While true then the key and button events will not toggle the overlay.
If the Overlay was visible before being paused then it will be hidden.
If it is known that the Overlay should now be visible after being paused then it will be shown.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the overlay has been notified about the request.
- EOS_IncompatibleVersion if the API version passed in is incorrect.
- EOS_InvalidParameters If any of the options are incorrect.
- EOS_NotConfigured If the overlay is not properly configured.

@see EOS_UI_PauseSocialOverlayOptions
```

<a id="sym-1789180"></a>

## EOS_UI_IsSocialOverlayPaused

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 291 · prototype

```
EOS_Bool EOS_UI_IsSocialOverlayPaused(EOS_HUI Handle,const EOS_UI_IsSocialOverlayPausedOptions * Options)
```

Комментарий исходника

```
Gets the bIsPaused state of the overlay as set by any previous calls to EOS_UI_PauseSocialOverlay().

@return EOS_TRUE If the overlay is paused.

@see EOS_UI_IsSocialOverlayPausedOptions
@see EOS_UI_PauseSocialOverlay
```

<a id="sym-1789181"></a>

## EOS_UI_AddNotifyMemoryMonitor

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 307 · prototype

```
EOS_NotificationId EOS_UI_AddNotifyMemoryMonitor(EOS_HUI Handle,const EOS_UI_AddNotifyMemoryMonitorOptions * Options,void * ClientData,const EOS_UI_OnMemoryMonitorCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications from the memory monitor.
Newly registered handlers will always be called the next tick with the current state.
@note If the returned NotificationId is valid, you must call EOS_UI_RemoveNotifyMemoryMonitor when you no longer wish to have your NotificationHandler called.

@param Options Structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param NotificationFn A callback that is fired when the overlay display settings are updated.

@return handle representing the registered callback

@see EOS_UI_AddNotifyMemoryMonitorOptions
@see EOS_UI_OnMemoryMonitorCallback
```

<a id="sym-1789182"></a>

## EOS_UI_RemoveNotifyMemoryMonitor

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 314 · prototype

```
void EOS_UI_RemoveNotifyMemoryMonitor(EOS_HUI Handle,EOS_NotificationId Id)
```

Комментарий исходника

```
Unregister from receiving notifications when the memory monitor posts a notification.

@param Id Handle representing the registered callback
```

<a id="sym-1789183"></a>

## EOS_UI_ShowNativeProfile

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 325 · prototype

```
void EOS_UI_ShowNativeProfile(EOS_HUI Handle,const EOS_UI_ShowNativeProfileOptions * Options,void * ClientData,const EOS_UI_OnShowNativeProfileCallback CompletionDelegate)
```

Комментарий исходника

```
Requests that the native ID for a target player be identified and the native profile be displayed for that player.

@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param CompletionDelegate A callback that is fired when the profile has been shown.

@see EOS_UI_ShowNativeProfileOptions
@see EOS_UI_OnShowNativeProfileCallback
```

<a id="sym-1789184"></a>

## EOS_UI_ConfigureOnScreenKeyboard

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 342 · prototype

```
EOS_EResult EOS_UI_ConfigureOnScreenKeyboard(EOS_HUI Handle,const EOS_UI_ConfigureOnScreenKeyboardOptions * Options)
```

Комментарий исходника

```
Configures the on screen keyboard.

@note This API only works on Windows.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success If the on screen keyboard was successfully configured.
- EOS_IncompatibleVersion If the API version passed in is incorrect.
- EOS_InvalidParameters If any of the options are incorrect.
- EOS_Disabled If the overlay is not available.
- EOS_NotConfigured If the overlay is not ready.

@see EOS_UI_ConfigureOnScreenKeyboardOptions
```

<a id="sym-1789185"></a>

## EOS_UI_AddNotifyOnScreenKeyboardRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 360 · prototype

```
EOS_NotificationId EOS_UI_AddNotifyOnScreenKeyboardRequested(EOS_HUI Handle,const EOS_UI_AddNotifyOnScreenKeyboardRequestedOptions * Options,void * ClientData,const EOS_UI_OnScreenKeyboardRequestedCallback NotificationFn)
```

Комментарий исходника

```
Register to receive notifications for when an on screen keyboard has been requested.

@note This API only works on Windows.
@note This API will only fire notifications if the on screen keyboard has been configured for it.
@note If the returned EOS_NotificationId is valid, you must call EOS_UI_RemoveNotifyOnScreenKeyboardRequested when you no longer wish to receive notifications.

@param Options A structure containing information about the request.
@param ClientData Arbitrary data that is passed back to you in the NotificationFn.
@param NotificationFn A callback that is fired when an on screen keyboard has been requested.

@return A handle representing the registered callback.

@see EOS_UI_AddNotifyOnScreenKeyboardRequestedOptions
@see EOS_UI_OnScreenKeyboardRequestedCallback
```

<a id="sym-1789186"></a>

## EOS_UI_RemoveNotifyOnScreenKeyboardRequested

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui.h, строка 369 · prototype

```
void EOS_UI_RemoveNotifyOnScreenKeyboardRequested(EOS_HUI Handle,EOS_NotificationId Id)
```

Комментарий исходника

```
Unregister from receiving notifications for when an on screen keyboard has been requested.

@note This API only works on Windows.

@param Id A handle representing the registered callback.
```

<a id="sym-1789187"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 47 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnShowFriendsCallback,const EOS_UI_ShowFriendsCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_ShowFriends
@param Data A EOS_UI_ShowFriendsCallbackInfo containing the output information and result
```

<a id="sym-1789188"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 78 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnHideFriendsCallback,const EOS_UI_HideFriendsCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_HideFriends
@param Data A EOS_UI_HideFriendsCallbackInfo containing the output information and result
```

<a id="sym-1789189"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 136 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnDisplaySettingsUpdatedCallback,const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_AddNotifyDisplaySettingsUpdated
@param Data A EOS_UI_OnDisplaySettingsUpdatedCallbackInfo containing the current display state.
```

<a id="sym-1789190"></a>

## EOS_ENUM_END

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 150 · prototype

```
EOS_UI_EKeyCombination EOS_ENUM_END(EOS_UI_EKeyCombination)
```

[Одноимённые определения макроса](macros.md#macro-523)

<a id="sym-1789191"></a>

## EOS_ENUM_START

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 156 · prototype

```
EOS_UI_EKeyCombination EOS_ENUM_START(EOS_UI_EInputStateButtonFlags)
```

[Одноимённые определения макроса](macros.md#macro-525)

Комментарий исходника

```
Flags used in EOS_UI_ReportInputStateOptions to identify buttons which are down.
```

<a id="sym-1789192"></a>

## EOS_ENUM_BOOLEAN_OPERATORS

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 159 · prototype

```
EOS_ENUM_BOOLEAN_OPERATORS(EOS_UI_EInputStateButtonFlags)
```

[Одноимённые определения макроса](macros.md#macro-522)

<a id="sym-1789193"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 237 · prototype

```
EOS_ENUM(EOS_UI_ENotificationLocation,EOS_UNL_TopLeft,EOS_UNL_TopRight,EOS_UNL_BottomLeft,EOS_UNL_BottomRight)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
Notification locations to be used to set the preference
for pop-up.

@see EOS_UI_SetDisplayPreference
```

<a id="sym-1789194"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 381 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnShowBlockPlayerCallback,const EOS_UI_OnShowBlockPlayerCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_ShowBlockPlayer
@param Data A EOS_UI_OnShowBlockPlayerCallbackInfo containing the output information and result
```

<a id="sym-1789195"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 416 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnShowReportPlayerCallback,const EOS_UI_OnShowReportPlayerCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_ShowReportPlayer
@param Data A EOS_UI_OnShowReportPlayerCallbackInfo containing the output information and result
```

<a id="sym-1789196"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 451 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnShowNativeProfileCallback,const EOS_UI_ShowNativeProfileCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_ShowNativeProfile
@param Data A EOS_UI_ShowNativeProfileCallbackInfo containing the output information and result
```

<a id="sym-1789197"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 528 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnMemoryMonitorCallback,const EOS_UI_MemoryMonitorCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_AddNotifyMemoryMonitor
@param Data A EOS_UI_MemoryMonitorCallbackInfo containing the output information and result
```

<a id="sym-1789198"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 533 · prototype

```
EOS_ENUM(EOS_UI_EOnScreenKeyboardBehavior,EOS_UIOSKB_None=0,EOS_UIOSKB_Notification=1,EOS_UIOSKB_Native=2)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
An on screen keyboard behavior.
```

<a id="sym-1789199"></a>

## EOS_ENUM

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 565 · prototype

```
EOS_ENUM(EOS_UI_EOnScreenKeyboardType,EOS_UIOSKT_None=0,EOS_UIOSKT_Default=1,EOS_UIOSKT_Text=2,EOS_UIOSKT_TelephoneNumber=3,EOS_UIOSKT_URL=4,EOS_UIOSKT_Email=5,EOS_UIOSKT_Numeric=6,EOS_UIOSKT_Decimal=7,EOS_UIOSKT_Search=8)
```

[Одноимённые определения макроса](macros.md#macro-521)

Комментарий исходника

```
An on screen keyboard type.
```

<a id="sym-1789200"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_ui_types.h, строка 611 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UI_OnScreenKeyboardRequestedCallback,const EOS_UI_OnScreenKeyboardRequestedCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UI_AddNotifyOnScreenKeyboardRequested.
@param Data A EOS_UI_OnScreenKeyboardRequestedCallbackInfo containing notification data.
```

<a id="sym-1789201"></a>

## EOS_UserInfo_QueryUserInfo

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 27 · prototype

```
void EOS_UserInfo_QueryUserInfo(EOS_HUserInfo Handle,const EOS_UserInfo_QueryUserInfoOptions * Options,void * ClientData,const EOS_UserInfo_OnQueryUserInfoCallback CompletionDelegate)
```

Комментарий исходника

```
EOS_UserInfo_QueryUserInfo is used to start an asynchronous query to retrieve information, such as display name, about another account.
Once the callback has been fired with a successful ResultCode, it is possible to call EOS_UserInfo_CopyUserInfo to receive an EOS_UserInfo containing the available information.

@param Options structure containing the input parameters
@param ClientData arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate a callback that is fired when the async operation completes, either successfully or in error

@see EOS_UserInfo
@see EOS_UserInfo_CopyUserInfo
@see EOS_UserInfo_QueryUserInfoOptions
@see EOS_UserInfo_OnQueryUserInfoCallback
```

<a id="sym-1789202"></a>

## EOS_UserInfo_QueryUserInfoByDisplayName

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 42 · prototype

```
void EOS_UserInfo_QueryUserInfoByDisplayName(EOS_HUserInfo Handle,const EOS_UserInfo_QueryUserInfoByDisplayNameOptions * Options,void * ClientData,const EOS_UserInfo_OnQueryUserInfoByDisplayNameCallback CompletionDelegate)
```

Комментарий исходника

```
EOS_UserInfo_QueryUserInfoByDisplayName is used to start an asynchronous query to retrieve user information by display name. This can be useful for getting the EOS_EpicAccountId for a display name.
Once the callback has been fired with a successful ResultCode, it is possible to call EOS_UserInfo_CopyUserInfo to receive an EOS_UserInfo containing the available information.

@param Options structure containing the input parameters
@param ClientData arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate a callback that is fired when the async operation completes, either successfully or in error

@see EOS_UserInfo
@see EOS_UserInfo_CopyUserInfo
@see EOS_UserInfo_QueryUserInfoByDisplayNameOptions
@see EOS_UserInfo_OnQueryUserInfoByDisplayNameCallback
```

<a id="sym-1789203"></a>

## EOS_UserInfo_QueryUserInfoByExternalAccount

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 57 · prototype

```
void EOS_UserInfo_QueryUserInfoByExternalAccount(EOS_HUserInfo Handle,const EOS_UserInfo_QueryUserInfoByExternalAccountOptions * Options,void * ClientData,const EOS_UserInfo_OnQueryUserInfoByExternalAccountCallback CompletionDelegate)
```

Комментарий исходника

```
EOS_UserInfo_QueryUserInfoByExternalAccount is used to start an asynchronous query to retrieve user information by external accounts.
This can be useful for getting the EOS_EpicAccountId for external accounts.
Once the callback has been fired with a successful ResultCode, it is possible to call CopyUserInfo to receive an EOS_UserInfo containing the available information.

@param Options structure containing the input parameters
@param ClientData arbitrary data that is passed back to you in the CompletionDelegate
@param CompletionDelegate a callback that is fired when the async operation completes, either successfully or in error

@see EOS_UserInfo
@see EOS_UserInfo_QueryUserInfoByExternalAccountOptions
@see EOS_UserInfo_OnQueryUserInfoByExternalAccountCallback
```

<a id="sym-1789204"></a>

## EOS_UserInfo_CopyUserInfo

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 77 · prototype

```
EOS_EResult EOS_UserInfo_CopyUserInfo(EOS_HUserInfo Handle,const EOS_UserInfo_CopyUserInfoOptions * Options,EOS_UserInfo ** OutUserInfo)
```

Комментарий исходника

```
EOS_UserInfo_CopyUserInfo is used to immediately retrieve a copy of user information based on an Epic Account ID, cached by a previous call to EOS_UserInfo_QueryUserInfo.
If the call returns an EOS_Success result, the out parameter, OutUserInfo, must be passed to EOS_UserInfo_Release to release the memory associated with it.

@param Options structure containing the input parameters
@param OutUserInfo out parameter used to receive the EOS_UserInfo structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutUserInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the user info is not locally cached. The information must have been previously cached by a call to EOS_UserInfo_QueryUserInfo

@see EOS_UserInfo
@see EOS_UserInfo_CopyUserInfoOptions
@see EOS_UserInfo_Release
```

<a id="sym-1789205"></a>

## EOS_UserInfo_GetExternalUserInfoCount

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 89 · prototype

```
uint32_t EOS_UserInfo_GetExternalUserInfoCount(EOS_HUserInfo Handle,const EOS_UserInfo_GetExternalUserInfoCountOptions * Options)
```

Комментарий исходника

```
Fetch the number of external user infos that are cached locally.

@param Options The options associated with retrieving the external user info count

@see EOS_UserInfo_GetExternalUserInfoCountOptions
@see EOS_UserInfo_CopyExternalUserInfoByIndex

@return The number of external user infos, or 0 if there is an error
```

<a id="sym-1789206"></a>

## EOS_UserInfo_CopyExternalUserInfoByIndex

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 107 · prototype

```
EOS_EResult EOS_UserInfo_CopyExternalUserInfoByIndex(EOS_HUserInfo Handle,const EOS_UserInfo_CopyExternalUserInfoByIndexOptions * Options,EOS_UserInfo_ExternalUserInfo ** OutExternalUserInfo)
```

Комментарий исходника

```
Fetches an external user info from a given index.

@param Options Structure containing the index being accessed
@param OutExternalUserInfo The external user info. If it exists and is valid, use EOS_UserInfo_ExternalUserInfo_Release when finished

@see EOS_UserInfo_CopyExternalUserInfoByIndexOptions
@see EOS_UserInfo_ExternalUserInfo
@see EOS_UserInfo_ExternalUserInfo_Release

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutExternalUserInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if the external user info is not found
```

<a id="sym-1789207"></a>

## EOS_UserInfo_CopyExternalUserInfoByAccountType

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 125 · prototype

```
EOS_EResult EOS_UserInfo_CopyExternalUserInfoByAccountType(EOS_HUserInfo Handle,const EOS_UserInfo_CopyExternalUserInfoByAccountTypeOptions * Options,EOS_UserInfo_ExternalUserInfo ** OutExternalUserInfo)
```

Комментарий исходника

```
Fetches an external user info for a given external account type.

@param Options Structure containing the account type being accessed
@param OutExternalUserInfo The external user info. If it exists and is valid, use EOS_UserInfo_ExternalUserInfo_Release when finished

@see EOS_UserInfo_CopyExternalUserInfoByAccountTypeOptions
@see EOS_UserInfo_ExternalUserInfo
@see EOS_UserInfo_ExternalUserInfo_Release

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutExternalUserInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if the external user info is not found
```

<a id="sym-1789208"></a>

## EOS_UserInfo_CopyExternalUserInfoByAccountId

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 143 · prototype

```
EOS_EResult EOS_UserInfo_CopyExternalUserInfoByAccountId(EOS_HUserInfo Handle,const EOS_UserInfo_CopyExternalUserInfoByAccountIdOptions * Options,EOS_UserInfo_ExternalUserInfo ** OutExternalUserInfo)
```

Комментарий исходника

```
Fetches an external user info for a given external account ID.

@param Options Structure containing the account ID being accessed
@param OutExternalUserInfo The external user info. If it exists and is valid, use EOS_UserInfo_ExternalUserInfo_Release when finished

@see EOS_UserInfo_CopyExternalUserInfoByAccountIdOptions
@see EOS_UserInfo_ExternalUserInfo
@see EOS_UserInfo_ExternalUserInfo_Release

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutExternalUserInfo
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_NotFound if the external user info is not found
```

<a id="sym-1789209"></a>

## EOS_UserInfo_CopyBestDisplayName

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 174 · prototype

```
EOS_EResult EOS_UserInfo_CopyBestDisplayName(EOS_HUserInfo Handle,const EOS_UserInfo_CopyBestDisplayNameOptions * Options,EOS_UserInfo_BestDisplayName ** OutBestDisplayName)
```

Комментарий исходника

```
EOS_UserInfo_CopyBestDisplayName is used to immediately retrieve a copy of user's best display name based on an Epic Account ID.
This uses data cached by a previous call to EOS_UserInfo_QueryUserInfo, EOS_UserInfo_QueryUserInfoByDisplayName or EOS_UserInfo_QueryUserInfoByExternalAccount as well as EOS_Connect_QueryExternalAccountMappings.
If the call returns an EOS_Success result, the out parameter, OutBestDisplayName, must be passed to EOS_UserInfo_BestDisplayName_Release to release the memory associated with it.

@details The current priority for picking display name is as follows:
1. Target is online and friends with user, then use presence platform to determine display name
2. Target is in same lobby or is the owner of a lobby search result, then use lobby platform to determine display name (this requires the target's product user id to be cached)
3. Target is in same rtc room, then use rtc room platform to determine display name (this requires the target's product user id to be cached)
@param Options structure containing the input parameters
@param OutBestDisplayName out parameter used to receive the EOS_UserInfo_BestDisplayName structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutBestDisplayName
- EOS_UserInfo_BestDisplayNameIndeterminate unable to determine a cert friendly display name for user, one potential solution would be to call EOS_UserInfo_CopyBestDisplayNameWithPlatform with EOS_OPT_Epic for the platform, see doc for more details
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the user info or product user id is not locally cached

@see EOS_UserInfo_QueryUserInfo
@see EOS_UserInfo_QueryUserInfoByDisplayName
@see EOS_UserInfo_QueryUserInfoByExternalAccount
@see EOS_Connect_QueryExternalAccountMappings
@see EOS_UserInfo_CopyBestDisplayNameWithPlatform
@see EOS_UserInfo_CopyBestDisplayNameOptions
@see EOS_UserInfo_BestDisplayName
@see EOS_UserInfo_BestDisplayName_Release
```

<a id="sym-1789210"></a>

## EOS_UserInfo_CopyBestDisplayNameWithPlatform

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 203 · prototype

```
EOS_EResult EOS_UserInfo_CopyBestDisplayNameWithPlatform(EOS_HUserInfo Handle,const EOS_UserInfo_CopyBestDisplayNameWithPlatformOptions * Options,EOS_UserInfo_BestDisplayName ** OutBestDisplayName)
```

Комментарий исходника

```
EOS_UserInfo_CopyBestDisplayNameWithPlatform is used to immediately retrieve a copy of user's best display name based on an Epic Account ID.
This uses data cached by a previous call to EOS_UserInfo_QueryUserInfo, EOS_UserInfo_QueryUserInfoByDisplayName or EOS_UserInfo_QueryUserInfoByExternalAccount.
If the call returns an EOS_Success result, the out parameter, OutBestDisplayName, must be passed to EOS_UserInfo_BestDisplayName_Release to release the memory associated with it.

@details The current priority for picking display name is as follows:
1. If platform is non-epic, then use platform display name (if the platform is linked to the account)
2. If platform is epic and user has epic display name, then use epic display name
3. If platform is epic and user has no epic display name, then use linked external account display name
@param Options structure containing the input parameters
@param OutBestDisplayName out parameter used to receive the EOS_UserInfo_BestDisplayName structure.

@return EOS_EResult containing the result of the operation.
Possible result codes:
- EOS_Success if the information is available and passed out in OutBestDisplayName
- EOS_UserInfo_BestDisplayNameIndeterminate unable to determine a cert friendly display name for user
- EOS_InvalidParameters if you pass a null pointer for the out parameter
- EOS_IncompatibleVersion if the API version passed in is incorrect
- EOS_NotFound if the user info is not locally cached

@see EOS_UserInfo_QueryUserInfo
@see EOS_UserInfo_QueryUserInfoByDisplayName
@see EOS_UserInfo_QueryUserInfoByExternalAccount
@see EOS_UserInfo_CopyBestDisplayNameWithPlatformOptions
@see EOS_UserInfo_BestDisplayName
@see EOS_UserInfo_BestDisplayName_Release
```

<a id="sym-1789211"></a>

## EOS_UserInfo_GetLocalPlatformType

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo.h, строка 214 · prototype

```
EOS_OnlinePlatformType EOS_UserInfo_GetLocalPlatformType(EOS_HUserInfo Handle,const EOS_UserInfo_GetLocalPlatformTypeOptions * Options)
```

Комментарий исходника

```
EOS_UserInfo_GetLocalPlatformType is used to retrieve the online platform type of the current running instance of the game.

@param Options structure containing the input parameters

@return the online platform type of the current running instance of the game

@see EOS_UserInfo_GetLocalPlatformTypeOptions
```

<a id="sym-1789212"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 48 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UserInfo_OnQueryUserInfoCallback,const EOS_UserInfo_QueryUserInfoCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UserInfo_QueryUserInfo
@param Data A EOS_UserInfo_QueryUserInfoCallbackInfo containing the output information and result
```

<a id="sym-1789213"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 91 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UserInfo_OnQueryUserInfoByDisplayNameCallback,const EOS_UserInfo_QueryUserInfoByDisplayNameCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UserInfo_QueryUserInfo
@param Data A EOS_UserInfo_QueryUserInfoByDisplayNameCallbackInfo containing the output information and result
```

<a id="sym-1789214"></a>

## EOS_DECLARE_CALLBACK

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 139 · prototype

```
EOS_DECLARE_CALLBACK(EOS_UserInfo_OnQueryUserInfoByExternalAccountCallback,const EOS_UserInfo_QueryUserInfoByExternalAccountCallbackInfo * Data)
```

[Одноимённые определения макроса](macros.md#macro-519)

Комментарий исходника

```
Function prototype definition for callbacks passed to EOS_UserInfo_QueryUserInfoByExternalAccount
@param Data A EOS_UserInfo_QueryUserInfoByExternalAccountCallbackInfo containing the output information and result
```

<a id="sym-1789215"></a>

## EOS_UserInfo_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 193 · prototype

```
void EOS_UserInfo_Release(EOS_UserInfo * UserInfo)
```

Комментарий исходника

```
@param UserInfo - The user info structure to release

@see EOS_UserInfo
@see EOS_UserInfo_CopyUserInfo
```

<a id="sym-1789216"></a>

## EOS_UserInfo_ExternalUserInfo_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 289 · prototype

```
void EOS_UserInfo_ExternalUserInfo_Release(EOS_UserInfo_ExternalUserInfo * ExternalUserInfo)
```

Комментарий исходника

```
Release the memory associated with external user info. This must be called on data retrieved from
EOS_UserInfo_CopyExternalUserInfoByIndexOptions.

@param ExternalUserInfo The external user info to release.

@see EOS_UserInfo_ExternalUserInfo
@see EOS_UserInfo_CopyExternalUserInfoByIndex
```

<a id="sym-1789217"></a>

## EOS_UserInfo_BestDisplayName_Release

Source/ThirdParty/EOSSDK/SDK/Include/eos_userinfo_types.h, строка 320 · prototype

```
void EOS_UserInfo_BestDisplayName_Release(EOS_UserInfo_BestDisplayName * BestDisplayName)
```

Комментарий исходника

```
Release the memory associated with EOS_UserInfo_BestDisplayName. This must be called on data retrieved from
EOS_UserInfo_CopyBestDisplayNameWithPlatform.

@param BestDisplayName - The EOS_UserInfo_BestDisplayName structure to release

@see EOS_UserInfo_BestDisplayName
@see EOS_UserInfo_CopyBestDisplayName
@see EOS_UserInfo_CopyBestDisplayNameWithPlatform
```

<a id="sym-1789218"></a>

## EOS_GetVersion

Source/ThirdParty/EOSSDK/SDK/Include/eos_version.h, строка 67 · prototype

```
const char * EOS_GetVersion(void)
```

Комментарий исходника

```
Get the version of the compiled EOSSDK binary
MAJOR.MINOR.PATCH.HOTFIX-CHANGELIST#-PLATFORMSDKVERSION

It is the version available at runtime
It should match the version of the headers being used

@return the version of the compiled EOSSDK binary
```

<a id="sym-1789219"></a>

## Eigen::LDLT::LDLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 85 · function

```
Eigen::LDLT::LDLT()
```

AST · строки 85–90

```
86 Инициализирует — : m_matrix(), m_transpositions(), m_sign(internal::ZeroSign), m_isInitialized(false)
90 Пустое тело функции.
```

<a id="sym-1789220"></a>

## Eigen::LDLT::LDLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 98 · function

```
Eigen::LDLT::LDLT(Index size)
```

AST · строки 98–104

```
99 Инициализирует — : m_matrix(size, size), m_transpositions(size), m_temporary(size), m_sign(internal::ZeroSign), m_isInitialized(false)
104 Пустое тело функции.
```

<a id="sym-1789221"></a>

## Eigen::LDLT::LDLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 113 · function

```
Eigen::LDLT::LDLT(const EigenBase<InputType> & matrix)
```

AST · строки 113–121

```
114 Инициализирует — : m_matrix(matrix.rows(), matrix.cols()), m_transpositions(matrix.rows()), m_temporary(matrix.rows()), m_sign(internal::ZeroSign), m_isInitialized(false)
120 Вызывает compute(matrix.derived())
```

<a id="sym-1789222"></a>

## Eigen::LDLT::LDLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 130 · function

```
Eigen::LDLT::LDLT(EigenBase<InputType> & matrix)
```

AST · строки 130–138

```
131 Инициализирует — : m_matrix(matrix.derived()), m_transpositions(matrix.rows()), m_temporary(matrix.rows()), m_sign(internal::ZeroSign), m_isInitialized(false)
137 Вызывает compute(matrix.derived())
```

<a id="sym-1789223"></a>

## Eigen::LDLT::setZero

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 143 · function

```
void Eigen::LDLT::setZero()
```

Выполняет присваивание m_isInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в m_isInitialized значение false
```

<a id="sym-1789224"></a>

## Eigen::LDLT::matrixU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 149 · function

```
Traits::MatrixU Eigen::LDLT::matrixU() const
```

AST · строки 149–153

```
151 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
152 Возвращает Traits::getU(m_matrix)
```

<a id="sym-1789225"></a>

## Eigen::LDLT::matrixL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 156 · function

```
Traits::MatrixL Eigen::LDLT::matrixL() const
```

AST · строки 156–160

```
158 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
159 Возвращает Traits::getL(m_matrix)
```

<a id="sym-1789226"></a>

## Eigen::LDLT::transpositionsP

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 164 · function

```
const TranspositionType & Eigen::LDLT::transpositionsP() const
```

Границы Ctags · строки 164–168

```
166 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
167 Возвращает m_transpositions
```

<a id="sym-1789227"></a>

## Eigen::LDLT::vectorD

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 171 · function

```
Diagonal<const MatrixType> Eigen::LDLT::vectorD() const
```

AST · строки 171–175

```
173 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
174 Возвращает m_matrix.diagonal()
```

<a id="sym-1789228"></a>

## Eigen::LDLT::isPositive

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 178 · function

```
bool Eigen::LDLT::isPositive() const
```

AST · строки 178–182

```
180 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
181 Возвращает m_sign == internal::PositiveSemiDef || m_sign == internal::ZeroSign
```

<a id="sym-1789229"></a>

## Eigen::LDLT::isNegative

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 185 · function

```
bool Eigen::LDLT::isNegative(void) const
```

AST · строки 185–189

```
187 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
188 Возвращает m_sign == internal::NegativeSemiDef || m_sign == internal::ZeroSign
```

<a id="sym-1789230"></a>

## Eigen::LDLT::solve

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 209 · prototype

```
const Solve<LDLT,Rhs> Eigen::LDLT::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789231"></a>

## Eigen::LDLT::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 213 · prototype

```
bool Eigen::LDLT::solveInPlace(MatrixBase<Derived> & bAndX) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789257)

<a id="sym-1789232"></a>

## Eigen::LDLT::compute

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 216 · prototype

```
LDLT & Eigen::LDLT::compute(const EigenBase<InputType> & matrix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 120](symbols-1790.md#sym-1789221) · [строка 137](symbols-1790.md#sym-1789222)

<a id="sym-1789233"></a>

## Eigen::LDLT::rcond

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 221 · function

```
RealScalar Eigen::LDLT::rcond() const
```

AST · строки 221–225

```
223 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
224 Возвращает internal::rcond_estimate_helper(m_l1_norm, *this)
```

<a id="sym-1789234"></a>

## Eigen::LDLT::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 228 · prototype

```
LDLT & Eigen::LDLT::rankUpdate(const MatrixBase<Derived> & w,const RealScalar & alpha=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789235"></a>

## Eigen::LDLT::matrixLDLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 234 · function

```
const MatrixType & Eigen::LDLT::matrixLDLT() const
```

Границы Ctags · строки 234–238

```
236 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
237 Возвращает m_matrix
```

<a id="sym-1789236"></a>

## Eigen::LDLT::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 240 · prototype

```
MatrixType Eigen::LDLT::reconstructedMatrix() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789258)

<a id="sym-1789237"></a>

## Eigen::LDLT::adjoint

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 247 · function

```
const LDLT & Eigen::LDLT::adjoint() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 247–247

```
247 Возвращает *this
```

<a id="sym-1789238"></a>

## Eigen::LDLT::rows

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 249 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::LDLT::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 249–249

```
249 Возвращает m_matrix.rows()
```

<a id="sym-1789239"></a>

## Eigen::LDLT::cols

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 250 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::LDLT::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–250

```
250 Возвращает m_matrix.cols()
```

<a id="sym-1789240"></a>

## Eigen::LDLT::info

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 257 · function

```
ComputationInfo Eigen::LDLT::info() const
```

AST · строки 257–261

```
259 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
260 Возвращает m_info
```

<a id="sym-1789241"></a>

## Eigen::LDLT::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 265 · prototype

```
void Eigen::LDLT::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789255)

<a id="sym-1789242"></a>

## Eigen::LDLT::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 268 · prototype

```
void Eigen::LDLT::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789256)

<a id="sym-1789243"></a>

## Eigen::LDLT::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 273 · function

```
void Eigen::LDLT::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1789244"></a>

## Eigen::internal::ldlt_inplace::unblocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 300 · function

```
bool Eigen::internal::ldlt_inplace::unblocked(MatrixType & mat,TranspositionType & transpositions,Workspace & temp,SignMatrix & sign)
```

AST · строки 300–403

```
302 Объявляет — using std::abs;
303 Операция — typedef typename MatrixType::Scalar Scalar;
304 Операция — typedef typename MatrixType::RealScalar RealScalar;
305 Операция — typedef typename TranspositionType::StorageIndex IndexType;
306 Вызывает eigen_assert(mat.rows()==mat.cols())
307 Объявляет — const Index size = mat.rows();
308 Объявляет — bool found_zero_pivot = false;
309 Объявляет — bool ret = true;
311 Если (size <= 1)
313   Вызывает transpositions.setIdentity()
314   Если (size==0)
314     Записывает в sign значение ZeroSign
315   Иначе
315     Если (numext::real(mat.coeff(0,0)) > static_cast<RealScalar>(0) )
315       Записывает в sign значение PositiveSemiDef
316     Иначе
316       Если (numext::real(mat.coeff(0,0)) < static_cast<RealScalar>(0))
316         Записывает в sign значение NegativeSemiDef
317       Иначе
317         Записывает в sign значение ZeroSign
318   Возвращает true
321 Цикл — for (Index k = 0; k < size; ++k)
324   Объявляет — Index index_of_biggest_in_corner;
325   Вызывает mat.diagonal().tail(size-k).cwiseAbs().maxCoeff(&index_of_biggest_in_corner)
326   Обновляет index_of_biggest_in_corner операцией += с k
328   Записывает в transpositions.coeffRef(k) значение IndexType(index_of_biggest_in_corner)
329   Если (k != index_of_biggest_in_corner)
333     Объявляет — Index s = size-index_of_biggest_in_corner-1;
334     Вызывает mat.row(k).head(k).swap(mat.row(index_of_biggest_in_corner).head(k))
335     Вызывает mat.col(k).tail(s).swap(mat.col(index_of_biggest_in_corner).tail(s))
336     Вызывает std::swap(mat.coeffRef(k,k),mat.coeffRef(index_of_biggest_in_corner,index_of_biggest_in_corner))
337     Цикл — for(Index i=k+1;i<index_of_biggest_in_corner;++i)
339       Объявляет — Scalar tmp = mat.coeffRef(i,k);
340       Записывает в mat.coeffRef(i,k) значение numext::conj(mat.coeffRef(index_of_biggest_in_corner,i))
341       Записывает в mat.coeffRef(index_of_biggest_in_corner,i) значение numext::conj(tmp)
343     Если (NumTraits<Scalar>::IsComplex)
344       Записывает в mat.coeffRef(index_of_biggest_in_corner,k) значение numext::conj(mat.coeff(index_of_biggest_in_corner,k))
351   Объявляет — Index rs = size - k - 1;
352   Объявляет — Block<MatrixType,Dynamic,1> A21(mat,k+1,k,rs,1);
353   Объявляет — Block<MatrixType,1,Dynamic> A10(mat,k,0,1,k);
354   Объявляет — Block<MatrixType,Dynamic,Dynamic> A20(mat,k+1,0,rs,k);
356   Если (k>0)
358     Записывает в temp.head(k) значение mat.diagonal().real().head(k).asDiagonal() * A10.adjoint()
359     Обновляет mat.coeffRef(k,k) операцией -= с (A10 * temp.head(k)).value()
360     Если (rs>0)
361       Обновляет A21.noalias() операцией -= с A20 * temp.head(k)
368   Объявляет — RealScalar realAkk = numext::real(mat.coeffRef(k,k));
369   Объявляет — bool pivot_is_valid = (abs(realAkk) > RealScalar(0));
371   Если (k==0 && !pivot_is_valid)
375     Записывает в sign значение ZeroSign
376     Цикл — for(Index j = 0; j<size; ++j)
378       Записывает в transpositions.coeffRef(j) значение IndexType(j)
379       Записывает в ret значение ret && (mat.col(j).tail(size-j-1).array()==Scalar(0)).all()
381     Возвращает ret
384   Если ((rs>0) && pivot_is_valid)
385     Обновляет A21 операцией /= с realAkk
386   Иначе
386     Если (rs>0)
387       Записывает в ret значение ret && (A21.array()==Scalar(0)).all()
389   Если (found_zero_pivot && pivot_is_valid)
389     Записывает в ret значение false
390   Иначе
390     Если (!pivot_is_valid)
390       Записывает в found_zero_pivot значение true
392   Если (sign == PositiveSemiDef)
393     Если (realAkk < static_cast<RealScalar>(0))
393       Записывает в sign значение Indefinite
394   Иначе
394     Если (sign == NegativeSemiDef)
395       Если (realAkk > static_cast<RealScalar>(0))
395         Записывает в sign значение Indefinite
396     Иначе
396       Если (sign == ZeroSign)
397         Если (realAkk > static_cast<RealScalar>(0))
397           Записывает в sign значение PositiveSemiDef
398         Иначе
398           Если (realAkk < static_cast<RealScalar>(0))
398             Записывает в sign значение NegativeSemiDef
402 Возвращает ret
```

<a id="sym-1789245"></a>

## Eigen::internal::ldlt_inplace::updateInPlace

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 413 · function

```
bool Eigen::internal::ldlt_inplace::updateInPlace(MatrixType & mat,MatrixBase<WDerived> & w,const typename MatrixType::RealScalar & sigma=1)
```

AST · строки 413–448

```
415 Объявляет — using numext::isfinite;
416 Операция — typedef typename MatrixType::Scalar Scalar;
417 Операция — typedef typename MatrixType::RealScalar RealScalar;
419 Объявляет — const Index size = mat.rows();
420 Вызывает eigen_assert(mat.cols() == size && w.size()==size)
422 Объявляет — RealScalar alpha = 1;
425 Цикл — for (Index j = 0; j < size; j++)
428   Если (!(isfinite)(alpha))
429     Выходит из ближайшего цикла или switch — break;
432   Объявляет — RealScalar dj = numext::real(mat.coeff(j,j));
433   Объявляет — Scalar wj = w.coeff(j);
434   Объявляет — RealScalar swj2 = sigma*numext::abs2(wj);
435   Объявляет — RealScalar gamma = dj*alpha + swj2;
437   Обновляет mat.coeffRef(j,j) операцией += с swj2/alpha
438   Обновляет alpha операцией += с swj2/dj
442   Объявляет — Index rs = size-j-1;
443   Обновляет w.tail(rs) операцией -= с wj * mat.col(j).tail(rs)
444   Если (gamma != 0)
445     Обновляет mat.col(j).tail(rs) операцией += с (sigma*numext::conj(wj)/gamma)*w.tail(rs)
447 Возвращает true
```

<a id="sym-1789246"></a>

## Eigen::internal::ldlt_inplace::update

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 451 · function

```
bool Eigen::internal::ldlt_inplace::update(MatrixType & mat,const TranspositionType & transpositions,Workspace & tmp,const WType & w,const typename MatrixType::RealScalar & sigma=1)
```

AST · строки 451–457

```
454 Записывает в tmp значение transpositions * w
456 Возвращает ldlt_inplace<Lower>::updateInPlace(mat,tmp,sigma)
```

<a id="sym-1789247"></a>

## Eigen::internal::ldlt_inplace::unblocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 463 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::ldlt_inplace::unblocked(MatrixType & mat,TranspositionType & transpositions,Workspace & temp,SignMatrix & sign)
```

AST · строки 463–467

```
465 Объявляет — Transpose<MatrixType> matt(mat);
466 Возвращает ldlt_inplace<Lower>::unblocked(matt, transpositions, temp, sign)
```

<a id="sym-1789248"></a>

## Eigen::internal::ldlt_inplace::update

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 470 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::ldlt_inplace::update(MatrixType & mat,TranspositionType & transpositions,Workspace & tmp,WType & w,const typename MatrixType::RealScalar & sigma=1)
```

AST · строки 470–474

```
472 Объявляет — Transpose<MatrixType> matt(mat);
473 Возвращает ldlt_inplace<Lower>::update(matt, transpositions, tmp, w.conjugate(), sigma)
```

<a id="sym-1789249"></a>

## Eigen::internal::LDLT_Traits::getL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 481 · function

```
MatrixL Eigen::internal::LDLT_Traits::getL(const MatrixType & m)
```

Возвращает результат MatrixL с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает MatrixL(m)
```

<a id="sym-1789250"></a>

## Eigen::internal::LDLT_Traits::getU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 482 · function

```
MatrixU Eigen::internal::LDLT_Traits::getU(const MatrixType & m)
```

AST · строки 482–482

```
482 Возвращает MatrixU(m.adjoint())
```

<a id="sym-1789251"></a>

## Eigen::internal::LDLT_Traits::getL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 489 · function

```
MatrixL Eigen::internal::LDLT_Traits::getL(const MatrixType & m)
```

AST · строки 489–489

```
489 Возвращает MatrixL(m.adjoint())
```

<a id="sym-1789252"></a>

## Eigen::internal::LDLT_Traits::getU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 490 · function

```
MatrixU Eigen::internal::LDLT_Traits::getU(const MatrixType & m)
```

Возвращает результат MatrixU с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает MatrixU(m)
```

<a id="sym-1789253"></a>

## Eigen::LDLT::compute

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 499 · function

```
LDLT<MatrixType,_UpLo> & Eigen::LDLT::compute(const EigenBase<InputType> & a)
```

Границы Ctags · строки 499–530

```
501 Вызывает check_template_parameters()
503 Вызывает eigen_assert(a.rows()==a.cols())
504 Объявляет — const Index size = a.rows();
506 Записывает в m_matrix значение a.derived()
509 Записывает в m_l1_norm значение RealScalar(0)
511 Цикл — for (Index col = 0; col < size; ++col)
512   Объявляет — RealScalar abs_col_sum;
513   Если (_UpLo == Lower)
514     Записывает в abs_col_sum значение m_matrix.col(col).tail(size - col).template lpNorm<1>() + m_matrix.row(col).head(col).template lpNorm<1>()
515   Иначе
516     Записывает в abs_col_sum значение m_matrix.col(col).head(col).template lpNorm<1>() + m_matrix.row(col).tail(size - col).template lpNorm<1>()
517   Если (abs_col_sum > m_l1_norm)
518     Записывает в m_l1_norm значение abs_col_sum
521 Вызывает m_transpositions.resize(size)
522 Записывает в m_isInitialized значение false
523 Вызывает m_temporary.resize(size)
524 Записывает в m_sign значение internal::ZeroSign
526 Записывает в m_info значение internal::ldlt_inplace<UpLo>::unblocked(m_matrix, m_transpositions, m_temporary, m_sign) ? Success : NumericalIssue
528 Записывает в m_isInitialized значение true
529 Возвращает *this
```

<a id="sym-1789254"></a>

## Eigen::LDLT::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 539 · function

```
LDLT<MatrixType,_UpLo> & Eigen::LDLT::rankUpdate(const MatrixBase<Derived> & w,const typename LDLT<MatrixType,_UpLo>::RealScalar & sigma)
```

Границы Ctags · строки 539–562

```
541 Операция — typedef typename TranspositionType::StorageIndex IndexType;
542 Объявляет — const Index size = w.rows();
543 Если (m_isInitialized)
545   Вызывает eigen_assert(m_matrix.rows()==size)
547 Иначе
549   Вызывает m_matrix.resize(size,size)
550   Вызывает m_matrix.setZero()
551   Вызывает m_transpositions.resize(size)
552   Цикл — for (Index i = 0; i < size; i++)
553     Записывает в m_transpositions.coeffRef(i) значение IndexType(i)
554   Вызывает m_temporary.resize(size)
555   Записывает в m_sign значение sigma>=0 ? internal::PositiveSemiDef : internal::NegativeSemiDef
556   Записывает в m_isInitialized значение true
559 Вызывает internal::ldlt_inplace<UpLo>::update(m_matrix, m_transpositions, m_temporary, w, sigma)
561 Возвращает *this
```

<a id="sym-1789255"></a>

## Eigen::LDLT::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 567 · function

```
void Eigen::LDLT::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 567–570

```
569 Вызывает _solve_impl_transposed<true>(rhs, dst)
```

<a id="sym-1789256"></a>

## Eigen::LDLT::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 574 · function

```
void Eigen::LDLT::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 574–611

```
577 Записывает в dst значение m_transpositions * rhs
581 Вызывает matrixL().template conjugateIf<!Conjugate>().solveInPlace(dst)
586 Объявляет — using std::abs;
587 Объявляет — const typename Diagonal<const MatrixType>::RealReturnType vecD(vectorD());
595 Объявляет — RealScalar tolerance = (std::numeric_limits<RealScalar>::min)();
596 Цикл — for (Index i = 0; i < vecD.size(); ++i)
598   Если (abs(vecD(i)) > tolerance)
599     Обновляет dst.row(i) операцией /= с vecD(i)
600   Иначе
601     Вызывает dst.row(i).setZero()
606 Вызывает matrixL().transpose().template conjugateIf<Conjugate>().solveInPlace(dst)
610 Записывает в dst значение m_transpositions.transpose() * dst
```

<a id="sym-1789257"></a>

## Eigen::LDLT::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 629 · function

```
bool Eigen::LDLT::solveInPlace(MatrixBase<Derived> & bAndX) const
```

AST · строки 629–637

```
631 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
632 Вызывает eigen_assert(m_matrix.rows() == bAndX.rows())
634 Записывает в bAndX значение this->solve(bAndX)
636 Возвращает true
```

<a id="sym-1789258"></a>

## Eigen::LDLT::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 643 · function

```
MatrixType Eigen::LDLT::reconstructedMatrix() const
```

AST · строки 643–662

```
645 Вызывает eigen_assert(m_isInitialized && "LDLT is not initialized.")
646 Объявляет — const Index size = m_matrix.rows();
647 Объявляет — MatrixType res(size,size);
650 Вызывает res.setIdentity()
651 Записывает в res значение transpositionsP() * res
653 Записывает в res значение matrixU() * res
655 Записывает в res значение vectorD().real().asDiagonal() * res
657 Записывает в res значение matrixL() * res
659 Записывает в res значение transpositionsP().transpose() * res
661 Возвращает res
```

<a id="sym-1789259"></a>

## Eigen::SelfAdjointView::ldlt

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 670 · function

```
const LDLT<typename SelfAdjointView<MatrixType,UpLo>::PlainObject,UpLo> Eigen::SelfAdjointView::ldlt() const
```

AST · строки 670–673

```
672 Возвращает LDLT<PlainObject,UpLo>(m_matrix)
```

<a id="sym-1789260"></a>

## Eigen::MatrixBase::ldlt

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LDLT.h, строка 681 · function

```
const LDLT<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::ldlt() const
```

AST · строки 681–684

```
683 Возвращает LDLT<PlainObject>(derived())
```

<a id="sym-1789261"></a>

## Eigen::LLT::LLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 93 · function

```
Eigen::LLT::LLT()
```

AST · строки 93–93

```
93 Инициализирует — : m_matrix(), m_isInitialized(false)
93 Пустое тело функции.
```

<a id="sym-1789262"></a>

## Eigen::LLT::LLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 101 · function

```
Eigen::LLT::LLT(Index size)
```

AST · строки 101–102

```
101 Инициализирует — : m_matrix(size, size), m_isInitialized(false)
102 Пустое тело функции.
```

<a id="sym-1789263"></a>

## Eigen::LLT::LLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 105 · function

```
Eigen::LLT::LLT(const EigenBase<InputType> & matrix)
```

AST · строки 105–110

```
106 Инициализирует — : m_matrix(matrix.rows(), matrix.cols()), m_isInitialized(false)
109 Вызывает compute(matrix.derived())
```

<a id="sym-1789264"></a>

## Eigen::LLT::LLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 120 · function

```
Eigen::LLT::LLT(EigenBase<InputType> & matrix)
```

AST · строки 120–125

```
121 Инициализирует — : m_matrix(matrix.derived()), m_isInitialized(false)
124 Вызывает compute(matrix.derived())
```

<a id="sym-1789265"></a>

## Eigen::LLT::matrixU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 128 · function

```
Traits::MatrixU Eigen::LLT::matrixU() const
```

AST · строки 128–132

```
130 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
131 Возвращает Traits::getU(m_matrix)
```

<a id="sym-1789266"></a>

## Eigen::LLT::matrixL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 135 · function

```
Traits::MatrixL Eigen::LLT::matrixL() const
```

AST · строки 135–139

```
137 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
138 Возвращает Traits::getL(m_matrix)
```

<a id="sym-1789267"></a>

## Eigen::LLT::solve

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 154 · prototype

```
const Solve<LLT,Rhs> Eigen::LLT::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789268"></a>

## Eigen::LLT::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 158 · prototype

```
void Eigen::LLT::solveInPlace(const MatrixBase<Derived> & bAndX) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789298)

<a id="sym-1789269"></a>

## Eigen::LLT::compute

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 161 · prototype

```
LLT & Eigen::LLT::compute(const EigenBase<InputType> & matrix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1790.md#sym-1789263) · [строка 124](symbols-1790.md#sym-1789264)

<a id="sym-1789270"></a>

## Eigen::LLT::rcond

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 166 · function

```
RealScalar Eigen::LLT::rcond() const
```

AST · строки 166–171

```
168 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
169 Вызывает eigen_assert(m_info == Success && "LLT failed because matrix appears to be negative")
170 Возвращает internal::rcond_estimate_helper(m_l1_norm, *this)
```

<a id="sym-1789271"></a>

## Eigen::LLT::matrixLLT

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 177 · function

```
const MatrixType & Eigen::LLT::matrixLLT() const
```

Границы Ctags · строки 177–181

```
179 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
180 Возвращает m_matrix
```

<a id="sym-1789272"></a>

## Eigen::LLT::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 183 · prototype

```
MatrixType Eigen::LLT::reconstructedMatrix() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789299)

<a id="sym-1789273"></a>

## Eigen::LLT::info

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 191 · function

```
ComputationInfo Eigen::LLT::info() const
```

AST · строки 191–195

```
193 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
194 Возвращает m_info
```

<a id="sym-1789274"></a>

## Eigen::LLT::adjoint

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 202 · function

```
const LLT & Eigen::LLT::adjoint() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 202–202

```
202 Возвращает *this
```

<a id="sym-1789275"></a>

## Eigen::LLT::rows

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 204 · function

```
EIGEN_CONSTEXPR Index Eigen::LLT::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–204

```
204 Возвращает m_matrix.rows()
```

<a id="sym-1789276"></a>

## Eigen::LLT::cols

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 205 · function

```
EIGEN_CONSTEXPR Index Eigen::LLT::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–205

```
205 Возвращает m_matrix.cols()
```

<a id="sym-1789277"></a>

## Eigen::LLT::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 208 · prototype

```
LLT & Eigen::LLT::rankUpdate(const VectorType & vec,const RealScalar & sigma=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789278"></a>

## Eigen::LLT::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 212 · prototype

```
void Eigen::LLT::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789296)

<a id="sym-1789279"></a>

## Eigen::LLT::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 215 · prototype

```
void Eigen::LLT::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789297)

<a id="sym-1789280"></a>

## Eigen::LLT::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 220 · function

```
void Eigen::LLT::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1789281"></a>

## Eigen::internal::llt_rank_update_lower

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 240 · function

```
Index Eigen::internal::llt_rank_update_lower(MatrixType & mat,const VectorType & vec,const typename MatrixType::RealScalar & sigma)
```

AST · строки 240–307

```
242 Объявляет — using std::sqrt;
243 Операция — typedef typename MatrixType::Scalar Scalar;
244 Операция — typedef typename MatrixType::RealScalar RealScalar;
245 Операция — typedef typename MatrixType::ColXpr ColXpr;
246 Операция — typedef typename internal::remove_all<ColXpr>::type ColXprCleaned;
247 Операция — typedef typename ColXprCleaned::SegmentReturnType ColXprSegment;
248 Операция — typedef Matrix<Scalar,Dynamic,1> TempVectorType;
249 Операция — typedef typename TempVectorType::SegmentReturnType TempVecSegment;
251 Объявляет — Index n = mat.cols();
252 Вызывает eigen_assert(mat.rows()==n && vec.size()==n)
254 Объявляет — TempVectorType temp;
256 Если (sigma>0)
261   Записывает в temp значение sqrt(sigma) * vec
263   Цикл — for(Index i=0; i<n; ++i)
265     Объявляет — JacobiRotation<Scalar> g;
266     Вызывает g.makeGivens(mat(i,i), -temp(i), &mat(i,i))
268     Объявляет — Index rs = n-i-1;
269     Если (rs>0)
271       Объявляет — ColXprSegment x(mat.col(i).tail(rs));
272       Объявляет — TempVecSegment y(temp.tail(rs));
273       Вызывает apply_rotation_in_the_plane(x, y, g)
277 Иначе
279   Записывает в temp значение vec
280   Объявляет — RealScalar beta = 1;
281   Цикл — for(Index j=0; j<n; ++j)
283     Объявляет — RealScalar Ljj = numext::real(mat.coeff(j,j));
284     Объявляет — RealScalar dj = numext::abs2(Ljj);
285     Объявляет — Scalar wj = temp.coeff(j);
286     Объявляет — RealScalar swj2 = sigma*numext::abs2(wj);
287     Объявляет — RealScalar gamma = dj*beta + swj2;
289     Объявляет — RealScalar x = dj + swj2/beta;
290     Если (x<=RealScalar(0))
291       Возвращает j
292     Объявляет — RealScalar nLjj = sqrt(x);
293     Записывает в mat.coeffRef(j,j) значение nLjj
294     Обновляет beta операцией += с swj2/dj
297     Объявляет — Index rs = n-j-1;
298     Если (rs)
300       Обновляет temp.tail(rs) операцией -= с (wj/Ljj) * mat.col(j).tail(rs)
301       Если (gamma != 0)
302         Записывает в mat.col(j).tail(rs) значение (nLjj/Ljj) * mat.col(j).tail(rs) + (nLjj * sigma*numext::conj(wj)/gamma)*temp.tail(rs)
306 Возвращает -1
```

<a id="sym-1789282"></a>

## Eigen::internal::llt_inplace::unblocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 313 · function

```
Index Eigen::internal::llt_inplace::unblocked(MatrixType & mat)
```

AST · строки 313–336

```
315 Объявляет — using std::sqrt;
317 Вызывает eigen_assert(mat.rows()==mat.cols())
318 Объявляет — const Index size = mat.rows();
319 Цикл — for(Index k = 0; k < size; ++k)
321   Объявляет — Index rs = size-k-1;
323   Объявляет — Block<MatrixType,Dynamic,1> A21(mat,k+1,k,rs,1);
324   Объявляет — Block<MatrixType,1,Dynamic> A10(mat,k,0,1,k);
325   Объявляет — Block<MatrixType,Dynamic,Dynamic> A20(mat,k+1,0,rs,k);
327   Объявляет — RealScalar x = numext::real(mat.coeff(k,k));
328   Если (k>0)
328     Обновляет x операцией -= с A10.squaredNorm()
329   Если (x<=RealScalar(0))
330     Возвращает k
331   Записывает в mat.coeffRef(k,k) значение x = sqrt(x)
332   Если (k>0 && rs>0)
332     Обновляет A21.noalias() операцией -= с A20 * A10.adjoint()
333   Если (rs>0)
333     Обновляет A21 операцией /= с x
335 Возвращает -1
```

<a id="sym-1789283"></a>

## Eigen::internal::llt_inplace::blocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 339 · function

```
Index Eigen::internal::llt_inplace::blocked(MatrixType & m)
```

AST с фрагментами · строки 339–368

```
341 Вызывает eigen_assert(m.rows()==m.cols())
342 Объявляет — Index size = m.rows();
343 Если (size<32)
344   Возвращает unblocked(m)
346 Объявляет — Index blockSize = size/8;
347 Записывает в blockSize значение (blockSize/16)*16
348 Записывает в blockSize значение (std::min)((std::max)(blockSize,Index(8)), Index(128))
350 Цикл — for (Index k=0; k<size; k+=blockSize)
356   Объявляет — Index bs = (std::min)(blockSize, size-k);
357   Объявляет — Index rs = size - k - bs;
358   Объявляет — Block<MatrixType,Dynamic,Dynamic> A11(m,k, k, bs,bs);
359   Объявляет — Block<MatrixType,Dynamic,Dynamic> A21(m,k+bs,k, rs,bs);
360   Объявляет — Block<MatrixType,Dynamic,Dynamic> A22(m,k+bs,k+bs,rs,rs);
362   Объявляет — Index ret;
363   Если ((ret=unblocked(A11))>=0)
363     Возвращает k+ret
364   Если (rs>0)
364     Вызывает A11.adjoint().template triangularView<Upper>().template solveInPlace<OnTheRight>(A21)
365   Если (rs>0)
365     Вызывает A22.template selfadjointView<Lower>().rankUpdate(A21,typename NumTraits<RealScalar>::Literal(-1))
367 Возвращает -1
```

<a id="sym-1789284"></a>

## Eigen::internal::llt_inplace::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 371 · function

```
Index Eigen::internal::llt_inplace::rankUpdate(MatrixType & mat,const VectorType & vec,const RealScalar & sigma)
```

Возвращает результат Eigen::internal::llt_rank_update_lower с аргументами mat, vec, sigma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает Eigen::internal::llt_rank_update_lower(mat, vec, sigma)
```

<a id="sym-1789285"></a>

## Eigen::internal::llt_inplace::unblocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 382 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::llt_inplace::unblocked(MatrixType & mat)
```

AST · строки 382–386

```
384 Объявляет — Transpose<MatrixType> matt(mat);
385 Возвращает llt_inplace<Scalar, Lower>::unblocked(matt)
```

<a id="sym-1789286"></a>

## Eigen::internal::llt_inplace::blocked

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 388 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::llt_inplace::blocked(MatrixType & mat)
```

AST · строки 388–392

```
390 Объявляет — Transpose<MatrixType> matt(mat);
391 Возвращает llt_inplace<Scalar, Lower>::blocked(matt)
```

<a id="sym-1789287"></a>

## Eigen::internal::llt_inplace::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 394 · function

```
Index Eigen::internal::llt_inplace::rankUpdate(MatrixType & mat,const VectorType & vec,const RealScalar & sigma)
```

AST · строки 394–398

```
396 Объявляет — Transpose<MatrixType> matt(mat);
397 Возвращает llt_inplace<Scalar, Lower>::rankUpdate(matt, vec.conjugate(), sigma)
```

<a id="sym-1789288"></a>

## Eigen::internal::LLT_Traits::getL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 405 · function

```
MatrixL Eigen::internal::LLT_Traits::getL(const MatrixType & m)
```

Возвращает результат MatrixL с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает MatrixL(m)
```

<a id="sym-1789289"></a>

## Eigen::internal::LLT_Traits::getU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 406 · function

```
MatrixU Eigen::internal::LLT_Traits::getU(const MatrixType & m)
```

AST · строки 406–406

```
406 Возвращает MatrixU(m.adjoint())
```

<a id="sym-1789290"></a>

## Eigen::internal::LLT_Traits::inplace_decomposition

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 407 · function

```
bool Eigen::internal::LLT_Traits::inplace_decomposition(MatrixType & m)
```

AST · строки 407–408

```
408 Возвращает llt_inplace<typename MatrixType::Scalar, Lower>::blocked(m)==-1
```

<a id="sym-1789291"></a>

## Eigen::internal::LLT_Traits::getL

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 415 · function

```
MatrixL Eigen::internal::LLT_Traits::getL(const MatrixType & m)
```

AST · строки 415–415

```
415 Возвращает MatrixL(m.adjoint())
```

<a id="sym-1789292"></a>

## Eigen::internal::LLT_Traits::getU

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 416 · function

```
MatrixU Eigen::internal::LLT_Traits::getU(const MatrixType & m)
```

Возвращает результат MatrixU с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает MatrixU(m)
```

<a id="sym-1789293"></a>

## Eigen::internal::LLT_Traits::inplace_decomposition

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 417 · function

```
bool Eigen::internal::LLT_Traits::inplace_decomposition(MatrixType & m)
```

AST · строки 417–418

```
418 Возвращает llt_inplace<typename MatrixType::Scalar, Upper>::blocked(m)==-1
```

<a id="sym-1789294"></a>

## Eigen::LLT::compute

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 432 · function

```
LLT<MatrixType,_UpLo> & Eigen::LLT::compute(const EigenBase<InputType> & a)
```

Границы Ctags · строки 432–460

```
434 Вызывает check_template_parameters()
436 Вызывает eigen_assert(a.rows()==a.cols())
437 Объявляет — const Index size = a.rows();
438 Вызывает m_matrix.resize(size, size)
439 Если (!internal::is_same_dense(m_matrix, a.derived()))
440   Записывает в m_matrix значение a.derived()
443 Записывает в m_l1_norm значение RealScalar(0)
445 Цикл — for (Index col = 0; col < size; ++col)
446   Объявляет — RealScalar abs_col_sum;
447   Если (_UpLo == Lower)
448     Записывает в abs_col_sum значение m_matrix.col(col).tail(size - col).template lpNorm<1>() + m_matrix.row(col).head(col).template lpNorm<1>()
449   Иначе
450     Записывает в abs_col_sum значение m_matrix.col(col).head(col).template lpNorm<1>() + m_matrix.row(col).tail(size - col).template lpNorm<1>()
451   Если (abs_col_sum > m_l1_norm)
452     Записывает в m_l1_norm значение abs_col_sum
455 Записывает в m_isInitialized значение true
456 Объявляет — bool ok = Traits::inplace_decomposition(m_matrix);
457 Записывает в m_info значение ok ? Success : NumericalIssue
459 Возвращает *this
```

<a id="sym-1789295"></a>

## Eigen::LLT::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 469 · function

```
LLT<_MatrixType,_UpLo> & Eigen::LLT::rankUpdate(const VectorType & v,const RealScalar & sigma)
```

Границы Ctags · строки 469–480

```
471 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(VectorType)
472 Вызывает eigen_assert(v.size()==m_matrix.cols())
473 Вызывает eigen_assert(m_isInitialized)
474 Если (internal::llt_inplace<typename MatrixType::Scalar, UpLo>::rankUpdate(m_matrix,v,sigma)>=0)
475   Записывает в m_info значение NumericalIssue
476 Иначе
477   Записывает в m_info значение Success
479 Возвращает *this
```

<a id="sym-1789296"></a>

## Eigen::LLT::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 485 · function

```
void Eigen::LLT::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 485–488

```
487 Вызывает _solve_impl_transposed<true>(rhs, dst)
```

<a id="sym-1789297"></a>

## Eigen::LLT::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 492 · function

```
void Eigen::LLT::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 492–498

```
494 Записывает в dst значение rhs
496 Вызывает matrixL().template conjugateIf<!Conjugate>().solveInPlace(dst)
497 Вызывает matrixU().template conjugateIf<!Conjugate>().solveInPlace(dst)
```

<a id="sym-1789298"></a>

## Eigen::LLT::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 516 · function

```
void Eigen::LLT::solveInPlace(const MatrixBase<Derived> & bAndX) const
```

AST · строки 516–522

```
518 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
519 Вызывает eigen_assert(m_matrix.rows()==bAndX.rows())
520 Вызывает matrixL().solveInPlace(bAndX)
521 Вызывает matrixU().solveInPlace(bAndX)
```

<a id="sym-1789299"></a>

## Eigen::LLT::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 528 · function

```
MatrixType Eigen::LLT::reconstructedMatrix() const
```

AST · строки 528–532

```
530 Вызывает eigen_assert(m_isInitialized && "LLT is not initialized.")
531 Возвращает matrixL() * matrixL().adjoint().toDenseMatrix()
```

<a id="sym-1789300"></a>

## Eigen::MatrixBase::llt

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 540 · function

```
const LLT<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::llt() const
```

AST · строки 540–543

```
542 Возвращает LLT<PlainObject>(derived())
```

<a id="sym-1789301"></a>

## Eigen::SelfAdjointView::llt

Source/ThirdParty/Eigen/Eigen/src/Cholesky/LLT.h, строка 551 · function

```
const LLT<typename SelfAdjointView<MatrixType,UpLo>::PlainObject,UpLo> Eigen::SelfAdjointView::llt() const
```

AST · строки 551–554

```
553 Возвращает LLT<PlainObject,UpLo>(m_matrix)
```

<a id="sym-1789302"></a>

## Eigen::internal::cholmod_configure_matrix::run

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 21 · function

```
void Eigen::internal::cholmod_configure_matrix::run(CholmodType & mat)
```

AST · строки 21–24

```
22 Записывает в mat.xtype значение CHOLMOD_REAL
23 Записывает в mat.dtype значение CHOLMOD_DOUBLE
```

<a id="sym-1789303"></a>

## Eigen::internal::cholmod_configure_matrix::run

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 29 · function

```
void Eigen::internal::cholmod_configure_matrix::run(CholmodType & mat)
```

AST · строки 29–32

```
30 Записывает в mat.xtype значение CHOLMOD_COMPLEX
31 Записывает в mat.dtype значение CHOLMOD_DOUBLE
```

<a id="sym-1789304"></a>

## Eigen::viewAsCholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 58 · function

```
cholmod_sparse Eigen::viewAsCholmod(Ref<SparseMatrix<_Scalar,_Options,_StorageIndex>> mat)
```

AST · строки 58–102

```
60 Объявляет — cholmod_sparse res;
61 Записывает в res.nzmax значение mat.nonZeros()
62 Записывает в res.nrow значение mat.rows()
63 Записывает в res.ncol значение mat.cols()
64 Записывает в res.p значение mat.outerIndexPtr()
65 Записывает в res.i значение mat.innerIndexPtr()
66 Записывает в res.x значение mat.valuePtr()
67 Записывает в res.z значение 0
68 Записывает в res.sorted значение 1
69 Если (mat.isCompressed())
71   Записывает в res.packed значение 1
72   Записывает в res.nz значение 0
74 Иначе
76   Записывает в res.packed значение 0
77   Записывает в res.nz значение mat.innerNonZeroPtr()
80 Записывает в res.dtype значение 0
81 Записывает в res.stype значение -1
83 Если (internal::is_same<_StorageIndex,int>::value)
85   Записывает в res.itype значение CHOLMOD_INT
87 Иначе
87   Если (internal::is_same<_StorageIndex,SuiteSparse_long>::value)
89     Записывает в res.itype значение CHOLMOD_LONG
91   Иначе
93     Вызывает eigen_assert(false && "Index type not supported yet")
97 Вызывает internal::cholmod_configure_matrix<_Scalar>::run(res)
99 Записывает в res.stype значение 0
101 Возвращает res
```

<a id="sym-1789305"></a>

## Eigen::viewAsCholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 105 · function

```
const cholmod_sparse Eigen::viewAsCholmod(const SparseMatrix<_Scalar,_Options,_Index> & mat)
```

AST · строки 105–109

```
107 Объявляет — cholmod_sparse res = viewAsCholmod(Ref<SparseMatrix<_Scalar,_Options,_Index> >(mat.const_cast_derived()));
108 Возвращает res
```

<a id="sym-1789306"></a>

## Eigen::viewAsCholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 112 · function

```
const cholmod_sparse Eigen::viewAsCholmod(const SparseVector<_Scalar,_Options,_Index> & mat)
```

AST · строки 112–116

```
114 Объявляет — cholmod_sparse res = viewAsCholmod(Ref<SparseMatrix<_Scalar,_Options,_Index> >(mat.const_cast_derived()));
115 Возвращает res
```

<a id="sym-1789307"></a>

## Eigen::viewAsCholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 121 · function

```
cholmod_sparse Eigen::viewAsCholmod(const SparseSelfAdjointView<const SparseMatrix<_Scalar,_Options,_Index>,UpLo> & mat)
```

AST · строки 121–132

```
123 Объявляет — cholmod_sparse res = viewAsCholmod(Ref<SparseMatrix<_Scalar,_Options,_Index> >(mat.matrix().const_cast_derived()));
125 Если (UpLo==Upper)
125   Записывает в res.stype значение 1
126 Если (UpLo==Lower)
126   Записывает в res.stype значение -1
128 Вызывает EIGEN_STATIC_ASSERT((_Options & RowMajorBit) == 0 || NumTraits<_Scalar>::IsComplex == 0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
129 Если (_Options & RowMajorBit)
129   Обновляет res.stype операцией *= с -1
131 Возвращает res
```

<a id="sym-1789308"></a>

## Eigen::viewAsCholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 137 · function

```
cholmod_dense Eigen::viewAsCholmod(MatrixBase<Derived> & mat)
```

AST · строки 137–153

```
139 Вызывает EIGEN_STATIC_ASSERT((internal::traits<Derived>::Flags&RowMajorBit)==0,THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
140 Операция — typedef typename Derived::Scalar Scalar;
142 Объявляет — cholmod_dense res;
143 Записывает в res.nrow значение mat.rows()
144 Записывает в res.ncol значение mat.cols()
145 Записывает в res.nzmax значение res.nrow * res.ncol
146 Записывает в res.d значение Derived::IsVectorAtCompileTime ? mat.derived().size() : mat.derived().outerStride()
147 Записывает в res.x значение (void*)(mat.derived().data())
148 Записывает в res.z значение 0
150 Вызывает internal::cholmod_configure_matrix<Scalar>::run(res)
152 Возвращает res
```

<a id="sym-1789309"></a>

## Eigen::viewAsEigen

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 158 · function

```
MappedSparseMatrix<Scalar,Flags,StorageIndex> Eigen::viewAsEigen(cholmod_sparse & cm)
```

AST · строки 158–163

```
160 Возвращает MappedSparseMatrix<Scalar,Flags,StorageIndex> (cm.nrow, cm.ncol, static_cast<StorageIndex*>(cm.p)[cm.ncol], static_cast<StorageIndex*>(cm.p), static_cast<StorageIndex*>(cm.i),static_cast<Scalar*>(cm.x) )
```

<a id="sym-1789310"></a>

## Eigen::internal::EIGEN_CHOLMOD_SPECIALIZE0

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 177 · function

```
Eigen::internal::EIGEN_CHOLMOD_SPECIALIZE0(int,start)
```

Границы Ctags · строки 177–186

```
186 Возвращает cholmod_solve (sys, &L, &B, &Common)
```

<a id="sym-1789311"></a>

## Eigen::internal::cm_solve

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 187 · function

```
cholmod_dense * Eigen::internal::cm_solve(int sys,cholmod_factor & L,cholmod_dense & B,cholmod_common & Common)
```

AST · строки 187–187

```
187 Возвращает cholmod_l_solve (sys, &L, &B, &Common)
```

<a id="sym-1789312"></a>

## Eigen::internal::cm_spsolve

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 189 · function

```
cholmod_sparse * Eigen::internal::cm_spsolve(int sys,cholmod_factor & L,cholmod_sparse & B,cholmod_common & Common)
```

AST · строки 189–189

```
189 Возвращает cholmod_spsolve (sys, &L, &B, &Common)
```

<a id="sym-1789313"></a>

## Eigen::internal::cm_spsolve

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 190 · function

```
cholmod_sparse * Eigen::internal::cm_spsolve(int sys,cholmod_factor & L,cholmod_sparse & B,cholmod_common & Common)
```

AST · строки 190–190

```
190 Возвращает cholmod_l_spsolve (sys, &L, &B, &Common)
```

<a id="sym-1789314"></a>

## Eigen::internal::cm_factorize_p

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 193 · function

```
int Eigen::internal::cm_factorize_p(cholmod_sparse * A,double beta[2],_StorageIndex * fset,std::size_t fsize,cholmod_factor * L,cholmod_common & Common)
```

AST · строки 193–193

```
193 Возвращает cholmod_factorize_p (A, beta, fset, fsize, L, &Common)
```

<a id="sym-1789315"></a>

## Eigen::internal::cm_factorize_p

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 195 · function

```
int Eigen::internal::cm_factorize_p(cholmod_sparse * A,double beta[2],SuiteSparse_long * fset,std::size_t fsize,cholmod_factor * L,cholmod_common & Common)
```

AST · строки 195–195

```
195 Возвращает cholmod_l_factorize_p (A, beta, fset, fsize, L, &Common)
```

<a id="sym-1789316"></a>

## Eigen::CholmodBase::CholmodBase

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 234 · function

```
Eigen::CholmodBase::CholmodBase()
```

AST · строки 234–240

```
235 Инициализирует — : m_cholmodFactor(0), m_info(Success), m_factorizationIsOk(false), m_analysisIsOk(false)
237 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<double,RealScalar>::value), CHOLMOD_SUPPORTS_DOUBLE_PRECISION_ONLY)
238 Записывает в m_shiftOffset[0] значение m_shiftOffset[1] = 0.0
239 Вызывает internal::cm_start<StorageIndex>(m_cholmod)
```

<a id="sym-1789317"></a>

## Eigen::CholmodBase::CholmodBase

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 242 · function

```
Eigen::CholmodBase::CholmodBase(const MatrixType & matrix)
```

AST · строки 242–249

```
243 Инициализирует — : m_cholmodFactor(0), m_info(Success), m_factorizationIsOk(false), m_analysisIsOk(false)
245 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<double,RealScalar>::value), CHOLMOD_SUPPORTS_DOUBLE_PRECISION_ONLY)
246 Записывает в m_shiftOffset[0] значение m_shiftOffset[1] = 0.0
247 Вызывает internal::cm_start<StorageIndex>(m_cholmod)
248 Вызывает compute(matrix)
```

<a id="sym-1789318"></a>

## Eigen::CholmodBase::~CholmodBase

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 251 · function

```
Eigen::CholmodBase::~CholmodBase()
```

AST · строки 251–256

```
253 Если (m_cholmodFactor)
254   Вызывает internal::cm_free_factor<StorageIndex>(m_cholmodFactor, m_cholmod)
255 Вызывает internal::cm_finish<StorageIndex>(m_cholmod)
```

<a id="sym-1789319"></a>

## Eigen::CholmodBase::cols

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 258 · function

```
StorageIndex Eigen::CholmodBase::cols() const
```

AST · строки 258–258

```
258 Возвращает internal::convert_index<StorageIndex, Index>(m_cholmodFactor->n)
```

<a id="sym-1789320"></a>

## Eigen::CholmodBase::rows

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 259 · function

```
StorageIndex Eigen::CholmodBase::rows() const
```

AST · строки 259–259

```
259 Возвращает internal::convert_index<StorageIndex, Index>(m_cholmodFactor->n)
```

<a id="sym-1789321"></a>

## Eigen::CholmodBase::info

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 266 · function

```
ComputationInfo Eigen::CholmodBase::info() const
```

AST · строки 266–270

```
268 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
269 Возвращает m_info
```

<a id="sym-1789322"></a>

## Eigen::CholmodBase::compute

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 273 · function

```
Derived & Eigen::CholmodBase::compute(const MatrixType & matrix)
```

Границы Ctags · строки 273–278

```
275 Вызывает analyzePattern(matrix)
276 Вызывает factorize(matrix)
277 Возвращает derived()
```

<a id="sym-1789323"></a>

## Eigen::CholmodBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 286 · function

```
void Eigen::CholmodBase::analyzePattern(const MatrixType & matrix)
```

AST · строки 286–300

```
288 Если (m_cholmodFactor)
290   Вызывает internal::cm_free_factor<StorageIndex>(m_cholmodFactor, m_cholmod)
291   Записывает в m_cholmodFactor значение 0
293 Объявляет — cholmod_sparse A = viewAsCholmod(matrix.template selfadjointView<UpLo>());
294 Записывает в m_cholmodFactor значение internal::cm_analyze<StorageIndex>(A, m_cholmod)
296 Записывает в this->m_isInitialized значение true
297 Записывает в this->m_info значение Success
298 Записывает в m_analysisIsOk значение true
299 Записывает в m_factorizationIsOk значение false
```

<a id="sym-1789324"></a>

## Eigen::CholmodBase::factorize

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 308 · function

```
void Eigen::CholmodBase::factorize(const MatrixType & matrix)
```

AST · строки 308–317

```
310 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
311 Объявляет — cholmod_sparse A = viewAsCholmod(matrix.template selfadjointView<UpLo>());
312 Вызывает internal::cm_factorize_p<StorageIndex>(&A, m_shiftOffset, 0, 0, m_cholmodFactor, m_cholmod)
315 Записывает в this->m_info значение (m_cholmodFactor->minor == m_cholmodFactor->n ? Success : NumericalIssue)
316 Записывает в m_factorizationIsOk значение true
```

<a id="sym-1789325"></a>

## Eigen::CholmodBase::cholmod

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 321 · function

```
cholmod_common & Eigen::CholmodBase::cholmod()
```

Границы Ctags · строки 321–321

```
321 Возвращает m_cholmod
```

<a id="sym-1789326"></a>

## Eigen::CholmodBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 326 · function

```
void Eigen::CholmodBase::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

AST · строки 326–347

```
328 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or symbolic()/numeric()")
329 Объявляет — const Index size = m_cholmodFactor->n;
330 Вызывает EIGEN_UNUSED_VARIABLE(size)
331 Вызывает eigen_assert(size==b.rows())
334 Объявляет — Ref<const Matrix<typename Rhs::Scalar,Dynamic,Dynamic,ColMajor> > b_ref(b.derived());
336 Объявляет — cholmod_dense b_cd = viewAsCholmod(b_ref);
337 Объявляет — cholmod_dense* x_cd = internal::cm_solve<StorageIndex>(CHOLMOD_A, *m_cholmodFactor, b_cd, m_cholmod);
338 Если (!x_cd)
340   Записывает в this->m_info значение NumericalIssue
341   Завершает вызов без значения
345 Записывает в dest значение Matrix<Scalar,Dest::RowsAtCompileTime,Dest::ColsAtCompileTime>::Map(reinterpret_cast<Scalar*>(x_cd->x),b.rows(),b.cols())
346 Вызывает internal::cm_free_dense<StorageIndex>(x_cd, m_cholmod)
```

<a id="sym-1789327"></a>

## Eigen::CholmodBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 351 · function

```
void Eigen::CholmodBase::_solve_impl(const SparseMatrixBase<RhsDerived> & b,SparseMatrixBase<DestDerived> & dest) const
```

AST · строки 351–371

```
353 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or symbolic()/numeric()")
354 Объявляет — const Index size = m_cholmodFactor->n;
355 Вызывает EIGEN_UNUSED_VARIABLE(size)
356 Вызывает eigen_assert(size==b.rows())
359 Объявляет — Ref<SparseMatrix<typename RhsDerived::Scalar,ColMajor,typename RhsDerived::StorageIndex> > b_ref(b.const_cast_derived());
360 Объявляет — cholmod_sparse b_cs = viewAsCholmod(b_ref);
361 Объявляет — cholmod_sparse* x_cs = internal::cm_spsolve<StorageIndex>(CHOLMOD_A, *m_cholmodFactor, b_cs, m_cholmod);
362 Если (!x_cs)
364   Записывает в this->m_info значение NumericalIssue
365   Завершает вызов без значения
369 Записывает в dest.derived() значение viewAsEigen<typename DestDerived::Scalar,ColMajor,typename DestDerived::StorageIndex>(*x_cs)
370 Вызывает internal::cm_free_sparse<StorageIndex>(x_cs, m_cholmod)
```

<a id="sym-1789328"></a>

## Eigen::CholmodBase::setShift

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 384 · function

```
Derived & Eigen::CholmodBase::setShift(const RealScalar & offset)
```

Границы Ctags · строки 384–388

```
386 Записывает в m_shiftOffset[0] значение double(offset)
387 Возвращает derived()
```

<a id="sym-1789329"></a>

## Eigen::CholmodBase::determinant

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 391 · function

```
Scalar Eigen::CholmodBase::determinant() const
```

AST · строки 391–395

```
393 Объявляет — using std::exp;
394 Возвращает exp(logDeterminant())
```

<a id="sym-1789330"></a>

## Eigen::CholmodBase::logDeterminant

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 398 · function

```
Scalar Eigen::CholmodBase::logDeterminant() const
```

AST · строки 398–439

```
400 Объявляет — using std::log;
401 Объявляет — using numext::real;
402 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or symbolic()/numeric()")
404 Объявляет — RealScalar logDet = 0;
405 Объявляет — Scalar *x = static_cast<Scalar*>(m_cholmodFactor->x);
406 Если (m_cholmodFactor->is_super)
412   Объявляет — StorageIndex *super = static_cast<StorageIndex*>(m_cholmodFactor->super);
414   Объявляет — StorageIndex *pi = static_cast<StorageIndex*>(m_cholmodFactor->pi);
416   Объявляет — StorageIndex *px = static_cast<StorageIndex*>(m_cholmodFactor->px);
418   Объявляет — Index nb_super_nodes = m_cholmodFactor->nsuper;
419   Цикл — for (Index k=0; k < nb_super_nodes; ++k)
421     Объявляет — StorageIndex ncols = super[k + 1] - super[k];
422     Объявляет — StorageIndex nrows = pi[k + 1] - pi[k];
424     Объявляет — Map<const Array<Scalar,1,Dynamic>, 0, InnerStride<> > sk(x + px[k], ncols, InnerStride<>(nrows+1));
425     Обновляет logDet операцией += с sk.real().log().sum()
428 Иначе
431   Объявляет — StorageIndex *p = static_cast<StorageIndex*>(m_cholmodFactor->p);
432   Объявляет — Index size = m_cholmodFactor->n;
433   Цикл — for (Index k=0; k<size; ++k)
434     Обновляет logDet операцией += с log(real( x[p[k]] ))
436 Если (m_cholmodFactor->is_ll)
437   Обновляет logDet операцией *= с 2.0
438 Возвращает logDet
```

<a id="sym-1789331"></a>

## Eigen::CholmodBase::dumpMemory

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 442 · function

```
void Eigen::CholmodBase::dumpMemory(Stream &)
```

AST · строки 442–443

```
443 Пустое тело функции.
```

<a id="sym-1789332"></a>

## Eigen::CholmodSimplicialLLT::CholmodSimplicialLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 486 · function

```
Eigen::CholmodSimplicialLLT::CholmodSimplicialLLT()
```

AST · строки 486–486

```
486 Инициализирует — : Base()
486 Вызывает init()
```

<a id="sym-1789333"></a>

## Eigen::CholmodSimplicialLLT::CholmodSimplicialLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 488 · function

```
Eigen::CholmodSimplicialLLT::CholmodSimplicialLLT(const MatrixType & matrix)
```

AST · строки 488–492

```
488 Инициализирует — : Base()
490 Вызывает init()
491 Вызывает this->compute(matrix)
```

<a id="sym-1789334"></a>

## Eigen::CholmodSimplicialLLT::~CholmodSimplicialLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 494 · function

```
Eigen::CholmodSimplicialLLT::~CholmodSimplicialLLT()
```

AST · строки 494–494

```
494 Пустое тело функции.
```

<a id="sym-1789335"></a>

## Eigen::CholmodSimplicialLLT::init

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 496 · function

```
void Eigen::CholmodSimplicialLLT::init()
```

AST · строки 496–501

```
498 Записывает в m_cholmod.final_asis значение 0
499 Записывает в m_cholmod.supernodal значение CHOLMOD_SIMPLICIAL
500 Записывает в m_cholmod.final_ll значение 1
```

<a id="sym-1789336"></a>

## Eigen::CholmodSimplicialLDLT::CholmodSimplicialLDLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 537 · function

```
Eigen::CholmodSimplicialLDLT::CholmodSimplicialLDLT()
```

AST · строки 537–537

```
537 Инициализирует — : Base()
537 Вызывает init()
```

<a id="sym-1789337"></a>

## Eigen::CholmodSimplicialLDLT::CholmodSimplicialLDLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 539 · function

```
Eigen::CholmodSimplicialLDLT::CholmodSimplicialLDLT(const MatrixType & matrix)
```

AST · строки 539–543

```
539 Инициализирует — : Base()
541 Вызывает init()
542 Вызывает this->compute(matrix)
```

<a id="sym-1789338"></a>

## Eigen::CholmodSimplicialLDLT::~CholmodSimplicialLDLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 545 · function

```
Eigen::CholmodSimplicialLDLT::~CholmodSimplicialLDLT()
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1789339"></a>

## Eigen::CholmodSimplicialLDLT::init

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 547 · function

```
void Eigen::CholmodSimplicialLDLT::init()
```

AST · строки 547–551

```
549 Записывает в m_cholmod.final_asis значение 1
550 Записывает в m_cholmod.supernodal значение CHOLMOD_SIMPLICIAL
```

<a id="sym-1789340"></a>

## Eigen::CholmodSupernodalLLT::CholmodSupernodalLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 586 · function

```
Eigen::CholmodSupernodalLLT::CholmodSupernodalLLT()
```

AST · строки 586–586

```
586 Инициализирует — : Base()
586 Вызывает init()
```

<a id="sym-1789341"></a>

## Eigen::CholmodSupernodalLLT::CholmodSupernodalLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 588 · function

```
Eigen::CholmodSupernodalLLT::CholmodSupernodalLLT(const MatrixType & matrix)
```

AST · строки 588–592

```
588 Инициализирует — : Base()
590 Вызывает init()
591 Вызывает this->compute(matrix)
```

<a id="sym-1789342"></a>

## Eigen::CholmodSupernodalLLT::~CholmodSupernodalLLT

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 594 · function

```
Eigen::CholmodSupernodalLLT::~CholmodSupernodalLLT()
```

AST · строки 594–594

```
594 Пустое тело функции.
```

<a id="sym-1789343"></a>

## Eigen::CholmodSupernodalLLT::init

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 596 · function

```
void Eigen::CholmodSupernodalLLT::init()
```

AST · строки 596–600

```
598 Записывает в m_cholmod.final_asis значение 1
599 Записывает в m_cholmod.supernodal значение CHOLMOD_SUPERNODAL
```

<a id="sym-1789344"></a>

## Eigen::CholmodDecomposition::CholmodDecomposition

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 637 · function

```
Eigen::CholmodDecomposition::CholmodDecomposition()
```

AST · строки 637–637

```
637 Инициализирует — : Base()
637 Вызывает init()
```

<a id="sym-1789345"></a>

## Eigen::CholmodDecomposition::CholmodDecomposition

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 639 · function

```
Eigen::CholmodDecomposition::CholmodDecomposition(const MatrixType & matrix)
```

AST · строки 639–643

```
639 Инициализирует — : Base()
641 Вызывает init()
642 Вызывает this->compute(matrix)
```

<a id="sym-1789346"></a>

## Eigen::CholmodDecomposition::~CholmodDecomposition

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 645 · function

```
Eigen::CholmodDecomposition::~CholmodDecomposition()
```

AST · строки 645–645

```
645 Пустое тело функции.
```

<a id="sym-1789347"></a>

## Eigen::CholmodDecomposition::setMode

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 647 · function

```
void Eigen::CholmodDecomposition::setMode(CholmodMode mode)
```

AST · строки 647–671

```
649 Выбор ветви — switch(mode)
651   Ветка CholmodAuto
652     Записывает в m_cholmod.final_asis значение 1
653     Записывает в m_cholmod.supernodal значение CHOLMOD_AUTO
654     Выходит из ближайшего цикла или switch — break;
655   Ветка CholmodSimplicialLLt
656     Записывает в m_cholmod.final_asis значение 0
657     Записывает в m_cholmod.supernodal значение CHOLMOD_SIMPLICIAL
658     Записывает в m_cholmod.final_ll значение 1
659     Выходит из ближайшего цикла или switch — break;
660   Ветка CholmodSupernodalLLt
661     Записывает в m_cholmod.final_asis значение 1
662     Записывает в m_cholmod.supernodal значение CHOLMOD_SUPERNODAL
663     Выходит из ближайшего цикла или switch — break;
664   Ветка CholmodLDLt
665     Записывает в m_cholmod.final_asis значение 1
666     Записывает в m_cholmod.supernodal значение CHOLMOD_SIMPLICIAL
667     Выходит из ближайшего цикла или switch — break;
668   Ветка default
669     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1789348"></a>

## Eigen::CholmodDecomposition::init

Source/ThirdParty/Eigen/Eigen/src/CholmodSupport/CholmodSupport.h, строка 673 · function

```
void Eigen::CholmodDecomposition::init()
```

AST · строки 673–677

```
675 Записывает в m_cholmod.final_asis значение 1
676 Записывает в m_cholmod.supernodal значение CHOLMOD_AUTO
```

<a id="sym-1789349"></a>

## Eigen::seqN

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 88 · prototype

```
Eigen::seqN(FirstType first,SizeType size,IncrType incr)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789359)

<a id="sym-1789350"></a>

## Eigen::ArithmeticSequence::ArithmeticSequence

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 113 · function

```
Eigen::ArithmeticSequence::ArithmeticSequence(FirstType first,SizeType size)
```

AST · строки 113–113

```
113 Инициализирует — : m_first(first), m_size(size)
113 Пустое тело функции.
```

<a id="sym-1789351"></a>

## Eigen::ArithmeticSequence::ArithmeticSequence

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 114 · function

```
Eigen::ArithmeticSequence::ArithmeticSequence(FirstType first,SizeType size,IncrType incr)
```

AST · строки 114–114

```
114 Инициализирует — : m_first(first), m_size(size), m_incr(incr)
114 Пустое тело функции.
```

<a id="sym-1789352"></a>

## Eigen::ArithmeticSequence::size

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 122 · function

```
Index Eigen::ArithmeticSequence::size() const
```

AST · строки 122–122

```
122 Возвращает m_size
```

<a id="sym-1789353"></a>

## Eigen::ArithmeticSequence::first

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 125 · function

```
Index Eigen::ArithmeticSequence::first() const
```

AST · строки 125–125

```
125 Возвращает m_first
```

<a id="sym-1789354"></a>

## Eigen::ArithmeticSequence::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 128 · function

```
Index Eigen::ArithmeticSequence::operator [](Index i) const
```

AST · строки 128–128

```
128 Возвращает m_first + i * m_incr
```

<a id="sym-1789355"></a>

## Eigen::ArithmeticSequence::firstObject

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 130 · function

```
const FirstType & Eigen::ArithmeticSequence::firstObject() const
```

Границы Ctags · строки 130–130

```
130 Возвращает m_first
```

<a id="sym-1789356"></a>

## Eigen::ArithmeticSequence::sizeObject

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 131 · function

```
const SizeType & Eigen::ArithmeticSequence::sizeObject() const
```

Границы Ctags · строки 131–131

```
131 Возвращает m_size
```

<a id="sym-1789357"></a>

## Eigen::ArithmeticSequence::incrObject

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 132 · function

```
const IncrType & Eigen::ArithmeticSequence::incrObject() const
```

Границы Ctags · строки 132–132

```
132 Возвращает m_incr
```

<a id="sym-1789358"></a>

## Eigen::ArithmeticSequence::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 142 · function

```
decltype(Eigen::seqN (m_first+(m_size+fix<-1> ())* m_incr,m_size,-m_incr)) Eigen::ArithmeticSequence::reverse() const
```

AST · строки 142–144

```
143 Возвращает seqN(m_first+(m_size+fix<-1>())*m_incr,m_size,-m_incr)
```

<a id="sym-1789359"></a>

## Eigen::seqN

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 162 · function

```
Eigen::seqN(FirstType first,SizeType size,IncrType incr)
```

AST · строки 162–164

```
163 Возвращает ArithmeticSequence<typename internal::cleanup_index_type<FirstType>::type,typename internal::cleanup_index_type<SizeType>::type,typename internal::cleanup_seq_incr<IncrType>::type>(first,size,incr)
```

<a id="sym-1789360"></a>

## Eigen::seqN

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 171 · function

```
ArithmeticSequence<typename internal::cleanup_index_type<FirstType>::type,typename internal::cleanup_index_type<SizeType>::type> Eigen::seqN(FirstType first,SizeType size)
```

AST · строки 171–173

```
172 Возвращает ArithmeticSequence<typename internal::cleanup_index_type<FirstType>::type,typename internal::cleanup_index_type<SizeType>::type>(first,size)
```

<a id="sym-1789361"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 187 · prototype

```
auto Eigen::seq(FirstType f,LastType l,IncrType incr)
```

Комментарий исходника

```
\returns an ArithmeticSequence starting at \a f, up (or down) to \a l, and with positive (or negative) increment \a incr

It is essentially an alias to:
\code
seqN(f, (l-f+incr)/incr, incr);
\endcode

\sa seqN(FirstType,SizeType,IncrType), seq(FirstType,LastType)
```

<a id="sym-1789362"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 199 · prototype

```
auto Eigen::seq(FirstType f,LastType l)
```

Комментарий исходника

```
\returns an ArithmeticSequence starting at \a f, up (or down) to \a l, and unit increment

It is essentially an alias to:
\code
seqN(f,l-f+1);
\endcode

\sa seqN(FirstType,SizeType), seq(FirstType,LastType,IncrType)
```

<a id="sym-1789363"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 205 · function

```
decltype(seqN (typename internal::cleanup_index_type<FirstType>::type (f),(typename internal::cleanup_index_type<LastType>::type (l)-typename internal::cleanup_index_type<FirstType>::type (f)+fix<1> ()))) Eigen::seq(FirstType f,LastType l)
```

AST с фрагментами · строки 205–212

```
209 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f), (typename internal::cleanup_index_type<LastType>::type(l) -typename internal::cleanup_index_type<FirstType>::type(f)+fix<1>()))
```

<a id="sym-1789364"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 215 · function

```
decltype(seqN (typename internal::cleanup_index_type<FirstType>::type (f),(typename internal::cleanup_index_type<LastType>::type (l)-typename internal::cleanup_index_type<FirstType>::type (f)+typename internal::cleanup_seq_incr<IncrType>::type (incr))/typename internal::cleanup_seq_incr<IncrType>::type (incr),typename internal::cleanup_seq_incr<IncrType>::type (incr))) Eigen::seq(FirstType f,LastType l,IncrType incr)
```

Границы Ctags с фрагментами · строки 215–227

```
222 Операция — typedef typename internal::cleanup_seq_incr<IncrType>::type CleanedIncrType;
223 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f), ( typename internal::cleanup_index_type<LastType>::type(l) -typename internal::cleanup_index_type<FirstType>::type(f)+CleanedIncrType(incr)) / CleanedIncrType(incr), CleanedIncrType(incr))
```

<a id="sym-1789365"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 234 · function

```
internal::enable_if<!(symbolic::is_symbolic<FirstType>::value||symbolic::is_symbolic<LastType>::value),ArithmeticSequence<typename internal::cleanup_index_type<FirstType>::type,Index>>::type Eigen::seq(FirstType f,LastType l)
```

AST с фрагментами · строки 234–238

```
236 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f), Index((typename internal::cleanup_index_type<LastType>::type(l)-typename internal::cleanup_index_type<FirstType>::type(f)+fix<1>())))
```

<a id="sym-1789366"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 244 · function

```
Eigen::seq(const symbolic::BaseExpr<FirstTypeDerived> & f,LastType l)
```

AST с фрагментами · строки 244–247

```
246 Возвращает seqN(f.derived(),(typename internal::cleanup_index_type<LastType>::type(l)-f.derived()+fix<1>()))
```

<a id="sym-1789367"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 254 · function

```
Eigen::seq(FirstType f,const symbolic::BaseExpr<LastTypeDerived> & l)
```

AST с фрагментами · строки 254–257

```
256 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f),(l.derived()-typename internal::cleanup_index_type<FirstType>::type(f)+fix<1>()))
```

<a id="sym-1789368"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 262 · function

```
Eigen::seq(const symbolic::BaseExpr<FirstTypeDerived> & f,const symbolic::BaseExpr<LastTypeDerived> & l)
```

AST · строки 262–265

```
264 Возвращает seqN(f.derived(),(l.derived()-f.derived()+fix<1>()))
```

<a id="sym-1789369"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 271 · function

```
Eigen::seq(FirstType f,LastType l,IncrType incr)
```

AST с фрагментами · строки 271–276

```
273 Операция — typedef typename internal::cleanup_seq_incr<IncrType>::type CleanedIncrType;
274 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f), Index((typename internal::cleanup_index_type<LastType>::type(l)-typename internal::cleanup_index_type<FirstType>::type(f)+CleanedIncrType(incr))/CleanedIncrType(incr)), incr)
```

<a id="sym-1789370"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 286 · function

```
Eigen::seq(const symbolic::BaseExpr<FirstTypeDerived> & f,LastType l,IncrType incr)
```

AST с фрагментами · строки 286–290

```
288 Операция — typedef typename internal::cleanup_seq_incr<IncrType>::type CleanedIncrType;
289 Возвращает seqN(f.derived(),(typename internal::cleanup_index_type<LastType>::type(l)-f.derived()+CleanedIncrType(incr))/CleanedIncrType(incr), incr)
```

<a id="sym-1789371"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 299 · function

```
Eigen::seq(FirstType f,const symbolic::BaseExpr<LastTypeDerived> & l,IncrType incr)
```

AST с фрагментами · строки 299–304

```
301 Операция — typedef typename internal::cleanup_seq_incr<IncrType>::type CleanedIncrType;
302 Возвращает seqN(typename internal::cleanup_index_type<FirstType>::type(f), (l.derived()-typename internal::cleanup_index_type<FirstType>::type(f)+CleanedIncrType(incr))/CleanedIncrType(incr), incr)
```

<a id="sym-1789372"></a>

## Eigen::seq

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 313 · function

```
Eigen::seq(const symbolic::BaseExpr<FirstTypeDerived> & f,const symbolic::BaseExpr<LastTypeDerived> & l,IncrType incr)
```

AST · строки 313–317

```
315 Операция — typedef typename internal::cleanup_seq_incr<IncrType>::type CleanedIncrType;
316 Возвращает seqN(f.derived(),(l.derived()-f.derived()+CleanedIncrType(incr))/CleanedIncrType(incr), incr)
```

<a id="sym-1789373"></a>

## Eigen::lastN

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 331 · function

```
decltype(seqN (Eigen::last-(size-fix<1> ())* incr,size,incr)) Eigen::lastN(SizeType size,IncrType incr)
```

AST · строки 331–335

```
334 Возвращает seqN(Eigen::last-(size-fix<1>())*incr, size, incr)
```

<a id="sym-1789374"></a>

## Eigen::lastN

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 344 · function

```
decltype(seqN (Eigen::last+fix<1> ()-size,size)) Eigen::lastN(SizeType size)
```

AST · строки 344–348

```
347 Возвращает seqN(Eigen::last+fix<1>()-size, size)
```

<a id="sym-1789375"></a>

## Eigen::internal::makeIndexedViewCompatible

Source/ThirdParty/Eigen/Eigen/src/Core/ArithmeticSequence.h, строка 366 · function

```
ArithmeticSequence<Index,typename make_size_type<SizeType>::type,IncrType> Eigen::internal::makeIndexedViewCompatible(const ArithmeticSequence<FirstType,SizeType,IncrType> & ids,Index size,SpecializedType)
```

AST · строки 366–369

```
367 Возвращает ArithmeticSequence<Index,typename make_size_type<SizeType>::type,IncrType>( eval_expr_given_size(ids.firstObject(),size),eval_expr_given_size(ids.sizeObject(),size),ids.incrObject())
```

<a id="sym-1789376"></a>

## Eigen::Array::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 76 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Array & Eigen::Array::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 76–79

```
78 Возвращает Base::operator=(other)
```

<a id="sym-1789377"></a>

## Eigen::Array::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 90 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Array & Eigen::Array::operator =(const Scalar & value)
```

Границы Ctags · строки 90–94

```
92 Вызывает Base::setConstant(value)
93 Возвращает *this
```

<a id="sym-1789378"></a>

## Eigen::Array::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Array & Eigen::Array::operator =(const DenseBase<OtherDerived> & other)
```

Возвращает результат Base::_set с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–110

```
109 Возвращает Base::_set(other)
```

<a id="sym-1789379"></a>

## Eigen::Array::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Array & Eigen::Array::operator =(const Array & other)
```

Возвращает результат Base::_set с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–119

```
118 Возвращает Base::_set(other)
```

<a id="sym-1789380"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 132 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array()
```

Границы Ctags с фрагментами · строки 132–136

```
134 Вызывает Base::_check_template_params()
135 Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
```

<a id="sym-1789381"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 142 · function

```
EIGEN_DEVICE_FUNC Eigen::Array::Array(internal::constructor_without_unaligned_array_assert)
```

AST с фрагментами · строки 142–147

```
143 Инициализирует — : Base(internal::constructor_without_unaligned_array_assert())
145 Вызывает Base::_check_template_params()
146 Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
```

<a id="sym-1789382"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 152 · function

```
EIGEN_DEVICE_FUNC Eigen::Array::Array(Array && other)
```

Передаёт управление Base::_check_template_params без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 152–156

```
155 Вызывает Base::_check_template_params()
```

<a id="sym-1789383"></a>

## Eigen::Array::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 158 · function

```
EIGEN_DEVICE_FUNC Array & Eigen::Array::operator =(Array && other)
```

Границы Ctags · строки 158–162

```
160 Вызывает Base::operator=(std::move(other))
161 Возвращает *this
```

<a id="sym-1789384"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const Scalar & a0,const Scalar & a1,const Scalar & a2,const Scalar & a3,const ArgTypes &...args)
```

AST · строки 176–177

```
177 Инициализирует — : Base(a0, a1, a2, a3, args...)
177 Пустое тело функции.
```

<a id="sym-1789385"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 201 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const std::initializer_list<std::initializer_list<Scalar>> & list)
```

Границы Ctags · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1789386"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const T & x)
```

AST · строки 207–211

```
209 Вызывает Base::_check_template_params()
210 Вызывает Base::template _init1<T>(x)
```

<a id="sym-1789387"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 215 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const T0 & val0,const T1 & val1)
```

AST · строки 215–219

```
217 Вызывает Base::_check_template_params()
218 Вызывает this->template _init2<T0,T1>(val0, val1)
```

<a id="sym-1789388"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 223 · prototype

```
EIGEN_DEVICE_FUNC Eigen::Array::Array(const Scalar * data)
```

Комментарий исходника

```
\brief Constructs a fixed-sized array initialized with coefficients starting at \a data
```

<a id="sym-1789389"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 231 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(Index dim)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789390"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 234 · prototype

```
Eigen::Array::Array(const Scalar & value)
```

Комментарий исходника

```
constructs an initialized 1x1 Array with the given coefficient
\sa const Scalar& a0, const Scalar& a1, const Scalar& a2, const Scalar& a3, const ArgTypes&... args
```

<a id="sym-1789391"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 240 · prototype

```
Eigen::Array::Array(Index rows,Index cols)
```

Комментарий исходника

```
constructs an uninitialized array with \a rows rows and \a cols columns.

This is useful for dynamic-size arrays. For fixed-size arrays,
it is redundant to pass these parameters, so one should use the default constructor
Array() instead.
```

<a id="sym-1789392"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 243 · prototype

```
Eigen::Array::Array(const Scalar & val0,const Scalar & val1)
```

Комментарий исходника

```
constructs an initialized 2D vector with given coefficients
\sa Array(const Scalar& a0, const Scalar& a1, const Scalar& a2, const Scalar& a3, const ArgTypes&... args)
```

<a id="sym-1789393"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 250 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const Scalar & val0,const Scalar & val1,const Scalar & val2)
```

AST с фрагментами · строки 250–257

```
252 Вызывает Base::_check_template_params()
253 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Array, 3) m_storage.data()[0] значение val0
255 Записывает в m_storage.data()[1] значение val1
256 Записывает в m_storage.data()[2] значение val2
```

<a id="sym-1789394"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 262 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const Scalar & val0,const Scalar & val1,const Scalar & val2,const Scalar & val3)
```

AST с фрагментами · строки 262–270

```
264 Вызывает Base::_check_template_params()
265 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Array, 4) m_storage.data()[0] значение val0
267 Записывает в m_storage.data()[1] значение val1
268 Записывает в m_storage.data()[2] значение val2
269 Записывает в m_storage.data()[3] значение val3
```

<a id="sym-1789395"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const Array & other)
```

Границы Ctags · строки 274–276

```
276 Пустое тело функции.
```

<a id="sym-1789396"></a>

## Eigen::Array::Array

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 285 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Array::Array(const EigenBase<OtherDerived> & other,typename internal::enable_if<internal::is_convertible<typename OtherDerived::Scalar,Scalar>::value,PrivateType>::type=PrivateType ())
```

Границы Ctags · строки 285–289

```
289 Пустое тело функции.
```

<a id="sym-1789397"></a>

## Eigen::Array::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 292 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Array::innerStride() const
```

AST · строки 292–292

```
292 Возвращает 1
```

<a id="sym-1789398"></a>

## Eigen::Array::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Array.h, строка 294 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Array::outerStride() const
```

Возвращает результат this->innerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает this->innerSize()
```

<a id="sym-1789399"></a>

## Eigen::ArrayBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator =(const ArrayBase & other)
```

Границы Ctags · строки 107–111

```
109 Вызывает internal::call_assignment(derived(), other.derived())
110 Возвращает derived()
```

<a id="sym-1789400"></a>

## Eigen::ArrayBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator =(const Scalar & value)
```

Границы Ctags · строки 116–117

```
117 Вызывает Base::setConstant(value)
117 Возвращает derived()
```

<a id="sym-1789401"></a>

## Eigen::ArrayBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 120 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator +=(const Scalar & scalar)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791272)

<a id="sym-1789402"></a>

## Eigen::ArrayBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 122 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator -=(const Scalar & scalar)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791273)

<a id="sym-1789403"></a>

## Eigen::ArrayBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 126 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator +=(const ArrayBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789417)

<a id="sym-1789404"></a>

## Eigen::ArrayBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 129 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator -=(const ArrayBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789416)

<a id="sym-1789405"></a>

## Eigen::ArrayBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 133 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator *=(const ArrayBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789418)

<a id="sym-1789406"></a>

## Eigen::ArrayBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 137 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator /=(const ArrayBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789419)

<a id="sym-1789407"></a>

## Eigen::ArrayBase::array

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 141 · function

```
EIGEN_DEVICE_FUNC ArrayBase<Derived> & Eigen::ArrayBase::array()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 141–141

```
141 Возвращает *this
```

<a id="sym-1789408"></a>

## Eigen::ArrayBase::array

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 143 · function

```
EIGEN_DEVICE_FUNC const ArrayBase<Derived> & Eigen::ArrayBase::array() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 143–143

```
143 Возвращает *this
```

<a id="sym-1789409"></a>

## Eigen::ArrayBase::matrix

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 148 · function

```
EIGEN_DEVICE_FUNC MatrixWrapper<Derived> Eigen::ArrayBase::matrix()
```

AST · строки 148–148

```
148 Возвращает MatrixWrapper<Derived>(derived())
```

<a id="sym-1789410"></a>

## Eigen::ArrayBase::matrix

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 150 · function

```
EIGEN_DEVICE_FUNC const MatrixWrapper<const Derived> Eigen::ArrayBase::matrix() const
```

AST · строки 150–150

```
150 Возвращает MatrixWrapper<const Derived>(derived())
```

<a id="sym-1789411"></a>

## Eigen::ArrayBase::ArrayBase

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 160 · prototype

```
Eigen::ArrayBase::ArrayBase(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789412"></a>

## Eigen::ArrayBase::ArrayBase

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 161 · prototype

```
Eigen::ArrayBase::ArrayBase(Index,Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789413"></a>

## Eigen::ArrayBase::ArrayBase

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 162 · prototype

```
Eigen::ArrayBase::ArrayBase(const ArrayBase<OtherDerived> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789414"></a>

## Eigen::ArrayBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 165 · function

```
Derived & Eigen::ArrayBase::operator +=(const MatrixBase<OtherDerived> &)
```

Границы Ctags · строки 165–166

```
166 Вызывает EIGEN_STATIC_ASSERT(std::ptrdiff_t(sizeof(typename OtherDerived::Scalar))==-1,YOU_CANNOT_MIX_ARRAYS_AND_MATRICES)
166 Возвращает *this
```

<a id="sym-1789415"></a>

## Eigen::ArrayBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 168 · function

```
Derived & Eigen::ArrayBase::operator -=(const MatrixBase<OtherDerived> &)
```

Границы Ctags · строки 168–169

```
169 Вызывает EIGEN_STATIC_ASSERT(std::ptrdiff_t(sizeof(typename OtherDerived::Scalar))==-1,YOU_CANNOT_MIX_ARRAYS_AND_MATRICES)
169 Возвращает *this
```

<a id="sym-1789416"></a>

## Eigen::ArrayBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 179 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator -=(const ArrayBase<OtherDerived> & other)
```

AST · строки 179–183

```
181 Вызывает call_assignment(derived(), other.derived(), internal::sub_assign_op<Scalar,typename OtherDerived::Scalar>())
182 Возвращает derived()
```

<a id="sym-1789417"></a>

## Eigen::ArrayBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator +=(const ArrayBase<OtherDerived> & other)
```

AST · строки 192–196

```
194 Вызывает call_assignment(derived(), other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
195 Возвращает derived()
```

<a id="sym-1789418"></a>

## Eigen::ArrayBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 205 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator *=(const ArrayBase<OtherDerived> & other)
```

AST · строки 205–209

```
207 Вызывает call_assignment(derived(), other.derived(), internal::mul_assign_op<Scalar,typename OtherDerived::Scalar>())
208 Возвращает derived()
```

<a id="sym-1789419"></a>

## Eigen::ArrayBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayBase.h, строка 218 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator /=(const ArrayBase<OtherDerived> & other)
```

AST · строки 218–222

```
220 Вызывает call_assignment(derived(), other.derived(), internal::div_assign_op<Scalar,typename OtherDerived::Scalar>())
221 Возвращает derived()
```

<a id="sym-1789420"></a>

## Eigen::ArrayWrapper::ArrayWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::ArrayWrapper::ArrayWrapper(ExpressionType & matrix)
```

AST · строки 61–61

```
61 Инициализирует — : m_expression(matrix)
61 Пустое тело функции.
```

<a id="sym-1789421"></a>

## Eigen::ArrayWrapper::rows

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ArrayWrapper::rows() const
```

Возвращает результат m_expression.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает m_expression.rows()
```

<a id="sym-1789422"></a>

## Eigen::ArrayWrapper::cols

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ArrayWrapper::cols() const
```

Возвращает результат m_expression.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает m_expression.cols()
```

<a id="sym-1789423"></a>

## Eigen::ArrayWrapper::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 68 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ArrayWrapper::outerStride() const
```

Возвращает результат m_expression.outerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает m_expression.outerStride()
```

<a id="sym-1789424"></a>

## Eigen::ArrayWrapper::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 70 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ArrayWrapper::innerStride() const
```

Возвращает результат m_expression.innerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает m_expression.innerStride()
```

<a id="sym-1789425"></a>

## Eigen::ArrayWrapper::data

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 73 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue * Eigen::ArrayWrapper::data()
```

Возвращает результат m_expression.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает m_expression.data()
```

<a id="sym-1789426"></a>

## Eigen::ArrayWrapper::data

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 75 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::ArrayWrapper::data() const
```

Возвращает результат m_expression.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает m_expression.data()
```

<a id="sym-1789427"></a>

## Eigen::ArrayWrapper::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 78 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::ArrayWrapper::coeffRef(Index rowId,Index colId) const
```

Возвращает результат m_expression.coeffRef с аргументами rowId, colId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает m_expression.coeffRef(rowId, colId)
```

<a id="sym-1789428"></a>

## Eigen::ArrayWrapper::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 84 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::ArrayWrapper::coeffRef(Index index) const
```

Возвращает результат m_expression.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–87

```
86 Возвращает m_expression.coeffRef(index)
```

<a id="sym-1789429"></a>

## Eigen::ArrayWrapper::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 91 · function

```
EIGEN_DEVICE_FUNC void Eigen::ArrayWrapper::evalTo(Dest & dst) const
```

Выполняет присваивание dst из m_expression. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в dst значение m_expression
```

<a id="sym-1789430"></a>

## Eigen::ArrayWrapper::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 95 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<NestedExpressionType>::type & Eigen::ArrayWrapper::nestedExpression() const
```

AST · строки 95–98

```
97 Возвращает m_expression
```

<a id="sym-1789431"></a>

## Eigen::ArrayWrapper::resize

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 103 · function

```
EIGEN_DEVICE_FUNC void Eigen::ArrayWrapper::resize(Index newSize)
```

Передаёт управление m_expression.resize с аргументами newSize. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает m_expression.resize(newSize)
```

<a id="sym-1789432"></a>

## Eigen::ArrayWrapper::resize

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 107 · function

```
EIGEN_DEVICE_FUNC void Eigen::ArrayWrapper::resize(Index rows,Index cols)
```

Передаёт управление m_expression.resize с аргументами rows,cols. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает m_expression.resize(rows,cols)
```

<a id="sym-1789433"></a>

## Eigen::MatrixWrapper::MatrixWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 159 · function

```
EIGEN_DEVICE_FUNC Eigen::MatrixWrapper::MatrixWrapper(ExpressionType & matrix)
```

AST · строки 159–159

```
159 Инициализирует — : m_expression(matrix)
159 Пустое тело функции.
```

<a id="sym-1789434"></a>

## Eigen::MatrixWrapper::rows

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MatrixWrapper::rows() const
```

Возвращает результат m_expression.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–162

```
162 Возвращает m_expression.rows()
```

<a id="sym-1789435"></a>

## Eigen::MatrixWrapper::cols

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 164 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MatrixWrapper::cols() const
```

Возвращает результат m_expression.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–164

```
164 Возвращает m_expression.cols()
```

<a id="sym-1789436"></a>

## Eigen::MatrixWrapper::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 166 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MatrixWrapper::outerStride() const
```

Возвращает результат m_expression.outerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает m_expression.outerStride()
```

<a id="sym-1789437"></a>

## Eigen::MatrixWrapper::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MatrixWrapper::innerStride() const
```

Возвращает результат m_expression.innerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает m_expression.innerStride()
```

<a id="sym-1789438"></a>

## Eigen::MatrixWrapper::data

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 171 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue * Eigen::MatrixWrapper::data()
```

Возвращает результат m_expression.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает m_expression.data()
```

<a id="sym-1789439"></a>

## Eigen::MatrixWrapper::data

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 173 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::MatrixWrapper::data() const
```

Возвращает результат m_expression.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает m_expression.data()
```

<a id="sym-1789440"></a>

## Eigen::MatrixWrapper::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 176 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MatrixWrapper::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 176–179

```
178 Возвращает m_expression.derived().coeffRef(rowId, colId)
```

<a id="sym-1789441"></a>

## Eigen::MatrixWrapper::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 182 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MatrixWrapper::coeffRef(Index index) const
```

Возвращает результат m_expression.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–185

```
184 Возвращает m_expression.coeffRef(index)
```

<a id="sym-1789442"></a>

## Eigen::MatrixWrapper::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 189 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<NestedExpressionType>::type & Eigen::MatrixWrapper::nestedExpression() const
```

AST · строки 189–192

```
191 Возвращает m_expression
```

<a id="sym-1789443"></a>

## Eigen::MatrixWrapper::resize

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 197 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixWrapper::resize(Index newSize)
```

Передаёт управление m_expression.resize с аргументами newSize. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает m_expression.resize(newSize)
```

<a id="sym-1789444"></a>

## Eigen::MatrixWrapper::resize

Source/ThirdParty/Eigen/Eigen/src/Core/ArrayWrapper.h, строка 201 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixWrapper::resize(Index rows,Index cols)
```

Передаёт управление m_expression.resize с аргументами rows,cols. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает m_expression.resize(rows,cols)
```

<a id="sym-1789445"></a>

## Eigen::DenseBase::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 20 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::lazyAssign(const DenseBase<OtherDerived> & other)
```

AST с фрагментами · строки 20–34

```
22 Операция — enum{ SameType = internal::is_same<typename Derived::Scalar,typename OtherDerived::Scalar>::value }
26 Вызывает EIGEN_STATIC_ASSERT_LVALUE(Derived)
27 Вызывает EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(Derived,OtherDerived)
28 Вызывает EIGEN_STATIC_ASSERT(SameType,YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
30 Вызывает eigen_assert(rows() == other.rows() && cols() == other.cols())
31 Вызывает internal::call_assignment_no_alias(derived(),other.derived())
33 Возвращает derived()
```

<a id="sym-1789446"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 39 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator =(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 39–43

```
41 Вызывает internal::call_assignment(derived(), other.derived())
42 Возвращает derived()
```

<a id="sym-1789447"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator =(const DenseBase & other)
```

Границы Ctags · строки 47–51

```
49 Вызывает internal::call_assignment(derived(), other.derived())
50 Возвращает derived()
```

<a id="sym-1789448"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 55 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const MatrixBase & other)
```

Границы Ctags · строки 55–59

```
57 Вызывает internal::call_assignment(derived(), other.derived())
58 Возвращает derived()
```

<a id="sym-1789449"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 64–68

```
66 Вызывает internal::call_assignment(derived(), other.derived())
67 Возвращает derived()
```

<a id="sym-1789450"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 73 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 73–77

```
75 Вызывает internal::call_assignment(derived(), other.derived())
76 Возвращает derived()
```

<a id="sym-1789451"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Assign.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const ReturnByValue<OtherDerived> & other)
```

Границы Ctags · строки 82–86

```
84 Вызывает other.derived().evalTo(derived())
85 Возвращает derived()
```

<a id="sym-1789452"></a>

## Eigen::internal::copy_using_evaluator_traits::debug

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 152 · function

```
void Eigen::internal::copy_using_evaluator_traits::debug()
```

AST с фрагментами · строки 152–185

```
154 Операция — std::cerr << "DstXpr: " << typeid(typename DstEvaluator::XprType).name() << std::endl
155 Операция — std::cerr << "SrcXpr: " << typeid(typename SrcEvaluator::XprType).name() << std::endl
156 Вызывает std::cerr.setf(std::ios::hex, std::ios::basefield)
157 Операция — std::cerr << "DstFlags" << " = " << DstFlags << " (" << demangle_flags(DstFlags) << " )" << std::endl
158 Операция — std::cerr << "SrcFlags" << " = " << SrcFlags << " (" << demangle_flags(SrcFlags) << " )" << std::endl
159 Вызывает std::cerr.unsetf(std::ios::hex)
160 Вызывает EIGEN_DEBUG_VAR(DstAlignment)
161 Вызывает EIGEN_DEBUG_VAR(SrcAlignment)
162 Вызывает EIGEN_DEBUG_VAR(LinearRequiredAlignment)
163 Вызывает EIGEN_DEBUG_VAR(InnerRequiredAlignment)
164 Вызывает EIGEN_DEBUG_VAR(JointAlignment)
165 Вызывает EIGEN_DEBUG_VAR(InnerSize)
166 Вызывает EIGEN_DEBUG_VAR(InnerMaxSize)
167 Вызывает EIGEN_DEBUG_VAR(LinearPacketSize)
168 Вызывает EIGEN_DEBUG_VAR(InnerPacketSize)
169 Вызывает EIGEN_DEBUG_VAR(ActualPacketSize)
170 Вызывает EIGEN_DEBUG_VAR(StorageOrdersAgree)
171 Вызывает EIGEN_DEBUG_VAR(MightVectorize)
172 Вызывает EIGEN_DEBUG_VAR(MayLinearize)
173 Вызывает EIGEN_DEBUG_VAR(MayInnerVectorize)
174 Вызывает EIGEN_DEBUG_VAR(MayLinearVectorize)
175 Вызывает EIGEN_DEBUG_VAR(MaySliceVectorize)
176 Операция — std::cerr << "Traversal" << " = " << Traversal << " (" << demangle_traversal(Traversal) << ")" << std::endl
177 Вызывает EIGEN_DEBUG_VAR(SrcEvaluator::CoeffReadCost)
178 Вызывает EIGEN_DEBUG_VAR(DstEvaluator::CoeffReadCost)
179 Вызывает EIGEN_DEBUG_VAR(Dst::SizeAtCompileTime)
180 Вызывает EIGEN_DEBUG_VAR(UnrollingLimit)
181 Вызывает EIGEN_DEBUG_VAR(MayUnrollCompletely)
182 Вызывает EIGEN_DEBUG_VAR(MayUnrollInner)
183 Операция — std::cerr << "Unrolling" << " = " << Unrolling << " (" << demangle_unrolling(Unrolling) << ")" << std::endl
184 Операция — std::cerr << std::endl
```

<a id="sym-1789453"></a>

## Eigen::internal::copy_using_evaluator_DefaultTraversal_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 209 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_DefaultTraversal_CompleteUnrolling::run(Kernel & kernel)
```

AST · строки 209–213

```
211 Вызывает kernel.assignCoeffByOuterInner(outer, inner)
212 Вызывает copy_using_evaluator_DefaultTraversal_CompleteUnrolling<Kernel, Index+1, Stop>::run(kernel)
```

<a id="sym-1789454"></a>

## Eigen::internal::copy_using_evaluator_DefaultTraversal_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 219 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_DefaultTraversal_CompleteUnrolling::run(Kernel &)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1789455"></a>

## Eigen::internal::copy_using_evaluator_DefaultTraversal_InnerUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 225 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_DefaultTraversal_InnerUnrolling::run(Kernel & kernel,Index outer)
```

AST · строки 225–229

```
227 Вызывает kernel.assignCoeffByOuterInner(outer, Index_)
228 Вызывает copy_using_evaluator_DefaultTraversal_InnerUnrolling<Kernel, Index_+1, Stop>::run(kernel, outer)
```

<a id="sym-1789456"></a>

## Eigen::internal::copy_using_evaluator_DefaultTraversal_InnerUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 235 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_DefaultTraversal_InnerUnrolling::run(Kernel &,Index)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1789457"></a>

## Eigen::internal::copy_using_evaluator_LinearTraversal_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 245 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_LinearTraversal_CompleteUnrolling::run(Kernel & kernel)
```

AST · строки 245–249

```
247 Вызывает kernel.assignCoeff(Index)
248 Вызывает copy_using_evaluator_LinearTraversal_CompleteUnrolling<Kernel, Index+1, Stop>::run(kernel)
```

<a id="sym-1789458"></a>

## Eigen::internal::copy_using_evaluator_LinearTraversal_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 255 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_LinearTraversal_CompleteUnrolling::run(Kernel &)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1789459"></a>

## Eigen::internal::copy_using_evaluator_innervec_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 277 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_innervec_CompleteUnrolling::run(Kernel & kernel)
```

AST · строки 277–282

```
279 Вызывает kernel.template assignPacketByOuterInner<DstAlignment, SrcAlignment, PacketType>(outer, inner)
280 Операция — enum { NextIndex = Index + unpacket_traits<PacketType>::size }
281 Вызывает copy_using_evaluator_innervec_CompleteUnrolling<Kernel, NextIndex, Stop>::run(kernel)
```

<a id="sym-1789460"></a>

## Eigen::internal::copy_using_evaluator_innervec_CompleteUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 288 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_innervec_CompleteUnrolling::run(Kernel &)
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1789461"></a>

## Eigen::internal::copy_using_evaluator_innervec_InnerUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_innervec_InnerUnrolling::run(Kernel & kernel,Index outer)
```

AST · строки 295–300

```
297 Вызывает kernel.template assignPacketByOuterInner<DstAlignment, SrcAlignment, PacketType>(outer, Index_)
298 Операция — enum { NextIndex = Index_ + unpacket_traits<PacketType>::size }
299 Вызывает copy_using_evaluator_innervec_InnerUnrolling<Kernel, NextIndex, Stop, SrcAlignment, DstAlignment>::run(kernel, outer)
```

<a id="sym-1789462"></a>

## Eigen::internal::copy_using_evaluator_innervec_InnerUnrolling::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 306 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::copy_using_evaluator_innervec_InnerUnrolling::run(Kernel &,Index)
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1789463"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 328 · function

```
EIGEN_DEVICE_FUNC void EIGEN_STRONG_INLINE Eigen::internal::dense_assignment_loop::run(Kernel &)
```

AST с фрагментами · строки 328–333

```
330 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
331 Вызывает EIGEN_STATIC_ASSERT(int(DstXprType::SizeAtCompileTime) == 0, EIGEN_INTERNAL_ERROR_PLEASE_FILE_A_BUG_REPORT)
```

<a id="sym-1789464"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 343 · function

```
EIGEN_DEVICE_FUNC void EIGEN_STRONG_INLINE Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 343–350

```
345 Цикл — for(Index outer = 0; outer < kernel.outerSize(); ++outer)
346   Цикл — for(Index inner = 0; inner < kernel.innerSize(); ++inner)
347     Вызывает kernel.assignCoeffByOuterInner(outer, inner)
```

<a id="sym-1789465"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 356 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 356–360

```
358 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
359 Вызывает copy_using_evaluator_DefaultTraversal_CompleteUnrolling<Kernel, 0, DstXprType::SizeAtCompileTime>::run(kernel)
```

<a id="sym-1789466"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 366 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 366–373

```
368 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
370 Объявляет — const Index outerSize = kernel.outerSize();
371 Цикл — for(Index outer = 0; outer < outerSize; ++outer)
372   Вызывает copy_using_evaluator_DefaultTraversal_InnerUnrolling<Kernel, 0, DstXprType::InnerSizeAtCompileTime>::run(kernel, outer)
```

<a id="sym-1789467"></a>

## Eigen::internal::unaligned_dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 389 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::unaligned_dense_assignment_loop::run(Kernel &,Index,Index)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-1789468"></a>

## Eigen::internal::unaligned_dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 400 · function

```
EIGEN_DONT_INLINE void Eigen::internal::unaligned_dense_assignment_loop::run(Kernel & kernel,Index start,Index end)
```

Границы Ctags · строки 400–412

```
410 Цикл — for (Index index = start; index < end; ++index)
411   Вызывает kernel.assignCoeff(index)
```

<a id="sym-1789469"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 418 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 418–440

```
420 Объявляет — const Index size = kernel.size();
421 Операция — typedef typename Kernel::Scalar Scalar;
422 Операция — typedef typename Kernel::PacketType PacketType;
423 Операция — enum { requestedAlignment = Kernel::AssignmentTraits::LinearRequiredAlignment, packetSize = unpacket_traits<PacketType>::size, dstIsAligned = int(Kernel::AssignmentTraits::DstAlignment)>=int(requestedAlignment), dstAlignment = packet_traits<Scalar>::AlignedOnScalar ? int(requestedAlignment) : int(Kernel::AssignmentTraits::DstAlignment), srcAlignment = Kernel::AssignmentTraits::JointAlignment }
431 Объявляет — const Index alignedStart = dstIsAligned ? 0 : internal::first_aligned<requestedAlignment>(kernel.dstDataPtr(), size);
432 Объявляет — const Index alignedEnd = alignedStart + ((size-alignedStart)/packetSize)*packetSize;
434 Вызывает unaligned_dense_assignment_loop<dstIsAligned!=0>::run(kernel, 0, alignedStart)
436 Цикл — for(Index index = alignedStart; index < alignedEnd; index += packetSize)
437   Вызывает kernel.template assignPacket<dstAlignment, srcAlignment, PacketType>(index)
439 Вызывает unaligned_dense_assignment_loop<>::run(kernel, alignedEnd, size)
```

<a id="sym-1789470"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 446 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 446–457

```
448 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
449 Операция — typedef typename Kernel::PacketType PacketType;
451 Операция — enum { size = DstXprType::SizeAtCompileTime, packetSize =unpacket_traits<PacketType>::size, alignedSize = (int(size)/packetSize)*packetSize }
455 Вызывает copy_using_evaluator_innervec_CompleteUnrolling<Kernel, 0, alignedSize>::run(kernel)
456 Вызывает copy_using_evaluator_DefaultTraversal_CompleteUnrolling<Kernel, alignedSize, size>::run(kernel)
```

<a id="sym-1789471"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 472 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 472–480

```
474 Объявляет — const Index innerSize = kernel.innerSize();
475 Объявляет — const Index outerSize = kernel.outerSize();
476 Объявляет — const Index packetSize = unpacket_traits<PacketType>::size;
477 Цикл — for(Index outer = 0; outer < outerSize; ++outer)
478   Цикл — for(Index inner = 0; inner < innerSize; inner+=packetSize)
479     Вызывает kernel.template assignPacketByOuterInner<DstAlignment, SrcAlignment, PacketType>(outer, inner)
```

<a id="sym-1789472"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 486 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 486–490

```
488 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
489 Вызывает copy_using_evaluator_innervec_CompleteUnrolling<Kernel, 0, DstXprType::SizeAtCompileTime>::run(kernel)
```

<a id="sym-1789473"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 496 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 496–504

```
498 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
499 Операция — typedef typename Kernel::AssignmentTraits Traits;
500 Объявляет — const Index outerSize = kernel.outerSize();
501 Цикл — for(Index outer = 0; outer < outerSize; ++outer)
502   Вызывает copy_using_evaluator_innervec_InnerUnrolling<Kernel, 0, DstXprType::InnerSizeAtCompileTime, Traits::SrcAlignment, Traits::DstAlignment>::run(kernel, outer)
```

<a id="sym-1789474"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 514 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 514–519

```
516 Объявляет — const Index size = kernel.size();
517 Цикл — for(Index i = 0; i < size; ++i)
518   Вызывает kernel.assignCoeff(i)
```

<a id="sym-1789475"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 525 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 525–529

```
527 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
528 Вызывает copy_using_evaluator_LinearTraversal_CompleteUnrolling<Kernel, 0, DstXprType::SizeAtCompileTime>::run(kernel)
```

<a id="sym-1789476"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 539 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 539–580

```
541 Операция — typedef typename Kernel::Scalar Scalar;
542 Операция — typedef typename Kernel::PacketType PacketType;
543 Операция — enum { packetSize = unpacket_traits<PacketType>::size, requestedAlignment = int(Kernel::AssignmentTraits::InnerRequiredAlignment), alignable = packet_traits<Scalar>::AlignedOnScalar || int(Kernel::AssignmentTraits::DstAlignment)>=sizeof(Scalar), dstIsAligned = int(Kernel::AssignmentTraits::DstAlignment)>=int(requestedAlignment), dstAlignment = alignable ? int(requestedAlignment) : int(Kernel::AssignmentTraits::DstAlignment) }
551 Объявляет — const Scalar *dst_ptr = kernel.dstDataPtr();
552 Если ((!bool(dstIsAligned)) && (UIntPtr(dst_ptr) % sizeof(Scalar))>0)
555   Возвращает dense_assignment_loop<Kernel,DefaultTraversal,NoUnrolling>::run(kernel)
557 Объявляет — const Index packetAlignedMask = packetSize - 1;
558 Объявляет — const Index innerSize = kernel.innerSize();
559 Объявляет — const Index outerSize = kernel.outerSize();
560 Объявляет — const Index alignedStep = alignable ? (packetSize - kernel.outerStride() % packetSize) & packetAlignedMask : 0;
561 Объявляет — Index alignedStart = ((!alignable) || bool(dstIsAligned)) ? 0 : internal::first_aligned<requestedAlignment>(dst_ptr, innerSize);
563 Цикл — for(Index outer = 0; outer < outerSize; ++outer)
565   Объявляет — const Index alignedEnd = alignedStart + ((innerSize-alignedStart) & ~packetAlignedMask);
567   Цикл — for(Index inner = 0; inner<alignedStart ; ++inner)
568     Вызывает kernel.assignCoeffByOuterInner(outer, inner)
571   Цикл — for(Index inner = alignedStart; inner<alignedEnd; inner+=packetSize)
572     Вызывает kernel.template assignPacketByOuterInner<dstAlignment, Unaligned, PacketType>(outer, inner)
575   Цикл — for(Index inner = alignedEnd; inner<innerSize ; ++inner)
576     Вызывает kernel.assignCoeffByOuterInner(outer, inner)
578   Записывает в alignedStart значение numext::mini((alignedStart+alignedStep)%packetSize, innerSize)
```

<a id="sym-1789477"></a>

## Eigen::internal::dense_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 587 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::dense_assignment_loop::run(Kernel & kernel)
```

AST · строки 587–602

```
589 Операция — typedef typename Kernel::DstEvaluatorType::XprType DstXprType;
590 Операция — typedef typename Kernel::PacketType PacketType;
592 Операция — enum { innerSize = DstXprType::InnerSizeAtCompileTime, packetSize =unpacket_traits<PacketType>::size, vectorizableSize = (int(innerSize) / int(packetSize)) * int(packetSize), size = DstXprType::SizeAtCompileTime }
597 Цикл — for(Index outer = 0; outer < kernel.outerSize(); ++outer)
599   Вызывает copy_using_evaluator_innervec_InnerUnrolling<Kernel, 0, vectorizableSize, 0, 0>::run(kernel, outer)
600   Вызывает copy_using_evaluator_DefaultTraversal_InnerUnrolling<Kernel, vectorizableSize, innerSize>::run(kernel, outer)
```

<a id="sym-1789478"></a>

## Eigen::internal::generic_dense_assignment_kernel::generic_dense_assignment_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 633 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::generic_dense_assignment_kernel::generic_dense_assignment_kernel(DstEvaluatorType & dst,const SrcEvaluatorType & src,const Functor & func,DstXprType & dstExpr)
```

AST · строки 633–639

```
634 Инициализирует — : m_dst(dst), m_src(src), m_functor(func), m_dstExpr(dstExpr)
636 Ветка препроцессора — #ifdef EIGEN_DEBUG_ASSIGN
637   Вызывает AssignmentTraits::debug()
```

<a id="sym-1789479"></a>

## Eigen::internal::generic_dense_assignment_kernel::size

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 641 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::size() const
```

Возвращает результат m_dstExpr.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 641–641

```
641 Возвращает m_dstExpr.size()
```

<a id="sym-1789480"></a>

## Eigen::internal::generic_dense_assignment_kernel::innerSize

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 642 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::innerSize() const
```

Возвращает результат m_dstExpr.innerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 642–642

```
642 Возвращает m_dstExpr.innerSize()
```

<a id="sym-1789481"></a>

## Eigen::internal::generic_dense_assignment_kernel::outerSize

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 643 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::outerSize() const
```

Возвращает результат m_dstExpr.outerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 643–643

```
643 Возвращает m_dstExpr.outerSize()
```

<a id="sym-1789482"></a>

## Eigen::internal::generic_dense_assignment_kernel::rows

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 644 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::rows() const
```

Возвращает результат m_dstExpr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 644–644

```
644 Возвращает m_dstExpr.rows()
```

<a id="sym-1789483"></a>

## Eigen::internal::generic_dense_assignment_kernel::cols

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 645 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::cols() const
```

Возвращает результат m_dstExpr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 645–645

```
645 Возвращает m_dstExpr.cols()
```

<a id="sym-1789484"></a>

## Eigen::internal::generic_dense_assignment_kernel::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 646 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::generic_dense_assignment_kernel::outerStride() const
```

Возвращает результат m_dstExpr.outerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 646–646

```
646 Возвращает m_dstExpr.outerStride()
```

<a id="sym-1789485"></a>

## Eigen::internal::generic_dense_assignment_kernel::dstEvaluator

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 648 · function

```
EIGEN_DEVICE_FUNC DstEvaluatorType & Eigen::internal::generic_dense_assignment_kernel::dstEvaluator()
```

Границы Ctags · строки 648–648

```
648 Возвращает m_dst
```

<a id="sym-1789486"></a>

## Eigen::internal::generic_dense_assignment_kernel::srcEvaluator

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 649 · function

```
EIGEN_DEVICE_FUNC const SrcEvaluatorType & Eigen::internal::generic_dense_assignment_kernel::srcEvaluator() const
```

Границы Ctags · строки 649–649

```
649 Возвращает m_src
```

<a id="sym-1789487"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 652 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignCoeff(Index row,Index col)
```

AST · строки 652–655

```
654 Вызывает m_functor.assignCoeff(m_dst.coeffRef(row,col), m_src.coeff(row,col))
```

<a id="sym-1789488"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 658 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignCoeff(Index index)
```

AST · строки 658–661

```
660 Вызывает m_functor.assignCoeff(m_dst.coeffRef(index), m_src.coeff(index))
```

<a id="sym-1789489"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignCoeffByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 664 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignCoeffByOuterInner(Index outer,Index inner)
```

AST · строки 664–669

```
666 Объявляет — Index row = rowIndexByOuterInner(outer, inner);
667 Объявляет — Index col = colIndexByOuterInner(outer, inner);
668 Вызывает assignCoeff(row, col)
```

<a id="sym-1789490"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 673 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacket(Index row,Index col)
```

AST · строки 673–676

```
675 Вызывает m_functor.template assignPacket<StoreMode>(&m_dst.coeffRef(row,col), m_src.template packet<LoadMode,PacketType>(row,col))
```

<a id="sym-1789491"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 679 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacket(Index index)
```

AST · строки 679–682

```
681 Вызывает m_functor.template assignPacket<StoreMode>(&m_dst.coeffRef(index), m_src.template packet<LoadMode,PacketType>(index))
```

<a id="sym-1789492"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacketByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 685 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacketByOuterInner(Index outer,Index inner)
```

AST · строки 685–690

```
687 Объявляет — Index row = rowIndexByOuterInner(outer, inner);
688 Объявляет — Index col = colIndexByOuterInner(outer, inner);
689 Вызывает assignPacket<StoreMode,LoadMode,PacketType>(row, col)
```

<a id="sym-1789493"></a>

## Eigen::internal::generic_dense_assignment_kernel::rowIndexByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 692 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::generic_dense_assignment_kernel::rowIndexByOuterInner(Index outer,Index inner)
```

AST · строки 692–699

```
694 Операция — typedef typename DstEvaluatorType::ExpressionTraits Traits;
695 Возвращает int(Traits::RowsAtCompileTime) == 1 ? 0 : int(Traits::ColsAtCompileTime) == 1 ? inner : int(DstEvaluatorType::Flags)&RowMajorBit ? outer : inner
```

<a id="sym-1789494"></a>

## Eigen::internal::generic_dense_assignment_kernel::colIndexByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 701 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::generic_dense_assignment_kernel::colIndexByOuterInner(Index outer,Index inner)
```

AST · строки 701–708

```
703 Операция — typedef typename DstEvaluatorType::ExpressionTraits Traits;
704 Возвращает int(Traits::ColsAtCompileTime) == 1 ? 0 : int(Traits::RowsAtCompileTime) == 1 ? inner : int(DstEvaluatorType::Flags)&RowMajorBit ? inner : outer
```

<a id="sym-1789495"></a>

## Eigen::internal::generic_dense_assignment_kernel::dstDataPtr

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 710 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::generic_dense_assignment_kernel::dstDataPtr() const
```

Возвращает результат m_dstExpr.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает m_dstExpr.data()
```

<a id="sym-1789496"></a>

## Eigen::internal::restricted_packet_dense_assignment_kernel::restricted_packet_dense_assignment_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 738 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::restricted_packet_dense_assignment_kernel::restricted_packet_dense_assignment_kernel(DstEvaluatorTypeT & dst,const SrcEvaluatorTypeT & src,const Functor & func,DstXprType & dstExpr)
```

Границы Ctags · строки 738–741

```
740 Пустое тело функции.
```

<a id="sym-1789497"></a>

## Eigen::internal::resize_if_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 750 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::resize_if_allowed(DstXprType & dst,const SrcXprType & src,const Functor &)
```

AST · строки 750–755

```
752 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(dst)
753 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(src)
754 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
```

<a id="sym-1789498"></a>

## Eigen::internal::resize_if_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 759 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::resize_if_allowed(DstXprType & dst,const SrcXprType & src,const internal::assign_op<T1,T2> &)
```

AST · строки 759–766

```
761 Объявляет — Index dstRows = src.rows();
762 Объявляет — Index dstCols = src.cols();
763 Если (((dst.rows()!=dstRows) || (dst.cols()!=dstCols)))
764   Вызывает dst.resize(dstRows, dstCols)
765 Вызывает eigen_assert(dst.rows() == dstRows && dst.cols() == dstCols)
```

<a id="sym-1789499"></a>

## Eigen::internal::call_dense_assignment_loop

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 769 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_dense_assignment_loop(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 769–786

```
771 Операция — typedef evaluator<DstXprType> DstEvaluatorType;
772 Операция — typedef evaluator<SrcXprType> SrcEvaluatorType;
774 Объявляет — SrcEvaluatorType srcEvaluator(src);
778 Вызывает resize_if_allowed(dst, src, func)
780 Объявляет — DstEvaluatorType dstEvaluator(dst);
782 Операция — typedef generic_dense_assignment_kernel<DstEvaluatorType,SrcEvaluatorType,Functor> Kernel;
783 Объявляет — Kernel kernel(dstEvaluator, srcEvaluator, func, dst.const_cast_derived());
785 Вызывает dense_assignment_loop<Kernel>::run(kernel)
```

<a id="sym-1789500"></a>

## Eigen::internal::call_dense_assignment_loop

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 791 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_dense_assignment_loop(DstXprType & dst,const Eigen::CwiseNullaryOp<Eigen::internal::scalar_constant_op<typename DstXprType::Scalar>,DstXprType> & src,const internal::assign_op<typename DstXprType::Scalar,typename DstXprType::Scalar> & func)
```

AST · строки 791–795

```
793 Вызывает resize_if_allowed(dst, src, func)
794 Вызывает std::fill_n(dst.data(), dst.size(), src.functor()())
```

<a id="sym-1789501"></a>

## Eigen::internal::call_dense_assignment_loop

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 799 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_dense_assignment_loop(DstXprType & dst,const SrcXprType & src)
```

AST · строки 799–802

```
801 Вызывает call_dense_assignment_loop(dst, src, internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar>())
```

<a id="sym-1789502"></a>

## Eigen::internal::call_assignment

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 834 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment(Dst & dst,const Src & src)
```

AST · строки 834–837

```
836 Вызывает call_assignment(dst, src, internal::assign_op<typename Dst::Scalar,typename Src::Scalar>())
```

<a id="sym-1789503"></a>

## Eigen::internal::call_assignment

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 840 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment(const Dst & dst,const Src & src)
```

AST · строки 840–843

```
842 Вызывает call_assignment(dst, src, internal::assign_op<typename Dst::Scalar,typename Src::Scalar>())
```

<a id="sym-1789504"></a>

## Eigen::internal::call_assignment

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 848 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment(Dst & dst,const Src & src,const Func & func,typename enable_if<evaluator_assume_aliasing<Src>::value,void * >::type=0)
```

AST · строки 848–852

```
850 Объявляет — typename plain_matrix_type<Src>::type tmp(src);
851 Вызывает call_assignment_no_alias(dst, tmp, func)
```

<a id="sym-1789505"></a>

## Eigen::internal::call_assignment

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 856 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment(Dst & dst,const Src & src,const Func & func,typename enable_if<!evaluator_assume_aliasing<Src>::value,void * >::type=0)
```

Передаёт управление call_assignment_no_alias с аргументами dst, src, func. Сам вызов записан как отдельная инструкция.

AST · строки 856–859

```
858 Вызывает call_assignment_no_alias(dst, src, func)
```

<a id="sym-1789506"></a>

## Eigen::internal::call_assignment

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 865 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment(NoAlias<Dst,StorageBase> & dst,const Src & src,const Func & func)
```

AST · строки 865–868

```
867 Вызывает call_assignment_no_alias(dst.expression(), src, func)
```

<a id="sym-1789507"></a>

## Eigen::internal::call_assignment_no_alias

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 873 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment_no_alias(Dst & dst,const Src & src,const Func & func)
```

AST с фрагментами · строки 873–891

```
875 Операция — enum { NeedToTranspose = ( (int(Dst::RowsAtCompileTime) == 1 && int(Src::ColsAtCompileTime) == 1) || (int(Dst::ColsAtCompileTime) == 1 && int(Src::RowsAtCompileTime) == 1) ) && int(Dst::SizeAtCompileTime) != 1 }
881 Операция — typedef typename internal::conditional<NeedToTranspose, Transpose<Dst>, Dst>::type ActualDstTypeCleaned;
882 Операция — typedef typename internal::conditional<NeedToTranspose, Transpose<Dst>, Dst&>::type ActualDstType;
883 Объявляет — ActualDstType actualDst(dst);
886 Вызывает EIGEN_STATIC_ASSERT_LVALUE(Dst)
887 Вызывает EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(ActualDstTypeCleaned,Src)
888 Фрагмент с неоднозначным синтаксисом — EIGEN_CHECK_BINARY_COMPATIBILIY(Func,typename ActualDstTypeCleaned::Scalar,typename Src::Scalar)
888 Операция — ;
890 Вызывает Assignment<ActualDstTypeCleaned,Src,Func>::run(actualDst, src, func)
```

<a id="sym-1789508"></a>

## Eigen::internal::call_restricted_packet_assignment_no_alias

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 895 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_restricted_packet_assignment_no_alias(Dst & dst,const Src & src,const Func & func)
```

AST с фрагментами · строки 895–911

```
897 Операция — typedef evaluator<Dst> DstEvaluatorType;
898 Операция — typedef evaluator<Src> SrcEvaluatorType;
899 Операция — typedef restricted_packet_dense_assignment_kernel<DstEvaluatorType,SrcEvaluatorType,Func> Kernel;
901 Вызывает EIGEN_STATIC_ASSERT_LVALUE(Dst)
902 Фрагмент с неоднозначным синтаксисом — EIGEN_CHECK_BINARY_COMPATIBILIY(Func,typename Dst::Scalar,typename Src::Scalar)
902 Операция — ;
904 Объявляет — SrcEvaluatorType srcEvaluator(src);
905 Вызывает resize_if_allowed(dst, src, func)
907 Объявляет — DstEvaluatorType dstEvaluator(dst);
908 Объявляет — Kernel kernel(dstEvaluator, srcEvaluator, func, dst.const_cast_derived());
910 Вызывает dense_assignment_loop<Kernel>::run(kernel)
```

<a id="sym-1789509"></a>

## Eigen::internal::call_assignment_no_alias

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 915 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment_no_alias(Dst & dst,const Src & src)
```

AST · строки 915–918

```
917 Вызывает call_assignment_no_alias(dst, src, internal::assign_op<typename Dst::Scalar,typename Src::Scalar>())
```

<a id="sym-1789510"></a>

## Eigen::internal::call_assignment_no_alias_no_transpose

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 922 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment_no_alias_no_transpose(Dst & dst,const Src & src,const Func & func)
```

AST с фрагментами · строки 922–930

```
925 Вызывает EIGEN_STATIC_ASSERT_LVALUE(Dst)
926 Вызывает EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(Dst,Src)
927 Фрагмент с неоднозначным синтаксисом — EIGEN_CHECK_BINARY_COMPATIBILIY(Func,typename Dst::Scalar,typename Src::Scalar)
927 Операция — ;
929 Вызывает Assignment<Dst,Src,Func>::run(dst, src, func)
```

<a id="sym-1789511"></a>

## Eigen::internal::call_assignment_no_alias_no_transpose

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 933 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_assignment_no_alias_no_transpose(Dst & dst,const Src & src)
```

AST · строки 933–936

```
935 Вызывает call_assignment_no_alias_no_transpose(dst, src, internal::assign_op<typename Dst::Scalar,typename Src::Scalar>())
```

<a id="sym-1789512"></a>

## Eigen::internal::check_for_aliasing

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 939 · prototype

```
void Eigen::internal::check_for_aliasing(const Dst & dst,const Src & src)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791470)

Комментарий исходника

```
forward declaration
```

<a id="sym-1789513"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 948 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 948–955

```
950 Ветка препроцессора — #ifndef EIGEN_NO_DEBUG
951   Вызывает internal::check_for_aliasing(dst, src)
954 Вызывает call_dense_assignment_loop(dst, src, func)
```

<a id="sym-1789514"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 966 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 966–975

```
968 Объявляет — Index dstRows = src.rows();
969 Объявляет — Index dstCols = src.cols();
970 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
971   Вызывает dst.resize(dstRows, dstCols)
973 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
974 Вызывает src.evalTo(dst)
```

<a id="sym-1789515"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 981 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::add_assign_op<typename DstXprType::Scalar,SrcScalarType> &)
```

AST · строки 981–990

```
983 Объявляет — Index dstRows = src.rows();
984 Объявляет — Index dstCols = src.cols();
985 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
986   Вызывает dst.resize(dstRows, dstCols)
988 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
989 Вызывает src.addTo(dst)
```

<a id="sym-1789516"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/AssignEvaluator.h, строка 994 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::sub_assign_op<typename DstXprType::Scalar,SrcScalarType> &)
```

AST · строки 994–1003

```
996 Объявляет — Index dstRows = src.rows();
997 Объявляет — Index dstCols = src.cols();
998 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
999   Вызывает dst.resize(dstRows, dstCols)
1001 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
1002 Вызывает src.subTo(dst)
```

<a id="sym-1789517"></a>

## Eigen::internal::BandMatrixBase::supers

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 54 · function

```
Index Eigen::internal::BandMatrixBase::supers() const
```

AST · строки 54–54

```
54 Возвращает derived().supers()
```

<a id="sym-1789518"></a>

## Eigen::internal::BandMatrixBase::subs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 57 · function

```
Index Eigen::internal::BandMatrixBase::subs() const
```

AST · строки 57–57

```
57 Возвращает derived().subs()
```

<a id="sym-1789519"></a>

## Eigen::internal::BandMatrixBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 60 · function

```
const CoefficientsType & Eigen::internal::BandMatrixBase::coeffs() const
```

Границы Ctags · строки 60–60

```
60 Возвращает derived().coeffs()
```

<a id="sym-1789520"></a>

## Eigen::internal::BandMatrixBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 63 · function

```
CoefficientsType & Eigen::internal::BandMatrixBase::coeffs()
```

Границы Ctags · строки 63–63

```
63 Возвращает derived().coeffs()
```

<a id="sym-1789521"></a>

## Eigen::internal::BandMatrixBase::col

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 68 · function

```
Block<CoefficientsType,Dynamic,1> Eigen::internal::BandMatrixBase::col(Index i)
```

AST · строки 68–81

```
70 Вызывает EIGEN_STATIC_ASSERT((int(Options) & int(RowMajor)) == 0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
71 Объявляет — Index start = 0;
72 Объявляет — Index len = coeffs().rows();
73 Если (i<=supers())
75   Записывает в start значение supers()-i
76   Записывает в len значение (std::min)(rows(),std::max<Index>(0,coeffs().rows() - (supers()-i)))
78 Иначе
78   Если (i>=rows()-subs())
79     Записывает в len значение std::max<Index>(0,coeffs().rows() - (i + 1 - rows() + subs()))
80 Возвращает Block<CoefficientsType,Dynamic,1>(coeffs(), start, i, len, 1)
```

<a id="sym-1789522"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 84 · function

```
Block<CoefficientsType,1,SizeAtCompileTime> Eigen::internal::BandMatrixBase::diagonal()
```

AST · строки 84–85

```
85 Возвращает Block<CoefficientsType,1,SizeAtCompileTime>(coeffs(),supers(),0,1,(std::min)(rows(),cols()))
```

<a id="sym-1789523"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 88 · function

```
const Block<const CoefficientsType,1,SizeAtCompileTime> Eigen::internal::BandMatrixBase::diagonal() const
```

AST · строки 88–89

```
89 Возвращает Block<const CoefficientsType,1,SizeAtCompileTime>(coeffs(),supers(),0,1,(std::min)(rows(),cols()))
```

<a id="sym-1789524"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 109 · function

```
DiagonalIntReturnType<N>::Type Eigen::internal::BandMatrixBase::diagonal()
```

AST с фрагментами · строки 109–112

```
111 Возвращает typename DiagonalIntReturnType<N>::BuildType(coeffs(), supers()-N, (std::max)(0,N), 1, diagonalLength(N))
```

<a id="sym-1789525"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 115 · function

```
const typename DiagonalIntReturnType<N>::Type Eigen::internal::BandMatrixBase::diagonal() const
```

AST с фрагментами · строки 115–118

```
117 Возвращает typename DiagonalIntReturnType<N>::BuildType(coeffs(), supers()-N, (std::max)(0,N), 1, diagonalLength(N))
```

<a id="sym-1789526"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 121 · function

```
Block<CoefficientsType,1,Dynamic> Eigen::internal::BandMatrixBase::diagonal(Index i)
```

AST · строки 121–125

```
123 Вызывает eigen_assert((i<0 && -i<=subs()) || (i>=0 && i<=supers()))
124 Возвращает Block<CoefficientsType,1,Dynamic>(coeffs(), supers()-i, std::max<Index>(0,i), 1, diagonalLength(i))
```

<a id="sym-1789527"></a>

## Eigen::internal::BandMatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 128 · function

```
const Block<const CoefficientsType,1,Dynamic> Eigen::internal::BandMatrixBase::diagonal(Index i) const
```

AST · строки 128–132

```
130 Вызывает eigen_assert((i<0 && -i<=subs()) || (i>=0 && i<=supers()))
131 Возвращает Block<const CoefficientsType,1,Dynamic>(coeffs(), supers()-i, std::max<Index>(0,i), 1, diagonalLength(i))
```

<a id="sym-1789528"></a>

## Eigen::internal::BandMatrixBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 134 · function

```
void Eigen::internal::BandMatrixBase::evalTo(Dest & dst) const
```

AST · строки 134–143

```
136 Вызывает dst.resize(rows(),cols())
137 Вызывает dst.setZero()
138 Записывает в dst.diagonal() значение diagonal()
139 Цикл — for (Index i=1; i<=supers();++i)
140   Записывает в dst.diagonal(i) значение diagonal(i)
141 Цикл — for (Index i=1; i<=subs();++i)
142   Записывает в dst.diagonal(-i) значение diagonal(-i)
```

<a id="sym-1789529"></a>

## Eigen::internal::BandMatrixBase::toDenseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 145 · function

```
DenseMatrixType Eigen::internal::BandMatrixBase::toDenseMatrix() const
```

AST · строки 145–150

```
147 Объявляет — DenseMatrixType res(rows(),cols());
148 Вызывает evalTo(res)
149 Возвращает res
```

<a id="sym-1789530"></a>

## Eigen::internal::BandMatrixBase::diagonalLength

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 154 · function

```
Index Eigen::internal::BandMatrixBase::diagonalLength(Index i) const
```

AST · строки 154–155

```
155 Возвращает i<0 ? (std::min)(cols(),rows()+i) : (std::min)(rows(),cols()-i)
```

<a id="sym-1789531"></a>

## Eigen::internal::BandMatrix::BandMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 207 · function

```
Eigen::internal::BandMatrix::BandMatrix(Index rows=Rows,Index cols=Cols,Index supers=Supers,Index subs=Subs)
```

AST · строки 207–211

```
208 Инициализирует — : m_coeffs(1+supers+subs,cols), m_rows(rows), m_supers(supers), m_subs(subs)
210 Пустое тело функции.
```

<a id="sym-1789532"></a>

## Eigen::internal::BandMatrix::rows

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 214 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrix::rows() const
```

Возвращает результат m_rows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает m_rows.value()
```

<a id="sym-1789533"></a>

## Eigen::internal::BandMatrix::cols

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 217 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrix::cols() const
```

Возвращает результат m_coeffs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает m_coeffs.cols()
```

<a id="sym-1789534"></a>

## Eigen::internal::BandMatrix::supers

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 220 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrix::supers() const
```

Возвращает результат m_supers.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает m_supers.value()
```

<a id="sym-1789535"></a>

## Eigen::internal::BandMatrix::subs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 223 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrix::subs() const
```

Возвращает результат m_subs.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает m_subs.value()
```

<a id="sym-1789536"></a>

## Eigen::internal::BandMatrix::coeffs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 225 · function

```
const CoefficientsType & Eigen::internal::BandMatrix::coeffs() const
```

Границы Ctags · строки 225–225

```
225 Возвращает m_coeffs
```

<a id="sym-1789537"></a>

## Eigen::internal::BandMatrix::coeffs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 226 · function

```
CoefficientsType & Eigen::internal::BandMatrix::coeffs()
```

Границы Ctags · строки 226–226

```
226 Возвращает m_coeffs
```

<a id="sym-1789538"></a>

## Eigen::internal::BandMatrixWrapper::BandMatrixWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 269 · function

```
Eigen::internal::BandMatrixWrapper::BandMatrixWrapper(const CoefficientsType & coeffs,Index rows=_Rows,Index cols=_Cols,Index supers=_Supers,Index subs=_Subs)
```

AST · строки 269–275

```
270 Инициализирует — : m_coeffs(coeffs), m_rows(rows), m_supers(supers), m_subs(subs)
273 Вызывает EIGEN_UNUSED_VARIABLE(cols)
```

<a id="sym-1789539"></a>

## Eigen::internal::BandMatrixWrapper::rows

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 278 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrixWrapper::rows() const
```

Возвращает результат m_rows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает m_rows.value()
```

<a id="sym-1789540"></a>

## Eigen::internal::BandMatrixWrapper::cols

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 281 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrixWrapper::cols() const
```

Возвращает результат m_coeffs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает m_coeffs.cols()
```

<a id="sym-1789541"></a>

## Eigen::internal::BandMatrixWrapper::supers

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 284 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrixWrapper::supers() const
```

Возвращает результат m_supers.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает m_supers.value()
```

<a id="sym-1789542"></a>

## Eigen::internal::BandMatrixWrapper::subs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 287 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::BandMatrixWrapper::subs() const
```

Возвращает результат m_subs.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает m_subs.value()
```

<a id="sym-1789543"></a>

## Eigen::internal::BandMatrixWrapper::coeffs

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 289 · function

```
const CoefficientsType & Eigen::internal::BandMatrixWrapper::coeffs() const
```

Границы Ctags · строки 289–289

```
289 Возвращает m_coeffs
```

<a id="sym-1789544"></a>

## Eigen::internal::TridiagonalMatrix::TridiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 317 · function

```
Eigen::internal::TridiagonalMatrix::TridiagonalMatrix(Index size=Size)
```

AST · строки 317–317

```
317 Инициализирует — : Base(size,size,Options&SelfAdjoint?0:1,1)
317 Пустое тело функции.
```

<a id="sym-1789545"></a>

## Eigen::internal::TridiagonalMatrix::super

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 319 · function

```
Base::DiagonalIntReturnType::Type Eigen::internal::TridiagonalMatrix::super()
```

AST · строки 319–320

```
320 Возвращает Base::template diagonal<1>()
```

<a id="sym-1789546"></a>

## Eigen::internal::TridiagonalMatrix::super

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 321 · function

```
const typename Base::DiagonalIntReturnType::Type Eigen::internal::TridiagonalMatrix::super() const
```

AST · строки 321–322

```
322 Возвращает Base::template diagonal<1>()
```

<a id="sym-1789547"></a>

## Eigen::internal::TridiagonalMatrix::sub

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 323 · function

```
Base::DiagonalIntReturnType::Type Eigen::internal::TridiagonalMatrix::sub()
```

AST · строки 323–324

```
324 Возвращает Base::template diagonal<-1>()
```

<a id="sym-1789548"></a>

## Eigen::internal::TridiagonalMatrix::sub

Source/ThirdParty/Eigen/Eigen/src/Core/BandMatrix.h, строка 325 · function

```
const typename Base::DiagonalIntReturnType::Type Eigen::internal::TridiagonalMatrix::sub() const
```

AST · строки 325–326

```
326 Возвращает Base::template diagonal<-1>()
```

<a id="sym-1789549"></a>

## Eigen::Block::Block

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 118 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Block::Block(XprType & xpr,Index i)
```

AST · строки 118–123

```
118 Инициализирует — : Impl(xpr,i)
120 Вызывает eigen_assert( (i>=0) && ( ((BlockRows==1) && (BlockCols==XprType::ColsAtCompileTime) && i<xpr.rows()) ||((BlockRows==XprType::RowsAtCompileTime) && (BlockCols==1) && i<xpr.cols())))
```

<a id="sym-1789550"></a>

## Eigen::Block::Block

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 128 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Block::Block(XprType & xpr,Index startRow,Index startCol)
```

AST с фрагментами · строки 128–134

```
129 Инициализирует — : Impl(xpr, startRow, startCol)
131 Вызывает EIGEN_STATIC_ASSERT(RowsAtCompileTime!=Dynamic && ColsAtCompileTime!=Dynamic,THIS_METHOD_IS_ONLY_FOR_FIXED_SIZE)
132 Вызывает eigen_assert(startRow >= 0 && BlockRows >= 0 && startRow + BlockRows <= xpr.rows() && startCol >= 0 && BlockCols >= 0 && startCol + BlockCols <= xpr.cols())
```

<a id="sym-1789551"></a>

## Eigen::Block::Block

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Block::Block(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 139–148

```
142 Инициализирует — : Impl(xpr, startRow, startCol, blockRows, blockCols)
144 Вызывает eigen_assert((RowsAtCompileTime==Dynamic || RowsAtCompileTime==blockRows) && (ColsAtCompileTime==Dynamic || ColsAtCompileTime==blockCols))
146 Вызывает eigen_assert(startRow >= 0 && blockRows >= 0 && startRow <= xpr.rows() - blockRows && startCol >= 0 && blockCols >= 0 && startCol <= xpr.cols() - blockCols)
```

<a id="sym-1789552"></a>

## Eigen::BlockImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 161 · function

```
Eigen::BlockImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(BlockImpl)
```

Границы Ctags · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1789553"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 163 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::BlockImpl::BlockImpl(XprType & xpr,Index startRow,Index startCol)
```

Границы Ctags · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1789554"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::BlockImpl::BlockImpl(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

Границы Ctags · строки 165–166

```
166 Пустое тело функции.
```

<a id="sym-1789555"></a>

## Eigen::internal::BlockImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 181 · function

```
BlockType Eigen::internal::BlockImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(BlockImpl_dense)
```

Границы Ctags · строки 181–198

```
198 Пустое тело функции.
```

<a id="sym-1789556"></a>

## Eigen::internal::BlockImpl_dense::BlockImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 203 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::BlockImpl_dense::BlockImpl_dense(XprType & xpr,Index startRow,Index startCol)
```

AST · строки 203–206

```
204 Инициализирует — : m_xpr(xpr), m_startRow(startRow), m_startCol(startCol), m_blockRows(BlockRows), m_blockCols(BlockCols)
206 Пустое тело функции.
```

<a id="sym-1789557"></a>

## Eigen::internal::BlockImpl_dense::BlockImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 211 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::BlockImpl_dense::BlockImpl_dense(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 211–216

```
214 Инициализирует — : m_xpr(xpr), m_startRow(startRow), m_startCol(startCol), m_blockRows(blockRows), m_blockCols(blockCols)
216 Пустое тело функции.
```

<a id="sym-1789558"></a>

## Eigen::internal::BlockImpl_dense::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 218 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::BlockImpl_dense::rows() const
```

Возвращает результат m_blockRows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает m_blockRows.value()
```

<a id="sym-1789559"></a>

## Eigen::internal::BlockImpl_dense::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 219 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::BlockImpl_dense::cols() const
```

Возвращает результат m_blockCols.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает m_blockCols.value()
```

<a id="sym-1789560"></a>

## Eigen::internal::BlockImpl_dense::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 222 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::BlockImpl_dense::coeffRef(Index rowId,Index colId)
```

Границы Ctags с фрагментами · строки 222–226

```
224 Вызывает EIGEN_STATIC_ASSERT_LVALUE(XprType)
225 Возвращает m_xpr.coeffRef(rowId + m_startRow.value(), colId + m_startCol.value())
```

<a id="sym-1789561"></a>

## Eigen::internal::BlockImpl_dense::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 229 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::internal::BlockImpl_dense::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 229–232

```
231 Возвращает m_xpr.derived().coeffRef(rowId + m_startRow.value(), colId + m_startCol.value())
```

<a id="sym-1789562"></a>

## Eigen::internal::BlockImpl_dense::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 235 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CoeffReturnType Eigen::internal::BlockImpl_dense::coeff(Index rowId,Index colId) const
```

AST · строки 235–238

```
237 Возвращает m_xpr.coeff(rowId + m_startRow.value(), colId + m_startCol.value())
```

<a id="sym-1789563"></a>

## Eigen::internal::BlockImpl_dense::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 241 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::BlockImpl_dense::coeffRef(Index index)
```

Границы Ctags с фрагментами · строки 241–246

```
243 Вызывает EIGEN_STATIC_ASSERT_LVALUE(XprType)
244 Возвращает m_xpr.coeffRef(m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1789564"></a>

## Eigen::internal::BlockImpl_dense::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 249 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::internal::BlockImpl_dense::coeffRef(Index index) const
```

Границы Ctags · строки 249–253

```
251 Возвращает m_xpr.coeffRef(m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1789565"></a>

## Eigen::internal::BlockImpl_dense::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 256 · function

```
EIGEN_DEVICE_FUNC const CoeffReturnType Eigen::internal::BlockImpl_dense::coeff(Index index) const
```

AST · строки 256–260

```
258 Возвращает m_xpr.coeff(m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1789566"></a>

## Eigen::internal::BlockImpl_dense::packet

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 263 · function

```
PacketScalar Eigen::internal::BlockImpl_dense::packet(Index rowId,Index colId) const
```

AST · строки 263–266

```
265 Возвращает m_xpr.template packet<Unaligned>(rowId + m_startRow.value(), colId + m_startCol.value())
```

<a id="sym-1789567"></a>

## Eigen::internal::BlockImpl_dense::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 269 · function

```
void Eigen::internal::BlockImpl_dense::writePacket(Index rowId,Index colId,const PacketScalar & val)
```

AST · строки 269–272

```
271 Вызывает m_xpr.template writePacket<Unaligned>(rowId + m_startRow.value(), colId + m_startCol.value(), val)
```

<a id="sym-1789568"></a>

## Eigen::internal::BlockImpl_dense::packet

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 275 · function

```
PacketScalar Eigen::internal::BlockImpl_dense::packet(Index index) const
```

AST · строки 275–280

```
277 Возвращает m_xpr.template packet<Unaligned> (m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1789569"></a>

## Eigen::internal::BlockImpl_dense::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 283 · function

```
void Eigen::internal::BlockImpl_dense::writePacket(Index index,const PacketScalar & val)
```

AST · строки 283–288

```
285 Вызывает m_xpr.template writePacket<Unaligned> (m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0), val)
```

<a id="sym-1789570"></a>

## Eigen::internal::BlockImpl_dense::data

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 292 · prototype

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::BlockImpl_dense::data() const
```

Комментарий исходника

```
\sa MapBase::data()
```

<a id="sym-1789571"></a>

## Eigen::internal::BlockImpl_dense::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 293 · prototype

```
EIGEN_DEVICE_FUNC Index Eigen::internal::BlockImpl_dense::innerStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789572"></a>

## Eigen::internal::BlockImpl_dense::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 294 · prototype

```
EIGEN_DEVICE_FUNC Index Eigen::internal::BlockImpl_dense::outerStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789573"></a>

## Eigen::internal::BlockImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 298 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<XprTypeNested>::type & Eigen::internal::BlockImpl_dense::nestedExpression() const
```

Границы Ctags · строки 298–301

```
300 Возвращает m_xpr
```

<a id="sym-1789574"></a>

## Eigen::internal::BlockImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 304 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE XprType & Eigen::internal::BlockImpl_dense::nestedExpression()
```

Границы Ctags · строки 304–304

```
304 Возвращает m_xpr
```

<a id="sym-1789575"></a>

## Eigen::internal::BlockImpl_dense::startRow

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 307 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR StorageIndex Eigen::internal::BlockImpl_dense::startRow() const
```

Возвращает результат m_startRow.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает m_startRow.value()
```

<a id="sym-1789576"></a>

## Eigen::internal::BlockImpl_dense::startCol

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 313 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR StorageIndex Eigen::internal::BlockImpl_dense::startCol() const
```

Возвращает результат m_startCol.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает m_startCol.value()
```

<a id="sym-1789577"></a>

## Eigen::internal::BlockImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 341 · function

```
BlockType Eigen::internal::BlockImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(BlockImpl_dense)
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 341–356

```
355 Вызывает init()
```

<a id="sym-1789578"></a>

## Eigen::internal::BlockImpl_dense::BlockImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 361 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::BlockImpl_dense::BlockImpl_dense(XprType & xpr,Index startRow,Index startCol)
```

AST · строки 361–366

```
362 Инициализирует — : Base(xpr.data()+xpr.innerStride()*(XprTypeIsRowMajor?startCol:startRow) + xpr.outerStride()*(XprTypeIsRowMajor?startRow:startCol)), m_xpr(xpr), m_startRow(startRow), m_startCol(startCol)
365 Вызывает init()
```

<a id="sym-1789579"></a>

## Eigen::internal::BlockImpl_dense::BlockImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 371 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::BlockImpl_dense::BlockImpl_dense(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 371–378

```
374 Инициализирует — : Base(xpr.data()+xpr.innerStride()*(XprTypeIsRowMajor?startCol:startRow) + xpr.outerStride()*(XprTypeIsRowMajor?startRow:startCol), blockRows, blockCols), m_xpr(xpr), m_startRow(startRow), m_startCol(startCol)
377 Вызывает init()
```

<a id="sym-1789580"></a>

## Eigen::internal::BlockImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 381 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<XprTypeNested>::type & Eigen::internal::BlockImpl_dense::nestedExpression() const
```

Границы Ctags · строки 381–384

```
383 Возвращает m_xpr
```

<a id="sym-1789581"></a>

## Eigen::internal::BlockImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 387 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE XprType & Eigen::internal::BlockImpl_dense::nestedExpression()
```

Границы Ctags · строки 387–387

```
387 Возвращает m_xpr
```

<a id="sym-1789582"></a>

## Eigen::internal::BlockImpl_dense::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 391 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::BlockImpl_dense::innerStride() const
```

AST · строки 391–396

```
393 Возвращает internal::traits<BlockType>::HasSameStorageOrderAsXprType ? m_xpr.innerStride() : m_xpr.outerStride()
```

<a id="sym-1789583"></a>

## Eigen::internal::BlockImpl_dense::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 400 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::BlockImpl_dense::outerStride() const
```

AST · строки 400–405

```
402 Возвращает internal::traits<BlockType>::HasSameStorageOrderAsXprType ? m_xpr.outerStride() : m_xpr.innerStride()
```

<a id="sym-1789584"></a>

## Eigen::internal::BlockImpl_dense::startRow

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 408 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR StorageIndex Eigen::internal::BlockImpl_dense::startRow() const
```

Возвращает результат m_startRow.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает m_startRow.value()
```

<a id="sym-1789585"></a>

## Eigen::internal::BlockImpl_dense::startCol

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 411 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR StorageIndex Eigen::internal::BlockImpl_dense::startCol() const
```

Возвращает результат m_startCol.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает m_startCol.value()
```

<a id="sym-1789586"></a>

## Eigen::internal::BlockImpl_dense::BlockImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 422 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::BlockImpl_dense::BlockImpl_dense(XprType & xpr,const Scalar * data,Index blockRows,Index blockCols)
```

AST · строки 422–426

```
423 Инициализирует — : Base(data, blockRows, blockCols), m_xpr(xpr)
425 Вызывает init()
```

<a id="sym-1789587"></a>

## Eigen::internal::BlockImpl_dense::init

Source/ThirdParty/Eigen/Eigen/src/Core/Block.h, строка 431 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::BlockImpl_dense::init()
```

AST · строки 431–436

```
433 Записывает в m_outerStride значение internal::traits<BlockType>::HasSameStorageOrderAsXprType ? m_xpr.outerStride() : m_xpr.innerStride()
```

<a id="sym-1789588"></a>

## Eigen::internal::all_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 25 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_unroller::run(const Derived & mat)
```

AST · строки 25–28

```
27 Возвращает all_unroller<Derived, UnrollCount-1, Rows>::run(mat) && mat.coeff(row, col)
```

<a id="sym-1789589"></a>

## Eigen::internal::all_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 34 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_unroller::run(const Derived &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1789590"></a>

## Eigen::internal::all_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 40 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::all_unroller::run(const Derived &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1789591"></a>

## Eigen::internal::any_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 51 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::any_unroller::run(const Derived & mat)
```

AST · строки 51–54

```
53 Возвращает any_unroller<Derived, UnrollCount-1, Rows>::run(mat) || mat.coeff(row, col)
```

<a id="sym-1789592"></a>

## Eigen::internal::any_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 60 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::any_unroller::run(const Derived &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1789593"></a>

## Eigen::internal::any_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 66 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::any_unroller::run(const Derived &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1789594"></a>

## Eigen::DenseBase::all

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 79 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::all() const
```

AST · строки 79–96

```
81 Операция — typedef internal::evaluator<Derived> Evaluator;
82 Операция — enum { unroll = SizeAtCompileTime != Dynamic && SizeAtCompileTime * (int(Evaluator::CoeffReadCost) + int(NumTraits<Scalar>::AddCost)) <= EIGEN_UNROLLING_LIMIT }
86 Объявляет — Evaluator evaluator(derived());
87 Если (unroll)
88   Возвращает internal::all_unroller<Evaluator, unroll ? int(SizeAtCompileTime) : Dynamic, internal::traits<Derived>::RowsAtCompileTime>::run(evaluator)
89 Иначе
91   Цикл — for(Index j = 0; j < cols(); ++j)
92     Цикл — for(Index i = 0; i < rows(); ++i)
93       Если (!evaluator.coeff(i, j))
93         Возвращает false
94   Возвращает true
```

<a id="sym-1789595"></a>

## Eigen::DenseBase::any

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 103 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::any() const
```

AST · строки 103–120

```
105 Операция — typedef internal::evaluator<Derived> Evaluator;
106 Операция — enum { unroll = SizeAtCompileTime != Dynamic && SizeAtCompileTime * (int(Evaluator::CoeffReadCost) + int(NumTraits<Scalar>::AddCost)) <= EIGEN_UNROLLING_LIMIT }
110 Объявляет — Evaluator evaluator(derived());
111 Если (unroll)
112   Возвращает internal::any_unroller<Evaluator, unroll ? int(SizeAtCompileTime) : Dynamic, internal::traits<Derived>::RowsAtCompileTime>::run(evaluator)
113 Иначе
115   Цикл — for(Index j = 0; j < cols(); ++j)
116     Цикл — for(Index i = 0; i < rows(); ++i)
117       Если (evaluator.coeff(i, j))
117         Возвращает true
118   Возвращает false
```

<a id="sym-1789596"></a>

## Eigen::DenseBase::count

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 127 · function

```
EIGEN_DEVICE_FUNC Eigen::Index Eigen::DenseBase::count() const
```

Границы Ctags · строки 127–130

```
129 Возвращает derived().template cast<bool>().template cast<Index>().sum()
```

<a id="sym-1789597"></a>

## Eigen::DenseBase::hasNaN

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 137 · function

```
bool Eigen::DenseBase::hasNaN() const
```

AST · строки 137–144

```
139 Ветка препроцессора — #if EIGEN_COMP_MSVC || (defined __FAST_MATH__)
140   Возвращает derived().array().isNaN().any()
141   Ветка препроцессора — #else
142     Возвращает !((derived().array()==derived().array()).all())
```

<a id="sym-1789598"></a>

## Eigen::DenseBase::allFinite

Source/ThirdParty/Eigen/Eigen/src/Core/BooleanRedux.h, строка 151 · function

```
bool Eigen::DenseBase::allFinite() const
```

AST · строки 151–158

```
153 Ветка препроцессора — #if EIGEN_COMP_MSVC || (defined __FAST_MATH__)
154   Возвращает derived().array().isFinite().all()
155   Ветка препроцессора — #else
156     Возвращает !((derived()-derived()).hasNaN())
```

<a id="sym-1789599"></a>

## Eigen::CommaInitializer::CommaInitializer

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 33 · function

```
EIGEN_DEVICE_FUNC Eigen::CommaInitializer::CommaInitializer(XprType & xpr,const Scalar & s)
```

AST · строки 33–39

```
34 Инициализирует — : m_xpr(xpr), m_row(0), m_col(1), m_currentBlockRows(1)
36 Вызывает eigen_assert(m_xpr.rows() > 0 && m_xpr.cols() > 0 && "Cannot comma-initialize a 0x0 matrix (operator<<)")
38 Записывает в m_xpr.coeffRef(0,0) значение s
```

<a id="sym-1789600"></a>

## Eigen::CommaInitializer::CommaInitializer

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 43 · function

```
EIGEN_DEVICE_FUNC Eigen::CommaInitializer::CommaInitializer(XprType & xpr,const DenseBase<OtherDerived> & other)
```

AST · строки 43–49

```
44 Инициализирует — : m_xpr(xpr), m_row(0), m_col(other.cols()), m_currentBlockRows(other.rows())
46 Вызывает eigen_assert(m_xpr.rows() >= other.rows() && m_xpr.cols() >= other.cols() && "Cannot comma-initialize a 0x0 matrix (operator<<)")
48 Записывает в m_xpr.block(0, 0, other.rows(), other.cols()) значение other
```

<a id="sym-1789601"></a>

## Eigen::CommaInitializer::CommaInitializer

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 55 · function

```
EIGEN_DEVICE_FUNC Eigen::CommaInitializer::CommaInitializer(const CommaInitializer & o)
```

AST · строки 55–61

```
56 Инициализирует — : m_xpr(o.m_xpr), m_row(o.m_row), m_col(o.m_col), m_currentBlockRows(o.m_currentBlockRows)
58 Записывает в const_cast<CommaInitializer&>(o).m_row значение m_xpr.rows()
59 Записывает в const_cast<CommaInitializer&>(o).m_col значение m_xpr.cols()
60 Записывает в const_cast<CommaInitializer&>(o).m_currentBlockRows значение 0
```

<a id="sym-1789602"></a>

## Eigen::CommaInitializer::operator ,

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 65 · function

```
EIGEN_DEVICE_FUNC CommaInitializer & Eigen::CommaInitializer::operator ,(const Scalar & s)
```

Границы Ctags · строки 65–80

```
67 Если (m_col==m_xpr.cols())
69   Обновляет m_row операцией += с m_currentBlockRows
70   Записывает в m_col значение 0
71   Записывает в m_currentBlockRows значение 1
72   Вызывает eigen_assert(m_row<m_xpr.rows() && "Too many rows passed to comma initializer (operator<<)")
75 Вызывает eigen_assert(m_col<m_xpr.cols() && "Too many coefficients passed to comma initializer (operator<<)")
77 Вызывает eigen_assert(m_currentBlockRows==1)
78 Записывает в m_xpr.coeffRef(m_row, m_col++) значение s
79 Возвращает *this
```

<a id="sym-1789603"></a>

## Eigen::CommaInitializer::operator ,

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 85 · function

```
EIGEN_DEVICE_FUNC CommaInitializer & Eigen::CommaInitializer::operator ,(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 85–102

```
87 Если (m_col==m_xpr.cols() && (other.cols()!=0 || other.rows()!=m_currentBlockRows))
89   Обновляет m_row операцией += с m_currentBlockRows
90   Записывает в m_col значение 0
91   Записывает в m_currentBlockRows значение other.rows()
92   Вызывает eigen_assert(m_row+m_currentBlockRows<=m_xpr.rows() && "Too many rows passed to comma initializer (operator<<)")
95 Вызывает eigen_assert((m_col + other.cols() <= m_xpr.cols()) && "Too many coefficients passed to comma initializer (operator<<)")
97 Вызывает eigen_assert(m_currentBlockRows==other.rows())
98 Записывает в m_xpr.template block<OtherDerived::RowsAtCompileTime, OtherDerived::ColsAtCompileTime> (m_row, m_col, other.rows(), other.cols()) значение other
100 Обновляет m_col операцией += с other.cols()
101 Возвращает *this
```

<a id="sym-1789604"></a>

## Eigen::CommaInitializer::~CommaInitializer

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 105 · function

```
EIGEN_DEVICE_FUNC Eigen::CommaInitializer::~CommaInitializer()
```

Передаёт управление finished без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 105–111

```
110 Вызывает finished()
```

<a id="sym-1789605"></a>

## Eigen::CommaInitializer::finished

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 121 · function

```
EIGEN_DEVICE_FUNC XprType & Eigen::CommaInitializer::finished()
```

Границы Ctags · строки 121–126

```
122 Вызывает eigen_assert(((m_row+m_currentBlockRows) == m_xpr.rows() || m_xpr.cols() == 0) && m_col == m_xpr.cols() && "Too few coefficients passed to comma initializer (operator<<)")
125 Возвращает m_xpr
```

<a id="sym-1789606"></a>

## Eigen::DenseBase::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 148 · function

```
EIGEN_DEVICE_FUNC CommaInitializer<Derived> Eigen::DenseBase::operator <<(const Scalar & s)
```

Границы Ctags · строки 148–151

```
150 Возвращает CommaInitializer<Derived>(*static_cast<Derived*>(this), s)
```

<a id="sym-1789607"></a>

## Eigen::DenseBase::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/CommaInitializer.h, строка 157 · function

```
EIGEN_DEVICE_FUNC CommaInitializer<Derived> Eigen::DenseBase::operator <<(const DenseBase<OtherDerived> & other)
```

AST · строки 157–160

```
159 Возвращает CommaInitializer<Derived>(*static_cast<Derived *>(this), other)
```

<a id="sym-1789608"></a>

## Eigen::internal::rcond_compute_sign::run

Source/ThirdParty/Eigen/Eigen/src/Core/ConditionEstimator.h, строка 19 · function

```
Vector Eigen::internal::rcond_compute_sign::run(const Vector & v)
```

AST · строки 19–23

```
20 Объявляет — const RealVector v_abs = v.cwiseAbs();
21 Возвращает (v_abs.array() == static_cast<typename Vector::RealScalar>(0)) .select(Vector::Ones(v.size()), v.cwiseQuotient(v_abs))
```

<a id="sym-1789609"></a>

## Eigen::internal::rcond_compute_sign::run

Source/ThirdParty/Eigen/Eigen/src/Core/ConditionEstimator.h, строка 29 · function

```
Vector Eigen::internal::rcond_compute_sign::run(const Vector & v)
```

AST · строки 29–32

```
30 Возвращает (v.array() < static_cast<typename Vector::RealScalar>(0)) .select(-Vector::Ones(v.size()), Vector::Ones(v.size()))
```

<a id="sym-1789610"></a>

## Eigen::internal::rcond_invmatrix_L1_norm_estimate

Source/ThirdParty/Eigen/Eigen/src/Core/ConditionEstimator.h, строка 56 · function

```
Decomposition::RealScalar Eigen::internal::rcond_invmatrix_L1_norm_estimate(const Decomposition & dec)
```

AST · строки 56–142

```
58 Операция — typedef typename Decomposition::MatrixType MatrixType;
59 Операция — typedef typename Decomposition::Scalar Scalar;
60 Операция — typedef typename Decomposition::RealScalar RealScalar;
61 Операция — typedef typename internal::plain_col_type<MatrixType>::type Vector;
62 Операция — typedef typename internal::plain_col_type<MatrixType, RealScalar>::type RealVector;
63 Объявляет — const bool is_complex = (NumTraits<Scalar>::IsComplex != 0);
65 Вызывает eigen_assert(dec.rows() == dec.cols())
66 Объявляет — const Index n = dec.rows();
67 Если (n == 0)
68   Возвращает 0
71 Ветка препроцессора — #ifdef __INTEL_COMPILER
72   Операция — #pragma warning push
73   Операция — #pragma warning ( disable : 2259 )
75 Объявляет — Vector v = dec.solve(Vector::Ones(n) / Scalar(n));
76 Ветка препроцессора — #ifdef __INTEL_COMPILER
77   Операция — #pragma warning pop
84 Объявляет — RealScalar lower_bound = v.template lpNorm<1>();
85 Если (n == 1)
86   Возвращает lower_bound
91 Объявляет — RealScalar old_lower_bound = lower_bound;
92 Объявляет — Vector sign_vector(n);
93 Объявляет — Vector old_sign_vector;
94 Объявляет — Index v_max_abs_index = -1;
95 Объявляет — Index old_v_max_abs_index = v_max_abs_index;
96 Цикл — for (int k = 0; k < 4; ++k)
98   Записывает в sign_vector значение internal::rcond_compute_sign<Vector, RealVector, is_complex>::run(v)
99   Если (k > 0 && !is_complex && sign_vector == old_sign_vector)
101     Выходит из ближайшего цикла или switch — break;
104   Записывает в v значение dec.adjoint().solve(sign_vector)
105   Вызывает v.real().cwiseAbs().maxCoeff(&v_max_abs_index)
106   Если (v_max_abs_index == old_v_max_abs_index)
108     Выходит из ближайшего цикла или switch — break;
111   Записывает в v значение dec.solve(Vector::Unit(n, v_max_abs_index))
112   Записывает в lower_bound значение v.template lpNorm<1>()
113   Если (lower_bound <= old_lower_bound)
115     Выходит из ближайшего цикла или switch — break;
117   Если (!is_complex)
118     Записывает в old_sign_vector значение sign_vector
120   Записывает в old_v_max_abs_index значение v_max_abs_index
121   Записывает в old_lower_bound значение lower_bound
133 Объявляет — Scalar alternating_sign(RealScalar(1));
134 Цикл — for (Index i = 0; i < n; ++i)
136   Записывает в v[i] значение alternating_sign * static_cast<RealScalar>(RealScalar(1) + (RealScalar(i) / (RealScalar(n - 1))))
137   Записывает в alternating_sign значение -alternating_sign
139 Записывает в v значение dec.solve(v)
140 Объявляет — const RealScalar alternate_lower_bound = (2 * v.template lpNorm<1>()) / (3 * RealScalar(n));
141 Возвращает numext::maxi(lower_bound, alternate_lower_bound)
```

<a id="sym-1789611"></a>

## Eigen::internal::rcond_estimate_helper

Source/ThirdParty/Eigen/Eigen/src/Core/ConditionEstimator.h, строка 159 · function

```
Decomposition::RealScalar Eigen::internal::rcond_estimate_helper(typename Decomposition::RealScalar matrix_norm,const Decomposition & dec)
```

AST · строки 159–169

```
161 Операция — typedef typename Decomposition::RealScalar RealScalar;
162 Вызывает eigen_assert(dec.rows() == dec.cols())
163 Если (dec.rows() == 0)
163   Возвращает NumTraits<RealScalar>::infinity()
164 Если (matrix_norm == RealScalar(0))
164   Возвращает RealScalar(0)
165 Если (dec.rows() == 1)
165   Возвращает RealScalar(1)
166 Объявляет — const RealScalar inverse_matrix_norm = rcond_invmatrix_L1_norm_estimate(dec);
167 Возвращает (inverse_matrix_norm == RealScalar(0) ? RealScalar(0) : (RealScalar(1) / inverse_matrix_norm) / matrix_norm)
```

<a id="sym-1789612"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const T & xpr)
```

AST · строки 94–94

```
94 Инициализирует — : Base(xpr)
94 Пустое тело функции.
```

<a id="sym-1789613"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 104 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const T & xpr)
```

AST · строки 104–104

```
104 Инициализирует — : evaluator<T>(xpr)
104 Пустое тело функции.
```

<a id="sym-1789614"></a>

## Eigen::internal::evaluator_base::evaluator_base

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator_base::evaluator_base()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1789615"></a>

## Eigen::internal::evaluator_base::~evaluator_base

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 122 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator_base::~evaluator_base()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1789616"></a>

## Eigen::internal::evaluator_base::evaluator_base

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 124 · prototype

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator_base::evaluator_base(const evaluator_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789617"></a>

## Eigen::internal::evaluator_base::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 125 · prototype

```
EIGEN_DEVICE_FUNC const evaluator_base & Eigen::internal::evaluator_base::operator =(const evaluator_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789618"></a>

## Eigen::internal::plainobjectbase_evaluator_data::plainobjectbase_evaluator_data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::plainobjectbase_evaluator_data::plainobjectbase_evaluator_data(const Scalar * ptr,Index outerStride)
```

AST · строки 139–145

```
139 Инициализирует — : data(ptr)
141 Ветка препроцессора — #ifndef EIGEN_INTERNAL_DEBUGGING
142   Вызывает EIGEN_UNUSED_VARIABLE(outerStride)
144 Вызывает eigen_internal_assert(outerStride==OuterStride)
```

<a id="sym-1789619"></a>

## Eigen::internal::plainobjectbase_evaluator_data::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 147 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::plainobjectbase_evaluator_data::outerStride() const
```

AST · строки 147–147

```
147 Возвращает OuterStride
```

<a id="sym-1789620"></a>

## Eigen::internal::plainobjectbase_evaluator_data::plainobjectbase_evaluator_data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 154 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::plainobjectbase_evaluator_data::plainobjectbase_evaluator_data(const Scalar * ptr,Index outerStride)
```

AST · строки 154–154

```
154 Инициализирует — : data(ptr), m_outerStride(outerStride)
154 Пустое тело функции.
```

<a id="sym-1789621"></a>

## Eigen::internal::plainobjectbase_evaluator_data::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 156 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::internal::plainobjectbase_evaluator_data::outerStride() const
```

AST · строки 156–156

```
156 Возвращает m_outerStride
```

<a id="sym-1789622"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 188 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator()
```

AST · строки 188–192

```
189 Инициализирует — : m_d(0,OuterStrideAtCompileTime)
191 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789623"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const PlainObjectType & m)
```

AST · строки 195–199

```
196 Инициализирует — : m_d(m.data(),IsVectorAtCompileTime ? 0 : m.outerStride())
198 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789624"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index row,Index col) const
```

AST · строки 202–208

```
204 Если (IsRowMajor)
205   Возвращает m_d.data[row * m_d.outerStride() + col]
206 Иначе
207   Возвращает m_d.data[row + col * m_d.outerStride()]
```

<a id="sym-1789625"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index index) const
```

Возвращает результат индексирования m_d.data значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_d.data.

AST · строки 211–214

```
213 Возвращает m_d.data[index]
```

<a id="sym-1789626"></a>

## Eigen::internal::evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 217 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 217–223

```
219 Если (IsRowMajor)
220   Возвращает const_cast<Scalar*>(m_d.data)[row * m_d.outerStride() + col]
221 Иначе
222   Возвращает const_cast<Scalar*>(m_d.data)[row + col * m_d.outerStride()]
```

<a id="sym-1789627"></a>

## Eigen::internal::evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator::coeffRef(Index index)
```

Границы Ctags · строки 226–229

```
228 Возвращает const_cast<Scalar*>(m_d.data)[index]
```

<a id="sym-1789628"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 233 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator::packet(Index row,Index col) const
```

AST · строки 233–239

```
235 Если (IsRowMajor)
236   Возвращает ploadt<PacketType, LoadMode>(m_d.data + row * m_d.outerStride() + col)
237 Иначе
238   Возвращает ploadt<PacketType, LoadMode>(m_d.data + row + col * m_d.outerStride())
```

<a id="sym-1789629"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 243 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator::packet(Index index) const
```

AST · строки 243–246

```
245 Возвращает ploadt<PacketType, LoadMode>(m_d.data + index)
```

<a id="sym-1789630"></a>

## Eigen::internal::evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 250 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::evaluator::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 250–258

```
252 Если (IsRowMajor)
253   Возвращает pstoret<Scalar, PacketType, StoreMode> (const_cast<Scalar*>(m_d.data) + row * m_d.outerStride() + col, x)
255 Иначе
256   Возвращает pstoret<Scalar, PacketType, StoreMode> (const_cast<Scalar*>(m_d.data) + row + col * m_d.outerStride(), x)
```

<a id="sym-1789631"></a>

## Eigen::internal::evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 262 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::evaluator::writePacket(Index index,const PacketType & x)
```

AST · строки 262–265

```
264 Возвращает pstoret<Scalar, PacketType, StoreMode>(const_cast<Scalar*>(m_d.data) + index, x)
```

<a id="sym-1789632"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 279 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1789633"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 282 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & m)
```

AST · строки 282–284

```
283 Инициализирует — : evaluator<PlainObjectBase<XprType> >(m)
284 Пустое тело функции.
```

<a id="sym-1789634"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 294 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1789635"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 297 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & m)
```

AST · строки 297–299

```
298 Инициализирует — : evaluator<PlainObjectBase<XprType> >(m)
299 Пустое тело функции.
```

<a id="sym-1789636"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 317 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & t)
```

AST · строки 317–317

```
317 Инициализирует — : m_argImpl(t.nestedExpression())
317 Пустое тело функции.
```

<a id="sym-1789637"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 323 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

Возвращает результат m_argImpl.coeff с аргументами col, row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает m_argImpl.coeff(col, row)
```

<a id="sym-1789638"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 329 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

Возвращает результат m_argImpl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает m_argImpl.coeff(index)
```

<a id="sym-1789639"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 335 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index row,Index col)
```

Возвращает результат m_argImpl.coeffRef с аргументами col, row. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 335–338

```
337 Возвращает m_argImpl.coeffRef(col, row)
```

<a id="sym-1789640"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 341 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename XprType::Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index)
```

Возвращает результат m_argImpl.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 341–344

```
343 Возвращает m_argImpl.coeffRef(index)
```

<a id="sym-1789641"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 348 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index row,Index col) const
```

AST · строки 348–351

```
350 Возвращает m_argImpl.template packet<LoadMode,PacketType>(col, row)
```

<a id="sym-1789642"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 355 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index index) const
```

AST · строки 355–358

```
357 Возвращает m_argImpl.template packet<LoadMode,PacketType>(index)
```

<a id="sym-1789643"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 362 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 362–365

```
364 Вызывает m_argImpl.template writePacket<StoreMode,PacketType>(col, row, x)
```

<a id="sym-1789644"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 369 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index index,const PacketType & x)
```

AST · строки 369–372

```
371 Вызывает m_argImpl.template writePacket<StoreMode,PacketType>(index, x)
```

<a id="sym-1789645"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 389 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType i,IndexType j) const
```

Возвращает результат op с аргументами i,j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает op(i,j)
```

<a id="sym-1789646"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 391 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType i) const
```

Возвращает результат op с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает op(i)
```

<a id="sym-1789647"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 393 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType i,IndexType j) const
```

AST · строки 393–393

```
393 Возвращает op.template packetOp<T>(i,j)
```

<a id="sym-1789648"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 394 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType i) const
```

AST · строки 394–394

```
394 Возвращает op.template packetOp<T>(i)
```

<a id="sym-1789649"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 401 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType=0,IndexType=0) const
```

Возвращает результат op без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает op()
```

<a id="sym-1789650"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 402 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType=0,IndexType=0) const
```

AST · строки 402–402

```
402 Возвращает op.template packetOp<T>()
```

<a id="sym-1789651"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 409 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType i,IndexType j=0) const
```

Возвращает результат op с аргументами i,j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–409

```
409 Возвращает op(i,j)
```

<a id="sym-1789652"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 410 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType i,IndexType j=0) const
```

AST · строки 410–410

```
410 Возвращает op.template packetOp<T>(i,j)
```

<a id="sym-1789653"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 420 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType i,IndexType j) const
```

AST · строки 420–423

```
421 Вызывает eigen_assert(i==0 || j==0)
422 Возвращает op(i+j)
```

<a id="sym-1789654"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 424 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType i,IndexType j) const
```

AST · строки 424–427

```
425 Вызывает eigen_assert(i==0 || j==0)
426 Возвращает op.template packetOp<T>(i+j)
```

<a id="sym-1789655"></a>

## Eigen::internal::nullary_wrapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 430 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::nullary_wrapper::operator ()(const NullaryOp & op,IndexType i) const
```

Возвращает результат op с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает op(i)
```

<a id="sym-1789656"></a>

## Eigen::internal::nullary_wrapper::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 432 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::nullary_wrapper::packetOp(const NullaryOp & op,IndexType i) const
```

AST · строки 432–432

```
432 Возвращает op.template packetOp<T>(i)
```

<a id="sym-1789657"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 514 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & n)
```

Передаёт управление EIGEN_INTERNAL_CHECK_COST_VALUE с аргументами CoeffReadCost. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 514–518

```
517 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789658"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 524 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(IndexType row,IndexType col) const
```

Возвращает результат m_wrapper с аргументами m_functor, row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает m_wrapper(m_functor, row, col)
```

<a id="sym-1789659"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 531 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(IndexType index) const
```

Возвращает результат m_wrapper с аргументами m_functor,index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает m_wrapper(m_functor,index)
```

<a id="sym-1789660"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 538 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator::packet(IndexType row,IndexType col) const
```

AST · строки 538–541

```
540 Возвращает m_wrapper.template packetOp<PacketType>(m_functor, row, col)
```

<a id="sym-1789661"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 545 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator::packet(IndexType index) const
```

AST · строки 545–548

```
547 Возвращает m_wrapper.template packetOp<PacketType>(m_functor, index)
```

<a id="sym-1789662"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 572 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

AST · строки 572–576

```
572 Инициализирует — : m_d(op)
574 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<UnaryOp>::Cost)
575 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789663"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 581 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 581–584

```
583 Возвращает m_d.func()(m_d.argImpl.coeff(row, col))
```

<a id="sym-1789664"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 587 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 587–590

```
589 Возвращает m_d.func()(m_d.argImpl.coeff(index))
```

<a id="sym-1789665"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 594 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index row,Index col) const
```

AST · строки 594–597

```
596 Возвращает m_d.func().packetOp(m_d.argImpl.template packet<LoadMode, PacketType>(row, col))
```

<a id="sym-1789666"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 601 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index index) const
```

AST · строки 601–604

```
603 Возвращает m_d.func().packetOp(m_d.argImpl.template packet<LoadMode, PacketType>(index))
```

<a id="sym-1789667"></a>

## Eigen::internal::unary_evaluator::Data::Data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 612 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::Data::Data(const XprType & xpr)
```

AST · строки 612–612

```
612 Инициализирует — : op(xpr.functor()), argImpl(xpr.nestedExpression())
612 Пустое тело функции.
```

<a id="sym-1789668"></a>

## Eigen::internal::unary_evaluator::Data::func

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 614 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const UnaryOp & Eigen::internal::unary_evaluator::Data::func() const
```

Границы Ctags · строки 614–614

```
614 Возвращает op
```

<a id="sym-1789669"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 632 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 632–632

```
632 Пустое тело функции.
```

<a id="sym-1789670"></a>

## Eigen::internal::ternary_evaluator::ternary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 663 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::ternary_evaluator::ternary_evaluator(const XprType & xpr)
```

Границы Ctags · строки 663–667

```
665 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<TernaryOp>::Cost)
666 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789671"></a>

## Eigen::internal::ternary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 672 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::ternary_evaluator::coeff(Index row,Index col) const
```

AST · строки 672–675

```
674 Возвращает m_d.func()(m_d.arg1Impl.coeff(row, col), m_d.arg2Impl.coeff(row, col), m_d.arg3Impl.coeff(row, col))
```

<a id="sym-1789672"></a>

## Eigen::internal::ternary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 678 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::ternary_evaluator::coeff(Index index) const
```

AST · строки 678–681

```
680 Возвращает m_d.func()(m_d.arg1Impl.coeff(index), m_d.arg2Impl.coeff(index), m_d.arg3Impl.coeff(index))
```

<a id="sym-1789673"></a>

## Eigen::internal::ternary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 685 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::ternary_evaluator::packet(Index row,Index col) const
```

AST · строки 685–690

```
687 Возвращает m_d.func().packetOp(m_d.arg1Impl.template packet<LoadMode,PacketType>(row, col), m_d.arg2Impl.template packet<LoadMode,PacketType>(row, col), m_d.arg3Impl.template packet<LoadMode,PacketType>(row, col))
```

<a id="sym-1789674"></a>

## Eigen::internal::ternary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 694 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::ternary_evaluator::packet(Index index) const
```

AST · строки 694–699

```
696 Возвращает m_d.func().packetOp(m_d.arg1Impl.template packet<LoadMode,PacketType>(index), m_d.arg2Impl.template packet<LoadMode,PacketType>(index), m_d.arg3Impl.template packet<LoadMode,PacketType>(index))
```

<a id="sym-1789675"></a>

## Eigen::internal::ternary_evaluator::Data::Data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 706 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::ternary_evaluator::Data::Data(const XprType & xpr)
```

AST · строки 706–706

```
706 Инициализирует — : op(xpr.functor()), arg1Impl(xpr.arg1()), arg2Impl(xpr.arg2()), arg3Impl(xpr.arg3())
706 Пустое тело функции.
```

<a id="sym-1789676"></a>

## Eigen::internal::ternary_evaluator::Data::func

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 708 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const TernaryOp & Eigen::internal::ternary_evaluator::Data::func() const
```

Границы Ctags · строки 708–708

```
708 Возвращает op
```

<a id="sym-1789677"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 729 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

AST · строки 729–729

```
729 Инициализирует — : Base(xpr)
729 Пустое тело функции.
```

<a id="sym-1789678"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 758 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 758–762

```
758 Инициализирует — : m_d(xpr)
760 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
761 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789679"></a>

## Eigen::internal::binary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 767 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::binary_evaluator::coeff(Index row,Index col) const
```

AST · строки 767–770

```
769 Возвращает m_d.func()(m_d.lhsImpl.coeff(row, col), m_d.rhsImpl.coeff(row, col))
```

<a id="sym-1789680"></a>

## Eigen::internal::binary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 773 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::binary_evaluator::coeff(Index index) const
```

AST · строки 773–776

```
775 Возвращает m_d.func()(m_d.lhsImpl.coeff(index), m_d.rhsImpl.coeff(index))
```

<a id="sym-1789681"></a>

## Eigen::internal::binary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 780 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::binary_evaluator::packet(Index row,Index col) const
```

AST · строки 780–784

```
782 Возвращает m_d.func().packetOp(m_d.lhsImpl.template packet<LoadMode,PacketType>(row, col), m_d.rhsImpl.template packet<LoadMode,PacketType>(row, col))
```

<a id="sym-1789682"></a>

## Eigen::internal::binary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 788 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::binary_evaluator::packet(Index index) const
```

AST · строки 788–792

```
790 Возвращает m_d.func().packetOp(m_d.lhsImpl.template packet<LoadMode,PacketType>(index), m_d.rhsImpl.template packet<LoadMode,PacketType>(index))
```

<a id="sym-1789683"></a>

## Eigen::internal::binary_evaluator::Data::Data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 800 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::Data::Data(const XprType & xpr)
```

AST · строки 800–800

```
800 Инициализирует — : op(xpr.functor()), lhsImpl(xpr.lhs()), rhsImpl(xpr.rhs())
800 Пустое тело функции.
```

<a id="sym-1789684"></a>

## Eigen::internal::binary_evaluator::Data::func

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 802 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const BinaryOp & Eigen::internal::binary_evaluator::Data::func() const
```

Границы Ctags · строки 802–802

```
802 Возвращает op
```

<a id="sym-1789685"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 827 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

Границы Ctags · строки 827–831

```
829 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<UnaryOp>::Cost)
830 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789686"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 837 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 837–840

```
839 Возвращает m_d.func()(m_d.argImpl.coeff(row, col))
```

<a id="sym-1789687"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 843 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 843–846

```
845 Возвращает m_d.func()(m_d.argImpl.coeff(index))
```

<a id="sym-1789688"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 849 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 849–852

```
851 Возвращает m_d.func()(m_d.argImpl.coeffRef(row, col))
```

<a id="sym-1789689"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 855 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index)
```

Границы Ctags · строки 855–858

```
857 Возвращает m_d.func()(m_d.argImpl.coeffRef(index))
```

<a id="sym-1789690"></a>

## Eigen::internal::unary_evaluator::Data::Data

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 866 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::Data::Data(const XprType & xpr)
```

AST · строки 866–866

```
866 Инициализирует — : op(xpr.functor()), argImpl(xpr.nestedExpression())
866 Пустое тело функции.
```

<a id="sym-1789691"></a>

## Eigen::internal::unary_evaluator::Data::func

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 868 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const UnaryOp & Eigen::internal::unary_evaluator::Data::func() const
```

Границы Ctags · строки 868–868

```
868 Возвращает op
```

<a id="sym-1789692"></a>

## Eigen::internal::mapbase_evaluator::mapbase_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 898 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::mapbase_evaluator::mapbase_evaluator(const XprType & map)
```

AST · строки 898–906

```
899 Инициализирует — : m_data(const_cast<PointerType>(map.data())), m_innerStride(map.innerStride()), m_outerStride(map.outerStride())
903 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(evaluator<Derived>::Flags&PacketAccessBit, internal::inner_stride_at_compile_time<Derived>::ret==1), PACKET_ACCESS_REQUIRES_TO_HAVE_INNER_STRIDE_FIXED_TO_1)
905 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789693"></a>

## Eigen::internal::mapbase_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 909 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::mapbase_evaluator::coeff(Index row,Index col) const
```

AST · строки 909–912

```
911 Возвращает m_data[col * colStride() + row * rowStride()]
```

<a id="sym-1789694"></a>

## Eigen::internal::mapbase_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 915 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::mapbase_evaluator::coeff(Index index) const
```

AST · строки 915–918

```
917 Возвращает m_data[index * m_innerStride.value()]
```

<a id="sym-1789695"></a>

## Eigen::internal::mapbase_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 921 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::mapbase_evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 921–924

```
923 Возвращает m_data[col * colStride() + row * rowStride()]
```

<a id="sym-1789696"></a>

## Eigen::internal::mapbase_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 927 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::mapbase_evaluator::coeffRef(Index index)
```

Границы Ctags · строки 927–930

```
929 Возвращает m_data[index * m_innerStride.value()]
```

<a id="sym-1789697"></a>

## Eigen::internal::mapbase_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 934 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::mapbase_evaluator::packet(Index row,Index col) const
```

AST · строки 934–938

```
936 Объявляет — PointerType ptr = m_data + row * rowStride() + col * colStride();
937 Возвращает internal::ploadt<PacketType, LoadMode>(ptr)
```

<a id="sym-1789698"></a>

## Eigen::internal::mapbase_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 942 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::mapbase_evaluator::packet(Index index) const
```

AST · строки 942–945

```
944 Возвращает internal::ploadt<PacketType, LoadMode>(m_data + index * m_innerStride.value())
```

<a id="sym-1789699"></a>

## Eigen::internal::mapbase_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 949 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::mapbase_evaluator::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 949–953

```
951 Объявляет — PointerType ptr = m_data + row * rowStride() + col * colStride();
952 Возвращает internal::pstoret<Scalar, PacketType, StoreMode>(ptr, x)
```

<a id="sym-1789700"></a>

## Eigen::internal::mapbase_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 957 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::mapbase_evaluator::writePacket(Index index,const PacketType & x)
```

AST · строки 957–960

```
959 Вызывает internal::pstoret<Scalar, PacketType, StoreMode>(m_data + index * m_innerStride.value(), x)
```

<a id="sym-1789701"></a>

## Eigen::internal::mapbase_evaluator::rowStride

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 963 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::mapbase_evaluator::rowStride() const
```

AST · строки 963–965

```
964 Возвращает XprType::IsRowMajor ? m_outerStride.value() : m_innerStride.value()
```

<a id="sym-1789702"></a>

## Eigen::internal::mapbase_evaluator::colStride

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 967 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::mapbase_evaluator::colStride() const
```

AST · строки 967–969

```
968 Возвращает XprType::IsRowMajor ? m_innerStride.value() : m_outerStride.value()
```

<a id="sym-1789703"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1004 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & map)
```

Границы Ctags · строки 1004–1006

```
1006 Пустое тело функции.
```

<a id="sym-1789704"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1023 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & ref)
```

AST · строки 1023–1025

```
1024 Инициализирует — : mapbase_evaluator<XprType, PlainObjectType>(ref)
1025 Пустое тело функции.
```

<a id="sym-1789705"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1079 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & block)
```

AST · строки 1079–1082

```
1079 Инициализирует — : block_evaluator_type(block)
1081 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789706"></a>

## Eigen::internal::block_evaluator::block_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1093 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::block_evaluator::block_evaluator(const XprType & block)
```

AST · строки 1093–1095

```
1094 Инициализирует — : unary_evaluator<XprType>(block)
1095 Пустое тело функции.
```

<a id="sym-1789707"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1105 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & block)
```

AST · строки 1105–1110

```
1106 Инициализирует — : m_argImpl(block.nestedExpression()), m_startRow(block.startRow()), m_startCol(block.startCol()), m_linear_offset(ForwardLinearAccess?(ArgType::IsRowMajor ? block.startRow()*block.nestedExpression().cols() + block.startCol() : block.startCol()*block.nestedExpression().rows() + block.startRow()):0)
1110 Пустое тело функции.
```

<a id="sym-1789708"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 1121–1124

```
1123 Возвращает m_argImpl.coeff(m_startRow.value() + row, m_startCol.value() + col)
```

<a id="sym-1789709"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 1127–1130

```
1129 Возвращает linear_coeff_impl(index, bool_constant<ForwardLinearAccess>())
```

<a id="sym-1789710"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1133 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 1133–1136

```
1135 Возвращает m_argImpl.coeffRef(m_startRow.value() + row, m_startCol.value() + col)
```

<a id="sym-1789711"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index)
```

Границы Ctags · строки 1139–1142

```
1141 Возвращает linear_coeffRef_impl(index, bool_constant<ForwardLinearAccess>())
```

<a id="sym-1789712"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1146 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index row,Index col) const
```

AST · строки 1146–1149

```
1148 Возвращает m_argImpl.template packet<LoadMode,PacketType>(m_startRow.value() + row, m_startCol.value() + col)
```

<a id="sym-1789713"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1153 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index index) const
```

AST · строки 1153–1160

```
1155 Если (ForwardLinearAccess)
1156   Возвращает m_argImpl.template packet<LoadMode,PacketType>(m_linear_offset.value() + index)
1157 Иначе
1158   Возвращает packet<LoadMode,PacketType>(RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0)
```

<a id="sym-1789714"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1164 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 1164–1167

```
1166 Возвращает m_argImpl.template writePacket<StoreMode,PacketType>(m_startRow.value() + row, m_startCol.value() + col, x)
```

<a id="sym-1789715"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1171 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index index,const PacketType & x)
```

AST · строки 1171–1179

```
1173 Если (ForwardLinearAccess)
1174   Возвращает m_argImpl.template writePacket<StoreMode,PacketType>(m_linear_offset.value() + index, x)
1175 Иначе
1176   Возвращает writePacket<StoreMode,PacketType>(RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0, x)
```

<a id="sym-1789716"></a>

## Eigen::internal::unary_evaluator::linear_coeff_impl

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1183 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::linear_coeff_impl(Index index,internal::true_type) const
```

AST · строки 1183–1186

```
1185 Возвращает m_argImpl.coeff(m_linear_offset.value() + index)
```

<a id="sym-1789717"></a>

## Eigen::internal::unary_evaluator::linear_coeff_impl

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1188 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::linear_coeff_impl(Index index,internal::false_type) const
```

Возвращает результат coeff с аргументами RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает coeff(RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0)
```

<a id="sym-1789718"></a>

## Eigen::internal::unary_evaluator::linear_coeffRef_impl

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1194 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::linear_coeffRef_impl(Index index,internal::true_type)
```

Границы Ctags · строки 1194–1197

```
1196 Возвращает m_argImpl.coeffRef(m_linear_offset.value() + index)
```

<a id="sym-1789719"></a>

## Eigen::internal::unary_evaluator::linear_coeffRef_impl

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1199 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::linear_coeffRef_impl(Index index,internal::false_type)
```

Возвращает результат coeffRef с аргументами RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1199–1202

```
1201 Возвращает coeffRef(RowsAtCompileTime == 1 ? 0 : index, RowsAtCompileTime == 1 ? index : 0)
```

<a id="sym-1789720"></a>

## Eigen::internal::block_evaluator::block_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1222 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::block_evaluator::block_evaluator(const XprType & block)
```

AST · строки 1222–1227

```
1223 Инициализирует — : mapbase_evaluator<XprType, typename XprType::PlainObject>(block)
1226 Вызывает eigen_assert(((internal::UIntPtr(block.data()) % EIGEN_PLAIN_ENUM_MAX(1,evaluator<XprType>::Alignment)) == 0) && "data is not aligned")
```

<a id="sym-1789721"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1251 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & select)
```

AST · строки 1251–1257

```
1252 Инициализирует — : m_conditionImpl(select.conditionMatrix()), m_thenImpl(select.thenMatrix()), m_elseImpl(select.elseMatrix())
1256 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1789722"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1262 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index row,Index col) const
```

AST · строки 1262–1268

```
1264 Если (m_conditionImpl.coeff(row, col))
1265   Возвращает m_thenImpl.coeff(row, col)
1266 Иначе
1267   Возвращает m_elseImpl.coeff(row, col)
```

<a id="sym-1789723"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1271 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index index) const
```

AST · строки 1271–1277

```
1273 Если (m_conditionImpl.coeff(index))
1274   Возвращает m_thenImpl.coeff(index)
1275 Иначе
1276   Возвращает m_elseImpl.coeff(index)
```

<a id="sym-1789724"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1309 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & replicate)
```

AST · строки 1309–1314

```
1310 Инициализирует — : m_arg(replicate.nestedExpression()), m_argImpl(m_arg), m_rows(replicate.nestedExpression().rows()), m_cols(replicate.nestedExpression().cols())
1314 Пустое тело функции.
```

<a id="sym-1789725"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1317 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 1317–1328

```
1320 Объявляет — const Index actual_row = internal::traits<XprType>::RowsAtCompileTime==1 ? 0 : RowFactor==1 ? row : row % m_rows.value();
1323 Объявляет — const Index actual_col = internal::traits<XprType>::ColsAtCompileTime==1 ? 0 : ColFactor==1 ? col : col % m_cols.value();
1327 Возвращает m_argImpl.coeff(actual_row, actual_col)
```

<a id="sym-1789726"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1331 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 1331–1339

```
1334 Объявляет — const Index actual_index = internal::traits<XprType>::RowsAtCompileTime==1 ? (ColFactor==1 ? index : index%m_cols.value()) : (RowFactor==1 ? index : index%m_rows.value());
1338 Возвращает m_argImpl.coeff(actual_index)
```

<a id="sym-1789727"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1343 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index row,Index col) const
```

AST · строки 1343–1353

```
1345 Объявляет — const Index actual_row = internal::traits<XprType>::RowsAtCompileTime==1 ? 0 : RowFactor==1 ? row : row % m_rows.value();
1348 Объявляет — const Index actual_col = internal::traits<XprType>::ColsAtCompileTime==1 ? 0 : ColFactor==1 ? col : col % m_cols.value();
1352 Возвращает m_argImpl.template packet<LoadMode,PacketType>(actual_row, actual_col)
```

<a id="sym-1789728"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1357 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index index) const
```

AST · строки 1357–1364

```
1359 Объявляет — const Index actual_index = internal::traits<XprType>::RowsAtCompileTime==1 ? (ColFactor==1 ? index : index%m_cols.value()) : (RowFactor==1 ? index : index%m_rows.value());
1363 Возвращает m_argImpl.template packet<LoadMode,PacketType>(actual_index)
```

<a id="sym-1789729"></a>

## Eigen::internal::evaluator_wrapper_base::evaluator_wrapper_base

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1390 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator_wrapper_base::evaluator_wrapper_base(const ArgType & arg)
```

AST · строки 1390–1390

```
1390 Инициализирует — : m_argImpl(arg)
1390 Пустое тело функции.
```

<a id="sym-1789730"></a>

## Eigen::internal::evaluator_wrapper_base::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1396 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator_wrapper_base::coeff(Index row,Index col) const
```

Возвращает результат m_argImpl.coeff с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает m_argImpl.coeff(row, col)
```

<a id="sym-1789731"></a>

## Eigen::internal::evaluator_wrapper_base::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1402 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator_wrapper_base::coeff(Index index) const
```

Возвращает результат m_argImpl.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1405

```
1404 Возвращает m_argImpl.coeff(index)
```

<a id="sym-1789732"></a>

## Eigen::internal::evaluator_wrapper_base::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1408 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator_wrapper_base::coeffRef(Index row,Index col)
```

Возвращает результат m_argImpl.coeffRef с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1408–1411

```
1410 Возвращает m_argImpl.coeffRef(row, col)
```

<a id="sym-1789733"></a>

## Eigen::internal::evaluator_wrapper_base::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1414 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator_wrapper_base::coeffRef(Index index)
```

Возвращает результат m_argImpl.coeffRef с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1414–1417

```
1416 Возвращает m_argImpl.coeffRef(index)
```

<a id="sym-1789734"></a>

## Eigen::internal::evaluator_wrapper_base::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1421 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator_wrapper_base::packet(Index row,Index col) const
```

AST · строки 1421–1424

```
1423 Возвращает m_argImpl.template packet<LoadMode,PacketType>(row, col)
```

<a id="sym-1789735"></a>

## Eigen::internal::evaluator_wrapper_base::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1428 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator_wrapper_base::packet(Index index) const
```

AST · строки 1428–1431

```
1430 Возвращает m_argImpl.template packet<LoadMode,PacketType>(index)
```

<a id="sym-1789736"></a>

## Eigen::internal::evaluator_wrapper_base::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1435 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::evaluator_wrapper_base::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 1435–1438

```
1437 Вызывает m_argImpl.template writePacket<StoreMode>(row, col, x)
```

<a id="sym-1789737"></a>

## Eigen::internal::evaluator_wrapper_base::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1442 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::evaluator_wrapper_base::writePacket(Index index,const PacketType & x)
```

AST · строки 1442–1445

```
1444 Вызывает m_argImpl.template writePacket<StoreMode>(index, x)
```

<a id="sym-1789738"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1458 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & wrapper)
```

AST · строки 1458–1460

```
1459 Инициализирует — : evaluator_wrapper_base<MatrixWrapper<TArgType> >(wrapper.nestedExpression())
1460 Пустое тело функции.
```

<a id="sym-1789739"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1470 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & wrapper)
```

AST · строки 1470–1472

```
1471 Инициализирует — : evaluator_wrapper_base<ArrayWrapper<TArgType> >(wrapper.nestedExpression())
1472 Пустое тело функции.
```

<a id="sym-1789740"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1513 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::unary_evaluator(const XprType & reverse)
```

AST · строки 1513–1517

```
1514 Инициализирует — : m_argImpl(reverse.nestedExpression()), m_rows(ReverseRow ? reverse.nestedExpression().rows() : 1), m_cols(ReverseCol ? reverse.nestedExpression().cols() : 1)
1517 Пустое тело функции.
```

<a id="sym-1789741"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1520 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 1520–1524

```
1522 Возвращает m_argImpl.coeff(ReverseRow ? m_rows.value() - row - 1 : row, ReverseCol ? m_cols.value() - col - 1 : col)
```

<a id="sym-1789742"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1527 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 1527–1530

```
1529 Возвращает m_argImpl.coeff(m_rows.value() * m_cols.value() - index - 1)
```

<a id="sym-1789743"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1533 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 1533–1537

```
1535 Возвращает m_argImpl.coeffRef(ReverseRow ? m_rows.value() - row - 1 : row, ReverseCol ? m_cols.value() - col - 1 : col)
```

<a id="sym-1789744"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1540 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index)
```

Границы Ctags · строки 1540–1543

```
1542 Возвращает m_argImpl.coeffRef(m_rows.value() * m_cols.value() - index - 1)
```

<a id="sym-1789745"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1547 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index row,Index col) const
```

AST · строки 1547–1558

```
1549 Операция — enum { PacketSize = unpacket_traits<PacketType>::size, OffsetRow = ReverseRow && IsColMajor ? PacketSize : 1, OffsetCol = ReverseCol && IsRowMajor ? PacketSize : 1 }
1554 Операция — typedef internal::reverse_packet_cond<PacketType,ReversePacket> reverse_packet;
1555 Возвращает reverse_packet::run(m_argImpl.template packet<LoadMode,PacketType>( ReverseRow ? m_rows.value() - row - OffsetRow : row, ReverseCol ? m_cols.value() - col - OffsetCol : col))
```

<a id="sym-1789746"></a>

## Eigen::internal::unary_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1562 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::unary_evaluator::packet(Index index) const
```

AST · строки 1562–1566

```
1564 Операция — enum { PacketSize = unpacket_traits<PacketType>::size }
1565 Возвращает preverse(m_argImpl.template packet<LoadMode,PacketType>(m_rows.value() * m_cols.value() - index - PacketSize))
```

<a id="sym-1789747"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1570 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index row,Index col,const PacketType & x)
```

AST · строки 1570–1583

```
1573 Операция — enum { PacketSize = unpacket_traits<PacketType>::size, OffsetRow = ReverseRow && IsColMajor ? PacketSize : 1, OffsetCol = ReverseCol && IsRowMajor ? PacketSize : 1 }
1578 Операция — typedef internal::reverse_packet_cond<PacketType,ReversePacket> reverse_packet;
1579 Вызывает m_argImpl.template writePacket<LoadMode>( ReverseRow ? m_rows.value() - row - OffsetRow : row, ReverseCol ? m_cols.value() - col - OffsetCol : col, reverse_packet::run(x))
```

<a id="sym-1789748"></a>

## Eigen::internal::unary_evaluator::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1587 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::unary_evaluator::writePacket(Index index,const PacketType & x)
```

AST · строки 1587–1592

```
1589 Операция — enum { PacketSize = unpacket_traits<PacketType>::size }
1590 Вызывает m_argImpl.template writePacket<LoadMode> (m_rows.value() * m_cols.value() - index - PacketSize, preverse(x))
```

<a id="sym-1789749"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1621 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & diagonal)
```

AST · строки 1621–1624

```
1622 Инициализирует — : m_argImpl(diagonal.nestedExpression()), m_index(diagonal.index())
1624 Пустое тело функции.
```

<a id="sym-1789750"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1630 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index row,Index) const
```

AST · строки 1630–1633

```
1632 Возвращает m_argImpl.coeff(row + rowOffset(), row + colOffset())
```

<a id="sym-1789751"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1636 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::evaluator::coeff(Index index) const
```

AST · строки 1636–1639

```
1638 Возвращает m_argImpl.coeff(index + rowOffset(), index + colOffset())
```

<a id="sym-1789752"></a>

## Eigen::internal::evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1642 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator::coeffRef(Index row,Index)
```

Границы Ctags · строки 1642–1645

```
1644 Возвращает m_argImpl.coeffRef(row + rowOffset(), row + colOffset())
```

<a id="sym-1789753"></a>

## Eigen::internal::evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1648 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::evaluator::coeffRef(Index index)
```

Границы Ctags · строки 1648–1651

```
1650 Возвращает m_argImpl.coeffRef(index + rowOffset(), index + colOffset())
```

<a id="sym-1789754"></a>

## Eigen::internal::evaluator::rowOffset

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1659 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::evaluator::rowOffset() const
```

AST · строки 1659–1659

```
1659 Возвращает m_index.value() > 0 ? 0 : -m_index.value()
```

<a id="sym-1789755"></a>

## Eigen::internal::evaluator::colOffset

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1661 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::internal::evaluator::colOffset() const
```

AST · строки 1661–1661

```
1661 Возвращает m_index.value() > 0 ? m_index.value() : 0
```

<a id="sym-1789756"></a>

## Eigen::internal::EvalToTemp::EvalToTemp

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1689 · function

```
EvalToTemp Eigen::internal::EvalToTemp::EvalToTemp(const ArgType & arg)
```

AST · строки 1689–1691

```
1690 Инициализирует — : m_arg(arg)
1691 Пустое тело функции.
```

<a id="sym-1789757"></a>

## Eigen::internal::EvalToTemp::arg

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1693 · function

```
const ArgType & Eigen::internal::EvalToTemp::arg() const
```

Границы Ctags · строки 1693–1696

```
1695 Возвращает m_arg
```

<a id="sym-1789758"></a>

## Eigen::internal::EvalToTemp::rows

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1698 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::EvalToTemp::rows() const
```

Возвращает результат m_arg.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1698–1701

```
1700 Возвращает m_arg.rows()
```

<a id="sym-1789759"></a>

## Eigen::internal::EvalToTemp::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1703 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::EvalToTemp::cols() const
```

Возвращает результат m_arg.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1703–1706

```
1705 Возвращает m_arg.cols()
```

<a id="sym-1789760"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1720 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 1720–1724

```
1723 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
```

<a id="sym-1789761"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreEvaluators.h, строка 1727 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const ArgType & arg)
```

Границы Ctags · строки 1727–1731

```
1730 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
```

<a id="sym-1789762"></a>

## Eigen::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 41 · function

```
Eigen::InnerIterator::InnerIterator(const XprType & xpr,const Index & outerId)
```

AST · строки 41–43

```
42 Инициализирует — : m_eval(xpr), m_iter(m_eval, outerId, xpr.innerSize())
43 Пустое тело функции.
```

<a id="sym-1789763"></a>

## Eigen::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 46 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::InnerIterator::value() const
```

Возвращает результат m_iter.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает m_iter.value()
```

<a id="sym-1789764"></a>

## Eigen::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 50 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::InnerIterator::operator ++()
```

Границы Ctags с фрагментами · строки 50–50

```
50 Вызывает m_iter.operator++()
50 Возвращает *this
```

<a id="sym-1789765"></a>

## Eigen::InnerIterator::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 51 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::InnerIterator::operator +=(Index i)
```

Границы Ctags с фрагментами · строки 51–51

```
51 Вызывает m_iter.operator+=(i)
51 Возвращает *this
```

<a id="sym-1789766"></a>

## Eigen::InnerIterator::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 52 · function

```
EIGEN_STRONG_INLINE InnerIterator Eigen::InnerIterator::operator +(Index i)
```

AST · строки 52–53

```
53 Объявляет — InnerIterator result(*this);
53 Обновляет result операцией += с i
53 Возвращает result
```

<a id="sym-1789767"></a>

## Eigen::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 57 · function

```
EIGEN_STRONG_INLINE Index Eigen::InnerIterator::index() const
```

Возвращает результат m_iter.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает m_iter.index()
```

<a id="sym-1789768"></a>

## Eigen::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 59 · function

```
EIGEN_STRONG_INLINE Index Eigen::InnerIterator::row() const
```

Возвращает результат m_iter.row без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает m_iter.row()
```

<a id="sym-1789769"></a>

## Eigen::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 61 · function

```
EIGEN_STRONG_INLINE Index Eigen::InnerIterator::col() const
```

Возвращает результат m_iter.col без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает m_iter.col()
```

<a id="sym-1789770"></a>

## Eigen::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 63 · function

```
EIGEN_STRONG_INLINE Eigen::InnerIterator::operator bool() const
```

Границы Ctags · строки 63–63

```
63 Возвращает m_iter
```

<a id="sym-1789771"></a>

## Eigen::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 72 · prototype

```
Eigen::InnerIterator::InnerIterator(const EigenBase<T> &,Index outer)
```

Комментарий исходника

```
If you get here, then you're not using the right InnerIterator type, e.g.:
SparseMatrix<double,RowMajor> A;
SparseMatrix<double>::InnerIterator it(A,0);
```

<a id="sym-1789772"></a>

## Eigen::internal::inner_iterator_selector::inner_iterator_selector

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 87 · function

```
EIGEN_STRONG_INLINE Eigen::internal::inner_iterator_selector::inner_iterator_selector(const EvaluatorType & eval,const Index & outerId,const Index & innerSize)
```

Границы Ctags · строки 87–89

```
89 Пустое тело функции.
```

<a id="sym-1789773"></a>

## Eigen::internal::inner_iterator_selector::value

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 91 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::inner_iterator_selector::value() const
```

AST · строки 91–95

```
93 Возвращает (IsRowMajor) ? m_eval.coeff(m_outer, m_inner) : m_eval.coeff(m_inner, m_outer)
```

<a id="sym-1789774"></a>

## Eigen::internal::inner_iterator_selector::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 97 · function

```
EIGEN_STRONG_INLINE inner_iterator_selector & Eigen::internal::inner_iterator_selector::operator ++()
```

Границы Ctags · строки 97–97

```
97 Операция — m_inner++
97 Возвращает *this
```

<a id="sym-1789775"></a>

## Eigen::internal::inner_iterator_selector::index

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 99 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::inner_iterator_selector::index() const
```

AST · строки 99–99

```
99 Возвращает m_inner
```

<a id="sym-1789776"></a>

## Eigen::internal::inner_iterator_selector::row

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 100 · function

```
Index Eigen::internal::inner_iterator_selector::row() const
```

AST · строки 100–100

```
100 Возвращает IsRowMajor ? m_outer : index()
```

<a id="sym-1789777"></a>

## Eigen::internal::inner_iterator_selector::col

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 101 · function

```
Index Eigen::internal::inner_iterator_selector::col() const
```

AST · строки 101–101

```
101 Возвращает IsRowMajor ? index() : m_outer
```

<a id="sym-1789778"></a>

## Eigen::internal::inner_iterator_selector::operator bool

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 103 · function

```
EIGEN_STRONG_INLINE Eigen::internal::inner_iterator_selector::operator bool() const
```

Границы Ctags · строки 103–103

```
103 Возвращает m_inner < m_end && m_inner>=0
```

<a id="sym-1789779"></a>

## Eigen::internal::inner_iterator_selector::inner_iterator_selector

Source/ThirdParty/Eigen/Eigen/src/Core/CoreIterators.h, строка 123 · function

```
EIGEN_STRONG_INLINE Eigen::internal::inner_iterator_selector::inner_iterator_selector(const EvaluatorType & eval,const Index & outerId,const Index &)
```

Границы Ctags · строки 123–125

```
125 Пустое тело функции.
```

<a id="sym-1789780"></a>

## Eigen::CwiseBinaryOp::CwiseBinaryOp

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 106 · prototype

```
EIGEN_STRONG_INLINE Eigen::CwiseBinaryOp::CwiseBinaryOp(const CwiseBinaryOp<BinaryOp,LhsType,RhsType> &)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1789781"></a>

## Eigen::CwiseBinaryOp::CwiseBinaryOp

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 110 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::CwiseBinaryOp::CwiseBinaryOp(const Lhs & aLhs,const Rhs & aRhs,const BinaryOp & func=BinaryOp ())
```

AST с фрагментами · строки 110–117

```
111 Инициализирует — : m_lhs(aLhs), m_rhs(aRhs), m_functor(func)
113 Фрагмент с неоднозначным синтаксисом — EIGEN_CHECK_BINARY_COMPATIBILIY(BinaryOp,typename Lhs::Scalar,typename Rhs::Scalar); // require the sizes to match EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(Lhs, Rhs)
116 Вызывает eigen_assert(aLhs.rows() == aRhs.rows() && aLhs.cols() == aRhs.cols())
```

<a id="sym-1789782"></a>

## Eigen::CwiseBinaryOp::rows

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 120 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseBinaryOp::rows() const
```

Границы Ctags · строки 120–123

```
122 Возвращает internal::traits<typename internal::remove_all<LhsNested>::type>::RowsAtCompileTime==Dynamic ? m_rhs.rows() : m_lhs.rows()
```

<a id="sym-1789783"></a>

## Eigen::CwiseBinaryOp::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 125 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseBinaryOp::cols() const
```

Границы Ctags · строки 125–128

```
127 Возвращает internal::traits<typename internal::remove_all<LhsNested>::type>::ColsAtCompileTime==Dynamic ? m_rhs.cols() : m_lhs.cols()
```

<a id="sym-1789784"></a>

## Eigen::CwiseBinaryOp::lhs

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 132 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const _LhsNested & Eigen::CwiseBinaryOp::lhs() const
```

Границы Ctags · строки 132–132

```
132 Возвращает m_lhs
```

<a id="sym-1789785"></a>

## Eigen::CwiseBinaryOp::rhs

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 135 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const _RhsNested & Eigen::CwiseBinaryOp::rhs() const
```

Границы Ctags · строки 135–135

```
135 Возвращает m_rhs
```

<a id="sym-1789786"></a>

## Eigen::CwiseBinaryOp::functor

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 138 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const BinaryOp & Eigen::CwiseBinaryOp::functor() const
```

Границы Ctags · строки 138–138

```
138 Возвращает m_functor
```

<a id="sym-1789787"></a>

## Eigen::MatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator -=(const MatrixBase<OtherDerived> & other)
```

AST · строки 162–166

```
164 Вызывает call_assignment(derived(), other.derived(), internal::sub_assign_op<Scalar,typename OtherDerived::Scalar>())
165 Возвращает derived()
```

<a id="sym-1789788"></a>

## Eigen::MatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseBinaryOp.h, строка 175 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator +=(const MatrixBase<OtherDerived> & other)
```

AST · строки 175–179

```
177 Вызывает call_assignment(derived(), other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
178 Возвращает derived()
```

<a id="sym-1789789"></a>

## Eigen::CwiseNullaryOp::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 65 · function

```
Eigen::CwiseNullaryOp::EIGEN_DENSE_PUBLIC_INTERFACE(CwiseNullaryOp)
```

Границы Ctags · строки 65–75

```
71 Вызывает eigen_assert(rows >= 0 && (RowsAtCompileTime == Dynamic || RowsAtCompileTime == rows) && cols >= 0 && (ColsAtCompileTime == Dynamic || ColsAtCompileTime == cols))
```

<a id="sym-1789790"></a>

## Eigen::CwiseNullaryOp::rows

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseNullaryOp::rows() const
```

Возвращает результат m_rows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает m_rows.value()
```

<a id="sym-1789791"></a>

## Eigen::CwiseNullaryOp::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseNullaryOp::cols() const
```

Возвращает результат m_cols.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает m_cols.value()
```

<a id="sym-1789792"></a>

## Eigen::CwiseNullaryOp::functor

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 84 · function

```
EIGEN_DEVICE_FUNC const NullaryOp & Eigen::CwiseNullaryOp::functor() const
```

Границы Ctags · строки 84–84

```
84 Возвращает m_functor
```

<a id="sym-1789793"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CwiseNullaryOp<CustomNullaryOp,typename DenseBase<Derived>::PlainObject> Eigen::DenseBase::NullaryExpr(Index rows,Index cols,const CustomNullaryOp & func)
```

AST · строки 114–117

```
116 Возвращает CwiseNullaryOp<CustomNullaryOp, PlainObject>(rows, cols, func)
```

<a id="sym-1789794"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CwiseNullaryOp<CustomNullaryOp,typename DenseBase<Derived>::PlainObject> Eigen::DenseBase::NullaryExpr(Index size,const CustomNullaryOp & func)
```

AST с фрагментами · строки 145–150

```
147 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
148 Если (RowsAtCompileTime == 1)
148   Возвращает CwiseNullaryOp<CustomNullaryOp, PlainObject>(1, size, func)
149 Иначе
149   Возвращает CwiseNullaryOp<CustomNullaryOp, PlainObject>(size, 1, func)
```

<a id="sym-1789795"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CwiseNullaryOp<CustomNullaryOp,typename DenseBase<Derived>::PlainObject> Eigen::DenseBase::NullaryExpr(const CustomNullaryOp & func)
```

AST · строки 169–172

```
171 Возвращает CwiseNullaryOp<CustomNullaryOp, PlainObject>(RowsAtCompileTime, ColsAtCompileTime, func)
```

<a id="sym-1789796"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 189 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Constant(Index rows,Index cols,const Scalar & value)
```

AST · строки 189–192

```
191 Возвращает DenseBase<Derived>::NullaryExpr(rows, cols, internal::scalar_constant_op<Scalar>(value))
```

<a id="sym-1789797"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Constant(Index size,const Scalar & value)
```

AST · строки 211–214

```
213 Возвращает DenseBase<Derived>::NullaryExpr(size, internal::scalar_constant_op<Scalar>(value))
```

<a id="sym-1789798"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Constant(const Scalar & value)
```

AST с фрагментами · строки 227–231

```
229 Вызывает EIGEN_STATIC_ASSERT_FIXED_SIZE(Derived)
230 Возвращает DenseBase<Derived>::NullaryExpr(RowsAtCompileTime, ColsAtCompileTime, internal::scalar_constant_op<Scalar>(value))
```

<a id="sym-1789799"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 244 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Sequential_t,Index size,const Scalar & low,const Scalar & high)
```

AST с фрагментами · строки 244–248

```
246 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
247 Возвращает DenseBase<Derived>::NullaryExpr(size, internal::linspaced_op<Scalar>(low,high,size))
```

<a id="sym-1789800"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 256 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Sequential_t,const Scalar & low,const Scalar & high)
```

AST с фрагментами · строки 256–261

```
258 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
259 Вызывает EIGEN_STATIC_ASSERT_FIXED_SIZE(Derived)
260 Возвращает DenseBase<Derived>::NullaryExpr(Derived::SizeAtCompileTime, internal::linspaced_op<Scalar>(low,high,Derived::SizeAtCompileTime))
```

<a id="sym-1789801"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 288 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Index size,const Scalar & low,const Scalar & high)
```

AST с фрагментами · строки 288–292

```
290 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
291 Возвращает DenseBase<Derived>::NullaryExpr(size, internal::linspaced_op<Scalar>(low,high,size))
```

<a id="sym-1789802"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 300 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(const Scalar & low,const Scalar & high)
```

AST с фрагментами · строки 300–305

```
302 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
303 Вызывает EIGEN_STATIC_ASSERT_FIXED_SIZE(Derived)
304 Возвращает DenseBase<Derived>::NullaryExpr(Derived::SizeAtCompileTime, internal::linspaced_op<Scalar>(low,high,Derived::SizeAtCompileTime))
```

<a id="sym-1789803"></a>

## Eigen::DenseBase::isApproxToConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 309 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isApproxToConstant(const Scalar & val,const RealScalar & prec) const
```

AST · строки 309–318

```
312 Объявляет — typename internal::nested_eval<Derived,1>::type self(derived());
313 Цикл — for(Index j = 0; j < cols(); ++j)
314   Цикл — for(Index i = 0; i < rows(); ++i)
315     Если (!internal::isApprox(self.coeff(i, j), val, prec))
316       Возвращает false
317 Возвращает true
```

<a id="sym-1789804"></a>

## Eigen::DenseBase::isConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 324 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isConstant(const Scalar & val,const RealScalar & prec) const
```

Возвращает результат isApproxToConstant с аргументами val, prec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–328

```
327 Возвращает isApproxToConstant(val, prec)
```

<a id="sym-1789805"></a>

## Eigen::DenseBase::fill

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 335 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DenseBase::fill(const Scalar & val)
```

Передаёт управление setConstant с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает setConstant(val)
```

<a id="sym-1789806"></a>

## Eigen::DenseBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 345 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::setConstant(const Scalar & val)
```

Границы Ctags · строки 345–348

```
347 Возвращает derived() = Constant(rows(), cols(), val)
```

<a id="sym-1789807"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 361 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setConstant(Index size,const Scalar & val)
```

AST · строки 361–365

```
363 Вызывает resize(size)
364 Возвращает setConstant(val)
```

<a id="sym-1789808"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 380 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setConstant(Index rows,Index cols,const Scalar & val)
```

AST · строки 380–384

```
382 Вызывает resize(rows, cols)
383 Возвращает setConstant(val)
```

<a id="sym-1789809"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 394 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setConstant(NoChange_t,Index cols,const Scalar & val)
```

AST · строки 394–397

```
396 Возвращает setConstant(rows(), cols, val)
```

<a id="sym-1789810"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 407 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setConstant(Index rows,NoChange_t,const Scalar & val)
```

AST · строки 407–410

```
409 Возвращает setConstant(rows, cols(), val)
```

<a id="sym-1789811"></a>

## Eigen::DenseBase::setLinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 430 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::setLinSpaced(Index newSize,const Scalar & low,const Scalar & high)
```

Границы Ctags с фрагментами · строки 430–434

```
432 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
433 Возвращает derived() = Derived::NullaryExpr(newSize, internal::linspaced_op<Scalar>(low,high,newSize))
```

<a id="sym-1789812"></a>

## Eigen::DenseBase::setLinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 450 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::setLinSpaced(const Scalar & low,const Scalar & high)
```

Границы Ctags с фрагментами · строки 450–454

```
452 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
453 Возвращает setLinSpaced(size(), low, high)
```

<a id="sym-1789813"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 474 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Zero(Index rows,Index cols)
```

AST · строки 474–477

```
476 Возвращает Constant(rows, cols, Scalar(0))
```

<a id="sym-1789814"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 497 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Zero(Index size)
```

AST · строки 497–500

```
499 Возвращает Constant(size, Scalar(0))
```

<a id="sym-1789815"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 514 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Zero()
```

AST · строки 514–517

```
516 Возвращает Constant(Scalar(0))
```

<a id="sym-1789816"></a>

## Eigen::DenseBase::isZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 528 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isZero(const RealScalar & prec) const
```

AST · строки 528–536

```
530 Объявляет — typename internal::nested_eval<Derived,1>::type self(derived());
531 Цикл — for(Index j = 0; j < cols(); ++j)
532   Цикл — for(Index i = 0; i < rows(); ++i)
533     Если (!internal::isMuchSmallerThan(self.coeff(i, j), static_cast<Scalar>(1), prec))
534       Возвращает false
535 Возвращает true
```

<a id="sym-1789817"></a>

## Eigen::DenseBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 546 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::setZero()
```

Границы Ctags · строки 546–549

```
548 Возвращает setConstant(Scalar(0))
```

<a id="sym-1789818"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 562 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setZero(Index newSize)
```

AST · строки 562–566

```
564 Вызывает resize(newSize)
565 Возвращает setConstant(Scalar(0))
```

<a id="sym-1789819"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 580 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setZero(Index rows,Index cols)
```

AST · строки 580–584

```
582 Вызывает resize(rows, cols)
583 Возвращает setConstant(Scalar(0))
```

<a id="sym-1789820"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 594 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setZero(NoChange_t,Index cols)
```

AST · строки 594–597

```
596 Возвращает setZero(rows(), cols)
```

<a id="sym-1789821"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 607 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setZero(Index rows,NoChange_t)
```

AST · строки 607–610

```
609 Возвращает setZero(rows, cols())
```

<a id="sym-1789822"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 630 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Ones(Index rows,Index cols)
```

AST · строки 630–633

```
632 Возвращает Constant(rows, cols, Scalar(1))
```

<a id="sym-1789823"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 653 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Ones(Index newSize)
```

AST · строки 653–656

```
655 Возвращает Constant(newSize, Scalar(1))
```

<a id="sym-1789824"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 670 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename DenseBase<Derived>::ConstantReturnType Eigen::DenseBase::Ones()
```

AST · строки 670–673

```
672 Возвращает Constant(Scalar(1))
```

<a id="sym-1789825"></a>

## Eigen::DenseBase::isOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 684 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isOnes(const RealScalar & prec) const
```

AST · строки 684–688

```
687 Возвращает isApproxToConstant(Scalar(1), prec)
```

<a id="sym-1789826"></a>

## Eigen::DenseBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 698 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::setOnes()
```

Границы Ctags · строки 698–701

```
700 Возвращает setConstant(Scalar(1))
```

<a id="sym-1789827"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 714 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setOnes(Index newSize)
```

AST · строки 714–718

```
716 Вызывает resize(newSize)
717 Возвращает setConstant(Scalar(1))
```

<a id="sym-1789828"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 732 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setOnes(Index rows,Index cols)
```

AST · строки 732–736

```
734 Вызывает resize(rows, cols)
735 Возвращает setConstant(Scalar(1))
```

<a id="sym-1789829"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 746 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setOnes(Index rows,NoChange_t)
```

AST · строки 746–749

```
748 Возвращает setOnes(rows, cols())
```

<a id="sym-1789830"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 759 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setOnes(NoChange_t,Index cols)
```

AST · строки 759–762

```
761 Возвращает setOnes(rows(), cols)
```

<a id="sym-1789831"></a>

## Eigen::MatrixBase::Identity

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 782 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::IdentityReturnType Eigen::MatrixBase::Identity(Index rows,Index cols)
```

AST · строки 782–785

```
784 Возвращает DenseBase<Derived>::NullaryExpr(rows, cols, internal::scalar_identity_op<Scalar>())
```

<a id="sym-1789832"></a>

## Eigen::MatrixBase::Identity

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 799 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::IdentityReturnType Eigen::MatrixBase::Identity()
```

AST с фрагментами · строки 799–803

```
801 Вызывает EIGEN_STATIC_ASSERT_FIXED_SIZE(Derived)
802 Возвращает MatrixBase<Derived>::NullaryExpr(RowsAtCompileTime, ColsAtCompileTime, internal::scalar_identity_op<Scalar>())
```

<a id="sym-1789833"></a>

## Eigen::MatrixBase::isIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 815 · function

```
bool Eigen::MatrixBase::isIdentity(const RealScalar & prec) const
```

AST · строки 815–836

```
818 Объявляет — typename internal::nested_eval<Derived,1>::type self(derived());
819 Цикл — for(Index j = 0; j < cols(); ++j)
821   Цикл — for(Index i = 0; i < rows(); ++i)
823     Если (i == j)
825       Если (!internal::isApprox(self.coeff(i, j), static_cast<Scalar>(1), prec))
826         Возвращает false
828     Иначе
830       Если (!internal::isMuchSmallerThan(self.coeff(i, j), static_cast<RealScalar>(1), prec))
831         Возвращает false
835 Возвращает true
```

<a id="sym-1789834"></a>

## Eigen::internal::setIdentity_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 844 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::internal::setIdentity_impl::run(Derived & m)
```

Границы Ctags · строки 844–847

```
846 Возвращает m = Derived::Identity(m.rows(), m.cols())
```

<a id="sym-1789835"></a>

## Eigen::internal::setIdentity_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 854 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::internal::setIdentity_impl::run(Derived & m)
```

Границы Ctags с фрагментами · строки 854–860

```
856 Вызывает m.setZero()
857 Объявляет — const Index size = numext::mini(m.rows(), m.cols());
858 Цикл — for(Index i = 0; i < size; ++i)
858   Записывает в m.coeffRef(i,i) значение typename Derived::Scalar(1)
859 Возвращает m
```

<a id="sym-1789836"></a>

## Eigen::MatrixBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 873 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::setIdentity()
```

Границы Ctags · строки 873–876

```
875 Возвращает internal::setIdentity_impl<Derived>::run(derived())
```

<a id="sym-1789837"></a>

## Eigen::MatrixBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 889 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::setIdentity(Index rows,Index cols)
```

Границы Ctags · строки 889–893

```
891 Вызывает derived().resize(rows, cols)
892 Возвращает setIdentity()
```

<a id="sym-1789838"></a>

## Eigen::MatrixBase::Unit

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 902 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::Unit(Index newSize,Index i)
```

AST с фрагментами · строки 902–906

```
904 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
905 Возвращает BasisReturnType(SquareMatrixType::Identity(newSize,newSize), i)
```

<a id="sym-1789839"></a>

## Eigen::MatrixBase::Unit

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 917 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::Unit(Index i)
```

AST с фрагментами · строки 917–921

```
919 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
920 Возвращает BasisReturnType(SquareMatrixType::Identity(),i)
```

<a id="sym-1789840"></a>

## Eigen::MatrixBase::UnitX

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 930 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::UnitX()
```

Возвращает результат Derived::Unit с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–931

```
931 Возвращает Derived::Unit(0)
```

<a id="sym-1789841"></a>

## Eigen::MatrixBase::UnitY

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 940 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::UnitY()
```

Возвращает результат Derived::Unit с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–941

```
941 Возвращает Derived::Unit(1)
```

<a id="sym-1789842"></a>

## Eigen::MatrixBase::UnitZ

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 950 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::UnitZ()
```

Возвращает результат Derived::Unit с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–951

```
951 Возвращает Derived::Unit(2)
```

<a id="sym-1789843"></a>

## Eigen::MatrixBase::UnitW

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 960 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::BasisReturnType Eigen::MatrixBase::UnitW()
```

Возвращает результат Derived::Unit с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–961

```
961 Возвращает Derived::Unit(3)
```

<a id="sym-1789844"></a>

## Eigen::MatrixBase::setUnit

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 972 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::setUnit(Index i)
```

Границы Ctags · строки 972–979

```
974 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
975 Вызывает eigen_assert(i<size())
976 Вызывает derived().setZero()
977 Записывает в derived().coeffRef(i) значение Scalar(1)
978 Возвращает derived()
```

<a id="sym-1789845"></a>

## Eigen::MatrixBase::setUnit

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseNullaryOp.h, строка 991 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::setUnit(Index newSize,Index i)
```

Границы Ctags · строки 991–997

```
993 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
994 Вызывает eigen_assert(i<newSize)
995 Вызывает derived().resize(newSize)
996 Возвращает setUnit(i)
```

<a id="sym-1789846"></a>

## Eigen::CwiseTernaryOp::CwiseTernaryOp

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::CwiseTernaryOp::CwiseTernaryOp(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const TernaryOp & func=TernaryOp ())
```

Границы Ctags с фрагментами · строки 107–127

```
112 Вызывает EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(Arg1, Arg2)
113 Вызывает EIGEN_STATIC_ASSERT_SAME_MATRIX_SIZE(Arg1, Arg3)
116 Вызывает EIGEN_STATIC_ASSERT((internal::is_same< typename internal::traits<Arg1Type>::StorageKind, typename internal::traits<Arg2Type>::StorageKind>::value), STORAGE_KIND_MUST_MATCH)
120 Вызывает EIGEN_STATIC_ASSERT((internal::is_same< typename internal::traits<Arg1Type>::StorageKind, typename internal::traits<Arg3Type>::StorageKind>::value), STORAGE_KIND_MUST_MATCH)
125 Вызывает eigen_assert(a1.rows() == a2.rows() && a1.cols() == a2.cols() && a1.rows() == a3.rows() && a1.cols() == a3.cols())
```

<a id="sym-1789847"></a>

## Eigen::CwiseTernaryOp::rows

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::CwiseTernaryOp::rows() const
```

AST · строки 130–145

```
133 Если (internal::traits<typename internal::remove_all<Arg1Nested>::type>:: RowsAtCompileTime == Dynamic && internal::traits<typename internal::remove_all<Arg2Nested>::type>:: RowsAtCompileTime == Dynamic)
137   Возвращает m_arg3.rows()
138 Иначе
138   Если (internal::traits<typename internal::remove_all<Arg1Nested>::type>:: RowsAtCompileTime == Dynamic && internal::traits<typename internal::remove_all<Arg3Nested>::type>:: RowsAtCompileTime == Dynamic)
142     Возвращает m_arg2.rows()
143   Иначе
144     Возвращает m_arg1.rows()
```

<a id="sym-1789848"></a>

## Eigen::CwiseTernaryOp::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 147 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::CwiseTernaryOp::cols() const
```

AST · строки 147–162

```
150 Если (internal::traits<typename internal::remove_all<Arg1Nested>::type>:: ColsAtCompileTime == Dynamic && internal::traits<typename internal::remove_all<Arg2Nested>::type>:: ColsAtCompileTime == Dynamic)
154   Возвращает m_arg3.cols()
155 Иначе
155   Если (internal::traits<typename internal::remove_all<Arg1Nested>::type>:: ColsAtCompileTime == Dynamic && internal::traits<typename internal::remove_all<Arg3Nested>::type>:: ColsAtCompileTime == Dynamic)
159     Возвращает m_arg2.cols()
160   Иначе
161     Возвращает m_arg1.cols()
```

<a id="sym-1789849"></a>

## Eigen::CwiseTernaryOp::arg1

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 166 · function

```
EIGEN_DEVICE_FUNC const _Arg1Nested & Eigen::CwiseTernaryOp::arg1() const
```

Границы Ctags · строки 166–166

```
166 Возвращает m_arg1
```

<a id="sym-1789850"></a>

## Eigen::CwiseTernaryOp::arg2

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 169 · function

```
EIGEN_DEVICE_FUNC const _Arg2Nested & Eigen::CwiseTernaryOp::arg2() const
```

Границы Ctags · строки 169–169

```
169 Возвращает m_arg2
```

<a id="sym-1789851"></a>

## Eigen::CwiseTernaryOp::arg3

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 172 · function

```
EIGEN_DEVICE_FUNC const _Arg3Nested & Eigen::CwiseTernaryOp::arg3() const
```

Границы Ctags · строки 172–172

```
172 Возвращает m_arg3
```

<a id="sym-1789852"></a>

## Eigen::CwiseTernaryOp::functor

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseTernaryOp.h, строка 175 · function

```
EIGEN_DEVICE_FUNC const TernaryOp & Eigen::CwiseTernaryOp::functor() const
```

Границы Ctags · строки 175–175

```
175 Возвращает m_functor
```

<a id="sym-1789853"></a>

## Eigen::CwiseUnaryOp::CwiseUnaryOp

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::CwiseUnaryOp::CwiseUnaryOp(const XprType & xpr,const UnaryOp & func=UnaryOp ())
```

AST · строки 65–66

```
66 Инициализирует — : m_xpr(xpr), m_functor(func)
66 Пустое тело функции.
```

<a id="sym-1789854"></a>

## Eigen::CwiseUnaryOp::rows

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseUnaryOp::rows() const
```

Возвращает результат m_xpr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–69

```
69 Возвращает m_xpr.rows()
```

<a id="sym-1789855"></a>

## Eigen::CwiseUnaryOp::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseUnaryOp::cols() const
```

Возвращает результат m_xpr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает m_xpr.cols()
```

<a id="sym-1789856"></a>

## Eigen::CwiseUnaryOp::functor

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const UnaryOp & Eigen::CwiseUnaryOp::functor() const
```

Границы Ctags · строки 75–75

```
75 Возвращает m_functor
```

<a id="sym-1789857"></a>

## Eigen::CwiseUnaryOp::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<XprTypeNested>::type & Eigen::CwiseUnaryOp::nestedExpression() const
```

AST · строки 80–80

```
80 Возвращает m_xpr
```

<a id="sym-1789858"></a>

## Eigen::CwiseUnaryOp::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryOp.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::remove_all<XprTypeNested>::type & Eigen::CwiseUnaryOp::nestedExpression()
```

AST · строки 85–85

```
85 Возвращает m_xpr
```

<a id="sym-1789859"></a>

## Eigen::CwiseUnaryView::CwiseUnaryView

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 67 · function

```
EIGEN_DEVICE_FUNC Eigen::CwiseUnaryView::CwiseUnaryView(MatrixType & mat,const ViewOp & func=ViewOp ())
```

AST · строки 67–68

```
68 Инициализирует — : m_matrix(mat), m_functor(func)
68 Пустое тело функции.
```

<a id="sym-1789860"></a>

## Eigen::CwiseUnaryView::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 70 · function

```
Eigen::CwiseUnaryView::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(CwiseUnaryView)
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–73

```
73 Возвращает m_matrix.rows()
```

<a id="sym-1789861"></a>

## Eigen::CwiseUnaryView::cols

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::CwiseUnaryView::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает m_matrix.cols()
```

<a id="sym-1789862"></a>

## Eigen::CwiseUnaryView::functor

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 78 · function

```
EIGEN_DEVICE_FUNC const ViewOp & Eigen::CwiseUnaryView::functor() const
```

Границы Ctags · строки 78–78

```
78 Возвращает m_functor
```

<a id="sym-1789863"></a>

## Eigen::CwiseUnaryView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 82 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<MatrixTypeNested>::type & Eigen::CwiseUnaryView::nestedExpression() const
```

AST · строки 82–82

```
82 Возвращает m_matrix
```

<a id="sym-1789864"></a>

## Eigen::CwiseUnaryView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 86 · function

```
EIGEN_DEVICE_FUNC typename internal::remove_reference<MatrixTypeNested>::type & Eigen::CwiseUnaryView::nestedExpression()
```

AST · строки 86–86

```
86 Возвращает m_matrix
```

<a id="sym-1789865"></a>

## Eigen::CwiseUnaryViewImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 112 · function

```
Derived Eigen::CwiseUnaryViewImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(CwiseUnaryViewImpl)
```

Границы Ctags · строки 112–114

```
114 Возвращает &(this->coeffRef(0))
```

<a id="sym-1789866"></a>

## Eigen::CwiseUnaryViewImpl::data

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 115 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::CwiseUnaryViewImpl::data() const
```

AST · строки 115–115

```
115 Возвращает &(this->coeff(0))
```

<a id="sym-1789867"></a>

## Eigen::CwiseUnaryViewImpl::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 117 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::CwiseUnaryViewImpl::innerStride() const
```

AST · строки 117–120

```
119 Возвращает derived().nestedExpression().innerStride() * sizeof(typename internal::traits<MatrixType>::Scalar) / sizeof(Scalar)
```

<a id="sym-1789868"></a>

## Eigen::CwiseUnaryViewImpl::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/CwiseUnaryView.h, строка 122 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::CwiseUnaryViewImpl::outerStride() const
```

AST · строки 122–125

```
124 Возвращает derived().nestedExpression().outerStride() * sizeof(typename internal::traits<MatrixType>::Scalar) / sizeof(Scalar)
```

<a id="sym-1789869"></a>

## Eigen::internal::check_DenseIndex_is_signed

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 20 · function

```
void Eigen::internal::check_DenseIndex_is_signed()
```

Текст тела в диапазоне Ctags · строки 20–22

```
21 Строка реализации — EIGEN_STATIC_ASSERT(NumTraits<DenseIndex>::IsSigned,THE_INDEX_TYPE_MUST_BE_A_SIGNED_TYPE)
```

<a id="sym-1789870"></a>

## Eigen::DenseBase::nonZeros

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 215 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseBase::nonZeros() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает size()
```

<a id="sym-1789871"></a>

## Eigen::DenseBase::outerSize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 223 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseBase::outerSize() const
```

AST · строки 223–227

```
225 Возвращает IsVectorAtCompileTime ? 1 : int(IsRowMajor) ? this->rows() : this->cols()
```

<a id="sym-1789872"></a>

## Eigen::DenseBase::innerSize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 235 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseBase::innerSize() const
```

AST · строки 235–239

```
237 Возвращает IsVectorAtCompileTime ? this->size() : int(IsRowMajor) ? this->cols() : this->rows()
```

<a id="sym-1789873"></a>

## Eigen::DenseBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 246 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::resize(Index newSize)
```

AST · строки 246–251

```
248 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(newSize)
249 Вызывает eigen_assert(newSize == this->size() && "DenseBase::resize() does not actually allow to resize.")
```

<a id="sym-1789874"></a>

## Eigen::DenseBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 257 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::resize(Index rows,Index cols)
```

AST · строки 257–263

```
259 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(rows)
260 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(cols)
261 Вызывает eigen_assert(rows == this->rows() && cols == this->cols() && "DenseBase::resize() does not actually allow to resize.")
```

<a id="sym-1789875"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 280 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator =(const DenseBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789446)

<a id="sym-1789876"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 286 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator =(const DenseBase & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789447)

<a id="sym-1789877"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 290 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator =(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790252)

<a id="sym-1789878"></a>

## Eigen::DenseBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 294 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator +=(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790253)

<a id="sym-1789879"></a>

## Eigen::DenseBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 298 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator -=(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790254)

<a id="sym-1789880"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 302 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator =(const ReturnByValue<OtherDerived> & func)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791214)

<a id="sym-1789881"></a>

## Eigen::DenseBase::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 309 · prototype

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::lazyAssign(const DenseBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789882"></a>

## Eigen::DenseBase::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 312 · prototype

```
EIGEN_DEVICE_FUNC CommaInitializer<Derived> Eigen::DenseBase::operator <<(const Scalar & s)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789606)

<a id="sym-1789883"></a>

## Eigen::DenseBase::flagged

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 317 · function

```
EIGEN_DEPRECATED const Derived & Eigen::DenseBase::flagged() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 317–318

```
318 Возвращает derived()
```

<a id="sym-1789884"></a>

## Eigen::DenseBase::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 322 · prototype

```
EIGEN_DEVICE_FUNC CommaInitializer<Derived> Eigen::DenseBase::operator <<(const DenseBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789607)

<a id="sym-1789885"></a>

## Eigen::DenseBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 326 · prototype

```
EIGEN_DEVICE_FUNC TransposeReturnType Eigen::DenseBase::transpose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789886"></a>

## Eigen::DenseBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 329 · prototype

```
EIGEN_DEVICE_FUNC ConstTransposeReturnType Eigen::DenseBase::transpose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789887"></a>

## Eigen::DenseBase::transposeInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 331 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::transposeInPlace()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791464)

<a id="sym-1789888"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 334 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Constant(Index rows,Index cols,const Scalar & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 476](symbols-1790.md#sym-1789813) · [строка 499](symbols-1790.md#sym-1789814) · [строка 516](symbols-1790.md#sym-1789815) · [строка 632](symbols-1790.md#sym-1789822)

<a id="sym-1789889"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 336 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Constant(Index size,const Scalar & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 476](symbols-1790.md#sym-1789813) · [строка 499](symbols-1790.md#sym-1789814) · [строка 516](symbols-1790.md#sym-1789815) · [строка 632](symbols-1790.md#sym-1789822)

<a id="sym-1789890"></a>

## Eigen::DenseBase::Constant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 338 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Constant(const Scalar & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 476](symbols-1790.md#sym-1789813) · [строка 499](symbols-1790.md#sym-1789814) · [строка 516](symbols-1790.md#sym-1789815) · [строка 632](symbols-1790.md#sym-1789822)

<a id="sym-1789891"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 341 · prototype

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC const RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Sequential_t,Index size,const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789892"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 343 · prototype

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC const RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Sequential_t,const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789893"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 346 · prototype

```
EIGEN_DEVICE_FUNC const RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(Index size,const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789894"></a>

## Eigen::DenseBase::LinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 348 · prototype

```
EIGEN_DEVICE_FUNC const RandomAccessLinSpacedReturnType Eigen::DenseBase::LinSpaced(const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789895"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 352 · prototype

```
EIGEN_DEVICE_FUNC const CwiseNullaryOp<CustomNullaryOp,PlainObject> Eigen::DenseBase::NullaryExpr(Index rows,Index cols,const CustomNullaryOp & func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1792.md#sym-1791126) · [строка 89](symbols-1792.md#sym-1791127) · [строка 115](symbols-1792.md#sym-1791128)

<a id="sym-1789896"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 355 · prototype

```
EIGEN_DEVICE_FUNC const CwiseNullaryOp<CustomNullaryOp,PlainObject> Eigen::DenseBase::NullaryExpr(Index size,const CustomNullaryOp & func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1792.md#sym-1791126) · [строка 89](symbols-1792.md#sym-1791127) · [строка 115](symbols-1792.md#sym-1791128)

<a id="sym-1789897"></a>

## Eigen::DenseBase::NullaryExpr

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 358 · prototype

```
EIGEN_DEVICE_FUNC const CwiseNullaryOp<CustomNullaryOp,PlainObject> Eigen::DenseBase::NullaryExpr(const CustomNullaryOp & func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1792.md#sym-1791126) · [строка 89](symbols-1792.md#sym-1791127) · [строка 115](symbols-1792.md#sym-1791128)

<a id="sym-1789898"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 360 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Zero(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789899"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 361 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Zero(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789900"></a>

## Eigen::DenseBase::Zero

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 362 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789901"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 363 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Ones(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789902"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 364 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Ones(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789903"></a>

## Eigen::DenseBase::Ones

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 365 · prototype

```
EIGEN_DEVICE_FUNC const ConstantReturnType Eigen::DenseBase::Ones()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789904"></a>

## Eigen::DenseBase::fill

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 367 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::fill(const Scalar & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789905"></a>

## Eigen::DenseBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 368 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setConstant(const Scalar & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 337](symbols-1790.md#sym-1789805) · [строка 548](symbols-1790.md#sym-1789817) · [строка 700](symbols-1790.md#sym-1789826)

<a id="sym-1789906"></a>

## Eigen::DenseBase::setLinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 369 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setLinSpaced(Index size,const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789907"></a>

## Eigen::DenseBase::setLinSpaced

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 370 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setLinSpaced(const Scalar & low,const Scalar & high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789908"></a>

## Eigen::DenseBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 371 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789909"></a>

## Eigen::DenseBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 372 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setOnes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789910"></a>

## Eigen::DenseBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 373 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setRandom()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791129)

<a id="sym-1789911"></a>

## Eigen::DenseBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 376 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isApprox(const DenseBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790280)

<a id="sym-1789912"></a>

## Eigen::DenseBase::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 379 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isMuchSmallerThan(const RealScalar & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789913"></a>

## Eigen::DenseBase::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 382 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isMuchSmallerThan(const DenseBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790282)

<a id="sym-1789914"></a>

## Eigen::DenseBase::isApproxToConstant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 385 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isApproxToConstant(const Scalar & value,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789803)

<a id="sym-1789915"></a>

## Eigen::DenseBase::isConstant

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 386 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isConstant(const Scalar & value,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789804)

<a id="sym-1789916"></a>

## Eigen::DenseBase::isZero

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 387 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isZero(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789816)

<a id="sym-1789917"></a>

## Eigen::DenseBase::isOnes

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 388 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isOnes(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789825)

<a id="sym-1789918"></a>

## Eigen::DenseBase::hasNaN

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 390 · prototype

```
bool Eigen::DenseBase::hasNaN() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789597)

<a id="sym-1789919"></a>

## Eigen::DenseBase::allFinite

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 391 · prototype

```
bool Eigen::DenseBase::allFinite() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789598)

<a id="sym-1789920"></a>

## Eigen::DenseBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 394 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator *=(const Scalar & other)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791271)

<a id="sym-1789921"></a>

## Eigen::DenseBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 396 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator /=(const Scalar & other)
```

[Разбор связанной реализации](symbols-1792.md#sym-1791274)

<a id="sym-1789922"></a>

## Eigen::DenseBase::eval

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 407 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EvalReturnType Eigen::DenseBase::eval() const
```

AST с фрагментами · строки 407–413

```
412 Возвращает typename internal::eval<Derived>::type(derived())
```

<a id="sym-1789923"></a>

## Eigen::DenseBase::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 420 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DenseBase::swap(const DenseBase<OtherDerived> & other)
```

AST · строки 420–425

```
422 Вызывает EIGEN_STATIC_ASSERT(!OtherDerived::IsPlainObjectBase,THIS_EXPRESSION_IS_NOT_A_LVALUE__IT_IS_READ_ONLY)
423 Вызывает eigen_assert(rows()==other.rows() && cols()==other.cols())
424 Вызывает call_assignment(derived(), other.const_cast_derived(), internal::swap_assign_op<Scalar>())
```

<a id="sym-1789924"></a>

## Eigen::DenseBase::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 432 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DenseBase::swap(PlainObjectBase<OtherDerived> & other)
```

AST · строки 432–436

```
434 Вызывает eigen_assert(rows()==other.rows() && cols()==other.cols())
435 Вызывает call_assignment(derived(), other.derived(), internal::swap_assign_op<Scalar>())
```

<a id="sym-1789925"></a>

## Eigen::DenseBase::nestByValue

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 438 · prototype

```
EIGEN_DEVICE_FUNC const NestByValue<Derived> Eigen::DenseBase::nestByValue() const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790826)

<a id="sym-1789926"></a>

## Eigen::DenseBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 439 · prototype

```
EIGEN_DEVICE_FUNC const ForceAlignedAccess<Derived> Eigen::DenseBase::forceAlignedAccess() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789927"></a>

## Eigen::DenseBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 440 · prototype

```
EIGEN_DEVICE_FUNC ForceAlignedAccess<Derived> Eigen::DenseBase::forceAlignedAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789928"></a>

## Eigen::DenseBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 442 · prototype

```
EIGEN_DEVICE_FUNC const typename internal::conditional<Enable,ForceAlignedAccess<Derived>,Derived &>::type Eigen::DenseBase::forceAlignedAccessIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789929"></a>

## Eigen::DenseBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 444 · prototype

```
EIGEN_DEVICE_FUNC typename internal::conditional<Enable,ForceAlignedAccess<Derived>,Derived &>::type Eigen::DenseBase::forceAlignedAccessIf()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789930"></a>

## Eigen::DenseBase::sum

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 446 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::DenseBase::sum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789931"></a>

## Eigen::DenseBase::mean

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 447 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::DenseBase::mean() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789932"></a>

## Eigen::DenseBase::trace

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 448 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::DenseBase::trace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789933"></a>

## Eigen::DenseBase::prod

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 450 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::DenseBase::prod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789934"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 453 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789936)

<a id="sym-1789935"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 455 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789937)

<a id="sym-1789936"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 462 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff() const
```

AST · строки 462–464

```
463 Возвращает minCoeff<PropagateFast>()
```

<a id="sym-1789937"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 465 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff() const
```

AST · строки 465–467

```
466 Возвращает maxCoeff<PropagateFast>()
```

<a id="sym-1789938"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 471 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * row,IndexType * col) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789942)

<a id="sym-1789939"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 474 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * row,IndexType * col) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789943)

<a id="sym-1789940"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 477 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * index) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1790.md#sym-1789944) · [вариант 2](symbols-1792.md#sym-1791685)

<a id="sym-1789941"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 480 · prototype

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * index) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1790.md#sym-1789945) · [вариант 2](symbols-1792.md#sym-1791687)

<a id="sym-1789942"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 485 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * row,IndexType * col) const
```

AST · строки 485–487

```
486 Возвращает minCoeff<PropagateFast>(row, col)
```

<a id="sym-1789943"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 490 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * row,IndexType * col) const
```

AST · строки 490–492

```
491 Возвращает maxCoeff<PropagateFast>(row, col)
```

<a id="sym-1789944"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 495 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * index) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_DENSEBASE_H
```

AST · строки 495–497

```
496 Возвращает minCoeff<PropagateFast>(index)
```

<a id="sym-1789945"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 500 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * index) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_DENSEBASE_H
```

AST · строки 500–502

```
501 Возвращает maxCoeff<PropagateFast>(index)
```

<a id="sym-1789946"></a>

## Eigen::DenseBase::redux

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 506 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::DenseBase::redux(const BinaryOp & func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789947"></a>

## Eigen::DenseBase::visit

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 510 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::visit(Visitor & func) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791675)

<a id="sym-1789948"></a>

## Eigen::DenseBase::format

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 519 · function

```
const WithFormat<Derived> Eigen::DenseBase::format(const IOFormat & fmt) const
```

AST · строки 519–522

```
521 Возвращает WithFormat<Derived>(derived(), fmt)
```

<a id="sym-1789949"></a>

## Eigen::DenseBase::value

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 526 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::DenseBase::value() const
```

AST с фрагментами · строки 526–531

```
528 Вызывает EIGEN_STATIC_ASSERT_SIZE_1x1(Derived)
529 Вызывает eigen_assert(this->rows() == 1 && this->cols() == 1)
530 Возвращает derived().coeff(0,0)
```

<a id="sym-1789950"></a>

## Eigen::DenseBase::all

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 533 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::all() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789594)

<a id="sym-1789951"></a>

## Eigen::DenseBase::any

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 534 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::any() const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789595)

<a id="sym-1789952"></a>

## Eigen::DenseBase::count

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 535 · prototype

```
EIGEN_DEVICE_FUNC Index Eigen::DenseBase::count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789953"></a>

## Eigen::DenseBase::rowwise

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 550 · function

```
EIGEN_DEVICE_FUNC ConstRowwiseReturnType Eigen::DenseBase::rowwise() const
```

AST · строки 550–552

```
551 Возвращает ConstRowwiseReturnType(derived())
```

<a id="sym-1789954"></a>

## Eigen::DenseBase::rowwise

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 553 · prototype

```
EIGEN_DEVICE_FUNC RowwiseReturnType Eigen::DenseBase::rowwise()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789955"></a>

## Eigen::DenseBase::colwise

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 562 · function

```
EIGEN_DEVICE_FUNC ConstColwiseReturnType Eigen::DenseBase::colwise() const
```

AST · строки 562–564

```
563 Возвращает ConstColwiseReturnType(derived())
```

<a id="sym-1789956"></a>

## Eigen::DenseBase::colwise

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 565 · prototype

```
EIGEN_DEVICE_FUNC ColwiseReturnType Eigen::DenseBase::colwise()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789957"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 568 · prototype

```
const RandomReturnType Eigen::DenseBase::Random(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789958"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 569 · prototype

```
const RandomReturnType Eigen::DenseBase::Random(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789959"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 570 · prototype

```
const RandomReturnType Eigen::DenseBase::Random()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789960"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 574 · prototype

```
EIGEN_DEVICE_FUNC const Select<Derived,ThenDerived,ElseDerived> Eigen::DenseBase::select(const DenseBase<ThenDerived> & thenMatrix,const DenseBase<ElseDerived> & elseMatrix) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791236)

<a id="sym-1789961"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 579 · prototype

```
EIGEN_DEVICE_FUNC const Select<Derived,ThenDerived,typename ThenDerived::ConstantReturnType> Eigen::DenseBase::select(const DenseBase<ThenDerived> & thenMatrix,const typename ThenDerived::Scalar & elseScalar) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791237)

<a id="sym-1789962"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 583 · prototype

```
EIGEN_DEVICE_FUNC const Select<Derived,typename ElseDerived::ConstantReturnType,ElseDerived> Eigen::DenseBase::select(const typename ElseDerived::Scalar & thenScalar,const DenseBase<ElseDerived> & elseMatrix) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791238)

<a id="sym-1789963"></a>

## Eigen::DenseBase::lpNorm

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 585 · prototype

```
RealScalar Eigen::DenseBase::lpNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1789964"></a>

## Eigen::DenseBase::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 589 · prototype

```
EIGEN_DEVICE_FUNC const Replicate<Derived,RowFactor,ColFactor> Eigen::DenseBase::replicate() const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791174)

<a id="sym-1789965"></a>

## Eigen::DenseBase::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 600 · function

```
EIGEN_DEVICE_FUNC const Replicate<Derived,Dynamic,Dynamic> Eigen::DenseBase::replicate(Index rowFactor,Index colFactor) const
```

AST · строки 600–603

```
602 Возвращает Replicate<Derived, Dynamic, Dynamic>(derived(), rowFactor, colFactor)
```

<a id="sym-1789966"></a>

## Eigen::DenseBase::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 607 · prototype

```
EIGEN_DEVICE_FUNC ReverseReturnType Eigen::DenseBase::reverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789967"></a>

## Eigen::DenseBase::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 610 · function

```
EIGEN_DEVICE_FUNC ConstReverseReturnType Eigen::DenseBase::reverse() const
```

AST · строки 610–613

```
612 Возвращает ConstReverseReturnType(derived())
```

<a id="sym-1789968"></a>

## Eigen::DenseBase::reverseInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 614 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::reverseInPlace()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791224)

<a id="sym-1789969"></a>

## Eigen::DenseBase::begin

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 647 · prototype

```
iterator Eigen::DenseBase::begin()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791426)

<a id="sym-1789970"></a>

## Eigen::DenseBase::begin

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 648 · prototype

```
const_iterator Eigen::DenseBase::begin() const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791427)

<a id="sym-1789971"></a>

## Eigen::DenseBase::cbegin

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 649 · prototype

```
const_iterator Eigen::DenseBase::cbegin() const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791428)

<a id="sym-1789972"></a>

## Eigen::DenseBase::end

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 650 · prototype

```
iterator Eigen::DenseBase::end()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791429)

<a id="sym-1789973"></a>

## Eigen::DenseBase::end

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 651 · prototype

```
const_iterator Eigen::DenseBase::end() const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791430)

<a id="sym-1789974"></a>

## Eigen::DenseBase::cend

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 652 · prototype

```
const_iterator Eigen::DenseBase::cend() const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791431)

<a id="sym-1789975"></a>

## Eigen::DenseBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 673 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::evalTo(Dest &) const
```

AST · строки 673–676

```
675 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Dest,void>::value),THE_EVAL_EVALTO_FUNCTION_SHOULD_NEVER_BE_CALLED_FOR_DENSE_OBJECTS)
```

<a id="sym-1789976"></a>

## Eigen::DenseBase::EIGEN_DEFAULT_COPY_CONSTRUCTOR

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 679 · function

```
Eigen::DenseBase::EIGEN_DEFAULT_COPY_CONSTRUCTOR(DenseBase)
```

Границы Ctags с фрагментами · строки 679–691

```
686 Ветка препроцессора — #ifdef EIGEN_INTERNAL_DEBUGGING
687   Вызывает EIGEN_STATIC_ASSERT((EIGEN_IMPLIES(MaxRowsAtCompileTime==1 && MaxColsAtCompileTime!=1, int(IsRowMajor)) && EIGEN_IMPLIES(MaxColsAtCompileTime==1 && MaxRowsAtCompileTime!=1, int(!IsRowMajor))), INVALID_STORAGE_ORDER_FOR_THIS_VECTOR_EXPRESSION)
```

<a id="sym-1789977"></a>

## Eigen::DenseBase::DenseBase

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 694 · prototype

```
EIGEN_DEVICE_FUNC Eigen::DenseBase::DenseBase(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789978"></a>

## Eigen::DenseBase::DenseBase

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 695 · prototype

```
EIGEN_DEVICE_FUNC Eigen::DenseBase::DenseBase(int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789979"></a>

## Eigen::DenseBase::DenseBase

Source/ThirdParty/Eigen/Eigen/src/Core/DenseBase.h, строка 696 · prototype

```
EIGEN_DEVICE_FUNC Eigen::DenseBase::DenseBase(const DenseBase<OtherDerived> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1789980"></a>

## Eigen::DenseCoeffsBase::rowIndexByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::DenseCoeffsBase::rowIndexByOuterInner(Index outer,Index inner) const
```

AST · строки 65–71

```
67 Возвращает int(Derived::RowsAtCompileTime) == 1 ? 0 : int(Derived::ColsAtCompileTime) == 1 ? inner : int(Derived::Flags)&RowMajorBit ? outer : inner
```

<a id="sym-1789981"></a>

## Eigen::DenseCoeffsBase::colIndexByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 74 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::DenseCoeffsBase::colIndexByOuterInner(Index outer,Index inner) const
```

AST · строки 74–80

```
76 Возвращает int(Derived::ColsAtCompileTime) == 1 ? 0 : int(Derived::RowsAtCompileTime) == 1 ? inner : int(Derived::Flags)&RowMajorBit ? inner : outer
```

<a id="sym-1789982"></a>

## Eigen::DenseCoeffsBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::coeff(Index row,Index col) const
```

AST · строки 97–102

```
99 Вызывает eigen_internal_assert(row >= 0 && row < rows() && col >= 0 && col < cols())
101 Возвращает internal::evaluator<Derived>(derived()).coeff(row,col)
```

<a id="sym-1789983"></a>

## Eigen::DenseCoeffsBase::coeffByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 105 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::coeffByOuterInner(Index outer,Index inner) const
```

AST · строки 105–109

```
107 Возвращает coeff(rowIndexByOuterInner(outer, inner), colIndexByOuterInner(outer, inner))
```

<a id="sym-1789984"></a>

## Eigen::DenseCoeffsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::operator ()(Index row,Index col) const
```

AST · строки 116–121

```
118 Вызывает eigen_assert(row >= 0 && row < rows() && col >= 0 && col < cols())
120 Возвращает coeff(row, col)
```

<a id="sym-1789985"></a>

## Eigen::DenseCoeffsBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::coeff(Index index) const
```

AST с фрагментами · строки 140–146

```
142 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(internal::evaluator<Derived>::Flags & LinearAccessBit, THIS_COEFFICIENT_ACCESSOR_TAKING_ONE_ACCESS_IS_ONLY_FOR_EXPRESSIONS_ALLOWING_LINEAR_ACCESS)
144 Вызывает eigen_internal_assert(index >= 0 && index < size())
145 Возвращает internal::evaluator<Derived>(derived()).coeff(index)
```

<a id="sym-1789986"></a>

## Eigen::DenseCoeffsBase::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 159 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::operator [](Index index) const
```

AST с фрагментами · строки 159–165

```
161 Вызывает EIGEN_STATIC_ASSERT(Derived::IsVectorAtCompileTime, THE_BRACKET_OPERATOR_IS_ONLY_FOR_VECTORS__USE_THE_PARENTHESIS_OPERATOR_INSTEAD)
163 Вызывает eigen_assert(index >= 0 && index < size())
164 Возвращает coeff(index)
```

<a id="sym-1789987"></a>

## Eigen::DenseCoeffsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 179 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::operator ()(Index index) const
```

AST · строки 179–183

```
181 Вызывает eigen_assert(index >= 0 && index < size())
182 Возвращает coeff(index)
```

<a id="sym-1789988"></a>

## Eigen::DenseCoeffsBase::x

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 189 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::x() const
```

AST · строки 189–189

```
189 Возвращает (*this)[0]
```

<a id="sym-1789989"></a>

## Eigen::DenseCoeffsBase::y

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::y() const
```

AST · строки 195–199

```
197 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=2, OUT_OF_RANGE_ACCESS)
198 Возвращает (*this)[1]
```

<a id="sym-1789990"></a>

## Eigen::DenseCoeffsBase::z

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 205 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::z() const
```

AST · строки 205–209

```
207 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=3, OUT_OF_RANGE_ACCESS)
208 Возвращает (*this)[2]
```

<a id="sym-1789991"></a>

## Eigen::DenseCoeffsBase::w

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 215 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::DenseCoeffsBase::w() const
```

AST · строки 215–219

```
217 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=4, OUT_OF_RANGE_ACCESS)
218 Возвращает (*this)[3]
```

<a id="sym-1789992"></a>

## Eigen::DenseCoeffsBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 232 · function

```
EIGEN_STRONG_INLINE PacketReturnType Eigen::DenseCoeffsBase::packet(Index row,Index col) const
```

AST · строки 232–237

```
234 Операция — typedef typename internal::packet_traits<Scalar>::type DefaultPacketType;
235 Вызывает eigen_internal_assert(row >= 0 && row < rows() && col >= 0 && col < cols())
236 Возвращает internal::evaluator<Derived>(derived()).template packet<LoadMode,DefaultPacketType>(row,col)
```

<a id="sym-1789993"></a>

## Eigen::DenseCoeffsBase::packetByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 242 · function

```
EIGEN_STRONG_INLINE PacketReturnType Eigen::DenseCoeffsBase::packetByOuterInner(Index outer,Index inner) const
```

AST · строки 242–246

```
244 Возвращает packet<LoadMode>(rowIndexByOuterInner(outer, inner), colIndexByOuterInner(outer, inner))
```

<a id="sym-1789994"></a>

## Eigen::DenseCoeffsBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 259 · function

```
EIGEN_STRONG_INLINE PacketReturnType Eigen::DenseCoeffsBase::packet(Index index) const
```

AST с фрагментами · строки 259–266

```
261 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(internal::evaluator<Derived>::Flags & LinearAccessBit, THIS_COEFFICIENT_ACCESSOR_TAKING_ONE_ACCESS_IS_ONLY_FOR_EXPRESSIONS_ALLOWING_LINEAR_ACCESS)
263 Операция — typedef typename internal::packet_traits<Scalar>::type DefaultPacketType;
264 Вызывает eigen_internal_assert(index >= 0 && index < size())
265 Возвращает internal::evaluator<Derived>(derived()).template packet<LoadMode,DefaultPacketType>(index)
```

<a id="sym-1789995"></a>

## Eigen::DenseCoeffsBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 274 · prototype

```
void Eigen::DenseCoeffsBase::coeffRef()
```

Комментарий исходника

```
explanation: DenseBase is doing "using ..." on the methods from DenseCoeffsBase.
But some methods are only available in the DirectAccess case.
So we add dummy methods here with these names, so that "using... " doesn't fail.
It's not private so that the child class DenseBase can access them, and it's not public
either since it's an implementation detail, so has to be protected.
```

<a id="sym-1789996"></a>

## Eigen::DenseCoeffsBase::coeffRefByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 275 · prototype

```
void Eigen::DenseCoeffsBase::coeffRefByOuterInner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789997"></a>

## Eigen::DenseCoeffsBase::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 276 · prototype

```
void Eigen::DenseCoeffsBase::writePacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789998"></a>

## Eigen::DenseCoeffsBase::writePacketByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 277 · prototype

```
void Eigen::DenseCoeffsBase::writePacketByOuterInner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1789999"></a>

## Eigen::DenseCoeffsBase::copyCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 278 · prototype

```
void Eigen::DenseCoeffsBase::copyCoeff()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790000"></a>

## Eigen::DenseCoeffsBase::copyCoeffByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 279 · prototype

```
void Eigen::DenseCoeffsBase::copyCoeffByOuterInner()
```

Реализация для этой записи пока не установлена.

