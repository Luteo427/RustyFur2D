# Записи 558001–559000

[По модулям](README.md) · [Предыдущий том](symbols-0558.md) · [Следующий том](symbols-0560.md)

<a id="sym-558001"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 41 · prototype

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557730)

<a id="sym-558002"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 42 · prototype

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0558.md#sym-557731)

<a id="sym-558003"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 43 · prototype

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0558.md#sym-557732)

<a id="sym-558004"></a>

## FOnlineSessionTencentRail::RegisterPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 44 · prototype

```
bool FOnlineSessionTencentRail::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0558.md#sym-557710)

<a id="sym-558005"></a>

## FOnlineSessionTencentRail::RegisterPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 45 · prototype

```
bool FOnlineSessionTencentRail::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0558.md#sym-557711)

<a id="sym-558006"></a>

## FOnlineSessionTencentRail::UnregisterPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 46 · prototype

```
bool FOnlineSessionTencentRail::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557714)

<a id="sym-558007"></a>

## FOnlineSessionTencentRail::UnregisterPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 47 · prototype

```
bool FOnlineSessionTencentRail::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0558.md#sym-557715)

<a id="sym-558008"></a>

## FOnlineSessionTencentRail::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 48 · prototype

```
void FOnlineSessionTencentRail::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557717)

<a id="sym-558009"></a>

## FOnlineSessionTencentRail::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 49 · prototype

```
void FOnlineSessionTencentRail::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557718)

<a id="sym-558010"></a>

## FOnlineSessionTencentRail::DumpSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 50 · prototype

```
void FOnlineSessionTencentRail::DumpSessionState()
```

[Разбор связанной реализации](symbols-0558.md#sym-557719)

<a id="sym-558011"></a>

## FOnlineSessionTencentRail::Init

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 54 · prototype

```
bool FOnlineSessionTencentRail::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557681)

Комментарий исходника

```
~ Begin FOnlineSessionTencent Interface
```

<a id="sym-558012"></a>

## FOnlineSessionTencentRail::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 55 · prototype

```
void FOnlineSessionTencentRail::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0558.md#sym-557683)

<a id="sym-558013"></a>

## FOnlineSessionTencentRail::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 56 · prototype

```
void FOnlineSessionTencentRail::Shutdown()
```

[Разбор связанной реализации](symbols-0558.md#sym-557682)

<a id="sym-558014"></a>

## FOnlineSessionTencentRail::~FOnlineSessionTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 62 · prototype

```
FOnlineSessionTencentRail::~FOnlineSessionTencentRail()
```

[Разбор связанной реализации](symbols-0558.md#sym-557680)

<a id="sym-558015"></a>

## FOnlineSessionTencentRail::FPendingInviteData::FPendingInviteData

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 74 · function

```
FOnlineSessionTencentRail::FPendingInviteData::FPendingInviteData()
```

AST · строки 74–77

```
74 Инициализирует — : bValidInvite(false)
76 Пустое тело функции.
```

<a id="sym-558016"></a>

## FOnlineSessionTencentRail::GetCurrentPresenceKeys

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 84 · function

```
const TArray<FString> & FOnlineSessionTencentRail::GetCurrentPresenceKeys() const
```

Границы Ctags · строки 84–84

```
84 Возвращает CurrentSessionPresenceKeys
```

<a id="sym-558017"></a>

## FOnlineSessionTencentRail::ParseSearchResult

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 93 · prototype

```
void FOnlineSessionTencentRail::ParseSearchResult(TSharedPtr<FOnlineSessionSearch> InSearch,const FGetUserInviteTaskResult & InResult)
```

[Разбор связанной реализации](symbols-0558.md#sym-557723)

Комментарий исходника

```
Parse a single search result out of a Rail invite (metadata/invite command line)
and add the result to current search results

@param InSearch search session to add result to
@param InResult search result as metadata key/value pairs
```

<a id="sym-558018"></a>

## FOnlineSessionTencentRail::QueryAcceptedUserInvitation

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 101 · prototype

```
void FOnlineSessionTencentRail::QueryAcceptedUserInvitation(FUniqueNetIdRailRef InLocalUser,FUniqueNetIdRailRef InRemoteUser)
```

[Разбор связанной реализации](symbols-0558.md#sym-557687)

Комментарий исходника

```
Retrieve the full details about a remote user session, returning the FOnlineSessionSearchResult via OnSessionUserInviteAccepted

@param InLocalUser local user initiating the request
@param InRemoteUser remote user to obtain session details for
```

<a id="sym-558019"></a>

## FOnlineSessionTencentRail::TickPendingInvites

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 108 · prototype

```
void FOnlineSessionTencentRail::TickPendingInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0558.md#sym-557686)

Комментарий исходника

```
Waits for the proper time to handle pending invites from the command line
```

<a id="sym-558020"></a>

## FOnlineSessionTencentRail::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 113 · prototype

```
void FOnlineSessionTencentRail::CheckPendingSessionInvite()
```

[Разбор связанной реализации](symbols-0558.md#sym-557685)

Комментарий исходника

```
Parse the command line for pending session invites
```

<a id="sym-558021"></a>

## FOnlineSessionTencentRail::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 120 · prototype

```
void FOnlineSessionTencentRail::RegisterLocalPlayers(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0558.md#sym-557713)

Комментарий исходника

```
Registers all local players with the current session

@param Session the session that they are registering in
```

<a id="sym-558022"></a>

## FOnlineSessionTencentRail::OwnsSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 129 · prototype

```
bool FOnlineSessionTencentRail::OwnsSession(FNamedOnlineSession * Session) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557716)

Комментарий исходника

```
Is the owner of this session local

@param Session session of interest

@return true if the owner is on this machine, false otherwise
```

<a id="sym-558023"></a>

## FOnlineSessionTencentRail::CreateInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 139 · prototype

```
uint32 FOnlineSessionTencentRail::CreateInternetSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0558.md#sym-557692)

Комментарий исходника

```
Create a game server session, advertised on the backend

@param HostingPlayerNum local index of the user initiating the request
@param Session newly allocated session to create

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-558024"></a>

## FOnlineSessionTencentRail::OnCreateInternetSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 147 · prototype

```
void FOnlineSessionTencentRail::OnCreateInternetSessionComplete(FName SessionName,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0558.md#sym-557694)

Комментарий исходника

```
Delegate fired when the session keys have been updated for the CreateSession call

@param SessionName name of session that was created
@param Error result of the operation
```

<a id="sym-558025"></a>

## FOnlineSessionTencentRail::JoinInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 158 · prototype

```
uint32 FOnlineSessionTencentRail::JoinInternetSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0558.md#sym-557707)

Комментарий исходника

```
Join a game server session, advertised on the backend

@param PlayerNum local index of the user initiating the request
@param Session newly allocated session with join information
@param SearchSession the desired session to join

 @return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-558026"></a>

## FOnlineSessionTencentRail::OnJoinInternetSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 166 · prototype

```
void FOnlineSessionTencentRail::OnJoinInternetSessionComplete(FName SessionName,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0558.md#sym-557709)

Комментарий исходника

```
Delegate fired when the session keys have been updated for the JoinSession call

@param SessionName name of session that was joined
@param Error result of the operation
```

<a id="sym-558027"></a>

## FOnlineSessionTencentRail::OnUpdateSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 174 · prototype

```
void FOnlineSessionTencentRail::OnUpdateSessionComplete(FName SessionName,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0558.md#sym-557699)

Комментарий исходника

```
Delegate fired when the session keys have been updated for an UpdateSession call

@param SessionName name of session that was updated
@param Error result of the operation
```

<a id="sym-558028"></a>

## FOnlineSessionTencentRail::StartInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 183 · prototype

```
uint32 FOnlineSessionTencentRail::StartInternetSession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0558.md#sym-557696)

Комментарий исходника

```
Start an internet session, advertised on the backend

@param Session session to end

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-558029"></a>

## FOnlineSessionTencentRail::EndInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 192 · prototype

```
uint32 FOnlineSessionTencentRail::EndInternetSession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0558.md#sym-557701)

Комментарий исходника

```
End an internet session, advertised on the backend

@param Session session to end

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-558030"></a>

## FOnlineSessionTencentRail::DestroyInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 201 · prototype

```
uint32 FOnlineSessionTencentRail::DestroyInternetSession(FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557703)

Комментарий исходника

```
Destroy an internet session, advertised on the backend

@param Session session to destroy

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-558031"></a>

## FOnlineSessionTencentRail::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 208 · prototype

```
FOnlineSessionTencentRail::DECLARE_DELEGATE_OneParam(FOnUpdateSessionMetadataComplete,const FOnlineError &)
```

Явное объявление · строки 208–208

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateSessionMetadataComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-558032"></a>

## FOnlineSessionTencentRail::UpdateSessionMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 216 · prototype

```
void FOnlineSessionTencentRail::UpdateSessionMetadata(const FNamedOnlineSession & InNamedSession,const FOnUpdateSessionMetadataComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557720)

Комментарий исходника

```
Represent a session as a series of key/value pairs
Clears all previously known keys from the last call to this function

@param InNamedSession session to represent via key/value pairs
```

<a id="sym-558033"></a>

## FOnlineSessionTencentRail::OnFriendMetadataChangedEvent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 219 · prototype

```
void FOnlineSessionTencentRail::OnFriendMetadataChangedEvent(const FUniqueNetId & UserId,const FMetadataPropertiesRail & Metadata)
```

[Разбор связанной реализации](symbols-0558.md#sym-557684)

Комментарий исходника

```
Delegate fired when platform says friend metadata has changed
```

<a id="sym-558034"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAASDialog,const FString &,const FString &,const FString &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAASDialog,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-558035"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFriendMetadataChanged,const FUniqueNetId &,const FMetadataPropertiesRail &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFriendMetadataChanged,const FUniqueNetId &,const FMetadataPropertiesRail &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-558036"></a>

## FOnlineSubsystemTencent::GetSessionInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 59 · prototype

```
IOnlineSessionPtr FOnlineSubsystemTencent::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557760)

<a id="sym-558037"></a>

## FOnlineSubsystemTencent::GetFriendsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 60 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemTencent::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557761)

<a id="sym-558038"></a>

## FOnlineSubsystemTencent::GetPartyInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 61 · prototype

```
IOnlinePartyPtr FOnlineSubsystemTencent::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557762)

<a id="sym-558039"></a>

## FOnlineSubsystemTencent::GetGroupsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 62 · prototype

```
IOnlineGroupsPtr FOnlineSubsystemTencent::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557763)

<a id="sym-558040"></a>

## FOnlineSubsystemTencent::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 63 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemTencent::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557764)

<a id="sym-558041"></a>

## FOnlineSubsystemTencent::GetUserCloudInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 64 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemTencent::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557765)

<a id="sym-558042"></a>

## FOnlineSubsystemTencent::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 65 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemTencent::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557766)

<a id="sym-558043"></a>

## FOnlineSubsystemTencent::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 66 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemTencent::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557767)

<a id="sym-558044"></a>

## FOnlineSubsystemTencent::GetVoiceInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 67 · prototype

```
IOnlineVoicePtr FOnlineSubsystemTencent::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557768)

<a id="sym-558045"></a>

## FOnlineSubsystemTencent::GetExternalUIInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 68 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemTencent::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557769)

<a id="sym-558046"></a>

## FOnlineSubsystemTencent::GetTimeInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 69 · prototype

```
IOnlineTimePtr FOnlineSubsystemTencent::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557770)

<a id="sym-558047"></a>

## FOnlineSubsystemTencent::GetIdentityInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 70 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemTencent::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557771)

<a id="sym-558048"></a>

## FOnlineSubsystemTencent::GetTitleFileInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 71 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemTencent::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557772)

<a id="sym-558049"></a>

## FOnlineSubsystemTencent::GetStoreV2Interface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 72 · prototype

```
IOnlineStoreV2Ptr FOnlineSubsystemTencent::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557773)

<a id="sym-558050"></a>

## FOnlineSubsystemTencent::GetPurchaseInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 73 · prototype

```
IOnlinePurchasePtr FOnlineSubsystemTencent::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557774)

<a id="sym-558051"></a>

## FOnlineSubsystemTencent::GetEventsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 74 · prototype

```
IOnlineEventsPtr FOnlineSubsystemTencent::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557775)

<a id="sym-558052"></a>

## FOnlineSubsystemTencent::GetAchievementsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 75 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemTencent::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557776)

<a id="sym-558053"></a>

## FOnlineSubsystemTencent::GetSharingInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 76 · prototype

```
IOnlineSharingPtr FOnlineSubsystemTencent::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557777)

<a id="sym-558054"></a>

## FOnlineSubsystemTencent::GetUserInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 77 · prototype

```
IOnlineUserPtr FOnlineSubsystemTencent::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557778)

<a id="sym-558055"></a>

## FOnlineSubsystemTencent::GetMessageInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 78 · prototype

```
IOnlineMessagePtr FOnlineSubsystemTencent::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557779)

<a id="sym-558056"></a>

## FOnlineSubsystemTencent::GetPresenceInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 79 · prototype

```
IOnlinePresencePtr FOnlineSubsystemTencent::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557780)

<a id="sym-558057"></a>

## FOnlineSubsystemTencent::GetChatInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 80 · prototype

```
IOnlineChatPtr FOnlineSubsystemTencent::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557781)

<a id="sym-558058"></a>

## FOnlineSubsystemTencent::GetStatsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 81 · prototype

```
IOnlineStatsPtr FOnlineSubsystemTencent::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557782)

<a id="sym-558059"></a>

## FOnlineSubsystemTencent::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 82 · prototype

```
IOnlineTurnBasedPtr FOnlineSubsystemTencent::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557783)

<a id="sym-558060"></a>

## FOnlineSubsystemTencent::GetTournamentInterface

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 83 · prototype

```
IOnlineTournamentPtr FOnlineSubsystemTencent::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557784)

<a id="sym-558061"></a>

## FOnlineSubsystemTencent::GetMessageSanitizer

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 84 · prototype

```
IMessageSanitizerPtr FOnlineSubsystemTencent::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557821)

<a id="sym-558062"></a>

## FOnlineSubsystemTencent::GetOnlineServiceName

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 85 · prototype

```
FText FOnlineSubsystemTencent::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557789)

<a id="sym-558063"></a>

## FOnlineSubsystemTencent::GetSocialPlatformName

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 86 · prototype

```
FText FOnlineSubsystemTencent::GetSocialPlatformName() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557790)

<a id="sym-558064"></a>

## FOnlineSubsystemTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 88 · prototype

```
bool FOnlineSubsystemTencent::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557791)

<a id="sym-558065"></a>

## FOnlineSubsystemTencent::PreUnload

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 89 · prototype

```
void FOnlineSubsystemTencent::PreUnload()
```

[Разбор связанной реализации](symbols-0558.md#sym-557798)

<a id="sym-558066"></a>

## FOnlineSubsystemTencent::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 90 · prototype

```
bool FOnlineSubsystemTencent::Shutdown()
```

[Разбор связанной реализации](symbols-0558.md#sym-557799)

<a id="sym-558067"></a>

## FOnlineSubsystemTencent::GetAppId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 91 · prototype

```
FString FOnlineSubsystemTencent::GetAppId() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557801)

<a id="sym-558068"></a>

## FOnlineSubsystemTencent::Exec

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 92 · prototype

```
bool FOnlineSubsystemTencent::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557802)

<a id="sym-558069"></a>

## FOnlineSubsystemTencent::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 96 · prototype

```
bool FOnlineSubsystemTencent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0558.md#sym-557800)

<a id="sym-558070"></a>

## FOnlineSubsystemTencent::~FOnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 100 · prototype

```
FOnlineSubsystemTencent::~FOnlineSubsystemTencent()
```

[Разбор связанной реализации](symbols-0558.md#sym-557823)

<a id="sym-558071"></a>

## FOnlineSubsystemTencent::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 105 · prototype

```
FOnlineSubsystemTencent::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnAASDialog,const FString &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate called when Anti Addiction dialog should be displayed
```

<a id="sym-558072"></a>

## FOnlineSubsystemTencent::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 109 · prototype

```
FOnlineSubsystemTencent::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnFriendMetadataChanged,const FUniqueNetId &,const FMetadataPropertiesRail &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when platform says friend metadata has changed
```

<a id="sym-558073"></a>

## FOnlineSubsystemTencent::QueueAsyncParallelTask

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 116 · prototype

```
void FOnlineSubsystemTencent::QueueAsyncParallelTask(FOnlineAsyncTask * AsyncTask)
```

[Разбор связанной реализации](symbols-0558.md#sym-557787)

<a id="sym-558074"></a>

## FOnlineSubsystemTencent::QueueAsyncTask

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 117 · prototype

```
void FOnlineSubsystemTencent::QueueAsyncTask(FOnlineAsyncTask * AsyncTask)
```

[Разбор связанной реализации](symbols-0558.md#sym-557785)

<a id="sym-558075"></a>

## FOnlineSubsystemTencent::QueueAsyncOutgoingItem

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 118 · prototype

```
void FOnlineSubsystemTencent::QueueAsyncOutgoingItem(FOnlineAsyncItem * AsyncItem)
```

[Разбор связанной реализации](symbols-0558.md#sym-557786)

<a id="sym-558076"></a>

## FOnlineSubsystemTencent::AddToMetadataCache

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 126 · prototype

```
void FOnlineSubsystemTencent::AddToMetadataCache(const TMap<FString,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0558.md#sym-557788)

Комментарий исходника

```
Add metadata changes sent to RailSDK to a local cache to prevent unnecessary API calls

@param InMetadata data in final form (has _s, _i, etc) known to be succesfully sent to the backend
```

<a id="sym-558077"></a>

## FOnlineSubsystemTencent::GetMetadataCache

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 128 · function

```
const TMap<FString,FString> & FOnlineSubsystemTencent::GetMetadataCache() const
```

Границы Ctags · строки 128–128

```
128 Возвращает MetadataDataCache
```

<a id="sym-558078"></a>

## FOnlineSubsystemTencent::FOnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 132 · prototype

```
FOnlineSubsystemTencent::FOnlineSubsystemTencent()
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-558079"></a>

## FOnlineSubsystemTencent::FOnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 133 · prototype

```
FOnlineSubsystemTencent::FOnlineSubsystemTencent(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557822)

<a id="sym-558080"></a>

## FOnlineSubsystemTencent::HandleAuthExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 137 · prototype

```
bool FOnlineSubsystemTencent::HandleAuthExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557804)

<a id="sym-558081"></a>

## FOnlineSubsystemTencent::HandleSessionExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 138 · prototype

```
bool FOnlineSubsystemTencent::HandleSessionExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557805)

<a id="sym-558082"></a>

## FOnlineSubsystemTencent::HandlePresenceExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 139 · prototype

```
bool FOnlineSubsystemTencent::HandlePresenceExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557809)

<a id="sym-558083"></a>

## FOnlineSubsystemTencent::HandleUsersExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 140 · prototype

```
bool FOnlineSubsystemTencent::HandleUsersExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557812)

<a id="sym-558084"></a>

## FOnlineSubsystemTencent::HandleFriendExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 141 · prototype

```
bool FOnlineSubsystemTencent::HandleFriendExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557815)

<a id="sym-558085"></a>

## FOnlineSubsystemTencent::HandleRailSdkWrapperExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 144 · prototype

```
bool FOnlineSubsystemTencent::HandleRailSdkWrapperExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557818)

Комментарий исходника

```
Rail SDK exec commands
```

<a id="sym-558086"></a>

## FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 145 · prototype

```
bool FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0558.md#sym-557819)

<a id="sym-558087"></a>

## FOnlineSubsystemTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 147 · prototype

```
void FOnlineSubsystemTencent::OnLoginChanged(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0558.md#sym-557797)

<a id="sym-558088"></a>

## FOnlineSubsystemTencent::UsesRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 153 · prototype

```
bool FOnlineSubsystemTencent::UsesRailSdk() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557794)

Комментарий исходника

```
Check if we should be using the Rail SDK
@return true if we should be using the Rail SDK
```

<a id="sym-558089"></a>

## FOnlineSubsystemTencent::InitRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 160 · prototype

```
bool FOnlineSubsystemTencent::InitRailSdk()
```

[Разбор связанной реализации](symbols-0558.md#sym-557795)

Комментарий исходника

```
Initialize Rail SDK 

@return true if successful
```

<a id="sym-558090"></a>

## FOnlineSubsystemTencent::ShutdownRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencent.h, строка 165 · prototype

```
void FOnlineSubsystemTencent::ShutdownRailSdk()
```

[Разбор связанной реализации](symbols-0558.md#sym-557796)

Комментарий исходника

```
Shutdown Rail SDK
```

<a id="sym-558091"></a>

## FOnlineSubsystemTencentModule::FOnlineSubsystemTencentModule

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 22 · function

```
FOnlineSubsystemTencentModule::FOnlineSubsystemTencentModule()
```

AST · строки 22–24

```
22 Инициализирует — : TencentFactory(nullptr)
24 Пустое тело функции.
```

<a id="sym-558092"></a>

## FOnlineSubsystemTencentModule::~FOnlineSubsystemTencentModule

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 29 · function

```
FOnlineSubsystemTencentModule::~FOnlineSubsystemTencentModule()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-558093"></a>

## FOnlineSubsystemTencentModule::StartupModule

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 37 · prototype

```
void FOnlineSubsystemTencentModule::StartupModule()
```

[Разбор связанной реализации](symbols-0558.md#sym-557758)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-558094"></a>

## FOnlineSubsystemTencentModule::ShutdownModule

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 42 · prototype

```
void FOnlineSubsystemTencentModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0558.md#sym-557759)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-558095"></a>

## FOnlineSubsystemTencentModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 49 · function

```
bool FOnlineSubsystemTencentModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-558096"></a>

## FOnlineSubsystemTencentModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentModule.h, строка 59 · function

```
bool FOnlineSubsystemTencentModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-558097"></a>

## FRailIdKeyFuncs::GetSetKey

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 19 · function

```
rail::RailID FRailIdKeyFuncs::GetSetKey(TPair<rail::RailID,ValueType> const & Element)
```

AST · строки 19–19

```
19 Возвращает Element.Key
```

<a id="sym-558098"></a>

## FRailIdKeyFuncs::GetKeyHash

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 20 · function

```
uint32 FRailIdKeyFuncs::GetKeyHash(rail::RailID const & Key)
```

AST · строки 20–20

```
20 Возвращает GetTypeHash(Key.get_id())
```

<a id="sym-558099"></a>

## FRailIdKeyFuncs::Matches

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 21 · function

```
bool FRailIdKeyFuncs::Matches(rail::RailID const & A,rail::RailID const & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 21–21

```
21 Возвращает A == B
```

<a id="sym-558100"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 44 · prototype

```
FUniqueNetIdRail::FUniqueNetIdRail()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-558101"></a>

## FUniqueNetIdRail::Create

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 48 · function

```
FUniqueNetIdRailRef FUniqueNetIdRail::Create(TArgs &&...Args)
```

AST · строки 48–51

```
50 Возвращает MakeShareable(new FUniqueNetIdRail(Forward<TArgs>(Args)...))
```

<a id="sym-558102"></a>

## FUniqueNetIdRail::GetType

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 53 · function

```
FName FUniqueNetIdRail::GetType() const
```

AST · строки 53–56

```
55 Возвращает TENCENT_SUBSYSTEM
```

<a id="sym-558103"></a>

## FUniqueNetIdRail::GetBytes

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 64 · function

```
const uint8 * FUniqueNetIdRail::GetBytes() const
```

AST · строки 64–67

```
66 Возвращает (uint8*)&RailID
```

<a id="sym-558104"></a>

## FUniqueNetIdRail::GetSize

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 74 · function

```
int32 FUniqueNetIdRail::GetSize() const
```

Возвращает результат sizeof с аргументами uint64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает sizeof(uint64)
```

<a id="sym-558105"></a>

## FUniqueNetIdRail::IsValid

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 84 · function

```
bool FUniqueNetIdRail::IsValid() const
```

Возвращает результат RailID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает RailID.IsValid()
```

<a id="sym-558106"></a>

## FUniqueNetIdRail::EmptyId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 90 · function

```
const FUniqueNetIdRef & FUniqueNetIdRail::EmptyId()
```

Границы Ctags · строки 90–94

```
92 Объявляет — static const FUniqueNetIdRef EmptyId(Create(rail::kInvalidRailId));
93 Возвращает EmptyId
```

<a id="sym-558107"></a>

## FUniqueNetIdRail::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 101 · function

```
FString FUniqueNetIdRail::ToString() const
```

AST · строки 101–104

```
103 Возвращает FString::Printf(TEXT("%llu"), RailID.get_id())
```

<a id="sym-558108"></a>

## FUniqueNetIdRail::ToDebugString

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 112 · function

```
FString FUniqueNetIdRail::ToDebugString() const
```

AST · строки 112–123

```
114 Если (RailID.IsValid())
116   Объявляет — const FString UniqueNetIdStr = FString::Printf(TEXT("[%llu] Domain: %d"), RailID.get_id(), static_cast<int32>(RailID.GetDomain()));
117   Возвращает OSS_UNIQUEID_REDACT(*this, UniqueNetIdStr)
119 Иначе
121   Возвращает FString::Printf(TEXT("INVALID [%llu]"), RailID.get_id())
```

<a id="sym-558109"></a>

## FUniqueNetIdRail::GetTypeHash

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 125 · function

```
uint32 FUniqueNetIdRail::GetTypeHash() const
```

AST · строки 125–129

```
127 Объявляет — uint64 id = RailID.get_id();
128 Возвращает ::GetTypeHash(id)
```

<a id="sym-558110"></a>

## FUniqueNetIdRail::operator rail::RailID

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 132 · function

```
FUniqueNetIdRail::operator rail::RailID() const
```

Границы Ctags · строки 132–135

```
134 Возвращает RailID
```

<a id="sym-558111"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 143 · function

```
FUniqueNetIdRail::FUniqueNetIdRail(const FUniqueNetIdRail & Src)
```

AST · строки 143–146

```
143 Инициализирует — : RailID(Src.RailID)
145 Пустое тело функции.
```

<a id="sym-558112"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 153 · function

```
FUniqueNetIdRail::FUniqueNetIdRail(uint64 InUniqueNetId)
```

AST · строки 153–156

```
153 Инициализирует — : RailID(InUniqueNetId)
155 Пустое тело функции.
```

<a id="sym-558113"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 163 · function

```
FUniqueNetIdRail::FUniqueNetIdRail(rail::RailID InRailID)
```

AST · строки 163–166

```
163 Инициализирует — : RailID(InRailID)
165 Пустое тело функции.
```

<a id="sym-558114"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 173 · function

```
FUniqueNetIdRail::FUniqueNetIdRail(const FString & Str)
```

AST · строки 173–176

```
173 Инициализирует — : RailID(FCString::Atoi64(*Str))
175 Пустое тело функции.
```

<a id="sym-558115"></a>

## FUniqueNetIdRail::FUniqueNetIdRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 184 · function

```
FUniqueNetIdRail::FUniqueNetIdRail(const FUniqueNetId & InUniqueNetId)
```

AST · строки 184–187

```
184 Инициализирует — : RailID(*(uint64*)InUniqueNetId.GetBytes())
186 Пустое тело функции.
```

<a id="sym-558116"></a>

## FOnlineSessionInfoTencent::FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 196 · prototype

```
FOnlineSessionInfoTencent::FOnlineSessionInfoTencent(const FOnlineSessionInfoTencent & Src)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-558117"></a>

## FOnlineSessionInfoTencent::operator =

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 197 · prototype

```
FOnlineSessionInfoTencent & FOnlineSessionInfoTencent::operator =(const FOnlineSessionInfoTencent & Src)
```

Явное объявление · строки 197–197

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-558118"></a>

## FOnlineSessionInfoTencent::FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 208 · prototype

```
FOnlineSessionInfoTencent::FOnlineSessionInfoTencent()
```

[Разбор связанной реализации](symbols-0558.md#sym-557605)

Комментарий исходника

```
Default constructor (for LAN and soon to be serialized values)
```

<a id="sym-558119"></a>

## FOnlineSessionInfoTencent::FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 210 · prototype

```
FOnlineSessionInfoTencent::FOnlineSessionInfoTencent(const FUniqueNetIdStringPtr & InSessionId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557606)

Комментарий исходника

```
Constructor for sessions that represent an advertised session
```

<a id="sym-558120"></a>

## FOnlineSessionInfoTencent::~FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 212 · prototype

```
FOnlineSessionInfoTencent::~FOnlineSessionInfoTencent()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-558121"></a>

## FOnlineSessionInfoTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 217 · prototype

```
void FOnlineSessionInfoTencent::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557607)

Комментарий исходника

```
Initialize a session info with the address of this machine
```

<a id="sym-558122"></a>

## FOnlineSessionInfoTencent::IsSessionIdValid

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 225 · function

```
bool FOnlineSessionInfoTencent::IsSessionIdValid(const FString & InSessionId)
```

AST · строки 225–234

```
227 Если (!InSessionId.IsEmpty())
229   Объявляет — FGuid DummyGuid;
230   Объявляет — bool bIsValid = FGuid::Parse(InSessionId, DummyGuid);
231   Возвращает bIsValid
233 Возвращает false
```

<a id="sym-558123"></a>

## FOnlineSessionInfoTencent::GetBytes

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 236 · function

```
const uint8 * FOnlineSessionInfoTencent::GetBytes() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 236–239

```
238 Возвращает nullptr
```

<a id="sym-558124"></a>

## FOnlineSessionInfoTencent::GetSize

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 241 · function

```
int32 FOnlineSessionInfoTencent::GetSize() const
```

Возвращает результат sizeof с аргументами FUniqueNetIdStringPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает sizeof(FUniqueNetIdStringPtr)
```

<a id="sym-558125"></a>

## FOnlineSessionInfoTencent::IsValid

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 246 · function

```
bool FOnlineSessionInfoTencent::IsValid() const
```

AST · строки 246–249

```
248 Возвращает SessionId.IsValid() && IsSessionIdValid(SessionId->UniqueNetIdStr)
```

<a id="sym-558126"></a>

## FOnlineSessionInfoTencent::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 251 · function

```
FString FOnlineSessionInfoTencent::ToString() const
```

AST · строки 251–254

```
253 Возвращает SessionId.IsValid() ? SessionId->ToString() : TEXT("INVALID")
```

<a id="sym-558127"></a>

## FOnlineSessionInfoTencent::ToDebugString

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 256 · function

```
FString FOnlineSessionInfoTencent::ToDebugString() const
```

AST · строки 256–260

```
258 Возвращает FString::Printf(TEXT("SessionId: %s"), SessionId.IsValid() ? *SessionId->ToDebugString() : TEXT("INVALID"))
```

<a id="sym-558128"></a>

## FOnlineSessionInfoTencent::GetSessionId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSubsystemTencentTypes.h, строка 262 · function

```
const FUniqueNetId & FOnlineSessionInfoTencent::GetSessionId() const
```

Границы Ctags · строки 262–266

```
264 Объявляет — static const FUniqueNetIdStringRef InvalidId = FUniqueNetIdString::Create(TEXT("Invalid"), TENCENT_SUBSYSTEM);
265 Возвращает SessionId.IsValid() ? *SessionId : *InvalidId
```

<a id="sym-558129"></a>

## UK2Node_LeaderboardFlush::GetTooltipText

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Classes/K2Node_LeaderboardFlush.h, строка 16 · prototype

```
UE_API FText UK2Node_LeaderboardFlush::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558143)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-558130"></a>

## UK2Node_LeaderboardFlush::GetNodeTitle

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Classes/K2Node_LeaderboardFlush.h, строка 17 · prototype

```
UE_API FText UK2Node_LeaderboardFlush::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558144)

<a id="sym-558131"></a>

## UK2Node_LeaderboardFlush::GetMenuCategory

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Classes/K2Node_LeaderboardFlush.h, строка 21 · prototype

```
UE_API FText UK2Node_LeaderboardFlush::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558145)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-558132"></a>

## UK2Node_InAppPurchase2::UK2Node_InAppPurchase2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchase2.cpp, строка 10 · function

```
UK2Node_InAppPurchase2::UK2Node_InAppPurchase2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseCallbackProxy2, CreateProxyObjectForInAppPurchase)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseCallbackProxy2::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseCallbackProxy2::StaticClass()
```

<a id="sym-558133"></a>

## UK2Node_InAppPurchaseCheckout::UK2Node_InAppPurchaseCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseCheckout.cpp, строка 10 · function

```
UK2Node_InAppPurchaseCheckout::UK2Node_InAppPurchaseCheckout(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseCheckoutCallbackProxy, CreateProxyObjectForInAppPurchaseCheckout)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseCheckoutCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseCheckoutCallbackProxy::StaticClass()
```

<a id="sym-558134"></a>

## UK2Node_InAppPurchaseFinalize::UK2Node_InAppPurchaseFinalize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseFinalize.cpp, строка 10 · function

```
UK2Node_InAppPurchaseFinalize::UK2Node_InAppPurchaseFinalize(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseFinalizeProxy, CreateProxyObjectForInAppPurchaseFinalize)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseFinalizeProxy::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseFinalizeProxy::StaticClass()
```

<a id="sym-558135"></a>

## UK2Node_InAppPurchaseGetKnownReceipts::UK2Node_InAppPurchaseGetKnownReceipts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseGetKnownReceipts.cpp, строка 10 · function

```
UK2Node_InAppPurchaseGetKnownReceipts::UK2Node_InAppPurchaseGetKnownReceipts(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseReceiptsCallbackProxy, CreateProxyObjectForInAppPurchaseGetKnownReceipts)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
```

<a id="sym-558136"></a>

## UK2Node_InAppPurchaseQuery2::UK2Node_InAppPurchaseQuery2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseQuery2.cpp, строка 10 · function

```
UK2Node_InAppPurchaseQuery2::UK2Node_InAppPurchaseQuery2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseQueryCallbackProxy2, CreateProxyObjectForInAppPurchaseQuery)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseQueryCallbackProxy2::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseQueryCallbackProxy2::StaticClass()
```

<a id="sym-558137"></a>

## UK2Node_InAppPurchaseQueryOwned2::UK2Node_InAppPurchaseQueryOwned2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseQueryOwned2.cpp, строка 10 · function

```
UK2Node_InAppPurchaseQueryOwned2::UK2Node_InAppPurchaseQueryOwned2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseCallbackProxy2, CreateProxyObjectForInAppPurchaseQueryOwned)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseCallbackProxy2::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseCallbackProxy2::StaticClass()
```

<a id="sym-558138"></a>

## UK2Node_InAppPurchaseQueryOwnedProducts::UK2Node_InAppPurchaseQueryOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseQueryOwnedProducts.cpp, строка 10 · function

```
UK2Node_InAppPurchaseQueryOwnedProducts::UK2Node_InAppPurchaseQueryOwnedProducts(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseReceiptsCallbackProxy, CreateProxyObjectForInAppPurchaseQueryOwnedProducts)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
```

<a id="sym-558139"></a>

## UK2Node_InAppPurchaseRestore2::UK2Node_InAppPurchaseRestore2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseRestore2.cpp, строка 10 · function

```
UK2Node_InAppPurchaseRestore2::UK2Node_InAppPurchaseRestore2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseRestoreCallbackProxy2, CreateProxyObjectForInAppPurchaseRestore)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseRestoreCallbackProxy2::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseRestoreCallbackProxy2::StaticClass()
```

<a id="sym-558140"></a>

## UK2Node_InAppPurchaseRestoreOwnedProducts::UK2Node_InAppPurchaseRestoreOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseRestoreOwnedProducts.cpp, строка 10 · function

```
UK2Node_InAppPurchaseRestoreOwnedProducts::UK2Node_InAppPurchaseRestoreOwnedProducts(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseReceiptsCallbackProxy, CreateProxyObjectForInAppPurchaseRestoreOwnedProducts)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseReceiptsCallbackProxy::StaticClass()
```

<a id="sym-558141"></a>

## UK2Node_InAppPurchaseUnprocessed2::UK2Node_InAppPurchaseUnprocessed2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_InAppPurchaseUnprocessed2.cpp, строка 10 · function

```
UK2Node_InAppPurchaseUnprocessed2::UK2Node_InAppPurchaseUnprocessed2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInAppPurchaseCallbackProxy2, CreateProxyObjectForInAppPurchaseUnprocessedPurchases)
14 Записывает в ProxyFactoryClass значение UInAppPurchaseCallbackProxy2::StaticClass()
16 Записывает в ProxyClass значение UInAppPurchaseCallbackProxy2::StaticClass()
```

<a id="sym-558142"></a>

## UK2Node_LeaderboardFlush::UK2Node_LeaderboardFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_LeaderboardFlush.cpp, строка 10 · function

```
UK2Node_LeaderboardFlush::UK2Node_LeaderboardFlush(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(ULeaderboardFlushCallbackProxy, CreateProxyObjectForFlush)
14 Записывает в ProxyFactoryClass значение ULeaderboardFlushCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение ULeaderboardFlushCallbackProxy::StaticClass()
```

<a id="sym-558143"></a>

## UK2Node_LeaderboardFlush::GetTooltipText

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_LeaderboardFlush.cpp, строка 19 · function

```
FText UK2Node_LeaderboardFlush::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_LeaderboardFlush_Tooltip", "Flushes leaderboards for a session". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("K2Node_LeaderboardFlush_Tooltip", "Flushes leaderboards for a session")
```

<a id="sym-558144"></a>

## UK2Node_LeaderboardFlush::GetNodeTitle

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_LeaderboardFlush.cpp, строка 24 · function

```
FText UK2Node_LeaderboardFlush::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "FlushLeaderboards", "Flush Leaderboards". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("FlushLeaderboards", "Flush Leaderboards")
```

<a id="sym-558145"></a>

## UK2Node_LeaderboardFlush::GetMenuCategory

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_LeaderboardFlush.cpp, строка 29 · function

```
FText UK2Node_LeaderboardFlush::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "LeaderboardFlushCategory", "Online|Leaderboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("LeaderboardFlushCategory", "Online|Leaderboard")
```

<a id="sym-558146"></a>

## UK2Node_LeaderboardQuery::UK2Node_LeaderboardQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/K2Node_LeaderboardQuery.cpp, строка 10 · function

```
UK2Node_LeaderboardQuery::UK2Node_LeaderboardQuery(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(ULeaderboardQueryCallbackProxy, CreateProxyObjectForIntQuery)
14 Записывает в ProxyFactoryClass значение ULeaderboardQueryCallbackProxy::StaticClass()
16 Записывает в ProxyClass значение ULeaderboardQueryCallbackProxy::StaticClass()
```

<a id="sym-558147"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineBlueprintSupport/Private/OnlineBlueprintSupportModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,OnlineBlueprintSupport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-558148"></a>

## UAchievementBlueprintLibrary::GetCachedAchievementProgress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementBlueprintLibrary.h, строка 26 · prototype

```
UE_API void UAchievementBlueprintLibrary::GetCachedAchievementProgress(UObject * WorldContextObject,APlayerController * PlayerController,FName AchievementID,bool & bFoundID,float & Progress)
```

[Разбор связанной реализации](symbols-0559.md#sym-558382)

Комментарий исходника

```
Gets the status of an achievement ID (you must call CacheAchievements first to cache them)

@param AchievementID - The id of the achievement we are looking up
@param bFoundID - If the ID was found in the cache (if not, none of the other values are meaningful)
@param Progress - The progress amount of the achievement
```

<a id="sym-558149"></a>

## UAchievementBlueprintLibrary::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementBlueprintLibrary.h, строка 39 · prototype

```
UE_API void UAchievementBlueprintLibrary::GetCachedAchievementDescription(UObject * WorldContextObject,APlayerController * PlayerController,FName AchievementID,bool & bFoundID,FText & Title,FText & LockedDescription,FText & UnlockedDescription,bool & bHidden)
```

[Разбор связанной реализации](symbols-0559.md#sym-558383)

Комментарий исходника

```
Get the description for an achievement ID (you must call CacheAchievementDescriptions first to cache them)

@param AchievementID - The id of the achievement we are searching for data of
@param bFoundID - If the ID was found in the cache (if not, none of the other values are meaningful)
@param Title - The localized title of the achievement
@param LockedDescription - The localized locked description of the achievement
@param UnlockedDescription - The localized unlocked description of the achievement
@param bHidden - Whether the achievement is hidden
```

<a id="sym-558150"></a>

## UAchievementQueryCallbackProxy::CacheAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementQueryCallbackProxy.h, строка 25 · prototype

```
UAchievementQueryCallbackProxy * UAchievementQueryCallbackProxy::CacheAchievements(UObject * WorldContextObject,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558385)

Комментарий исходника

```
Fetches and caches achievement progress from the default online subsystem
```

<a id="sym-558151"></a>

## UAchievementQueryCallbackProxy::CacheAchievementDescriptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementQueryCallbackProxy.h, строка 29 · prototype

```
UAchievementQueryCallbackProxy * UAchievementQueryCallbackProxy::CacheAchievementDescriptions(UObject * WorldContextObject,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558386)

Комментарий исходника

```
Fetches and caches achievement descriptions from the default online subsystem
```

<a id="sym-558152"></a>

## UAchievementQueryCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementQueryCallbackProxy.h, строка 32 · prototype

```
void UAchievementQueryCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558387)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558153"></a>

## UAchievementQueryCallbackProxy::OnQueryCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementQueryCallbackProxy.h, строка 37 · prototype

```
void UAchievementQueryCallbackProxy::OnQueryCompleted(const FUniqueNetId & UserID,bool bSuccess)
```

[Разбор связанной реализации](symbols-0559.md#sym-558388)

Комментарий исходника

```
Internal callback when the achievement query completes, calls out to the public success/failure callbacks
```

<a id="sym-558154"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FAchievementWriteDelegate,FName,WrittenAchievementName,float,WrittenProgress,int32,WrittenUserTag)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FAchievementWriteDelegate,FName,WrittenAchievementName,float,WrittenProgress,int32,WrittenUserTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-558155"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FAchievementWriteCompleteDelegate,FString,WrittenAchievementName,float,WrittenProgress,int32,WrittenUserTag)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FAchievementWriteCompleteDelegate,FString,WrittenAchievementName,float,WrittenProgress,int32,WrittenUserTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-558156"></a>

## UAchievementWriteCallbackProxy::WriteProgress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 27 · prototype

```
UAchievementWriteCallbackProxy * UAchievementWriteCallbackProxy::WriteProgress(UObject * WorldContextObject,APlayerController * PlayerController,FString AchievementName,float Progress=100.0f,int32 UserTag=0)
```

[Разбор связанной реализации](symbols-0559.md#sym-558390)

<a id="sym-558157"></a>

## UAchievementWriteCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 30 · prototype

```
void UAchievementWriteCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558391)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558158"></a>

## UAchievementWriteCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 34 · prototype

```
void UAchievementWriteCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558393)

Комментарий исходника

```
UObject interface
```

<a id="sym-558159"></a>

## UAchievementWriteCallbackProxy::OnAchievementWritten

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/AchievementWriteCallbackProxy.h, строка 39 · prototype

```
void UAchievementWriteCallbackProxy::OnAchievementWritten(const FUniqueNetId & UserID,bool bSuccess)
```

[Разбор связанной реализации](symbols-0559.md#sym-558392)

Комментарий исходника

```
Internal callback when the achievement is written, calls out to the public success/failure callbacks
```

<a id="sym-558160"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ConnectionCallbackProxy.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnlineConnectionResult,int32,ErrorCode)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineConnectionResult,int32,ErrorCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558161"></a>

## UConnectionCallbackProxy::ConnectToService

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ConnectionCallbackProxy.h, строка 30 · prototype

```
UConnectionCallbackProxy * UConnectionCallbackProxy::ConnectToService(UObject * WorldContextObject,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558395)

Комментарий исходника

```
Connects to an online service such as Google Play
```

<a id="sym-558162"></a>

## UConnectionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ConnectionCallbackProxy.h, строка 33 · prototype

```
void UConnectionCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558396)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558163"></a>

## UConnectionCallbackProxy::OnLoginCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ConnectionCallbackProxy.h, строка 38 · prototype

```
void UConnectionCallbackProxy::OnLoginCompleted(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558397)

Комментарий исходника

```
Internal callback when the achievement query completes, calls out to the public success/failure callbacks
```

<a id="sym-558164"></a>

## UCreateSessionCallbackProxy::CreateSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/CreateSessionCallbackProxy.h, строка 25 · prototype

```
UCreateSessionCallbackProxy * UCreateSessionCallbackProxy::CreateSession(UObject * WorldContextObject,class APlayerController * PlayerController,int32 PublicConnections,bool bUseLAN,bool bUseLobbiesIfAvailable=true)
```

[Разбор связанной реализации](symbols-0559.md#sym-558399)

Комментарий исходника

```
Creates a session with the default online subsystem
```

<a id="sym-558165"></a>

## UCreateSessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/CreateSessionCallbackProxy.h, строка 28 · prototype

```
void UCreateSessionCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558400)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558166"></a>

## UCreateSessionCallbackProxy::OnCreateCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/CreateSessionCallbackProxy.h, строка 33 · prototype

```
void UCreateSessionCallbackProxy::OnCreateCompleted(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558401)

Комментарий исходника

```
Internal callback when session creation completes, calls StartSession
```

<a id="sym-558167"></a>

## UCreateSessionCallbackProxy::OnStartCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/CreateSessionCallbackProxy.h, строка 36 · prototype

```
void UCreateSessionCallbackProxy::OnStartCompleted(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558402)

Комментарий исходника

```
Internal callback when session creation completes, calls StartSession
```

<a id="sym-558168"></a>

## UDestroySessionCallbackProxy::DestroySession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/DestroySessionCallbackProxy.h, строка 25 · prototype

```
UDestroySessionCallbackProxy * UDestroySessionCallbackProxy::DestroySession(UObject * WorldContextObject,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558404)

Комментарий исходника

```
Destroys a session previously created by the default online subsystem
```

<a id="sym-558169"></a>

## UDestroySessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/DestroySessionCallbackProxy.h, строка 28 · prototype

```
void UDestroySessionCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558405)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558170"></a>

## UDestroySessionCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/DestroySessionCallbackProxy.h, строка 33 · prototype

```
void UDestroySessionCallbackProxy::OnCompleted(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558406)

Комментарий исходника

```
Internal callback when the operation completes, calls out to the public success/failure callbacks
```

<a id="sym-558171"></a>

## UEndMatchCallbackProxy::~UEndMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndMatchCallbackProxy.h, строка 20 · prototype

```
UEndMatchCallbackProxy::~UEndMatchCallbackProxy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558408)

<a id="sym-558172"></a>

## UEndMatchCallbackProxy::EndMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndMatchCallbackProxy.h, строка 32 · prototype

```
UEndMatchCallbackProxy * UEndMatchCallbackProxy::EndMatch(UObject * WorldContextObject,class APlayerController * PlayerController,TScriptInterface<ITurnBasedMatchInterface> MatchActor,FString MatchID,EMPMatchOutcome::Outcome LocalPlayerOutcome,EMPMatchOutcome::Outcome OtherPlayersOutcome)
```

[Разбор связанной реализации](symbols-0559.md#sym-558409)

Комментарий исходника

```
End a match that is in progress while it is the current player's turn
```

<a id="sym-558173"></a>

## UEndMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndMatchCallbackProxy.h, строка 35 · prototype

```
void UEndMatchCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558410)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558174"></a>

## UEndMatchCallbackProxy::GetTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndMatchCallbackProxy.h, строка 38 · function

```
UTurnBasedMatchInterface * UEndMatchCallbackProxy::GetTurnBasedMatchInterfaceObject()
```

AST · строки 38–38

```
38 Возвращает TurnBasedMatchInterface
```

<a id="sym-558175"></a>

## UEndMatchCallbackProxy::EndMatchDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndMatchCallbackProxy.h, строка 40 · prototype

```
void UEndMatchCallbackProxy::EndMatchDelegate(FString MatchID,bool Succeeded)
```

[Разбор связанной реализации](symbols-0559.md#sym-558411)

<a id="sym-558176"></a>

## UEndTurnCallbackProxy::~UEndTurnCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndTurnCallbackProxy.h, строка 19 · prototype

```
UEndTurnCallbackProxy::~UEndTurnCallbackProxy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558413)

<a id="sym-558177"></a>

## UEndTurnCallbackProxy::EndTurn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndTurnCallbackProxy.h, строка 31 · prototype

```
UEndTurnCallbackProxy * UEndTurnCallbackProxy::EndTurn(UObject * WorldContextObject,class APlayerController * PlayerController,FString MatchID,TScriptInterface<ITurnBasedMatchInterface> TurnBasedMatchInterface)
```

[Разбор связанной реализации](symbols-0559.md#sym-558414)

Комментарий исходника

```
Ends the turn for the current player
```

<a id="sym-558178"></a>

## UEndTurnCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndTurnCallbackProxy.h, строка 34 · prototype

```
void UEndTurnCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558415)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558179"></a>

## UEndTurnCallbackProxy::UploadMatchDataDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/EndTurnCallbackProxy.h, строка 37 · prototype

```
void UEndTurnCallbackProxy::UploadMatchDataDelegate(FString MatchID,bool Succeeded)
```

[Разбор связанной реализации](symbols-0559.md#sym-558416)

<a id="sym-558180"></a>

## FBlueprintSessionResult::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 14 · prototype

```
FBlueprintSessionResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558181"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FBlueprintFindSessionsResultDelegate,const TArray<FBlueprintSessionResult> &,Results)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FBlueprintFindSessionsResultDelegate,const TArray<FBlueprintSessionResult> &,Results). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558182"></a>

## UFindSessionsCallbackProxy::FindSessions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 36 · prototype

```
UFindSessionsCallbackProxy * UFindSessionsCallbackProxy::FindSessions(UObject * WorldContextObject,class APlayerController * PlayerController,int32 MaxResults,bool bUseLAN,bool bUseLobbies)
```

Комментарий исходника

```
Searches for advertised sessions with the default online subsystem
```

<a id="sym-558183"></a>

## UFindSessionsCallbackProxy::GetPingInMs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 39 · prototype

```
int32 UFindSessionsCallbackProxy::GetPingInMs(const FBlueprintSessionResult & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558421)

<a id="sym-558184"></a>

## UFindSessionsCallbackProxy::GetServerName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 42 · prototype

```
FString UFindSessionsCallbackProxy::GetServerName(const FBlueprintSessionResult & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558422)

<a id="sym-558185"></a>

## UFindSessionsCallbackProxy::GetCurrentPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 45 · prototype

```
int32 UFindSessionsCallbackProxy::GetCurrentPlayers(const FBlueprintSessionResult & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558423)

<a id="sym-558186"></a>

## UFindSessionsCallbackProxy::GetMaxPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 48 · prototype

```
int32 UFindSessionsCallbackProxy::GetMaxPlayers(const FBlueprintSessionResult & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558424)

<a id="sym-558187"></a>

## UFindSessionsCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 51 · prototype

```
void UFindSessionsCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558419)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558188"></a>

## UFindSessionsCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindSessionsCallbackProxy.h, строка 56 · prototype

```
void UFindSessionsCallbackProxy::OnCompleted(bool bSuccess)
```

[Разбор связанной реализации](symbols-0559.md#sym-558420)

Комментарий исходника

```
Internal callback when the session search completes, calls out to the public success/failure callbacks
```

<a id="sym-558189"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnlineTurnBasedMatchResult,FString,MatchID)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineTurnBasedMatchResult,FString,MatchID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558190"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::FFindTurnBasedMatchCallbackProxyMatchmakerDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 22 · prototype

```
FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::FFindTurnBasedMatchCallbackProxyMatchmakerDelegate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558429)

<a id="sym-558191"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::~FFindTurnBasedMatchCallbackProxyMatchmakerDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 23 · prototype

```
FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::~FFindTurnBasedMatchCallbackProxyMatchmakerDelegate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558430)

<a id="sym-558192"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerCancelled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 25 · prototype

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerCancelled()
```

[Разбор связанной реализации](symbols-0559.md#sym-558431)

<a id="sym-558193"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerFailed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 26 · prototype

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerFailed()
```

[Разбор связанной реализации](symbols-0559.md#sym-558432)

<a id="sym-558194"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchFound

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 27 · prototype

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchFound(FTurnBasedMatchRef Match)
```

[Разбор связанной реализации](symbols-0559.md#sym-558433)

<a id="sym-558195"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::SetFindTurnBasedMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 29 · function

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::SetFindTurnBasedMatchCallbackProxy(UFindTurnBasedMatchCallbackProxy * InFindTurnBasedMatchCallbackProxy)
```

Выполняет присваивание FindTurnBasedMatchCallbackProxy из InFindTurnBasedMatchCallbackProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в FindTurnBasedMatchCallbackProxy значение InFindTurnBasedMatchCallbackProxy
```

<a id="sym-558196"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::SetTurnBasedInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 30 · function

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::SetTurnBasedInterface(IOnlineTurnBasedPtr InTurnBasedInterface)
```

Выполняет присваивание TurnBasedInterface из InTurnBasedInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в TurnBasedInterface значение InTurnBasedInterface
```

<a id="sym-558197"></a>

## UFindTurnBasedMatchCallbackProxy::~UFindTurnBasedMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 41 · prototype

```
UFindTurnBasedMatchCallbackProxy::~UFindTurnBasedMatchCallbackProxy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558426)

<a id="sym-558198"></a>

## UFindTurnBasedMatchCallbackProxy::FindTurnBasedMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 53 · prototype

```
UFindTurnBasedMatchCallbackProxy * UFindTurnBasedMatchCallbackProxy::FindTurnBasedMatch(UObject * WorldContextObject,class APlayerController * PlayerController,TScriptInterface<ITurnBasedMatchInterface> MatchActor,int32 MinPlayers,int32 MaxPlayers,int32 PlayerGroup,bool ShowExistingMatches)
```

[Разбор связанной реализации](symbols-0559.md#sym-558427)

Комментарий исходника

```
Use the platform matchmaking service (like Game Center) to find a match.
```

<a id="sym-558199"></a>

## UFindTurnBasedMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 56 · prototype

```
void UFindTurnBasedMatchCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558428)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558200"></a>

## UFindTurnBasedMatchCallbackProxy::GetTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/FindTurnBasedMatchCallbackProxy.h, строка 59 · function

```
UTurnBasedMatchInterface * UFindTurnBasedMatchCallbackProxy::GetTurnBasedMatchInterfaceObject()
```

AST · строки 59–59

```
59 Возвращает TurnBasedMatchInterface
```

<a id="sym-558201"></a>

## FInAppPurchaseProductInfo2::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 15 · prototype

```
FInAppPurchaseProductInfo2::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558202"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 66 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FInAppPurchaseResult2,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseReceiptInfo2> &,InAppPurchaseReceipts)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FInAppPurchaseResult2,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseReceiptInfo2> &,InAppPurchaseReceipts). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-558203"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 83 · prototype

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchase(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

[Разбор связанной реализации](symbols-0559.md#sym-558444)

Комментарий исходника

```
Kicks off a transaction for the provided product identifier
```

<a id="sym-558204"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseUnprocessedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 86 · prototype

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseUnprocessedPurchases(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558445)

<a id="sym-558205"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseQueryOwned

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 89 · prototype

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseQueryOwned(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558446)

<a id="sym-558206"></a>

## UInAppPurchaseCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 94 · prototype

```
void UInAppPurchaseCallbackProxy2::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558443)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-558207"></a>

## UInAppPurchaseCallbackProxy2::OnInAppPurchaseComplete_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 100 · prototype

```
void UInAppPurchaseCallbackProxy2::OnInAppPurchaseComplete_Delayed()
```

[Разбор связанной реализации](symbols-0559.md#sym-558442)

Комментарий исходника

```
Called by the InAppPurchase system when the transaction has finished
```

<a id="sym-558208"></a>

## UInAppPurchaseCallbackProxy2::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 101 · prototype

```
void UInAppPurchaseCallbackProxy2::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

[Разбор связанной реализации](symbols-0559.md#sym-558438)

<a id="sym-558209"></a>

## UInAppPurchaseCallbackProxy2::OnPurchaseComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 102 · prototype

```
void UInAppPurchaseCallbackProxy2::OnPurchaseComplete()
```

[Разбор связанной реализации](symbols-0559.md#sym-558439)

<a id="sym-558210"></a>

## UInAppPurchaseCallbackProxy2::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 103 · prototype

```
void UInAppPurchaseCallbackProxy2::OnQueryReceiptsComplete(const FOnlineError & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558441)

<a id="sym-558211"></a>

## UInAppPurchaseCallbackProxy2::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 106 · prototype

```
void UInAppPurchaseCallbackProxy2::Trigger(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

[Разбор связанной реализации](symbols-0559.md#sym-558435)

Комментарий исходника

```
Triggers the In-App Purchase Transaction for the specifed user; the Purchase Request object must already be set up
```

<a id="sym-558212"></a>

## UInAppPurchaseCallbackProxy2::TriggerGetUnprocessedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 108 · prototype

```
void UInAppPurchaseCallbackProxy2::TriggerGetUnprocessedPurchases(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558436)

Комментарий исходника

```
Triggers the In-App Purchase processing for unprocessed receipts
```

<a id="sym-558213"></a>

## UInAppPurchaseCallbackProxy2::TriggerGetOwnedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCallbackProxy2.h, строка 110 · prototype

```
void UInAppPurchaseCallbackProxy2::TriggerGetOwnedPurchases(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558437)

Комментарий исходника

```
Triggers the In-App Purchase processing for unprocessed receipts
```

<a id="sym-558214"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnlineProxyInAppCheckoutResult,EInAppPurchaseStatus,PurchaseStatus,const FInAppPurchaseReceiptInfo2 &,InAppPurchaseReceipt)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineProxyInAppCheckoutResult,EInAppPurchaseStatus,PurchaseStatus,const FInAppPurchaseReceiptInfo2 &,InAppPurchaseReceipt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-558215"></a>

## UInAppPurchaseCheckoutCallbackProxy::CreateProxyObjectForInAppPurchaseCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 27 · prototype

```
UInAppPurchaseCheckoutCallbackProxy * UInAppPurchaseCheckoutCallbackProxy::CreateProxyObjectForInAppPurchaseCheckout(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

[Разбор связанной реализации](symbols-0559.md#sym-558453)

Комментарий исходника

```
Kicks off a transaction for the provided product identifier
```

<a id="sym-558216"></a>

## UInAppPurchaseCheckoutCallbackProxy::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 32 · prototype

```
void UInAppPurchaseCheckoutCallbackProxy::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

[Разбор связанной реализации](symbols-0559.md#sym-558450)

Комментарий исходника

```
Called by the InAppPurchase system when the transaction has finished
```

<a id="sym-558217"></a>

## UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 33 · prototype

```
void UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete()
```

[Разбор связанной реализации](symbols-0559.md#sym-558451)

<a id="sym-558218"></a>

## UInAppPurchaseCheckoutCallbackProxy::TriggerCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 36 · prototype

```
void UInAppPurchaseCheckoutCallbackProxy::TriggerCheckout(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

[Разбор связанной реализации](symbols-0559.md#sym-558449)

Комментарий исходника

```
Triggers the In-App Purchase Transaction for the specifed user; the Purchase Request object must already be set up
```

<a id="sym-558219"></a>

## UInAppPurchaseCheckoutCallbackProxy::ClearPreviousResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseCheckoutCallbackProxy.h, строка 38 · prototype

```
void UInAppPurchaseCheckoutCallbackProxy::ClearPreviousResult()
```

[Разбор связанной реализации](symbols-0559.md#sym-558448)

<a id="sym-558220"></a>

## FInAppPurchaseProductRequest2::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseDataTypes.h, строка 15 · prototype

```
FInAppPurchaseProductRequest2::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558221"></a>

## PurchaseStatusFromOnlineError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseDataTypes.h, строка 45 · prototype

```
EInAppPurchaseStatus PurchaseStatusFromOnlineError(const FOnlineError & OnlineError)
```

[Разбор связанной реализации](symbols-0559.md#sym-558454)

<a id="sym-558222"></a>

## FInAppPurchaseReceiptInfo2::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseDataTypes.h, строка 53 · prototype

```
FInAppPurchaseReceiptInfo2::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558223"></a>

## UInAppPurchaseFinalizeProxy::CreateProxyObjectForInAppPurchaseFinalize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseFinalizeProxy.h, строка 16 · prototype

```
UInAppPurchaseFinalizeProxy * UInAppPurchaseFinalizeProxy::CreateProxyObjectForInAppPurchaseFinalize(const FInAppPurchaseReceiptInfo2 & InAppPurchaseReceipt,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558457)

Комментарий исходника

```
Finalizes a transaction for the provided transaction identifier
```

<a id="sym-558224"></a>

## UInAppPurchaseFinalizeProxy::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseFinalizeProxy.h, строка 21 · prototype

```
void UInAppPurchaseFinalizeProxy::Trigger(const FInAppPurchaseReceiptInfo2 & InAppPurchaseReceipt,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558456)

Комментарий исходника

```
Triggers the In-App Purchase Finalize Transaction for the specifed user
```

<a id="sym-558225"></a>

## FOnlineProxyStoreOffer::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 26 · prototype

```
FOnlineProxyStoreOffer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558226"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 73 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInAppPurchaseQuery2Result,const TArray<FOnlineProxyStoreOffer> &,InAppOfferInformation)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FInAppPurchaseQuery2Result,const TArray<FOnlineProxyStoreOffer> &,InAppOfferInformation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558227"></a>

## UInAppPurchaseQueryCallbackProxy2::CreateProxyObjectForInAppPurchaseQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 90 · prototype

```
UInAppPurchaseQueryCallbackProxy2 * UInAppPurchaseQueryCallbackProxy2::CreateProxyObjectForInAppPurchaseQuery(class APlayerController * PlayerController,const TArray<FString> & ProductIdentifiers)
```

[Разбор связанной реализации](symbols-0559.md#sym-558465)

Комментарий исходника

```
Queries a InAppPurchase for an integer value
```

<a id="sym-558228"></a>

## UInAppPurchaseQueryCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 94 · prototype

```
void UInAppPurchaseQueryCallbackProxy2::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558464)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-558229"></a>

## UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 99 · prototype

```
void UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead_Delayed()
```

[Разбор связанной реализации](symbols-0559.md#sym-558463)

Комментарий исходника

```
Called by the InAppPurchase system when the read is finished
```

<a id="sym-558230"></a>

## UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 100 · prototype

```
void UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead(bool bWasSuccessful,const TArray<FUniqueOfferId> & OfferIds,const FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558461)

<a id="sym-558231"></a>

## UInAppPurchaseQueryCallbackProxy2::CreateProxyProductInformation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 102 · prototype

```
void UInAppPurchaseQueryCallbackProxy2::CreateProxyProductInformation(TArray<FOnlineStoreOfferRef> & SourceArray,TArray<FOnlineProxyStoreOffer> & TargetArray)
```

[Разбор связанной реализации](symbols-0559.md#sym-558460)

<a id="sym-558232"></a>

## UInAppPurchaseQueryCallbackProxy2::TriggerQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseQueryCallbackProxy2.h, строка 105 · prototype

```
void UInAppPurchaseQueryCallbackProxy2::TriggerQuery(class APlayerController * PlayerController,const TArray<FString> & ProductIdentifiers)
```

[Разбор связанной реализации](symbols-0559.md#sym-558459)

Комментарий исходника

```
Triggers the query for a specifed user
```

<a id="sym-558233"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 9 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnlineProxyInAppReceiptsResult,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseReceiptInfo2> &,InAppPurchaseReceipts)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineProxyInAppReceiptsResult,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseReceiptInfo2> &,InAppPurchaseReceipts). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-558234"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseGetKnownReceipts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 25 · prototype

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseGetKnownReceipts(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558473)

<a id="sym-558235"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseQueryOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 28 · prototype

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseQueryOwnedProducts(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558474)

<a id="sym-558236"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseRestoreOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 31 · prototype

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseRestoreOwnedProducts(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558475)

<a id="sym-558237"></a>

## UInAppPurchaseReceiptsCallbackProxy::ClearPreviousResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 33 · prototype

```
void UInAppPurchaseReceiptsCallbackProxy::ClearPreviousResult()
```

[Разбор связанной реализации](symbols-0559.md#sym-558467)

<a id="sym-558238"></a>

## UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 36 · prototype

```
void UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete()
```

[Разбор связанной реализации](symbols-0559.md#sym-558470)

Комментарий исходника

```
Called by the InAppPurchase system when the transaction has finished
```

<a id="sym-558239"></a>

## UInAppPurchaseReceiptsCallbackProxy::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 37 · prototype

```
void UInAppPurchaseReceiptsCallbackProxy::OnQueryReceiptsComplete(const FOnlineError & Resul,FUniqueNetIdWeakPtr PurchasingPlayerWeak)
```

[Разбор связанной реализации](symbols-0559.md#sym-558472)

<a id="sym-558240"></a>

## UInAppPurchaseReceiptsCallbackProxy::TriggerGetKnownReceipts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 40 · prototype

```
void UInAppPurchaseReceiptsCallbackProxy::TriggerGetKnownReceipts(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558468)

Комментарий исходника

```
Triggers the In-App Purchase processing for unprocessed receipts
```

<a id="sym-558241"></a>

## UInAppPurchaseReceiptsCallbackProxy::TriggerGetOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseReceiptsCallbackProxy.h, строка 42 · prototype

```
void UInAppPurchaseReceiptsCallbackProxy::TriggerGetOwnedProducts(APlayerController * PlayerController,bool bRestorePurchases)
```

[Разбор связанной реализации](symbols-0559.md#sym-558469)

Комментарий исходника

```
Triggers the In-App Purchase processing for unprocessed receipts
```

<a id="sym-558242"></a>

## FInAppPurchaseRestoreInfo2::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 18 · prototype

```
FInAppPurchaseRestoreInfo2::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-558243"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FInAppPurchaseRestoreResult2,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseRestoreInfo2> &,InAppPurchaseRestoreInfo)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FInAppPurchaseRestoreResult2,EInAppPurchaseStatus,PurchaseStatus,const TArray<FInAppPurchaseRestoreInfo2> &,InAppPurchaseRestoreInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-558244"></a>

## UInAppPurchaseRestoreCallbackProxy2::CreateProxyObjectForInAppPurchaseRestore

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 50 · prototype

```
UInAppPurchaseRestoreCallbackProxy2 * UInAppPurchaseRestoreCallbackProxy2::CreateProxyObjectForInAppPurchaseRestore(const TArray<FInAppPurchaseProductRequest2> & ConsumableProductFlags,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558483)

Комментарий исходника

```
Kicks off a transaction for the provided product identifier
```

<a id="sym-558245"></a>

## UInAppPurchaseRestoreCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 55 · prototype

```
void UInAppPurchaseRestoreCallbackProxy2::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558482)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-558246"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 61 · prototype

```
void UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete_Delayed()
```

[Разбор связанной реализации](symbols-0559.md#sym-558481)

Комментарий исходника

```
Called by the InAppPurchase system when the transaction has finished
```

<a id="sym-558247"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 62 · prototype

```
void UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete()
```

[Разбор связанной реализации](symbols-0559.md#sym-558479)

<a id="sym-558248"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 64 · prototype

```
void UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete(const FOnlineError & Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558478)

<a id="sym-558249"></a>

## UInAppPurchaseRestoreCallbackProxy2::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/InAppPurchaseRestoreCallbackProxy2.h, строка 67 · prototype

```
void UInAppPurchaseRestoreCallbackProxy2::Trigger(const TArray<FInAppPurchaseProductRequest2> & ConsumableProductFlags,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558477)

Комментарий исходника

```
Triggers the In-App Purchase Restore Transaction for the specifed user
```

<a id="sym-558250"></a>

## UIpConnection::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 35 · prototype

```
UE_API void UIpConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0559.md#sym-558485)

Комментарий исходника

```
~ Begin NetConnection Interface
```

<a id="sym-558251"></a>

## UIpConnection::InitRemoteConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 36 · prototype

```
UE_API void UIpConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0559.md#sym-558487)

<a id="sym-558252"></a>

## UIpConnection::InitLocalConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 37 · prototype

```
UE_API void UIpConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0559.md#sym-558486)

<a id="sym-558253"></a>

## UIpConnection::LowLevelSend

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 38 · prototype

```
UE_API void UIpConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0559.md#sym-558496)

<a id="sym-558254"></a>

## UIpConnection::LowLevelGetRemoteAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 39 · prototype

```
UE_API FString UIpConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

[Разбор связанной реализации](symbols-0559.md#sym-558506)

<a id="sym-558255"></a>

## UIpConnection::LowLevelDescribe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 40 · prototype

```
UE_API FString UIpConnection::LowLevelDescribe()
```

[Разбор связанной реализации](symbols-0559.md#sym-558507)

<a id="sym-558256"></a>

## UIpConnection::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 41 · prototype

```
UE_API void UIpConnection::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0559.md#sym-558488)

<a id="sym-558257"></a>

## UIpConnection::CleanUp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 42 · prototype

```
UE_API void UIpConnection::CleanUp()
```

[Разбор связанной реализации](symbols-0559.md#sym-558489)

<a id="sym-558258"></a>

## UIpConnection::ReceivedRawPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 43 · prototype

```
UE_API void UIpConnection::ReceivedRawPacket(void * Data,int32 Count)
```

[Разбор связанной реализации](symbols-0559.md#sym-558501)

<a id="sym-558259"></a>

## UIpConnection::GetTimeoutValue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 44 · prototype

```
UE_API float UIpConnection::GetTimeoutValue()
```

[Разбор связанной реализации](symbols-0559.md#sym-558502)

<a id="sym-558260"></a>

## UIpConnection::WaitForSendTasks

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 51 · prototype

```
UE_API void UIpConnection::WaitForSendTasks()
```

[Разбор связанной реализации](symbols-0559.md#sym-558495)

Комментарий исходника

```
If CVarNetIpConnectionUseSendTasks is true, blocks until there are no outstanding send tasks.
Since these tasks need to access the socket, this is called before the net driver closes the socket.
```

<a id="sym-558261"></a>

## UIpConnection::GetSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 58 · function

```
FSocket * UIpConnection::GetSocket() const
```

Возвращает результат SocketPrivate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает SocketPrivate.Get()
```

<a id="sym-558262"></a>

## UIpConnection::SendToRemote

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 121 · prototype

```
UE_API void UIpConnection::SendToRemote(uint8 * Data,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0559.md#sym-558499)

Комментарий исходника

```
Performs the work of LowLevelSend once we have confirmed that we want to send data to remote.
```

<a id="sym-558263"></a>

## UIpConnection::SetSocket_Local

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 124 · prototype

```
UE_API void UIpConnection::SetSocket_Local(const TSharedPtr<FSocket> & InSocket)
```

[Разбор связанной реализации](symbols-0559.md#sym-558491)

Комментарий исходника

```
Sets the local socket pointer, and safely cleans up any references to old sockets
```

<a id="sym-558264"></a>

## UIpConnection::SafeDeferredSocketCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 127 · prototype

```
UE_API void UIpConnection::SafeDeferredSocketCleanup(const TSharedPtr<FSocket> & InSocket)
```

[Разбор связанной реализации](symbols-0559.md#sym-558492)

Комментарий исходника

```
Safe/non-blocking cleanup of a shared socket, which may be in use by async sends, or may be at risk of triggering ICMP unreachable errors
```

<a id="sym-558265"></a>

## UIpConnection::HandleSocketSendResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 130 · prototype

```
UE_API void UIpConnection::HandleSocketSendResult(const FSocketSendResult & Result,ISocketSubsystem * SocketSubsystem)
```

[Разбор связанной реализации](symbols-0559.md#sym-558503)

Комментарий исходника

```
Handles any SendTo errors on the game thread.
```

<a id="sym-558266"></a>

## UIpConnection::HandleSocketRecvError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 133 · prototype

```
UE_API void UIpConnection::HandleSocketRecvError(class UNetDriver * NetDriver,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0559.md#sym-558504)

Комментарий исходника

```
Notifies us that we've encountered an error while receiving a packet.
```

<a id="sym-558267"></a>

## UIpConnection::TryConsumeAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 139 · prototype

```
UE_API bool UIpConnection::TryConsumeAddressResolution(const TCHAR * LogSuffix=TEXT (""))
```

[Разбор связанной реализации](symbols-0559.md#sym-558490)

Комментарий исходника

```
If address resolution has results ready, assigns the resolved socket and RemoteAddr. Returns true if socket was assigned.
```

<a id="sym-558268"></a>

## UIpConnection::DisableAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 145 · prototype

```
UE_API void UIpConnection::DisableAddressResolution()
```

[Разбор связанной реализации](symbols-0559.md#sym-558505)

Комментарий исходника

```
Disables address resolution by pushing the disabled flag into the status field.
```

<a id="sym-558269"></a>

## UIpConnection::HandleConnectionTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpConnection.h, строка 152 · prototype

```
UE_API void UIpConnection::HandleConnectionTimeout(const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558494)

Комментарий исходника

```
Handles a NetConnection timeout. Overridden in order to handle parsing multiple GAI results during resolution.

@param ErrorStr A string containing the current error message for either usage or writing into.
```

<a id="sym-558270"></a>

## UE::Net::LexToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 54 · prototype

```
const TCHAR * UE::Net::LexToString(ERecreateSocketResult Value)
```

[Разбор связанной реализации](symbols-0559.md#sym-558512)

<a id="sym-558271"></a>

## UIpNetDriver::UIpNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 92 · prototype

```
UE_API UIpNetDriver::UIpNetDriver(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0559.md#sym-558527)

Комментарий исходника

```
Base constructor
```

<a id="sym-558272"></a>

## UIpNetDriver::IsAvailable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 95 · prototype

```
UE_API bool UIpNetDriver::IsAvailable() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558528)

Комментарий исходника

```
~ Begin UNetDriver Interface.
```

<a id="sym-558273"></a>

## UIpNetDriver::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 96 · prototype

```
UE_API bool UIpNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558535)

<a id="sym-558274"></a>

## UIpNetDriver::InitConnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 97 · prototype

```
UE_API bool UIpNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558537)

<a id="sym-558275"></a>

## UIpNetDriver::InitListen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 98 · prototype

```
UE_API bool UIpNetDriver::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558538)

<a id="sym-558276"></a>

## UIpNetDriver::TickDispatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 99 · prototype

```
UE_API void UIpNetDriver::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0559.md#sym-558539)

<a id="sym-558277"></a>

## UIpNetDriver::LowLevelSend

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 100 · prototype

```
UE_API void UIpNetDriver::LowLevelSend(TSharedPtr<const FInternetAddr> Address,void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0559.md#sym-558544)

<a id="sym-558278"></a>

## UIpNetDriver::LowLevelGetNetworkNumber

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 101 · prototype

```
UE_API FString UIpNetDriver::LowLevelGetNetworkNumber()
```

[Разбор связанной реализации](symbols-0559.md#sym-558545)

<a id="sym-558279"></a>

## UIpNetDriver::LowLevelDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 102 · prototype

```
UE_API void UIpNetDriver::LowLevelDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558546)

<a id="sym-558280"></a>

## UIpNetDriver::GetSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 103 · prototype

```
UE_API class ISocketSubsystem * UIpNetDriver::GetSocketSubsystem()
```

[Разбор связанной реализации](symbols-0559.md#sym-558529)

<a id="sym-558281"></a>

## UIpNetDriver::IsNetResourceValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 104 · function

```
bool UIpNetDriver::IsNetResourceValid(void)
```

AST · строки 104–107

```
106 Возвращает GetSocket() != nullptr
```

<a id="sym-558282"></a>

## UIpNetDriver::ProcessConnectionlessPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 118 · prototype

```
UE_API UNetConnection * UIpNetDriver::ProcessConnectionlessPacket(FReceivedPacketView & PacketRef,const FPacketBufferView & WorkingBuffer)
```

[Разбор связанной реализации](symbols-0559.md#sym-558542)

Комментарий исходника

```
Process packets not associated with a NetConnection, performing handshaking and NetConnection creation or remapping as necessary.

@param PacketRef			A view of the received packet (may output a new packet view, possibly using WorkingBuffer)
@param WorkingBuffer		A buffer for storing processed packet data (may be the buffer the input ReceivedPacketRef points to)
@return					If a new NetConnection is created, returns the net connection
```

<a id="sym-558283"></a>

## UIpNetDriver::ClearSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 121 · prototype

```
UE_API void UIpNetDriver::ClearSockets()
```

[Разбор связанной реализации](symbols-0559.md#sym-558534)

Комментарий исходника

```
Clears all references to sockets held by this net driver.
```

<a id="sym-558284"></a>

## UIpNetDriver::GetSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 132 · prototype

```
UE_API FSocket * UIpNetDriver::GetSocket()
```

[Разбор связанной реализации](symbols-0559.md#sym-558541)

Комментарий исходника

```
Returns the current FSocket to be used with this NetDriver. This is useful in the cases of resolution as it will always point to the Socket that's currently being
used with the current resolution attempt.

@return a pointer to the socket to use.
```

<a id="sym-558285"></a>

## UIpNetDriver::SetSocketAndLocalAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 140 · prototype

```
UE_API void UIpNetDriver::SetSocketAndLocalAddress(const TSharedPtr<FSocket> & SharedSocket)
```

[Разбор связанной реализации](symbols-0559.md#sym-558533)

Комментарий исходника

```
Set the current NetDriver's Socket/LocalAddr to the given socket (typically after Net Address Resolution).
This will automatically pass the socket back through all NetConnection's, and trigger safe/deferred cleanup of the old socket.

@param NewSocket	The socket pointer to set this NetDriver's socket to
```

<a id="sym-558286"></a>

## UIpNetDriver::GetClientPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 149 · prototype

```
UE_API int UIpNetDriver::GetClientPort()
```

[Разбор связанной реализации](symbols-0559.md#sym-558531)

Комментарий исходника

```
Returns the port number to use when a client is creating a socket.
Platforms that can't use the default of 0 (system-selected port) may override
this function.

@return The port number to use for client sockets. Base implementation returns 0.
```

<a id="sym-558287"></a>

## UIpNetDriver::RecreateSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 161 · prototype

```
UE_API UE::Net::ERecreateSocketResult UIpNetDriver::RecreateSocket(int32 OverridePort=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0559.md#sym-558558)

Комментарий исходника

```
Creates a new Socket for the NetDriver/NetConnection's, based on the address/binding of the existing socket, with a new ephemeral port.
Used to attempt recovery for 'half-broken' connections, where (for whatever reason) only one side of the connection is receiving packets.

Also usable to test the 'restart handshake' feature, using the 'net RecreateSocket' command.

@param OverridePort		optional port number to use with the new socket, otherwise falls back to GetClientPort()

@return	Returns the action taken (e.g. successfully kicked off recreation, or whether this failed or is already in progress etc.)
```

<a id="sym-558288"></a>

## UIpNetDriver::GetLastRecreateSocketTime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 164 · function

```
double UIpNetDriver::GetLastRecreateSocketTime() const
```

AST · строки 164–167

```
166 Возвращает LastRecreateSocketTime
```

<a id="sym-558289"></a>

## UIpNetDriver::CreateSocketForProtocol

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 176 · prototype

```
UE_API FUniqueSocket UIpNetDriver::CreateSocketForProtocol(const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558530)

Комментарий исходника

```
Creates a socket set up for communication using the given protocol. This allows for explicit creation instead of inferring type for you.

@param ProtocolType	an FName that represents the protocol to allocate the new socket under. Typically set to None or a value in FNetworkProtocolTypes
@return				an FSocket if creation succeeded, nullptr if creation failed.
```

<a id="sym-558290"></a>

## UIpNetDriver::CreateAndBindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 190 · prototype

```
UE_API FUniqueSocket UIpNetDriver::CreateAndBindSocket(TSharedRef<FInternetAddr> BindAddr,int32 Port,bool bReuseAddressAndPort,int32 DesiredRecvSize,int32 DesiredSendSize,FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558532)

Комментарий исходника

```
Creates, initializes and binds a socket using the given bind address information.

@param BindAddr				the address to bind the new socket to, will also create the socket using the address protocol using CreateSocketForProtocol
@param Port					the port number to use with the given bind address.
@param bReuseAddressAndPort	if true, will set the socket to be bound even if the address is in use
@param DesiredRecvSize		the max size of the recv buffer for the socket
@param DesiredSendSize		the max size of the sending buffer for the socket
@param Error					a string reference that will be populated with any error messages should an error occur

@return if the socket could be created and bound with all the appropriate options, a pointer to the new socket is given, otherwise null
```

<a id="sym-558291"></a>

## UIpNetDriver::SetSupportsRecreateSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 194 · function

```
void UIpNetDriver::SetSupportsRecreateSocket(bool bInSupportsRecreateSocket)
```

Выполняет присваивание bSupportsRecreateSocket из bInSupportsRecreateSocket. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в bSupportsRecreateSocket значение bInSupportsRecreateSocket
```

<a id="sym-558292"></a>

## UIpNetDriver::Exec

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 202 · prototype

```
UE_API bool UIpNetDriver::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-0559.md#sym-558551)

<a id="sym-558293"></a>

## UIpNetDriver::HandleSocketsCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 209 · prototype

```
UE_API bool UIpNetDriver::HandleSocketsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0559.md#sym-558547)

<a id="sym-558294"></a>

## UIpNetDriver::HandlePauseReceiveCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 210 · prototype

```
UE_API bool UIpNetDriver::HandlePauseReceiveCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0559.md#sym-558548)

<a id="sym-558295"></a>

## UIpNetDriver::HandleRecreateSocketCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 211 · prototype

```
UE_API bool UIpNetDriver::HandleRecreateSocketCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0559.md#sym-558549)

<a id="sym-558296"></a>

## UIpNetDriver::TestSuddenPortChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 220 · prototype

```
UE_API void UIpNetDriver::TestSuddenPortChange(uint32 NumConnections)
```

[Разбор связанной реализации](symbols-0559.md#sym-558550)

Комментарий исходника

```
Tests a scenario where a connected client suddenly starts sending traffic on a different port (can happen
due to a rare router bug.

@param NumConnections - number of connections to test sending traffic on a different port.
```

<a id="sym-558297"></a>

## UIpNetDriver::GetServerConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 225 · prototype

```
UE_API class UIpConnection * UIpNetDriver::GetServerConnection()
```

[Разбор связанной реализации](symbols-0559.md#sym-558552)

Комментарий исходника

```
@return IP connection to server
```

<a id="sym-558298"></a>

## UIpNetDriver::GetResolutionTimeoutValue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 228 · function

```
float UIpNetDriver::GetResolutionTimeoutValue() const
```

AST · строки 228–228

```
228 Возвращает ResolutionConnectionTimeout
```

<a id="sym-558299"></a>

## UIpNetDriver::IsRecvFailBlocking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 234 · function

```
bool UIpNetDriver::IsRecvFailBlocking(ESocketErrors Error)
```

AST · строки 234–238

```
237 Возвращает Error == SE_NO_ERROR || Error == SE_EWOULDBLOCK || Error == SE_ECONNABORTED || Error == SE_ENETDOWN
```

<a id="sym-558300"></a>

## UIpNetDriver::TrackAndLogNewIP

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 245 · prototype

```
UE_API void UIpNetDriver::TrackAndLogNewIP(const FInternetAddr & InAddr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558553)

Комментарий исходника

```
When a new pre-connection IP is encountered, do rate-limited logging/tracking for it.

@param InAddr	The IP address to log/track
```

<a id="sym-558301"></a>

## UIpNetDriver::RemoveFromNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 252 · prototype

```
UE_API void UIpNetDriver::RemoveFromNewIPTracking(const FInternetAddr & InAddr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558554)

Комментарий исходника

```
Removes an IP from new IP tracking, after successful connection.

@param InAddr	The IP address to remove from tracking
```

<a id="sym-558302"></a>

## UIpNetDriver::ResetNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 257 · prototype

```
UE_API void UIpNetDriver::ResetNewIPTracking()
```

[Разбор связанной реализации](symbols-0559.md#sym-558556)

Комментарий исходника

```
Resets new pre-connection IP tracking and timers.
```

<a id="sym-558303"></a>

## UIpNetDriver::TickNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 264 · prototype

```
UE_API void UIpNetDriver::TickNewIPTracking(float DeltaTime)
```

[Разбор связанной реализации](symbols-0559.md#sym-558557)

Комментарий исходника

```
When new pre-connection IP tracking is enabled, ticks the tracking

@param DeltaTime		The time since the last global tick
```

<a id="sym-558304"></a>

## UIpNetDriver::GetSocketState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 281 · function

```
ESocketState UIpNetDriver::GetSocketState() const
```

AST · строки 281–284

```
283 Возвращает SocketState
```

<a id="sym-558305"></a>

## UIpNetDriver::OnRecreateSocketComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 289 · prototype

```
UE_API void UIpNetDriver::OnRecreateSocketComplete()
```

[Разбор связанной реализации](symbols-0559.md#sym-558560)

Комментарий исходника

```
Triggered when socket recreation completes (which may occur after a delay, due to e.g. updating the Receive Thread socket)
```

<a id="sym-558306"></a>

## UIpNetDriver::SetSocket_Internal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 297 · prototype

```
UE_API void UIpNetDriver::SetSocket_Internal(const TSharedPtr<FSocket> & InSocket,UE::Net::Private::FSetSocketComplete InSetCallback=nullptr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558561)

Комментарий исходника

```
Internal function for setting a socket and propagating it to all NetConnection's and the Receive Thread etc..

@param InSocket			The new socket
@param InSetCallback		Callback triggered when the new socket is fully set
```

<a id="sym-558307"></a>

## UIpNetDriver::DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 303 · prototype

```
UIpNetDriver::DECLARE_MULTICAST_DELEGATE(FOnNetworkProcessingCausingSlowFrame)
```

Явное объявление · строки 303–303

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetworkProcessingCausingSlowFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-558308"></a>

## UIpNetDriver::FReceivedPacket::FReceivedPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 350 · function

```
UIpNetDriver::FReceivedPacket::FReceivedPacket()
```

AST · строки 350–354

```
351 Инициализирует — : Error(SE_NO_ERROR) , PlatformTimeSeconds(0.0)
353 Пустое тело функции.
```

<a id="sym-558309"></a>

## UIpNetDriver::FReceiveThreadRunnable::FReceiveThreadRunnable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 361 · prototype

```
UIpNetDriver::FReceiveThreadRunnable::FReceiveThreadRunnable(UIpNetDriver * InOwningNetDriver)
```

[Разбор связанной реализации](symbols-0559.md#sym-558562)

<a id="sym-558310"></a>

## UIpNetDriver::FReceiveThreadRunnable::Run

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 363 · prototype

```
uint32 UIpNetDriver::FReceiveThreadRunnable::Run()
```

[Разбор связанной реализации](symbols-0559.md#sym-558564)

<a id="sym-558311"></a>

## UIpNetDriver::FReceiveThreadRunnable::PumpOwnerEventQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 368 · prototype

```
void UIpNetDriver::FReceiveThreadRunnable::PumpOwnerEventQueue()
```

[Разбор связанной реализации](symbols-0559.md#sym-558565)

Комментарий исходника

```
Execute commands in OwnerEventQueue on the Game Thread
```

<a id="sym-558312"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 376 · prototype

```
void UIpNetDriver::FReceiveThreadRunnable::SetSocket(const TSharedPtr<FSocket> & InGameThreadSocket,UE::Net::Private::FSetSocketComplete InGameThreadSetCallback=nullptr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558567)

Комментарий исходника

```
Sets the socket for the Receive Thread, and triggers a callback (if specified) on the Game Thread when this is complete.

@param InGameThreadSocket		The socket specified by the Game Thread
@param InGameThreadSetCallback	The callback to trigger on the Game Thread when the socket is set
```

<a id="sym-558313"></a>

## UIpNetDriver::FReceiveThreadRunnable::DispatchPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 386 · prototype

```
bool UIpNetDriver::FReceiveThreadRunnable::DispatchPacket(FReceivedPacket && IncomingPacket,int32 NbBytesRead)
```

[Разбор связанной реализации](symbols-0559.md#sym-558563)

<a id="sym-558314"></a>

## UIpNetDriver::FReceiveThreadRunnable::PumpCommandQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 391 · prototype

```
void UIpNetDriver::FReceiveThreadRunnable::PumpCommandQueue()
```

[Разбор связанной реализации](symbols-0559.md#sym-558566)

Комментарий исходника

```
Execute commands in CommandQueue on the Receive Thread
```

<a id="sym-558315"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 394 · prototype

```
void UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl(const TSharedPtr<FSocket> & InGameThreadSocket,UE::Net::Private::FSetSocketComplete InGameThreadSetCallback=nullptr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558569)

Комментарий исходника

```
Receive Thread implementation for 'SetSocket'
```

<a id="sym-558316"></a>

## UIpNetDriver::FReceiveThreadRunnable::ClearSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/IpNetDriver.h, строка 399 · prototype

```
void UIpNetDriver::FReceiveThreadRunnable::ClearSocket()
```

[Разбор связанной реализации](symbols-0559.md#sym-558571)

Комментарий исходника

```
Clears the Receive Thread socket, and resets the shared socket pointer on the Game Thread.
```

<a id="sym-558317"></a>

## UJoinSessionCallbackProxy::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/JoinSessionCallbackProxy.h, строка 28 · prototype

```
UJoinSessionCallbackProxy * UJoinSessionCallbackProxy::JoinSession(UObject * WorldContextObject,class APlayerController * PlayerController,const FBlueprintSessionResult & SearchResult)
```

[Разбор связанной реализации](symbols-0559.md#sym-558574)

Комментарий исходника

```
Joins a remote session with the default online subsystem
```

<a id="sym-558318"></a>

## UJoinSessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/JoinSessionCallbackProxy.h, строка 31 · prototype

```
void UJoinSessionCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558575)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558319"></a>

## UJoinSessionCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/JoinSessionCallbackProxy.h, строка 36 · prototype

```
void UJoinSessionCallbackProxy::OnCompleted(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558576)

Комментарий исходника

```
Internal callback when the join completes, calls out to the public success/failure callbacks
```

<a id="sym-558320"></a>

## ULeaderboardBlueprintLibrary::WriteLeaderboardInteger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardBlueprintLibrary.h, строка 22 · prototype

```
UE_API bool ULeaderboardBlueprintLibrary::WriteLeaderboardInteger(APlayerController * PlayerController,FName StatName,int32 StatValue)
```

[Разбор связанной реализации](symbols-0559.md#sym-558579)

Комментарий исходника

```
Writes an integer value to the specified leaderboard
```

<a id="sym-558321"></a>

## ULeaderboardBlueprintLibrary::WriteLeaderboardObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardBlueprintLibrary.h, строка 25 · prototype

```
bool ULeaderboardBlueprintLibrary::WriteLeaderboardObject(APlayerController * PlayerController,class FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0559.md#sym-558578)

<a id="sym-558322"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 7 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLeaderboardFlushed,FName,SessionName)
```

Явное объявление · строки 7–7

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLeaderboardFlushed,FName,SessionName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558323"></a>

## ULeaderboardFlushCallbackProxy::CreateProxyObjectForFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 24 · prototype

```
ULeaderboardFlushCallbackProxy * ULeaderboardFlushCallbackProxy::CreateProxyObjectForFlush(class APlayerController * PlayerController,FName SessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558585)

Комментарий исходника

```
Called to perform the query internally
```

<a id="sym-558324"></a>

## ULeaderboardFlushCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 28 · prototype

```
void ULeaderboardFlushCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558584)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-558325"></a>

## ULeaderboardFlushCallbackProxy::OnFlushCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 33 · prototype

```
void ULeaderboardFlushCallbackProxy::OnFlushCompleted(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558582)

Комментарий исходника

```
Called by the leaderboard system when the flush is finished
```

<a id="sym-558326"></a>

## ULeaderboardFlushCallbackProxy::RemoveDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 36 · prototype

```
void ULeaderboardFlushCallbackProxy::RemoveDelegate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558583)

Комментарий исходника

```
Unregisters our delegate from the leaderboard system
```

<a id="sym-558327"></a>

## ULeaderboardFlushCallbackProxy::TriggerFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardFlushCallbackProxy.h, строка 39 · prototype

```
void ULeaderboardFlushCallbackProxy::TriggerFlush(class APlayerController * PlayerController,FName InSessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558581)

Комментарий исходника

```
Triggers the flush for the specified session
```

<a id="sym-558328"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 8 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FLeaderboardQueryResult,int32,LeaderboardValue)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FLeaderboardQueryResult,int32,LeaderboardValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558329"></a>

## ULeaderboardQueryCallbackProxy::CreateProxyObjectForIntQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 25 · prototype

```
ULeaderboardQueryCallbackProxy * ULeaderboardQueryCallbackProxy::CreateProxyObjectForIntQuery(class APlayerController * PlayerController,const FString & StatName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558592)

Комментарий исходника

```
Queries a leaderboard for an integer value
```

<a id="sym-558330"></a>

## ULeaderboardQueryCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 29 · prototype

```
void ULeaderboardQueryCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0559.md#sym-558591)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-558331"></a>

## ULeaderboardQueryCallbackProxy::OnStatsRead_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 34 · prototype

```
void ULeaderboardQueryCallbackProxy::OnStatsRead_Delayed()
```

[Разбор связанной реализации](symbols-0559.md#sym-558589)

Комментарий исходника

```
Called by the leaderboard system when the read is finished
```

<a id="sym-558332"></a>

## ULeaderboardQueryCallbackProxy::OnStatsRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 35 · prototype

```
void ULeaderboardQueryCallbackProxy::OnStatsRead(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558588)

<a id="sym-558333"></a>

## ULeaderboardQueryCallbackProxy::RemoveDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 38 · prototype

```
void ULeaderboardQueryCallbackProxy::RemoveDelegate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558590)

Комментарий исходника

```
Unregisters our delegate from the leaderboard system
```

<a id="sym-558334"></a>

## ULeaderboardQueryCallbackProxy::TriggerQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LeaderboardQueryCallbackProxy.h, строка 41 · prototype

```
void ULeaderboardQueryCallbackProxy::TriggerQuery(class APlayerController * PlayerController,const FString & InStatName,EOnlineKeyValuePairDataType::Type StatType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558587)

Комментарий исходника

```
Triggers the query for a specifed user; the ReadObject must already be set up
```

<a id="sym-558335"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LogoutCallbackProxy.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnlineLogoutResult,APlayerController *,PlayerController)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineLogoutResult,APlayerController *,PlayerController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558336"></a>

## ULogoutCallbackProxy::ULogoutCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LogoutCallbackProxy.h, строка 18 · prototype

```
ULogoutCallbackProxy::ULogoutCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0559.md#sym-558593)

<a id="sym-558337"></a>

## ULogoutCallbackProxy::Logout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LogoutCallbackProxy.h, строка 30 · prototype

```
ULogoutCallbackProxy * ULogoutCallbackProxy::Logout(UObject * WorldContextObject,class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0559.md#sym-558594)

Комментарий исходника

```
Logs out of the online service
```

<a id="sym-558338"></a>

## ULogoutCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LogoutCallbackProxy.h, строка 33 · prototype

```
void ULogoutCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0559.md#sym-558595)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-558339"></a>

## ULogoutCallbackProxy::OnLogoutCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/LogoutCallbackProxy.h, строка 38 · prototype

```
void ULogoutCallbackProxy::OnLogoutCompleted(int LocalUserNum,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558596)

Комментарий исходника

```
Internal callback when the login UI closes, calls out to the public success/failure callbacks
```

<a id="sym-558340"></a>

## UOnlineSessionClient::GetGameInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 63 · prototype

```
UE_API UGameInstance * UOnlineSessionClient::GetGameInstance() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558971)

Комментарий исходника

```
@return the current game instance
```

<a id="sym-558341"></a>

## UOnlineSessionClient::GetWorld

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 66 · prototype

```
UE_API UWorld * UOnlineSessionClient::GetWorld() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558972)

Комментарий исходника

```
@return the current game world
```

<a id="sym-558342"></a>

## UOnlineSessionClient::GetSessionInt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 68 · prototype

```
UE_API IOnlineSessionPtr UOnlineSessionClient::GetSessionInt()
```

[Разбор связанной реализации](symbols-0559.md#sym-558973)

<a id="sym-558343"></a>

## UOnlineSessionClient::HandleDisconnectInternal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 78 · prototype

```
UE_API bool UOnlineSessionClient::HandleDisconnectInternal(UWorld * World,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-0559.md#sym-558987)

Комментарий исходника

```
Chance for the session client to handle the disconnect

@param World world involved in disconnect (possibly NULL for pending travel)
@param NetDriver netdriver involved in disconnect

@return true if disconnect was handled, false for general engine handling
```

<a id="sym-558344"></a>

## UOnlineSessionClient::OnEndForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 86 · prototype

```
UE_API void UOnlineSessionClient::OnEndForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558977)

Комментарий исходника

```
Transition from ending a session to destroying a session

@param SessionName session that just ended
@param bWasSuccessful was the end session attempt successful
```

<a id="sym-558345"></a>

## UOnlineSessionClient::EndExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 94 · prototype

```
UE_API void UOnlineSessionClient::EndExistingSession(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558978)

Комментарий исходника

```
Ends an existing session of a given name

@param SessionName name of session to end
@param Delegate delegate to call at session end
```

<a id="sym-558346"></a>

## UOnlineSessionClient::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 102 · prototype

```
UE_API void UOnlineSessionClient::OnStartSessionComplete(FName InSessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558989)

Комментарий исходника

```
Delegate called when StartSession has completed 

@param InSessionName name of session involved
@param bWasSuccessful true if the call was successful, false otherwise
```

<a id="sym-558347"></a>

## UOnlineSessionClient::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 110 · prototype

```
UE_API void UOnlineSessionClient::OnEndSessionComplete(FName InSessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558991)

Комментарий исходника

```
Delegate called when EndSession has completed

@param InSessionName name of session involved
@param bWasSuccessful true if the call was successful, false otherwise
```

<a id="sym-558348"></a>

## UOnlineSessionClient::EndExistingSession_Impl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 120 · prototype

```
FDelegateHandle UOnlineSessionClient::EndExistingSession_Impl(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558979)

Комментарий исходника

```
Implementation of EndExistingSession

@param SessionName name of session to end
@param Delegate delegate to call at session end
@return Handle to the added delegate.
```

<a id="sym-558349"></a>

## UOnlineSessionClient::OnDestroyForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 129 · prototype

```
UE_API void UOnlineSessionClient::OnDestroyForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558980)

Комментарий исходника

```
Transition from destroying a session to joining a new one of the same name

@param SessionName name of session recently destroyed
@param bWasSuccessful was the destroy attempt successful
```

<a id="sym-558350"></a>

## UOnlineSessionClient::OnDestroyForMainMenuComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 137 · prototype

```
UE_API void UOnlineSessionClient::OnDestroyForMainMenuComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0559.md#sym-558981)

Комментарий исходника

```
Transition from destroying a session to returning to the main menu

@param SessionName name of session recently destroyed
@param bWasSuccessful was the destroy attempt successful
```

<a id="sym-558351"></a>

## UOnlineSessionClient::DestroyExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 145 · prototype

```
UE_API void UOnlineSessionClient::DestroyExistingSession(FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558982)

Комментарий исходника

```
Destroys an existing session of a given name

@param SessionName name of session to destroy
@param Delegate delegate to call at session destruction
```

<a id="sym-558352"></a>

## UOnlineSessionClient::DestroyExistingSession_Impl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 154 · prototype

```
UE_API void UOnlineSessionClient::DestroyExistingSession_Impl(FDelegateHandle & OutResult,FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558983)

Комментарий исходника

```
Implementation of DestroyExistingSession

@param OutResult Handle to the added delegate.
@param SessionName name of session to destroy
@param Delegate delegate to call at session destruction
```

<a id="sym-558353"></a>

## UOnlineSessionClient::OnSessionUserInviteAccepted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 166 · prototype

```
UE_API void UOnlineSessionClient::OnSessionUserInviteAccepted(const bool bWasSuccess,const int32 ControllerId,FUniqueNetIdPtr UserId,const FOnlineSessionSearchResult & InviteResult)
```

[Разбор связанной реализации](symbols-0559.md#sym-558976)

Комментарий исходника

```
Called from GameInstance when the user accepts an invite

@param bWasSuccess true if invite was accepted successfully
@param ControllerId the controller index of the user being invited
@param UserId the user being invited
@param InviteResult the search/settings result for the session we're joining via invite
```

<a id="sym-558354"></a>

## UOnlineSessionClient::OnJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 174 · prototype

```
UE_API void UOnlineSessionClient::OnJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0559.md#sym-558984)

Комментарий исходника

```
Delegate fired when the joining process for an online session has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-558355"></a>

## UOnlineSessionClient::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 183 · prototype

```
UE_API void UOnlineSessionClient::JoinSession(FName SessionName,const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0559.md#sym-558985)

Комментарий исходника

```
Join a session of a given name after potentially tearing down an existing one

@param LocalUserNum local user id
@param SessionName name of session to join
@param SearchResult the session to join
```

<a id="sym-558356"></a>

## UOnlineSessionClient::RegisterOnlineDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 188 · prototype

```
UE_API void UOnlineSessionClient::RegisterOnlineDelegates()
```

[Разбор связанной реализации](symbols-0559.md#sym-558974)

Комментарий исходника

```
UOnlineSession interface begin
```

<a id="sym-558357"></a>

## UOnlineSessionClient::ClearOnlineDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 189 · prototype

```
UE_API void UOnlineSessionClient::ClearOnlineDelegates()
```

[Разбор связанной реализации](symbols-0559.md#sym-558975)

<a id="sym-558358"></a>

## UOnlineSessionClient::HandleDisconnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 190 · prototype

```
UE_API void UOnlineSessionClient::HandleDisconnect(UWorld * World,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-0559.md#sym-558986)

<a id="sym-558359"></a>

## UOnlineSessionClient::StartOnlineSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 191 · prototype

```
UE_API void UOnlineSessionClient::StartOnlineSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558988)

<a id="sym-558360"></a>

## UOnlineSessionClient::EndOnlineSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 192 · prototype

```
UE_API void UOnlineSessionClient::EndOnlineSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558990)

<a id="sym-558361"></a>

## UOnlineSessionClient::SetInviteFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/OnlineSessionClient.h, строка 201 · prototype

```
UE_API void UOnlineSessionClient::SetInviteFlags(UWorld * World,const FJoinabilitySettings & Settings)
```

[Разбор связанной реализации](symbols-0559.md#sym-558992)

Комментарий исходника

```
Update the session settings on the client 

@param World reference to the current world
@param Settings settings to apply to the session
```

<a id="sym-558362"></a>

## UQuitMatchCallbackProxy::~UQuitMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/QuitMatchCallbackProxy.h, строка 18 · prototype

```
UQuitMatchCallbackProxy::~UQuitMatchCallbackProxy()
```

[Разбор связанной реализации](symbols-0560.md#sym-559179)

<a id="sym-558363"></a>

## UQuitMatchCallbackProxy::QuitMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/QuitMatchCallbackProxy.h, строка 30 · prototype

```
UQuitMatchCallbackProxy * UQuitMatchCallbackProxy::QuitMatch(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,EMPMatchOutcome::Outcome Outcome,int32 TurnTimeoutInSeconds)
```

[Разбор связанной реализации](symbols-0560.md#sym-559180)

Комментарий исходника

```
Quits the turn based match
```

<a id="sym-558364"></a>

## UQuitMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/QuitMatchCallbackProxy.h, строка 33 · prototype

```
void UQuitMatchCallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0560.md#sym-559181)

Комментарий исходника

```
UOnlineBlueprintCallProxyBase interface
```

<a id="sym-558365"></a>

## UQuitMatchCallbackProxy::QuitMatchDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/QuitMatchCallbackProxy.h, строка 36 · prototype

```
void UQuitMatchCallbackProxy::QuitMatchDelegate(FString MatchID,bool Succeeded)
```

[Разбор связанной реализации](symbols-0560.md#sym-559182)

<a id="sym-558366"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ShowLoginUICallbackProxy.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnlineShowLoginUIResult,APlayerController *,PlayerController)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnlineShowLoginUIResult,APlayerController *,PlayerController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-558367"></a>

## UShowLoginUICallbackProxy::UShowLoginUICallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ShowLoginUICallbackProxy.h, строка 20 · prototype

```
UShowLoginUICallbackProxy::UShowLoginUICallbackProxy(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0560.md#sym-559183)

<a id="sym-558368"></a>

## UShowLoginUICallbackProxy::ShowExternalLoginUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ShowLoginUICallbackProxy.h, строка 32 · prototype

```
UShowLoginUICallbackProxy * UShowLoginUICallbackProxy::ShowExternalLoginUI(UObject * WorldContextObject,class APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-0560.md#sym-559184)

Комментарий исходника

```
Shows the login UI for the currently active online subsystem, if the subsystem supports a login UI.
```

<a id="sym-558369"></a>

## UShowLoginUICallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ShowLoginUICallbackProxy.h, строка 35 · prototype

```
void UShowLoginUICallbackProxy::Activate()
```

[Разбор связанной реализации](symbols-0560.md#sym-559185)

Комментарий исходника

```
UBlueprintAsyncActionBase interface
```

<a id="sym-558370"></a>

## UShowLoginUICallbackProxy::OnShowLoginUICompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/ShowLoginUICallbackProxy.h, строка 40 · prototype

```
void UShowLoginUICallbackProxy::OnShowLoginUICompleted(FUniqueNetIdPtr UniqueId,int LocalUserNum,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0560.md#sym-559186)

Комментарий исходника

```
Internal callback when the login UI closes, calls out to the public success/failure callbacks
```

<a id="sym-558371"></a>

## ATestBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconClient.h, строка 19 · prototype

```
UE_API void ATestBeaconClient::OnFailure()
```

[Разбор связанной реализации](symbols-0560.md#sym-559253)

Комментарий исходника

```
~ Begin AOnlineBeaconClient Interface
```

<a id="sym-558372"></a>

## ATestBeaconClient::ClientPing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconClient.h, строка 24 · prototype

```
UE_API void ATestBeaconClient::ClientPing()
```

Комментарий исходника

```
Send a ping RPC to the client
```

<a id="sym-558373"></a>

## ATestBeaconClient::ServerPong

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconClient.h, строка 28 · prototype

```
UE_API void ATestBeaconClient::ServerPong()
```

Комментарий исходника

```
Send a pong RPC to the host
```

<a id="sym-558374"></a>

## ATestBeaconHost::SpawnBeaconActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconHost.h, строка 21 · prototype

```
UE_API AOnlineBeaconClient * ATestBeaconHost::SpawnBeaconActor(class UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0560.md#sym-559260)

Комментарий исходника

```
~ Begin AOnlineBeaconHost Interface
```

<a id="sym-558375"></a>

## ATestBeaconHost::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconHost.h, строка 22 · prototype

```
UE_API void ATestBeaconHost::OnClientConnected(class AOnlineBeaconClient * NewClientActor,class UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0560.md#sym-559259)

<a id="sym-558376"></a>

## ATestBeaconHost::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TestBeaconHost.h, строка 25 · prototype

```
UE_API bool ATestBeaconHost::Init()
```

[Разбор связанной реализации](symbols-0560.md#sym-559258)

<a id="sym-558377"></a>

## UTurnBasedBlueprintLibrary::GetIsMyTurn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TurnBasedBlueprintLibrary.h, строка 19 · prototype

```
UE_API void UTurnBasedBlueprintLibrary::GetIsMyTurn(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,bool & bIsMyTurn)
```

[Разбор связанной реализации](symbols-0560.md#sym-559987)

<a id="sym-558378"></a>

## UTurnBasedBlueprintLibrary::GetMyPlayerIndex

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TurnBasedBlueprintLibrary.h, строка 22 · prototype

```
UE_API void UTurnBasedBlueprintLibrary::GetMyPlayerIndex(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,int32 & PlayerIndex)
```

[Разбор связанной реализации](symbols-0560.md#sym-559988)

<a id="sym-558379"></a>

## UTurnBasedBlueprintLibrary::RegisterTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TurnBasedBlueprintLibrary.h, строка 25 · prototype

```
UE_API void UTurnBasedBlueprintLibrary::RegisterTurnBasedMatchInterfaceObject(UObject * WorldContextObject,APlayerController * PlayerController,UObject * Object)
```

[Разбор связанной реализации](symbols-0560.md#sym-559989)

<a id="sym-558380"></a>

## UTurnBasedBlueprintLibrary::GetPlayerDisplayName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Classes/TurnBasedBlueprintLibrary.h, строка 28 · prototype

```
UE_API void UTurnBasedBlueprintLibrary::GetPlayerDisplayName(UObject * WorldContextObject,APlayerController * PlayerController,FString MatchID,int32 PlayerIndex,FString & PlayerDisplayName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559990)

<a id="sym-558381"></a>

## UAchievementBlueprintLibrary::UAchievementBlueprintLibrary

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementBlueprintLibrary.cpp, строка 10 · function

```
UAchievementBlueprintLibrary::UAchievementBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-558382"></a>

## UAchievementBlueprintLibrary::GetCachedAchievementProgress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementBlueprintLibrary.cpp, строка 15 · function

```
void UAchievementBlueprintLibrary::GetCachedAchievementProgress(UObject * WorldContextObject,APlayerController * PlayerController,FName AchievementID,bool & bFoundID,float & Progress)
```

AST · строки 15–40

```
17 Записывает в bFoundID значение false
18 Записывает в Progress значение 0.0f
20 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetCachedAchievementProgress"), WorldContextObject);
21 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
23 Если (Helper.IsValid())
25   Объявляет — IOnlineAchievementsPtr Achievements = Helper.OnlineSub->GetAchievementsInterface();
26   Если (Achievements.IsValid())
28     Объявляет — FOnlineAchievement AchievementStatus;
29     Если (Achievements->GetCachedAchievement(*Helper.UserID, AchievementID.ToString(), AchievementStatus) == EOnlineCachedResult::Success)
31       Записывает в bFoundID значение true
32       Записывает в Progress значение float(AchievementStatus.Progress)
35   Иначе
37     Вызывает FFrame::KismetExecutionMessage(TEXT("Achievements not supported by Online Subsystem"), ELogVerbosity::Warning)
```

<a id="sym-558383"></a>

## UAchievementBlueprintLibrary::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementBlueprintLibrary.cpp, строка 42 · function

```
void UAchievementBlueprintLibrary::GetCachedAchievementDescription(UObject * WorldContextObject,APlayerController * PlayerController,FName AchievementID,bool & bFoundID,FText & Title,FText & LockedDescription,FText & UnlockedDescription,bool & bHidden)
```

AST · строки 42–74

```
44 Записывает в bFoundID значение false
45 Записывает в Title значение FText::GetEmpty()
46 Записывает в LockedDescription значение FText::GetEmpty()
47 Записывает в UnlockedDescription значение FText::GetEmpty()
48 Записывает в bHidden значение false
50 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("GetCachedAchievementDescription"), WorldContextObject);
51 Вызывает Helper.QueryIDFromPlayerController(PlayerController)
53 Если (Helper.IsValid())
55   Объявляет — IOnlineAchievementsPtr Achievements = Helper.OnlineSub->GetAchievementsInterface();
56   Если (Achievements.IsValid())
58     Объявляет — FOnlineAchievementDesc AchievementDescription;
59     Если (Achievements->GetCachedAchievementDescription(AchievementID.ToString(), AchievementDescription) == EOnlineCachedResult::Success)
61       Записывает в bFoundID значение true
62       Записывает в Title значение AchievementDescription.Title
63       Записывает в LockedDescription значение AchievementDescription.LockedDesc
64       Записывает в UnlockedDescription значение AchievementDescription.UnlockedDesc
65       Записывает в bHidden значение AchievementDescription.bIsHidden
69   Иначе
71     Вызывает FFrame::KismetExecutionMessage(TEXT("Achievements not supported by Online Subsystem"), ELogVerbosity::Warning)
```

<a id="sym-558384"></a>

## UAchievementQueryCallbackProxy::UAchievementQueryCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementQueryCallbackProxy.cpp, строка 14 · function

```
UAchievementQueryCallbackProxy::UAchievementQueryCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr)
17 Пустое тело функции.
```

<a id="sym-558385"></a>

## UAchievementQueryCallbackProxy::CacheAchievements

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementQueryCallbackProxy.cpp, строка 20 · function

```
UAchievementQueryCallbackProxy * UAchievementQueryCallbackProxy::CacheAchievements(UObject * WorldContextObject,class APlayerController * PlayerController)
```

AST · строки 20–27

```
22 Объявляет — UAchievementQueryCallbackProxy* Proxy = NewObject<UAchievementQueryCallbackProxy>();
23 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
24 Записывает в Proxy->bFetchDescriptions значение false
25 Записывает в Proxy->WorldContextObject значение WorldContextObject
26 Возвращает Proxy
```

<a id="sym-558386"></a>

## UAchievementQueryCallbackProxy::CacheAchievementDescriptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementQueryCallbackProxy.cpp, строка 29 · function

```
UAchievementQueryCallbackProxy * UAchievementQueryCallbackProxy::CacheAchievementDescriptions(UObject * WorldContextObject,class APlayerController * PlayerController)
```

AST · строки 29–36

```
31 Объявляет — UAchievementQueryCallbackProxy* Proxy = NewObject<UAchievementQueryCallbackProxy>();
32 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
33 Записывает в Proxy->bFetchDescriptions значение true
34 Записывает в Proxy->WorldContextObject значение WorldContextObject
35 Возвращает Proxy
```

<a id="sym-558387"></a>

## UAchievementQueryCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementQueryCallbackProxy.cpp, строка 38 · function

```
void UAchievementQueryCallbackProxy::Activate()
```

AST · строки 38–70

```
40 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("CacheAchievements or CacheAchievementDescriptions"), WorldContextObject);
41 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
43 Если (Helper.IsValid())
45   Объявляет — IOnlineAchievementsPtr Achievements = Helper.OnlineSub->GetAchievementsInterface();
46   Если (Achievements.IsValid())
48     Объявляет — FOnQueryAchievementsCompleteDelegate QueryFinishedDelegate = FOnQueryAchievementsCompleteDelegate::CreateUObject(this, &ThisClass::OnQueryCompleted);
50     Если (bFetchDescriptions)
52       Вызывает Achievements->QueryAchievementDescriptions(*Helper.UserID, QueryFinishedDelegate)
54     Иначе
56       Вызывает Achievements->QueryAchievements(*Helper.UserID, QueryFinishedDelegate)
60     Завершает вызов без значения
62   Иначе
64     Вызывает FFrame::KismetExecutionMessage(TEXT("Achievements not supported by Online Subsystem"), ELogVerbosity::Warning)
69 Вызывает OnFailure.Broadcast()
```

<a id="sym-558388"></a>

## UAchievementQueryCallbackProxy::OnQueryCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementQueryCallbackProxy.cpp, строка 72 · function

```
void UAchievementQueryCallbackProxy::OnQueryCompleted(const FUniqueNetId & UserID,bool bSuccess)
```

AST · строки 72–82

```
74 Если (bSuccess)
76   Вызывает OnSuccess.Broadcast()
78 Иначе
80   Вызывает OnFailure.Broadcast()
```

<a id="sym-558389"></a>

## UAchievementWriteCallbackProxy::UAchievementWriteCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementWriteCallbackProxy.cpp, строка 14 · function

```
UAchievementWriteCallbackProxy::UAchievementWriteCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr)
17 Пустое тело функции.
```

<a id="sym-558390"></a>

## UAchievementWriteCallbackProxy::WriteProgress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementWriteCallbackProxy.cpp, строка 20 · function

```
UAchievementWriteCallbackProxy * UAchievementWriteCallbackProxy::WriteProgress(UObject * WorldContextObject,class APlayerController * PlayerController,FString AchievementName,float Progress,int32 UserTag)
```

AST · строки 20–33

```
22 Объявляет — UAchievementWriteCallbackProxy* Proxy = NewObject<UAchievementWriteCallbackProxy>();
24 Записывает в Proxy->WriteObject значение MakeShareable(new FOnlineAchievementsWrite)
25 Вызывает Proxy->WriteObject->SetFloatStat(AchievementName, Progress)
26 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
27 Записывает в Proxy->AchievementName значение AchievementName
28 Записывает в Proxy->AchievementProgress значение Progress
29 Записывает в Proxy->UserTag значение UserTag
30 Записывает в Proxy->WorldContextObject значение WorldContextObject
32 Возвращает Proxy
```

<a id="sym-558391"></a>

## UAchievementWriteCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementWriteCallbackProxy.cpp, строка 35 · function

```
void UAchievementWriteCallbackProxy::Activate()
```

AST · строки 35–62

```
37 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("WriteAchievementObject"), WorldContextObject);
38 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
40 Если (Helper.IsValid())
42   Объявляет — IOnlineAchievementsPtr Achievements = Helper.OnlineSub->GetAchievementsInterface();
43   Если (Achievements.IsValid())
45     Объявляет — FOnlineAchievementsWriteRef WriteObjectRef = WriteObject.ToSharedRef();
46     Объявляет — FOnAchievementsWrittenDelegate WriteFinishedDelegate = FOnAchievementsWrittenDelegate::CreateUObject(this, &ThisClass::OnAchievementWritten);
47     Вызывает Achievements->WriteAchievements(*Helper.UserID, WriteObjectRef, WriteFinishedDelegate)
50     Завершает вызов без значения
52   Иначе
54     Вызывает FFrame::KismetExecutionMessage(TEXT("WriteAchievementObject - Achievements not supported by Online Subsystem"), ELogVerbosity::Warning)
59 Вызывает OnWriteFailure.Broadcast(AchievementName, AchievementProgress, UserTag)
61 Вызывает WriteObject.Reset()
```

<a id="sym-558392"></a>

## UAchievementWriteCallbackProxy::OnAchievementWritten

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementWriteCallbackProxy.cpp, строка 64 · function

```
void UAchievementWriteCallbackProxy::OnAchievementWritten(const FUniqueNetId & UserID,bool bSuccess)
```

AST · строки 64–76

```
66 Если (bSuccess)
68   Вызывает OnWriteSuccess.Broadcast(AchievementName, AchievementProgress, UserTag)
70 Иначе
72   Вызывает OnWriteFailure.Broadcast(AchievementName, AchievementProgress, UserTag)
75 Вызывает WriteObject.Reset()
```

<a id="sym-558393"></a>

## UAchievementWriteCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/AchievementWriteCallbackProxy.cpp, строка 78 · function

```
void UAchievementWriteCallbackProxy::BeginDestroy()
```

AST · строки 78–83

```
80 Вызывает WriteObject.Reset()
82 Вызывает Super::BeginDestroy()
```

<a id="sym-558394"></a>

## UConnectionCallbackProxy::UConnectionCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ConnectionCallbackProxy.cpp, строка 14 · function

```
UConnectionCallbackProxy::UConnectionCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr)
19 Вызывает OnLoginCompleteDelegate.BindUObject(this, &ThisClass::OnLoginCompleted)
```

<a id="sym-558395"></a>

## UConnectionCallbackProxy::ConnectToService

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ConnectionCallbackProxy.cpp, строка 23 · function

```
UConnectionCallbackProxy * UConnectionCallbackProxy::ConnectToService(UObject * WorldContextObject,class APlayerController * PlayerController)
```

AST · строки 23–29

```
25 Объявляет — UConnectionCallbackProxy* Proxy = NewObject<UConnectionCallbackProxy>();
26 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
27 Записывает в Proxy->WorldContextObject значение WorldContextObject
28 Возвращает Proxy
```

<a id="sym-558396"></a>

## UConnectionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ConnectionCallbackProxy.cpp, строка 31 · function

```
void UConnectionCallbackProxy::Activate()
```

AST · строки 31–64

```
33 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("ConnectToService"), WorldContextObject);
34 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
36 Если (Helper.IsValid())
38   Объявляет — IOnlineIdentityPtr OnlineIdentity = Helper.OnlineSub->GetIdentityInterface();
39   Если (OnlineIdentity.IsValid())
41     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(PlayerControllerWeakPtr.Get()->Player)->GetControllerId();
43     Если (!OnlineIdentity->OnLoginCompleteDelegates[ControllerId].IsBoundToObject(this))
45       Записывает в OnLoginCompleteDelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerId, OnLoginCompleteDelegate)
46       Вызывает OnlineIdentity->Login(ControllerId, FOnlineAccountCredentials())
48     Иначе
54     Завершает вызов без значения
56   Иначе
58     Вызывает FFrame::KismetExecutionMessage(TEXT("Connection control not supported by online subsystem"), ELogVerbosity::Warning)
63 Вызывает OnFailure.Broadcast(0)
```

<a id="sym-558397"></a>

## UConnectionCallbackProxy::OnLoginCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/ConnectionCallbackProxy.cpp, строка 66 · function

```
void UConnectionCallbackProxy::OnLoginCompleted(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

AST · строки 66–88

```
68 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("ConnectToService"), WorldContextObject);
69 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
71 Если (Helper.IsValid())
73   Объявляет — IOnlineIdentityPtr OnlineIdentity = Helper.OnlineSub->GetIdentityInterface();
74   Если (OnlineIdentity.IsValid())
76     Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, OnLoginCompleteDelegateHandle)
80 Если (bWasSuccessful)
82   Вызывает OnSuccess.Broadcast(0)
84 Иначе
86   Вызывает OnFailure.Broadcast(0)
```

<a id="sym-558398"></a>

## UCreateSessionCallbackProxy::UCreateSessionCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/CreateSessionCallbackProxy.cpp, строка 15 · function

```
UCreateSessionCallbackProxy::UCreateSessionCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer) , CreateCompleteDelegate(FOnCreateSessionCompleteDelegate::CreateUObject(this, &ThisClass::OnCreateCompleted)) , StartCompleteDelegate(FOnStartSessionCompleteDelegate::CreateUObject(this, &ThisClass::OnStartCompleted)) , NumPublicConnections(1)
20 Пустое тело функции.
```

<a id="sym-558399"></a>

## UCreateSessionCallbackProxy::CreateSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/CreateSessionCallbackProxy.cpp, строка 23 · function

```
UCreateSessionCallbackProxy * UCreateSessionCallbackProxy::CreateSession(UObject * WorldContextObject,class APlayerController * PlayerController,int32 PublicConnections,bool bUseLAN,bool bUseLobbiesIfAvailable)
```

AST · строки 23–32

```
25 Объявляет — UCreateSessionCallbackProxy* Proxy = NewObject<UCreateSessionCallbackProxy>();
26 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
27 Записывает в Proxy->NumPublicConnections значение PublicConnections
28 Записывает в Proxy->bUseLAN значение bUseLAN
29 Записывает в Proxy->bUseLobbiesIfAvailable значение bUseLobbiesIfAvailable
30 Записывает в Proxy->WorldContextObject значение WorldContextObject
31 Возвращает Proxy
```

<a id="sym-558400"></a>

## UCreateSessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/CreateSessionCallbackProxy.cpp, строка 34 · function

```
void UCreateSessionCallbackProxy::Activate()
```

AST · строки 34–68

```
36 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("CreateSession"), WorldContextObject);
37 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
39 Если (Helper.IsValid())
41   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
42   Если (Sessions.IsValid())
44     Записывает в CreateCompleteDelegateHandle значение Sessions->AddOnCreateSessionCompleteDelegate_Handle(CreateCompleteDelegate)
46     Объявляет — FOnlineSessionSettings Settings;
47     Записывает в Settings.NumPublicConnections значение NumPublicConnections
48     Записывает в Settings.bShouldAdvertise значение true
49     Записывает в Settings.bAllowJoinInProgress значение true
50     Записывает в Settings.bIsLANMatch значение bUseLAN
51     Записывает в Settings.bUsesPresence значение true
52     Записывает в Settings.bAllowJoinViaPresence значение true
53     Записывает в Settings.bUseLobbiesIfAvailable значение bUseLobbiesIfAvailable
55     Вызывает Sessions->CreateSession(*Helper.UserID, NAME_GameSession, Settings)
58     Завершает вызов без значения
60   Иначе
62     Вызывает FFrame::KismetExecutionMessage(TEXT("Sessions not supported by Online Subsystem"), ELogVerbosity::Warning)
67 Вызывает OnFailure.Broadcast()
```

<a id="sym-558401"></a>

## UCreateSessionCallbackProxy::OnCreateCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/CreateSessionCallbackProxy.cpp, строка 70 · function

```
void UCreateSessionCallbackProxy::OnCreateCompleted(FName SessionName,bool bWasSuccessful)
```

AST · строки 70–97

```
72 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("CreateSessionCallback"), WorldContextObject);
73 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
75 Если (Helper.IsValid())
77   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
78   Если (Sessions.IsValid())
80     Вызывает Sessions->ClearOnCreateSessionCompleteDelegate_Handle(CreateCompleteDelegateHandle)
82     Если (bWasSuccessful)
84       Записывает в StartCompleteDelegateHandle значение Sessions->AddOnStartSessionCompleteDelegate_Handle(StartCompleteDelegate)
85       Вызывает Sessions->StartSession(NAME_GameSession)
88       Завершает вызов без значения
93 Если (!bWasSuccessful)
95   Вызывает OnFailure.Broadcast()
```

<a id="sym-558402"></a>

## UCreateSessionCallbackProxy::OnStartCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/CreateSessionCallbackProxy.cpp, строка 99 · function

```
void UCreateSessionCallbackProxy::OnStartCompleted(FName SessionName,bool bWasSuccessful)
```

AST · строки 99–121

```
101 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("StartSessionCallback"), WorldContextObject);
102 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
104 Если (Helper.IsValid())
106   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
107   Если (Sessions.IsValid())
109     Вызывает Sessions->ClearOnStartSessionCompleteDelegate_Handle(StartCompleteDelegateHandle)
113 Если (bWasSuccessful)
115   Вызывает OnSuccess.Broadcast()
117 Иначе
119   Вызывает OnFailure.Broadcast()
```

<a id="sym-558403"></a>

## UDestroySessionCallbackProxy::UDestroySessionCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/DestroySessionCallbackProxy.cpp, строка 14 · function

```
UDestroySessionCallbackProxy::UDestroySessionCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer) , Delegate(FOnDestroySessionCompleteDelegate::CreateUObject(this, &ThisClass::OnCompleted))
17 Пустое тело функции.
```

<a id="sym-558404"></a>

## UDestroySessionCallbackProxy::DestroySession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/DestroySessionCallbackProxy.cpp, строка 20 · function

```
UDestroySessionCallbackProxy * UDestroySessionCallbackProxy::DestroySession(UObject * WorldContextObject,class APlayerController * PlayerController)
```

AST · строки 20–26

```
22 Объявляет — UDestroySessionCallbackProxy* Proxy = NewObject<UDestroySessionCallbackProxy>();
23 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
24 Записывает в Proxy->WorldContextObject значение WorldContextObject
25 Возвращает Proxy
```

<a id="sym-558405"></a>

## UDestroySessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/DestroySessionCallbackProxy.cpp, строка 28 · function

```
void UDestroySessionCallbackProxy::Activate()
```

AST · строки 28–52

```
30 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("DestroySession"), WorldContextObject);
31 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
33 Если (Helper.IsValid())
35   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
36   Если (Sessions.IsValid())
38     Записывает в DelegateHandle значение Sessions->AddOnDestroySessionCompleteDelegate_Handle(Delegate)
39     Вызывает Sessions->DestroySession(NAME_GameSession)
42     Завершает вызов без значения
44   Иначе
46     Вызывает FFrame::KismetExecutionMessage(TEXT("Sessions not supported by Online Subsystem"), ELogVerbosity::Warning)
51 Вызывает OnFailure.Broadcast()
```

<a id="sym-558406"></a>

## UDestroySessionCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/DestroySessionCallbackProxy.cpp, строка 54 · function

```
void UDestroySessionCallbackProxy::OnCompleted(FName SessionName,bool bWasSuccessful)
```

AST · строки 54–76

```
56 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("DestroySessionCallback"), WorldContextObject);
57 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
59 Если (Helper.IsValid())
61   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
62   Если (Sessions.IsValid())
64     Вызывает Sessions->ClearOnDestroySessionCompleteDelegate_Handle(DelegateHandle)
68 Если (bWasSuccessful)
70   Вызывает OnSuccess.Broadcast()
72 Иначе
74   Вызывает OnFailure.Broadcast()
```

<a id="sym-558407"></a>

## UEndMatchCallbackProxy::UEndMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndMatchCallbackProxy.cpp, строка 14 · function

```
UEndMatchCallbackProxy::UEndMatchCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr) , TurnBasedMatchInterface(nullptr)
18 Пустое тело функции.
```

<a id="sym-558408"></a>

## UEndMatchCallbackProxy::~UEndMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndMatchCallbackProxy.cpp, строка 21 · function

```
UEndMatchCallbackProxy::~UEndMatchCallbackProxy()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-558409"></a>

## UEndMatchCallbackProxy::EndMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndMatchCallbackProxy.cpp, строка 25 · function

```
UEndMatchCallbackProxy * UEndMatchCallbackProxy::EndMatch(UObject * WorldContextObject,class APlayerController * PlayerController,TScriptInterface<ITurnBasedMatchInterface> MatchActor,FString MatchID,EMPMatchOutcome::Outcome LocalPlayerOutcome,EMPMatchOutcome::Outcome OtherPlayersOutcome)
```

AST · строки 25–34

```
27 Объявляет — UEndMatchCallbackProxy* Proxy = NewObject<UEndMatchCallbackProxy>();
28 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
29 Записывает в Proxy->WorldContextObject значение WorldContextObject
30 Записывает в Proxy->MatchID значение MatchID
31 Записывает в Proxy->LocalPlayerOutcome значение LocalPlayerOutcome
32 Записывает в Proxy->OtherPlayersOutcome значение OtherPlayersOutcome
33 Возвращает Proxy
```

<a id="sym-558410"></a>

## UEndMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndMatchCallbackProxy.cpp, строка 36 · function

```
void UEndMatchCallbackProxy::Activate()
```

AST · строки 36–63

```
38 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("EndMatch"), WorldContextObject);
39 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
41 Если (Helper.IsValid())
43   Объявляет — IOnlineTurnBasedPtr TurnBasedInterface = Helper.OnlineSub->GetTurnBasedInterface();
44   Если (TurnBasedInterface.IsValid())
46     Объявляет — FTurnBasedMatchPtr Match = TurnBasedInterface->GetMatchWithID(MatchID);
47     Если (Match.IsValid())
49       Объявляет — FEndMatchSignature EndMatchDelegate;
50       Вызывает EndMatchDelegate.BindUObject(this, &UEndMatchCallbackProxy::EndMatchDelegate)
51       Вызывает Match->EndMatch(EndMatchDelegate, LocalPlayerOutcome, OtherPlayersOutcome)
52       Завершает вызов без значения
55   Иначе
57     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn based games not supported by online subsystem"), ELogVerbosity::Warning)
62 Вызывает OnFailure.Broadcast()
```

<a id="sym-558411"></a>

## UEndMatchCallbackProxy::EndMatchDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndMatchCallbackProxy.cpp, строка 65 · function

```
void UEndMatchCallbackProxy::EndMatchDelegate(FString InMatchID,bool Succeeded)
```

AST · строки 65–75

```
67 Если (Succeeded)
69   Вызывает OnSuccess.Broadcast()
71 Иначе
73   Вызывает OnFailure.Broadcast()
```

<a id="sym-558412"></a>

## UEndTurnCallbackProxy::UEndTurnCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndTurnCallbackProxy.cpp, строка 16 · function

```
UEndTurnCallbackProxy::UEndTurnCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-558413"></a>

## UEndTurnCallbackProxy::~UEndTurnCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndTurnCallbackProxy.cpp, строка 21 · function

```
UEndTurnCallbackProxy::~UEndTurnCallbackProxy()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-558414"></a>

## UEndTurnCallbackProxy::EndTurn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndTurnCallbackProxy.cpp, строка 25 · function

```
UEndTurnCallbackProxy * UEndTurnCallbackProxy::EndTurn(UObject * WorldContextObject,class APlayerController * PlayerController,FString MatchID,TScriptInterface<ITurnBasedMatchInterface> TurnBasedMatchInterface)
```

AST · строки 25–33

```
27 Объявляет — UEndTurnCallbackProxy* Proxy = NewObject<UEndTurnCallbackProxy>();
28 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
29 Записывает в Proxy->WorldContextObject значение WorldContextObject
30 Записывает в Proxy->MatchID значение MatchID
31 Записывает в Proxy->TurnBasedMatchInterface значение (UTurnBasedMatchInterface*)TurnBasedMatchInterface.GetObject()
32 Возвращает Proxy
```

<a id="sym-558415"></a>

## UEndTurnCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndTurnCallbackProxy.cpp, строка 35 · function

```
void UEndTurnCallbackProxy::Activate()
```

AST · строки 35–78

```
37 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("EndTurn"), WorldContextObject);
38 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
40 Если (Helper.IsValid())
42   Объявляет — IOnlineTurnBasedPtr TurnBasedInterface = Helper.OnlineSub->GetTurnBasedInterface();
43   Если (TurnBasedInterface.IsValid())
45     Если (TurnBasedMatchInterface != nullptr)
48       Объявляет — FBitWriter Writer(TurnBasedInterface->GetMatchDataSize());
49       Вызывает FRepLayout::CreateFromClass(TurnBasedMatchInterface->GetClass())->SerializeObjectReplicatedProperties(TurnBasedMatchInterface, Writer)
51       Объявляет — FUploadMatchDataSignature UploadMatchDataSignature;
52       Вызывает UploadMatchDataSignature.BindUObject(this, &UEndTurnCallbackProxy::UploadMatchDataDelegate)
54       Объявляет — FTurnBasedMatchPtr TurnBasedMatchPtr = TurnBasedInterface->GetMatchWithID(MatchID);
55       Если (TurnBasedMatchPtr.IsValid())
57         Вызывает TurnBasedMatchPtr->EndTurnWithMatchData(*Writer.GetBuffer(), 0, UploadMatchDataSignature)
58         Завершает вызов без значения
61       Объявляет — FString Message = FString::Printf(TEXT("Match ID %s not found"), *MatchID);
62       Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
64     Иначе
66       Вызывает FFrame::KismetExecutionMessage(TEXT("No match data passed in to End Turn."), ELogVerbosity::Warning)
68     Завершает вызов без значения
70   Иначе
72     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn based games not supported by online subsystem"), ELogVerbosity::Warning)
77 Вызывает OnFailure.Broadcast()
```

<a id="sym-558416"></a>

## UEndTurnCallbackProxy::UploadMatchDataDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/EndTurnCallbackProxy.cpp, строка 80 · function

```
void UEndTurnCallbackProxy::UploadMatchDataDelegate(FString InMatchID,bool Succeeded)
```

AST · строки 80–90

```
82 Если (Succeeded)
84   Вызывает OnSuccess.Broadcast()
86 Иначе
88   Вызывает OnFailure.Broadcast()
```

<a id="sym-558417"></a>

## UFindSessionsCallbackProxy::UFindSessionsCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 15 · function

```
UFindSessionsCallbackProxy::UFindSessionsCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer) , Delegate(FOnFindSessionsCompleteDelegate::CreateUObject(this, &ThisClass::OnCompleted)) , bUseLAN(false)
19 Пустое тело функции.
```

<a id="sym-558418"></a>

## UFindSessionsCallbackProxy::FindSessions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 22 · function

```
UFindSessionsCallbackProxy * UFindSessionsCallbackProxy::FindSessions(UObject * WorldContextObject,class APlayerController * PlayerController,int MaxResults,bool bUseLAN,bool bUseLobbies)
```

AST · строки 22–31

```
24 Объявляет — UFindSessionsCallbackProxy* Proxy = NewObject<UFindSessionsCallbackProxy>();
25 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
26 Записывает в Proxy->bUseLAN значение bUseLAN
27 Записывает в Proxy->bUseLobbies значение bUseLobbies
28 Записывает в Proxy->MaxResults значение MaxResults
29 Записывает в Proxy->WorldContextObject значение WorldContextObject
30 Возвращает Proxy
```

<a id="sym-558419"></a>

## UFindSessionsCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 33 · function

```
void UFindSessionsCallbackProxy::Activate()
```

AST · строки 33–67

```
35 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("FindSessions"), WorldContextObject);
36 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
38 Если (Helper.IsValid())
40   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
41   Если (Sessions.IsValid())
43     Записывает в DelegateHandle значение Sessions->AddOnFindSessionsCompleteDelegate_Handle(Delegate)
45     Записывает в SearchObject значение MakeShareable(new FOnlineSessionSearch)
46     Записывает в SearchObject->MaxSearchResults значение MaxResults
47     Записывает в SearchObject->bIsLanQuery значение bUseLAN
48     Если (bUseLobbies)
50       Вызывает SearchObject->QuerySettings.Set(SEARCH_LOBBIES, true, EOnlineComparisonOp::Equals)
53     Вызывает Sessions->FindSessions(*Helper.UserID, SearchObject.ToSharedRef())
56     Завершает вызов без значения
58   Иначе
60     Вызывает FFrame::KismetExecutionMessage(TEXT("Sessions not supported by Online Subsystem"), ELogVerbosity::Warning)
65 Объявляет — TArray<FBlueprintSessionResult> Results;
66 Вызывает OnFailure.Broadcast(Results)
```

<a id="sym-558420"></a>

## UFindSessionsCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 69 · function

```
void UFindSessionsCallbackProxy::OnCompleted(bool bSuccess)
```

AST · строки 69–100

```
71 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("FindSessionsCallback"), WorldContextObject);
72 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
74 Если (Helper.IsValid())
76   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
77   Если (Sessions.IsValid())
79     Вызывает Sessions->ClearOnFindSessionsCompleteDelegate_Handle(DelegateHandle)
83 Объявляет — TArray<FBlueprintSessionResult> Results;
85 Если (bSuccess && SearchObject.IsValid())
87   Перебор — for (auto& Result : SearchObject->SearchResults)
89     Объявляет — FBlueprintSessionResult BPResult;
90     Записывает в BPResult.OnlineResult значение Result
91     Вызывает Results.Add(BPResult)
94   Вызывает OnSuccess.Broadcast(Results)
96 Иначе
98   Вызывает OnFailure.Broadcast(Results)
```

<a id="sym-558421"></a>

## UFindSessionsCallbackProxy::GetPingInMs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 102 · function

```
int32 UFindSessionsCallbackProxy::GetPingInMs(const FBlueprintSessionResult & Result)
```

AST · строки 102–105

```
104 Возвращает Result.OnlineResult.PingInMs
```

<a id="sym-558422"></a>

## UFindSessionsCallbackProxy::GetServerName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 107 · function

```
FString UFindSessionsCallbackProxy::GetServerName(const FBlueprintSessionResult & Result)
```

AST · строки 107–110

```
109 Возвращает Result.OnlineResult.Session.OwningUserName
```

<a id="sym-558423"></a>

## UFindSessionsCallbackProxy::GetCurrentPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 112 · function

```
int32 UFindSessionsCallbackProxy::GetCurrentPlayers(const FBlueprintSessionResult & Result)
```

AST · строки 112–115

```
114 Возвращает Result.OnlineResult.Session.SessionSettings.NumPublicConnections - Result.OnlineResult.Session.NumOpenPublicConnections
```

<a id="sym-558424"></a>

## UFindSessionsCallbackProxy::GetMaxPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindSessionsCallbackProxy.cpp, строка 117 · function

```
int32 UFindSessionsCallbackProxy::GetMaxPlayers(const FBlueprintSessionResult & Result)
```

AST · строки 117–120

```
119 Возвращает Result.OnlineResult.Session.SessionSettings.NumPublicConnections
```

<a id="sym-558425"></a>

## UFindTurnBasedMatchCallbackProxy::UFindTurnBasedMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 15 · function

```
UFindTurnBasedMatchCallbackProxy::UFindTurnBasedMatchCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr) , Delegate(new FFindTurnBasedMatchCallbackProxyMatchmakerDelegate)
19 Пустое тело функции.
```

<a id="sym-558426"></a>

## UFindTurnBasedMatchCallbackProxy::~UFindTurnBasedMatchCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 22 · function

```
UFindTurnBasedMatchCallbackProxy::~UFindTurnBasedMatchCallbackProxy()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-558427"></a>

## UFindTurnBasedMatchCallbackProxy::FindTurnBasedMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 26 · function

```
UFindTurnBasedMatchCallbackProxy * UFindTurnBasedMatchCallbackProxy::FindTurnBasedMatch(UObject * WorldContextObject,class APlayerController * PlayerController,TScriptInterface<ITurnBasedMatchInterface> MatchActor,int32 MinPlayers,int32 MaxPlayers,int32 PlayerGroup,bool ShowExistingMatches)
```

AST · строки 26–37

```
28 Объявляет — UFindTurnBasedMatchCallbackProxy* Proxy = NewObject<UFindTurnBasedMatchCallbackProxy>();
29 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
30 Записывает в Proxy->WorldContextObject значение WorldContextObject
31 Записывает в Proxy->MinPlayers значение MinPlayers
32 Записывает в Proxy->MaxPlayers значение MaxPlayers
33 Записывает в Proxy->PlayerGroup значение PlayerGroup
34 Записывает в Proxy->ShowExistingMatches значение ShowExistingMatches
35 Записывает в Proxy->TurnBasedMatchInterface значение (UTurnBasedMatchInterface*)MatchActor.GetObject()
36 Возвращает Proxy
```

<a id="sym-558428"></a>

## UFindTurnBasedMatchCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 39 · function

```
void UFindTurnBasedMatchCallbackProxy::Activate()
```

AST · строки 39–66

```
41 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("FindTurnBasedMatch"), WorldContextObject);
42 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
44 Если (Helper.IsValid())
46   Объявляет — IOnlineTurnBasedPtr TurnBasedInterface = Helper.OnlineSub->GetTurnBasedInterface();
47   Если (TurnBasedInterface.IsValid())
49     Вызывает Delegate->SetFindTurnBasedMatchCallbackProxy(this)
50     Вызывает Delegate->SetTurnBasedInterface(TurnBasedInterface)
51     Вызывает TurnBasedInterface->SetMatchmakerDelegate(Delegate)
52     Объявляет — FTurnBasedMatchRequest MatchRequest(MinPlayers, MaxPlayers, PlayerGroup, ShowExistingMatches);
53     Вызывает TurnBasedInterface->ShowMatchmaker(MatchRequest)
56     Завершает вызов без значения
58   Иначе
60     Вызывает FFrame::KismetExecutionMessage(TEXT("Turn based games not supported by online subsystem"), ELogVerbosity::Warning)
65 Вызывает OnFailure.Broadcast(FString())
```

<a id="sym-558429"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::FFindTurnBasedMatchCallbackProxyMatchmakerDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 68 · function

```
FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::FFindTurnBasedMatchCallbackProxyMatchmakerDelegate()
```

AST · строки 68–73

```
69 Инициализирует — : FTurnBasedMatchmakerDelegate() , FindTurnBasedMatchCallbackProxy(nullptr) , TurnBasedInterface(nullptr)
72 Пустое тело функции.
```

<a id="sym-558430"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::~FFindTurnBasedMatchCallbackProxyMatchmakerDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 75 · function

```
FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::~FFindTurnBasedMatchCallbackProxyMatchmakerDelegate()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-558431"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerCancelled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 79 · function

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerCancelled()
```

AST · строки 79–85

```
81 Если (FindTurnBasedMatchCallbackProxy)
83   Вызывает FindTurnBasedMatchCallbackProxy->OnFailure.Broadcast(FString())
```

<a id="sym-558432"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerFailed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 87 · function

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchmakerFailed()
```

AST · строки 87–93

```
89 Если (FindTurnBasedMatchCallbackProxy)
91   Вызывает FindTurnBasedMatchCallbackProxy->OnFailure.Broadcast(FString())
```

<a id="sym-558433"></a>

## FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchFound

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/FindTurnBasedMatchCallbackProxy.cpp, строка 95 · function

```
void FFindTurnBasedMatchCallbackProxyMatchmakerDelegate::OnMatchFound(FTurnBasedMatchRef Match)
```

AST · строки 95–111

```
97 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Turn-based match found: %s"), *Match->GetMatchID())
98 Объявляет — TArray<uint8> MatchData;
100 Если (Match->GetMatchData(MatchData) && FindTurnBasedMatchCallbackProxy)
103   Объявляет — FBitReader Reader(MatchData.GetData(), TurnBasedInterface->GetMatchDataSize());
104   Вызывает FRepLayout::CreateFromClass(FindTurnBasedMatchCallbackProxy->GetTurnBasedMatchInterfaceObject()->GetClass())->SerializeObjectReplicatedProperties(FindTurnBasedMatchCallbackProxy->GetTurnBasedMatchInterfaceObject(), Reader)
107 Если (FindTurnBasedMatchCallbackProxy)
109   Вызывает FindTurnBasedMatchCallbackProxy->OnSuccess.Broadcast(Match->GetMatchID())
```

<a id="sym-558434"></a>

## UInAppPurchaseCallbackProxy2::UInAppPurchaseCallbackProxy2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 15 · function

```
UInAppPurchaseCallbackProxy2::UInAppPurchaseCallbackProxy2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в WorldPtr значение nullptr
19 Записывает в bWasSuccessful значение false
20 Записывает в SavedPurchaseStatus значение EInAppPurchaseStatus::Failed
```

<a id="sym-558435"></a>

## UInAppPurchaseCallbackProxy2::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 24 · function

```
void UInAppPurchaseCallbackProxy2::Trigger(APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

AST · строки 24–69

```
26 Записывает в bFailedToEvenSubmit значение true
27 Записывает в WorldPtr значение nullptr
28 Если (PlayerController)
30   Записывает в WorldPtr значение PlayerController->GetWorld()
31   Если (APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState))
33     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
35       Записывает в PurchaseInterface значение OnlineSub->GetPurchaseInterface()
36       Если (PurchaseInterface.IsValid())
38         Записывает в bFailedToEvenSubmit значение false
41         Записывает в InAppPurchaseCompleteDelegate значение FOnPurchaseCheckoutComplete::CreateUObject(this, &UInAppPurchaseCallbackProxy2::OnCheckoutComplete)
44         Объявляет — FPurchaseCheckoutRequest CheckoutRequest = FPurchaseCheckoutRequest();
45         Вызывает CheckoutRequest.AddPurchaseOffer("", ProductRequest.ProductIdentifier, 1, ProductRequest.bIsConsumable)
46         Записывает в PurchasingPlayer значение (*PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId()).AsShared()
47         Вызывает PurchaseInterface->Checkout(*PurchasingPlayer, CheckoutRequest, InAppPurchaseCompleteDelegate)
49       Иначе
51         Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
54     Иначе
56       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
59   Иначе
61     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
64   Если (bFailedToEvenSubmit)
66     Вызывает OnPurchaseComplete()
```

<a id="sym-558436"></a>

## UInAppPurchaseCallbackProxy2::TriggerGetUnprocessedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 71 · function

```
void UInAppPurchaseCallbackProxy2::TriggerGetUnprocessedPurchases(APlayerController * PlayerController)
```

AST · строки 71–106

```
73 Записывает в WorldPtr значение nullptr
74 Объявляет — APlayerState* PlayerState = nullptr;
75 Если (PlayerController != nullptr)
77   Записывает в WorldPtr значение PlayerController->GetWorld()
78   Записывает в PlayerState значение ToRawPtr(PlayerController->PlayerState)
81 Если (PlayerState != nullptr)
83   Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
85     Записывает в PurchaseInterface значение OnlineSub->GetPurchaseInterface()
86     Если (PurchaseInterface.IsValid())
88       Вызывает check(PlayerController)
89       Записывает в PurchasingPlayer значение (*PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId()).AsShared()
90       Вызывает OnCheckoutComplete(FOnlineError(true), MakeShared<FPurchaseReceipt>())
92     Иначе
94       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
97   Иначе
99     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
102 Иначе
104   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
```

<a id="sym-558437"></a>

## UInAppPurchaseCallbackProxy2::TriggerGetOwnedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 108 · function

```
void UInAppPurchaseCallbackProxy2::TriggerGetOwnedPurchases(APlayerController * PlayerController)
```

AST · строки 108–146

```
110 Записывает в bFailedToEvenSubmit значение true
111 Записывает в WorldPtr значение nullptr
112 Если (PlayerController)
114   Записывает в WorldPtr значение PlayerController->GetWorld()
115   Если (APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState))
117     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
119       Записывает в PurchaseInterface значение OnlineSub->GetPurchaseInterface()
120       Если (PurchaseInterface.IsValid())
122         Вызывает check(PlayerController)
123         Записывает в PurchasingPlayer значение (*PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId()).AsShared()
124         Вызывает PurchaseInterface->QueryReceipts(*PurchasingPlayer, false, FOnQueryReceiptsComplete::CreateUObject(this, &UInAppPurchaseCallbackProxy2::OnQueryReceiptsComplete))
126       Иначе
128         Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
131     Иначе
133       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
136   Иначе
138     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
141   Если (bFailedToEvenSubmit)
143     Вызывает OnPurchaseComplete()
```

<a id="sym-558438"></a>

## UInAppPurchaseCallbackProxy2::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 148 · function

```
void UInAppPurchaseCallbackProxy2::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

AST · строки 148–200

```
151 Объявляет — TArray<FPurchaseReceipt> OutReceipts;
152 Записывает в bWasSuccessful значение false
153 Объявляет — bool bWasSuccessfulLocal = Result.WasSuccessful();
154 Записывает в SavedPurchaseStatus значение ::PurchaseStatusFromOnlineError(Result)
155 Если (bWasSuccessfulLocal)
157   Если (PurchaseInterface.IsValid())
159     Если (PurchasingPlayer.IsValid())
162       Вызывает PurchaseInterface->GetReceipts(*PurchasingPlayer, OutReceipts)
163       Перебор — for (FPurchaseReceipt& CurrentReceipt : OutReceipts)
165         Если (CurrentReceipt.TransactionState == EPurchaseTransactionState::Purchased || CurrentReceipt.TransactionState == EPurchaseTransactionState::Restored)
168           Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - FinalizingPurchase"), ELogVerbosity::Warning)
169           Вызывает PurchaseInterface->FinalizePurchase(*PurchasingPlayer, CurrentReceipt.TransactionId)
170           Записывает в bWasSuccessful значение bWasSuccessfulLocal
174     Иначе
176       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Invalid or uninitialized PurchasingPlayer"), ELogVerbosity::Warning)
181 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Emptying savedreceipts"), ELogVerbosity::Warning)
182 Вызывает SavedReceipts.Empty()
184 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Iterating OutReceipts"), ELogVerbosity::Warning)
185 Перебор — for(FPurchaseReceipt& CurrentReceipt : OutReceipts)
187   Если (CurrentReceipt.TransactionState == EPurchaseTransactionState::Purchased || CurrentReceipt.TransactionState == EPurchaseTransactionState::Restored)
190     Объявляет — FInAppPurchaseReceiptInfo2& ReceiptInfo = SavedReceipts.AddDefaulted_GetRef();
192     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Writing Receipt to savedreceipts"), ELogVerbosity::Warning)
193     Записывает в ReceiptInfo.ItemId значение CurrentReceipt.ReceiptOffers[0].LineItems[0].UniqueId
194     Записывает в ReceiptInfo.ItemName значение CurrentReceipt.ReceiptOffers[0].LineItems[0].ItemName
195     Записывает в ReceiptInfo.ValidationInfo значение CurrentReceipt.ReceiptOffers[0].LineItems[0].ValidationInfo
198 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Calling OnPurchaseCOmplete"), ELogVerbosity::Warning)
199 Вызывает OnPurchaseComplete()
```

<a id="sym-558439"></a>

## UInAppPurchaseCallbackProxy2::OnPurchaseComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 202 · function

```
void UInAppPurchaseCallbackProxy2::OnPurchaseComplete()
```

AST · строки 202–219

```
204 Если (UWorld* World = WorldPtr.Get())
206   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.DelayInAppPurchaseComplete"), STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseComplete, STATGROUP_TaskGraphTasks)
208   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { OnInAppPurchaseComplete_Delayed(); }), GET_STATID(STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseComplete), nullptr, ENamedThreads::GameThread )
```

<a id="sym-558440"></a>

## UInAppPurchaseCallbackProxy2::OnPurchaseComplete::__anon0f0bf1c10102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 209 · function

```
UInAppPurchaseCallbackProxy2::OnPurchaseComplete::__anon0f0bf1c10102()
```

Лямбда AST · строки 209–213

```
209 Захват лямбды — [this]
211 Вызывает OnInAppPurchaseComplete_Delayed()
```

<a id="sym-558441"></a>

## UInAppPurchaseCallbackProxy2::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 221 · function

```
void UInAppPurchaseCallbackProxy2::OnQueryReceiptsComplete(const FOnlineError & Result)
```

AST · строки 221–228

```
223 Вызывает SavedReceipts.Empty()
224 Записывает в bWasSuccessful значение Result.WasSuccessful()
225 Записывает в SavedPurchaseStatus значение ::PurchaseStatusFromOnlineError(Result)
227 Вызывает OnPurchaseComplete()
```

<a id="sym-558442"></a>

## UInAppPurchaseCallbackProxy2::OnInAppPurchaseComplete_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 230 · function

```
void UInAppPurchaseCallbackProxy2::OnInAppPurchaseComplete_Delayed()
```

AST · строки 230–241

```
233 Если (bWasSuccessful)
235   Вызывает OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipts)
237 Иначе
239   Вызывает OnFailure.Broadcast(SavedPurchaseStatus, SavedReceipts)
```

<a id="sym-558443"></a>

## UInAppPurchaseCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 243 · function

```
void UInAppPurchaseCallbackProxy2::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Super::BeginDestroy()
```

<a id="sym-558444"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 248 · function

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchase(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

AST · строки 248–254

```
250 Объявляет — UInAppPurchaseCallbackProxy2* Proxy = NewObject<UInAppPurchaseCallbackProxy2>();
251 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
252 Вызывает Proxy->Trigger(PlayerController, ProductRequest)
253 Возвращает Proxy
```

<a id="sym-558445"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseUnprocessedPurchases

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 256 · function

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseUnprocessedPurchases(class APlayerController * PlayerController)
```

AST · строки 256–262

```
258 Объявляет — UInAppPurchaseCallbackProxy2* Proxy = NewObject<UInAppPurchaseCallbackProxy2>();
259 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
260 Вызывает Proxy->TriggerGetUnprocessedPurchases(PlayerController)
261 Возвращает Proxy
```

<a id="sym-558446"></a>

## UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseQueryOwned

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCallbackProxy2.cpp, строка 264 · function

```
UInAppPurchaseCallbackProxy2 * UInAppPurchaseCallbackProxy2::CreateProxyObjectForInAppPurchaseQueryOwned(class APlayerController * PlayerController)
```

AST · строки 264–270

```
266 Объявляет — UInAppPurchaseCallbackProxy2* Proxy = NewObject<UInAppPurchaseCallbackProxy2>();
267 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
268 Вызывает Proxy->TriggerGetOwnedPurchases(PlayerController)
269 Возвращает Proxy
```

<a id="sym-558447"></a>

## UInAppPurchaseCheckoutCallbackProxy::UInAppPurchaseCheckoutCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 16 · function

```
UInAppPurchaseCheckoutCallbackProxy::UInAppPurchaseCheckoutCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-558448"></a>

## UInAppPurchaseCheckoutCallbackProxy::ClearPreviousResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 21 · function

```
void UInAppPurchaseCheckoutCallbackProxy::ClearPreviousResult()
```

AST · строки 21–26

```
23 Вызывает SavedReceipt.Reset()
24 Записывает в SavedPurchaseStatus значение EInAppPurchaseStatus::Failed
25 Записывает в WorldPtr значение nullptr
```

<a id="sym-558449"></a>

## UInAppPurchaseCheckoutCallbackProxy::TriggerCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 29 · function

```
void UInAppPurchaseCheckoutCallbackProxy::TriggerCheckout(APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

AST с фрагментами · строки 29–88

```
31 Вызывает ClearPreviousResult()
33 Если (PlayerController == nullptr)
35   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
36   Завершает вызов без значения
39 Записывает в WorldPtr значение PlayerController->GetWorld()
41 Объявляет — bool bFailedToEvenSubmit = true;
42 Операция — ON_SCOPE_EXIT { if (bFailedToEvenSubmit) { OnPurchaseComplete(); } }
50 Объявляет — APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState);
52 Если (PlayerState == nullptr)
54   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
55   Завершает вызов без значения
58 Объявляет — IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr;
59 Если (OnlineSub == nullptr)
61   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
62   Завершает вызов без значения
65 Объявляет — IOnlinePurchasePtr PurchaseInterface = OnlineSub->GetPurchaseInterface();
66 Если (!PurchaseInterface.IsValid())
68   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
69   Завершает вызов без значения
72 Если ( FUniqueNetIdRepl PurchasingPlayer = PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId(); PurchasingPlayer.IsValid())
74   Записывает в bFailedToEvenSubmit значение false
77   Объявляет — FOnPurchaseCheckoutComplete InAppPurchaseCompleteDelegate = FOnPurchaseCheckoutComplete::CreateUObject(this, &UInAppPurchaseCheckoutCallbackProxy::OnCheckoutComplete);
80   Объявляет — FPurchaseCheckoutRequest CheckoutRequest = FPurchaseCheckoutRequest();
81   Вызывает CheckoutRequest.AddPurchaseOffer("", ProductRequest.ProductIdentifier, 1, ProductRequest.bIsConsumable)
82   Вызывает PurchaseInterface->Checkout(*PurchasingPlayer, CheckoutRequest, InAppPurchaseCompleteDelegate)
84 Иначе
86   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player UniqueNetId"), ELogVerbosity::Warning)
```

<a id="sym-558450"></a>

## UInAppPurchaseCheckoutCallbackProxy::OnCheckoutComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 90 · function

```
void UInAppPurchaseCheckoutCallbackProxy::OnCheckoutComplete(const FOnlineError & Result,const TSharedRef<FPurchaseReceipt> & Receipt)
```

AST · строки 90–114

```
92 Объявляет — bool bWasSuccessful = Result.WasSuccessful();
93 Записывает в SavedPurchaseStatus значение PurchaseStatusFromOnlineError(Result)
95 Если (bWasSuccessful)
97   Объявляет — FInAppPurchaseReceiptInfo2 ReceiptInfo;
99   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Success: Storing receipt"), ELogVerbosity::Log)
100   Записывает в ReceiptInfo.ItemId значение Receipt->ReceiptOffers[0].LineItems[0].UniqueId
101   Записывает в ReceiptInfo.ItemName значение Receipt->ReceiptOffers[0].LineItems[0].ItemName
102   Записывает в ReceiptInfo.ValidationInfo значение Receipt->ReceiptOffers[0].LineItems[0].ValidationInfo
103   Записывает в ReceiptInfo.TransactionIdentifier значение Receipt->TransactionId
105   Записывает в SavedReceipt значение MoveTemp(ReceiptInfo)
107 Иначе
109   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnCheckoutComplete - Failure: Emptying saved receipts"), ELogVerbosity::Log)
110   Вызывает SavedReceipt.Reset()
113 Вызывает OnPurchaseComplete()
```

<a id="sym-558451"></a>

## UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 116 · function

```
void UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete()
```

AST · строки 116–138

```
118 Если (UWorld* World = WorldPtr.Get())
120   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.DelayInAppPurchaseComplete"), STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseComplete, STATGROUP_TaskGraphTasks)
122   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { if (SavedReceipt.IsSet()) { OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipt.GetValue()); } else { OnFailure.Broadcast(SavedPurchaseStatus, FInAppPurchaseReceiptInfo2()); } }), GET_STATID(STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseComplete), nullptr, ENamedThreads::GameThread )
```

<a id="sym-558452"></a>

## UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete::__anond08f21850102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 123 · function

```
UInAppPurchaseCheckoutCallbackProxy::OnPurchaseComplete::__anond08f21850102()
```

Лямбда AST · строки 123–132

```
123 Захват лямбды — [this]
124 Если (SavedReceipt.IsSet())
126   Вызывает OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipt.GetValue())
128 Иначе
130   Вызывает OnFailure.Broadcast(SavedPurchaseStatus, FInAppPurchaseReceiptInfo2())
```

<a id="sym-558453"></a>

## UInAppPurchaseCheckoutCallbackProxy::CreateProxyObjectForInAppPurchaseCheckout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseCheckoutCallbackProxy.cpp, строка 140 · function

```
UInAppPurchaseCheckoutCallbackProxy * UInAppPurchaseCheckoutCallbackProxy::CreateProxyObjectForInAppPurchaseCheckout(class APlayerController * PlayerController,const FInAppPurchaseProductRequest2 & ProductRequest)
```

AST · строки 140–146

```
142 Объявляет — UInAppPurchaseCheckoutCallbackProxy* Proxy = NewObject<UInAppPurchaseCheckoutCallbackProxy>();
143 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
144 Вызывает Proxy->TriggerCheckout(PlayerController, ProductRequest)
145 Возвращает Proxy
```

<a id="sym-558454"></a>

## PurchaseStatusFromOnlineError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseDataTypes.cpp, строка 9 · function

```
EInAppPurchaseStatus PurchaseStatusFromOnlineError(const FOnlineError & OnlineError)
```

AST · строки 9–33

```
11 Если (OnlineError.bSucceeded)
13   Возвращает EInAppPurchaseStatus::Purchased
15 Иначе
15   Если (OnlineError.ErrorCode.Equals(TEXT("com.epicgames.purchase.failure")))
17     Возвращает EInAppPurchaseStatus::Failed
19   Иначе
19     Если (OnlineError.ErrorCode.Equals(TEXT("com.epicgames.catalog_helper.user_cancelled")))
21       Возвращает EInAppPurchaseStatus::Canceled
23     Иначе
23       Если (OnlineError.ErrorCode.Equals(TEXT("com.epicgames.purchase.deferred")))
25         Возвращает EInAppPurchaseStatus::Deferred
27       Иначе
27         Если (OnlineError.ErrorCode.Equals(TEXT("com.epicgames.purchase.invalid")))
29           Возвращает EInAppPurchaseStatus::Invalid
32 Возвращает EInAppPurchaseStatus::Failed
```

<a id="sym-558455"></a>

## UInAppPurchaseFinalizeProxy::UInAppPurchaseFinalizeProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseFinalizeProxy.cpp, строка 15 · function

```
UInAppPurchaseFinalizeProxy::UInAppPurchaseFinalizeProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-558456"></a>

## UInAppPurchaseFinalizeProxy::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseFinalizeProxy.cpp, строка 21 · function

```
void UInAppPurchaseFinalizeProxy::Trigger(const FInAppPurchaseReceiptInfo2 & InAppPurchaseReceipt,APlayerController * PlayerController)
```

AST · строки 21–61

```
23 Объявляет — APlayerState* PlayerState = nullptr;
24 Если (PlayerController == nullptr)
26   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - Invalid player controller"), ELogVerbosity::Warning)
27   Завершает вызов без значения
30 Записывает в PlayerState значение ToRawPtr(PlayerController->PlayerState)
32 Если (PlayerState == nullptr)
34   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
35   Завершает вызов без значения
38 Объявляет — IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr;
39 Если (OnlineSub == nullptr)
41   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
42   Завершает вызов без значения
45 Объявляет — IOnlinePurchasePtr PurchaseInterface = OnlineSub->GetPurchaseInterface();
46 Если (!PurchaseInterface.IsValid())
48   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
49   Завершает вызов без значения
52 Если (FUniqueNetIdRepl PurchasingPlayer = PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId(); PurchasingPlayer.IsValid())
54   Вызывает PurchaseInterface->FinalizePurchase(*PurchasingPlayer, InAppPurchaseReceipt.TransactionIdentifier, InAppPurchaseReceipt.ValidationInfo)
55   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - In-App Purchase finalized"), ELogVerbosity::Log)
57 Иначе
59   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseFinalizeProxy::Trigger - Innvalid player UniqueNetId"), ELogVerbosity::Warning)
```

<a id="sym-558457"></a>

## UInAppPurchaseFinalizeProxy::CreateProxyObjectForInAppPurchaseFinalize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseFinalizeProxy.cpp, строка 63 · function

```
UInAppPurchaseFinalizeProxy * UInAppPurchaseFinalizeProxy::CreateProxyObjectForInAppPurchaseFinalize(const FInAppPurchaseReceiptInfo2 & InAppPurchaseReceipt,class APlayerController * PlayerController)
```

AST · строки 63–69

```
65 Объявляет — UInAppPurchaseFinalizeProxy* Proxy = NewObject<UInAppPurchaseFinalizeProxy>();
66 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
67 Вызывает Proxy->Trigger(InAppPurchaseReceipt, PlayerController)
68 Возвращает Proxy
```

<a id="sym-558458"></a>

## UInAppPurchaseQueryCallbackProxy2::UInAppPurchaseQueryCallbackProxy2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 15 · function

```
UInAppPurchaseQueryCallbackProxy2::UInAppPurchaseQueryCallbackProxy2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-558459"></a>

## UInAppPurchaseQueryCallbackProxy2::TriggerQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 20 · function

```
void UInAppPurchaseQueryCallbackProxy2::TriggerQuery(APlayerController * PlayerController,const TArray<FString> & ProductIdentifiers)
```

AST · строки 20–71

```
22 Объявляет — bool bFailedToEvenSubmit = true;
24 Записывает в WorldPtr значение nullptr
25 Если (PlayerController)
27   Записывает в WorldPtr значение PlayerController->GetWorld()
28   Если (APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState))
30     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
32       Объявляет — IOnlineStoreV2Ptr StoreInterface = OnlineSub->GetStoreV2Interface();
33       Если (StoreInterface.IsValid())
35         Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - GetUniqueNetIdFromCachedControllerId"), ELogVerbosity::Log)
36         Вызывает check(PlayerController)
37         Объявляет — FUniqueNetIdRepl QueryingPlayer = PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId();
39         Если (QueryingPlayer.IsValid())
41           Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Querying Store Interface"), ELogVerbosity::Log)
42           Записывает в bFailedToEvenSubmit значение false
43           Вызывает StoreInterface->QueryOffersById(*QueryingPlayer, ProductIdentifiers, FOnQueryOnlineStoreOffersComplete::CreateUObject(this, &UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead))
45         Иначе
47           Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Invalid UniqueNetId"), ELogVerbosity::Warning)
50       Иначе
52         Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - In App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
55     Иначе
57       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
60   Иначе
62     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Invalid player state"), ELogVerbosity::Warning)
65   Если (bFailedToEvenSubmit)
67     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Failed to even submit"), ELogVerbosity::Warning)
68     Вызывает OnInAppPurchaseRead(false, TArray<FUniqueOfferId>(), FString())
```

<a id="sym-558460"></a>

## UInAppPurchaseQueryCallbackProxy2::CreateProxyProductInformation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 73 · function

```
void UInAppPurchaseQueryCallbackProxy2::CreateProxyProductInformation(TArray<FOnlineStoreOfferRef> & SourceArray,TArray<FOnlineProxyStoreOffer> & TargetArray)
```

AST · строки 73–100

```
75 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - CreateProxyInformation"), ELogVerbosity::Log)
76 Вызывает TargetArray.Empty()
77 Перебор — for (FOnlineStoreOfferRef SourceProduct : SourceArray)
79   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - CreateProxyInformation In Loop"), ELogVerbosity::Log)
80   Объявляет — FOnlineProxyStoreOffer CurrentProduct;
82   Записывает в CurrentProduct.OfferId значение SourceProduct->OfferId
83   Записывает в CurrentProduct.Title значение SourceProduct->Title
84   Записывает в CurrentProduct.Description значение SourceProduct->Description
85   Записывает в CurrentProduct.LongDescription значение SourceProduct->LongDescription
86   Записывает в CurrentProduct.RegularPriceText значение SourceProduct->RegularPriceText
87   Записывает в CurrentProduct.RegularPrice значение int32(SourceProduct->RegularPrice)
88   Записывает в CurrentProduct.PriceText значение SourceProduct->PriceText
89   Записывает в CurrentProduct.NumericPrice значение int32(SourceProduct->NumericPrice)
90   Записывает в CurrentProduct.CurrencyCode значение SourceProduct->CurrencyCode
91   Записывает в CurrentProduct.ReleaseDate значение SourceProduct->ReleaseDate
92   Записывает в CurrentProduct.ExpirationDate значение SourceProduct->ExpirationDate
93   Записывает в CurrentProduct.DiscountType значение (EOnlineProxyStoreOfferDiscountType)SourceProduct->DiscountType
94   Записывает в CurrentProduct.DynamicFields значение SourceProduct->DynamicFields
96   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Adding Product"), ELogVerbosity::Log)
97   Вызывает TargetArray.Add(CurrentProduct)
98   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::TriggerQuery - Done Adding Product"), ELogVerbosity::Log)
```

<a id="sym-558461"></a>

## UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 102 · function

```
void UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead(bool bWasSuccessful,const TArray<FUniqueOfferId> & OfferIds,const FString & Error)
```

AST · строки 102–141

```
104 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - Start"), ELogVerbosity::Log)
105 Записывает в bSavedWasSuccessful значение false
106 Если (bWasSuccessful)
108   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - WasSuccessful"), ELogVerbosity::Log)
109   Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
111     Объявляет — IOnlineStoreV2Ptr StoreInterface = OnlineSub->GetStoreV2Interface();
112     Если (StoreInterface.IsValid())
114       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - Interface is good"), ELogVerbosity::Log)
115       Объявляет — TArray<FOnlineStoreOfferRef> LocalProductInformation;
116       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - Getting Cached Offers"), ELogVerbosity::Log)
117       Вызывает StoreInterface->GetOffers(LocalProductInformation)
118       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - Converting to proxy store offer"), ELogVerbosity::Log)
119       Вызывает CreateProxyProductInformation(LocalProductInformation, SavedProductInformation)
120       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead - Done"), ELogVerbosity::Log)
121       Записывает в bSavedWasSuccessful значение true
126 Если (UWorld* World = WorldPtr.Get())
128   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.DelayInAppPurchaseRead"), STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseRead, STATGROUP_TaskGraphTasks)
130   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this](){ OnInAppPurchaseRead_Delayed(); }), GET_STATID(STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseRead), nullptr, ENamedThreads::GameThread )
```

<a id="sym-558462"></a>

## UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead::__anonf841de970102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 131 · function

```
UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead::__anonf841de970102()
```

Лямбда AST · строки 131–135

```
131 Захват лямбды — [this]
133 Вызывает OnInAppPurchaseRead_Delayed()
```

<a id="sym-558463"></a>

## UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 143 · function

```
void UInAppPurchaseQueryCallbackProxy2::OnInAppPurchaseRead_Delayed()
```

AST · строки 143–153

```
145 Если (bSavedWasSuccessful)
147   Вызывает OnSuccess.Broadcast(SavedProductInformation)
149 Иначе
151   Вызывает OnFailure.Broadcast(SavedProductInformation)
```

<a id="sym-558464"></a>

## UInAppPurchaseQueryCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 155 · function

```
void UInAppPurchaseQueryCallbackProxy2::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Super::BeginDestroy()
```

<a id="sym-558465"></a>

## UInAppPurchaseQueryCallbackProxy2::CreateProxyObjectForInAppPurchaseQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseQueryCallbackProxy2.cpp, строка 160 · function

```
UInAppPurchaseQueryCallbackProxy2 * UInAppPurchaseQueryCallbackProxy2::CreateProxyObjectForInAppPurchaseQuery(class APlayerController * PlayerController,const TArray<FString> & ProductIdentifiers)
```

AST · строки 160–166

```
162 Объявляет — UInAppPurchaseQueryCallbackProxy2* Proxy = NewObject<UInAppPurchaseQueryCallbackProxy2>();
163 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
164 Вызывает Proxy->TriggerQuery(PlayerController, ProductIdentifiers)
165 Возвращает Proxy
```

<a id="sym-558466"></a>

## UInAppPurchaseReceiptsCallbackProxy::UInAppPurchaseReceiptsCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 16 · function

```
UInAppPurchaseReceiptsCallbackProxy::UInAppPurchaseReceiptsCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-558467"></a>

## UInAppPurchaseReceiptsCallbackProxy::ClearPreviousResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 21 · function

```
void UInAppPurchaseReceiptsCallbackProxy::ClearPreviousResult()
```

AST · строки 21–27

```
23 Записывает в bWasSuccessful значение false
24 Записывает в SavedPurchaseStatus значение EInAppPurchaseStatus::Failed
25 Вызывает SavedReceipts.Empty()
26 Записывает в WorldPtr значение nullptr
```

<a id="sym-558468"></a>

## UInAppPurchaseReceiptsCallbackProxy::TriggerGetKnownReceipts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 29 · function

```
void UInAppPurchaseReceiptsCallbackProxy::TriggerGetKnownReceipts(APlayerController * PlayerController)
```

AST · строки 29–70

```
31 Вызывает ClearPreviousResult()
33 Если (PlayerController == nullptr)
35   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
36   Завершает вызов без значения
39 Записывает в WorldPtr значение PlayerController->GetWorld()
40 Объявляет — APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState);
42 Если (PlayerState == nullptr)
44   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
45   Завершает вызов без значения
48 Объявляет — IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr;
49 Если (OnlineSub == nullptr)
51   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
52   Завершает вызов без значения
55 Объявляет — IOnlinePurchasePtr PurchaseInterface = OnlineSub->GetPurchaseInterface();
56 Если (!PurchaseInterface.IsValid())
58   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
59   Завершает вызов без значения
62 Если (FUniqueNetIdRepl PurchasingPlayer = PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId(); PurchasingPlayer.IsValid())
64   Вызывает OnQueryReceiptsComplete(FOnlineError(true), PurchasingPlayer->AsShared())
66 Иначе
68   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player UniqueNetId"), ELogVerbosity::Warning)
```

<a id="sym-558469"></a>

## UInAppPurchaseReceiptsCallbackProxy::TriggerGetOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 72 · function

```
void UInAppPurchaseReceiptsCallbackProxy::TriggerGetOwnedProducts(APlayerController * PlayerController,bool bRestorePurchases)
```

AST с фрагментами · строки 72–122

```
74 Вызывает ClearPreviousResult()
76 Если (PlayerController == nullptr)
78   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid  player controller"), ELogVerbosity::Warning)
79   Завершает вызов без значения
82 Записывает в WorldPtr значение PlayerController->GetWorld()
83 Объявляет — bool bFailedToEvenSubmit = true;
84 Операция — ON_SCOPE_EXIT { if (bFailedToEvenSubmit) { OnQueryComplete(); } }
92 Объявляет — APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState);
94 Если (PlayerState == nullptr)
96   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player state"), ELogVerbosity::Warning)
97   Завершает вызов без значения
100 Объявляет — IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr;
101 Если (OnlineSub == nullptr)
103   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
104   Завершает вызов без значения
107 Объявляет — IOnlinePurchasePtr PurchaseInterface = OnlineSub->GetPurchaseInterface();
108 Если (!PurchaseInterface.IsValid())
110   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
111   Завершает вызов без значения
113 Если (FUniqueNetIdRepl PurchasingPlayer = PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId(); PurchasingPlayer.IsValid())
115   Записывает в bFailedToEvenSubmit значение false
116   Вызывает PurchaseInterface->QueryReceipts(*PurchasingPlayer, bRestorePurchases, FOnQueryReceiptsComplete::CreateUObject(this, &UInAppPurchaseReceiptsCallbackProxy::OnQueryReceiptsComplete, FUniqueNetIdWeakPtr(PurchasingPlayer->AsShared())))
118 Иначе
120   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid player UniqueNetId"), ELogVerbosity::Warning)
```

<a id="sym-558470"></a>

## UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 124 · function

```
void UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete()
```

AST · строки 124–146

```
126 Если (UWorld* World = WorldPtr.Get())
128   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.DelayInAppQueryReceiptsComplete"), STAT_FSimpleDelegateGraphTask_DelayInAppQueryReceiptsComplete, STATGROUP_TaskGraphTasks)
130   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { if (bWasSuccessful) { OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipts); } else { OnFailure.Broadcast(SavedPurchaseStatus, SavedReceipts); } }), GET_STATID(STAT_FSimpleDelegateGraphTask_DelayInAppQueryReceiptsComplete), nullptr, ENamedThreads::GameThread )
```

<a id="sym-558471"></a>

## UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete::__anon5949a2ae0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 131 · function

```
UInAppPurchaseReceiptsCallbackProxy::OnQueryComplete::__anon5949a2ae0102()
```

Лямбда AST · строки 131–140

```
131 Захват лямбды — [this]
132 Если (bWasSuccessful)
134   Вызывает OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipts)
136 Иначе
138   Вызывает OnFailure.Broadcast(SavedPurchaseStatus, SavedReceipts)
```

<a id="sym-558472"></a>

## UInAppPurchaseReceiptsCallbackProxy::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 148 · function

```
void UInAppPurchaseReceiptsCallbackProxy::OnQueryReceiptsComplete(const FOnlineError & Result,FUniqueNetIdWeakPtr PurchasingPlayerWeak)
```

AST · строки 148–191

```
150 Записывает в bWasSuccessful значение Result.WasSuccessful()
151 Записывает в SavedPurchaseStatus значение PurchaseStatusFromOnlineError(Result)
153 Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
155   Объявляет — IOnlinePurchasePtr PurchaseInterface = OnlineSub->GetPurchaseInterface();
156   Если (PurchaseInterface.IsValid())
158     Если (FUniqueNetIdPtr PurchasingPlayer = PurchasingPlayerWeak.Pin())
160       Объявляет — TArray<FPurchaseReceipt> Receipts;
161       Вызывает PurchaseInterface->GetReceipts(*PurchasingPlayer, Receipts)
163       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnQueryReceiptsComplete - Storing Receipts"), ELogVerbosity::Log)
165       Перебор — for (const auto& Receipt : Receipts)
167         Объявляет — FInAppPurchaseReceiptInfo2& ReceiptInfo = SavedReceipts.AddDefaulted_GetRef();
169         Записывает в ReceiptInfo.ItemId значение Receipt.ReceiptOffers[0].LineItems[0].UniqueId
170         Записывает в ReceiptInfo.ItemName значение Receipt.ReceiptOffers[0].LineItems[0].ItemName
171         Записывает в ReceiptInfo.ValidationInfo значение Receipt.ReceiptOffers[0].LineItems[0].ValidationInfo
172         Записывает в ReceiptInfo.TransactionIdentifier значение Receipt.TransactionId
175     Иначе
177       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::OnQueryReceiptsComplete - Unknown PurchaseingPlayer"), ELogVerbosity::Warning)
180   Иначе
182     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
185 Иначе
187   Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseCallbackProxy::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
190 Вызывает OnQueryComplete()
```

<a id="sym-558473"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseGetKnownReceipts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 193 · function

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseGetKnownReceipts(class APlayerController * PlayerController)
```

AST · строки 193–199

```
195 Объявляет — UInAppPurchaseReceiptsCallbackProxy* Proxy = NewObject<UInAppPurchaseReceiptsCallbackProxy>();
196 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
197 Вызывает Proxy->TriggerGetKnownReceipts(PlayerController)
198 Возвращает Proxy
```

<a id="sym-558474"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseQueryOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 201 · function

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseQueryOwnedProducts(class APlayerController * PlayerController)
```

AST · строки 201–207

```
203 Объявляет — UInAppPurchaseReceiptsCallbackProxy* Proxy = NewObject<UInAppPurchaseReceiptsCallbackProxy>();
204 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
205 Вызывает Proxy->TriggerGetOwnedProducts(PlayerController, false)
206 Возвращает Proxy
```

<a id="sym-558475"></a>

## UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseRestoreOwnedProducts

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseReceiptsCallbackProxy.cpp, строка 209 · function

```
UInAppPurchaseReceiptsCallbackProxy * UInAppPurchaseReceiptsCallbackProxy::CreateProxyObjectForInAppPurchaseRestoreOwnedProducts(class APlayerController * PlayerController)
```

AST · строки 209–215

```
211 Объявляет — UInAppPurchaseReceiptsCallbackProxy* Proxy = NewObject<UInAppPurchaseReceiptsCallbackProxy>();
212 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
213 Вызывает Proxy->TriggerGetOwnedProducts(PlayerController, true)
214 Возвращает Proxy
```

<a id="sym-558476"></a>

## UInAppPurchaseRestoreCallbackProxy2::UInAppPurchaseRestoreCallbackProxy2

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 16 · function

```
UInAppPurchaseRestoreCallbackProxy2::UInAppPurchaseRestoreCallbackProxy2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в WorldPtr значение nullptr
```

<a id="sym-558477"></a>

## UInAppPurchaseRestoreCallbackProxy2::Trigger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 23 · function

```
void UInAppPurchaseRestoreCallbackProxy2::Trigger(const TArray<FInAppPurchaseProductRequest2> & ConsumableProductFlags,APlayerController * PlayerController)
```

AST · строки 23–66

```
25 Записывает в bWasSuccessful значение false
26 Объявляет — bool bFailedToEvenSubmit = true;
28 Записывает в WorldPtr значение nullptr
29 Если (PlayerController)
31   Записывает в WorldPtr значение PlayerController->GetWorld()
32   Если (APlayerState* PlayerState = ToRawPtr(PlayerController->PlayerState))
34     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
36       Записывает в PurchaseInterface значение OnlineSub->GetPurchaseInterface()
37       Если (PurchaseInterface.IsValid())
39         Записывает в bFailedToEvenSubmit значение false
41         Вызывает check(PlayerController)
42         Записывает в PurchasingPlayer значение (*PlayerController->GetLocalPlayer()->GetUniqueNetIdFromCachedControllerId()).AsShared()
43         Вызывает PurchaseInterface->QueryReceipts(*PurchasingPlayer, true, FOnQueryReceiptsComplete::CreateUObject(this, &UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete))
45       Иначе
47         Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseRestoreCallbackProxy2::Trigger - In-App Purchases are not supported by Online Subsystem"), ELogVerbosity::Warning)
50     Иначе
52       Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseRestoreCallbackProxy2::Trigger - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
55   Иначе
57     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseRestoreCallbackProxy2::Trigger - Invalid player state"), ELogVerbosity::Warning)
60   Если (bFailedToEvenSubmit)
62     Записывает в bWasSuccessful значение false
63     Вызывает OnInAppPurchaseRestoreComplete()
```

<a id="sym-558478"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 68 · function

```
void UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete(const FOnlineError & Result)
```

AST · строки 68–103

```
71 Записывает в bWasSuccessful значение Result.WasSuccessful()
72 Записывает в SavedPurchaseStatus значение ::PurchaseStatusFromOnlineError(Result)
73 Вызывает check(PurchaseInterface.IsValid())
76 Объявляет — TArray<FPurchaseReceipt> OutReceipts;
77 Вызывает PurchaseInterface->GetReceipts(*PurchasingPlayer, OutReceipts)
78 Перебор — for (FPurchaseReceipt& CurrentReceipt : OutReceipts)
80   Если (CurrentReceipt.TransactionState == EPurchaseTransactionState::Restored)
82     Записывает в SavedPurchaseStatus значение EInAppPurchaseStatus::Restored
86 Вызывает SavedReceipts.Empty()
88 Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete - Iterating OutReceipts"), ELogVerbosity::Log)
89 Перебор — for (FPurchaseReceipt& CurrentReceipt : OutReceipts)
91   Если (CurrentReceipt.TransactionState == EPurchaseTransactionState::Restored)
93     Объявляет — FInAppPurchaseRestoreInfo2& ReceiptInfo = SavedReceipts.AddDefaulted_GetRef();
95     Вызывает FFrame::KismetExecutionMessage(TEXT("UInAppPurchaseRestoreCallbackProxy2::OnQueryReceiptsComplete - Writing Receipt to savedreceipts"), ELogVerbosity::Log)
96     Записывает в ReceiptInfo.ItemId значение CurrentReceipt.ReceiptOffers[0].LineItems[0].UniqueId
97     Записывает в ReceiptInfo.ItemName значение CurrentReceipt.ReceiptOffers[0].LineItems[0].ItemName
98     Записывает в ReceiptInfo.ValidationInfo значение CurrentReceipt.ReceiptOffers[0].LineItems[0].ValidationInfo
102 Вызывает OnInAppPurchaseRestoreComplete()
```

<a id="sym-558479"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 105 · function

```
void UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete()
```

AST · строки 105–122

```
107 Если (UWorld* World = WorldPtr.Get())
109   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.DelayInAppPurchaseRestoreComplete"), STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseRestoreComplete, STATGROUP_TaskGraphTasks)
111   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this](){ OnInAppPurchaseRestoreComplete_Delayed(); }), GET_STATID(STAT_FSimpleDelegateGraphTask_DelayInAppPurchaseRestoreComplete), nullptr, ENamedThreads::GameThread )
```

<a id="sym-558480"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete::__anonb3e2b2650102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 112 · function

```
UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete::__anonb3e2b2650102()
```

Лямбда AST · строки 112–116

```
112 Захват лямбды — [this]
114 Вызывает OnInAppPurchaseRestoreComplete_Delayed()
```

<a id="sym-558481"></a>

## UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 125 · function

```
void UInAppPurchaseRestoreCallbackProxy2::OnInAppPurchaseRestoreComplete_Delayed()
```

AST · строки 125–135

```
127 Если (bWasSuccessful)
129   Вызывает OnSuccess.Broadcast(SavedPurchaseStatus, SavedReceipts)
131 Иначе
133   Вызывает OnFailure.Broadcast(SavedPurchaseStatus, SavedReceipts)
```

<a id="sym-558482"></a>

## UInAppPurchaseRestoreCallbackProxy2::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 137 · function

```
void UInAppPurchaseRestoreCallbackProxy2::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Super::BeginDestroy()
```

<a id="sym-558483"></a>

## UInAppPurchaseRestoreCallbackProxy2::CreateProxyObjectForInAppPurchaseRestore

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/InAppPurchaseRestoreCallbackProxy2.cpp, строка 143 · function

```
UInAppPurchaseRestoreCallbackProxy2 * UInAppPurchaseRestoreCallbackProxy2::CreateProxyObjectForInAppPurchaseRestore(const TArray<FInAppPurchaseProductRequest2> & ConsumableProductFlags,class APlayerController * PlayerController)
```

AST · строки 143–149

```
145 Объявляет — UInAppPurchaseRestoreCallbackProxy2* Proxy = NewObject<UInAppPurchaseRestoreCallbackProxy2>();
146 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
147 Вызывает Proxy->Trigger(ConsumableProductFlags, PlayerController)
148 Возвращает Proxy
```

<a id="sym-558484"></a>

## UIpConnection::UIpConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 102 · function

```
UIpConnection::UIpConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 102–114

```
102 Инициализирует — : Super(ObjectInitializer), SocketErrorDisconnectDelay(5.f), SocketError_SendDelayStartTime(0.f), SocketError_RecvDelayStartTime(0.f), Resolver(MakePimpl<UE::Net::Private::FNetConnectionAddressResolution>())
110 Если (!!CVarNetIpConnectionDisableResolution.GetValueOnAnyThread())
112   Вызывает DisableAddressResolution()
```

<a id="sym-558485"></a>

## UIpConnection::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 116 · function

```
void UIpConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 116–133

```
119 Вызывает Super::InitBase(InDriver, InSocket, InURL, InState, // Use the default packet size/overhead unless overridden by a child class (InMaxPacket == 0 || InMaxPacket > MAX_PACKET_SIZE) ? MAX_PACKET_SIZE : InMaxPacket, InPacketOverhead == 0 ? UDP_HEADER_SIZE : InPacketOverhead)
124 Если (!Resolver->IsAddressResolutionEnabled())
126   Записывает в SocketPrivate значение InSocket->AsShared()
129 Если (CVarNetEnableCongestionControl.GetValueOnAnyThread() > 0)
131   Вызывает NetworkCongestionControl.Emplace(CurrentNetSpeed, uint32(FNetPacketNotify::SequenceHistoryT::Size))
```

<a id="sym-558486"></a>

## UIpConnection::InitLocalConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 135 · function

```
void UIpConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 135–156

```
137 Вызывает InitBase(InDriver, InSocket, InURL, InState, // Use the default packet size/overhead unless overridden by a child class (InMaxPacket == 0 || InMaxPacket > MAX_PACKET_SIZE) ? MAX_PACKET_SIZE : InMaxPacket, InPacketOverhead == 0 ? UDP_HEADER_SIZE : InPacketOverhead)
143 Объявляет — bool bResolverInit = Resolver->InitLocalConnection(InDriver->GetSocketSubsystem(), InSocket, InURL);
145 Если (!bResolverInit)
147   Вызывает Close()
149   Завершает вызов без значения
152 Записывает в RemoteAddr значение Resolver->GetRemoteAddr()
155 Вызывает InitSendBuffer()
```

<a id="sym-558487"></a>

## UIpConnection::InitRemoteConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 158 · function

```
void UIpConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 158–179

```
160 Вызывает SCOPE_CYCLE_COUNTER(Stat_IpConnectionInitRemoteConnection)
163 Вызывает Resolver->DisableAddressResolution()
165 Вызывает InitBase(InDriver, InSocket, InURL, InState, // Use the default packet size/overhead unless overridden by a child class (InMaxPacket == 0 || InMaxPacket > MAX_PACKET_SIZE) ? MAX_PACKET_SIZE : InMaxPacket, InPacketOverhead == 0 ? UDP_HEADER_SIZE : InPacketOverhead)
170 Записывает в RemoteAddr значение InRemoteAddr.Clone()
171 Записывает в URL.Host значение RemoteAddr->ToString(false)
174 Вызывает InitSendBuffer()
177 Вызывает SetClientLoginState( EClientLoginState::LoggingIn )
178 Вызывает SetExpectedClientLoginMsgType( NMT_Hello )
```

<a id="sym-558488"></a>

## UIpConnection::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 181 · function

```
void UIpConnection::Tick(float DeltaSeconds)
```

AST · строки 181–280

```
183 Объявляет — using namespace UE::Net::Private;
185 Если (CVarNetIpConnectionUseSendTasks.GetValueOnAnyThread() != 0)
187   Объявляет — ISocketSubsystem* const SocketSubsystem = Driver->GetSocketSubsystem();
188   Объявляет — TArray<FSocketSendResult> ResultsCopy;
191   Объявляет — FScopeLock ScopeLock(&SocketSendResultsCriticalSection);
193   Если (SocketSendResults.Num())
195     Записывает в ResultsCopy значение MoveTemp(SocketSendResults)
199   Перебор — for (const FSocketSendResult& Result : ResultsCopy)
201     Вызывает HandleSocketSendResult(Result, SocketSubsystem)
206 Если (!TryConsumeAddressResolution())
210   Объявляет — ECheckAddressResolutionResult CheckResult = Resolver->CheckAddressResolution();
211   Если (CheckResult == ECheckAddressResolutionResult::Connected)
213     Объявляет — UIpNetDriver* IpDriver = Cast<UIpNetDriver>(Driver);
216     Вызывает IpDriver->SetSocketAndLocalAddress(Resolver->GetResolutionSocket())
218   Иначе
218     Если (CheckResult == ECheckAddressResolutionResult::Error)
221       Вызывает SetConnectionState(USOCK_Closed)
222       Вызывает Close(ENetCloseResult::AddressResolutionFailed)
228 Если (DeferredCleanupSockets.Num() > 0 && ((LastReceiveRealtime - DeferredCleanupTimeCheck) >= 1.0) && DeferredCleanupSockets.Num() == DeferredCleanupReadyCount)
231   Записывает в DeferredCleanupReadyCount значение 0
233   Вызывает DeferredCleanupSockets.Reset()
236 Вызывает Super::Tick(DeltaSeconds)
238 Ветка препроцессора — #if !UE_BUILD_SHIPPING
239   Если (!!GNetDebugInitialConnect && InTotalPackets == 0 && Driver != nullptr && Driver->ServerConnection != nullptr)
241     Объявляет — const double CurTime = Driver->GetElapsedTime();
242     Объявляет — const double ElapsedLogTime = CurTime - InitialConnectLastLogTime;
244     Если (ElapsedLogTime >= static_cast<double>(GNetDebugInitialConnectLogFrequency))
246       Объявляет — const int32 SendCount = InitialConnectSocketSendCount - InitialConnectLastLogSocketSendCount;
248       Вызывает UE_LOGF(LogNet, Log, "Initial Connect Diagnostics: Sent '%i' packets in last '%f' seconds, no packets received yet.", SendCount, ElapsedLogTime)
251       Записывает в InitialConnectLastLogSocketSendCount значение InitialConnectSocketSendCount
252       Записывает в InitialConnectLastLogTime значение CurTime
257 Если (UIpNetDriver* IpDriver = Cast<UIpNetDriver>(Driver))
259   Если (GNetRecreateSocketTimeoutThreshold != 0.f && GetConnectionState() != EConnectionState::USOCK_Closed && !IsReplay() && !IpDriver->IsServer())
262     Объявляет — const double ElapsedTime = Driver->GetElapsedTime();
263     Объявляет — const double LastRecreateSocketTime = IpDriver->GetLastRecreateSocketTime();
264     Объявляет — const double InitialConnectMultiplier = (ElapsedTime < Driver->InitialConnectTimeout && LastRecreateSocketTime == 0.0) ? 2.0 : 1.0;
265     Объявляет — const double RecreateCooldown = static_cast<double>(GNetRecreateSocketCooldown) * InitialConnectMultiplier;
266     Объявляет — const double CooldownCompareTimeDiff = ElapsedTime - FMath::Max(GetConnectTime(), LastRecreateSocketTime);
267     Объявляет — const double ThresholdCompareTimeDiff = ElapsedTime - FMath::Max(LastReceiveTime, GetLastRecvAckTime());
269     Если (CooldownCompareTimeDiff > RecreateCooldown && ThresholdCompareTimeDiff > GNetRecreateSocketTimeoutThreshold)
271       Объявляет — UE::Net::ERecreateSocketResult Result = IpDriver->RecreateSocket();
273       Вызывает UE_LOGF(LogNet, Warning, "Passed socket recreate threshold. LastReceiveTimeDiff: %f, LastRecvAckTimeDiff: %f, Threshold: %f, Result: %ls", (ElapsedTime - LastReceiveTime), (ElapsedTime - GetLastRecvAckTime()), GNetRecreateSocketTimeoutThreshold, ToCStr(UE::Net::LexToString(Result)))
```

<a id="sym-558489"></a>

## UIpConnection::CleanUp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 282 · function

```
void UIpConnection::CleanUp()
```

AST · строки 282–297

```
284 Объявляет — using namespace UE::Net::Private;
286 Вызывает Super::CleanUp()
288 Вызывает WaitForSendTasks()
291 Вызывает Resolver->CleanupResolutionSockets()
293 Записывает в DeferredCleanupReadyCount значение 0
295 Вызывает DeferredCleanupSockets.Empty()
296 Вызывает SocketPrivate.Reset()
```

<a id="sym-558490"></a>

## UIpConnection::TryConsumeAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 299 · function

```
bool UIpConnection::TryConsumeAddressResolution(const TCHAR * LogSuffix)
```

AST · строки 299–344

```
301 Объявляет — using namespace UE::Net::Private;
306 Если (!Resolver->HasPendingAddressResults())
308   Возвращает false
311 Объявляет — ECheckAddressResolutionResult CheckResult = Resolver->CheckAddressResolution();
313 Если (CheckResult == ECheckAddressResolutionResult::TryFirstAddress || CheckResult == ECheckAddressResolutionResult::TryNextAddress)
315   Вызывает SetSocket_Local(Resolver->GetResolutionSocket())
316   Записывает в RemoteAddr значение Resolver->GetRemoteAddr()
318   Вызывает UE_LOGF(LogNet, Log, "Address resolution complete, connection socket assigned (resolved address: %ls)%ls", *LowLevelGetRemoteAddress(true), LogSuffix)
322   Записывает в LastReceiveTime значение Driver->GetElapsedTime()
323   Записывает в LastReceiveRealtime значение FPlatformTime::Seconds()
324   Записывает в LastGoodPacketRealtime значение FPlatformTime::Seconds()
327   Вызывает InitSendBuffer()
331   Если (CheckResult == ECheckAddressResolutionResult::TryNextAddress && !Handler.IsValid())
333     Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromPendingNetGameNetDriver(Driver);
334     Если (WorldContext != nullptr && WorldContext->PendingNetGame != nullptr)
336       Вызывает WorldContext->PendingNetGame->SendInitialJoin()
340   Возвращает true
343 Возвращает false
```

<a id="sym-558491"></a>

## UIpConnection::SetSocket_Local

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 346 · function

```
void UIpConnection::SetSocket_Local(const TSharedPtr<FSocket> & InSocket)
```

AST · строки 346–362

```
348 Объявляет — TSharedPtr<FSocket> ResolutionSocket = Resolver->GetResolutionSocket();
350 Если (ResolutionSocket.IsValid() && InSocket != ResolutionSocket)
352   Вызывает SafeDeferredSocketCleanup(ResolutionSocket)
353   Вызывает Resolver->CleanupResolutionSockets()
356 Если (SocketPrivate.IsValid() && InSocket != SocketPrivate && SocketPrivate != ResolutionSocket)
358   Вызывает SafeDeferredSocketCleanup(SocketPrivate)
361 Записывает в SocketPrivate значение InSocket
```

<a id="sym-558492"></a>

## UIpConnection::SafeDeferredSocketCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 365 · function

```
void UIpConnection::SafeDeferredSocketCleanup(const TSharedPtr<FSocket> & InSocket)
```

AST · строки 365–391

```
367 Если (!DeferredCleanupSockets.Contains(InSocket))
369   Вызывает DeferredCleanupSockets.Add(InSocket)
370   Записывает в DeferredCleanupTimeCheck значение LastReceiveRealtime
372   Если (CVarNetIpConnectionUseSendTasks.GetValueOnGameThread() != 0 && LastSendTask.IsValid())
374     Вызывает DECLARE_CYCLE_STAT(TEXT("IpConnection SocketCleanup task"), STAT_IpConnection_SocketCleanupTask, STATGROUP_TaskGraphTasks)
376     Объявляет — FGraphEventArray Prerequisites;
378     Вызывает Prerequisites.Add(LastSendTask)
380     Записывает в LastSendTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { this->DeferredCleanupReadyCount++; }, GET_STATID(STAT_IpConnection_SocketCleanupTask), &Prerequisites)
386   Иначе
388     Операция — DeferredCleanupReadyCount++
```

<a id="sym-558493"></a>

## UIpConnection::SafeDeferredSocketCleanup::__anon4d19c8b60102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 381 · function

```
UIpConnection::SafeDeferredSocketCleanup::__anon4d19c8b60102()
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [this]
382 Операция — this->DeferredCleanupReadyCount++
```

<a id="sym-558494"></a>

## UIpConnection::HandleConnectionTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 393 · function

```
void UIpConnection::HandleConnectionTimeout(const FString & ErrorStr)
```

AST · строки 393–407

```
395 Объявляет — using namespace UE::Net::Private;
397 Объявляет — const EEAddressResolutionHandleResult HandleResult = Resolver->NotifyTimeout();
399 Если (HandleResult == EEAddressResolutionHandleResult::CallerShouldHandle)
401   Вызывает Super::HandleConnectionTimeout(ErrorStr)
403 Иначе
405   Записывает в bPendingDestroy значение false
```

<a id="sym-558495"></a>

## UIpConnection::WaitForSendTasks

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 409 · function

```
void UIpConnection::WaitForSendTasks()
```

AST · строки 409–420

```
411 Если (CVarNetIpConnectionUseSendTasks.GetValueOnGameThread() != 0 && LastSendTask.IsValid())
413   Вызывает check(IsInGameThread())
415   Вызывает SCOPE_CYCLE_COUNTER(STAT_IpConnection_WaitForSendTasks)
416   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(LastSendTask, ENamedThreads::GameThread)
418   Вызывает DeferredCleanupSockets.Reset()
```

<a id="sym-558496"></a>

## UIpConnection::LowLevelSend

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 422 · function

```
void UIpConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 422–472

```
424 Объявляет — using namespace UE::Net::Private;
426 Объявляет — uint8* DataToSend = static_cast<uint8*>(Data);
429 Если (!RemoteAddr.IsValid() || !RemoteAddr->IsValid())
431   Завершает вызов без значения
434 Ветка препроцессора — #if !UE_BUILD_SHIPPING
435   Если (GNetBlockSend)
437     Завершает вызов без значения
441 Если (Resolver->ShouldBlockSend())
443   Вызывает UE_LOGF(LogNet, Verbose, "Skipping send task as we are waiting on the next resolution step")
444   Завершает вызов без значения
447 Если (AutoRTFM::IsTransactional() && Driver->ShouldDeferTransactionalSend())
453   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { int32 CountBytes = FMath::DivideAndRoundUp(CountBits, 8); AutoRTFM::OnCommit([this, DataCopy = TArray<uint8>(DataToSend, CountBytes), CountBits, TraitsCopy = Traits]() mutable { SendToRemote(DataCopy.GetData(), CountBits, TraitsCopy); }); });
466   Вызывает check(Status == AutoRTFM::ETransactionStatus::Executing)
468 Иначе
470   Вызывает SendToRemote(DataToSend, CountBits, Traits)
```

<a id="sym-558497"></a>

## UIpConnection::LowLevelSend::__anon4d19c8b60202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 454 · function

```
UIpConnection::LowLevelSend::__anon4d19c8b60202
```

Лямбда AST · строки 454–464

```
453 Захват лямбды — [&]
455 Объявляет — int32 CountBytes = FMath::DivideAndRoundUp(CountBits, 8);
457 Вызывает AutoRTFM::OnCommit([this, DataCopy = TArray<uint8>(DataToSend, CountBytes), CountBits, TraitsCopy = Traits]() mutable { SendToRemote(DataCopy.GetData(), CountBits, TraitsCopy); })
```

<a id="sym-558498"></a>

## UIpConnection::LowLevelSend::__anon4d19c8b60202::__anon4d19c8b60302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 461 · function

```
UIpConnection::LowLevelSend::__anon4d19c8b60202::__anon4d19c8b60302()
```

Лямбда AST · строки 461–463

```
457 Захват лямбды — [this, DataCopy = TArray<uint8>(DataToSend, CountBytes), CountBits, TraitsCopy = Traits]
462 Вызывает SendToRemote(DataCopy.GetData(), CountBits, TraitsCopy)
```

<a id="sym-558499"></a>

## UIpConnection::SendToRemote

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 474 · function

```
void UIpConnection::SendToRemote(uint8 * DataToSend,int32 CountBits,FOutPacketTraits & Traits)
```

AST с фрагментами · строки 474–646

```
475 Объявляет — using namespace UE::Net::Private;
477 Ветка препроцессора — #if !UE_BUILD_SHIPPING
478   Объявляет — TSharedPtr<FInternetAddr> OrigAddr;
480   Если (GCurrentDuplicateIP.IsValid() && RemoteAddr->CompareEndpoints(*GCurrentDuplicateIP))
482     Записывает в OrigAddr значение RemoteAddr
484     Объявляет — TSharedRef<FInternetAddr> NewAddr = OrigAddr->Clone();
485     Объявляет — int32 NewPort = NewAddr->GetPort() - 9876;
487     Вызывает NewAddr->SetPort(NewPort >= 0 ? NewPort : (65536 + NewPort))
489     Записывает в RemoteAddr значение NewAddr
492   Операция — ON_SCOPE_EXIT { if (OrigAddr.IsValid()) { RemoteAddr = OrigAddr; } }
502 Если (Handler.IsValid() && !Handler->GetRawSend())
504   Ветка препроцессора — #if WITH_SERVER_CODE
506     Операция — UE_AUTORTFM_OPEN { const UReplicationSystem* ReplicationSystem = Driver->GetReplicationSystem()
509     Если (ReplicationSystem && ReplicationSystem->IsInParallelPhase())
511       Объявляет — bool bExpected = false;
512       Если (!Handler->CanRunHandlerComponentsOnParallelOutgoingConnections() && bHasLoggedHandlerParallelSupportWarning.compare_exchange_strong(bExpected, true, std::memory_order_relaxed))
514         Вызывает UE_LOGF(LogNet, Warning, "UIpConnection is trying to run non-parallel-compatible HandlerComponents in parallel. These HandlerComponents will be updated in a sequential order instead of simultaneously:")
515         Вызывает Handler->LogHandlerComponentList()
518     Фрагмент с неоднозначным синтаксисом — }
518     Операция — ;
521   Объявляет — const ProcessedPacket ProcessedData = Handler->Outgoing(DataToSend, CountBits, Traits);
523   Если (!ProcessedData.bError)
525     Записывает в DataToSend значение ProcessedData.Data
526     Записывает в CountBits значение ProcessedData.CountBits
528   Иначе
530     Записывает в CountBits значение 0
534 Объявляет — bool bBlockSend = false;
535 Объявляет — int32 CountBytes = FMath::DivideAndRoundUp(CountBits, 8);
537 Ветка препроцессора — #if !UE_BUILD_SHIPPING
538   Вызывает LowLevelSendDel.ExecuteIfBound(DataToSend, CountBytes, bBlockSend)
541 Если (!bBlockSend)
544   Объявляет — FSocketSendResult SendResult;
545   Вызывает CLOCK_CYCLES(Driver->SendCycles)
547   Если (CountBytes > MaxPacket)
549     Вызывает UE_LOGF(LogNet, Warning, "UIpConnection::LowLevelSend: CountBytes > MaxPacketSize! Count: %i, MaxPacket: %i %ls", CountBytes, MaxPacket, *Describe())
552   Вызывает FPacketAudit::NotifyLowLevelSend(DataToSend, CountBytes, CountBits)
554   Если (CountBytes > 0)
556     Объявляет — const bool bNotifyOnSuccess = (SocketErrorDisconnectDelay > 0.f) && (SocketError_SendDelayStartTime != 0.f);
557     Объявляет — FSocket* CurSocket = GetSocket();
559     Если (CVarNetIpConnectionUseSendTasks.GetValueOnAnyThread() != 0)
561       Вызывает DECLARE_CYCLE_STAT(TEXT("IpConnection SendTo task"), STAT_IpConnection_SendToTask, STATGROUP_TaskGraphTasks)
563       Объявляет — FGraphEventArray Prerequisites;
564       Если (LastSendTask.IsValid())
566         Вызывает Prerequisites.Add(LastSendTask)
569       Объявляет — ISocketSubsystem* const SocketSubsystem = Driver->GetSocketSubsystem();
571       Записывает в LastSendTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, Packet = TArray<uint8>(DataToSend, CountBytes), SocketSubsystem, bNotifyOnSuccess] { FSocket* CurSocket = GetSocket(); if (CurSocket != nullptr) { bool bWasSendSuccessful = false; UIpConnection::FSocketSendResult Result; { SCOPE_CYCLE_COUNTER(STAT_IpConnection_SendToSocket); bWasSendSuccessful = CurSocket->SendTo(Packet.GetData(), Packet.Num(), Result.BytesSent, *RemoteAddr); } #if !UE_BUILD_SHIPPING if (!!GNetDebugInitialConnect && InTotalPackets == 0 && bWasSendSuccessful) { InitialConnectSocketSendCount++; } #endif if (!bWasSendSuccessful && SocketSubsystem) { Result.Error = SocketSubsystem->GetLastErrorCode(); } if (!bWasSendSuccessful || (bNotifyOnSuccess && Result.Error == SE_NO_ERROR)) { FScopeLock ScopeLock(&SocketSendResultsCriticalSection); SocketSendResults.Add(MoveTemp(Result)); } } }, GET_STATID(STAT_IpConnection_SendToTask), &Prerequisites)
608       Вызывает NETWORK_PROFILER(GNetworkProfiler.FlushOutgoingBunches(this))
609       Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSocketSendTo(CurSocket->GetDescription(), DataToSend, uint16(CountBytes), uint16(NumPacketIdBits), uint16(NumBunchBits), uint16(NumAckBits), uint16(NumPaddingBits), this))
611     Иначе
613       Объявляет — bool bWasSendSuccessful = false;
615       Вызывает SCOPE_CYCLE_COUNTER(STAT_IpConnection_SendToSocket)
616       Записывает в bWasSendSuccessful значение CurSocket->SendTo(DataToSend, CountBytes, SendResult.BytesSent, *RemoteAddr)
619       Если (bWasSendSuccessful)
621         Вызывает UNCLOCK_CYCLES(Driver->SendCycles)
622         Вызывает NETWORK_PROFILER(GNetworkProfiler.FlushOutgoingBunches(this))
623         Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSocketSendTo(CurSocket->GetDescription(), DataToSend, uint16(SendResult.BytesSent), uint16(NumPacketIdBits), uint16(NumBunchBits), uint16(NumAckBits), uint16(NumPaddingBits), this))
625         Если (bNotifyOnSuccess)
627           Вызывает HandleSocketSendResult(SendResult, nullptr)
630         Ветка препроцессора — #if !UE_BUILD_SHIPPING
631           Если (!!GNetDebugInitialConnect && InTotalPackets == 0)
633             Операция — InitialConnectSocketSendCount++
637       Иначе
637         Если (ISocketSubsystem* const SocketSubsystem = Driver->GetSocketSubsystem())
639           Записывает в SendResult.Error значение SocketSubsystem->GetLastErrorCode()
641           Вызывает HandleSocketSendResult(SendResult, SocketSubsystem)
```

<a id="sym-558500"></a>

## UIpConnection::SendToRemote::__anon4d19c8b60402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 572 · function

```
UIpConnection::SendToRemote::__anon4d19c8b60402
```

Лямбда AST · строки 572–603

```
571 Захват лямбды — [this, Packet = TArray<uint8>(DataToSend, CountBytes), SocketSubsystem, bNotifyOnSuccess]
573 Объявляет — FSocket* CurSocket = GetSocket();
575 Если (CurSocket != nullptr)
577   Объявляет — bool bWasSendSuccessful = false;
578   Объявляет — UIpConnection::FSocketSendResult Result;
581   Вызывает SCOPE_CYCLE_COUNTER(STAT_IpConnection_SendToSocket)
582   Записывает в bWasSendSuccessful значение CurSocket->SendTo(Packet.GetData(), Packet.Num(), Result.BytesSent, *RemoteAddr)
585   Ветка препроцессора — #if !UE_BUILD_SHIPPING
586     Если (!!GNetDebugInitialConnect && InTotalPackets == 0 && bWasSendSuccessful)
588       Операция — InitialConnectSocketSendCount++
592   Если (!bWasSendSuccessful && SocketSubsystem)
594     Записывает в Result.Error значение SocketSubsystem->GetLastErrorCode()
597   Если (!bWasSendSuccessful || (bNotifyOnSuccess && Result.Error == SE_NO_ERROR))
599     Объявляет — FScopeLock ScopeLock(&SocketSendResultsCriticalSection);
600     Вызывает SocketSendResults.Add(MoveTemp(Result))
```

<a id="sym-558501"></a>

## UIpConnection::ReceivedRawPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 648 · function

```
void UIpConnection::ReceivedRawPacket(void * Data,int32 Count)
```

AST · строки 648–664

```
650 Вызывает UE_CLOGF(SocketError_RecvDelayStartTime > 0.0, LogNet, Log, "UIpConnection::ReceivedRawPacket: Recovered from socket errors. %ls Connection", ToCStr(Describe()))
654 Записывает в SocketError_RecvDelayStartTime значение 0.0
657 Если (Resolver->IsAddressResolutionEnabled() && !Resolver->IsAddressResolutionComplete())
660   Вызывает Resolver->NotifyAddressResolutionConnected()
663 Вызывает Super::ReceivedRawPacket(Data, Count)
```

<a id="sym-558502"></a>

## UIpConnection::GetTimeoutValue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 666 · function

```
float UIpConnection::GetTimeoutValue()
```

AST · строки 666–690

```
669 Ветка препроцессора — #if !UE_BUILD_SHIPPING
670   Вызывает check(Driver)
671   Если (Driver->bNoTimeouts)
673     Возвращает UNetConnection::GetTimeoutValue()
677 Если (Resolver->IsAddressResolutionConnecting())
679   Объявляет — UIpNetDriver* IpDriver = Cast<UIpNetDriver>(Driver);
681   Если (IpDriver == nullptr || IpDriver->GetResolutionTimeoutValue() == 0.0f)
683     Возвращает Driver->InitialConnectTimeout
686   Возвращает IpDriver->GetResolutionTimeoutValue()
689 Возвращает UNetConnection::GetTimeoutValue()
```

<a id="sym-558503"></a>

## UIpConnection::HandleSocketSendResult

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 692 · function

```
void UIpConnection::HandleSocketSendResult(const FSocketSendResult & Result,ISocketSubsystem * SocketSubsystem)
```

AST с фрагментами · строки 692–752

```
694 Объявляет — using namespace UE::Net::Private;
696 Если (Result.Error == SE_NO_ERROR)
698   Вызывает UE_CLOGF(SocketError_SendDelayStartTime > 0.f, LogNet, Log, "UIpConnection::HandleSocketSendResult: Recovered from socket errors. %ls Connection", *Describe())
701   Записывает в SocketError_SendDelayStartTime значение 0.0
703 Иначе
703   Если (Result.Error != SE_EWOULDBLOCK)
705     Вызывает check(SocketSubsystem)
707     Если (SocketErrorDisconnectDelay > 0.f)
709       Объявляет — const double Time = Driver->GetElapsedTime();
710       Если (SocketError_SendDelayStartTime == 0.0)
712         Вызывает UE_LOGF(LogNet, Log, "UIpConnection::HandleSocketSendResult: Socket->SendTo failed with error %i (%ls). %ls Connection beginning close timeout (Timeout = %f).", static_cast<int32>(Result.Error), SocketSubsystem->GetSocketError(Result.Error), *Describe(), SocketErrorDisconnectDelay)
718         Записывает в SocketError_SendDelayStartTime значение Time
719         Завершает вызов без значения
721       Иначе
721         Если ((Time - SocketError_SendDelayStartTime) < SocketErrorDisconnectDelay)
724           Завершает вызов без значения
729     Если (!GetPendingCloseDueToSocketSendFailure())
731       Объявляет — const EEAddressResolutionHandleResult HandleResult = Resolver->NotifySendError();
735       Вызывает SetPendingCloseDueToSocketSendFailure()
737       Если (HandleResult == EEAddressResolutionHandleResult::CallerShouldHandle)
739         Объявляет — FString ErrorString = FString::Printf(TEXT("UIpNetConnection::HandleSocketSendResult: Socket->SendTo failed with error %i (%s). ") TEXT("%s Connection will be closed during next Tick()!"), static_cast<int32>(Result.Error), ToCStr(SocketSubsystem->GetSocketError(Result.Error)), ToCStr(Describe()));
744         Вызывает GEngine->BroadcastNetworkFailure(Driver->GetWorld(), Driver, ENetworkFailure::ConnectionLost, ErrorString)
746       Иначе
748         Записывает в SocketError_SendDelayStartTime значение 0.f
```

<a id="sym-558504"></a>

## UIpConnection::HandleSocketRecvError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 754 · function

```
void UIpConnection::HandleSocketRecvError(class UNetDriver * NetDriver,const FString & ErrorString)
```

AST · строки 754–793

```
756 Объявляет — using namespace UE::Net::Private;
758 Вызывает check(NetDriver)
760 Если (SocketErrorDisconnectDelay > 0.f)
762   Объявляет — const double Time = NetDriver->GetElapsedTime();
763   Если (SocketError_RecvDelayStartTime == 0.0)
765     Вызывает UE_LOGF(LogNet, Log, "%ls. %ls Connection beginning close timeout (Timeout = %f).", *ErrorString, *Describe(), SocketErrorDisconnectDelay)
770     Записывает в SocketError_RecvDelayStartTime значение Time
771     Завершает вызов без значения
773   Иначе
773     Если ((Time - SocketError_RecvDelayStartTime) < SocketErrorDisconnectDelay)
775       Завершает вызов без значения
780 Объявляет — const EEAddressResolutionHandleResult HandleResult = Resolver->NotifyReceiveError();
782 Если (HandleResult == EEAddressResolutionHandleResult::CallerShouldHandle)
786   Вызывает GEngine->BroadcastNetworkFailure(NetDriver->GetWorld(), NetDriver, ENetworkFailure::ConnectionLost, ErrorString)
787   Вызывает NetDriver->Shutdown()
789 Иначе
791   Записывает в SocketErrorDisconnectDelay значение 0.0f
```

<a id="sym-558505"></a>

## UIpConnection::DisableAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 795 · function

```
void UIpConnection::DisableAddressResolution()
```

Передаёт управление Resolver->DisableAddressResolution без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает Resolver->DisableAddressResolution()
```

<a id="sym-558506"></a>

## UIpConnection::LowLevelGetRemoteAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 800 · function

```
FString UIpConnection::LowLevelGetRemoteAddress(bool bAppendPort)
```

AST · строки 800–803

```
802 Возвращает (RemoteAddr.IsValid()) ? RemoteAddr->ToString(bAppendPort) : TEXT("")
```

<a id="sym-558507"></a>

## UIpConnection::LowLevelDescribe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpConnection.cpp, строка 805 · function

```
FString UIpConnection::LowLevelDescribe()
```

AST · строки 805–823

```
807 Объявляет — TSharedRef<FInternetAddr> LocalAddr = Driver->GetSocketSubsystem()->CreateInternetAddr();
809 Если (FSocket* CurSocket = GetSocket())
811   Вызывает CurSocket->GetAddress(*LocalAddr)
814 Возвращает FString::Printf ( TEXT("url=%s remote=%s local=%s uniqueid=%s state: %s"), *URL.Host, (RemoteAddr.IsValid() ? *RemoteAddr->ToString(true) : TEXT("nullptr")), *LocalAddr->ToString(true), (PlayerId.IsValid() ? *PlayerId->ToDebugString() : TEXT("nullptr")), LexToString(GetConnectionState()) )
```

<a id="sym-558508"></a>

## IPNetDriverInternal::__anon9fd3b0190102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 125 · function

```
IPNetDriverInternal::__anon9fd3b0190102(IConsoleVariable* Var)
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — []
127 Записывает в MaxIPHitLogs значение FMath::Clamp(MaxIPHitLogs, 0, std::numeric_limits<int32>::max())
```

<a id="sym-558509"></a>

## IPNetDriverInternal::__anon9fd3b0190202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 139 · function

```
IPNetDriverInternal::__anon9fd3b0190202(IConsoleVariable* Var)
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — []
141 Записывает в MaxAggregateIPLogs значение FMath::Clamp(MaxAggregateIPLogs, 1, 128)
```

<a id="sym-558510"></a>

## IPNetDriverInternal::ShouldSleepOnWaitError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 155 · function

```
bool IPNetDriverInternal::ShouldSleepOnWaitError(ESocketErrors SocketError)
```

AST · строки 155–158

```
157 Возвращает SocketError == ESocketErrors::SE_NO_ERROR || SocketError == ESocketErrors::SE_EWOULDBLOCK || SocketError == ESocketErrors::SE_TRY_AGAIN
```

<a id="sym-558511"></a>

## IPNetDriverInternal::IsLongRecvError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 163 · function

```
bool IPNetDriverInternal::IsLongRecvError(ESocketErrors SocketError)
```

Результат определяет оператор == для левого операнда SocketError и правого операнда SE_ENETDOWN.

AST · строки 163–166

```
165 Возвращает SocketError == SE_ENETDOWN
```

<a id="sym-558512"></a>

## UE::Net::LexToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 171 · function

```
const TCHAR * UE::Net::LexToString(ERecreateSocketResult Value)
```

AST · строки 171–186

```
173 Выбор ветви — switch (Value)
175   Ветка ERecreateSocketResult::NoAction
175     Возвращает TEXT("NoAction")
176   Ветка ERecreateSocketResult::NotReady
176     Возвращает TEXT("NotReady")
177   Ветка ERecreateSocketResult::AlreadyInProgress
177     Возвращает TEXT("AlreadyInProgress")
178   Ветка ERecreateSocketResult::BeganRecreate
178     Возвращает TEXT("BeganRecreate")
179   Ветка ERecreateSocketResult::Error
179     Возвращает TEXT("Error")
181   Ветка default
182     Вызывает check(false)
184     Возвращает TEXT("Unknown")
```

<a id="sym-558513"></a>

## FPacketIterator::FPacketIterator

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 222 · function

```
FPacketIterator::FPacketIterator(UIpNetDriver * InDriver)
```

AST · строки 222–226

```
223 Инициализирует — : FPacketIterator(InDriver, InDriver->RecvMultiState.Get(), FPlatformTime::Seconds(), (InDriver->MaxSecondsInReceive > 0.0 && InDriver->NbPacketsBetweenReceiveTimeTest > 0))
225 Пустое тело функции.
```

<a id="sym-558514"></a>

## FPacketIterator::FPacketIterator

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 228 · function

```
FPacketIterator::FPacketIterator(UIpNetDriver * InDriver,FRecvMulti * InRMState,double InStartReceiveTime,bool bInCheckReceiveTime)
```

AST · строки 228–265

```
229 Инициализирует — : bBreak(false) , IterationCount(0) , Driver(InDriver) , DDoS(InDriver->DDoS) , SocketSubsystem(InDriver->GetSocketSubsystem()) , SocketReceiveThreadRunnable(InDriver->SocketReceiveThreadRunnable.Get()) , CurrentPacket() #if !UE_BUILD_SHIPPING , bDebugDualIPs(CVarNetDebugDualIPs.GetValueOnAnyThread() != 0) , DuplicatePacket() #endif , RMState(InRMState) , bUseRecvMulti(CVarNetUseRecvMulti.GetValueOnAnyThread() != 0 && InRMState != nullptr) , RecvMultiIdx(0) , RecvMultiPacketCount(0) , StartReceiveTime(InStartReceiveTime) , bCheckReceiveTime(bInCheckReceiveTime) , CheckReceiveTimePacketCount(bInCheckReceiveTime ? InDriver->NbPacketsBetweenReceiveTimeTest : 0) , NumIterationUntilTimeTest(CheckReceiveTimePacketCount) , BailOutTime(InStartReceiveTime + InDriver->MaxSecondsInReceive) , bSlowFrameChecks(UIpNetDriver::OnNetworkProcessingCausingSlowFrame.IsBound()) , AlarmTime(InStartReceiveTime + GIpNetDriverMaxDesiredTimeSliceBeforeAlarmSecs)
252 Если (!bUseRecvMulti && SocketSubsystem != nullptr)
254   Записывает в CurrentPacket.Address значение SocketSubsystem->CreateInternetAddr()
257 Ветка препроцессора — #if !UE_BUILD_SHIPPING
258   Если (bDebugDualIPs && !bUseRecvMulti)
260     Записывает в DuplicatePacket значение MakeUnique<FCachedPacket>()
264 Вызывает AdvanceCurrentPacket()
```

<a id="sym-558515"></a>

## FPacketIterator::~FPacketIterator

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 267 · function

```
FPacketIterator::~FPacketIterator()
```

AST · строки 267–275

```
269 Объявляет — const float DeltaReceiveTime = float(FPlatformTime::Seconds() - StartReceiveTime);
271 Если (DeltaReceiveTime > GIpNetDriverLongFramePrintoutThresholdSecs)
273   Вызывает UE_LOGF(LogNet, Warning, "Took too long to receive packets. Time: %2.2f %ls", DeltaReceiveTime, *Driver->GetName())
```

<a id="sym-558516"></a>

## FPacketIterator::operator ++

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 277 · function

```
FPacketIterator & FPacketIterator::operator ++()
```

Границы Ctags · строки 277–283

```
279 Операция — IterationCount++
280 Вызывает AdvanceCurrentPacket()
282 Возвращает *this
```

<a id="sym-558517"></a>

## FPacketIterator::operator bool

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 285 · function

```
FPacketIterator::operator bool() const
```

Возвращает результат применения оператора ! к bBreak.

Границы Ctags · строки 285–288

```
287 Возвращает !bBreak
```

<a id="sym-558518"></a>

## FPacketIterator::GetCurrentPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 297 · function

```
bool FPacketIterator::GetCurrentPacket(FReceivedPacketView & OutPacket)
```

AST · строки 297–327

```
299 Объявляет — bool bRecvSuccess = false;
301 Если (bUseRecvMulti)
303   Вызывает RMState->GetPacket(RecvMultiIdx, OutPacket)
304   Записывает в bRecvSuccess значение true
306 Иначе
308   Записывает в OutPacket.DataView значение {CurrentPacket.Data.GetData(), CurrentPacket.Data.Num(), ECountUnits::Bytes}
309   Записывает в OutPacket.Error значение CurrentPacket.Error
310   Записывает в OutPacket.Address значение CurrentPacket.Address
311   Записывает в bRecvSuccess значение CurrentPacket.bRecvSuccess
314 Ветка препроцессора — #if !UE_BUILD_SHIPPING
315   Если (IsDuplicatePacket() && OutPacket.Address.IsValid())
317     Объявляет — TSharedRef<FInternetAddr> NewAddr = OutPacket.Address->Clone();
319     Вызывает NewAddr->SetPort((NewAddr->GetPort() + 9876) & 0xFFFF)
321     Записывает в OutPacket.Address значение NewAddr
322     Записывает в GCurrentDuplicateIP значение NewAddr
326 Возвращает bRecvSuccess
```

<a id="sym-558519"></a>

## FPacketIterator::GetCurrentPacketTimestamp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 334 · function

```
void FPacketIterator::GetCurrentPacketTimestamp(UNetConnection * ForConnection)
```

AST · строки 334–357

```
336 Объявляет — FPacketTimestamp CurrentTimestamp;
337 Объявляет — bool bIsLocalTimestamp = false;
338 Объявляет — bool bSuccess = false;
340 Если (bUseRecvMulti)
342   Вызывает RMState->GetPacketTimestamp(RecvMultiIdx, CurrentTimestamp)
343   Записывает в bIsLocalTimestamp значение false
344   Записывает в bSuccess значение true
346 Иначе
346   Если (CurrentPacket.PacketTimestamp != 0.0)
348     Записывает в CurrentTimestamp.Timestamp значение FTimespan::FromSeconds(CurrentPacket.PacketTimestamp)
349     Записывает в bIsLocalTimestamp значение true
350     Записывает в bSuccess значение true
353 Если (bSuccess)
355   Вызывает ForConnection->SetPacketOSReceiveTime(CurrentTimestamp, bIsLocalTimestamp)
```

<a id="sym-558520"></a>

## FPacketIterator::GetWorkingBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 362 · function

```
FPacketBufferView FPacketIterator::GetWorkingBuffer()
```

AST · строки 362–365

```
364 Возвращает { CurrentPacket.Data.GetData(), MAX_PACKET_SIZE }
```

<a id="sym-558521"></a>

## FPacketIterator::AdvanceCurrentPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 370 · function

```
void FPacketIterator::AdvanceCurrentPacket()
```

AST с фрагментами · строки 370–440

```
373 Если (bSlowFrameChecks)
375   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
377   Если (CurrentTime > AlarmTime)
379     Вызывает Driver->OnNetworkProcessingCausingSlowFrame.Broadcast()
381     Записывает в AlarmTime значение CurrentTime + GIpNetDriverMaxDesiredTimeSliceBeforeAlarmSecs
385 Если (bCheckReceiveTime && IterationCount > 0)
387   Операция — --NumIterationUntilTimeTest
388   Если (NumIterationUntilTimeTest <= 0)
391     Записывает в NumIterationUntilTimeTest значение CheckReceiveTimePacketCount
393     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
395     Если (CurrentTime > BailOutTime)
398       Записывает в bBreak значение true
400       Вызывает UE_LOGF(LogNet, Verbose, "Stopping packet reception after processing for more than %f seconds. %ls", Driver->MaxSecondsInReceive, *Driver->GetName())
406 Если (!bBreak)
408   Ветка препроцессора — #if !UE_BUILD_SHIPPING
409     Если (IsDuplicatePacket())
411       Записывает в CurrentPacket значение *DuplicatePacket
413     Фрагмент с неоднозначным синтаксисом — else
415   Если (bUseRecvMulti)
417     Если (RecvMultiPacketCount == 0 || ((RecvMultiIdx + 1) >= RecvMultiPacketCount))
419       Вызывает AdvanceRecvMultiState()
421     Иначе
423       Операция — RecvMultiIdx++
428   Иначе
430     Записывает в bBreak значение !ReceiveSinglePacket()
432     Ветка препроцессора — #if !UE_BUILD_SHIPPING
433       Если (bDebugDualIPs && !bBreak)
435         Записывает в (*DuplicatePacket) значение CurrentPacket
```

<a id="sym-558522"></a>

## FPacketIterator::ReceiveSinglePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 447 · function

```
bool FPacketIterator::ReceiveSinglePacket()
```

AST · строки 447–574

```
449 Объявляет — bool bReceivedPacketOrError = false;
451 Записывает в CurrentPacket.bRecvSuccess значение false
452 Вызывает CurrentPacket.Data.SetNumUninitialized(0, EAllowShrinking::No)
454 Если (CurrentPacket.Address.IsValid())
456   Вызывает CurrentPacket.Address->SetAnyAddress()
459 Записывает в CurrentPacket.PacketTimestamp значение 0.0
460 Записывает в CurrentPacket.Error значение SE_NO_ERROR
462 Цикл с условием — while (true)
464   Записывает в bReceivedPacketOrError значение false
466   Если (SocketReceiveThreadRunnable != nullptr)
470     Если (DDoS.ShouldBlockNetConnPackets())
473       Объявляет — uint32 DropCountApprox = SocketReceiveThreadRunnable->ReceiveQueue.Count();
475       Вызывает SocketReceiveThreadRunnable->ReceiveQueue.Empty()
477       Если (DropCountApprox > 0)
479         Вызывает DDoS.IncDroppedPacketCounter(DropCountApprox)
482     Иначе
484       Объявляет — UIpNetDriver::FReceivedPacket IncomingPacket;
485       Объявляет — const bool bHasPacket = SocketReceiveThreadRunnable->ReceiveQueue.Dequeue(IncomingPacket);
487       Если (bHasPacket)
489         Если (IncomingPacket.FromAddress.IsValid())
491           Записывает в CurrentPacket.Address значение IncomingPacket.FromAddress.ToSharedRef()
494         Объявляет — ESocketErrors CurError = IncomingPacket.Error;
495         Объявляет — bool bReceivedPacket = CurError == SE_NO_ERROR;
497         Записывает в CurrentPacket.bRecvSuccess значение bReceivedPacket
498         Записывает в CurrentPacket.PacketTimestamp значение IncomingPacket.PlatformTimeSeconds
499         Записывает в CurrentPacket.Error значение CurError
500         Записывает в bReceivedPacketOrError значение bReceivedPacket
502         Если (bReceivedPacket)
504           Объявляет — int32 BytesRead = IncomingPacket.PacketBytes.Num();
506           Если (IncomingPacket.PacketBytes.Num() <= MAX_PACKET_SIZE)
508             Вызывает CurrentPacket.Data.SetNumUninitialized(BytesRead, EAllowShrinking::No)
510             Вызывает FMemory::Memcpy(CurrentPacket.Data.GetData(), IncomingPacket.PacketBytes.GetData(), BytesRead)
512           Иначе
514             Вызывает UE_LOGF(LogNet, Warning, "IpNetDriver receive thread received a packet of %d bytes, which is larger than the data buffer size of %d bytes.", BytesRead, MAX_PACKET_SIZE)
517             Переходит к следующей итерации — continue;
521         Иначе
521           Если (!UIpNetDriver::IsRecvFailBlocking(CurError))
523             Записывает в bReceivedPacketOrError значение true
528   Иначе
528     Если (Driver->GetSocket() != nullptr && SocketSubsystem != nullptr)
530       Вызывает SCOPE_CYCLE_COUNTER(STAT_IpNetDriver_RecvFromSocket)
532       Объявляет — int32 BytesRead = 0;
533       Объявляет — bool bReceivedPacket = Driver->GetSocket()->RecvFrom(CurrentPacket.Data.GetData(), MAX_PACKET_SIZE, BytesRead, *CurrentPacket.Address);
535       Записывает в CurrentPacket.bRecvSuccess значение bReceivedPacket
536       Записывает в bReceivedPacketOrError значение bReceivedPacket
538       Если (bReceivedPacket)
541         Вызывает CurrentPacket.Data.SetNumUninitialized(BytesRead, EAllowShrinking::No)
543       Иначе
545         Объявляет — ESocketErrors CurError = SocketSubsystem->GetLastErrorCode();
547         Записывает в CurrentPacket.Error значение CurError
548         Вызывает CurrentPacket.Data.SetNumUninitialized(0, EAllowShrinking::No)
551         Если (!UIpNetDriver::IsRecvFailBlocking(CurError))
553           Записывает в bReceivedPacketOrError значение true
558       Если (bReceivedPacketOrError && DDoS.ShouldBlockNetConnPackets())
560         Если (bReceivedPacket)
562           Вызывает DDoS.IncDroppedPacketCounter()
565         Переходит к следующей итерации — continue;
570   Выходит из ближайшего цикла или switch — break;
573 Возвращает bReceivedPacketOrError
```

<a id="sym-558523"></a>

## FPacketIterator::AdvanceRecvMultiState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 579 · function

```
void FPacketIterator::AdvanceRecvMultiState()
```

AST · строки 579–640

```
581 Записывает в RecvMultiIdx значение 0
582 Записывает в RecvMultiPacketCount значение 0
584 Записывает в bBreak значение Driver->GetSocket() == nullptr
586 Цикл с условием — while (!bBreak)
588   Вызывает SCOPE_CYCLE_COUNTER(STAT_IpNetDriver_RecvFromSocket)
590   Если (Driver->GetSocket() == nullptr)
592     Выходит из ближайшего цикла или switch — break;
595   Объявляет — bool bRecvMultiOk = Driver->GetSocket()->RecvMulti(*RMState);
597   Если (!bRecvMultiOk)
599     Объявляет — ESocketErrors RecvMultiError = (SocketSubsystem != nullptr ? SocketSubsystem->GetLastErrorCode() : SE_NO_ERROR);
601     Если (UIpNetDriver::IsRecvFailBlocking(RecvMultiError))
603       Записывает в bBreak значение true
604       Выходит из ближайшего цикла или switch — break;
606     Иначе
613       Переходит к следующей итерации — continue;
618   Если (DDoS.ShouldBlockNetConnPackets())
620     Объявляет — int32 NumDropped = RMState->GetNumPackets();
622     Вызывает DDoS.IncDroppedPacketCounter(NumDropped)
625     Если (NumDropped > 10)
627       Переходит к следующей итерации — continue;
629     Иначе
631       Записывает в bBreak значение true
632       Выходит из ближайшего цикла или switch — break;
636   Записывает в RecvMultiPacketCount значение RMState->GetNumPackets()
638   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-558524"></a>

## FPacketIterator::IsDuplicatePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 646 · function

```
bool FPacketIterator::IsDuplicatePacket() const
```

AST · строки 646–650

```
649 Возвращает bDebugDualIPs && (IterationCount % 2) == 1
```

<a id="sym-558525"></a>

## FIpConnectionHelper::HandleSocketRecvError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 722 · function

```
void FIpConnectionHelper::HandleSocketRecvError(UIpNetDriver * Driver,UIpConnection * Connection,const FString & ErrorString)
```

Передаёт управление Connection->HandleSocketRecvError с аргументами Driver, ErrorString. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает Connection->HandleSocketRecvError(Driver, ErrorString)
```

<a id="sym-558526"></a>

## FIpConnectionHelper::SetSocket_Local

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 727 · function

```
void FIpConnectionHelper::SetSocket_Local(UIpConnection * Connection,const TSharedPtr<FSocket> & InSocket)
```

Передаёт управление Connection->SetSocket_Local с аргументами InSocket. Сам вызов записан как отдельная инструкция.

AST · строки 727–730

```
729 Вызывает Connection->SetSocket_Local(InSocket)
```

<a id="sym-558527"></a>

## UIpNetDriver::UIpNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 738 · function

```
UIpNetDriver::UIpNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 738–753

```
739 Инициализирует — : Super(ObjectInitializer) , PauseReceiveEnd(0.f) , ServerDesiredSocketReceiveBufferBytes(0x20000) , ServerDesiredSocketSendBufferBytes(0x20000) , ClientDesiredSocketReceiveBufferBytes(0x8000) , ClientDesiredSocketSendBufferBytes(0x8000) , RecvMultiState(nullptr) , Resolver(MakePimpl<UE::Net::Private::FNetDriverAddressResolution>())
748 Объявляет — using namespace IPNetDriverInternal;
750 Вызывает NewIPHashes.Empty(MaxIPHashes)
751 Вызывает NewIPHitCount.Empty(MaxIPHashes)
752 Вызывает AggregatedIPsToLog.Empty(MaxAggregateIPLogs)
```

<a id="sym-558528"></a>

## UIpNetDriver::IsAvailable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 755 · function

```
bool UIpNetDriver::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 755–759

```
758 Возвращает true
```

<a id="sym-558529"></a>

## UIpNetDriver::GetSocketSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 761 · function

```
ISocketSubsystem * UIpNetDriver::GetSocketSubsystem()
```

Возвращает результат ISocketSubsystem::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает ISocketSubsystem::Get()
```

<a id="sym-558530"></a>

## UIpNetDriver::CreateSocketForProtocol

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 766 · function

```
FUniqueSocket UIpNetDriver::CreateSocketForProtocol(const FName & ProtocolType)
```

AST · строки 766–778

```
769 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
771 Если (SocketSubsystem == NULL)
773   Вызывает UE_LOGF(LogNet, Warning, "UIpNetDriver::CreateSocket: Unable to find socket subsystem")
774   Возвращает NULL
777 Возвращает SocketSubsystem->CreateUniqueSocket(NAME_DGram, TEXT("Unreal"), ProtocolType)
```

<a id="sym-558531"></a>

## UIpNetDriver::GetClientPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 780 · function

```
int UIpNetDriver::GetClientPort()
```

AST · строки 780–783

```
782 Возвращает 0
```

<a id="sym-558532"></a>

## UIpNetDriver::CreateAndBindSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 785 · function

```
FUniqueSocket UIpNetDriver::CreateAndBindSocket(TSharedRef<FInternetAddr> BindAddr,int32 Port,bool bReuseAddressAndPort,int32 DesiredRecvSize,int32 DesiredSendSize,FString & Error)
```

AST с фрагментами · строки 785–861

```
787 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
788 Если (SocketSubsystem == nullptr)
790   Записывает в Error значение TEXT("Unable to find socket subsystem")
791   Возвращает nullptr
795 Объявляет — FUniqueSocket NewSocket = CreateSocketForProtocol(BindAddr->GetProtocolType());
797 Если (!NewSocket.IsValid())
799   Записывает в Error значение FString::Printf(TEXT("%s: socket failed (%i)"), SocketSubsystem->GetSocketAPIName(), (int32)SocketSubsystem->GetLastErrorCode())
800   Возвращает nullptr
804 Операция — ON_SCOPE_EXIT { if (Error.IsEmpty() == false) { NewSocket.Reset(); } }
812 Если (SocketSubsystem->RequiresChatDataBeSeparate() == false && NewSocket->SetBroadcast() == false)
814   Записывает в Error значение FString::Printf(TEXT("%s: setsockopt SO_BROADCAST failed (%i)"), SocketSubsystem->GetSocketAPIName(), (int32)SocketSubsystem->GetLastErrorCode())
815   Возвращает nullptr
818 Если (NewSocket->SetReuseAddr(bReuseAddressAndPort) == false)
820   Вызывает UE_LOGF(LogNet, Log, "setsockopt with SO_REUSEADDR failed")
823 Если (NewSocket->SetRecvErr() == false)
825   Вызывает UE_LOGF(LogNet, Log, "setsockopt with IP_RECVERR failed")
828 Объявляет — int32 ActualRecvSize(0);
829 Объявляет — int32 ActualSendSize(0);
830 Вызывает NewSocket->SetReceiveBufferSize(DesiredRecvSize, ActualRecvSize)
831 Вызывает NewSocket->SetSendBufferSize(DesiredSendSize, ActualSendSize)
832 Вызывает UE_LOGF(LogInit, Log, "%ls: Socket queue. Rx: %i (config %i) Tx: %i (config %i)", SocketSubsystem->GetSocketAPIName(), ActualRecvSize, DesiredRecvSize, ActualSendSize, DesiredSendSize)
836 Вызывает BindAddr->SetPort(Port)
838 Объявляет — int32 AttemptPort = BindAddr->GetPort();
839 Объявляет — int32 BoundPort = SocketSubsystem->BindNextPort(NewSocket.Get(), *BindAddr, MaxPortCountToTry + 1, 1);
840 Если (BoundPort == 0)
842   Записывает в Error значение FString::Printf(TEXT("%s: binding to port %i failed (%i)"), SocketSubsystem->GetSocketAPIName(), AttemptPort, (int32)SocketSubsystem->GetLastErrorCode())
845   Если (bExitOnBindFailure)
847     Вызывает UE_LOGF(LogNet, Fatal, "Fatal error: %ls", *Error)
850   Возвращает nullptr
853 Если (NewSocket->SetNonBlocking() == false)
855   Записывает в Error значение FString::Printf(TEXT("%s: SetNonBlocking failed (%i)"), SocketSubsystem->GetSocketAPIName(), (int32)SocketSubsystem->GetLastErrorCode())
857   Возвращает nullptr
860 Возвращает NewSocket
```

<a id="sym-558533"></a>

## UIpNetDriver::SetSocketAndLocalAddress

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 863 · function

```
void UIpNetDriver::SetSocketAndLocalAddress(const TSharedPtr<FSocket> & SharedSocket)
```

AST · строки 863–878

```
866 Вызывает SetSocket_Internal(SharedSocket)
868 Если (SocketPrivate.IsValid())
871   Если (!LocalAddr.IsValid())
873     Записывает в LocalAddr значение GetSocketSubsystem()->CreateInternetAddr()
876   Вызывает SocketPrivate->GetAddress(*LocalAddr)
```

<a id="sym-558534"></a>

## UIpNetDriver::ClearSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 880 · function

```
void UIpNetDriver::ClearSockets()
```

AST · строки 880–884

```
882 Вызывает SocketPrivate.Reset()
883 Вызывает Resolver->ClearSockets()
```

<a id="sym-558535"></a>

## UIpNetDriver::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 886 · function

```
bool UIpNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 886–973

```
888 Объявляет — using namespace UE::Net::Private;
890 Если (!Super::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
892   Возвращает false
895 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
896 Если (SocketSubsystem == nullptr)
898   Вызывает UE_LOGF(LogNet, Warning, "Unable to find socket subsystem")
899   Возвращает false
902 Объявляет — const int32 BindPort = bInitAsClient ? GetClientPort() : URL.Port;
905 Объявляет — const int32 DesiredRecvSize = bInitAsClient ? ClientDesiredSocketReceiveBufferBytes : ServerDesiredSocketReceiveBufferBytes;
906 Объявляет — const int32 DesiredSendSize = bInitAsClient ? ClientDesiredSocketSendBufferBytes : ServerDesiredSocketSendBufferBytes;
907 Объявляет — const EInitBindSocketsFlags InitBindFlags = bInitAsClient ? EInitBindSocketsFlags::Client : EInitBindSocketsFlags::Server;
908 Объявляет — FCreateAndBindSocketFunc CreateAndBindSocketsFunc = [this, BindPort, bReuseAddressAndPort, DesiredRecvSize, DesiredSendSize] (TSharedRef<FInternetAddr> BindAddr, FString& Error) -> FUniqueSocket { return this->CreateAndBindSocket(BindAddr, BindPort, bReuseAddressAndPort, DesiredRecvSize, DesiredSendSize, Error); };
914 Объявляет — bool bInitBindSocketsSuccess = Resolver->InitBindSockets(MoveTemp(CreateAndBindSocketsFunc), InitBindFlags, SocketSubsystem, Error);
916 Если (!bInitBindSocketsSuccess)
918   Вызывает UE_LOGF(LogNet, Error, "InitBindSockets failed: %ls", ToCStr(Error))
920   Возвращает false
925 Если (CVarNetIpNetDriverUseReceiveThread.GetValueOnAnyThread() != 0 && SocketSubsystem->IsSocketWaitSupported())
927   Записывает в SocketReceiveThreadRunnable значение MakeUnique<FReceiveThreadRunnable>(this)
928   Вызывает SocketReceiveThread.Reset(FRunnableThread::Create(SocketReceiveThreadRunnable.Get(), *FString::Printf(TEXT("IpNetDriver Receive Thread: %s"), *NetDriverName.ToString())))
931 Вызывает SetSocketAndLocalAddress(Resolver->GetFirstSocket())
933 Объявляет — bool bRecvMultiEnabled = CVarNetUseRecvMulti.GetValueOnAnyThread() != 0;
934 Объявляет — bool bRecvThreadEnabled = CVarNetIpNetDriverUseReceiveThread.GetValueOnAnyThread() != 0;
936 Если (bRecvMultiEnabled && !bRecvThreadEnabled)
938   Объявляет — bool bSupportsRecvMulti = SocketSubsystem->IsSocketRecvMultiSupported();
940   Если (bSupportsRecvMulti)
942     Объявляет — bool bRetrieveTimestamps = CVarNetUseRecvTimestamps.GetValueOnAnyThread() != 0;
944     Если (bRetrieveTimestamps)
946       Вызывает Resolver->SetRetrieveTimestamp(true)
949     Объявляет — ERecvMultiFlags RecvMultiFlags = bRetrieveTimestamps ? ERecvMultiFlags::RetrieveTimestamps : ERecvMultiFlags::None;
950     Объявляет — int32 MaxRecvMultiPackets = FMath::Max(32, CVarRecvMultiCapacity.GetValueOnAnyThread());
952     Записывает в RecvMultiState значение SocketSubsystem->CreateRecvMulti(MaxRecvMultiPackets, MAX_PACKET_SIZE, RecvMultiFlags)
954     Объявляет — FArchiveCountMem MemArc(nullptr);
956     Вызывает RecvMultiState->CountBytes(MemArc)
958     Вызывает UE_LOGF(LogNet, Log, "NetDriver RecvMulti state size: %zu, Retrieve Timestamps: %i", MemArc.GetMax(), (uint32)bRetrieveTimestamps)
961   Иначе
963     Вызывает UE_LOGF(LogNet, Warning, "NetDriver could not enable RecvMulti, as current socket subsystem does not support it.")
966 Иначе
966   Если (bRecvMultiEnabled && bRecvThreadEnabled)
968     Вызывает UE_LOGF(LogNet, Warning, "NetDriver RecvMulti is not yet supported with the Receive Thread enabled.")
972 Возвращает true
```

<a id="sym-558536"></a>

## UIpNetDriver::InitBase::__anon9fd3b0190302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 910 · function

```
FUniqueSocket UIpNetDriver::InitBase::__anon9fd3b0190302(TSharedRef<FInternetAddr> BindAddr, FString& Error)
```

Лямбда AST · строки 910–912

```
908 Захват лямбды — [this, BindPort, bReuseAddressAndPort, DesiredRecvSize, DesiredSendSize]
911 Возвращает this->CreateAndBindSocket(BindAddr, BindPort, bReuseAddressAndPort, DesiredRecvSize, DesiredSendSize, Error)
```

<a id="sym-558537"></a>

## UIpNetDriver::InitConnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 975 · function

```
bool UIpNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 975–1019

```
977 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IpNetDriver_InitConnect)
979 Объявляет — using namespace UE::Net::Private;
981 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
982 Если (SocketSubsystem == nullptr)
984   Вызывает UE_LOGF(LogNet, Warning, "Unable to find socket subsystem")
985   Возвращает false
988 Если ( !InitBase( true, InNotify, ConnectURL, false, Error ) )
990   Вызывает UE_LOGF(LogNet, Warning, "Failed to init net driver ConnectURL: %ls: %ls", *ConnectURL.ToString(), *Error)
991   Возвращает false
995 Записывает в ServerConnection значение NewObject<UNetConnection>(GetTransientPackage(), NetConnectionClass)
997 Вызывает ServerConnection->InitLocalConnection(this, SocketPrivate.Get(), ConnectURL, USOCK_Pending)
999 Если (!Resolver->InitConnect(ServerConnection, SocketSubsystem, GetSocket(), ConnectURL))
1001   Записывает в Error значение TEXT("Address resolution failed during InitConnect")
1002   Возвращает false
1005 Объявляет — UIpConnection* IpServerConnection = Cast<UIpConnection>(ServerConnection);
1007 Если (FNetConnectionAddressResolution* ConnResolver = FNetDriverAddressResolution::GetConnectionResolver(IpServerConnection))
1009   Если (ConnResolver->IsAddressResolutionEnabled() && !ConnResolver->IsAddressResolutionComplete())
1011     Записывает в SocketState значение ESocketState::Resolving
1015 Вызывает UE_LOGF(LogNet, Log, "Game client on port %i, rate %i", ConnectURL.Port, ServerConnection->CurrentNetSpeed )
1016 Вызывает CreateInitialClientChannels()
1018 Возвращает true
```

<a id="sym-558538"></a>

## UIpNetDriver::InitListen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1021 · function

```
bool UIpNetDriver::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 1021–1037

```
1023 Если ( !InitBase( false, InNotify, LocalURL, bReuseAddressAndPort, Error ) )
1025   Вызывает UE_LOGF(LogNet, Warning, "Failed to init net driver ListenURL: %ls: %ls", *LocalURL.ToString(), *Error)
1026   Возвращает false
1029 Вызывает InitConnectionlessHandler()
1033 Записывает в LocalURL.Port значение LocalAddr->GetPort()
1034 Вызывает UE_LOGF(LogNet, Log, "%ls IpNetDriver listening on port %i", *GetDescription(), LocalURL.Port )
1036 Возвращает true
```

<a id="sym-558539"></a>

## UIpNetDriver::TickDispatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1039 · function

```
void UIpNetDriver::TickDispatch(float DeltaTime)
```

AST · строки 1039–1308

```
1041 Вызывает LLM_SCOPE_BYTAG(NetDriver)
1043 Вызывает Super::TickDispatch( DeltaTime )
1045 Объявляет — const bool bUsingReceiveThread = SocketReceiveThreadRunnable.IsValid();
1047 Если (bUsingReceiveThread)
1049   Вызывает SocketReceiveThreadRunnable->PumpOwnerEventQueue()
1052 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1053   Записывает в PauseReceiveEnd значение (PauseReceiveEnd != 0.f && PauseReceiveEnd - (float)FPlatformTime::Seconds() > 0.f) ? PauseReceiveEnd : 0.f
1055   Если (PauseReceiveEnd != 0.f)
1057     Завершает вызов без значения
1062 Объявляет — const int32 FoundCollectionIndex = World ? World->GetLevelCollections().IndexOfByPredicate([this](const FLevelCollection& Collection) { return Collection.GetNetDriver() == this; }) : INDEX_NONE;
1067 Объявляет — FScopedLevelCollectionContextSwitch LCSwitch(FoundCollectionIndex, World);
1070 Вызывает DDoS.PreFrameReceive(DeltaTime)
1072 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
1073 Объявляет — bool bRetrieveTimestamps = CVarNetUseRecvTimestamps.GetValueOnAnyThread() != 0;
1076 Цикл — for (FPacketIterator It(this); It; ++It)
1078   Объявляет — FReceivedPacketView ReceivedPacket;
1079   Объявляет — FInPacketTraits& ReceivedTraits = ReceivedPacket.Traits;
1080   Объявляет — bool bOk = It.GetCurrentPacket(ReceivedPacket);
1081   Объявляет — const TSharedRef<const FInternetAddr> FromAddr = ReceivedPacket.Address.ToSharedRef();
1082   Объявляет — UNetConnection* Connection = nullptr;
1083   Объявляет — UIpConnection* const MyServerConnection = GetServerConnection();
1085   Если (bOk)
1088     Если (ReceivedPacket.DataView.NumBits() == 0)
1090       Вызывает DDoS.IncBadPacketCounter()
1091       Переходит к следующей итерации — continue;
1094     Вызывает FPacketAudit::NotifyLowLevelReceive((uint8*)ReceivedPacket.DataView.GetData(), ReceivedPacket.DataView.NumBytes())
1096   Иначе
1098     Если (IsRecvFailBlocking(ReceivedPacket.Error))
1100       Выходит из ближайшего цикла или switch — break;
1102     Иначе
1102       Если (ReceivedPacket.Error != SE_ECONNRESET && ReceivedPacket.Error != SE_UDP_ERR_PORT_UNREACH)
1106         Если (ReceivedPacket.Error == SE_EMSGSIZE)
1108           Вызывает DDoS.IncBadPacketCounter()
1110           Если (MyServerConnection)
1112             Если (MyServerConnection->RemoteAddr->CompareEndpoints(*FromAddr))
1114               Записывает в Connection значение MyServerConnection
1116             Иначе
1118               Вызывает UE_LOGF(LogNet, Log, "Received packet with bytes > max MTU from an incoming IP address that doesn't match expected server address: Actual: %ls Expected: %ls", *FromAddr->ToString(true), MyServerConnection->RemoteAddr.IsValid() ? *MyServerConnection->RemoteAddr->ToString(true) : TEXT("Invalid"))
1121               Переходит к следующей итерации — continue;
1125           Если (Connection != nullptr)
1127             Вызывает UE_LOGF(LogSecurity, Warning, "%ls: Malformed_Packet: Received Packet with bytes > max MTU", *Connection->RemoteAddressToString())
1130         Иначе
1132           Вызывает DDoS.IncErrorPacketCounter()
1135         Объявляет — FString ErrorString = FString::Printf(TEXT("UIpNetDriver::TickDispatch: Socket->RecvFrom: %i (%s) from %s"), static_cast<int32>(ReceivedPacket.Error), SocketSubsystem->GetSocketError(ReceivedPacket.Error), *FromAddr->ToString(true));
1142         Если (MyServerConnection != nullptr)
1147           Вызывает FIpConnectionHelper::HandleSocketRecvError(this, MyServerConnection, ErrorString)
1148           Выходит из ближайшего цикла или switch — break;
1150         Иначе
1157           Вызывает UE_CLOGF(!DDoS.CheckLogRestrictions(), LogNet, Warning, "%ls", *ErrorString)
1161         Переходит к следующей итерации — continue;
1167   Если (MyServerConnection)
1169     Если (MyServerConnection->RemoteAddr->CompareEndpoints(*FromAddr))
1171       Записывает в Connection значение MyServerConnection
1173     Иначе
1175       Вызывает UE_LOGF(LogNet, Warning, "Incoming ip address doesn't match expected server address: Actual: %ls Expected: %ls", *FromAddr->ToString(true), MyServerConnection->RemoteAddr.IsValid() ? *MyServerConnection->RemoteAddr->ToString(true) : TEXT("Invalid"))
1181   Если (Connection == nullptr)
1183     Если (TObjectPtr<UNetConnection>* ConnectionMapValue = MappedClientConnections.Find(FromAddr))
1185       Объявляет — UNetConnection* FoundConnection = *ConnectionMapValue;
1186       Если (FoundConnection)
1188         Если (ensureMsgf(FoundConnection->Driver, TEXT("Found invalid cleaned-up connection in Map: %s"), *Connection->Describe()))
1190           Записывает в Connection значение FoundConnection
1191           Вызывает check(CastChecked<UIpConnection>(Connection)->RemoteAddr->CompareEndpoints(*FromAddr))
1194       Иначе
1196         Записывает в ReceivedTraits.bFromRecentlyDisconnected значение true
1202   Если ( bOk == false )
1204     Если ( Connection )
1206       Если ( Connection != GetServerConnection() )
1218         Если ((Connection->GetConnectionState() != USOCK_Open) || (!AllowPlayerPortUnreach))
1220           Если (LogPortUnreach)
1222             Вызывает UE_LOGF(LogNet, Log, "Received ICMP port unreachable from client %ls.  Disconnecting.", *FromAddr->ToString(true))
1225           Вызывает Connection->CleanUp()
1229     Иначе
1231       Операция — ReceivedTraits.bFromRecentlyDisconnected ? DDoS.IncDisconnPacketCounter() : DDoS.IncNonConnPacketCounter()
1233       Если (LogPortUnreach && !DDoS.CheckLogRestrictions())
1235         Вызывает UE_LOGF(LogNet, Log, "Received ICMP port unreachable from %ls.  No matching connection found.", *FromAddr->ToString(true))
1240   Иначе
1242     Объявляет — bool bIgnorePacket = false;
1245     Если (Connection == nullptr)
1247       Если (DDoS.IsDDoSDetectionEnabled())
1250         Если (DDoS.ShouldBlockNonConnPackets())
1252           Вызывает DDoS.IncDroppedPacketCounter()
1253           Переходит к следующей итерации — continue;
1257         Операция — ReceivedTraits.bFromRecentlyDisconnected ? DDoS.IncDisconnPacketCounter() : DDoS.IncNonConnPacketCounter()
1259         Вызывает DDoS.CondCheckNonConnQuotasAndLimits()
1263       Объявляет — const bool bAcceptingConnection = Notify != nullptr && Notify->NotifyAcceptingConnection() == EAcceptConnection::Accept;
1265       Если (bAcceptingConnection)
1267         Если (!DDoS.CheckLogRestrictions() && !bExceededIPAggregationLimit)
1269           Вызывает TrackAndLogNewIP(FromAddr.Get())
1272         Объявляет — FPacketBufferView WorkingBuffer = It.GetWorkingBuffer();
1274         Записывает в Connection значение ProcessConnectionlessPacket(ReceivedPacket, WorkingBuffer)
1275         Записывает в bIgnorePacket значение ReceivedPacket.DataView.NumBytes() == 0
1277       Иначе
1279         Вызывает UE_LOGF(LogNet, VeryVerbose, "NotifyAcceptingConnection denied from: %ls", *FromAddr->ToString(true))
1284     Если (Connection != nullptr && !bIgnorePacket)
1286       Если (DDoS.IsDDoSDetectionEnabled())
1288         Вызывает DDoS.IncNetConnPacketCounter()
1289         Вызывает DDoS.CondCheckNetConnLimits()
1292       Если (bRetrieveTimestamps)
1294         Вызывает It.GetCurrentPacketTimestamp(Connection)
1297       Вызывает Connection->ReceivedRawPacket((uint8*)ReceivedPacket.DataView.GetData(), ReceivedPacket.DataView.NumBytes())
1302 Если (NewIPHashes.Num() > 0)
1304   Вызывает TickNewIPTracking(DeltaTime)
1307 Вызывает DDoS.PostFrameReceive()
```

<a id="sym-558540"></a>

## UIpNetDriver::TickDispatch::__anon9fd3b0190402

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1063 · function

```
UIpNetDriver::TickDispatch::__anon9fd3b0190402(const FLevelCollection& Collection)
```

Лямбда AST · строки 1063–1065

```
1062 Захват лямбды — [this]
1064 Возвращает Collection.GetNetDriver() == this
```

<a id="sym-558541"></a>

## UIpNetDriver::GetSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1310 · function

```
FSocket * UIpNetDriver::GetSocket()
```

AST · строки 1310–1323

```
1312 Объявляет — using namespace UE::Net::Private;
1314 Объявляет — UIpConnection* IpServerConnection = Cast<UIpConnection>(ServerConnection);
1316 Если (IpServerConnection != nullptr && FNetDriverAddressResolution::GetConnectionResolver(IpServerConnection)->IsAddressResolutionEnabled())
1319   Возвращает IpServerConnection->GetSocket()
1322 Возвращает SocketPrivate.Get()
```

<a id="sym-558542"></a>

## UIpNetDriver::ProcessConnectionlessPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1325 · function

```
UNetConnection * UIpNetDriver::ProcessConnectionlessPacket(FReceivedPacketView & PacketRef,const FPacketBufferView & WorkingBuffer)
```

AST с фрагментами · строки 1325–1499

```
1327 Объявляет — UNetConnection* ReturnVal = nullptr;
1328 Объявляет — TSharedPtr<StatelessConnectHandlerComponent> StatelessConnect;
1329 Объявляет — const TSharedPtr<const FInternetAddr>& Address = PacketRef.Address;
1330 Объявляет — FString IncomingAddress = Address->ToString(true);
1331 Объявляет — bool bPassedChallenge = false;
1332 Объявляет — bool bRestartedHandshake = false;
1333 Объявляет — bool bIgnorePacket = true;
1335 Если (Notify != nullptr && ConnectionlessHandler.IsValid() && StatelessConnectComponent.IsValid())
1337   Записывает в StatelessConnect значение StatelessConnectComponent.Pin()
1339   Объявляет — EIncomingResult Result = ConnectionlessHandler->IncomingConnectionless(PacketRef);
1341   Если (Result == EIncomingResult::Success)
1343     Записывает в bPassedChallenge значение StatelessConnect->HasPassedChallenge(Address, bRestartedHandshake)
1345     Если (bPassedChallenge)
1347       Если (bRestartedHandshake)
1349         Вызывает UE_LOGF(LogNet, Log, "Finding connection to update to new address: %ls", *IncomingAddress)
1351         Объявляет — TSharedPtr<StatelessConnectHandlerComponent> CurComp;
1352         Объявляет — UIpConnection* FoundConn = nullptr;
1354         Перебор — for (UNetConnection* const CurConn : ClientConnections)
1356           Записывает в CurComp значение CurConn != nullptr ? CurConn->StatelessConnectComponent.Pin() : nullptr
1358           Если (CurComp.IsValid() && StatelessConnect->DoesRestartedHandshakeMatch(*CurComp))
1360             Записывает в FoundConn значение Cast<UIpConnection>(CurConn)
1361             Выходит из ближайшего цикла или switch — break;
1365         Если (FoundConn != nullptr)
1367           Объявляет — TSharedRef<FInternetAddr> RemoteAddrRef = FoundConn->RemoteAddr.ToSharedRef();
1370           Объявляет — bool bIsValid = false;
1372           Вызывает RemoveFromNewIPTracking(RemoteAddrRef.Get())
1375           Вызывает MappedClientConnections.Remove(RemoteAddrRef)
1377           Объявляет — const FString OldAddress = RemoteAddrRef->ToString(true);
1379           Вызывает RemoteAddrRef->SetIp(*Address->ToString(false), bIsValid)
1380           Если (RemoteAddrRef->IsPortValid(Address->GetPort()))
1382             Вызывает RemoteAddrRef->SetPort(Address->GetPort())
1385           Вызывает MappedClientConnections.Add(RemoteAddrRef, FoundConn)
1388           Объявляет — int32 RecentDisconnectIdx = RecentlyDisconnectedClients.IndexOfByPredicate( [&RemoteAddrRef](const FDisconnectedClient& CurElement) { return *RemoteAddrRef == *CurElement.Address; });
1394           Если (RecentDisconnectIdx != INDEX_NONE)
1396             Вызывает RecentlyDisconnectedClients.RemoveAt(RecentDisconnectIdx)
1400           Вызывает CurComp->InitFromConnectionless(StatelessConnect.Get())
1402           Записывает в ReturnVal значение FoundConn
1405           Вызывает UE_LOGF(LogNet, Log, "Updated IP address for connection. Connection = %ls, Old Address = %ls", *FoundConn->Describe(), *OldAddress)
1407         Иначе
1409           Вызывает UE_LOGF(LogNet, Log, "Failed to find an existing connection with a matching cookie. Restarted Handshake failed.")
1414       Объявляет — int32 NewCountBytes = PacketRef.DataView.NumBytes();
1415       Объявляет — uint8* WorkingData = WorkingBuffer.Buffer.GetData();
1417       Если (NewCountBytes > 0)
1419         Объявляет — const uint8* NewData = PacketRef.DataView.GetData();
1421         Если (NewData != WorkingData)
1423           Вызывает FMemory::Memcpy(WorkingData, NewData, NewCountBytes)
1426         Записывает в bIgnorePacket значение false
1429       Записывает в PacketRef.DataView значение {WorkingData, NewCountBytes, ECountUnits::Bytes}
1433 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1434   Объявляет — else if (FParse::Param(FCommandLine::Get(), TEXT("NoPacketHandler")))
1436   Вызывает UE_CLOGF(!DDoS.CheckLogRestrictions(), LogNet, Log, "Accepting connection without handshake, due to '-NoPacketHandler'.")
1438   Записывает в bIgnorePacket значение false
1439   Записывает в bPassedChallenge значение true
1442 Операция — else { UE_LOGF(LogNet, Log, "Invalid Notify (%i) or ConnectionlessHandler (%i) or StatelessConnectComponent (%i); can't accept connections.", (int32)(Notify != nullptr), (int32)(ConnectionlessHandler.IsValid()), (int32)(StatelessConnectComponent.IsValid()))
```

<a id="sym-558543"></a>

## UIpNetDriver::ProcessConnectionlessPacket::__anon9fd3b0190502

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1390 · function

```
UIpNetDriver::ProcessConnectionlessPacket::__anon9fd3b0190502(const FDisconnectedClient& CurElement)
```

Лямбда AST · строки 1390–1392

```
1389 Захват лямбды — [&RemoteAddrRef]
1391 Возвращает *RemoteAddrRef == *CurElement.Address
```

<a id="sym-558544"></a>

## UIpNetDriver::LowLevelSend

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1501 · function

```
void UIpNetDriver::LowLevelSend(TSharedPtr<const FInternetAddr> Address,void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 1501–1555

```
1503 Если (Address.IsValid() && Address->IsValid())
1505   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1506     Если (GCurrentDuplicateIP.IsValid() && Address->CompareEndpoints(*GCurrentDuplicateIP))
1508       Объявляет — TSharedRef<FInternetAddr> NewAddr = Address->Clone();
1509       Объявляет — int32 NewPort = NewAddr->GetPort() - 9876;
1511       Вызывает NewAddr->SetPort(NewPort >= 0 ? NewPort : (65536 + NewPort))
1513       Записывает в Address значение NewAddr
1517   Объявляет — const uint8* DataToSend = reinterpret_cast<uint8*>(Data);
1519   Если (ConnectionlessHandler.IsValid())
1521     Объявляет — const ProcessedPacket ProcessedData = ConnectionlessHandler->OutgoingConnectionless(Address, (uint8*)DataToSend, CountBits, Traits);
1524     Если (!ProcessedData.bError)
1526       Записывает в DataToSend значение ProcessedData.Data
1527       Записывает в CountBits значение ProcessedData.CountBits
1529     Иначе
1531       Записывает в CountBits значение 0
1536   Объявляет — int32 BytesSent = 0;
1538   Если (CountBits > 0)
1540     Вызывает CLOCK_CYCLES(SendCycles)
1541     Вызывает GetSocket()->SendTo(DataToSend, FMath::DivideAndRoundUp(CountBits, 8), BytesSent, *Address)
1542     Вызывает UNCLOCK_CYCLES(SendCycles)
1551 Иначе
1553   Вызывает UE_LOGF(LogNet, Warning, "UIpNetDriver::LowLevelSend: Invalid send address '%ls'", *Address->ToString(true))
```

<a id="sym-558545"></a>

## UIpNetDriver::LowLevelGetNetworkNumber

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1559 · function

```
FString UIpNetDriver::LowLevelGetNetworkNumber()
```

AST · строки 1559–1562

```
1561 Возвращает LocalAddr.IsValid() ? LocalAddr->ToString(true) : FString(TEXT(""))
```

<a id="sym-558546"></a>

## UIpNetDriver::LowLevelDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1564 · function

```
void UIpNetDriver::LowLevelDestroy()
```

AST · строки 1564–1618

```
1566 Объявляет — using namespace UE::Net::Private;
1568 Вызывает Super::LowLevelDestroy()
1571 Объявляет — FSocket* CurrentSocket = GetSocket();
1572 Если (CurrentSocket != nullptr && !HasAnyFlags(RF_ClassDefaultObject))
1576   Объявляет — UIpConnection* const IpServerConnection = GetServerConnection();
1577   Если (IpServerConnection)
1579     Вызывает IpServerConnection->WaitForSendTasks()
1582   Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
1585   Если (SocketReceiveThread.IsValid() && SocketReceiveThreadRunnable.IsValid())
1587     Вызывает UE_LOGF(LogNet, Log, "Shutting down and waiting for socket receive thread for %ls", *GetDescription())
1589     Записывает в SocketReceiveThreadRunnable->bIsRunning значение false
1591     Если (!CurrentSocket->Shutdown(ESocketShutdownMode::Read))
1593       Объявляет — const ESocketErrors ShutdownError = SocketSubsystem->GetLastErrorCode();
1594       Вызывает UE_LOGF(LogNet, Log, "UIpNetDriver::LowLevelDestroy Socket->Shutdown returned error %ls (%d) for %ls", SocketSubsystem->GetSocketError(ShutdownError), static_cast<int>(ShutdownError), *GetDescription())
1597     Вызывает SCOPE_CYCLE_COUNTER(STAT_IpNetDriver_Destroy_WaitForReceiveThread)
1598     Вызывает SocketReceiveThread->WaitForCompletion()
1601   Если (!CurrentSocket->Close())
1603     Вызывает UE_LOGF(LogExit, Log, "closesocket error (%i)", (int32)SocketSubsystem->GetLastErrorCode() )
1606   Объявляет — FNetConnectionAddressResolution* ConnResolver = FNetDriverAddressResolution::GetConnectionResolver(IpServerConnection);
1608   Если (ConnResolver != nullptr && ConnResolver->IsAddressResolutionEnabled())
1610     Вызывает ConnResolver->CleanupResolutionSockets()
1613   Вызывает ClearSockets()
1615   Вызывает UE_LOGF(LogExit, Log, "%ls shut down",*GetDescription() )
```

<a id="sym-558547"></a>

## UIpNetDriver::HandleSocketsCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1621 · function

```
bool UIpNetDriver::HandleSocketsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 1621–1636

```
1623 Вызывает Ar.Logf(TEXT(""))
1624 Объявляет — FSocket* CmdSocket = GetSocket();
1625 Если (CmdSocket != nullptr)
1627   Объявляет — TSharedRef<FInternetAddr> LocalInternetAddr = GetSocketSubsystem()->CreateInternetAddr();
1628   Вызывает CmdSocket->GetAddress(*LocalInternetAddr)
1629   Вызывает Ar.Logf(TEXT("%s Socket: %s"), *GetDescription(), *LocalInternetAddr->ToString(true))
1631 Иначе
1633   Вызывает Ar.Logf(TEXT("%s Socket: null"), *GetDescription())
1635 Возвращает UNetDriver::Exec( InWorld, TEXT("SOCKETS"),Ar)
```

<a id="sym-558548"></a>

## UIpNetDriver::HandlePauseReceiveCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1638 · function

```
bool UIpNetDriver::HandlePauseReceiveCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 1638–1655

```
1640 Объявляет — FString PauseTimeStr;
1641 Объявляет — uint32 PauseTime;
1643 Если (FParse::Token(Cmd, PauseTimeStr, false) && (PauseTime = FCString::Atoi(*PauseTimeStr)) > 0)
1645   Вызывает Ar.Logf(TEXT("Pausing Socket Receives for '%i' seconds."), PauseTime)
1647   Записывает в PauseReceiveEnd значение float(FPlatformTime::Seconds() + (double)PauseTime)
1649 Иначе
1651   Вызывает Ar.Logf(TEXT("Must specify a pause time, in seconds."))
1654 Возвращает true
```

<a id="sym-558549"></a>

## UIpNetDriver::HandleRecreateSocketCommand

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1658 · function

```
bool UIpNetDriver::HandleRecreateSocketCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 1658–1682

```
1660 Объявляет — using namespace UE::Net;
1662 Объявляет — FString PortStr;
1663 Объявляет — int32 OverridePort = INDEX_NONE;
1665 Если (FParse::Token(Cmd, PortStr, false))
1667   Записывает в OverridePort значение FCString::Atoi(*PortStr)
1670 Объявляет — ERecreateSocketResult Result = RecreateSocket(OverridePort);
1672 Если (Result == ERecreateSocketResult::BeganRecreate)
1674   Вызывает Ar.Logf(TEXT("Began socket recreation."))
1676 Иначе
1678   Вызывает Ar.Logf(TEXT("Failed to trigger socket recreation. Result: %s"), ToCStr(LexToString(Result)))
1681 Возвращает true
```

<a id="sym-558550"></a>

## UIpNetDriver::TestSuddenPortChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1685 · function

```
void UIpNetDriver::TestSuddenPortChange(uint32 NumConnections)
```

AST · строки 1685–1714

```
1687 Если (ConnectionlessHandler.IsValid() && StatelessConnectComponent.IsValid())
1689   Объявляет — TSharedPtr<StatelessConnectHandlerComponent> StatelessConnect = StatelessConnectComponent.Pin();
1691   Цикл — for (int32 i = 0; i < ClientConnections.Num() && NumConnections-- > 0; i++)
1696     Если (UIpConnection* const TestConnection = Cast<UIpConnection>(ClientConnections[i]))
1698       Объявляет — TSharedRef<FInternetAddr> RemoteAddrRef = TestConnection->RemoteAddr.ToSharedRef();
1700       Вызывает MappedClientConnections.Remove(RemoteAddrRef)
1702       Вызывает TestConnection->RemoteAddr->SetPort(i + 9876)
1704       Вызывает MappedClientConnections.Add(RemoteAddrRef, TestConnection)
1709       Записывает в AllowPlayerPortUnreach значение true
1710       Вызывает UE_LOGF(LogNet, Log, "TestSuddenPortChange - Changed this connection: %ls.", *TestConnection->Describe())
```

<a id="sym-558551"></a>

## UIpNetDriver::Exec

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1718 · function

```
bool UIpNetDriver::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1718–1734

```
1720 Если (FParse::Command(&Cmd,TEXT("SOCKETS")))
1722   Возвращает HandleSocketsCommand( Cmd, Ar, InWorld )
1724 Иначе
1724   Если (FParse::Command(&Cmd, TEXT("PauseReceive")))
1726     Возвращает HandlePauseReceiveCommand(Cmd, Ar, InWorld)
1728   Иначе
1728     Если (FParse::Command(&Cmd, TEXT("RecreateSocket")))
1730       Возвращает HandleRecreateSocketCommand(Cmd, Ar, InWorld)
1733 Возвращает UNetDriver::Exec( InWorld, Cmd,Ar)
```

<a id="sym-558552"></a>

## UIpNetDriver::GetServerConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1737 · function

```
UIpConnection * UIpNetDriver::GetServerConnection()
```

AST · строки 1737–1740

```
1739 Возвращает Cast<UIpConnection>(ServerConnection)
```

<a id="sym-558553"></a>

## UIpNetDriver::TrackAndLogNewIP

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1742 · function

```
void UIpNetDriver::TrackAndLogNewIP(const FInternetAddr & InAddr)
```

AST · строки 1742–1781

```
1744 Объявляет — using namespace IPNetDriverInternal;
1746 Объявляет — const uint32 IPHash = GetTypeHash(InAddr);
1747 Объявляет — int32 HashIdx = NewIPHashes.Find(IPHash);
1749 Если (HashIdx == INDEX_NONE)
1751   Записывает в bExceededIPAggregationLimit значение NewIPHashes.Num() >= MaxIPHashes
1753   Если (LIKELY(!bExceededIPAggregationLimit))
1755     Записывает в HashIdx значение NewIPHashes.Num()
1757     Вызывает NewIPHashes.Add(IPHash)
1758     Вызывает NewIPHitCount.Add(0)
1762 Если (LIKELY(!bExceededIPAggregationLimit))
1764   Объявляет — const uint32 IPHitCount = ++NewIPHitCount[HashIdx];
1765   Объявляет — const bool bLogIPHit = IPHitCount <= static_cast<uint32>(MaxIPHitLogs);
1767   Если (bLogIPHit)
1769     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection accepted from: %ls", ToCStr(InAddr.ToString(true)))
1771   Иначе
1771     Если (IPHitCount == static_cast<uint32>(MaxIPHitLogs) + 1)
1773       Записывает в bExceededIPAggregationLimit значение AggregatedIPsToLog.Num() >= MaxAggregateIPLogs
1775       Если (!bExceededIPAggregationLimit)
1777         Вызывает AggregatedIPsToLog.Add(UIpNetDriver::FAggregatedIP{IPHash, InAddr.ToString(true)})
```

<a id="sym-558554"></a>

## UIpNetDriver::RemoveFromNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1783 · function

```
void UIpNetDriver::RemoveFromNewIPTracking(const FInternetAddr & InAddr)
```

AST · строки 1783–1819

```
1785 Объявляет — using namespace IPNetDriverInternal;
1787 Объявляет — const uint32 IPHash = GetTypeHash(InAddr);
1788 Объявляет — const int32 HashIdx = NewIPHashes.Find(IPHash);
1790 Если (HashIdx != INDEX_NONE)
1792   Объявляет — const bool bInAggregateLogList = NewIPHitCount[HashIdx] > static_cast<uint32>(MaxIPHitLogs);
1794   Если (bInAggregateLogList)
1796     Объявляет — const int32 AggIdx = AggregatedIPsToLog.IndexOfByPredicate([IPHash](const FAggregatedIP& A) { return A.IPHash == IPHash; });
1798     Если (AggIdx != INDEX_NONE)
1800       Вызывает AggregatedIPsToLog.RemoveAtSwap(AggIdx, EAllowShrinking::No)
1805   Если (NewIPHashes.Num() == 1)
1807     Вызывает ResetNewIPTracking()
1809   Иначе
1809     Если (HashIdx == NewIPHashes.Num()-1)
1811       Вызывает NewIPHashes.RemoveAt(HashIdx, EAllowShrinking::No)
1812       Вызывает NewIPHitCount.RemoveAt(HashIdx, EAllowShrinking::No)
1814     Иначе
1816       Записывает в NewIPHitCount[HashIdx] значение 0
```

<a id="sym-558555"></a>

## UIpNetDriver::RemoveFromNewIPTracking::__anon9fd3b0190602

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1796 · function

```
UIpNetDriver::RemoveFromNewIPTracking::__anon9fd3b0190602(const FAggregatedIP& A)
```

Лямбда AST · строки 1796–1796

```
1796 Захват лямбды — [IPHash]
1796 Возвращает A.IPHash == IPHash
```

<a id="sym-558556"></a>

## UIpNetDriver::ResetNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1821 · function

```
void UIpNetDriver::ResetNewIPTracking()
```

AST · строки 1821–1830

```
1823 Объявляет — using namespace IPNetDriverInternal;
1825 Вызывает NewIPHashes.Empty(MaxIPHashes)
1826 Вызывает NewIPHitCount.Empty(MaxIPHashes)
1827 Вызывает AggregatedIPsToLog.Empty(MaxAggregateIPLogs)
1828 Записывает в bExceededIPAggregationLimit значение false
1829 Записывает в NextAggregateIPLogCountdown значение 0.0
```

<a id="sym-558557"></a>

## UIpNetDriver::TickNewIPTracking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1832 · function

```
void UIpNetDriver::TickNewIPTracking(float DeltaTime)
```

AST · строки 1832–1883

```
1834 Объявляет — using namespace IPNetDriverInternal;
1836 Объявляет — bool bCheckAggregatedIPs = false;
1838 Если (NextAggregateIPLogCountdown == 0.0)
1840   Записывает в NextAggregateIPLogCountdown значение AggregateIPLogInterval + FMath::RandRange(0.0, AggregateIPLogIntervalVariance)
1842 Иначе
1844   Обновляет NextAggregateIPLogCountdown операцией -= с DeltaTime
1846   Если (NextAggregateIPLogCountdown <= 0.0)
1848     Записывает в NextAggregateIPLogCountdown значение 0.0
1849     Записывает в bCheckAggregatedIPs значение true
1853 Если (bCheckAggregatedIPs)
1855   Если (bExceededIPAggregationLimit)
1857     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection accepted aggregation: Last tracking period exceeded limit.")
1859   Иначе
1859     Если (AggregatedIPsToLog.Num() > 0)
1861       Объявляет — TStringBuilder<8192> AggregateIPLogStr;
1863       Вызывает AggregateIPLogStr.Append(TEXT("NotifyAcceptingConnection accepted aggregation: "))
1865       Цикл — for (int32 AggIdx=0; AggIdx<AggregatedIPsToLog.Num(); AggIdx++)
1867         Объявляет — const int32 HashIdx = NewIPHashes.Find(AggregatedIPsToLog[AggIdx].IPHash);
1869         Если (AggIdx > 0)
1871           Вызывает AggregateIPLogStr.Append(TEXT(", "))
1874         Вызывает AggregateIPLogStr.Append(ToCStr(AggregatedIPsToLog[AggIdx].IPStr))
1875         Вызывает AggregateIPLogStr.Appendf(TEXT(" (%i)"), NewIPHitCount[HashIdx])
1878       Вызывает UE_LOGF(LogNet, Log, "%ls", ToCStr(AggregateIPLogStr.ToString()))
1881   Вызывает ResetNewIPTracking()
```

<a id="sym-558558"></a>

## UIpNetDriver::RecreateSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1885 · function

```
UE::Net::ERecreateSocketResult UIpNetDriver::RecreateSocket(int32 OverridePort)
```

AST · строки 1885–1948

```
1887 Объявляет — using namespace UE::Net;
1888 Объявляет — using namespace UE::Net::Private;
1890 Объявляет — ERecreateSocketResult Result = ERecreateSocketResult::NoAction;
1892 Записывает в LastRecreateSocketTime значение GetElapsedTime()
1895 Если (bSupportsRecreateSocket && ServerConnection != nullptr && !ServerConnection->IsReplay())
1897   Объявляет — const ESocketState CurState = GetSocketState();
1899   Если (CurState == ESocketState::Ready)
1901     Объявляет — const int32 BindPort = OverridePort != INDEX_NONE ? OverridePort : GetClientPort();
1903     Объявляет — FString Error;
1904     Объявляет — FUniqueSocket NewSocket = CreateAndBindSocket(LocalAddr.ToSharedRef(), BindPort, false, ClientDesiredSocketReceiveBufferBytes, ClientDesiredSocketSendBufferBytes, Error);
1907     Если (NewSocket.IsValid())
1909       Вызывает UE_LOGF(LogNet, Log, "Recreated socket for bind address: %ls", ToCStr(LocalAddr->ToString(true)))
1911       Объявляет — FSetSocketComplete SetCallback = [ThisPtr = TWeakObjectPtr<UIpNetDriver>(this)]() { if (ThisPtr.IsValid()) { ThisPtr->OnRecreateSocketComplete(); } };
1920       Записывает в SocketState значение ESocketState::Recreating
1921       Записывает в Result значение ERecreateSocketResult::BeganRecreate
1923       Вызывает SetSocket_Internal(TSharedPtr<FSocket>(NewSocket.Release(), FSocketDeleter(NewSocket.GetDeleter())), MoveTemp(SetCallback))
1925     Иначе
1927       Вызывает UE_LOGF(LogNet, Warning, "Could not recreate socket for bind address %ls, got error %ls", ToCStr(LocalAddr->ToString(false)), ToCStr(Error))
1930       Записывает в Result значение ERecreateSocketResult::Error
1933   Иначе
1933     Если (CurState == ESocketState::Resolving)
1935       Записывает в Result значение ERecreateSocketResult::NotReady
1937     Иначе
1937       Если (CurState == ESocketState::Recreating)
1939         Записывает в Result значение ERecreateSocketResult::AlreadyInProgress
1941       Иначе
1943         Записывает в Result значение ERecreateSocketResult::Error
1947 Возвращает Result
```

<a id="sym-558559"></a>

## UIpNetDriver::RecreateSocket::__anon9fd3b0190702

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1913 · function

```
UIpNetDriver::RecreateSocket::__anon9fd3b0190702()
```

Лямбда AST · строки 1913–1918

```
1912 Захват лямбды — [ThisPtr = TWeakObjectPtr<UIpNetDriver>(this)]
1914 Если (ThisPtr.IsValid())
1916   Вызывает ThisPtr->OnRecreateSocketComplete()
```

<a id="sym-558560"></a>

## UIpNetDriver::OnRecreateSocketComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1950 · function

```
void UIpNetDriver::OnRecreateSocketComplete()
```

AST · строки 1950–1954

```
1952 Записывает в SocketState значение ESocketState::Ready
1953 Записывает в LastRecreateSocketTime значение GetElapsedTime()
```

<a id="sym-558561"></a>

## UIpNetDriver::SetSocket_Internal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 1956 · function

```
void UIpNetDriver::SetSocket_Internal(const TSharedPtr<FSocket> & InSocket,UE::Net::Private::FSetSocketComplete InSetCallback)
```

AST · строки 1956–2001

```
1958 Если (SocketState != ESocketState::Recreating)
1960   Записывает в SocketState значение ESocketState::Ready
1963 Объявляет — bool bHandledCallback = false;
1963 Операция — ;
1965 Если (InSocket != SocketPrivate)
1968   Объявляет — TSharedPtr<FSocket> SavedSocket = MoveTemp(SocketPrivate);
1970   Записывает в SocketPrivate значение InSocket
1972   Объявляет — const bool bUsingReceiveThread = SocketReceiveThreadRunnable.IsValid();
1974   Если (UIpConnection* IpServerConnection = GetServerConnection())
1976     Вызывает FIpConnectionHelper::SetSocket_Local(IpServerConnection, InSocket)
1978   Иначе
1980     Перебор — for (UNetConnection* CurConn : ClientConnections)
1982       Если (UIpConnection* IpConn = Cast<UIpConnection>(CurConn))
1984         Вызывает FIpConnectionHelper::SetSocket_Local(IpConn, InSocket)
1989   Если (bUsingReceiveThread)
1991     Вызывает SocketReceiveThreadRunnable->SetSocket(SocketPrivate, MoveTemp(InSetCallback))
1993     Записывает в bHandledCallback значение true
1997 Если (!bHandledCallback && InSetCallback)
1999   Вызывает InSetCallback()
```

<a id="sym-558562"></a>

## UIpNetDriver::FReceiveThreadRunnable::FReceiveThreadRunnable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2004 · function

```
UIpNetDriver::FReceiveThreadRunnable::FReceiveThreadRunnable(UIpNetDriver * InOwningNetDriver)
```

Границы Ctags · строки 2004–2010

```
2009 Записывает в SocketSubsystem значение OwningNetDriver->GetSocketSubsystem()
```

<a id="sym-558563"></a>

## UIpNetDriver::FReceiveThreadRunnable::DispatchPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2012 · function

```
bool UIpNetDriver::FReceiveThreadRunnable::DispatchPacket(FReceivedPacket && IncomingPacket,int32 NbBytesRead)
```

Границы Ctags · строки 2012–2019

```
2014 Вызывает IncomingPacket.PacketBytes.SetNum(FMath::Max(NbBytesRead, 0), EAllowShrinking::No)
2015 Записывает в IncomingPacket.PlatformTimeSeconds значение FPlatformTime::Seconds()
2018 Возвращает ReceiveQueue.Enqueue(MoveTemp(IncomingPacket))
```

<a id="sym-558564"></a>

## UIpNetDriver::FReceiveThreadRunnable::Run

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2021 · function

```
uint32 UIpNetDriver::FReceiveThreadRunnable::Run()
```

Границы Ctags · строки 2021–2154

```
2023 Объявляет — using namespace UE::Net::Private;
2025 Объявляет — const int32 PollTimeMS = CVarNetIpNetDriverReceiveThreadPollTimeMS.GetValueOnAnyThread();
2026 Объявляет — const FTimespan Timeout = FTimespan::FromMilliseconds(PollTimeMS);
2027 Объявляет — const float SleepTimeForWaitableErrorsInSec = CVarRcvThreadSleepTimeForWaitableErrorsInSeconds.GetValueOnAnyThread();
2028 Объявляет — const int32 ActionForLongRecvErrors = CVarRcvThreadShouldSleepForLongRecvErrors.GetValueOnAnyThread();
2030 Вызывает UE_LOGF(LogNet, Log, "UIpNetDriver::FReceiveThreadRunnable::Run starting up.")
2033 Цикл с условием — while (bIsRunning && !Socket.IsValid())
2036   Вызывает PumpCommandQueue()
2038   Объявляет — const float NoSocketSetSleep = .03f;
2039   Вызывает FPlatformProcess::SleepNoStats(NoSocketSetSleep)
2043 Цикл с условием — while (bIsRunning && Socket.IsValid())
2047   Объявляет — UIpConnection* ServerConn = OwningNetDriver->GetServerConnection();
2049   Если (ServerConn != nullptr && FNetDriverAddressResolution::GetConnectionResolver(ServerConn)->HasAddressResolutionFailed())
2051     Вызывает ClearSocket()
2053     Выходит из ближайшего цикла или switch — break;
2056   Объявляет — FReceivedPacket IncomingPacket;
2058   Объявляет — bool bReceiveQueueFull = false;
2059   Объявляет — const bool bWaitResult = Socket->Wait(ESocketWaitConditions::WaitForRead, Timeout);
2061   Вызывает PumpCommandQueue()
2063   Если (bWaitResult)
2065     Объявляет — bool bOk = false;
2066     Объявляет — int32 BytesRead = 0;
2068     Записывает в IncomingPacket.FromAddress значение SocketSubsystem->CreateInternetAddr()
2070     Вызывает IncomingPacket.PacketBytes.AddUninitialized(MAX_PACKET_SIZE)
2073     Вызывает SCOPE_CYCLE_COUNTER(STAT_IpNetDriver_RecvFromSocket)
2074     Записывает в bOk значение Socket->RecvFrom(IncomingPacket.PacketBytes.GetData(), IncomingPacket.PacketBytes.Num(), BytesRead, *IncomingPacket.FromAddress)
2077     Если (bOk)
2080       Если (BytesRead != 0)
2082         Объявляет — const bool bSuccess = DispatchPacket(MoveTemp(IncomingPacket), BytesRead);
2083         Записывает в bReceiveQueueFull значение !bSuccess
2086     Иначе
2089       Объявляет — ESocketErrors RecvFromError = SocketSubsystem->GetLastErrorCode();
2091       Если (IsRecvFailBlocking(RecvFromError) == false)
2094         Записывает в IncomingPacket.Error значение RecvFromError
2095         Объявляет — const bool bSuccess = DispatchPacket(MoveTemp(IncomingPacket), BytesRead);
2096         Записывает в bReceiveQueueFull значение !bSuccess
2099       Если (IPNetDriverInternal::IsLongRecvError(RecvFromError))
2101         Если (ActionForLongRecvErrors == 1)
2103           Если (SleepTimeForWaitableErrorsInSec >= 0.f)
2105             Вызывает FPlatformProcess::SleepNoStats(SleepTimeForWaitableErrorsInSec)
2108         Иначе
2108           Если (ActionForLongRecvErrors == 2)
2110             Выходит из ближайшего цикла или switch — break;
2115   Иначе
2117     Объявляет — ESocketErrors WaitError = SocketSubsystem->GetLastErrorCode();
2119     Если (IPNetDriverInternal::ShouldSleepOnWaitError(WaitError))
2121       Если (SleepTimeForWaitableErrorsInSec >= 0.0)
2123         Вызывает FPlatformProcess::SleepNoStats(SleepTimeForWaitableErrorsInSec)
2126     Иначе
2126       Если (IsRecvFailBlocking(WaitError) == false)
2129         Записывает в IncomingPacket.Error значение WaitError
2130         Объявляет — const bool bSuccess = DispatchPacket(MoveTemp(IncomingPacket), 0);
2131         Записывает в bReceiveQueueFull значение !bSuccess
2135   Если (bReceiveQueueFull)
2137     Если (SleepTimeForWaitableErrorsInSec >= 0.0)
2139       Вызывает FPlatformProcess::SleepNoStats(SleepTimeForWaitableErrorsInSec)
2145 Цикл с условием — while (bIsRunning && Socket.IsValid())
2147   Вызывает PumpCommandQueue()
2148   Вызывает FPlatformProcess::SleepNoStats(PollTimeMS / 1000.f)
2151 Вызывает UE_LOGF(LogNet, Log, "UIpNetDriver::FReceiveThreadRunnable::Run returning.")
2153 Возвращает 0
```

<a id="sym-558565"></a>

## UIpNetDriver::FReceiveThreadRunnable::PumpOwnerEventQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2156 · function

```
void UIpNetDriver::FReceiveThreadRunnable::PumpOwnerEventQueue()
```

Границы Ctags · строки 2156–2162

```
2158 Цикл с условием — while (TOptional<TUniqueFunction<void()>> CurCommand = OwnerEventQueue.Dequeue())
2160   Вызывает (*CurCommand)()
```

<a id="sym-558566"></a>

## UIpNetDriver::FReceiveThreadRunnable::PumpCommandQueue

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2164 · function

```
void UIpNetDriver::FReceiveThreadRunnable::PumpCommandQueue()
```

Границы Ctags · строки 2164–2170

```
2166 Цикл с условием — while (TOptional<TUniqueFunction<void()>> CurCommand = CommandQueue.Dequeue())
2168   Вызывает (*CurCommand)()
```

<a id="sym-558567"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2172 · function

```
void UIpNetDriver::FReceiveThreadRunnable::SetSocket(const TSharedPtr<FSocket> & InGameThreadSocket,UE::Net::Private::FSetSocketComplete InGameThreadSetCallback)
```

Границы Ctags · строки 2172–2179

```
2175 Вызывает CommandQueue.Enqueue([this, GameThreadSocket = InGameThreadSocket, GameThreadSetCallback = MoveTemp(InGameThreadSetCallback)]() mutable { this->SetSocketImpl(GameThreadSocket, MoveTemp(GameThreadSetCallback)); })
```

<a id="sym-558568"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocket::__anon9fd3b0190802

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2176 · function

```
UIpNetDriver::FReceiveThreadRunnable::SetSocket::__anon9fd3b0190802()
```

Лямбда AST · строки 2176–2178

```
2175 Захват лямбды — [this, GameThreadSocket = InGameThreadSocket, GameThreadSetCallback = MoveTemp(InGameThreadSetCallback)]
2177 Вызывает this->SetSocketImpl(GameThreadSocket, MoveTemp(GameThreadSetCallback))
```

<a id="sym-558569"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2181 · function

```
void UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl(const TSharedPtr<FSocket> & InGameThreadSocket,UE::Net::Private::FSetSocketComplete InGameThreadSetCallback)
```

Границы Ctags · строки 2181–2195

```
2184 Вызывает ClearSocket()
2186 Записывает в Socket значение InGameThreadSocket
2188 Если (InGameThreadSetCallback)
2190   Вызывает OwnerEventQueue.Enqueue([GameThreadSetCallback = MoveTemp(InGameThreadSetCallback)]() mutable { GameThreadSetCallback(); })
```

<a id="sym-558570"></a>

## UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl::__anon9fd3b0190902

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2191 · function

```
UIpNetDriver::FReceiveThreadRunnable::SetSocketImpl::__anon9fd3b0190902()
```

Лямбда AST · строки 2191–2193

```
2190 Захват лямбды — [GameThreadSetCallback = MoveTemp(InGameThreadSetCallback)]
2192 Вызывает GameThreadSetCallback()
```

<a id="sym-558571"></a>

## UIpNetDriver::FReceiveThreadRunnable::ClearSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2197 · function

```
void UIpNetDriver::FReceiveThreadRunnable::ClearSocket()
```

Границы Ctags · строки 2197–2214

```
2199 Если (Socket.IsValid())
2201   Объявляет — TSharedPtr<FSocket> GameThreadSocket = MoveTemp(Socket);
2203   Вызывает Socket.Reset()
2206   Если (GameThreadSocket.IsValid())
2208     Вызывает OwnerEventQueue.Enqueue([GameThreadSocket = MoveTemp(GameThreadSocket)]() mutable { GameThreadSocket.Reset(); })
```

<a id="sym-558572"></a>

## UIpNetDriver::FReceiveThreadRunnable::ClearSocket::__anon9fd3b0190a02

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/IpNetDriver.cpp, строка 2209 · function

```
UIpNetDriver::FReceiveThreadRunnable::ClearSocket::__anon9fd3b0190a02()
```

Лямбда AST · строки 2209–2211

```
2208 Захват лямбды — [GameThreadSocket = MoveTemp(GameThreadSocket)]
2210 Вызывает GameThreadSocket.Reset()
```

<a id="sym-558573"></a>

## UJoinSessionCallbackProxy::UJoinSessionCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/JoinSessionCallbackProxy.cpp, строка 14 · function

```
UJoinSessionCallbackProxy::UJoinSessionCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer) , Delegate(FOnJoinSessionCompleteDelegate::CreateUObject(this, &ThisClass::OnCompleted))
17 Пустое тело функции.
```

<a id="sym-558574"></a>

## UJoinSessionCallbackProxy::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/JoinSessionCallbackProxy.cpp, строка 20 · function

```
UJoinSessionCallbackProxy * UJoinSessionCallbackProxy::JoinSession(UObject * WorldContextObject,class APlayerController * PlayerController,const FBlueprintSessionResult & SearchResult)
```

AST · строки 20–27

```
22 Объявляет — UJoinSessionCallbackProxy* Proxy = NewObject<UJoinSessionCallbackProxy>();
23 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
24 Записывает в Proxy->OnlineSearchResult значение SearchResult.OnlineResult
25 Записывает в Proxy->WorldContextObject значение WorldContextObject
26 Возвращает Proxy
```

<a id="sym-558575"></a>

## UJoinSessionCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/JoinSessionCallbackProxy.cpp, строка 29 · function

```
void UJoinSessionCallbackProxy::Activate()
```

AST · строки 29–53

```
31 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("JoinSession"), WorldContextObject);
32 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
34 Если (Helper.IsValid())
36   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
37   Если (Sessions.IsValid())
39     Записывает в DelegateHandle значение Sessions->AddOnJoinSessionCompleteDelegate_Handle(Delegate)
40     Вызывает Sessions->JoinSession(*Helper.UserID, NAME_GameSession, OnlineSearchResult)
43     Завершает вызов без значения
45   Иначе
47     Вызывает FFrame::KismetExecutionMessage(TEXT("Sessions not supported by Online Subsystem"), ELogVerbosity::Warning)
52 Вызывает OnFailure.Broadcast()
```

<a id="sym-558576"></a>

## UJoinSessionCallbackProxy::OnCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/JoinSessionCallbackProxy.cpp, строка 55 · function

```
void UJoinSessionCallbackProxy::OnCompleted(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 55–83

```
57 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("JoinSessionCallback"), WorldContextObject);
58 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
60 Если (Helper.IsValid())
62   Объявляет — auto Sessions = Helper.OnlineSub->GetSessionInterface();
63   Если (Sessions.IsValid())
65     Вызывает Sessions->ClearOnJoinSessionCompleteDelegate_Handle(DelegateHandle)
67     Если (Result == EOnJoinSessionCompleteResult::Success)
70       Объявляет — FString ConnectString;
71       Если (Sessions->GetResolvedConnectString(NAME_GameSession, ConnectString) && PlayerControllerWeakPtr.IsValid())
73         Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Join session: traveling to %s"), *ConnectString)
74         Вызывает PlayerControllerWeakPtr->ClientTravel(ConnectString, TRAVEL_Absolute)
75         Вызывает OnSuccess.Broadcast()
76         Завершает вызов без значения
82 Вызывает OnFailure.Broadcast()
```

<a id="sym-558577"></a>

## ULeaderboardBlueprintLibrary::ULeaderboardBlueprintLibrary

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardBlueprintLibrary.cpp, строка 14 · function

```
ULeaderboardBlueprintLibrary::ULeaderboardBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-558578"></a>

## ULeaderboardBlueprintLibrary::WriteLeaderboardObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardBlueprintLibrary.cpp, строка 19 · function

```
bool ULeaderboardBlueprintLibrary::WriteLeaderboardObject(APlayerController * PlayerController,class FOnlineLeaderboardWrite & WriteObject)
```

AST · строки 19–60

```
21 Если (APlayerState* PlayerState = (PlayerController != NULL) ? ToRawPtr(PlayerController->PlayerState) : NULL)
23   Объявляет — FUniqueNetIdPtr UserId = PlayerState->GetUniqueId().GetUniqueNetId();
24   Если (UserId.IsValid())
26     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
28       Объявляет — IOnlineLeaderboardsPtr Leaderboards = OnlineSub->GetLeaderboardsInterface();
29       Если (Leaderboards.IsValid())
32         Объявляет — bool bResult = Leaderboards->WriteLeaderboards(PlayerState->SessionName, *UserId, WriteObject);
35         Объявляет — bool bFlushResult = Leaderboards->FlushLeaderboards(PlayerState->SessionName);
37         Возвращает bResult && bFlushResult
39       Иначе
41         Вызывает FFrame::KismetExecutionMessage(TEXT("WriteLeaderboardObject - Leaderboards not supported by Online Subsystem"), ELogVerbosity::Warning)
44     Иначе
46       Вызывает FFrame::KismetExecutionMessage(TEXT("WriteLeaderboardObject - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
49   Иначе
51     Вызывает FFrame::KismetExecutionMessage(TEXT("WriteLeaderboardObject - Cannot map local player to unique net ID"), ELogVerbosity::Warning)
54 Иначе
56   Вызывает FFrame::KismetExecutionMessage(TEXT("WriteLeaderboardObject - Invalid player state"), ELogVerbosity::Warning)
59 Возвращает false
```

<a id="sym-558579"></a>

## ULeaderboardBlueprintLibrary::WriteLeaderboardInteger

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardBlueprintLibrary.cpp, строка 62 · function

```
bool ULeaderboardBlueprintLibrary::WriteLeaderboardInteger(APlayerController * PlayerController,FName StatName,int32 StatValue)
```

AST · строки 62–74

```
64 Объявляет — FOnlineLeaderboardWrite WriteObject;
65 Объявляет — const FString StatNameString = StatName.ToString();
66 Вызывает WriteObject.LeaderboardNames.Add(StatNameString)
67 Записывает в WriteObject.RatedStat значение StatNameString
68 Записывает в WriteObject.DisplayFormat значение ELeaderboardFormat::Number
69 Записывает в WriteObject.SortMethod значение ELeaderboardSort::Descending
70 Записывает в WriteObject.UpdateMethod значение ELeaderboardUpdateMethod::KeepBest
71 Вызывает WriteObject.SetIntStat(StatNameString, StatValue)
73 Возвращает WriteLeaderboardObject(PlayerController, WriteObject)
```

<a id="sym-558580"></a>

## ULeaderboardFlushCallbackProxy::ULeaderboardFlushCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 13 · function

```
ULeaderboardFlushCallbackProxy::ULeaderboardFlushCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-558581"></a>

## ULeaderboardFlushCallbackProxy::TriggerFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 18 · function

```
void ULeaderboardFlushCallbackProxy::TriggerFlush(APlayerController * PlayerController,FName InSessionName)
```

AST · строки 18–63

```
20 Записывает в bFailedToEvenSubmit значение true
22 Если (APlayerState* PlayerState = (PlayerController != NULL) ? ToRawPtr(PlayerController->PlayerState) : NULL)
24   Объявляет — FUniqueNetIdPtr UserID = PlayerState->GetUniqueId().GetUniqueNetId();
25   Если (UserID.IsValid())
27     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
29       Объявляет — IOnlineLeaderboardsPtr Leaderboards = OnlineSub->GetLeaderboardsInterface();
30       Если (Leaderboards.IsValid())
33         Записывает в LeaderboardFlushCompleteDelegate значение FOnLeaderboardFlushCompleteDelegate::CreateUObject(this, &ULeaderboardFlushCallbackProxy::OnFlushCompleted)
34         Записывает в LeaderboardFlushCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardFlushCompleteDelegate_Handle(LeaderboardFlushCompleteDelegate)
37         Вызывает Leaderboards->FlushLeaderboards(InSessionName)
39       Иначе
41         Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardFlushCallbackProxy::TriggerFlush - Leaderboards not supported by Online Subsystem"), ELogVerbosity::Warning)
44     Иначе
46       Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardFlushCallbackProxy::TriggerFlush - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
49   Иначе
51     Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardFlushCallbackProxy::TriggerFlush - Cannot map local player to unique net ID"), ELogVerbosity::Warning)
54 Иначе
56   Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardQueryCallbackProxy::TriggerFlush - Invalid player state"), ELogVerbosity::Warning)
59 Если (bFailedToEvenSubmit)
61   Вызывает OnFlushCompleted(InSessionName, false)
```

<a id="sym-558582"></a>

## ULeaderboardFlushCallbackProxy::OnFlushCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 66 · function

```
void ULeaderboardFlushCallbackProxy::OnFlushCompleted(FName SessionName,bool bWasSuccessful)
```

AST · строки 66–78

```
68 Вызывает RemoveDelegate()
70 Если (bWasSuccessful)
72   Вызывает OnSuccess.Broadcast(SessionName)
74 Иначе
76   Вызывает OnFailure.Broadcast(SessionName)
```

<a id="sym-558583"></a>

## ULeaderboardFlushCallbackProxy::RemoveDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 80 · function

```
void ULeaderboardFlushCallbackProxy::RemoveDelegate()
```

AST · строки 80–93

```
82 Если (!bFailedToEvenSubmit)
84   Если (IOnlineSubsystem* OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
86     Объявляет — IOnlineLeaderboardsPtr Leaderboards = OnlineSub->GetLeaderboardsInterface();
87     Если (Leaderboards.IsValid())
89       Вызывает Leaderboards->ClearOnLeaderboardFlushCompleteDelegate_Handle(LeaderboardFlushCompleteDelegateHandle)
```

<a id="sym-558584"></a>

## ULeaderboardFlushCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 95 · function

```
void ULeaderboardFlushCallbackProxy::BeginDestroy()
```

AST · строки 95–100

```
97 Вызывает RemoveDelegate()
99 Вызывает Super::BeginDestroy()
```

<a id="sym-558585"></a>

## ULeaderboardFlushCallbackProxy::CreateProxyObjectForFlush

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardFlushCallbackProxy.cpp, строка 102 · function

```
ULeaderboardFlushCallbackProxy * ULeaderboardFlushCallbackProxy::CreateProxyObjectForFlush(class APlayerController * PlayerController,FName SessionName)
```

AST · строки 102–108

```
104 Объявляет — ULeaderboardFlushCallbackProxy* Proxy = NewObject<ULeaderboardFlushCallbackProxy>();
105 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
106 Вызывает Proxy->TriggerFlush(PlayerController, SessionName)
107 Возвращает Proxy
```

<a id="sym-558586"></a>

## ULeaderboardQueryCallbackProxy::ULeaderboardQueryCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 15 · function

```
ULeaderboardQueryCallbackProxy::ULeaderboardQueryCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-558587"></a>

## ULeaderboardQueryCallbackProxy::TriggerQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 20 · function

```
void ULeaderboardQueryCallbackProxy::TriggerQuery(APlayerController * PlayerController,const FString & InStatName,EOnlineKeyValuePairDataType::Type StatType)
```

AST · строки 20–77

```
22 Записывает в bFailedToEvenSubmit значение true
24 Записывает в WorldPtr значение (PlayerController != NULL) ? PlayerController->GetWorld() : NULL
25 Если (APlayerState* PlayerState = (PlayerController != NULL) ? ToRawPtr(PlayerController->PlayerState) : NULL)
27   Объявляет — FUniqueNetIdPtr UserID = PlayerState->GetUniqueId().GetUniqueNetId();
28   Если (UserID.IsValid())
30     Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
32       Объявляет — IOnlineLeaderboardsPtr Leaderboards = OnlineSub->GetLeaderboardsInterface();
33       Если (Leaderboards.IsValid())
35         Записывает в bFailedToEvenSubmit значение false
37         Записывает в StatName значение InStatName
38         Записывает в ReadObject значение MakeShareable(new FOnlineLeaderboardRead())
39         Записывает в ReadObject->LeaderboardName значение InStatName
40         Записывает в ReadObject->SortedColumn значение InStatName
41         Операция — new (ReadObject->ColumnMetadata) FColumnMetaData(InStatName, StatType)
44         Записывает в LeaderboardReadCompleteDelegate значение FOnLeaderboardReadCompleteDelegate::CreateUObject(this, &ULeaderboardQueryCallbackProxy::OnStatsRead)
45         Записывает в LeaderboardReadCompleteDelegateHandle значение Leaderboards->AddOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegate)
47         Объявляет — TArray< FUniqueNetIdRef > ListOfIDs;
48         Вызывает ListOfIDs.Add(UserID.ToSharedRef())
50         Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
51         Вызывает Leaderboards->ReadLeaderboards(ListOfIDs, ReadObjectRef)
53       Иначе
55         Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardQueryCallbackProxy::TriggerQuery - Leaderboards not supported by Online Subsystem"), ELogVerbosity::Warning)
58     Иначе
60       Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardQueryCallbackProxy::TriggerQuery - Invalid or uninitialized OnlineSubsystem"), ELogVerbosity::Warning)
63   Иначе
65     Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardQueryCallbackProxy::TriggerQuery - Cannot map local player to unique net ID"), ELogVerbosity::Warning)
68 Иначе
70   Вызывает FFrame::KismetExecutionMessage(TEXT("ULeaderboardQueryCallbackProxy::TriggerQuery - Invalid player state"), ELogVerbosity::Warning)
73 Если (bFailedToEvenSubmit && (PlayerController != NULL))
75   Вызывает OnStatsRead(false)
```

<a id="sym-558588"></a>

## ULeaderboardQueryCallbackProxy::OnStatsRead

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 79 · function

```
void ULeaderboardQueryCallbackProxy::OnStatsRead(bool bWasSuccessful)
```

AST · строки 79–121

```
81 Вызывает RemoveDelegate()
83 Объявляет — bool bFoundValue = false;
84 Объявляет — int32 Value = 0;
86 Если (bWasSuccessful)
88   Если (ReadObject.IsValid())
90     Цикл — for (int Idx = 0; Idx < ReadObject->Rows.Num(); ++Idx)
92       Объявляет — FVariantData* Variant = ReadObject->Rows[Idx].Columns.Find(StatName);
94       Если (Variant != nullptr)
96         Записывает в bFoundValue значение true
97         Вызывает Variant->GetValue(Value)
103 Если (bFoundValue)
105   Записывает в bSavedWasSuccessful значение true
106   Записывает в SavedValue значение Value
108 Иначе
110   Записывает в bSavedWasSuccessful значение false
111   Записывает в SavedValue значение 0
114 Если (UWorld* World = WorldPtr.Get())
117   Объявляет — FTimerHandle TimerHandle;
118   Вызывает World->GetTimerManager().SetTimer(OnStatsRead_DelayedTimerHandle, this, &ULeaderboardQueryCallbackProxy::OnStatsRead_Delayed, 0.001f, false)
120 Записывает в ReadObject значение NULL
```

<a id="sym-558589"></a>

## ULeaderboardQueryCallbackProxy::OnStatsRead_Delayed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 123 · function

```
void ULeaderboardQueryCallbackProxy::OnStatsRead_Delayed()
```

AST · строки 123–133

```
125 Если (bSavedWasSuccessful)
127   Вызывает OnSuccess.Broadcast(SavedValue)
129 Иначе
131   Вызывает OnFailure.Broadcast(0)
```

<a id="sym-558590"></a>

## ULeaderboardQueryCallbackProxy::RemoveDelegate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 135 · function

```
void ULeaderboardQueryCallbackProxy::RemoveDelegate()
```

AST · строки 135–148

```
137 Если (!bFailedToEvenSubmit)
139   Если (IOnlineSubsystem* OnlineSub = IOnlineSubsystem::IsLoaded() ? IOnlineSubsystem::Get() : nullptr)
141     Объявляет — IOnlineLeaderboardsPtr Leaderboards = OnlineSub->GetLeaderboardsInterface();
142     Если (Leaderboards.IsValid())
144       Вызывает Leaderboards->ClearOnLeaderboardReadCompleteDelegate_Handle(LeaderboardReadCompleteDelegateHandle)
```

<a id="sym-558591"></a>

## ULeaderboardQueryCallbackProxy::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 150 · function

```
void ULeaderboardQueryCallbackProxy::BeginDestroy()
```

AST · строки 150–156

```
152 Записывает в ReadObject значение NULL
153 Вызывает RemoveDelegate()
155 Вызывает Super::BeginDestroy()
```

<a id="sym-558592"></a>

## ULeaderboardQueryCallbackProxy::CreateProxyObjectForIntQuery

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LeaderboardQueryCallbackProxy.cpp, строка 158 · function

```
ULeaderboardQueryCallbackProxy * ULeaderboardQueryCallbackProxy::CreateProxyObjectForIntQuery(class APlayerController * PlayerController,const FString & StatName)
```

AST · строки 158–164

```
160 Объявляет — ULeaderboardQueryCallbackProxy* Proxy = NewObject<ULeaderboardQueryCallbackProxy>();
161 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
162 Вызывает Proxy->TriggerQuery(PlayerController, StatName, EOnlineKeyValuePairDataType::Int32)
163 Возвращает Proxy
```

<a id="sym-558593"></a>

## ULogoutCallbackProxy::ULogoutCallbackProxy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LogoutCallbackProxy.cpp, строка 12 · function

```
ULogoutCallbackProxy::ULogoutCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer) , WorldContextObject(nullptr)
15 Пустое тело функции.
```

<a id="sym-558594"></a>

## ULogoutCallbackProxy::Logout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LogoutCallbackProxy.cpp, строка 18 · function

```
ULogoutCallbackProxy * ULogoutCallbackProxy::Logout(UObject * WorldContextObject,class APlayerController * PlayerController)
```

AST · строки 18–24

```
20 Объявляет — ULogoutCallbackProxy* Proxy = NewObject<ULogoutCallbackProxy>();
21 Записывает в Proxy->PlayerControllerWeakPtr значение PlayerController
22 Записывает в Proxy->WorldContextObject значение WorldContextObject
23 Возвращает Proxy
```

<a id="sym-558595"></a>

## ULogoutCallbackProxy::Activate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LogoutCallbackProxy.cpp, строка 26 · function

```
void ULogoutCallbackProxy::Activate()
```

AST · строки 26–73

```
28 Если (!PlayerControllerWeakPtr.IsValid())
30   Вызывает FFrame::KismetExecutionMessage(TEXT("A player controller must be provided in order to show the external login UI."), ELogVerbosity::Warning)
31   Вызывает OnFailure.Broadcast(PlayerControllerWeakPtr.Get())
32   Завершает вызов без значения
35 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("Logout"), WorldContextObject);
36 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
38 Если (Helper.OnlineSub == nullptr)
40   Вызывает OnFailure.Broadcast(PlayerControllerWeakPtr.Get())
41   Завершает вызов без значения
44 Объявляет — IOnlineIdentityPtr OnlineIdentity = Helper.OnlineSub->GetIdentityInterface();
45 Если (!OnlineIdentity.IsValid())
47   Вызывает FFrame::KismetExecutionMessage(TEXT("Logout: identity functionality not supported by the current online subsystem"), ELogVerbosity::Warning)
48   Вызывает OnFailure.Broadcast(PlayerControllerWeakPtr.Get())
49   Завершает вызов без значения
52 Объявляет — const ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerControllerWeakPtr->Player);
54 Если (LocalPlayer == nullptr)
56   Вызывает FFrame::KismetExecutionMessage(TEXT("Only local players can log out"), ELogVerbosity::Warning)
57   Вызывает OnFailure.Broadcast(PlayerControllerWeakPtr.Get())
58   Завершает вызов без значения
61 Объявляет — const int32 ControllerId = LocalPlayer->GetControllerId();
63 Если (!OnlineIdentity->OnLogoutCompleteDelegates[ControllerId].IsBoundToObject(this))
65   Записывает в OnLogoutCompleteDelegateHandle значение OnlineIdentity->AddOnLogoutCompleteDelegate_Handle(ControllerId, FOnLogoutCompleteDelegate::CreateUObject(this, &ULogoutCallbackProxy::OnLogoutCompleted))
67   Вызывает OnlineIdentity->Logout(ControllerId)
69 Иначе
```

<a id="sym-558596"></a>

## ULogoutCallbackProxy::OnLogoutCompleted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/LogoutCallbackProxy.cpp, строка 75 · function

```
void ULogoutCallbackProxy::OnLogoutCompleted(int LocalPlayerNum,bool bWasSuccessful)
```

AST · строки 75–97

```
77 Объявляет — FOnlineSubsystemBPCallHelper Helper(TEXT("Logout"), WorldContextObject);
78 Вызывает Helper.QueryIDFromPlayerController(PlayerControllerWeakPtr.Get())
80 Если (Helper.IsValid())
82   Объявляет — IOnlineIdentityPtr OnlineIdentity = Helper.OnlineSub->GetIdentityInterface();
83   Если (OnlineIdentity.IsValid())
85     Вызывает OnlineIdentity->ClearOnLogoutCompleteDelegate_Handle(LocalPlayerNum, OnLogoutCompleteDelegateHandle)
89 Если (bWasSuccessful)
91   Вызывает OnSuccess.Broadcast(PlayerControllerWeakPtr.Get())
93 Иначе
95   Вызывает OnFailure.Broadcast(PlayerControllerWeakPtr.Get())
```

<a id="sym-558597"></a>

## UE::Net::Private::IsNumericIPv4Address

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 40 · function

```
bool UE::Net::Private::IsNumericIPv4Address(const FString & Host)
```

AST · строки 40–64

```
42 Объявляет — TArray<FString> Tokens;
44 Если (Host.ParseIntoArray(Tokens, TEXT("."), false) == 4)
46   Перебор — for (const FString& Token : Tokens)
48     Если (!UE::String::IsNumericOnlyDigits(Token))
50       Возвращает false
53     Объявляет — const int32 Octet = FCString::Atoi(*Token);
54     Если (Octet < 0 || Octet > MAX_uint8)
56       Возвращает false
60   Возвращает true
63 Возвращает false
```

<a id="sym-558598"></a>

## UE::Net::Private::FNetDriverAddressResolution::InitBindSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 70 · function

```
bool UE::Net::Private::FNetDriverAddressResolution::InitBindSockets(FCreateAndBindSocketFunc CreateAndBindSocketFunc,EInitBindSocketsFlags Flags,ISocketSubsystem * SocketSubsystem,FString & Error)
```

AST · строки 70–121

```
73 Объявляет — TArray<TSharedRef<FInternetAddr>> BindAddresses = SocketSubsystem->GetLocalBindAddresses();
76 Если (BindAddresses.Num() == 0)
78   Записывает в Error значение TEXT("No binding addresses could be found or grabbed for this platform! Sockets could not be created!")
79   Возвращает false
83 Перебор — for (TSharedRef<FInternetAddr>& BindAddr : BindAddresses)
85   Объявляет — FUniqueSocket NewSocket = CreateAndBindSocketFunc(BindAddr, Error);
87   Если (NewSocket.IsValid())
89     Вызывает UE_LOGF(LogNet, Log, "Created socket for bind address: %ls", ToCStr(BindAddr->ToString(true)))
91     Вызывает BoundSockets.Emplace(NewSocket.Release(), FSocketDeleter(NewSocket.GetDeleter()))
93   Иначе
95     Вызывает UE_LOGF(LogNet, Warning, "Could not create socket for bind address %ls, got error %ls", ToCStr(BindAddr->ToString(false)), ToCStr(Error))
98     Записывает в Error значение TEXT("")
100     Переходит к следующей итерации — continue;
104   Если (EnumHasAnyFlags(Flags, EInitBindSocketsFlags::Server))
106     Выходит из ближайшего цикла или switch — break;
110 Если (!Error.IsEmpty() || BoundSockets.Num() == 0)
112   Вызывает UE_LOGF(LogNet, Warning, "Encountered an error while creating sockets for the bind addresses. %ls", *Error)
115   Вызывает BoundSockets.Reset()
117   Возвращает false
120 Возвращает true
```

<a id="sym-558599"></a>

## UE::Net::Private::FNetDriverAddressResolution::InitConnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 123 · function

```
bool UE::Net::Private::FNetDriverAddressResolution::InitConnect(UNetConnection * ServerConnection,ISocketSubsystem * SocketSubsystem,const FSocket * ActiveSocket,const FURL & ConnectURL)
```

AST · строки 123–210

```
126 Объявляет — UIpConnection* IPConnection = CastChecked<UIpConnection>(ServerConnection);
127 Объявляет — int32 DestinationPort = ConnectURL.Port;
129 Если (IPConnection->Resolver->IsAddressResolutionEnabled())
131   Записывает в IPConnection->Resolver->BindSockets значение MoveTemp(BoundSockets)
134   Объявляет — TWeakObjectPtr<UIpConnection> SafeConnectionPtr(IPConnection);
136   Объявляет — auto AsyncResolverHandler = [SafeConnectionPtr, ConnectURL](FAddressInfoResult Results) { FGCScopeGuard Guard; // Check if we still have a valid pointer if (!SafeConnectionPtr.IsValid()) { // If we got in here, we are already in some sort of exiting state typically. // We shouldn't have to do any more other than not do any sort of operations on the connection UE_LOGF(LogNet, Warning, "GAI Resolver Lambda: The NetConnection class has become invalid after results for %ls were grabbed.", *Results.QueryHostName); return; } UIpConnection* Connection = SafeConnectionPtr.Get(); Connection->Resolver->ApplyResolutionResults(Results, Connection, ConnectURL); };
154   Объявляет — const bool bIsNumericIPv4 = IsNumericIPv4Address(ConnectURL.Host);
155   Объявляет — const bool bLooksLikeIPv6 = ConnectURL.Host.Contains(TEXT(":"));
156   Объявляет — const TCHAR* AddressType = bIsNumericIPv4 ? TEXT("IPv4") : (bLooksLikeIPv6 ? TEXT("IPv6") : TEXT("Hostname"));
158   Вызывает UE_LOGF(LogNet, Log, "AddressResolution: Begin [Host=%ls] [Port=%d] [Type=%ls]", *ConnectURL.Host, DestinationPort, AddressType)
161   Если (bIsNumericIPv4 && GNumericIPSyncResolve)
166     Вызывает UE_LOGF(LogNet, Log, "AddressResolution: Numeric IPv4 detected, resolving synchronously [Host=%ls]", *ConnectURL.Host)
167     Объявляет — FAddressInfoResult SyncResult = SocketSubsystem->GetAddressInfo( *ConnectURL.Host, *FString::Printf(TEXT("%d"), DestinationPort), EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses, NAME_None, ESocketType::SOCKTYPE_Datagram);
172     Если (!IPConnection->Resolver->ApplyResolutionResults(SyncResult, IPConnection, ConnectURL, TEXT(" [Sync]")))
175       Возвращает false
180     Если (!IPConnection->TryConsumeAddressResolution(TEXT(" [Sync]")))
185       Вызывает IPConnection->Close(ENetCloseResult::AddressResolutionFailed)
186       Возвращает false
189   Иначе
192     Вызывает SocketSubsystem->GetAddressInfoAsync(AsyncResolverHandler, *ConnectURL.Host, *FString::Printf(TEXT("%d"), DestinationPort), EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses, NAME_None, ESocketType::SOCKTYPE_Datagram)
196 Иначе
200   Цикл — for (int32 SockIdx=BoundSockets.Num()-1; SockIdx >= 0; SockIdx--)
202     Если (BoundSockets[SockIdx].Get() != ActiveSocket)
204       Вызывает BoundSockets.RemoveAt(SockIdx)
209 Возвращает true
```

<a id="sym-558600"></a>

## UE::Net::Private::FNetDriverAddressResolution::InitConnect::__anonb3f5eb2e0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 137 · function

```
UE::Net::Private::FNetDriverAddressResolution::InitConnect::__anonb3f5eb2e0102(FAddressInfoResult Results)
```

Лямбда AST · строки 137–152

```
136 Захват лямбды — [SafeConnectionPtr, ConnectURL]
138 Объявляет — FGCScopeGuard Guard;
141 Если (!SafeConnectionPtr.IsValid())
145   Вызывает UE_LOGF(LogNet, Warning, "GAI Resolver Lambda: The NetConnection class has become invalid after results for %ls were grabbed.", *Results.QueryHostName)
146   Завершает вызов без значения
149 Объявляет — UIpConnection* Connection = SafeConnectionPtr.Get();
151 Вызывает Connection->Resolver->ApplyResolutionResults(Results, Connection, ConnectURL)
```

<a id="sym-558601"></a>

## UE::Net::Private::FNetDriverAddressResolution::SetRetrieveTimestamp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 212 · function

```
void UE::Net::Private::FNetDriverAddressResolution::SetRetrieveTimestamp(bool bRetrieveTimestamp)
```

AST · строки 212–218

```
214 Перебор — for (TSharedPtr<FSocket>& CurSocket : BoundSockets)
216   Вызывает CurSocket->SetRetrieveTimestamp(bRetrieveTimestamp)
```

<a id="sym-558602"></a>

## UE::Net::Private::FNetDriverAddressResolution::GetConnectionResolver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 220 · function

```
FNetConnectionAddressResolution * UE::Net::Private::FNetDriverAddressResolution::GetConnectionResolver(UIpConnection * Connection)
```

AST · строки 220–223

```
222 Возвращает Connection != nullptr ? Connection->Resolver.Get() : nullptr
```

<a id="sym-558603"></a>

## UE::Net::Private::FNetConnectionAddressResolution::ApplyResolutionResults

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 230 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::ApplyResolutionResults(const FAddressInfoResult & Results,UIpConnection * Connection,const FURL & ConnectURL,const TCHAR * LogSuffix)
```

AST · строки 230–278

```
234 Если (Results.ReturnCode == SE_NO_ERROR && Results.Results.Num() > 0)
236   Объявляет — TArray<TSharedRef<FInternetAddr>> AddressResults;
237   Перебор — for (const FAddressInfoResultData& Result : Results.Results)
239     Вызывает AddressResults.Add(Result.Address)
242   Ветка препроцессора — #if !UE_BUILD_SHIPPING
245     Объявляет — const FString DebugAddressAddition = CVarNetDebugAddResolverAddress.GetValueOnAnyThread();
246     Если (!DebugAddressAddition.IsEmpty())
248       Объявляет — ISocketSubsystem* SocketSubsystem = Connection->Driver ? Connection->Driver->GetSocketSubsystem() : nullptr;
249       Если (SocketSubsystem)
251         Объявляет — TSharedPtr<FInternetAddr> SpecialResultAddr = SocketSubsystem->GetAddressFromString(DebugAddressAddition);
252         Если (SpecialResultAddr.IsValid())
254           Вызывает SpecialResultAddr->SetPort(ConnectURL.Port)
255           Вызывает AddressResults.Add(SpecialResultAddr.ToSharedRef())
256           Вызывает UE_LOGF(LogNet, Log, "Added additional result address %ls to resolver list", *SpecialResultAddr->ToString(false))
263   Записывает в ResolverResults значение MoveTemp(AddressResults)
264   Записывает в ResolutionState значение EAddressResolutionState::TryNextAddress
266   Возвращает true
268 Иначе
270   Вызывает UE_LOGF(LogNet, Warning, "AddressResolution: Result [Host=%ls] [FAILED] [Error=%d]%ls", *Results.QueryHostName, static_cast<int32>(Results.ReturnCode), LogSuffix)
273   Записывает в ResolutionState значение EAddressResolutionState::Error
274   Вызывает Connection->Close(ENetCloseResult::AddressResolutionFailed)
276   Возвращает false
```

<a id="sym-558604"></a>

## UE::Net::Private::FNetConnectionAddressResolution::InitLocalConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 280 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::InitLocalConnection(ISocketSubsystem * SocketSubsystem,FSocket * InSocket,const FURL & InURL)
```

AST · строки 280–333

```
282 Объявляет — bool bValidInit = true;
285 Если (!IsAddressResolutionEnabled())
288   Записывает в bValidInit значение false
291   Записывает в RemoteAddr значение SocketSubsystem->CreateInternetAddr()
292   Вызывает RemoteAddr->SetIp(*InURL.Host, bValidInit)
295   Объявляет — FName SocketProtocol = InSocket->GetProtocol();
297   Если ((bValidInit && SocketProtocol != RemoteAddr->GetProtocolType()) || !bValidInit)
299     Вызывает SCOPE_CYCLE_COUNTER(STAT_IpConnection_AddressSynthesis)
302     Объявляет — const FAddressInfoResult MapRequest = SocketSubsystem->GetAddressInfo(*InURL.Host, nullptr, EAddressInfoFlags::AllResultsWithMapping | EAddressInfoFlags::OnlyUsableAddresses, SocketProtocol);
306     Если (MapRequest.ReturnCode == SE_NO_ERROR && MapRequest.Results.Num() > 0)
308       Записывает в RemoteAddr значение MapRequest.Results[0].Address->Clone()
309       Записывает в bValidInit значение true
311     Иначе
313       Вызывает UE_LOGF(LogNet, Warning, "IpConnection::InitConnection: Address protocols do not match and cannot be synthesized to a " "similar address, this will likely lead to issues!")
317   Если (RemoteAddr->IsPortValid(InURL.Port))
319     Вызывает RemoteAddr->SetPort(InURL.Port)
322   Если (!bValidInit)
324     Вызывает UE_LOGF(LogNet, Verbose, "IpConnection::InitConnection: Unable to resolve %ls", ToCStr(InURL.Host))
327 Иначе
329   Записывает в ResolutionState значение EAddressResolutionState::WaitingForResolves
332 Возвращает bValidInit
```

<a id="sym-558605"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 335 · function

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifyTimeout()
```

AST · строки 335–346

```
337 Объявляет — EEAddressResolutionHandleResult Result = EEAddressResolutionHandleResult::CallerShouldHandle;
339 Если (CanContinueResolution())
341   Записывает в ResolutionState значение EAddressResolutionState::TryNextAddress
342   Записывает в Result значение EEAddressResolutionHandleResult::HandledInternally
345 Возвращает Result
```

<a id="sym-558606"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyReceiveError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 348 · function

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifyReceiveError()
```

AST · строки 348–363

```
350 Объявляет — EEAddressResolutionHandleResult Result = EEAddressResolutionHandleResult::CallerShouldHandle;
352 Если (CanContinueResolution())
354   Записывает в ResolutionState значение EAddressResolutionState::TryNextAddress
355   Записывает в Result значение EEAddressResolutionHandleResult::HandledInternally
357 Иначе
359   Записывает в ResolutionState значение EAddressResolutionState::Error
362 Возвращает Result
```

<a id="sym-558607"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifySendError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 365 · function

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifySendError()
```

AST · строки 365–380

```
367 Объявляет — EEAddressResolutionHandleResult Result = EEAddressResolutionHandleResult::CallerShouldHandle;
369 Если (CanContinueResolution())
371   Записывает в ResolutionState значение EAddressResolutionState::TryNextAddress
372   Записывает в Result значение EEAddressResolutionHandleResult::HandledInternally
374 Иначе
376   Записывает в ResolutionState значение EAddressResolutionState::Error
379 Возвращает Result
```

<a id="sym-558608"></a>

## UE::Net::Private::FNetConnectionAddressResolution::CheckAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 382 · function

```
ECheckAddressResolutionResult UE::Net::Private::FNetConnectionAddressResolution::CheckAddressResolution()
```

AST · строки 382–447

```
384 Объявляет — ECheckAddressResolutionResult Result = ECheckAddressResolutionResult::None;
386 Если (ResolutionState == EAddressResolutionState::TryNextAddress)
388   Если (CurrentAddressIndex >= ResolverResults.Num())
390     Вызывает UE_LOGF(LogNet, Warning, "Exhausted the number of resolver results, closing the connection now.")
391     Записывает в ResolutionState значение EAddressResolutionState::Error
392     Возвращает ECheckAddressResolutionResult::None
395   Записывает в RemoteAddr значение ResolverResults[CurrentAddressIndex]
397   Вызывает ResolutionSocket.Reset()
399   Перебор — for (const TSharedPtr<FSocket>& BindSocket : BindSockets)
401     Если (BindSocket->GetProtocol() == RemoteAddr->GetProtocolType())
403       Записывает в ResolutionSocket значение BindSocket
404       Выходит из ближайшего цикла или switch — break;
408   Если (ResolutionSocket.IsValid())
410     Записывает в ResolutionState значение EAddressResolutionState::Connecting
412     Если (CurrentAddressIndex == 0)
414       Записывает в Result значение ECheckAddressResolutionResult::TryFirstAddress
416     Иначе
418       Записывает в Result значение ECheckAddressResolutionResult::TryNextAddress
421     Операция — ++CurrentAddressIndex
423   Иначе
425     Вызывает UE_LOGF(LogNet, Error, "Unable to find a binding socket for the resolve address result %ls", ToCStr(RemoteAddr->ToString(true)))
427     Записывает в ResolutionState значение EAddressResolutionState::Error
428     Записывает в Result значение ECheckAddressResolutionResult::FindSocketError
431 Иначе
431   Если (ResolutionState == EAddressResolutionState::Connected)
433     Записывает в ResolutionState значение EAddressResolutionState::Done
434     Записывает в Result значение ECheckAddressResolutionResult::Connected
436     Вызывает CleanupResolutionSockets(ECleanupResolutionSocketsFlags::CleanInactive)
438   Иначе
438     Если (ResolutionState == EAddressResolutionState::Error)
440       Вызывает UE_LOGF(LogNet, Warning, "Encountered an error, cleaning up this connection now")
442       Записывает в ResolutionState значение EAddressResolutionState::Done
443       Записывает в Result значение ECheckAddressResolutionResult::Error
446 Возвращает Result
```

<a id="sym-558609"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyAddressResolutionConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 449 · function

```
void UE::Net::Private::FNetConnectionAddressResolution::NotifyAddressResolutionConnected()
```

AST · строки 449–455

```
451 Если (ResolutionState == EAddressResolutionState::Connecting)
453   Записывает в ResolutionState значение EAddressResolutionState::Connected
```

<a id="sym-558610"></a>

## UE::Net::Private::FNetConnectionAddressResolution::CleanupResolutionSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.cpp, строка 457 · function

```
void UE::Net::Private::FNetConnectionAddressResolution::CleanupResolutionSockets(ECleanupResolutionSocketsFlags CleanupFlags)
```

AST · строки 457–470

```
460 Если (IsAddressResolutionEnabled())
462   Если (EnumHasAnyFlags(CleanupFlags, ECleanupResolutionSocketsFlags::CleanAll))
464     Вызывает ResolutionSocket.Reset()
467   Вызывает BindSockets.Reset()
468   Вызывает ResolverResults.Empty()
```

<a id="sym-558611"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 43 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(EInitBindSocketsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-558612"></a>

## UE::Net::Private::FNetDriverAddressResolution::InitBindSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 63 · prototype

```
bool UE::Net::Private::FNetDriverAddressResolution::InitBindSockets(FCreateAndBindSocketFunc CreateAndBindSocketFunc,EInitBindSocketsFlags Flags,ISocketSubsystem * SocketSubsystem,FString & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558598)

Комментарий исходника

```
Creates and binds sockets for each local bind address

@param CreateAndBindSocketFunc	The NetDriver callback for creating the actual socket
@param Flags						Flags specifying the type of initialization this is (typically Client vs Server)
@param SocketSubsystem			The NetDriver socket subsystem
@param Error						If there was an error, specifies the error message
@return							Whether or not the call was successful
```

<a id="sym-558613"></a>

## UE::Net::Private::FNetDriverAddressResolution::InitConnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 75 · prototype

```
bool UE::Net::Private::FNetDriverAddressResolution::InitConnect(UNetConnection * ServerConnection,ISocketSubsystem * SocketSubsystem,const FSocket * ActiveSocket,const FURL & ConnectURL)
```

[Разбор связанной реализации](symbols-0559.md#sym-558599)

Комментарий исходника

```
Kicks off NetDriver level address resolution for clients connecting to servers (with resolution passing on to FNetConnectionAddressResolution).

@param ServerConnection		The connection to the server
@param SocketSubsystem		The NetDriver socket subsystem
@param ActiveSocket			Read-only pointer to the active NetDriver socket - in case it is not controlled by address resolution
@param ConnectURL			The URL used to connect to the server
@return						False if synchronous resolution failed immediately (connection is already closed); true otherwise
```

<a id="sym-558614"></a>

## UE::Net::Private::FNetDriverAddressResolution::ClearSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 79 · function

```
void UE::Net::Private::FNetDriverAddressResolution::ClearSockets()
```

Передаёт управление BoundSockets.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает BoundSockets.Reset()
```

<a id="sym-558615"></a>

## UE::Net::Private::FNetDriverAddressResolution::GetFirstSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 89 · function

```
TSharedPtr<FSocket> UE::Net::Private::FNetDriverAddressResolution::GetFirstSocket() const
```

AST · строки 89–92

```
91 Возвращает BoundSockets.Num() > 0 ? BoundSockets[0] : TSharedPtr<FSocket>()
```

<a id="sym-558616"></a>

## UE::Net::Private::FNetDriverAddressResolution::SetRetrieveTimestamp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 99 · prototype

```
void UE::Net::Private::FNetDriverAddressResolution::SetRetrieveTimestamp(bool bRetrieveTimestamp)
```

[Разбор связанной реализации](symbols-0559.md#sym-558601)

Комментарий исходника

```
Sets the internal socket flag for whether or not timestamps from received packets should be retrieved.

@param bRetrieveTimestamp	Whether or not timestamps should be retrieved with received packets
```

<a id="sym-558617"></a>

## UE::Net::Private::FNetDriverAddressResolution::GetConnectionResolver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 107 · prototype

```
FNetConnectionAddressResolution * UE::Net::Private::FNetDriverAddressResolution::GetConnectionResolver(UIpConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558602)

Комментарий исходника

```
Gets the NetConnection specific address resolver, for a connection

@param Connection			The connection whose Resolver we want access to
@return						Returns a pointer to the connection's Resolver
```

<a id="sym-558618"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 162 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(ECleanupResolutionSocketsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-558619"></a>

## UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 181 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionEnabled() const
```

Результат определяет оператор != для левого операнда ResolutionState и правого операнда EAddressResolutionState::Disabled.

AST · строки 181–184

```
183 Возвращает ResolutionState != EAddressResolutionState::Disabled
```

<a id="sym-558620"></a>

## UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 191 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionComplete() const
```

Результат определяет оператор == для левого операнда ResolutionState и правого операнда EAddressResolutionState::Done.

AST · строки 191–194

```
193 Возвращает ResolutionState == EAddressResolutionState::Done
```

<a id="sym-558621"></a>

## UE::Net::Private::FNetConnectionAddressResolution::HasAddressResolutionFailed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 201 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::HasAddressResolutionFailed() const
```

Результат определяет оператор == для левого операнда ResolutionState и правого операнда EAddressResolutionState::Error.

AST · строки 201–204

```
203 Возвращает ResolutionState == EAddressResolutionState::Error
```

<a id="sym-558622"></a>

## UE::Net::Private::FNetConnectionAddressResolution::HasPendingAddressResults

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 213 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::HasPendingAddressResults() const
```

Результат определяет оператор == для левого операнда ResolutionState и правого операнда EAddressResolutionState::TryNextAddress.

AST · строки 213–216

```
215 Возвращает ResolutionState == EAddressResolutionState::TryNextAddress
```

<a id="sym-558623"></a>

## UE::Net::Private::FNetConnectionAddressResolution::CleanupResolutionSockets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 223 · prototype

```
void UE::Net::Private::FNetConnectionAddressResolution::CleanupResolutionSockets(ECleanupResolutionSocketsFlags CleanupFlags=ECleanupResolutionSocketsFlags::CleanAll)
```

[Разбор связанной реализации](symbols-0559.md#sym-558610)

Комментарий исходника

```
Cleans up the socket information in use with resolution. This can get called numerous times.

@param CleanupFlags		Flags specifying what should be cleaned up
```

<a id="sym-558624"></a>

## UE::Net::Private::FNetConnectionAddressResolution::InitLocalConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 234 · prototype

```
bool UE::Net::Private::FNetConnectionAddressResolution::InitLocalConnection(ISocketSubsystem * SocketSubsystem,FSocket * InSocket,const FURL & InURL)
```

[Разбор связанной реализации](symbols-0559.md#sym-558604)

Комментарий исходника

```
Initializes Address resolution for clients connecting to a server.

@param SocketSubsystem	The NetConnection socket subsystem
@param InSocket			When address resolution is disabled, the socket being used for connecting.
@param InURL				The URL the client is connecting to
@return					Whether or not address resolution kicked off successfully
```

<a id="sym-558625"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 241 · prototype

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifyTimeout()
```

[Разбор связанной реализации](symbols-0559.md#sym-558605)

Комментарий исходника

```
Gives address resolution a chance to override a NetConnection timeout.

@return		Whether or not the timeout was handled internally by address resolution, or whether it should be handled by the NetConnection
```

<a id="sym-558626"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyReceiveError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 248 · prototype

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifyReceiveError()
```

[Разбор связанной реализации](symbols-0559.md#sym-558606)

Комментарий исходника

```
Gives address resolution a chance to override NetConnection handling of packet/socket receive errors.

@return		Whether or not the error was handled internally by address resolution, or whether it should be handled by the NetConnection
```

<a id="sym-558627"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifySendError

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 255 · prototype

```
EEAddressResolutionHandleResult UE::Net::Private::FNetConnectionAddressResolution::NotifySendError()
```

[Разбор связанной реализации](symbols-0559.md#sym-558607)

Комментарий исходника

```
Gives address resolution a chance to override NetConnection handling of socket send errors.

@return		Whether or not the error was handled internally by address resolution, or whether it should be handled by the NetConnection
```

<a id="sym-558628"></a>

## UE::Net::Private::FNetConnectionAddressResolution::CheckAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 262 · prototype

```
ECheckAddressResolutionResult UE::Net::Private::FNetConnectionAddressResolution::CheckAddressResolution()
```

[Разбор связанной реализации](symbols-0559.md#sym-558608)

Комментарий исходника

```
Checks the state of address resolution, and kicks off next stage if applicable - returning the result/action taken or current status update.

@return		Returns the result/action or the current status update.
```

<a id="sym-558629"></a>

## UE::Net::Private::FNetConnectionAddressResolution::NotifyAddressResolutionConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 267 · prototype

```
void UE::Net::Private::FNetConnectionAddressResolution::NotifyAddressResolutionConnected()
```

[Разбор связанной реализации](symbols-0559.md#sym-558609)

Комментарий исходника

```
Notification from the NetConnection that address resolution has connected (that a packet was sucessfully received)
```

<a id="sym-558630"></a>

## UE::Net::Private::FNetConnectionAddressResolution::CanContinueResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 274 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::CanContinueResolution() const
```

AST · строки 274–277

```
275 Возвращает CurrentAddressIndex < ResolverResults.Num() && IsAddressResolutionEnabled() && ResolutionState != EAddressResolutionState::Error && ResolutionState != EAddressResolutionState::Done
```

<a id="sym-558631"></a>

## UE::Net::Private::FNetConnectionAddressResolution::ApplyResolutionResults

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 289 · prototype

```
bool UE::Net::Private::FNetConnectionAddressResolution::ApplyResolutionResults(const FAddressInfoResult & Results,UIpConnection * Connection,const FURL & ConnectURL,const TCHAR * LogSuffix=TEXT (""))
```

[Разбор связанной реализации](symbols-0559.md#sym-558603)

Комментарий исходника

```
Applies resolved addresses to the connection's resolver. On failure, closes the connection.
In non-shipping builds, also injects any debug address from net.DebugAppendResolverAddress.

@param Results		The address info result from GetAddressInfo/GetAddressInfoAsync
@param Connection	The owning connection (used for logging, error handling, and socket subsystem access)
@param ConnectURL	The original connection URL
@param LogSuffix		Optional suffix for log lines (e.g., " [Sync]")
@return				True if results were applied successfully, false on error
```

<a id="sym-558632"></a>

## UE::Net::Private::FNetConnectionAddressResolution::DisableAddressResolution

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 294 · function

```
void UE::Net::Private::FNetConnectionAddressResolution::DisableAddressResolution()
```

Выполняет присваивание ResolutionState из EAddressResolutionState::Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–297

```
296 Записывает в ResolutionState значение EAddressResolutionState::Disabled
```

<a id="sym-558633"></a>

## UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionConnecting

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 304 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::IsAddressResolutionConnecting() const
```

Результат определяет оператор == для левого операнда ResolutionState и правого операнда EAddressResolutionState::Connecting.

AST · строки 304–307

```
306 Возвращает ResolutionState == EAddressResolutionState::Connecting
```

<a id="sym-558634"></a>

## UE::Net::Private::FNetConnectionAddressResolution::ShouldBlockSend

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 314 · function

```
bool UE::Net::Private::FNetConnectionAddressResolution::ShouldBlockSend() const
```

AST · строки 314–318

```
316 Возвращает IsAddressResolutionEnabled() && (ResolutionState == EAddressResolutionState::WaitingForResolves || ResolutionState == EAddressResolutionState::TryNextAddress)
```

<a id="sym-558635"></a>

## UE::Net::Private::FNetConnectionAddressResolution::GetResolutionSocket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 325 · function

```
TSharedPtr<FSocket> UE::Net::Private::FNetConnectionAddressResolution::GetResolutionSocket() const
```

AST · строки 325–328

```
327 Возвращает ResolutionSocket
```

<a id="sym-558636"></a>

## UE::Net::Private::FNetConnectionAddressResolution::GetRemoteAddr

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/NetAddressResolution.h, строка 335 · function

```
TSharedPtr<FInternetAddr> UE::Net::Private::FNetConnectionAddressResolution::GetRemoteAddr() const
```

AST · строки 335–338

```
337 Возвращает RemoteAddr
```

<a id="sym-558637"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogBeacon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-558638"></a>

## AOnlineBeacon::AOnlineBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 13 · function

```
AOnlineBeacon::AOnlineBeacon(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
13 Инициализирует — : Super(ObjectInitializer), NetDriver(nullptr), BeaconState(EBeaconState::DenyRequests)
18 Записывает в NetDriverName значение FName(TEXT("BeaconDriver"))
19 Записывает в NetDriverDefinitionName значение NAME_BeaconNetDriver
20 Записывает в bRelevantForNetworkReplays значение false
```

<a id="sym-558639"></a>

## AOnlineBeacon::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 23 · function

```
bool AOnlineBeacon::InitBase()
```

AST · строки 23–34

```
25 Записывает в NetDriver значение GEngine->CreateNetDriver(GetWorld(), NetDriverDefinitionName)
26 Если (NetDriver != nullptr)
28   Записывает в HandleNetworkFailureDelegateHandle значение GEngine->OnNetworkFailure().AddUObject(this, &AOnlineBeacon::HandleNetworkFailure)
29   Вызывает SetNetDriverName(NetDriver->NetDriverName)
30   Возвращает true
33 Возвращает false
```

<a id="sym-558640"></a>

## AOnlineBeacon::EndPlay

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 36 · function

```
void AOnlineBeacon::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 36–40

```
38 Вызывает CleanupNetDriver()
39 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-558641"></a>

## AOnlineBeacon::HasNetOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 42 · function

```
bool AOnlineBeacon::HasNetOwner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–46

```
45 Возвращает true
```

<a id="sym-558642"></a>

## AOnlineBeacon::DestroyBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 48 · function

```
void AOnlineBeacon::DestroyBeacon()
```

AST · строки 48–55

```
50 Вызывает UE_LOGF(LogBeacon, Verbose, "Destroying beacon %ls, netdriver %ls", *GetName(), NetDriver ? *NetDriver->GetDescription() : TEXT("NULL"))
51 Вызывает GEngine->OnNetworkFailure().Remove(HandleNetworkFailureDelegateHandle)
53 Вызывает CleanupNetDriver()
54 Вызывает Destroy()
```

<a id="sym-558643"></a>

## AOnlineBeacon::CleanupNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 57 · function

```
void AOnlineBeacon::CleanupNetDriver()
```

AST · строки 57–77

```
59 Если (NetDriver)
61   Если (NetDriver->GetWorld())
63     Вызывает UE_LOGF(LogBeacon, Log, "OnlineBeacon %ls requesting net driver destruction: %ls", *GetName(), *NetDriver->GetDescription())
64     Вызывает NetDriver->RequestNetDriverDestruction()
66   Иначе
68     Вызывает UE_LOGF(LogBeacon, Log, "OnlineBeacon %ls immediately destroying netdriver: %ls",*GetName(), *NetDriver->GetDescription())
69     Вызывает GEngine->DestroyNamedNetDriver(GetWorld(), NetDriverName)
74   Записывает в NetDriver->Notify значение nullptr
75   Записывает в NetDriver значение nullptr
```

<a id="sym-558644"></a>

## AOnlineBeacon::HandleNetworkFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 79 · function

```
void AOnlineBeacon::HandleNetworkFailure(UWorld * World,UNetDriver * InNetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 79–86

```
81 Если (InNetDriver && InNetDriver->NetDriverName == NetDriverName)
83   Вызывает UE_LOGF(LogBeacon, Verbose, "NetworkFailure %ls: %ls", *GetName(), ENetworkFailure::ToString(FailureType))
84   Вызывает OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_network_failure"))
```

<a id="sym-558645"></a>

## AOnlineBeacon::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 88 · function

```
void AOnlineBeacon::OnFailure()
```

AST · строки 88–92

```
90 Вызывает GEngine->OnNetworkFailure().Remove(HandleNetworkFailureDelegateHandle)
91 Вызывает CleanupNetDriver()
```

<a id="sym-558646"></a>

## AOnlineBeacon::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 94 · function

```
void AOnlineBeacon::OnFailure(EBeaconFailureReason Reason,FStringView ErrorMessage)
```

AST с фрагментами · строки 94–100

```
96 Вызывает UE_LOGF(LogBeacon, Verbose, "Online Beacon Failure: %ls. %ls", LexToString(Reason), ErrorMessage.IsEmpty() ? TEXT("") : ErrorMessage.GetData())
97 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnFailure();
99 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-558647"></a>

## AOnlineBeacon::OnActorChannelOpen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 102 · function

```
void AOnlineBeacon::OnActorChannelOpen(FInBunch & Bunch,UNetConnection * Connection)
```

AST · строки 102–114

```
104 Записывает в Connection->OwningActor значение this
105 Вызывает Super::OnActorChannelOpen(Bunch, Connection)
109 Если (UReplicationSystem* ReplicationSystem = Connection->Driver->GetReplicationSystem())
111   Вызывает ReplicationSystem->SetReplicationEnabledForConnection(Connection->GetConnectionHandle().GetParentConnectionId(), true)
```

<a id="sym-558648"></a>

## AOnlineBeacon::IsRelevancyOwnerFor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 116 · function

```
bool AOnlineBeacon::IsRelevancyOwnerFor(const AActor * ReplicatedActor,const AActor * ActorOwner,const AActor * ConnectionActor) const
```

AST · строки 116–120

```
118 Объявляет — bool bRelevantOwner = (ConnectionActor == ReplicatedActor);
119 Возвращает bRelevantOwner
```

<a id="sym-558649"></a>

## AOnlineBeacon::IsNetRelevantFor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 122 · function

```
bool AOnlineBeacon::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 122–128

```
125 Объявляет — bool bIsOwner = GetNetConnection() == ViewTarget->GetNetConnection();
126 Объявляет — bool bSameBeaconType = GetClass() == RealViewer->GetClass();
127 Возвращает bOnlyRelevantToOwner ? bIsOwner : bSameBeaconType
```

<a id="sym-558650"></a>

## AOnlineBeacon::NotifyAcceptingConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 130 · function

```
EAcceptConnection::Type AOnlineBeacon::NotifyAcceptingConnection()
```

AST · строки 130–151

```
132 Вызывает check(NetDriver)
133 Если (NetDriver->ServerConnection)
136   Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection: Client refused")
137   Возвращает EAcceptConnection::Reject
139 Иначе
139   Если (BeaconState == EBeaconState::DenyRequests)
142     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection: Server %ls refused", *GetName())
143     Возвращает EAcceptConnection::Reject
145   Иначе
148     Вызывает UE_CLOGF(!NetDriver->DDoS.CheckLogRestrictions(), LogNet, Log, "NotifyAcceptingConnection: Server %ls accept", *GetName())
149     Возвращает EAcceptConnection::Accept
```

<a id="sym-558651"></a>

## AOnlineBeacon::NotifyAcceptedConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 153 · function

```
void AOnlineBeacon::NotifyAcceptedConnection(UNetConnection * Connection)
```

AST · строки 153–158

```
155 Вызывает check(NetDriver != nullptr)
156 Вызывает check(NetDriver->ServerConnection == nullptr)
157 Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptedConnection: Name: %ls, TimeStamp: %ls, %ls", *GetName(), FPlatformTime::StrTimestamp(), *Connection->Describe())
```

<a id="sym-558652"></a>

## AOnlineBeacon::NotifyAcceptingChannel

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 160 · function

```
bool AOnlineBeacon::NotifyAcceptingChannel(UChannel * Channel)
```

AST · строки 160–200

```
162 Вызывает check(Channel)
163 Вызывает check(Channel->Connection)
164 Вызывает check(Channel->Connection->Driver)
165 Объявляет — UNetDriver* Driver = Channel->Connection->Driver;
166 Вызывает check(NetDriver == Driver)
168 Если (Driver->ServerConnection)
171   Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingChannel %i/%ls client %ls", Channel->ChIndex, *Channel->ChName.ToString(), *GetName())
172   Если (Driver->ChannelDefinitionMap[Channel->ChName].bServerOpen)
174     Вызывает UE_LOGF(LogNet, Log, "Client accepting %ls channel", *Channel->ChName.ToString())
175     Возвращает true
177   Иначе
180     Вызывает UE_LOGF(LogNet, Log, "Client refusing unwanted channel of type %ls", *Channel->ChName.ToString())
181     Возвращает false
184 Иначе
187   Если (Driver->ChannelDefinitionMap[Channel->ChName].bClientOpen)
190     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingChannel Control %i server %ls: Accepted", Channel->ChIndex, *GetFullName())
191     Возвращает true
193   Иначе
196     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingChannel %ls %i server %ls: Refused", *Channel->ChName.ToString(), Channel->ChIndex, *GetFullName())
197     Возвращает false
```

<a id="sym-558653"></a>

## AOnlineBeacon::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeacon.cpp, строка 202 · function

```
void AOnlineBeacon::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

AST · строки 202–204

```
203 Пустое тело функции.
```

<a id="sym-558654"></a>

## AOnlineBeaconClient::AOnlineBeaconClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 20 · function

```
AOnlineBeaconClient::AOnlineBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–32

```
20 Инициализирует — : Super(ObjectInitializer), BeaconOwner(nullptr), BeaconConnection(nullptr), ConnectionState(EBeaconConnectionState::Invalid)
26 Записывает в NetDriverName значение FName(TEXT("BeaconDriverClient"))
27 Записывает в bOnlyRelevantToOwner значение true
29 Записывает в PrimaryActorTick.bCanEverTick значение true
30 Записывает в PrimaryActorTick.bAllowTickOnDedicatedServer значение false
31 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
```

<a id="sym-558655"></a>

## AOnlineBeaconClient::GetBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 34 · function

```
FString AOnlineBeaconClient::GetBeaconType() const
```

AST · строки 34–37

```
36 Возвращает GetClass()->GetName()
```

<a id="sym-558656"></a>

## AOnlineBeaconClient::GetBeaconOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 39 · function

```
AOnlineBeaconHostObject * AOnlineBeaconClient::GetBeaconOwner() const
```

AST · строки 39–42

```
41 Возвращает BeaconOwner
```

<a id="sym-558657"></a>

## AOnlineBeaconClient::SetBeaconOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 44 · function

```
void AOnlineBeaconClient::SetBeaconOwner(AOnlineBeaconHostObject * InBeaconOwner)
```

Выполняет присваивание BeaconOwner из InBeaconOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в BeaconOwner значение InBeaconOwner
```

<a id="sym-558658"></a>

## AOnlineBeaconClient::GetNetOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 49 · function

```
const AActor * AOnlineBeaconClient::GetNetOwner() const
```

AST · строки 49–52

```
51 Возвращает BeaconOwner
```

<a id="sym-558659"></a>

## AOnlineBeaconClient::GetNetConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 54 · function

```
class:UNetConnection * AOnlineBeaconClient::GetNetConnection() const
```

AST · строки 54–57

```
56 Возвращает BeaconConnection
```

<a id="sym-558660"></a>

## AOnlineBeaconClient::DestroyNetworkActorHandled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 59 · function

```
bool AOnlineBeaconClient::DestroyNetworkActorHandled()
```

AST · строки 59–74

```
62 Объявляет — const UNetDriver* LocalNetDriver = BeaconConnection ? BeaconConnection->Driver : nullptr;
64 Если (BeaconConnection && BeaconConnection->GetConnectionState() != USOCK_Closed && LocalNetDriver && !LocalNetDriver->GetPendingDestruction())
68   Записывает в BeaconConnection->bPendingDestroy значение true
69   Возвращает true
73 Возвращает false
```

<a id="sym-558661"></a>

## AOnlineBeaconClient::GetUniqueId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 76 · function

```
const FUniqueNetIdRepl & AOnlineBeaconClient::GetUniqueId() const
```

Границы Ctags · строки 76–85

```
78 Если (BeaconConnection)
80   Возвращает BeaconConnection->PlayerId
83 Объявляет — static FUniqueNetIdRepl EmptyId;
84 Возвращает EmptyId
```

<a id="sym-558662"></a>

## AOnlineBeaconClient::GetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 87 · function

```
EBeaconConnectionState AOnlineBeaconClient::GetConnectionState() const
```

AST · строки 87–90

```
89 Возвращает ConnectionState
```

<a id="sym-558663"></a>

## AOnlineBeaconClient::SetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 92 · function

```
void AOnlineBeaconClient::SetConnectionState(EBeaconConnectionState NewConnectionState)
```

Выполняет присваивание ConnectionState из NewConnectionState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в ConnectionState значение NewConnectionState
```

<a id="sym-558664"></a>

## AOnlineBeaconClient::GetLoginOptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 97 · function

```
FString AOnlineBeaconClient::GetLoginOptions(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 97–107

```
99 Объявляет — const FString& AuthTicket = GetAuthTicketInternal(*PlayerId);
101 Объявляет — FURL URL(nullptr, TEXT(""), TRAVEL_Absolute);
102 Если (!AuthTicket.IsEmpty())
104   Вызывает URL.AddOption(*FString::Printf(TEXT("AuthTicket=%s"), *AuthTicket))
106 Возвращает URL.ToString()
```

<a id="sym-558665"></a>

## __anonb187f7190111::GetDedicatedServerAccountId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 111 · function

```
FUniqueNetIdRepl __anonb187f7190111::GetDedicatedServerAccountId(UWorld * World)
```

AST · строки 111–120

```
113 Объявляет — FUniqueNetIdRepl AccountId;
114 Объявляет — IOnlineIdentityPtr IdentityPtr = Online::GetIdentityInterface(World);
115 Если (IdentityPtr.IsValid())
117   Записывает в AccountId значение IdentityPtr->GetUniquePlayerId(DEDICATED_SERVER_USER_INDEX)
119 Возвращает AccountId
```

<a id="sym-558666"></a>

## __anonb187f7190111::GetFirstPlayerAccountId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 122 · function

```
FUniqueNetIdRepl __anonb187f7190111::GetFirstPlayerAccountId(UWorld * World)
```

AST · строки 122–143

```
124 Объявляет — FUniqueNetIdRepl AccountId;
126 Если (ULocalPlayer* LocalPlayer = GEngine->GetFirstGamePlayer(World))
128   Записывает в AccountId значение LocalPlayer->GetPreferredUniqueNetId()
130 Иначе
133   Если (IOnlineIdentityPtr IdentityPtr = Online::GetIdentityInterface(World))
135     Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > UserAccounts = IdentityPtr->GetAllUserAccounts();
136     Если (!UserAccounts.IsEmpty())
138       Записывает в AccountId значение UserAccounts[0]->GetUserId()
142 Возвращает AccountId
```

<a id="sym-558667"></a>

## AOnlineBeaconClient::InitClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 146 · function

```
bool AOnlineBeaconClient::InitClient(const FOnlineBeaconClientInitParams & Params)
```

AST · строки 146–243

```
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineBeaconClient_InitClient)
150 Объявляет — bool bSuccess = false;
152 Если (Params.URL.Valid)
154   Если (InitBase() && NetDriver)
156     Вызывает NetDriver->SetWorld(GetWorld())
157     Вызывает NetDriver->SetReplicateTransactionally(Params.bReplicateTransactionally)
159     Объявляет — FString Error;
160     Если (NetDriver->InitConnect(this, Params.URL, Error))
162       Вызывает check(NetDriver->ServerConnection)
163       Объявляет — UWorld* World = GetWorld();
164       Если (World)
166         Записывает в BeaconConnection значение NetDriver->ServerConnection
168         Если (IsRunningDedicatedServer())
170           Записывает в BeaconConnection->PlayerId значение GetDedicatedServerAccountId(World)
172         Иначе
175           Записывает в BeaconConnection->PlayerId значение GetFirstPlayerAccountId(World)
178         Ветка препроцессора — #if NETCONNECTION_HAS_SETENCRYPTIONKEY
179           Если (!EncryptionData.Identifier.IsEmpty())
181             Вызывает BeaconConnection->SetEncryptionData(EncryptionData)
185         Вызывает SetConnectionState(EBeaconConnectionState::Pending)
188         Объявляет — bool bSentHandshake = false;
190         Если (BeaconConnection->Handler.IsValid())
192           Вызывает BeaconConnection->Handler->BeginHandshaking( FPacketHandlerHandshakeComplete::CreateUObject(this, &AOnlineBeaconClient::SendInitialJoin))
195           Записывает в bSentHandshake значение true
198         Если (NetDriver)
200           Записывает в NetDriver->Notify значение this
201           Записывает в NetDriver->InitialConnectTimeout значение BeaconConnectionInitialTimeout
202           Записывает в NetDriver->ConnectionTimeout значение BeaconConnectionTimeout
204           Если (!bSentHandshake)
206             Вызывает SendInitialJoin()
209           Записывает в bSuccess значение true
211         Иначе
214           Вызывает UE_LOGF(LogBeacon, Warning, "AOnlineBeaconClient::InitClient BeginHandshaking failed")
217           Если (GetConnectionState() == EBeaconConnectionState::Pending)
219             Вызывает SetConnectionState(EBeaconConnectionState::Invalid)
220             Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_client_init_handshake_failure"))
224       Иначе
227         Вызывает UE_LOGF(LogBeacon, Log, "AOnlineBeaconClient::InitClient failed - no world")
228         Вызывает SetConnectionState(EBeaconConnectionState::Invalid)
229         Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_client_init_no_world"))
232     Иначе
235       Вызывает UE_LOGF(LogBeacon, Log, "AOnlineBeaconClient::InitClient failed")
236       Вызывает SetConnectionState(EBeaconConnectionState::Invalid)
237       Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_client_init_failure"))
242 Возвращает bSuccess
```

<a id="sym-558668"></a>

## AOnlineBeaconClient::InitClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 245 · function

```
bool AOnlineBeaconClient::InitClient(FURL & URL)
```

AST · строки 245–250

```
247 Объявляет — FOnlineBeaconClientInitParams Params;
248 Записывает в Params.URL значение URL
249 Возвращает InitClient(Params)
```

<a id="sym-558669"></a>

## AOnlineBeaconClient::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 252 · function

```
void AOnlineBeaconClient::Tick(float DeltaTime)
```

AST · строки 252–265

```
254 Если (NetDriver != nullptr && NetDriver->ServerConnection != nullptr)
258   Если (((ConnectionState == EBeaconConnectionState::Pending) || (ConnectionState == EBeaconConnectionState::Open)) && (NetDriver->ServerConnection->GetConnectionState() == USOCK_Closed))
261     Вызывает UE_LOGF(LogBeacon, Verbose, "Client beacon (%ls) socket has closed, triggering failure.", *GetName())
262     Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_connection_closed_remotely"))
```

<a id="sym-558670"></a>

## AOnlineBeaconClient::SetEncryptionData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 267 · function

```
void AOnlineBeaconClient::SetEncryptionData(const FEncryptionData & InEncryptionData)
```

AST · строки 267–273

```
269 Если (CVarNetAllowEncryption.GetValueOnGameThread() != 0)
271   Записывает в EncryptionData значение InEncryptionData
```

<a id="sym-558671"></a>

## AOnlineBeaconClient::SendInitialJoin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 275 · function

```
void AOnlineBeaconClient::SendInitialJoin()
```

AST · строки 275–323

```
277 Объявляет — UNetConnection* ServerConn = NetDriver != nullptr ? NetDriver->ServerConnection : nullptr;
279 Если (ensure(ServerConn != nullptr))
281   Объявляет — uint8 IsLittleEndian = uint8(PLATFORM_LITTLE_ENDIAN);
282   Вызывает check(IsLittleEndian == !!IsLittleEndian)
284   Объявляет — const int32 AllowEncryption = CVarNetAllowEncryption.GetValueOnGameThread();
285   Объявляет — uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
287   Если (AllowEncryption == 0)
289     Вызывает EncryptionData.Identifier.Empty()
292   Объявляет — bool bEncryptionRequirementsFailure = false;
294   Если (EncryptionData.Identifier.IsEmpty())
296     Объявляет — EEncryptionFailureAction FailureResult = EEncryptionFailureAction::Default;
298     Если (FNetDelegates::OnReceivedNetworkEncryptionFailure.IsBound())
300       Записывает в FailureResult значение FNetDelegates::OnReceivedNetworkEncryptionFailure.Execute(ServerConn)
303     Объявляет — const bool bGameplayDisableEncryptionCheck = FailureResult == EEncryptionFailureAction::AllowConnection;
305     Записывает в bEncryptionRequirementsFailure значение NetDriver->IsEncryptionRequired() && !bGameplayDisableEncryptionCheck
308   Если (!bEncryptionRequirementsFailure)
310     Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = NetDriver->GetNetworkRuntimeFeatures();
311     Вызывает FNetControlMessage<NMT_Hello>::Send(NetDriver->ServerConnection, IsLittleEndian, LocalNetworkVersion, EncryptionData.Identifier, LocalNetworkFeatures)
313     Вызывает ServerConn->FlushNet()
315   Иначе
315     Если (GetConnectionState() == EBeaconConnectionState::Pending)
317       Вызывает UE_LOGF(LogNet, Error, "AOnlineBeaconClient::SendInitialJoin: EncryptionToken is empty when 'net.AllowEncryption' requires it.")
319       Вызывает SetConnectionState(EBeaconConnectionState::Invalid)
320       Вызывает Super::OnFailure(EBeaconFailureReason::EncryptionFailure, TEXTVIEW("beacon_client_empty_encryption_token"))
```

<a id="sym-558672"></a>

## AOnlineBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 325 · function

```
void AOnlineBeaconClient::OnFailure()
```

AST с фрагментами · строки 325–333

```
327 Вызывает UE_LOGF(LogBeacon, Verbose, "Client beacon (%ls) connection failure, handling connection timeout.", *GetName())
328 Вызывает SetConnectionState(EBeaconConnectionState::Invalid)
329 Вызывает HostConnectionFailure.ExecuteIfBound()
330 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Super::OnFailure();
332 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-558673"></a>

## AOnlineBeaconClient::ClientOnConnected_Implementation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 338 · function

```
void AOnlineBeaconClient::ClientOnConnected_Implementation()
```

AST · строки 338–354

```
340 Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Received first RPC from server", *GetName())
342 Вызывает SetConnectionState(EBeaconConnectionState::Open)
343 Вызывает BeaconConnection->SetConnectionState(USOCK_Open)
345 Вызывает SetRole(ROLE_Authority)
346 Вызывает SetReplicates(true)
347 Вызывает SetAutonomousProxy(true)
350 Вызывает GetWorldTimerManager().ClearTimer(TimerHandle_OnFailure)
353 Вызывает OnConnected()
```

<a id="sym-558674"></a>

## AOnlineBeaconClient::UseShortConnectTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 358 · function

```
bool AOnlineBeaconClient::UseShortConnectTimeout() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EBeaconConnectionState::Open.

AST · строки 358–361

```
360 Возвращает ConnectionState == EBeaconConnectionState::Open
```

<a id="sym-558675"></a>

## AOnlineBeaconClient::DestroyBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 363 · function

```
void AOnlineBeaconClient::DestroyBeacon()
```

AST · строки 363–376

```
365 Вызывает SetConnectionState(EBeaconConnectionState::Closed)
366 Вызывает SetActorTickEnabled(false)
368 Объявляет — UWorld* World = GetWorld();
369 Если (World)
372   Вызывает GetWorldTimerManager().ClearTimer(TimerHandle_OnFailure)
375 Вызывает Super::DestroyBeacon()
```

<a id="sym-558676"></a>

## AOnlineBeaconClient::OnNetCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 378 · function

```
void AOnlineBeaconClient::OnNetCleanup(UNetConnection * Connection)
```

AST · строки 378–393

```
382 Вызывает ensure(NetDriver == nullptr || Connection == BeaconConnection)
383 Вызывает SetConnectionState(EBeaconConnectionState::Closed)
385 Объявляет — AOnlineBeaconHostObject* BeaconHostObject = GetBeaconOwner();
386 Если (BeaconHostObject)
388   Вызывает BeaconHostObject->NotifyClientDisconnected(this)
391 Записывает в BeaconConnection значение nullptr
392 Вызывает Destroy(true)
```

<a id="sym-558677"></a>

## AOnlineBeaconClient::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 395 · function

```
void AOnlineBeaconClient::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 395–581

```
397 Если (NetDriver->ServerConnection)
399   Вызывает check(Connection == NetDriver->ServerConnection)
402   Ветка препроцессора — #if !(UE_BUILD_SHIPPING && WITH_EDITOR)
403     Вызывает UE_LOGF(LogBeacon, Log, "%ls[%ls] Client received: %ls", *GetName(), *Connection->GetName(), FNetControlMessageInfo::GetName(MessageType))
405   Выбор ветви — switch (MessageType)
407     Ветка NMT_EncryptionAck
410       Если (!EncryptionData.Identifier.IsEmpty())
412         Объявляет — FEncryptionKeyResponse Response;
413         Записывает в Response.Response значение EEncryptionResponse::Success
414         Записывает в Response.EncryptionData значение EncryptionData
415         Вызывает FinalizeEncryptedConnection(Response, Connection)
417       Иначе
419         Если (FNetDelegates::OnReceivedNetworkEncryptionAck.IsBound())
421           Объявляет — TWeakObjectPtr<UNetConnection> WeakConnection = Connection;
422           Вызывает FNetDelegates::OnReceivedNetworkEncryptionAck.Execute(FOnEncryptionKeyResponse::CreateUObject(this, &ThisClass::FinalizeEncryptedConnection, WeakConnection))
424         Иначе
427           Вызывает UE_LOGF(LogBeacon, Warning, "%ls: No delegate available to handle encryption ack, disconnecting.", *Connection->GetName())
428           Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::EncryptionFailure, TEXTVIEW("beacon_client_encryption_delegate_missing"))
431       Выходит из ближайшего цикла или switch — break;
433     Ветка NMT_Challenge
436       Если (FNetControlMessage<NMT_Challenge>::Receive(Bunch, Connection->Challenge))
439         Объявляет — FURL URL(nullptr, TEXT(""), TRAVEL_Absolute);
440         Объявляет — const FString& LoginOptions = GetLoginOptions(Connection->PlayerId);
441         Если (!LoginOptions.IsEmpty())
443           Вызывает URL.AddOption(*LoginOptions)
445         Объявляет — FString URLString = URL.ToString();
448         Объявляет — FName OnlinePlatformName = NAME_None;
449         Если (const FWorldContext* const WorldContext = GEngine->GetWorldContextFromWorld(GetWorld()))
451           Если (WorldContext->OwningGameInstance)
453             Записывает в OnlinePlatformName значение WorldContext->OwningGameInstance->GetOnlinePlatformName()
456         Объявляет — FString OnlinePlatformNameString = OnlinePlatformName.ToString();
459         Записывает в Connection->ClientResponse значение TEXT("0")
460         Вызывает FNetControlMessage<NMT_Login>::Send(Connection, Connection->ClientResponse, URLString, Connection->PlayerId, OnlinePlatformNameString)
461         Вызывает Connection->FlushNet()
463       Иначе
466         Вызывает UE_LOGF(LogBeacon, Warning, "%ls: Unable to parse challenge request message.", *Connection->GetName())
467         Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_parse_challenge_error"))
469       Выходит из ближайшего цикла или switch — break;
471     Ветка NMT_BeaconWelcome
473       Записывает в Connection->ClientResponse значение TEXT("0")
474       Вызывает FNetControlMessage<NMT_Netspeed>::Send(Connection, Connection->CurrentNetSpeed)
476       Объявляет — FString BeaconType = GetBeaconType();
477       Если (!BeaconType.IsEmpty())
479         Вызывает FNetControlMessage<NMT_BeaconJoin>::Send(Connection, BeaconType, Connection->PlayerId)
480         Вызывает Connection->FlushNet()
482       Иначе
485         Вызывает UE_LOGF(LogBeacon, Log, "Beacon close from invalid beacon type")
486         Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::VersionMismatch, TEXTVIEW("beacon_client_invalid_beacon_type"))
488       Выходит из ближайшего цикла или switch — break;
490     Ветка NMT_BeaconAssignGUID
492       Объявляет — UE::Net::FNetIDVariant NetID;
494       Если (FNetControlMessage<NMT_BeaconAssignGUID>::Receive(Bunch, NetID))
496         Если (NetID.IsValid())
498           Вызывает Connection->Driver->AssignNetIDToObject(NetID, this)
500           Объявляет — FString BeaconType = GetBeaconType();
501           Вызывает FNetControlMessage<NMT_BeaconNetGUIDAck>::Send(Connection, BeaconType)
502           Вызывает Connection->FlushNet()
506           Если (!Connection->Driver->bNoTimeouts)
508             Объявляет — float Timeout = Connection->GetTimeoutValue();
509             Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Waiting for first RPC from server, timeout: %.3f", *GetName(), Timeout)
510             Объявляет — FTimerDelegate TimerDelegate;
511             Вызывает TimerDelegate.BindWeakLambda(this, [this]() mutable { this->AOnlineBeacon::OnFailure(EBeaconFailureReason::TimeOut, TEXTVIEW("beacon_client_rpc_timeout")); })
516             Вызывает GetWorldTimerManager().SetTimer(TimerHandle_OnFailure, TimerDelegate, Timeout, false)
519         Иначе
522           Вызывает UE_LOGF(LogBeacon, Log, "Beacon close from invalid NetGUID")
523           Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_invalid_netguid"))
527       Выходит из ближайшего цикла или switch — break;
529     Ветка NMT_Upgrade
532       Объявляет — uint32 RemoteNetworkVersion = 0;
533       Объявляет — EEngineNetworkRuntimeFeatures RemoteNetworkFeatures = EEngineNetworkRuntimeFeatures::None;
535       Если (FNetControlMessage<NMT_Upgrade>::Receive(Bunch, RemoteNetworkVersion, RemoteNetworkFeatures))
537         Объявляет — const bool bUpgradeSuccess = Connection->HandleReceiveNetUpgrade(RemoteNetworkVersion, RemoteNetworkFeatures);
539         Если (bUpgradeSuccess)
541           Вызывает ensureMsgf(false, TEXT("Beacons don't support any NetworkFeature trait yet. Upgrades shouldn't happen."))
544         Иначе
550       Выходит из ближайшего цикла или switch — break;
552     Ветка NMT_Failure
554       Объявляет — FString ErrorMsg;
556       Если (FNetControlMessage<NMT_Failure>::Receive(Bunch, ErrorMsg))
558         Если (ErrorMsg.IsEmpty())
560           Записывает в ErrorMsg значение NSLOCTEXT("NetworkErrors", "GenericBeaconConnectionFailed", "Beacon Connection Failed.").ToString()
564         Вызывает UE_LOGF(LogBeacon, Log, "Beacon close from NMT_Failure %ls", *ErrorMsg)
565         Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_nmt_failure"))
568       Выходит из ближайшего цикла или switch — break;
570     Ветка NMT_BeaconJoin
571     Ветка NMT_BeaconNetGUIDAck
572     Ветка default
575       Вызывает UE_LOGF(LogBeacon, Log, "Beacon close from unexpected control message")
576       Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_unexpected_control_message"))
577       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-558678"></a>

## AOnlineBeaconClient::NotifyControlMessage::__anonb187f7190202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 512 · function

```
AOnlineBeaconClient::NotifyControlMessage::__anonb187f7190202()
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [this]
513 Вызывает this->AOnlineBeacon::OnFailure(EBeaconFailureReason::TimeOut, TEXTVIEW("beacon_client_rpc_timeout"))
```

<a id="sym-558679"></a>

## AOnlineBeaconClient::GetAuthTicketInternal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 583 · function

```
FString AOnlineBeaconClient::GetAuthTicketInternal(const FUniqueNetIdRepl & PlayerId)
```

AST · строки 583–598

```
585 Объявляет — FString AuthTicket;
587 Объявляет — IOnlineIdentityPtr IdentityPtr = Online::GetIdentityInterface(GetWorld());
588 Если (IdentityPtr.IsValid() && ensure(PlayerId.IsValid()))
590   Объявляет — TSharedPtr<FUserOnlineAccount> UserAcct = IdentityPtr->GetUserAccount(*PlayerId);
591   Если (UserAcct.IsValid())
593     Записывает в AuthTicket значение *UserAcct->GetAccessToken()
597 Возвращает AuthTicket
```

<a id="sym-558680"></a>

## AOnlineBeaconClient::FinalizeEncryptedConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconClient.cpp, строка 600 · function

```
void AOnlineBeaconClient::FinalizeEncryptedConnection(const FEncryptionKeyResponse & Response,TWeakObjectPtr<UNetConnection> WeakConnection)
```

AST · строки 600–629

```
602 Объявляет — UNetConnection* Connection = WeakConnection.Get();
603 Если (Connection)
605   Если (Connection->GetConnectionState() != USOCK_Invalid && Connection->GetConnectionState() != USOCK_Closed && Connection->Driver)
607     Если (Response.Response == EEncryptionResponse::Success)
609       Вызывает Connection->EnableEncryption(Response.EncryptionData)
611     Иначе
613       Объявляет — FString ResponseStr(LexToString(Response.Response));
614       Вызывает UE_LOGF(LogBeacon, Warning, "AOnlineBeaconClient::FinalizeEncryptedConnection: encryption failure [%ls] %ls", *ResponseStr, *Response.ErrorMsg)
615       Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::EncryptionFailure, TEXTVIEW("beacon_client_encryption_failure"))
618   Иначе
620     Вызывает UE_LOGF(LogBeacon, Warning, "AOnlineBeaconClient::FinalizeEncryptedConnection: connection in invalid state. %ls", *Connection->Describe())
621     Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_invalid_state_connection"))
624 Иначе
626   Вызывает UE_LOGF(LogBeacon, Warning, "AOnlineBeaconClient::FinalizeEncryptedConnection: Connection is null.")
627   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::TransportError, TEXTVIEW("beacon_client_null_connection"))
```

<a id="sym-558681"></a>

## AOnlineBeaconHost::AOnlineBeaconHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 40 · function

```
AOnlineBeaconHost::AOnlineBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–44

```
40 Инициализирует — : Super(ObjectInitializer)
43 Записывает в NetDriverName значение FName(TEXT("BeaconDriverHost"))
```

<a id="sym-558682"></a>

## AOnlineBeaconHost::OnNetCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 46 · function

```
void AOnlineBeaconHost::OnNetCleanup(UNetConnection * Connection)
```

AST · строки 46–52

```
50 Вызывает UE_LOGF(LogBeacon, Log, "%ls: Cleaning up in-progress connection due to closure.", *GetDebugName(Connection))
51 Вызывает OnConnectionClosed(Connection)
```

<a id="sym-558683"></a>

## AOnlineBeaconHost::OnConnectionClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 54 · function

```
void AOnlineBeaconHost::OnConnectionClosed(UNetConnection * Connection)
```

AST · строки 54–72

```
56 Объявляет — AOnlineBeaconClient* ClientActor = GetClientActor(Connection);
57 Если (ClientActor)
59   Объявляет — AOnlineBeaconHostObject* BeaconHostObject = GetHost(ClientActor->GetBeaconType());
60   Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Connection closed. BeaconType: %ls, BeaconActor: %ls, HostObject: %ls", *GetDebugName(Connection), *ClientActor->GetBeaconType(), *ClientActor->GetName(), *GetNameSafe(BeaconHostObject))
63   Если (BeaconHostObject)
65     Вызывает BeaconHostObject->NotifyClientDisconnected(ClientActor)
68   Вызывает RemoveClientActor(ClientActor)
71 Вызывает ConnectionState.Remove(Connection)
```

<a id="sym-558684"></a>

## AOnlineBeaconHost::GetConnectionDataForUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 74 · function

```
bool AOnlineBeaconHost::GetConnectionDataForUniqueNetId(const FUniqueNetId & UniqueNetId,UNetConnection * & OutConnection,FConnectionState * & OutConnectionState)
```

AST · строки 74–87

```
76 Перебор — for (TMap<UNetConnection*, FConnectionState>::ElementType& ConnectionStatePair : ConnectionState)
78   Если (ConnectionStatePair.Key->PlayerId == UniqueNetId)
80     Записывает в OutConnection значение ConnectionStatePair.Key
81     Записывает в OutConnectionState значение &ConnectionStatePair.Value
82     Возвращает true
86 Возвращает false
```

<a id="sym-558685"></a>

## AOnlineBeaconHost::InitHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 89 · function

```
bool AOnlineBeaconHost::InitHost()
```

AST · строки 89–126

```
91 Объявляет — FURL URL(nullptr, TEXT(""), TRAVEL_Absolute);
94 Объявляет — int32 PortOverride;
95 Если (FParse::Value(FCommandLine::Get(), TEXT("BeaconPort="), PortOverride) && PortOverride != 0)
97   Записывает в ListenPort значение PortOverride
100 Записывает в URL.Port значение ListenPort
101 Если (URL.Valid)
103   Если (InitBase() && NetDriver)
105     Вызывает NetDriver->SetWorld(GetWorld())
107     Объявляет — FString Error;
108     Если (NetDriver->InitListen(this, URL, bReuseAddressAndPort, Error))
110       Записывает в ListenPort значение URL.Port
111       Записывает в NetDriver->Notify значение this
112       Записывает в NetDriver->InitialConnectTimeout значение BeaconConnectionInitialTimeout
113       Записывает в NetDriver->ConnectionTimeout значение BeaconConnectionTimeout
114       Возвращает true
116     Иначе
119       Вызывает UE_LOGF(LogBeacon, Log, "%ls: AOnlineBeaconHost::InitHost failed", *GetName())
120       Вызывает OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_host_init_failure"))
125 Возвращает false
```

<a id="sym-558686"></a>

## AOnlineBeaconHost::HandleNetworkFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 128 · function

```
void AOnlineBeaconHost::HandleNetworkFailure(UWorld * World,class UNetDriver * InNetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

AST · строки 128–138

```
130 Если (InNetDriver && InNetDriver->NetDriverName == NetDriverName)
133   Если (FailureType != ENetworkFailure::ConnectionTimeout)
135     Вызывает Super::HandleNetworkFailure(World, InNetDriver, FailureType, ErrorString)
```

<a id="sym-558687"></a>

## AOnlineBeaconHost::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 140 · function

```
void AOnlineBeaconHost::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 140–153

```
142 Если (NetDriver->ServerConnection == nullptr && Connection)
145   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
146     Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Host received: %ls", *GetDebugName(Connection), FNetControlMessageInfo::GetName(MessageType))
148   Если (!HandleControlMessage(Connection, MessageType, Bunch))
150     Вызывает CloseHandshakeConnection(Connection)
```

<a id="sym-558688"></a>

## AOnlineBeaconHost::HandleControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 155 · function

```
bool AOnlineBeaconHost::HandleControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 155–523

```
157 Объявляет — FConnectionState* ConnState = ConnectionState.Find(Connection);
158 Если (ConnState == nullptr)
161   Если (MessageType != NMT_Hello || Connection->OwningActor != nullptr)
163     Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_Hello"))))
166     Возвращает false
170   Записывает в ConnState значение &ConnectionState.Add(Connection, FConnectionState(*this))
171   Записывает в Connection->OwningActor значение this
173 Вызывает check(ConnState != nullptr)
175 Выбор ветви — switch (MessageType)
177   Ветка NMT_Hello
179     Если (ConnState->bHasSentHello)
181       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_Hello"))))
184       Возвращает false
186     Записывает в ConnState->bHasSentHello значение true
188     Вызывает UE_LOGF(LogBeacon, Log, "%ls: Beacon Hello", *GetDebugName(Connection))
190     Объявляет — uint8 IsLittleEndian = 0;
191     Объявляет — uint32 RemoteNetworkVersion = 0;
192     Объявляет — FString EncryptionToken;
193     Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = NetDriver->GetNetworkRuntimeFeatures();
194     Объявляет — EEngineNetworkRuntimeFeatures RemoteNetworkFeatures = EEngineNetworkRuntimeFeatures::None;
196     Если (!FNetControlMessage<NMT_Hello>::Receive(Bunch, IsLittleEndian, RemoteNetworkVersion, EncryptionToken, RemoteNetworkFeatures))
198       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconUnableToParsePacket, FText::Format(Error_UnableToParsePacket, FText::FromString(TEXT("NMT_Hello"))))
201       Возвращает false
205     Объявляет — uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
206     Объявляет — const bool bIsCompatible = FNetworkVersion::IsNetworkCompatible(LocalNetworkVersion, RemoteNetworkVersion) && FNetworkVersion::AreNetworkRuntimeFeaturesCompatible(LocalNetworkFeatures, RemoteNetworkFeatures);
208     Если (!bIsCompatible)
210       Объявляет — TStringBuilder<128> LocalNetFeaturesDescription;
211       Объявляет — TStringBuilder<128> RemoteNetFeaturesDescription;
213       Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(LocalNetworkFeatures, LocalNetFeaturesDescription)
214       Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(RemoteNetworkFeatures, RemoteNetFeaturesDescription)
216       Вызывает UE_LOGF(LogBeacon, Error, "Client not network compatible %ls: LocalNetVersion=%u, RemoteNetVersion=%u, LocalNetFeatures=%ls, RemoteNetFeatures=%ls", *GetDebugName(Connection), LocalNetworkVersion, RemoteNetworkVersion, LocalNetFeaturesDescription.ToString(), RemoteNetFeaturesDescription.ToString() )
221       Вызывает FNetControlMessage<NMT_Upgrade>::Send(Connection, LocalNetworkVersion, LocalNetworkFeatures)
222       Возвращает false
226     Если (EncryptionToken.IsEmpty())
228       Объявляет — EEncryptionFailureAction FailureResult = EEncryptionFailureAction::Default;
230       Если (FNetDelegates::OnReceivedNetworkEncryptionFailure.IsBound())
232         Записывает в FailureResult значение FNetDelegates::OnReceivedNetworkEncryptionFailure.Execute(Connection)
235       Объявляет — const bool bGameplayDisableEncryptionCheck = FailureResult == EEncryptionFailureAction::AllowConnection;
236       Объявляет — const bool bEncryptionRequired = NetDriver != nullptr && NetDriver->IsEncryptionRequired() && !bGameplayDisableEncryptionCheck;
238       Если (!bEncryptionRequired)
240         Вызывает OnHelloSequenceComplete(Connection)
242       Иначе
244         Вызывает SendFailurePacket(Connection, ENetCloseResult::EncryptionTokenMissing, FText::FromString(TEXT("Encryption token missing")))
245         Возвращает false
248     Иначе
251       Если (!FNetDelegates::OnReceivedNetworkEncryptionToken.IsBound())
253         Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconEncryptionNotBoundError", "Encryption failure");
254         Вызывает SendFailurePacket(Connection, ENetCloseResult::EncryptionFailure, ErrorTxt)
255         Возвращает false
258       Объявляет — TWeakObjectPtr<UNetConnection> WeakConnection = Connection;
259       Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.Execute(EncryptionToken, FOnEncryptionKeyResponse::CreateUObject(this, &AOnlineBeaconHost::OnEncryptionResponse, WeakConnection))
262     Выходит из ближайшего цикла или switch — break;
263   Ветка NMT_Login
265     Если (!ConnState->bHasSentChallenge || ConnState->bHasSentLogin)
267       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_Login"))))
270       Возвращает false
272     Записывает в ConnState->bHasSentLogin значение true
275     Объявляет — FUniqueNetIdRepl UniqueIdRepl;
276     Объявляет — FString OnlinePlatformName;
279     Обновляет Bunch.ArMaxSerializeSize операцией += с MaxAuthTokenSize
280     Объявляет — bool bReceived = FNetControlMessage<NMT_Login>::Receive(Bunch, Connection->ClientResponse, Connection->RequestURL, UniqueIdRepl, OnlinePlatformName);
281     Обновляет Bunch.ArMaxSerializeSize операцией -= с MaxAuthTokenSize
283     Если (!bReceived)
285       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconUnableToParsePacket, FText::Format(Error_UnableToParsePacket, FText::FromString(TEXT("NMT_Login"))))
288       Возвращает false
291     Если (!UniqueIdRepl.IsValid())
293       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconLoginInvalidIdError", "Login Failure. Invalid ID.");
294       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconLoginInvalidIdError, ErrorTxt)
295       Возвращает false
299     Объявляет — FString OptionsURL;
300     Объявляет — const int32 OptionsStart = Connection->RequestURL.Find(TEXT("?"));
301     Если (OptionsStart != INDEX_NONE)
303       Записывает в OptionsURL значение Connection->RequestURL.RightChop(OptionsStart)
306     Вызывает UE_LOGF(LogBeacon, Log, "%ls: Login request: %ls userId: %ls platform: %ls", *GetDebugName(Connection), *OptionsURL, *UniqueIdRepl.ToDebugString(), *OnlinePlatformName)
310     Записывает в Connection->PlayerId значение UniqueIdRepl
313     Вызывает Connection->SetPlayerOnlinePlatformName(FName(*OnlinePlatformName))
316     Объявляет — const FString AuthTicket = UGameplayStatics::ParseOption(OptionsURL, TEXT("AuthTicket"));
319     Объявляет — FOnAuthenticationVerificationCompleteDelegate OnAuthComplete = FOnAuthenticationVerificationCompleteDelegate::CreateWeakLambda(this, [this, WeakConnection = TWeakObjectPtr<UNetConnection>(Connection)](const FOnlineError& OnlineError) { OnAuthenticationVerificationComplete(WeakConnection.Get(), OnlineError); });
324     Объявляет — bool bStartedAuth = StartVerifyAuthentication(*UniqueIdRepl, OptionsURL, AuthTicket, OnAuthComplete);
326     Если (!bStartedAuth)
328       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconLoginInvalidAuthHandlerError", "Login Failure. Unable to process authentication.");
329       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconLoginInvalidAuthHandlerError, ErrorTxt)
330       Возвращает false
333     Выходит из ближайшего цикла или switch — break;
334   Ветка NMT_Netspeed
336     Если (!ConnState->bHasSentWelcome || ConnState->bHasSetNetspeed)
338       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_Netspeed"))))
341       Возвращает false
343     Записывает в ConnState->bHasSetNetspeed значение true
345     Объявляет — int32 Rate;
346     Если (!FNetControlMessage<NMT_Netspeed>::Receive(Bunch, Rate))
348       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconUnableToParsePacket, FText::Format(Error_UnableToParsePacket, FText::FromString(TEXT("NMT_Netspeed"))))
351       Возвращает false
353     Записывает в Connection->CurrentNetSpeed значение FMath::Clamp(Rate, 1800, NetDriver->MaxClientRate)
354     Вызывает UE_LOGF(LogBeacon, Log, "%ls: Client netspeed is %i", *GetDebugName(Connection), Connection->CurrentNetSpeed)
356     Выходит из ближайшего цикла или switch — break;
357   Ветка NMT_BeaconJoin
359     Если (!ConnState->bHasSetNetspeed || ConnState->bHasJoined || (bAuthRequired && !ConnState->bHasAuthenticated))
361       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_BeaconJoin"))))
364       Возвращает false
366     Записывает в ConnState->bHasJoined значение true
368     Объявляет — FString BeaconType;
369     Объявляет — FUniqueNetIdRepl UniqueId;
370     Если (!FNetControlMessage<NMT_BeaconJoin>::Receive(Bunch, BeaconType, UniqueId))
372       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconUnableToParsePacket, FText::Format(Error_UnableToParsePacket, FText::FromString(TEXT("NMT_BeaconJoin"))))
375       Возвращает false
379     Если (bAuthRequired)
382       Если (!UniqueId.IsValid() || UniqueId != Connection->PlayerId)
384         Объявляет — static const FText AuthErrorText = NSLOCTEXT("NetworkErrors", "BeaconAuthError", "Unable to authenticate for beacon. {0} is not valid for connection owned by {1}");
386         Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconAuthError, FText::Format(AuthErrorText, FText::FromString(UniqueId.ToDebugString()), FText::FromString(Connection->PlayerId.ToDebugString())))
390         Возвращает false
393       Если (!VerifyJoinForBeaconType(*UniqueId, BeaconType))
395         Объявляет — static const FText AuthErrorText = NSLOCTEXT("NetworkErrors", "BeaconAuthVerifyError", "Unable to authenticate for beacon. Verifying auth for beacon type {0} failed for connection owned by {1}");
397         Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconAuthError, FText::Format(AuthErrorText, FText::FromString(BeaconType), FText::FromString(Connection->PlayerId.ToDebugString())))
401         Возвращает false
404       Вызывает UE_LOGF(LogBeacon, Log, "%ls: Beacon Join %ls %ls", *GetDebugName(Connection), *BeaconType, *UniqueId.ToDebugString())
406     Иначе
408       Вызывает UE_LOGF(LogBeacon, Log, "%ls: Beacon Join %ls %ls (unauthenticated)", *GetDebugName(Connection), *BeaconType, *UniqueId.ToDebugString())
412     Если (Connection->GetClientWorldPackageName() != NAME_None)
414       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnClientWorldPackageNameError", "Join failure, existing ClientWorldPackageName.");
415       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnClientWorldPackageNameError, ErrorTxt)
416       Возвращает false
418     Объявляет — AOnlineBeaconClient* ClientActor = GetClientActor(Connection);
419     Если (ClientActor != nullptr)
421       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnExistingActorError", "Join failure, existing beacon actor.");
422       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnExistingActorError, ErrorTxt)
423       Возвращает false
425     Объявляет — UWorld* World = GetWorld();
426     Вызывает Connection->SetClientWorldPackageName(World->GetOutermost()->GetFName())
429     Объявляет — AOnlineBeaconClient* NewClientActor = nullptr;
430     Если (FOnBeaconSpawned* OnBeaconSpawnedDelegate = OnBeaconSpawnedMapping.Find(BeaconType); OnBeaconSpawnedDelegate && OnBeaconSpawnedDelegate->IsBound())
433       Записывает в NewClientActor значение OnBeaconSpawnedDelegate->Execute(Connection)
435     Иначе
437       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnFailureError.UnknownSpawner", "Join failure, Couldn't spawn client beacon actor (unknown beacon spawner).");
438       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnFailureError, ErrorTxt)
439       Возвращает false
443     Если (NewClientActor == nullptr || BeaconType != NewClientActor->GetBeaconType())
445       Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnFailureError", "Join failure, Couldn't spawn client beacon actor.");
446       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnFailureError, ErrorTxt)
447       Возвращает false
450     Вызывает Connection->SetClientLoginState(EClientLoginState::ReceivedJoin)
451     Вызывает NewClientActor->SetConnectionState(EBeaconConnectionState::Pending)
453     Объявляет — UE::Net::FNetIDVariant NetID = Connection->Driver->CreateNetIDForObject(NewClientActor);
454     Вызывает NewClientActor->SetNetConnection(Connection)
455     Записывает в Connection->PlayerId значение UniqueId
456     Вызывает NewClientActor->SetRole(ROLE_Authority)
457     Вызывает NewClientActor->SetReplicates(false)
458     Вызывает check(NetDriverName == NetDriver->NetDriverName)
459     Вызывает NewClientActor->SetNetDriverName(NetDriverName)
460     Вызывает ClientActors.Add(NewClientActor)
462     Вызывает FNetControlMessage<NMT_BeaconAssignGUID>::Send(Connection, NetID)
463     Вызывает Connection->FlushNet(true)
465     Выходит из ближайшего цикла или switch — break;
466   Ветка NMT_BeaconNetGUIDAck
468     Если (!ConnState->bHasJoined || ConnState->bHasCompletedAck)
470       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconControlFlowError, FText::Format(Error_ControlFlow, FText::FromString(TEXT("NMT_BeaconNetGUIDAck"))))
473       Возвращает false
475     Записывает в ConnState->bHasCompletedAck значение true
477     Объявляет — FString BeaconType;
478     Если (!FNetControlMessage<NMT_BeaconNetGUIDAck>::Receive(Bunch, BeaconType))
480       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconUnableToParsePacket, FText::Format(Error_UnableToParsePacket, FText::FromString(TEXT("NMT_BeaconNetGUIDAck"))))
483       Возвращает false
486     Ветка препроцессора — #if UE_BUILD_SHIPPING
487       Объявляет — const float Delay = 0.0f;
488       Объявляет — const FString DelayBeaconType;
489       Объявляет — const bool bDelayAllowedForBeaconType = false;
490       Ветка препроцессора — #else
491         Объявляет — const float Delay = BeaconConsoleVariables::CVarDelayFinishHandshake.GetValueOnGameThread();
492         Объявляет — const FString DelayBeaconType = BeaconConsoleVariables::CVarDelayFinishHandshakeType.GetValueOnGameThread();
493         Объявляет — const bool bDelayAllowedForBeaconType = DelayBeaconType.IsEmpty() || DelayBeaconType == BeaconType;
495     Если (Delay == 0.0f || !bDelayAllowedForBeaconType)
497       Вызывает FinishHandshake(Connection, MoveTemp(BeaconType))
499     Иначе
499       Если (Delay > 0.0f)
501         Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: BeaconType: %ls, Delay for handshake completion: %.3f", *GetDebugName(Connection), *BeaconType, Delay)
502         Объявляет — FTimerDelegate TimerDelegate = FTimerDelegate::CreateUObject(this, &AOnlineBeaconHost::FinishHandshake, Connection, MoveTemp(BeaconType));
503         Вызывает GetWorldTimerManager().SetTimer(ConnState->FinishHandshakeTimerHandle, TimerDelegate, Delay, false)
505       Иначе
507         Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: BeaconType: %ls, Handshake will never complete, client will either timeout or hang if timeouts are disabled.", *GetDebugName(Connection), *BeaconType)
511     Выходит из ближайшего цикла или switch — break;
513   Ветка default
515     Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnUnexpectedError", "Join failure, unexpected control message.");
516     Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnUnexpectedError, ErrorTxt)
517     Возвращает false
522 Возвращает true
```

<a id="sym-558689"></a>

## AOnlineBeaconHost::HandleControlMessage::__anon204612780102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 320 · function

```
AOnlineBeaconHost::HandleControlMessage::__anon204612780102(const FOnlineError& OnlineError)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [this, WeakConnection = TWeakObjectPtr<UNetConnection>(Connection)]
321 Вызывает OnAuthenticationVerificationComplete(WeakConnection.Get(), OnlineError)
```

<a id="sym-558690"></a>

## AOnlineBeaconHost::FinishHandshake

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 525 · function

```
void AOnlineBeaconHost::FinishHandshake(UNetConnection * Connection,FString BeaconType)
```

AST · строки 525–559

```
527 Объявляет — AOnlineBeaconClient* ClientActor = GetClientActor(Connection);
528 Если (ClientActor == nullptr || BeaconType != ClientActor->GetBeaconType())
530   Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnNetGUIDAckError2", "Join failure, no actor at NetGUIDAck.");
531   Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnNetGUIDAckNoActor, ErrorTxt)
532   Вызывает CloseHandshakeConnection(Connection)
533   Завершает вызов без значения
536 Объявляет — FOnBeaconConnected* OnBeaconConnectedDelegate = OnBeaconConnectedMapping.Find(BeaconType);
537 Если (OnBeaconConnectedDelegate == nullptr)
539   Объявляет — static const FText ErrorTxt = NSLOCTEXT("NetworkErrors", "BeaconSpawnNetGUIDAckError1", "Join failure, no host object at NetGUIDAck.");
540   Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconSpawnNetGUIDAckNoHost, ErrorTxt)
541   Вызывает CloseHandshakeConnection(Connection)
542   Завершает вызов без значения
546 Вызывает ConnectionState.Remove(Connection)
547 Записывает в Connection->OwningActor значение ClientActor
549 Вызывает ClientActor->SetReplicates(true)
550 Вызывает ClientActor->SetAutonomousProxy(true)
551 Вызывает ClientActor->SetConnectionState(EBeaconConnectionState::Open)
554 Вызывает ClientActor->ClientOnConnected()
555 Вызывает Connection->FlushNet(true)
557 Вызывает UE_LOGF(LogBeacon, Log, "%ls: Handshake complete.", *GetDebugName(Connection))
558 Вызывает OnBeaconConnectedDelegate->ExecuteIfBound(ClientActor, Connection)
```

<a id="sym-558691"></a>

## AOnlineBeaconHost::FConnectionState::~FConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 561 · function

```
AOnlineBeaconHost::FConnectionState::~FConnectionState()
```

Границы Ctags · строки 561–564

```
563 Вызывает BeaconHost.GetWorldTimerManager().ClearTimer(FinishHandshakeTimerHandle)
```

<a id="sym-558692"></a>

## AOnlineBeaconHost::SendFailurePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 566 · function

```
void AOnlineBeaconHost::SendFailurePacket(UNetConnection * Connection,FNetCloseResult && CloseReason,const FText & ErrorText)
```

AST · строки 566–580

```
568 Если (Connection != nullptr)
570   Объявляет — FString ErrorMsg = ErrorText.ToString();
571   Объявляет — FNetCloseResult CloseReasonCopy = CloseReason;
573   Вызывает UE_LOGF(LogBeacon, Log, "%ls: Send failure: %ls", ToCStr(GetDebugName(Connection)), ToCStr(ErrorMsg))
575   Вызывает Connection->SendCloseReason(MoveTemp(CloseReasonCopy))
576   Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg)
577   Вызывает Connection->FlushNet(true)
578   Вызывает Connection->Close(MoveTemp(CloseReason))
```

<a id="sym-558693"></a>

## AOnlineBeaconHost::CloseHandshakeConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 582 · function

```
void AOnlineBeaconHost::CloseHandshakeConnection(UNetConnection * Connection)
```

AST · строки 582–593

```
584 Если (Connection && Connection->GetConnectionState() != USOCK_Closed)
586   Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Closing connection: %ls", *GetDebugName(Connection), *Connection->PlayerId.ToDebugString())
587   Вызывает OnConnectionClosed(Connection)
588   Записывает в Connection->OwningActor значение nullptr
589   Вызывает Connection->FlushNet(true)
590   Вызывает Connection->Close()
591   Вызывает UE_LOGF(LogBeacon, Verbose, "--------------------------------")
```

<a id="sym-558694"></a>

## AOnlineBeaconHost::DisconnectClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 595 · function

```
void AOnlineBeaconHost::DisconnectClient(AOnlineBeaconClient * ClientActor)
```

AST · строки 595–616

```
597 Если (IsValid(ClientActor) && ClientActor->GetConnectionState() != EBeaconConnectionState::Closed)
599   Вызывает ClientActor->SetConnectionState(EBeaconConnectionState::Closed)
601   Объявляет — UNetConnection* Connection = ClientActor->GetNetConnection();
603   Вызывает UE_LOGF(LogBeacon, Log, "%ls: DisconnectClient for %ls. UNetDriver %ls State %d", *GetDebugName(Connection), *GetNameSafe(ClientActor), Connection ? *GetNameSafe(Connection->Driver) : TEXT("null"), Connection ? Connection->GetConnectionState() : -1)
610   Если (Connection && Connection->GetConnectionState() != USOCK_Closed)
612     Вызывает Connection->FlushNet(true)
613     Вызывает Connection->Close()
```

<a id="sym-558695"></a>

## AOnlineBeaconHost::GetClientActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 618 · function

```
AOnlineBeaconClient * AOnlineBeaconHost::GetClientActor(UNetConnection * Connection)
```

AST · строки 618–629

```
620 Цикл — for (int32 ClientIdx=0; ClientIdx < ClientActors.Num(); ClientIdx++)
622   Если (ensure(ClientActors[ClientIdx]) && ClientActors[ClientIdx]->GetNetConnection() == Connection)
624     Возвращает ClientActors[ClientIdx]
628 Возвращает nullptr
```

<a id="sym-558696"></a>

## AOnlineBeaconHost::RemoveClientActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 631 · function

```
void AOnlineBeaconHost::RemoveClientActor(AOnlineBeaconClient * ClientActor)
```

AST · строки 631–641

```
633 Если (ClientActor)
635   Вызывает ClientActors.RemoveSingleSwap(ClientActor)
636   Если (!ClientActor->IsPendingKillPending())
638     Вызывает ClientActor->Destroy()
```

<a id="sym-558697"></a>

## AOnlineBeaconHost::StartVerifyAuthentication

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 643 · function

```
bool AOnlineBeaconHost::StartVerifyAuthentication(const FUniqueNetId & PlayerId,const FString & LoginOptions,const FString & AuthenticationToken,const FOnAuthenticationVerificationCompleteDelegate & OnComplete)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 643–646

```
645 Возвращает false
```

<a id="sym-558698"></a>

## AOnlineBeaconHost::VerifyJoinForBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 648 · function

```
bool AOnlineBeaconHost::VerifyJoinForBeaconType(const FUniqueNetId & PlayerId,const FString & BeaconType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 648–651

```
650 Возвращает true
```

<a id="sym-558699"></a>

## AOnlineBeaconHost::OnAuthenticationVerificationComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 653 · function

```
void AOnlineBeaconHost::OnAuthenticationVerificationComplete(UNetConnection * Connection,const FOnlineError & Error)
```

AST · строки 653–688

```
655 Если (FConnectionState* ConnState = ConnectionState.Find(Connection))
657   Если (ConnState->bHasSentLogin && !ConnState->bHasSentWelcome)
660     Если (Error.WasSuccessful())
663       Записывает в ConnState->bHasAuthenticated значение true
666       Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: OnAuthenticationVerificationComplete: Successfully authenticated.", *GetDebugName(Connection))
667       Записывает в ConnState->bHasSentWelcome значение true
668       Вызывает FNetControlMessage<NMT_BeaconWelcome>::Send(Connection)
669       Вызывает Connection->FlushNet()
671     Иначе
674       Вызывает UE_LOGF(LogBeacon, Log, "%ls: OnAuthenticationVerificationComplete: Failed to authenticate error: %ls", *GetDebugName(Connection), *Error.ToLogString())
675       Вызывает SendFailurePacket(Connection, ENetCloseResult::BeaconAuthenticationFailure, Error_Authentication)
676       Вызывает CloseHandshakeConnection(Connection)
679   Иначе
681     Вызывает UE_LOGF(LogBeacon, Warning, "%ls: OnAuthenticationVerificationComplete: Invalid beacon connection state for auth challenge result. error: %ls", *GetDebugName(Connection), *Error.ToLogString())
684 Иначе
686   Вызывает UE_LOGF(LogBeacon, Warning, "%ls: OnAuthenticationVerificationComplete: Failed to find connection state. error: %ls", *GetDebugName(Connection), *Error.ToLogString())
```

<a id="sym-558700"></a>

## AOnlineBeaconHost::GetDebugName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 690 · function

```
FString AOnlineBeaconHost::GetDebugName(UNetConnection * Connection)
```

AST · строки 690–693

```
692 Возвращает FString::Printf(TEXT("%s[%s]"), *GetName(), *GetNameSafe(Connection))
```

<a id="sym-558701"></a>

## AOnlineBeaconHost::OnHelloSequenceComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 695 · function

```
void AOnlineBeaconHost::OnHelloSequenceComplete(UNetConnection * Connection)
```

AST · строки 695–736

```
697 Если (Connection == nullptr)
699   Вызывает UE_LOGF(LogBeacon, Log, "%ls: OnlineBeaconHost::OnHelloSequenceComplete: Connection is null.", *GetDebugName())
700   Завершает вызов без значения
702 Если (Connection->GetConnectionState() == USOCK_Invalid || Connection->GetConnectionState() == USOCK_Closed || Connection->Driver == nullptr)
704   Вызывает UE_LOGF(LogBeacon, Log, "%ls: OnlineBeaconHost::OnHelloSequenceComplete: connection in invalid state. %ls", *GetDebugName(Connection), *Connection->Describe())
705   Завершает вызов без значения
707 Объявляет — FConnectionState* ConnState = ConnectionState.Find(Connection);
708 Если (ConnState == nullptr)
710   Вызывает UE_LOGF(LogBeacon, Log, "%ls: OnlineBeaconHost::OnHelloSequenceComplete: unable to find connection state.", *GetDebugName(Connection))
711   Завершает вызов без значения
713 Если (ConnState->bHasSentWelcome)
715   Вызывает UE_LOGF(LogBeacon, Log, "%ls: OnlineBeaconHost::OnHelloSequenceComplete: sequence error, user already sent welcome.", *GetDebugName(Connection))
716   Завершает вызов без значения
719 Если (bAuthRequired)
722   Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Sending challenge.", *GetDebugName(Connection))
723   Записывает в ConnState->bHasSentChallenge значение true
724   Вызывает Connection->SetClientLoginState(EClientLoginState::LoggingIn)
725   Вызывает Connection->SendChallengeControlMessage()
727 Иначе
730   Вызывает UE_LOGF(LogBeacon, Verbose, "%ls: Connection welcomed.", *GetDebugName(Connection))
731   Записывает в Connection->Challenge значение FString::Printf(TEXT("%08X"), FPlatformTime::Cycles())
732   Записывает в ConnState->bHasSentWelcome значение true
733   Вызывает FNetControlMessage<NMT_BeaconWelcome>::Send(Connection)
735 Вызывает Connection->FlushNet()
```

<a id="sym-558702"></a>

## AOnlineBeaconHost::OnEncryptionResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 738 · function

```
void AOnlineBeaconHost::OnEncryptionResponse(const FEncryptionKeyResponse & Response,TWeakObjectPtr<UNetConnection> WeakConnection)
```

AST · строки 738–770

```
740 Объявляет — UNetConnection* Connection = WeakConnection.Get();
741 Если (Connection)
743   Если (Connection->GetConnectionState() != USOCK_Invalid && Connection->GetConnectionState() != USOCK_Closed && Connection->Driver)
745     Если (Response.Response == EEncryptionResponse::Success)
747       Вызывает Connection->EnableEncryptionServer(Response.EncryptionData)
748       Вызывает OnHelloSequenceComplete(Connection)
750     Иначе
752       Объявляет — FString ResponseStr(LexToString(Response.Response));
753       Вызывает UE_LOGF(LogBeacon, Warning, "%ls: OnlineBeaconHost::OnEncryptionResponse: encryption failure [%ls] %ls", *GetDebugName(Connection), *ResponseStr, *Response.ErrorMsg)
755       Вызывает Connection->SendCloseReason(ENetCloseResult::EncryptionFailure)
756       Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ResponseStr)
757       Вызывает Connection->FlushNet(true)
758       Вызывает Connection->Close(ENetCloseResult::EncryptionFailure)
761   Иначе
763     Вызывает UE_LOGF(LogBeacon, Warning, "%ls: OnlineBeaconHost::OnEncryptionResponse: connection in invalid state. %ls", *GetDebugName(Connection), *Connection->Describe())
766 Иначе
768   Вызывает UE_LOGF(LogBeacon, Warning, "%ls: OnlineBeaconHost::OnEncryptionResponse: Connection is null.", *GetDebugName())
```

<a id="sym-558703"></a>

## AOnlineBeaconHost::RegisterHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 772 · function

```
void AOnlineBeaconHost::RegisterHost(AOnlineBeaconHostObject * NewHostObject)
```

AST · строки 772–785

```
774 Объявляет — const FString& BeaconType = NewHostObject->GetBeaconType();
775 Если (GetHost(BeaconType) == NULL)
777   Вызывает NewHostObject->SetOwner(this)
778   Вызывает OnBeaconSpawned(BeaconType).BindUObject(NewHostObject, &AOnlineBeaconHostObject::SpawnBeaconActor)
779   Вызывает OnBeaconConnected(BeaconType).BindUObject(NewHostObject, &AOnlineBeaconHostObject::OnClientConnected)
781 Иначе
783   Вызывает UE_LOGF(LogBeacon, Warning, "%ls: Beacon host type %ls already exists", *GetName(), *BeaconType)
```

<a id="sym-558704"></a>

## AOnlineBeaconHost::UnregisterHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 787 · function

```
void AOnlineBeaconHost::UnregisterHost(const FString & BeaconType)
```

AST · строки 787–797

```
789 Объявляет — AOnlineBeaconHostObject* HostObject = GetHost(BeaconType);
790 Если (HostObject)
792   Вызывает HostObject->Unregister()
795 Вызывает OnBeaconSpawned(BeaconType).Unbind()
796 Вызывает OnBeaconConnected(BeaconType).Unbind()
```

<a id="sym-558705"></a>

## AOnlineBeaconHost::GetHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 799 · function

```
AOnlineBeaconHostObject * AOnlineBeaconHost::GetHost(const FString & BeaconType)
```

AST · строки 799–811

```
801 Цикл — for (int32 HostIdx=0; HostIdx < Children.Num(); HostIdx++)
803   Объявляет — AOnlineBeaconHostObject* HostObject = Cast<AOnlineBeaconHostObject>(Children[HostIdx]);
804   Если (HostObject && HostObject->GetBeaconType() == BeaconType)
806     Возвращает HostObject
810 Возвращает nullptr
```

<a id="sym-558706"></a>

## AOnlineBeaconHost::OnBeaconSpawned

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 813 · function

```
AOnlineBeaconHost::FOnBeaconSpawned & AOnlineBeaconHost::OnBeaconSpawned(const FString & BeaconType)
```

Границы Ctags · строки 813–824

```
815 Объявляет — FOnBeaconSpawned* BeaconDelegate = OnBeaconSpawnedMapping.Find(BeaconType);
816 Если (BeaconDelegate == nullptr)
818   Объявляет — FOnBeaconSpawned NewDelegate;
819   Вызывает OnBeaconSpawnedMapping.Add(BeaconType, NewDelegate)
820   Записывает в BeaconDelegate значение OnBeaconSpawnedMapping.Find(BeaconType)
823 Возвращает *BeaconDelegate
```

<a id="sym-558707"></a>

## AOnlineBeaconHost::OnBeaconConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHost.cpp, строка 826 · function

```
AOnlineBeaconHost::FOnBeaconConnected & AOnlineBeaconHost::OnBeaconConnected(const FString & BeaconType)
```

Границы Ctags · строки 826–837

```
828 Объявляет — FOnBeaconConnected* BeaconDelegate = OnBeaconConnectedMapping.Find(BeaconType);
829 Если (BeaconDelegate == nullptr)
831   Объявляет — FOnBeaconConnected NewDelegate;
832   Вызывает OnBeaconConnectedMapping.Add(BeaconType, NewDelegate)
833   Записывает в BeaconDelegate значение OnBeaconConnectedMapping.Find(BeaconType)
836 Возвращает *BeaconDelegate
```

<a id="sym-558708"></a>

## AOnlineBeaconHostObject::AOnlineBeaconHostObject

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 11 · function

```
AOnlineBeaconHostObject::AOnlineBeaconHostObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer), BeaconTypeName(TEXT("UNDEFINED"))
15 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-558709"></a>

## AOnlineBeaconHostObject::SpawnBeaconActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 18 · function

```
AOnlineBeaconClient * AOnlineBeaconHostObject::SpawnBeaconActor(UNetConnection * ClientConnection)
```

AST · строки 18–34

```
20 Если (ClientBeaconActorClass)
22   Объявляет — FActorSpawnParameters SpawnInfo;
23   Объявляет — AOnlineBeaconClient* BeaconActor = GetWorld()->SpawnActor<AOnlineBeaconClient>(ClientBeaconActorClass, FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo);
24   Если (BeaconActor)
26     Вызывает BeaconActor->SetBeaconOwner(this)
29   Возвращает BeaconActor
32 Вызывает UE_LOGF(LogBeacon, Warning, "Invalid client beacon actor class of type %ls", *GetBeaconType())
33 Возвращает nullptr
```

<a id="sym-558710"></a>

## AOnlineBeaconHostObject::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 36 · function

```
void AOnlineBeaconHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

AST · строки 36–49

```
38 Если (NewClientActor == nullptr)
40   Завершает вызов без значения
43 Объявляет — UNetConnection* ActorConnection = NewClientActor->GetNetConnection();
44 Вызывает UE_LOGF(LogBeacon, Verbose, "OnClientConnected %ls from (%ls)", *NewClientActor->GetName(), ActorConnection ? *ActorConnection->LowLevelDescribe() : TEXT("NULL"))
48 Вызывает ClientActors.Add(NewClientActor)
```

<a id="sym-558711"></a>

## AOnlineBeaconHostObject::DisconnectClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 51 · function

```
void AOnlineBeaconHostObject::DisconnectClient(AOnlineBeaconClient * ClientActor)
```

AST · строки 51–58

```
53 Объявляет — AOnlineBeaconHost* BeaconHost = Cast<AOnlineBeaconHost>(GetOwner());
54 Если (BeaconHost)
56   Вызывает BeaconHost->DisconnectClient(ClientActor)
```

<a id="sym-558712"></a>

## AOnlineBeaconHostObject::NotifyClientDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 60 · function

```
void AOnlineBeaconHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

AST · строки 60–77

```
62 Вызывает UE_LOGF(LogBeacon, Verbose, "NotifyClientDisconnected %ls", LeavingClientActor ? *LeavingClientActor->GetName() : TEXT("NULL"))
66 Если (LeavingClientActor)
68   Вызывает ClientActors.RemoveSingleSwap(LeavingClientActor)
72 Объявляет — AOnlineBeaconHost* BeaconHost = Cast<AOnlineBeaconHost>(GetOwner());
73 Если (BeaconHost)
75   Вызывает BeaconHost->RemoveClientActor(LeavingClientActor)
```

<a id="sym-558713"></a>

## AOnlineBeaconHostObject::Unregister

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 79 · function

```
void AOnlineBeaconHostObject::Unregister()
```

AST · строки 79–88

```
82 Перебор — for (AOnlineBeaconClient* ClientActor : ClientActors)
84   Вызывает DisconnectClient(ClientActor)
87 Вызывает SetOwner(nullptr)
```

<a id="sym-558714"></a>

## AOnlineBeaconHostObject::GetNetDriverName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 90 · function

```
FName AOnlineBeaconHostObject::GetNetDriverName() const
```

AST · строки 90–99

```
92 Объявляет — AActor* BeaconHost = GetOwner();
93 Если (BeaconHost)
95   Возвращает BeaconHost->GetNetDriverName()
98 Возвращает NAME_None
```

<a id="sym-558715"></a>

## AOnlineBeaconHostObject::GetBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineBeaconHostObject.cpp, строка 101 · function

```
EBeaconState::Type AOnlineBeaconHostObject::GetBeaconState() const
```

AST · строки 101–110

```
103 Объявляет — AOnlineBeaconHost* BeaconHost = Cast<AOnlineBeaconHost>(GetOwner());
104 Если (BeaconHost)
106   Возвращает BeaconHost->GetBeaconState()
109 Возвращает EBeaconState::DenyRequests
```

<a id="sym-558716"></a>

## UOnlineEngineInterfaceImplPrivate::ConvertToCompatibilityOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 18 · function

```
FName UOnlineEngineInterfaceImplPrivate::ConvertToCompatibilityOnlineIdentifier(FName OnlineIdentifier)
```

AST · строки 18–35

```
20 Объявляет — FName CompatibilityOnlineIdentifier;
22 Объявляет — FString OnlineIdentifierStr = OnlineIdentifier.ToString();
23 Объявляет — int32 Index = -1;
24 Объявляет — bool bFound = OnlineIdentifierStr.FindChar(':', Index);
25 Если (bFound)
27   Записывает в CompatibilityOnlineIdentifier значение FName(OnlineIdentifierStr.Mid(Index+1))
29 Иначе
31   Записывает в CompatibilityOnlineIdentifier значение OnlineIdentifier
34 Возвращает CompatibilityOnlineIdentifier
```

<a id="sym-558717"></a>

## UOnlineEngineInterfaceImpl::UOnlineEngineInterfaceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 39 · function

```
UOnlineEngineInterfaceImpl::UOnlineEngineInterfaceImpl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–43

```
40 Инициализирует — : Super(ObjectInitializer) , VoiceSubsystemNameOverride(NAME_None)
42 Пустое тело функции.
```

<a id="sym-558718"></a>

## UOnlineEngineInterfaceImpl::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 45 · function

```
void UOnlineEngineInterfaceImpl::PostInitProperties()
```

AST · строки 45–49

```
47 Вызывает Super::PostInitProperties()
48 Вызывает InitCompatibilityInterface()
```

<a id="sym-558719"></a>

## UOnlineEngineInterfaceImpl::IsLoaded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 51 · function

```
bool UOnlineEngineInterfaceImpl::IsLoaded(FName OnlineIdentifier)
```

Возвращает результат IOnlineSubsystem::IsLoaded с аргументами OnlineIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает IOnlineSubsystem::IsLoaded(OnlineIdentifier)
```

<a id="sym-558720"></a>

## UOnlineEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 56 · function

```
FName UOnlineEngineInterfaceImpl::GetOnlineIdentifier(FWorldContext & WorldContext)
```

AST · строки 56–64

```
58 Объявляет — IOnlineSubsystemUtils* Utils = Online::GetUtils();
59 Если (Utils)
61   Возвращает Utils->GetOnlineIdentifier(WorldContext)
63 Возвращает NAME_None
```

<a id="sym-558721"></a>

## UOnlineEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 66 · function

```
FName UOnlineEngineInterfaceImpl::GetOnlineIdentifier(UWorld * World)
```

AST · строки 66–75

```
68 Объявляет — IOnlineSubsystemUtils* Utils = Online::GetUtils();
69 Если (Utils)
71   Возвращает Utils->GetOnlineIdentifier(World)
74 Возвращает NAME_None
```

<a id="sym-558722"></a>

## UOnlineEngineInterfaceImpl::DoesInstanceExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 77 · function

```
bool UOnlineEngineInterfaceImpl::DoesInstanceExist(FName OnlineIdentifier)
```

Возвращает результат IOnlineSubsystem::DoesInstanceExist с аргументами OnlineIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает IOnlineSubsystem::DoesInstanceExist(OnlineIdentifier)
```

<a id="sym-558723"></a>

## UOnlineEngineInterfaceImpl::ShutdownOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 82 · function

```
void UOnlineEngineInterfaceImpl::ShutdownOnlineSubsystem(FName OnlineIdentifier)
```

AST · строки 82–95

```
84 Если (UOnlineEngineInterface* CompatibilityInterface = OnlineServicesCompatibilityInterface.Get())
86   Объявляет — FName CompatibilityOnlineIdentifier = UOnlineEngineInterfaceImplPrivate::ConvertToCompatibilityOnlineIdentifier(OnlineIdentifier);
87   Вызывает CompatibilityInterface->ShutdownOnlineSubsystem(CompatibilityOnlineIdentifier)
90 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get(OnlineIdentifier);
91 Если (OnlineSub)
93   Вызывает OnlineSub->Shutdown()
```

<a id="sym-558724"></a>

## UOnlineEngineInterfaceImpl::DestroyOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 97 · function

```
void UOnlineEngineInterfaceImpl::DestroyOnlineSubsystem(FName OnlineIdentifier)
```

AST · строки 97–106

```
99 Если (UOnlineEngineInterface* CompatibilityInterface = OnlineServicesCompatibilityInterface.Get())
101   Объявляет — FName CompatibilityOnlineIdentifier = UOnlineEngineInterfaceImplPrivate::ConvertToCompatibilityOnlineIdentifier(OnlineIdentifier);
102   Вызывает CompatibilityInterface->DestroyOnlineSubsystem(CompatibilityOnlineIdentifier)
105 Вызывает IOnlineSubsystem::Destroy(OnlineIdentifier)
```

<a id="sym-558725"></a>

## UOnlineEngineInterfaceImpl::GetDefaultOnlineSubsystemName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 108 · function

```
FName UOnlineEngineInterfaceImpl::GetDefaultOnlineSubsystemName() const
```

AST · строки 108–114

```
112 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
113 Возвращает OnlineSub ? OnlineSub->GetSubsystemName() : NAME_None
```

<a id="sym-558726"></a>

## UOnlineEngineInterfaceImpl::IsCompatibleUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 116 · function

```
bool UOnlineEngineInterfaceImpl::IsCompatibleUniqueNetId(const FUniqueNetIdWrapper & InUniqueNetId) const
```

AST · строки 116–119

```
118 Возвращает InUniqueNetId.IsV1() && (InUniqueNetId.GetType() == GetDefaultOnlineSubsystemName() || CompatibleUniqueNetIdTypes.Contains(InUniqueNetId.GetType()))
```

<a id="sym-558727"></a>

## UOnlineEngineInterfaceImpl::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 121 · function

```
uint8 UOnlineEngineInterfaceImpl::GetReplicationHashForSubsystem(FName InSubsystemName) const
```

AST · строки 121–124

```
123 Возвращает Online::GetUtils()->GetReplicationHashForSubsystem(InSubsystemName)
```

<a id="sym-558728"></a>

## UOnlineEngineInterfaceImpl::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 126 · function

```
FName UOnlineEngineInterfaceImpl::GetSubsystemFromReplicationHash(uint8 InHash) const
```

AST · строки 126–129

```
128 Возвращает Online::GetUtils()->GetSubsystemFromReplicationHash(InHash)
```

<a id="sym-558729"></a>

## UOnlineEngineInterfaceImpl::GetDedicatedServerSubsystemNameForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 131 · function

```
FName UOnlineEngineInterfaceImpl::GetDedicatedServerSubsystemNameForSubsystem(const FName Subsystem) const
```

AST · строки 131–149

```
143 Если (Subsystem == PS4_SUBSYSTEM)
145   Возвращает PS4SERVER_SUBSYSTEM
148 Возвращает NAME_None
```

<a id="sym-558730"></a>

## UOnlineEngineInterfaceImpl::CreateUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 151 · function

```
FUniqueNetIdWrapper UOnlineEngineInterfaceImpl::CreateUniquePlayerIdWrapper(const FString & Str,FName Type)
```

AST · строки 151–183

```
154 Объявляет — FUniqueNetIdPtr UniqueId = nullptr;
156 Объявляет — const FName* MappedUniqueNetIdType = MappedUniqueNetIdTypes.Find(Type);
158 Объявляет — bool bIsPrimaryLoaded = IsLoaded(Type);
159 Объявляет — bool bIsMappedUniqueNetIdTypeLoaded = (MappedUniqueNetIdType != nullptr ? IsLoaded(*MappedUniqueNetIdType) : false);
161 Если (bIsPrimaryLoaded || bIsMappedUniqueNetIdTypeLoaded)
164   Объявляет — UWorld* World = nullptr;
165   Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World, bIsMappedUniqueNetIdTypeLoaded ? *MappedUniqueNetIdType : Type);
166   Если (IdentityInt.IsValid())
168     Записывает в UniqueId значение IdentityInt->CreateUniquePlayerId(Str)
172 Если (!UniqueId.IsValid())
174   Если (IOnlineSubsystemUtils* Utils = Online::GetUtils())
179     Записывает в UniqueId значение Utils->CreateForeignUniqueNetId(Str, Type)
182 Возвращает UniqueId
```

<a id="sym-558731"></a>

## UOnlineEngineInterfaceImpl::GetUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 185 · function

```
FUniqueNetIdWrapper UOnlineEngineInterfaceImpl::GetUniquePlayerIdWrapper(UWorld * World,int32 LocalUserNum,FName Type)
```

AST · строки 185–196

```
187 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World, Type);
188 Если (IdentityInt.IsValid())
190   Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
191   Возвращает UniqueId
194 Вызывает UE_LOG_ONLINE(Verbose, TEXT("GetUniquePlayerId() returning null, can't find OSS of type %s"), *Type.ToString())
195 Возвращает FUniqueNetIdWrapper()
```

<a id="sym-558732"></a>

## UOnlineEngineInterfaceImpl::GetPlayerNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 198 · function

```
FString UOnlineEngineInterfaceImpl::GetPlayerNickname(UWorld * World,const FUniqueNetIdWrapper & UniqueId)
```

AST · строки 198–209

```
200 Вызывает check(UniqueId.IsValid() && UniqueId.IsV1())
201 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World, UniqueId.GetType());
202 Если (IdentityInt.IsValid())
204   Возвращает IdentityInt->GetPlayerNickname(*UniqueId)
207 Объявляет — static FString InvalidName(TEXT("InvalidOSSUser"));
208 Возвращает InvalidName
```

<a id="sym-558733"></a>

## UOnlineEngineInterfaceImpl::GetPlayerPlatformNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 211 · function

```
bool UOnlineEngineInterfaceImpl::GetPlayerPlatformNickname(UWorld * World,int32 LocalUserNum,FString & OutNickname)
```

AST · строки 211–227

```
213 Объявляет — IOnlineSubsystem* PlatformSubsystem = IOnlineSubsystem::GetByPlatform(false);
214 Если (PlatformSubsystem)
216   Объявляет — IOnlineIdentityPtr OnlineIdentityInt = PlatformSubsystem->GetIdentityInterface();
217   Если (OnlineIdentityInt.IsValid())
219     Записывает в OutNickname значение OnlineIdentityInt->GetPlayerNickname(LocalUserNum)
220     Если (!OutNickname.IsEmpty())
222       Возвращает true
226 Возвращает false
```

<a id="sym-558734"></a>

## UOnlineEngineInterfaceImpl::AutoLogin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 229 · function

```
bool UOnlineEngineInterfaceImpl::AutoLogin(UWorld * World,int32 LocalUserNum,const FOnlineAutoLoginComplete & InCompletionDelegate)
```

AST · строки 229–246

```
231 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World);
232 Если (IdentityInt.IsValid())
234   Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
236   Записывает в OnLoginCompleteDelegateHandle значение IdentityInt->AddOnLoginCompleteDelegate_Handle(LocalUserNum, FOnLoginCompleteDelegate::CreateUObject(this, &ThisClass::OnAutoLoginComplete, OnlineIdentifier, InCompletionDelegate))
237   Если (IdentityInt->AutoLogin(LocalUserNum))
240     Возвращает true
245 Возвращает false
```

<a id="sym-558735"></a>

## UOnlineEngineInterfaceImpl::OnAutoLoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 248 · function

```
void UOnlineEngineInterfaceImpl::OnAutoLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FName OnlineIdentifier,FOnlineAutoLoginComplete InCompletionDelegate)
```

AST · строки 248–257

```
250 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(OnlineIdentifier);
251 Если (IdentityInt.IsValid())
253   Вызывает IdentityInt->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, OnLoginCompleteDelegateHandle)
256 Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, Error)
```

<a id="sym-558736"></a>

## UOnlineEngineInterfaceImpl::IsLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 259 · function

```
bool UOnlineEngineInterfaceImpl::IsLoggedIn(UWorld * World,int32 LocalUserNum)
```

AST · строки 259–268

```
261 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World);
262 Если (IdentityInt.IsValid())
264   Возвращает (IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
267 Возвращает false
```

<a id="sym-558737"></a>

## UOnlineEngineInterfaceImpl::StartSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 270 · function

```
void UOnlineEngineInterfaceImpl::StartSession(UWorld * World,FName SessionName,FOnlineSessionStartComplete & InCompletionDelegate)
```

AST · строки 270–294

```
272 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
273 Если (SessionInt.IsValid())
275   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
276   Если (Session && (Session->SessionState == EOnlineSessionState::Pending || Session->SessionState == EOnlineSessionState::Ended))
278     Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
280     Объявляет — FDelegateHandle StartSessionCompleteHandle = SessionInt->AddOnStartSessionCompleteDelegate_Handle(FOnStartSessionCompleteDelegate::CreateUObject(this, &ThisClass::OnStartSessionComplete, OnlineIdentifier, InCompletionDelegate));
281     Вызывает OnStartSessionCompleteDelegateHandles.Add(OnlineIdentifier, StartSessionCompleteHandle)
283     Вызывает SessionInt->StartSession(SessionName)
285   Иначе
287     Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
290 Иначе
292   Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-558738"></a>

## UOnlineEngineInterfaceImpl::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 296 · function

```
void UOnlineEngineInterfaceImpl::OnStartSessionComplete(FName SessionName,bool bWasSuccessful,FName OnlineIdentifier,FOnlineSessionStartComplete CompletionDelegate)
```

AST · строки 296–310

```
298 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(OnlineIdentifier);
299 Если (SessionInt.IsValid())
302   Объявляет — FDelegateHandle* DelegateHandle = OnStartSessionCompleteDelegateHandles.Find(OnlineIdentifier);
303   Если (DelegateHandle)
305     Вызывает SessionInt->ClearOnStartSessionCompleteDelegate_Handle(*DelegateHandle)
309 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
```

<a id="sym-558739"></a>

## UOnlineEngineInterfaceImpl::EndSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 312 · function

```
void UOnlineEngineInterfaceImpl::EndSession(UWorld * World,FName SessionName,FOnlineSessionEndComplete & InCompletionDelegate)
```

AST · строки 312–328

```
314 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
315 Если (SessionInt.IsValid())
317   Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
319   Объявляет — FDelegateHandle EndSessionCompleteHandle = SessionInt->AddOnEndSessionCompleteDelegate_Handle(FOnEndSessionCompleteDelegate::CreateUObject(this, &ThisClass::OnEndSessionComplete, OnlineIdentifier, InCompletionDelegate));
320   Вызывает OnEndSessionCompleteDelegateHandles.Add(OnlineIdentifier, EndSessionCompleteHandle)
322   Вызывает SessionInt->EndSession(SessionName)
324 Иначе
326   Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-558740"></a>

## UOnlineEngineInterfaceImpl::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 330 · function

```
void UOnlineEngineInterfaceImpl::OnEndSessionComplete(FName SessionName,bool bWasSuccessful,FName OnlineIdentifier,FOnlineSessionEndComplete CompletionDelegate)
```

AST · строки 330–343

```
332 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(OnlineIdentifier);
333 Если (SessionInt.IsValid())
335   Объявляет — FDelegateHandle* DelegateHandle = OnEndSessionCompleteDelegateHandles.Find(OnlineIdentifier);
336   Если (DelegateHandle)
338     Вызывает SessionInt->ClearOnEndSessionCompleteDelegate_Handle(*DelegateHandle)
342 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
```

<a id="sym-558741"></a>

## UOnlineEngineInterfaceImpl::DoesSessionExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 345 · function

```
bool UOnlineEngineInterfaceImpl::DoesSessionExist(UWorld * World,FName SessionName)
```

AST · строки 345–355

```
347 Объявляет — FOnlineSessionSettings* SessionSettings = nullptr;
348 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
349 Если (SessionInt.IsValid())
351   Записывает в SessionSettings значение SessionInt->GetSessionSettings(SessionName)
354 Возвращает SessionSettings != nullptr
```

<a id="sym-558742"></a>

## UOnlineEngineInterfaceImpl::GetSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 357 · function

```
bool UOnlineEngineInterfaceImpl::GetSessionJoinability(UWorld * World,FName SessionName,FJoinabilitySettings & OutSettings)
```

AST · строки 357–377

```
359 Объявляет — bool bValidData = false;
361 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
362 Если (SessionInt.IsValid())
364   Объявляет — FOnlineSessionSettings* SessionSettings = SessionInt->GetSessionSettings(SessionName);
365   Если (SessionSettings)
367     Записывает в OutSettings.SessionName значение SessionName
368     Записывает в OutSettings.bPublicSearchable значение SessionSettings->bShouldAdvertise
369     Записывает в OutSettings.bAllowInvites значение SessionSettings->bAllowInvites
370     Записывает в OutSettings.bJoinViaPresence значение SessionSettings->bAllowJoinViaPresence
371     Записывает в OutSettings.bJoinViaPresenceFriendsOnly значение SessionSettings->bAllowJoinViaPresenceFriendsOnly
372     Записывает в bValidData значение true
376 Возвращает bValidData
```

<a id="sym-558743"></a>

## UOnlineEngineInterfaceImpl::UpdateSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 379 · function

```
void UOnlineEngineInterfaceImpl::UpdateSessionJoinability(UWorld * World,FName SessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

AST · строки 379–394

```
381 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
382 Если (SessionInt.IsValid())
384   Объявляет — FOnlineSessionSettings* SessionSettings = SessionInt->GetSessionSettings(SessionName);
385   Если (SessionSettings != nullptr)
387     Записывает в SessionSettings->bShouldAdvertise значение bPublicSearchable
388     Записывает в SessionSettings->bAllowInvites значение bAllowInvites
389     Записывает в SessionSettings->bAllowJoinViaPresence значение bJoinViaPresence && !bJoinViaPresenceFriendsOnly
390     Записывает в SessionSettings->bAllowJoinViaPresenceFriendsOnly значение bJoinViaPresenceFriendsOnly
391     Вызывает SessionInt->UpdateSession(SessionName, *SessionSettings, true)
```

<a id="sym-558744"></a>

## UOnlineEngineInterfaceImpl::RegisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 396 · function

```
void UOnlineEngineInterfaceImpl::RegisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId,bool bWasInvited)
```

AST · строки 396–404

```
398 Вызывает check(UniqueId.IsValid() && UniqueId.IsV1())
399 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
400 Если (SessionInt.IsValid() && UniqueId.IsValid())
402   Вызывает SessionInt->RegisterPlayer(SessionName, *UniqueId, bWasInvited)
```

<a id="sym-558745"></a>

## UOnlineEngineInterfaceImpl::UnregisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 406 · function

```
void UOnlineEngineInterfaceImpl::UnregisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId)
```

AST · строки 406–414

```
408 Вызывает check(UniqueId.IsValid() && UniqueId.IsV1())
409 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
410 Если (SessionInt.IsValid())
412   Вызывает SessionInt->UnregisterPlayer(SessionName, *UniqueId)
```

<a id="sym-558746"></a>

## UOnlineEngineInterfaceImpl::UnregisterPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 416 · function

```
void UOnlineEngineInterfaceImpl::UnregisterPlayers(UWorld * World,FName SessionName,const TArray<FUniqueNetIdWrapper> & Players)
```

AST · строки 416–429

```
418 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
419 Если (SessionInt.IsValid())
421   Объявляет — TArray<FUniqueNetIdRef> PlayerIdsAsRefs;
422   Перебор — for (const FUniqueNetIdWrapper& PlayerId : Players)
424     Вызывает check(PlayerId.IsValid() && PlayerId.IsV1())
425     Вызывает PlayerIdsAsRefs.Emplace(PlayerId.GetV1().ToSharedRef())
427   Вызывает SessionInt->UnregisterPlayers(SessionName, PlayerIdsAsRefs)
```

<a id="sym-558747"></a>

## UOnlineEngineInterfaceImpl::GetResolvedConnectString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 431 · function

```
bool UOnlineEngineInterfaceImpl::GetResolvedConnectString(UWorld * World,FName SessionName,FString & URL)
```

AST · строки 431–440

```
433 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
434 Если (SessionInt.IsValid() && SessionInt->GetResolvedConnectString(SessionName, URL))
436   Возвращает true
439 Возвращает false
```

<a id="sym-558748"></a>

## UOnlineEngineInterfaceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 442 · function

```
TSharedPtr<FVoicePacket> UOnlineEngineInterfaceImpl::GetLocalPacket(UWorld * World,uint8 LocalUserNum)
```

AST · строки 442–452

```
444 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
445 Если (VoiceInt.IsValid())
447   Объявляет — TSharedPtr<FVoicePacket> LocalPacket = VoiceInt->GetLocalPacket(LocalUserNum);
448   Возвращает LocalPacket
451 Возвращает nullptr
```

<a id="sym-558749"></a>

## UOnlineEngineInterfaceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 454 · function

```
TSharedPtr<FVoicePacket> UOnlineEngineInterfaceImpl::SerializeRemotePacket(UWorld * World,const UNetConnection * const RemoteConnection,FArchive & Ar)
```

AST · строки 454–473

```
456 Объявляет — FName VoiceSubsystemName = VoiceSubsystemNameOverride;
457 Если (RemoteConnection && RemoteConnection->Driver && RemoteConnection->Driver->GetNetMode() == NM_DedicatedServer)
459   Объявляет — FName DedicatedVoiceSubsystemName = GetDedicatedServerSubsystemNameForSubsystem(RemoteConnection->GetPlayerOnlinePlatformName());
461   Если (DedicatedVoiceSubsystemName != NAME_None)
463     Записывает в VoiceSubsystemName значение DedicatedVoiceSubsystemName
467 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemName);
468 Если (VoiceInt.IsValid())
470   Возвращает VoiceInt->SerializeRemotePacket(Ar)
472 Возвращает nullptr
```

<a id="sym-558750"></a>

## UOnlineEngineInterfaceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 475 · function

```
void UOnlineEngineInterfaceImpl::StartNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 475–482

```
477 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
478 Если (VoiceInt.IsValid())
480   Вызывает VoiceInt->StartNetworkedVoice(LocalUserNum)
```

<a id="sym-558751"></a>

## UOnlineEngineInterfaceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 484 · function

```
void UOnlineEngineInterfaceImpl::StopNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 484–491

```
486 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
487 Если (VoiceInt.IsValid())
489   Вызывает VoiceInt->StopNetworkedVoice(LocalUserNum)
```

<a id="sym-558752"></a>

## UOnlineEngineInterfaceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 493 · function

```
void UOnlineEngineInterfaceImpl::ClearVoicePackets(UWorld * World)
```

AST · строки 493–500

```
495 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
496 Если (VoiceInt.IsValid())
498   Вызывает VoiceInt->ClearVoicePackets()
```

<a id="sym-558753"></a>

## UOnlineEngineInterfaceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 502 · function

```
bool UOnlineEngineInterfaceImpl::MuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

AST · строки 502–511

```
504 Вызывает check(PlayerId.IsValid() && PlayerId.IsV1())
505 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
506 Если (VoiceInt.IsValid())
508   Возвращает VoiceInt->MuteRemoteTalker(LocalUserNum, *PlayerId, bIsSystemWide)
510 Возвращает false
```

<a id="sym-558754"></a>

## UOnlineEngineInterfaceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 513 · function

```
bool UOnlineEngineInterfaceImpl::UnmuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

AST · строки 513–522

```
515 Вызывает check(PlayerId.IsValid() && PlayerId.IsV1())
516 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
517 Если (VoiceInt.IsValid())
519   Возвращает VoiceInt->UnmuteRemoteTalker(LocalUserNum, *PlayerId, bIsSystemWide)
521 Возвращает false
```

<a id="sym-558755"></a>

## UOnlineEngineInterfaceImpl::GetNumLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 524 · function

```
int32 UOnlineEngineInterfaceImpl::GetNumLocalTalkers(UWorld * World)
```

AST · строки 524–533

```
526 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World, VoiceSubsystemNameOverride);
527 Если (VoiceInt.IsValid())
529   Возвращает VoiceInt->GetNumLocalTalkers()
532 Возвращает 0
```

<a id="sym-558756"></a>

## UOnlineEngineInterfaceImpl::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 535 · function

```
void UOnlineEngineInterfaceImpl::ShowLeaderboardUI(UWorld * World,const FString & CategoryName)
```

AST · строки 535–542

```
537 Объявляет — IOnlineExternalUIPtr ExternalUI = Online::GetExternalUIInterface(World);
538 Если (ExternalUI.IsValid())
540   Вызывает ExternalUI->ShowLeaderboardUI(CategoryName)
```

<a id="sym-558757"></a>

## UOnlineEngineInterfaceImpl::ShowAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 544 · function

```
void UOnlineEngineInterfaceImpl::ShowAchievementsUI(UWorld * World,int32 LocalUserNum)
```

AST · строки 544–551

```
546 Объявляет — IOnlineExternalUIPtr ExternalUI = Online::GetExternalUIInterface(World);
547 Если (ExternalUI.IsValid())
549   Вызывает ExternalUI->ShowAchievementsUI(LocalUserNum)
```

<a id="sym-558758"></a>

## UOnlineEngineInterfaceImpl::ShowWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 554 · function

```
void UOnlineEngineInterfaceImpl::ShowWebURL(const FString & CurrentURL,const UOnlineEngineInterface::FShowWebUrlParams & ShowParams,const FOnlineShowWebUrlClosed & CompletionDelegate)
```

AST · строки 554–575

```
556 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
557 Если (OnlineSub)
559   Объявляет — IOnlineExternalUIPtr ExternalUI = OnlineSub->GetExternalUIInterface();
560   Если (ExternalUI.IsValid())
562     Объявляет — ::FShowWebUrlParams Params;
563     Записывает в Params.bEmbedded значение ShowParams.bEmbedded
564     Записывает в Params.bShowBackground значение ShowParams.bShowBackground
565     Записывает в Params.bShowCloseButton значение ShowParams.bShowCloseButton
566     Записывает в Params.bHideCursor значение ShowParams.bHideCursor
567     Записывает в Params.OffsetX значение ShowParams.OffsetX
568     Записывает в Params.OffsetY значение ShowParams.OffsetY
569     Записывает в Params.SizeX значение ShowParams.SizeX
570     Записывает в Params.SizeY значение ShowParams.SizeY
572     Вызывает ExternalUI->ShowWebURL(CurrentURL, Params, CompletionDelegate)
```

<a id="sym-558759"></a>

## UOnlineEngineInterfaceImpl::CloseWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 577 · function

```
bool UOnlineEngineInterfaceImpl::CloseWebURL()
```

AST · строки 577–590

```
579 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
580 Если (OnlineSub)
582   Объявляет — IOnlineExternalUIPtr ExternalUI = OnlineSub->GetExternalUIInterface();
583   Если (ExternalUI.IsValid())
585     Возвращает ExternalUI->CloseWebURL()
589 Возвращает false
```

<a id="sym-558760"></a>

## UOnlineEngineInterfaceImpl::BindToExternalUIOpening

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 593 · function

```
void UOnlineEngineInterfaceImpl::BindToExternalUIOpening(const FOnlineExternalUIChanged & Delegate)
```

AST · строки 593–607

```
595 Объявляет — IOnlineSubsystemUtils* Utils = Online::GetUtils();
596 Если (Utils)
598   Объявляет — FOnExternalUIChangeDelegate OnExternalUIChangeDelegate;
599   Вызывает OnExternalUIChangeDelegate.BindUObject(this, &ThisClass::OnExternalUIChange, Delegate)
600   Вызывает Utils->SetEngineExternalUIBinding(OnExternalUIChangeDelegate)
603 Если (UOnlineEngineInterface* CompatibilityInterface = OnlineServicesCompatibilityInterface.Get())
605   Вызывает CompatibilityInterface->BindToExternalUIOpening(Delegate)
```

<a id="sym-558761"></a>

## UOnlineEngineInterfaceImpl::OnExternalUIChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 609 · function

```
void UOnlineEngineInterfaceImpl::OnExternalUIChange(bool bInIsOpening,FOnlineExternalUIChanged Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами bInIsOpening. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает Delegate.ExecuteIfBound(bInIsOpening)
```

<a id="sym-558762"></a>

## UOnlineEngineInterfaceImpl::DumpSessionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 614 · function

```
void UOnlineEngineInterfaceImpl::DumpSessionState(UWorld * World)
```

AST · строки 614–621

```
616 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
617 Если (SessionInt.IsValid())
619   Вызывает SessionInt->DumpSessionState()
```

<a id="sym-558763"></a>

## UOnlineEngineInterfaceImpl::DumpPartyState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 623 · function

```
void UOnlineEngineInterfaceImpl::DumpPartyState(UWorld * World)
```

AST · строки 623–630

```
625 Объявляет — IOnlinePartyPtr PartyInt = Online::GetPartyInterface(World);
626 Если (PartyInt.IsValid())
628   Вызывает PartyInt->DumpPartyState()
```

<a id="sym-558764"></a>

## UOnlineEngineInterfaceImpl::DumpVoiceState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 632 · function

```
void UOnlineEngineInterfaceImpl::DumpVoiceState(UWorld * World)
```

AST · строки 632–639

```
634 Объявляет — IOnlineVoicePtr VoiceInt = Online::GetVoiceInterface(World);
635 Если (VoiceInt.IsValid())
637   Вызывает UE_LOG_ONLINE(Verbose, TEXT("\n%s"), *VoiceInt->GetVoiceDebugState())
```

<a id="sym-558765"></a>

## UOnlineEngineInterfaceImpl::DumpChatState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 641 · function

```
void UOnlineEngineInterfaceImpl::DumpChatState(UWorld * World)
```

AST · строки 641–648

```
643 Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(World);
644 Если (ChatInt.IsValid())
646   Вызывает ChatInt->DumpChatState()
```

<a id="sym-558766"></a>

## UOnlineEngineInterfaceImpl::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 651 · function

```
bool UOnlineEngineInterfaceImpl::SupportsOnlinePIE()
```

AST · строки 651–654

```
653 Возвращает Online::GetUtils()->SupportsOnlinePIE()
```

<a id="sym-558767"></a>

## UOnlineEngineInterfaceImpl::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 656 · function

```
void UOnlineEngineInterfaceImpl::SetShouldTryOnlinePIE(bool bShouldTry)
```

AST · строки 656–659

```
658 Вызывает Online::GetUtils()->SetShouldTryOnlinePIE(bShouldTry)
```

<a id="sym-558768"></a>

## UOnlineEngineInterfaceImpl::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 661 · function

```
int32 UOnlineEngineInterfaceImpl::GetNumPIELogins()
```

AST · строки 661–664

```
663 Возвращает Online::GetUtils()->GetNumPIELogins()
```

<a id="sym-558769"></a>

## UOnlineEngineInterfaceImpl::GetPIELoginCommandLineArgs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 666 · function

```
FString UOnlineEngineInterfaceImpl::GetPIELoginCommandLineArgs(int32 Index)
```

AST · строки 666–675

```
668 Объявляет — TArray<FOnlineAccountCredentials> Logins;
669 Вызывает Online::GetUtils()->GetPIELogins(Logins)
670 Если (Logins.IsValidIndex(Index))
672   Возвращает FString::Printf(TEXT(" -AUTH_TYPE=%s -AUTH_LOGIN=%s -AUTH_PASSWORD=%s"), *Logins[Index].Type, *Logins[Index].Id, *Logins[Index].Token)
674 Возвращает TEXT("")
```

<a id="sym-558770"></a>

## UOnlineEngineInterfaceImpl::SetForceDedicated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 677 · function

```
void UOnlineEngineInterfaceImpl::SetForceDedicated(FName OnlineIdentifier,bool bForce)
```

AST · строки 677–684

```
679 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get(OnlineIdentifier);
680 Если (OnlineSub)
682   Вызывает OnlineSub->SetForceDedicated(bForce)
```

<a id="sym-558771"></a>

## UOnlineEngineInterfaceImpl::LoginPIEInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 686 · function

```
void UOnlineEngineInterfaceImpl::LoginPIEInstance(FName OnlineIdentifier,int32 LocalUserNum,int32 PIELoginNum,FOnPIELoginComplete & CompletionDelegate)
```

AST · строки 686–721

```
688 Объявляет — FString ErrorStr;
689 Если (SupportsOnlinePIE())
691   Объявляет — TArray<FOnlineAccountCredentials> PIELogins;
692   Вызывает Online::GetUtils()->GetPIELogins(PIELogins)
693   Если (PIELogins.IsValidIndex(PIELoginNum))
695     Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(OnlineIdentifier);
696     Если (IdentityInt.IsValid())
698       Объявляет — FDelegateHandle DelegateHandle = IdentityInt->AddOnLoginCompleteDelegate_Handle(LocalUserNum, FOnLoginCompleteDelegate::CreateUObject(this, &ThisClass::OnPIELoginComplete, OnlineIdentifier, CompletionDelegate));
699       Вызывает OnLoginPIECompleteDelegateHandlesForPIEInstances.Add(OnlineIdentifier, DelegateHandle)
700       Вызывает IdentityInt->Login(LocalUserNum, PIELogins[PIELoginNum])
702     Иначе
704       Записывает в ErrorStr значение TEXT("No identify interface to login")
707   Иначе
709     Записывает в ErrorStr значение FString::Printf(TEXT("Invalid credential index for PIE login. Index: %d NumLogins: %d"), PIELoginNum, PIELogins.Num())
712 Иначе
714   Записывает в ErrorStr значение TEXT("PIE login not supported")
717 Если (!ErrorStr.IsEmpty())
719   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false, ErrorStr)
```

<a id="sym-558772"></a>

## UOnlineEngineInterfaceImpl::OnPIELoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 723 · function

```
void UOnlineEngineInterfaceImpl::OnPIELoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FName OnlineIdentifier,FOnlineAutoLoginComplete InCompletionDelegate)
```

AST · строки 723–736

```
725 Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(OnlineIdentifier);
728 Объявляет — FDelegateHandle* DelegateHandle = OnLoginPIECompleteDelegateHandlesForPIEInstances.Find(OnlineIdentifier);
729 Если (DelegateHandle)
731   Вызывает IdentityInt->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
732   Вызывает OnLoginPIECompleteDelegateHandlesForPIEInstances.Remove(OnlineIdentifier)
735 Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, Error)
```

<a id="sym-558773"></a>

## UOnlineEngineInterfaceImpl::PIEEndCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 738 · function

```
void UOnlineEngineInterfaceImpl::PIEEndCleanup(FName OnlineIdentifier)
```

AST · строки 738–746

```
740 Объявляет — IOnlineSubsystem* Subsystem = IOnlineSubsystem::Get(OnlineIdentifier);
742 Если (FOnlineSubsystemImpl* SubsystemImpl = StaticCast<FOnlineSubsystemImpl*>(Subsystem))
744   Вызывает SubsystemImpl->PIEEndCleanup()
```

<a id="sym-558774"></a>

## UOnlineEngineInterfaceImpl::InitCompatibilityInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.cpp, строка 750 · function

```
void UOnlineEngineInterfaceImpl::InitCompatibilityInterface()
```

AST · строки 750–760

```
752 Если (bOnlineServicesCompatibilityEnabled)
754   Объявляет — const UClass* OnlineEngineInterfaceClass = StaticLoadClass(UOnlineEngineInterface::StaticClass(), NULL, TEXT("/Script/OnlineSubsystemUtils.OnlineServicesEngineInterfaceImpl"), NULL, LOAD_Quiet, NULL);
755   Вызывает check(OnlineEngineInterfaceClass)
757   Записывает в OnlineServicesCompatibilityInterface значение NewObject<UOnlineEngineInterface>(GetTransientPackage(), OnlineEngineInterfaceClass)
758   Вызывает check(OnlineServicesCompatibilityInterface)
```

<a id="sym-558775"></a>

## UOnlineEngineInterfaceImpl::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 23 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::PostInitProperties()
```

[Разбор связанной реализации](symbols-0559.md#sym-558718)

<a id="sym-558776"></a>

## UOnlineEngineInterfaceImpl::IsLoaded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 30 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::IsLoaded(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558719)

<a id="sym-558777"></a>

## UOnlineEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 31 · prototype

```
UE_API FName UOnlineEngineInterfaceImpl::GetOnlineIdentifier(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0559.md#sym-558720)

<a id="sym-558778"></a>

## UOnlineEngineInterfaceImpl::DoesInstanceExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 32 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::DoesInstanceExist(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558722)

<a id="sym-558779"></a>

## UOnlineEngineInterfaceImpl::ShutdownOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 35 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::ShutdownOnlineSubsystem(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558723)

Комментарий исходника

```
NOTE: In OSSv1 it only shuts down the default type of subsystem instance corresponding to the identifier
```

<a id="sym-558780"></a>

## UOnlineEngineInterfaceImpl::DestroyOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 36 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::DestroyOnlineSubsystem(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558724)

<a id="sym-558781"></a>

## UOnlineEngineInterfaceImpl::GetDefaultOnlineSubsystemName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 37 · prototype

```
UE_API FName UOnlineEngineInterfaceImpl::GetDefaultOnlineSubsystemName() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558725)

<a id="sym-558782"></a>

## UOnlineEngineInterfaceImpl::IsCompatibleUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 38 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::IsCompatibleUniqueNetId(const FUniqueNetIdWrapper & InUniqueNetId) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558726)

<a id="sym-558783"></a>

## UOnlineEngineInterfaceImpl::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 43 · prototype

```
UE_API uint8 UOnlineEngineInterfaceImpl::GetReplicationHashForSubsystem(FName InSubsystemName) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558727)

Комментарий исходника

```
Utils
```

<a id="sym-558784"></a>

## UOnlineEngineInterfaceImpl::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 44 · prototype

```
UE_API FName UOnlineEngineInterfaceImpl::GetSubsystemFromReplicationHash(uint8 InHash) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558728)

<a id="sym-558785"></a>

## UOnlineEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 60 · prototype

```
FName UOnlineEngineInterfaceImpl::GetOnlineIdentifier(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558721)

Комментарий исходника

```
@return the identifier/context handle associated with a UWorld
```

<a id="sym-558786"></a>

## UOnlineEngineInterfaceImpl::GetDedicatedServerSubsystemNameForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 63 · prototype

```
FName UOnlineEngineInterfaceImpl::GetDedicatedServerSubsystemNameForSubsystem(const FName Subsystem) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558729)

Комментарий исходника

```
Returns the name of a corresponding dedicated server subsystem for the given subsystem, or NAME_None if such a system doesn't exist.
```

<a id="sym-558787"></a>

## UOnlineEngineInterfaceImpl::CreateUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 70 · prototype

```
UE_API FUniqueNetIdWrapper UOnlineEngineInterfaceImpl::CreateUniquePlayerIdWrapper(const FString & Str,FName Type)
```

[Разбор связанной реализации](symbols-0559.md#sym-558730)

<a id="sym-558788"></a>

## UOnlineEngineInterfaceImpl::GetUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 71 · prototype

```
UE_API FUniqueNetIdWrapper UOnlineEngineInterfaceImpl::GetUniquePlayerIdWrapper(UWorld * World,int32 LocalUserNum,FName Type)
```

[Разбор связанной реализации](symbols-0559.md#sym-558731)

<a id="sym-558789"></a>

## UOnlineEngineInterfaceImpl::GetPlayerNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 73 · prototype

```
UE_API FString UOnlineEngineInterfaceImpl::GetPlayerNickname(UWorld * World,const FUniqueNetIdWrapper & UniqueId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558732)

<a id="sym-558790"></a>

## UOnlineEngineInterfaceImpl::GetPlayerPlatformNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 74 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::GetPlayerPlatformNickname(UWorld * World,int32 LocalUserNum,FString & OutNickname)
```

[Разбор связанной реализации](symbols-0559.md#sym-558733)

<a id="sym-558791"></a>

## UOnlineEngineInterfaceImpl::AutoLogin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 76 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::AutoLogin(UWorld * World,int32 LocalUserNum,const FOnlineAutoLoginComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558734)

<a id="sym-558792"></a>

## UOnlineEngineInterfaceImpl::IsLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 77 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::IsLoggedIn(UWorld * World,int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558736)

<a id="sym-558793"></a>

## UOnlineEngineInterfaceImpl::OnAutoLoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 82 · prototype

```
void UOnlineEngineInterfaceImpl::OnAutoLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FName OnlineIdentifier,FOnlineAutoLoginComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558735)

<a id="sym-558794"></a>

## UOnlineEngineInterfaceImpl::StartSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 89 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::StartSession(UWorld * World,FName SessionName,FOnlineSessionStartComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558737)

<a id="sym-558795"></a>

## UOnlineEngineInterfaceImpl::EndSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 90 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::EndSession(UWorld * World,FName SessionName,FOnlineSessionEndComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558739)

<a id="sym-558796"></a>

## UOnlineEngineInterfaceImpl::DoesSessionExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 91 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::DoesSessionExist(UWorld * World,FName SessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558741)

<a id="sym-558797"></a>

## UOnlineEngineInterfaceImpl::GetSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 93 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::GetSessionJoinability(UWorld * World,FName SessionName,FJoinabilitySettings & OutSettings)
```

[Разбор связанной реализации](symbols-0559.md#sym-558742)

<a id="sym-558798"></a>

## UOnlineEngineInterfaceImpl::UpdateSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 94 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::UpdateSessionJoinability(UWorld * World,FName SessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

[Разбор связанной реализации](symbols-0559.md#sym-558743)

<a id="sym-558799"></a>

## UOnlineEngineInterfaceImpl::RegisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 96 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::RegisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0559.md#sym-558744)

<a id="sym-558800"></a>

## UOnlineEngineInterfaceImpl::UnregisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 97 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::UnregisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558745)

<a id="sym-558801"></a>

## UOnlineEngineInterfaceImpl::UnregisterPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 98 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::UnregisterPlayers(UWorld * World,FName SessionName,const TArray<FUniqueNetIdWrapper> & Players)
```

[Разбор связанной реализации](symbols-0559.md#sym-558746)

<a id="sym-558802"></a>

## UOnlineEngineInterfaceImpl::GetResolvedConnectString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 100 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::GetResolvedConnectString(UWorld * World,FName SessionName,FString & URL)
```

[Разбор связанной реализации](symbols-0559.md#sym-558747)

<a id="sym-558803"></a>

## UOnlineEngineInterfaceImpl::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 106 · prototype

```
void UOnlineEngineInterfaceImpl::OnStartSessionComplete(FName SessionName,bool bWasSuccessful,FName OnlineIdentifier,FOnlineSessionStartComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558738)

<a id="sym-558804"></a>

## UOnlineEngineInterfaceImpl::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 110 · prototype

```
void UOnlineEngineInterfaceImpl::OnEndSessionComplete(FName SessionName,bool bWasSuccessful,FName OnlineIdentifier,FOnlineSessionEndComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558740)

<a id="sym-558805"></a>

## UOnlineEngineInterfaceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 117 · prototype

```
UE_API TSharedPtr<FVoicePacket> UOnlineEngineInterfaceImpl::GetLocalPacket(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558748)

<a id="sym-558806"></a>

## UOnlineEngineInterfaceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 118 · prototype

```
UE_API TSharedPtr<FVoicePacket> UOnlineEngineInterfaceImpl::SerializeRemotePacket(UWorld * World,const UNetConnection * const RemoteConnection,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0559.md#sym-558749)

<a id="sym-558807"></a>

## UOnlineEngineInterfaceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 120 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::StartNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558750)

<a id="sym-558808"></a>

## UOnlineEngineInterfaceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 121 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::StopNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558751)

<a id="sym-558809"></a>

## UOnlineEngineInterfaceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 122 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::ClearVoicePackets(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558752)

<a id="sym-558810"></a>

## UOnlineEngineInterfaceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 124 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::MuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0559.md#sym-558753)

<a id="sym-558811"></a>

## UOnlineEngineInterfaceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 125 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::UnmuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0559.md#sym-558754)

<a id="sym-558812"></a>

## UOnlineEngineInterfaceImpl::GetNumLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 127 · prototype

```
UE_API int32 UOnlineEngineInterfaceImpl::GetNumLocalTalkers(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558755)

<a id="sym-558813"></a>

## UOnlineEngineInterfaceImpl::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 134 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::ShowLeaderboardUI(UWorld * World,const FString & CategoryName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558756)

<a id="sym-558814"></a>

## UOnlineEngineInterfaceImpl::ShowAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 135 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::ShowAchievementsUI(UWorld * World,int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558757)

<a id="sym-558815"></a>

## UOnlineEngineInterfaceImpl::BindToExternalUIOpening

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 136 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::BindToExternalUIOpening(const FOnlineExternalUIChanged & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558760)

<a id="sym-558816"></a>

## UOnlineEngineInterfaceImpl::ShowWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 137 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::ShowWebURL(const FString & CurrentURL,const UOnlineEngineInterface::FShowWebUrlParams & ShowParams,const FOnlineShowWebUrlClosed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558758)

<a id="sym-558817"></a>

## UOnlineEngineInterfaceImpl::CloseWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 138 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::CloseWebURL()
```

[Разбор связанной реализации](symbols-0559.md#sym-558759)

<a id="sym-558818"></a>

## UOnlineEngineInterfaceImpl::OnExternalUIChange

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 142 · prototype

```
void UOnlineEngineInterfaceImpl::OnExternalUIChange(bool bInIsOpening,FOnlineExternalUIChanged Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558761)

<a id="sym-558819"></a>

## UOnlineEngineInterfaceImpl::DumpSessionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 149 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::DumpSessionState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558762)

<a id="sym-558820"></a>

## UOnlineEngineInterfaceImpl::DumpPartyState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 150 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::DumpPartyState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558763)

<a id="sym-558821"></a>

## UOnlineEngineInterfaceImpl::DumpVoiceState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 151 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::DumpVoiceState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558764)

<a id="sym-558822"></a>

## UOnlineEngineInterfaceImpl::DumpChatState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 152 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::DumpChatState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558765)

<a id="sym-558823"></a>

## UOnlineEngineInterfaceImpl::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 160 · prototype

```
UE_API bool UOnlineEngineInterfaceImpl::SupportsOnlinePIE()
```

[Разбор связанной реализации](symbols-0559.md#sym-558766)

<a id="sym-558824"></a>

## UOnlineEngineInterfaceImpl::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 161 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::SetShouldTryOnlinePIE(bool bShouldTry)
```

[Разбор связанной реализации](symbols-0559.md#sym-558767)

<a id="sym-558825"></a>

## UOnlineEngineInterfaceImpl::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 162 · prototype

```
UE_API int32 UOnlineEngineInterfaceImpl::GetNumPIELogins()
```

[Разбор связанной реализации](symbols-0559.md#sym-558768)

<a id="sym-558826"></a>

## UOnlineEngineInterfaceImpl::GetPIELoginCommandLineArgs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 163 · prototype

```
UE_API FString UOnlineEngineInterfaceImpl::GetPIELoginCommandLineArgs(int32 Index)
```

[Разбор связанной реализации](symbols-0559.md#sym-558769)

<a id="sym-558827"></a>

## UOnlineEngineInterfaceImpl::SetForceDedicated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 164 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::SetForceDedicated(FName OnlineIdentifier,bool bForce)
```

[Разбор связанной реализации](symbols-0559.md#sym-558770)

<a id="sym-558828"></a>

## UOnlineEngineInterfaceImpl::LoginPIEInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 165 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::LoginPIEInstance(FName OnlineIdentifier,int32 LocalUserNum,int32 PIELoginNum,FOnPIELoginComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558771)

<a id="sym-558829"></a>

## UOnlineEngineInterfaceImpl::PIEEndCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 166 · prototype

```
UE_API void UOnlineEngineInterfaceImpl::PIEEndCleanup(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558773)

<a id="sym-558830"></a>

## UOnlineEngineInterfaceImpl::OnPIELoginComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 173 · prototype

```
void UOnlineEngineInterfaceImpl::OnPIELoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FName OnlineIdentifier,FOnlineAutoLoginComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558772)

<a id="sym-558831"></a>

## UOnlineEngineInterfaceImpl::InitCompatibilityInterface

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineEngineInterfaceImpl.h, строка 176 · prototype

```
void UOnlineEngineInterfaceImpl::InitCompatibilityInterface()
```

[Разбор связанной реализации](symbols-0559.md#sym-558774)

<a id="sym-558832"></a>

## UOnlinePIEConfig::UOnlinePIEConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIEConfig.cpp, строка 7 · function

```
UOnlinePIEConfig::UOnlinePIEConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-558833"></a>

## UOnlinePIEConfig::UOnlinePIEConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIEConfig.h, строка 14 · prototype

```
UOnlinePIEConfig::UOnlinePIEConfig(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0559.md#sym-558832)

<a id="sym-558834"></a>

## FOnlineAccountStoredCredentials::Encrypt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.cpp, строка 11 · function

```
void FOnlineAccountStoredCredentials::Encrypt()
```

AST · строки 11–43

```
13 Если (Token.Len() > 0)
15   Объявляет — TArray<TCHAR, FString::AllocatorType> SrcCharArray = Token.GetCharArray();
16   Объявляет — int32 SrcSize = SrcCharArray.Num() * sizeof(TCHAR);
17   Объявляет — const int64 PaddedEncryptedFileSize = Align(SrcSize + 1, FAES::AESBlockSize);
19   Вызывает TokenBytes.Empty(int32(PaddedEncryptedFileSize))
20   Вызывает TokenBytes.AddUninitialized(int32(PaddedEncryptedFileSize))
23   Вызывает ensure(SrcSize < MAX_uint8)
24   Записывает в TokenBytes[0] значение static_cast<uint8>(SrcSize)
27   Вызывает FMemory::Memcpy(TokenBytes.GetData() + 1, SrcCharArray.GetData(), SrcSize)
30   Объявляет — int32 NumXors = PaddedEncryptedFileSize / sizeof(int32);
31   Объявляет — int32* Password = (int32*)(TokenBytes.GetData());
32   Цикл — for (int32 i = 0; i < NumXors; i++)
34     Записывает в Password[i] значение Password[i] ^ ONLINEPIE_XOR_KEY
39 Иначе
41   Вызывает TokenBytes.Empty()
```

<a id="sym-558835"></a>

## FOnlineAccountStoredCredentials::Decrypt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.cpp, строка 45 · function

```
void FOnlineAccountStoredCredentials::Decrypt()
```

AST · строки 45–87

```
47 Если (TokenBytes.Num() > 0)
49   Объявляет — const int64 PaddedEncryptedFileSize = Align(TokenBytes.Num(), FAES::AESBlockSize);
50   Если (PaddedEncryptedFileSize > 0 && PaddedEncryptedFileSize == TokenBytes.Num())
52     Объявляет — TArray<uint8> TempArray;
53     Вызывает TempArray.Empty(int32(PaddedEncryptedFileSize))
54     Вызывает TempArray.AddUninitialized(int32(PaddedEncryptedFileSize))
55     Вызывает FMemory::Memcpy(TempArray.GetData(), TokenBytes.GetData(), PaddedEncryptedFileSize)
58     Объявляет — int32 NumXors = PaddedEncryptedFileSize / sizeof(int32);
59     Объявляет — int32* TempArrayPtr = (int32*)(TempArray.GetData());
60     Цикл — for (int32 i = 0; i < NumXors; i++)
62       Записывает в TempArrayPtr[i] значение TempArrayPtr[i] ^ ONLINEPIE_XOR_KEY
68     Объявляет — int32 PasswordDataSize = TempArray[0];
69     Объявляет — int32 PasswordLength = PasswordDataSize / sizeof(TCHAR);
70     Объявляет — TCHAR* Password = (TCHAR*)(TempArray.GetData() + 1);
71     Если (PasswordDataSize < TempArray.Num() && Password[PasswordLength - 1] == '\0')
74       Записывает в Token значение FString(Password)
76     Иначе
78       Вызывает Token.Empty()
79       Вызывает TokenBytes.Empty()
83 Иначе
85   Вызывает Token.Empty()
```

<a id="sym-558836"></a>

## UOnlinePIESettings::UOnlinePIESettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.cpp, строка 89 · function

```
UOnlinePIESettings::UOnlinePIESettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–94

```
90 Инициализирует — : Super(ObjectInitializer)
92 Записывает в bOnlinePIEEnabled значение false
93 Записывает в CategoryName значение FName(TEXT("LevelEditor"))
```

<a id="sym-558837"></a>

## UOnlinePIESettings::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.cpp, строка 96 · function

```
void UOnlinePIESettings::PostInitProperties()
```

AST · строки 96–104

```
98 Вызывает Super::PostInitProperties()
100 Перебор — for (FOnlineAccountStoredCredentials& Login : Logins)
102   Вызывает Login.Decrypt()
```

<a id="sym-558838"></a>

## UOnlinePIESettings::PostEditChangeProperty

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.cpp, строка 107 · function

```
void UOnlinePIESettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 107–171

```
109 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
111 Если (PropertyChangedEvent.Property != NULL)
113   Объявляет — FName MemberPropName = PropertyChangedEvent.MemberProperty->GetFName();
114   Если (MemberPropName == GET_MEMBER_NAME_CHECKED(UOnlinePIESettings, bOnlinePIEEnabled))
117     Вызывает IOnlineSubsystem::ReloadDefaultSubsystem()
119   Иначе
119     Если (MemberPropName == GET_MEMBER_NAME_CHECKED(UOnlinePIESettings, Logins))
121       Объявляет — FName SubPropName = PropertyChangedEvent.Property->GetFName();
124       Объявляет — const bool bPastedAllValues = SubPropName == GET_MEMBER_NAME_CHECKED(UOnlinePIESettings, Logins);
126       Если (bPastedAllValues || SubPropName == GET_MEMBER_NAME_CHECKED(FOnlineAccountStoredCredentials, Id))
128         Объявляет — TSet<FString> Ids;
129         Перебор — for (FOnlineAccountStoredCredentials& Login : Logins)
132           Вызывает Login.Id.TrimStartAndEndInline()
134           Объявляет — const bool bIsExistingLogin = Ids.Contains(Login.Id);
136           Объявляет — const UOnlinePIEConfig* OnlinePIEConfig = GetDefault<UOnlinePIEConfig>();
137           Объявляет — const bool bDuplicateAllowed = OnlinePIEConfig->LoginTypesAllowingDuplicates.Contains(Login.Type);
138           Если (bIsExistingLogin && !bDuplicateAllowed)
141             Вызывает Login.Id.Reset()
143           Иначе
145             Вызывает Ids.Add(Login.Id)
150       Если (bPastedAllValues || SubPropName == GET_MEMBER_NAME_CHECKED(FOnlineAccountStoredCredentials, Token))
152         Перебор — for (FOnlineAccountStoredCredentials& Login : Logins)
155           Вызывает Login.Token.TrimStartAndEndInline()
157           Вызывает Login.Encrypt()
161       Если (bPastedAllValues || SubPropName == GET_MEMBER_NAME_CHECKED(FOnlineAccountStoredCredentials, Type))
163         Перебор — for (FOnlineAccountStoredCredentials& Login : Logins)
166           Вызывает Login.Type.TrimStartAndEndInline()
```

<a id="sym-558839"></a>

## UOnlinePIESettings::UOnlinePIESettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.h, строка 19 · prototype

```
UOnlinePIESettings::UOnlinePIESettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0559.md#sym-558836)

<a id="sym-558840"></a>

## UOnlinePIESettings::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.h, строка 30 · prototype

```
void UOnlinePIESettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0559.md#sym-558837)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-558841"></a>

## UOnlinePIESettings::PostEditChangeProperty

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlinePIESettings.h, строка 32 · prototype

```
void UOnlinePIESettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0559.md#sym-558838)

<a id="sym-558842"></a>

## UOnlineServicesEngineInterfaceImpl::UOnlineServicesEngineInterfaceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 12 · function

```
UOnlineServicesEngineInterfaceImpl::UOnlineServicesEngineInterfaceImpl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-558843"></a>

## UOnlineServicesEngineInterfaceImpl::IsLoaded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 17 · function

```
bool UOnlineServicesEngineInterfaceImpl::IsLoaded(FName OnlineIdentifier)
```

AST · строки 17–22

```
20 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
21 Возвращает UE::Online::IsLoaded(OnlineServicesType, OnlineIdentifier)
```

<a id="sym-558844"></a>

## UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 24 · function

```
FName UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier(FWorldContext & WorldContext)
```

AST · строки 24–32

```
26 Объявляет — UE::Online::IOnlineServicesEngineUtils* Utils = UE::Online::GetServicesEngineUtils();
27 Если (Utils)
29   Возвращает Utils->GetOnlineIdentifier(WorldContext)
31 Возвращает NAME_None
```

<a id="sym-558845"></a>

## UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 34 · function

```
FName UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier(UWorld * World) const
```

AST · строки 34–42

```
36 Объявляет — UE::Online::IOnlineServicesEngineUtils* Utils = UE::Online::GetServicesEngineUtils();
37 Если (Utils)
39   Возвращает Utils->GetOnlineIdentifier(World)
41 Возвращает NAME_None
```

<a id="sym-558846"></a>

## UOnlineServicesEngineInterfaceImpl::DoesInstanceExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 44 · function

```
bool UOnlineServicesEngineInterfaceImpl::DoesInstanceExist(FName OnlineIdentifier)
```

Возвращает результат UE::Online::IsLoaded с аргументами UE::Online::EOnlineServices::Default, OnlineIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
47 Возвращает UE::Online::IsLoaded(UE::Online::EOnlineServices::Default, OnlineIdentifier)
```

<a id="sym-558847"></a>

## UOnlineServicesEngineInterfaceImpl::ShutdownOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 50 · function

```
void UOnlineServicesEngineInterfaceImpl::ShutdownOnlineSubsystem(FName OnlineIdentifier)
```

Передаёт управление UE::Online::DestroyAllServicesWithName с аргументами OnlineIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 50–55

```
54 Вызывает UE::Online::DestroyAllServicesWithName(OnlineIdentifier)
```

<a id="sym-558848"></a>

## UOnlineServicesEngineInterfaceImpl::DestroyOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 57 · function

```
void UOnlineServicesEngineInterfaceImpl::DestroyOnlineSubsystem(FName OnlineIdentifier)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-558849"></a>

## UOnlineServicesEngineInterfaceImpl::GetDefaultOnlineSubsystemName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 61 · function

```
FName UOnlineServicesEngineInterfaceImpl::GetDefaultOnlineSubsystemName() const
```

AST · строки 61–65

```
64 Возвращает NAME_None
```

<a id="sym-558850"></a>

## UOnlineServicesEngineInterfaceImpl::IsCompatibleUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 67 · function

```
bool UOnlineServicesEngineInterfaceImpl::IsCompatibleUniqueNetId(const FUniqueNetIdWrapper & InUniqueNetId) const
```

Возвращает результат InUniqueNetId.IsV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–71

```
70 Возвращает InUniqueNetId.IsV2()
```

<a id="sym-558851"></a>

## UOnlineServicesEngineInterfaceImpl::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 73 · function

```
uint8 UOnlineServicesEngineInterfaceImpl::GetReplicationHashForSubsystem(FName InSubsystemName) const
```

AST · строки 73–78

```
76 Вызывает checkNoEntry()
77 Возвращает 0
```

<a id="sym-558852"></a>

## UOnlineServicesEngineInterfaceImpl::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 80 · function

```
FName UOnlineServicesEngineInterfaceImpl::GetSubsystemFromReplicationHash(uint8 InHash) const
```

AST · строки 80–85

```
83 Вызывает checkNoEntry()
84 Возвращает NAME_None
```

<a id="sym-558853"></a>

## UOnlineServicesEngineInterfaceImpl::CreateUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 87 · function

```
FUniqueNetIdWrapper UOnlineServicesEngineInterfaceImpl::CreateUniquePlayerIdWrapper(const FString & Str,FName Type)
```

AST · строки 87–92

```
90 Вызывает checkNoEntry()
91 Возвращает FUniqueNetIdWrapper()
```

<a id="sym-558854"></a>

## UOnlineServicesEngineInterfaceImpl::GetUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 94 · function

```
FUniqueNetIdWrapper UOnlineServicesEngineInterfaceImpl::GetUniquePlayerIdWrapper(UWorld * World,int32 LocalUserNum,FName Type)
```

AST · строки 94–112

```
97 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
98 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
99 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
101   Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
103     Объявляет — UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Params GetAccountParams = { FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum) };
104     Объявляет — UE::Online::TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByPlatformUserId> GetAccountResult = AuthPtr->GetLocalOnlineUserByPlatformUserId(MoveTemp(GetAccountParams));
105     Если (GetAccountResult.IsOk())
107       Возвращает FUniqueNetIdWrapper(GetAccountResult.GetOkValue().AccountInfo->AccountId)
111 Возвращает FUniqueNetIdWrapper()
```

<a id="sym-558855"></a>

## UOnlineServicesEngineInterfaceImpl::GetPlayerNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 114 · function

```
FString UOnlineServicesEngineInterfaceImpl::GetPlayerNickname(UWorld * World,const FUniqueNetIdWrapper & UniqueId)
```

AST · строки 114–134

```
116 Вызывает check(UniqueId.IsValid() && UniqueId.IsV2())
117 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
118 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
119 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
121   Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
123     Объявляет — UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId::Params GetAccountParams = { UniqueId.GetV2() };
124     Объявляет — UE::Online::TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId> GetAccountResult = AuthPtr->GetLocalOnlineUserByOnlineAccountId(MoveTemp(GetAccountParams));
125     Если (GetAccountResult.IsOk())
127       Объявляет — const UE::Online::FSchemaVariant* DisplayName = GetAccountResult.GetOkValue().AccountInfo->Attributes.Find(UE::Online::AccountAttributeData::DisplayName);
128       Возвращает DisplayName ? DisplayName->GetString() : FString()
132 Объявляет — static FString InvalidName(TEXT("InvalidOSSUser"));
133 Возвращает InvalidName
```

<a id="sym-558856"></a>

## UOnlineServicesEngineInterfaceImpl::GetPlayerPlatformNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 136 · function

```
bool UOnlineServicesEngineInterfaceImpl::GetPlayerPlatformNickname(UWorld * World,int32 LocalUserNum,FString & OutNickname)
```

AST · строки 136–157

```
138 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
139 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Platform;
140 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
142   Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
144     Объявляет — UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Params GetAccountParams = { FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum) };
145     Объявляет — UE::Online::TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByPlatformUserId> GetAccountResult = AuthPtr->GetLocalOnlineUserByPlatformUserId(MoveTemp(GetAccountParams));
146     Если (GetAccountResult.IsOk())
148       Если (const UE::Online::FSchemaVariant* DisplayName = GetAccountResult.GetOkValue().AccountInfo->Attributes.Find(UE::Online::AccountAttributeData::DisplayName))
150         Записывает в OutNickname значение DisplayName->GetString()
152       Возвращает !OutNickname.IsEmpty()
156 Возвращает false
```

<a id="sym-558857"></a>

## UOnlineServicesEngineInterfaceImpl::AutoLogin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 159 · function

```
bool UOnlineServicesEngineInterfaceImpl::AutoLogin(UWorld * World,int32 LocalUserNum,const FOnlineAutoLoginComplete & InCompletionDelegate)
```

AST · строки 159–181

```
161 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
162 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
163 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
165   Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
167     Объявляет — UE::Online::FAuthLogin::Params LoginParameters;
168     Записывает в LoginParameters.PlatformUserId значение FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum)
170     Объявляет — UE::Online::TOnlineAsyncOpHandle<UE::Online::FAuthLogin> LoginHandle = AuthPtr->Login(MoveTemp(LoginParameters));
171     Вызывает LoginHandle.OnComplete(this, [LocalUserNum, InCompletionDelegate](const UE::Online::TOnlineResult<UE::Online::FAuthLogin>& Result) { FString ErrorCode = Result.IsError() ? Result.GetErrorValue().GetLogString() : FString(); InCompletionDelegate.ExecuteIfBound(LocalUserNum, Result.IsOk(), ErrorCode); })
176     Возвращает true
180 Возвращает false
```

<a id="sym-558858"></a>

## UOnlineServicesEngineInterfaceImpl::AutoLogin::__anon826faccf0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 172 · function

```
UOnlineServicesEngineInterfaceImpl::AutoLogin::__anon826faccf0102(const UE::Online::TOnlineResult<UE::Online::FAuthLogin>& Result)
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [LocalUserNum, InCompletionDelegate]
173 Объявляет — FString ErrorCode = Result.IsError() ? Result.GetErrorValue().GetLogString() : FString();
174 Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, Result.IsOk(), ErrorCode)
```

<a id="sym-558859"></a>

## UOnlineServicesEngineInterfaceImpl::IsLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 183 · function

```
bool UOnlineServicesEngineInterfaceImpl::IsLoggedIn(UWorld * World,int32 LocalUserNum)
```

AST · строки 183–200

```
185 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
186 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
187 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
189   Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
191     Объявляет — UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Params GetAccountParams = { FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum) };
192     Объявляет — UE::Online::TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByPlatformUserId> GetAccountResult = AuthPtr->GetLocalOnlineUserByPlatformUserId(MoveTemp(GetAccountParams));
193     Если (GetAccountResult.IsOk())
195       Возвращает GetAccountResult.GetOkValue().AccountInfo->LoginStatus == UE::Online::ELoginStatus::LoggedIn
199 Возвращает false
```

<a id="sym-558860"></a>

## UOnlineServicesEngineInterfaceImpl::StartSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 202 · function

```
void UOnlineServicesEngineInterfaceImpl::StartSession(UWorld * World,FName SessionName,FOnlineSessionStartComplete & InCompletionDelegate)
```

Передаёт управление InCompletionDelegate.ExecuteIfBound с аргументами SessionName, false. Сам вызов записан как отдельная инструкция.

AST · строки 202–206

```
205 Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-558861"></a>

## UOnlineServicesEngineInterfaceImpl::EndSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 208 · function

```
void UOnlineServicesEngineInterfaceImpl::EndSession(UWorld * World,FName SessionName,FOnlineSessionEndComplete & InCompletionDelegate)
```

Передаёт управление InCompletionDelegate.ExecuteIfBound с аргументами SessionName, false. Сам вызов записан как отдельная инструкция.

AST · строки 208–212

```
211 Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-558862"></a>

## UOnlineServicesEngineInterfaceImpl::DoesSessionExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 214 · function

```
bool UOnlineServicesEngineInterfaceImpl::DoesSessionExist(UWorld * World,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–218

```
217 Возвращает false
```

<a id="sym-558863"></a>

## UOnlineServicesEngineInterfaceImpl::GetSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 220 · function

```
bool UOnlineServicesEngineInterfaceImpl::GetSessionJoinability(UWorld * World,FName SessionName,FJoinabilitySettings & OutSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–224

```
223 Возвращает false
```

<a id="sym-558864"></a>

## UOnlineServicesEngineInterfaceImpl::UpdateSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 226 · function

```
void UOnlineServicesEngineInterfaceImpl::UpdateSessionJoinability(UWorld * World,FName SessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

AST · строки 226–229

```
227 Пустое тело функции.
```

<a id="sym-558865"></a>

## UOnlineServicesEngineInterfaceImpl::RegisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 231 · function

```
void UOnlineServicesEngineInterfaceImpl::RegisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId,bool bWasInvited)
```

AST · строки 231–235

```
234 Вызывает check(UniqueId.IsValid() && UniqueId.IsV2())
```

<a id="sym-558866"></a>

## UOnlineServicesEngineInterfaceImpl::UnregisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 237 · function

```
void UOnlineServicesEngineInterfaceImpl::UnregisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId)
```

AST · строки 237–241

```
240 Вызывает check(UniqueId.IsValid() && UniqueId.IsV2())
```

<a id="sym-558867"></a>

## UOnlineServicesEngineInterfaceImpl::UnregisterPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 243 · function

```
void UOnlineServicesEngineInterfaceImpl::UnregisterPlayers(UWorld * World,FName SessionName,const TArray<FUniqueNetIdWrapper> & Players)
```

AST · строки 243–250

```
246 Перебор — for (const FUniqueNetIdWrapper& PlayerId : Players)
248   Вызывает check(PlayerId.IsValid() && PlayerId.IsV2())
```

<a id="sym-558868"></a>

## UOnlineServicesEngineInterfaceImpl::GetResolvedConnectString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 252 · function

```
bool UOnlineServicesEngineInterfaceImpl::GetResolvedConnectString(UWorld * World,FName SessionName,FString & URL)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–256

```
255 Возвращает false
```

<a id="sym-558869"></a>

## UOnlineServicesEngineInterfaceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 258 · function

```
TSharedPtr<FVoicePacket> UOnlineServicesEngineInterfaceImpl::GetLocalPacket(UWorld * World,uint8 LocalUserNum)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 258–262

```
261 Возвращает nullptr
```

<a id="sym-558870"></a>

## UOnlineServicesEngineInterfaceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 264 · function

```
TSharedPtr<FVoicePacket> UOnlineServicesEngineInterfaceImpl::SerializeRemotePacket(UWorld * World,const UNetConnection * const RemoteConnection,FArchive & Ar)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 264–268

```
267 Возвращает nullptr
```

<a id="sym-558871"></a>

## UOnlineServicesEngineInterfaceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 270 · function

```
void UOnlineServicesEngineInterfaceImpl::StartNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 270–273

```
271 Пустое тело функции.
```

<a id="sym-558872"></a>

## UOnlineServicesEngineInterfaceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 275 · function

```
void UOnlineServicesEngineInterfaceImpl::StopNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 275–278

```
276 Пустое тело функции.
```

<a id="sym-558873"></a>

## UOnlineServicesEngineInterfaceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 280 · function

```
void UOnlineServicesEngineInterfaceImpl::ClearVoicePackets(UWorld * World)
```

AST · строки 280–283

```
281 Пустое тело функции.
```

<a id="sym-558874"></a>

## UOnlineServicesEngineInterfaceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 285 · function

```
bool UOnlineServicesEngineInterfaceImpl::MuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

AST · строки 285–290

```
288 Вызывает check(PlayerId.IsValid() && PlayerId.IsV2())
289 Возвращает false
```

<a id="sym-558875"></a>

## UOnlineServicesEngineInterfaceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 292 · function

```
bool UOnlineServicesEngineInterfaceImpl::UnmuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

AST · строки 292–297

```
295 Вызывает check(PlayerId.IsValid() && PlayerId.IsV2())
296 Возвращает false
```

<a id="sym-558876"></a>

## UOnlineServicesEngineInterfaceImpl::GetNumLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 299 · function

```
int32 UOnlineServicesEngineInterfaceImpl::GetNumLocalTalkers(UWorld * World)
```

AST · строки 299–303

```
302 Возвращает 0
```

<a id="sym-558877"></a>

## UOnlineServicesEngineInterfaceImpl::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 305 · function

```
void UOnlineServicesEngineInterfaceImpl::ShowLeaderboardUI(UWorld * World,const FString & CategoryName)
```

AST · строки 305–317

```
307 Объявляет — FName OnlineIdentifier = GetOnlineIdentifier(World);
308 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
309 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
311   Объявляет — UE::Online::IExternalUIPtr ExternalUI = OnlineServices->GetExternalUIInterface();
312   Если (ExternalUI.IsValid())
```

<a id="sym-558878"></a>

## UOnlineServicesEngineInterfaceImpl::ShowAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 319 · function

```
void UOnlineServicesEngineInterfaceImpl::ShowAchievementsUI(UWorld * World,int32 LocalUserNum)
```

AST · строки 319–331

```
321 Объявляет — TArray<TSharedRef<UE::Online::IOnlineServices>> ServicesInstances;
322 Вызывает UE::Online::FOnlineServicesRegistry::Get().GetAllServicesInstances(ServicesInstances)
323 Перебор — for (const TSharedRef<UE::Online::IOnlineServices>& OnlineServices : ServicesInstances)
325   Объявляет — UE::Online::IExternalUIPtr ExternalUI = OnlineServices->GetExternalUIInterface();
326   Если (ExternalUI.IsValid())
```

<a id="sym-558879"></a>

## UOnlineServicesEngineInterfaceImpl::ShowWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 333 · function

```
void UOnlineServicesEngineInterfaceImpl::ShowWebURL(const FString & CurrentURL,const UOnlineEngineInterface::FShowWebUrlParams & ShowParams,const FOnlineShowWebUrlClosed & CompletionDelegate)
```

AST · строки 333–345

```
335 Объявляет — TArray<TSharedRef<UE::Online::IOnlineServices>> ServicesInstances;
336 Вызывает UE::Online::FOnlineServicesRegistry::Get().GetAllServicesInstances(ServicesInstances)
337 Перебор — for (const TSharedRef<UE::Online::IOnlineServices>& OnlineServices : ServicesInstances)
339   Объявляет — UE::Online::IExternalUIPtr ExternalUI = OnlineServices->GetExternalUIInterface();
340   Если (ExternalUI.IsValid())
```

<a id="sym-558880"></a>

## UOnlineServicesEngineInterfaceImpl::CloseWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 347 · function

```
bool UOnlineServicesEngineInterfaceImpl::CloseWebURL()
```

AST · строки 347–360

```
349 Объявляет — TArray<TSharedRef<UE::Online::IOnlineServices>> ServicesInstances;
350 Вызывает UE::Online::FOnlineServicesRegistry::Get().GetAllServicesInstances(ServicesInstances)
351 Перебор — for (const TSharedRef<UE::Online::IOnlineServices>& OnlineServices : ServicesInstances)
353   Объявляет — UE::Online::IExternalUIPtr ExternalUI = OnlineServices->GetExternalUIInterface();
354   Если (ExternalUI.IsValid())
359 Возвращает false
```

<a id="sym-558881"></a>

## UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 362 · function

```
void UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening(const FOnlineExternalUIChanged & Delegate)
```

AST · строки 362–374

```
364 Объявляет — UE::Online::IOnlineServicesEngineUtils* Utils = UE::Online::GetServicesEngineUtils();
365 Если (Utils)
367   Объявляет — FOnExternalUIChangeDelegate OnExternalUIChangeDelegate;
368   Вызывает OnExternalUIChangeDelegate.BindWeakLambda(this, [Delegate](bool bInIsOpening) { Delegate.ExecuteIfBound(bInIsOpening); })
372   Вызывает Utils->SetEngineExternalUIBinding(OnExternalUIChangeDelegate)
```

<a id="sym-558882"></a>

## UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening::__anon826faccf0202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 369 · function

```
UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening::__anon826faccf0202(bool bInIsOpening)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [Delegate]
370 Вызывает Delegate.ExecuteIfBound(bInIsOpening)
```

<a id="sym-558883"></a>

## UOnlineServicesEngineInterfaceImpl::DumpSessionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 376 · function

```
void UOnlineServicesEngineInterfaceImpl::DumpSessionState(UWorld * World)
```

AST · строки 376–379

```
377 Пустое тело функции.
```

<a id="sym-558884"></a>

## UOnlineServicesEngineInterfaceImpl::DumpPartyState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 381 · function

```
void UOnlineServicesEngineInterfaceImpl::DumpPartyState(UWorld * World)
```

AST · строки 381–384

```
382 Пустое тело функции.
```

<a id="sym-558885"></a>

## UOnlineServicesEngineInterfaceImpl::DumpVoiceState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 386 · function

```
void UOnlineServicesEngineInterfaceImpl::DumpVoiceState(UWorld * World)
```

AST · строки 386–389

```
387 Пустое тело функции.
```

<a id="sym-558886"></a>

## UOnlineServicesEngineInterfaceImpl::DumpChatState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 391 · function

```
void UOnlineServicesEngineInterfaceImpl::DumpChatState(UWorld * World)
```

AST · строки 391–394

```
392 Пустое тело функции.
```

<a id="sym-558887"></a>

## UOnlineServicesEngineInterfaceImpl::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 397 · function

```
bool UOnlineServicesEngineInterfaceImpl::SupportsOnlinePIE()
```

AST · строки 397–400

```
399 Возвращает UE::Online::GetServicesEngineUtils()->SupportsOnlinePIE()
```

<a id="sym-558888"></a>

## UOnlineServicesEngineInterfaceImpl::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 402 · function

```
void UOnlineServicesEngineInterfaceImpl::SetShouldTryOnlinePIE(bool bShouldTry)
```

AST · строки 402–405

```
404 Вызывает UE::Online::GetServicesEngineUtils()->SetShouldTryOnlinePIE(bShouldTry)
```

<a id="sym-558889"></a>

## UOnlineServicesEngineInterfaceImpl::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 407 · function

```
int32 UOnlineServicesEngineInterfaceImpl::GetNumPIELogins()
```

AST · строки 407–410

```
409 Возвращает UE::Online::GetServicesEngineUtils()->GetNumPIELogins()
```

<a id="sym-558890"></a>

## UOnlineServicesEngineInterfaceImpl::GetPIELoginCommandLineArgs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 412 · function

```
FString UOnlineServicesEngineInterfaceImpl::GetPIELoginCommandLineArgs(int32 Index)
```

AST · строки 412–425

```
414 Объявляет — TArray<UE::Online::FAuthLogin::Params> LoginParams;
415 Вызывает UE::Online::GetServicesEngineUtils()->GetPIELogins(LoginParams)
416 Если (LoginParams.IsValidIndex(Index))
418   Объявляет — const FString& Type = LoginParams[Index].CredentialsType.ToString();
419   Объявляет — const FString& Id = LoginParams[Index].CredentialsId;
420   Объявляет — const FString& Token = LoginParams[Index].CredentialsToken.IsType<FString>() ? LoginParams[Index].CredentialsToken.Get<FString>() : LoginParams[Index].CredentialsToken.Get<UE::Online::FExternalAuthToken>().Data;
422   Возвращает FString::Printf(TEXT(" -AUTH_TYPE=%s -AUTH_LOGIN=%s -AUTH_PASSWORD=%s"), *Type, *Id, *Token)
424 Возвращает TEXT("")
```

<a id="sym-558891"></a>

## UOnlineServicesEngineInterfaceImpl::SetForceDedicated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 427 · function

```
void UOnlineServicesEngineInterfaceImpl::SetForceDedicated(FName OnlineIdentifier,bool bForce)
```

AST · строки 427–435

```
430 Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
431 Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
```

<a id="sym-558892"></a>

## UOnlineServicesEngineInterfaceImpl::LoginPIEInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 437 · function

```
void UOnlineServicesEngineInterfaceImpl::LoginPIEInstance(FName OnlineIdentifier,int32 LocalUserNum,int32 PIELoginNum,FOnPIELoginComplete & CompletionDelegate)
```

AST · строки 437–489

```
439 Объявляет — FString ErrorStr;
440 Если (SupportsOnlinePIE())
442   Объявляет — TArray<UE::Online::FAuthLogin::Params> PIELogins;
443   Вызывает UE::Online::GetServicesEngineUtils()->GetPIELogins(PIELogins)
444   Если (PIELogins.IsValidIndex(PIELoginNum))
447     Объявляет — UE::Online::EOnlineServices OnlineServicesType = UE::Online::EOnlineServices::Default;
448     Если (UE::Online::IOnlineServicesPtr OnlineServices = UE::Online::GetServices(OnlineServicesType, OnlineIdentifier))
450       Если (UE::Online::IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
452         Объявляет — UE::Online::FAuthLogin::Params LoginParameters = PIELogins[PIELoginNum];
453         Записывает в LoginParameters.PlatformUserId значение FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum)
454         Вызывает AuthPtr->Login(MoveTemp(LoginParameters)).OnComplete(this, [LocalUserNum, CompletionDelegate](const UE::Online::TOnlineResult<UE::Online::FAuthLogin>& Result) { FString AuthLoginErrorStr; if (Result.IsError()) { AuthLoginErrorStr = Result.GetErrorValue().GetLogString(); } CompletionDelegate.ExecuteIfBound(LocalUserNum, Result.IsOk(), AuthLoginErrorStr); })
463         Завершает вызов без значения
465       Иначе
467         Записывает в ErrorStr значение TEXT("No auth interface to login")
470     Иначе
472       Записывает в ErrorStr значение TEXT("No online service to login")
475   Иначе
477     Записывает в ErrorStr значение FString::Printf(TEXT("Invalid credential index for PIE login. Index: %d NumLogins: %d"), PIELoginNum, PIELogins.Num())
480 Иначе
482   Записывает в ErrorStr значение TEXT("PIE login not supported")
485 Если (!ErrorStr.IsEmpty())
487   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false, ErrorStr)
```

<a id="sym-558893"></a>

## UOnlineServicesEngineInterfaceImpl::LoginPIEInstance::__anon826faccf0302

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.cpp, строка 455 · function

```
UOnlineServicesEngineInterfaceImpl::LoginPIEInstance::__anon826faccf0302(const UE::Online::TOnlineResult<UE::Online::FAuthLogin>& Result)
```

Лямбда AST · строки 455–462

```
454 Захват лямбды — [LocalUserNum, CompletionDelegate]
456 Объявляет — FString AuthLoginErrorStr;
457 Если (Result.IsError())
459   Записывает в AuthLoginErrorStr значение Result.GetErrorValue().GetLogString()
461 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, Result.IsOk(), AuthLoginErrorStr)
```

<a id="sym-558894"></a>

## UOnlineServicesEngineInterfaceImpl::IsLoaded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 30 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::IsLoaded(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558843)

<a id="sym-558895"></a>

## UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 31 · prototype

```
UE_API FName UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0559.md#sym-558844)

<a id="sym-558896"></a>

## UOnlineServicesEngineInterfaceImpl::DoesInstanceExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 32 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::DoesInstanceExist(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558846)

<a id="sym-558897"></a>

## UOnlineServicesEngineInterfaceImpl::ShutdownOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 34 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::ShutdownOnlineSubsystem(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558847)

Комментарий исходника

```
NOTE: In OnlineServices it destroys all types of OnlineServices instances which contains this identifier
```

<a id="sym-558898"></a>

## UOnlineServicesEngineInterfaceImpl::DestroyOnlineSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 35 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::DestroyOnlineSubsystem(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0559.md#sym-558848)

<a id="sym-558899"></a>

## UOnlineServicesEngineInterfaceImpl::GetDefaultOnlineSubsystemName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 36 · prototype

```
UE_API FName UOnlineServicesEngineInterfaceImpl::GetDefaultOnlineSubsystemName() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558849)

<a id="sym-558900"></a>

## UOnlineServicesEngineInterfaceImpl::IsCompatibleUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 37 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::IsCompatibleUniqueNetId(const FUniqueNetIdWrapper & InUniqueNetId) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558850)

<a id="sym-558901"></a>

## UOnlineServicesEngineInterfaceImpl::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 42 · prototype

```
UE_API uint8 UOnlineServicesEngineInterfaceImpl::GetReplicationHashForSubsystem(FName InSubsystemName) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558851)

Комментарий исходника

```
Utils
```

<a id="sym-558902"></a>

## UOnlineServicesEngineInterfaceImpl::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 43 · prototype

```
UE_API FName UOnlineServicesEngineInterfaceImpl::GetSubsystemFromReplicationHash(uint8 InHash) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558852)

<a id="sym-558903"></a>

## UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 47 · prototype

```
FName UOnlineServicesEngineInterfaceImpl::GetOnlineIdentifier(UWorld * World) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558845)

Комментарий исходника

```
@return the identifier/context handle associated with a UWorld
```

<a id="sym-558904"></a>

## UOnlineServicesEngineInterfaceImpl::CreateUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 54 · prototype

```
UE_API FUniqueNetIdWrapper UOnlineServicesEngineInterfaceImpl::CreateUniquePlayerIdWrapper(const FString & Str,FName Type)
```

[Разбор связанной реализации](symbols-0559.md#sym-558853)

<a id="sym-558905"></a>

## UOnlineServicesEngineInterfaceImpl::GetUniquePlayerIdWrapper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 55 · prototype

```
UE_API FUniqueNetIdWrapper UOnlineServicesEngineInterfaceImpl::GetUniquePlayerIdWrapper(UWorld * World,int32 LocalUserNum,FName Type)
```

[Разбор связанной реализации](symbols-0559.md#sym-558854)

<a id="sym-558906"></a>

## UOnlineServicesEngineInterfaceImpl::GetPlayerNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 57 · prototype

```
UE_API FString UOnlineServicesEngineInterfaceImpl::GetPlayerNickname(UWorld * World,const FUniqueNetIdWrapper & UniqueId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558855)

<a id="sym-558907"></a>

## UOnlineServicesEngineInterfaceImpl::GetPlayerPlatformNickname

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 58 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::GetPlayerPlatformNickname(UWorld * World,int32 LocalUserNum,FString & OutNickname)
```

[Разбор связанной реализации](symbols-0559.md#sym-558856)

<a id="sym-558908"></a>

## UOnlineServicesEngineInterfaceImpl::AutoLogin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 60 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::AutoLogin(UWorld * World,int32 LocalUserNum,const FOnlineAutoLoginComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558857)

<a id="sym-558909"></a>

## UOnlineServicesEngineInterfaceImpl::IsLoggedIn

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 61 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::IsLoggedIn(UWorld * World,int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558859)

<a id="sym-558910"></a>

## UOnlineServicesEngineInterfaceImpl::StartSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 68 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::StartSession(UWorld * World,FName SessionName,FOnlineSessionStartComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558860)

<a id="sym-558911"></a>

## UOnlineServicesEngineInterfaceImpl::EndSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 69 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::EndSession(UWorld * World,FName SessionName,FOnlineSessionEndComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558861)

<a id="sym-558912"></a>

## UOnlineServicesEngineInterfaceImpl::DoesSessionExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 70 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::DoesSessionExist(UWorld * World,FName SessionName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558862)

<a id="sym-558913"></a>

## UOnlineServicesEngineInterfaceImpl::GetSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 72 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::GetSessionJoinability(UWorld * World,FName SessionName,FJoinabilitySettings & OutSettings)
```

[Разбор связанной реализации](symbols-0559.md#sym-558863)

<a id="sym-558914"></a>

## UOnlineServicesEngineInterfaceImpl::UpdateSessionJoinability

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 73 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::UpdateSessionJoinability(UWorld * World,FName SessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

[Разбор связанной реализации](symbols-0559.md#sym-558864)

<a id="sym-558915"></a>

## UOnlineServicesEngineInterfaceImpl::RegisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 75 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::RegisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0559.md#sym-558865)

<a id="sym-558916"></a>

## UOnlineServicesEngineInterfaceImpl::UnregisterPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 76 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::UnregisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558866)

<a id="sym-558917"></a>

## UOnlineServicesEngineInterfaceImpl::UnregisterPlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 77 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::UnregisterPlayers(UWorld * World,FName SessionName,const TArray<FUniqueNetIdWrapper> & Players)
```

[Разбор связанной реализации](symbols-0559.md#sym-558867)

<a id="sym-558918"></a>

## UOnlineServicesEngineInterfaceImpl::GetResolvedConnectString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 79 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::GetResolvedConnectString(UWorld * World,FName SessionName,FString & URL)
```

[Разбор связанной реализации](symbols-0559.md#sym-558868)

<a id="sym-558919"></a>

## UOnlineServicesEngineInterfaceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 86 · prototype

```
UE_API TSharedPtr<FVoicePacket> UOnlineServicesEngineInterfaceImpl::GetLocalPacket(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558869)

<a id="sym-558920"></a>

## UOnlineServicesEngineInterfaceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 87 · prototype

```
UE_API TSharedPtr<FVoicePacket> UOnlineServicesEngineInterfaceImpl::SerializeRemotePacket(UWorld * World,const UNetConnection * const RemoteConnection,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0559.md#sym-558870)

<a id="sym-558921"></a>

## UOnlineServicesEngineInterfaceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 89 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::StartNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558871)

<a id="sym-558922"></a>

## UOnlineServicesEngineInterfaceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 90 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::StopNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558872)

<a id="sym-558923"></a>

## UOnlineServicesEngineInterfaceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 91 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::ClearVoicePackets(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558873)

<a id="sym-558924"></a>

## UOnlineServicesEngineInterfaceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 93 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::MuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0559.md#sym-558874)

<a id="sym-558925"></a>

## UOnlineServicesEngineInterfaceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 94 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::UnmuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0559.md#sym-558875)

<a id="sym-558926"></a>

## UOnlineServicesEngineInterfaceImpl::GetNumLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 96 · prototype

```
UE_API int32 UOnlineServicesEngineInterfaceImpl::GetNumLocalTalkers(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558876)

<a id="sym-558927"></a>

## UOnlineServicesEngineInterfaceImpl::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 103 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::ShowLeaderboardUI(UWorld * World,const FString & CategoryName)
```

[Разбор связанной реализации](symbols-0559.md#sym-558877)

<a id="sym-558928"></a>

## UOnlineServicesEngineInterfaceImpl::ShowAchievementsUI

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 104 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::ShowAchievementsUI(UWorld * World,int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0559.md#sym-558878)

<a id="sym-558929"></a>

## UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 105 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::BindToExternalUIOpening(const FOnlineExternalUIChanged & Delegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558881)

<a id="sym-558930"></a>

## UOnlineServicesEngineInterfaceImpl::ShowWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 106 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::ShowWebURL(const FString & CurrentURL,const UOnlineEngineInterface::FShowWebUrlParams & ShowParams,const FOnlineShowWebUrlClosed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558879)

<a id="sym-558931"></a>

## UOnlineServicesEngineInterfaceImpl::CloseWebURL

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 107 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::CloseWebURL()
```

[Разбор связанной реализации](symbols-0559.md#sym-558880)

<a id="sym-558932"></a>

## UOnlineServicesEngineInterfaceImpl::DumpSessionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 114 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::DumpSessionState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558883)

<a id="sym-558933"></a>

## UOnlineServicesEngineInterfaceImpl::DumpPartyState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 115 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::DumpPartyState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558884)

<a id="sym-558934"></a>

## UOnlineServicesEngineInterfaceImpl::DumpVoiceState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 116 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::DumpVoiceState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558885)

<a id="sym-558935"></a>

## UOnlineServicesEngineInterfaceImpl::DumpChatState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 117 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::DumpChatState(UWorld * World)
```

[Разбор связанной реализации](symbols-0559.md#sym-558886)

<a id="sym-558936"></a>

## UOnlineServicesEngineInterfaceImpl::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 125 · prototype

```
UE_API bool UOnlineServicesEngineInterfaceImpl::SupportsOnlinePIE()
```

[Разбор связанной реализации](symbols-0559.md#sym-558887)

<a id="sym-558937"></a>

## UOnlineServicesEngineInterfaceImpl::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 126 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::SetShouldTryOnlinePIE(bool bShouldTry)
```

[Разбор связанной реализации](symbols-0559.md#sym-558888)

<a id="sym-558938"></a>

## UOnlineServicesEngineInterfaceImpl::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 127 · prototype

```
UE_API int32 UOnlineServicesEngineInterfaceImpl::GetNumPIELogins()
```

[Разбор связанной реализации](symbols-0559.md#sym-558889)

<a id="sym-558939"></a>

## UOnlineServicesEngineInterfaceImpl::GetPIELoginCommandLineArgs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 128 · prototype

```
UE_API FString UOnlineServicesEngineInterfaceImpl::GetPIELoginCommandLineArgs(int32 Index)
```

[Разбор связанной реализации](symbols-0559.md#sym-558890)

<a id="sym-558940"></a>

## UOnlineServicesEngineInterfaceImpl::SetForceDedicated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 129 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::SetForceDedicated(FName OnlineIdentifier,bool bForce)
```

[Разбор связанной реализации](symbols-0559.md#sym-558891)

<a id="sym-558941"></a>

## UOnlineServicesEngineInterfaceImpl::LoginPIEInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineInterfaceImpl.h, строка 130 · prototype

```
UE_API void UOnlineServicesEngineInterfaceImpl::LoginPIEInstance(FName OnlineIdentifier,int32 LocalUserNum,int32 PIELoginNum,FOnPIELoginComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558892)

<a id="sym-558942"></a>

## UE::Online::GetServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 22 · function

```
IOnlineServicesEngineUtils * UE::Online::GetServicesEngineUtils()
```

AST · строки 22–32

```
24 Объявляет — static const FName OnlineSubsystemModuleName = TEXT("OnlineSubsystemUtils");
25 Объявляет — FOnlineSubsystemUtilsModule* OSSUtilsModule = FModuleManager::GetModulePtr<FOnlineSubsystemUtilsModule>(OnlineSubsystemModuleName);
26 Если (OSSUtilsModule != nullptr)
28   Возвращает OSSUtilsModule->GetServicesUtils()
31 Возвращает nullptr
```

<a id="sym-558943"></a>

## UE::Online::FOnlineServicesEngineUtils::~FOnlineServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 34 · function

```
UE::Online::FOnlineServicesEngineUtils::~FOnlineServicesEngineUtils()
```

Передаёт управление UE::Online::OnOnlineServicesCreated.Remove с аргументами OnOnlineServicesCreatedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UE::Online::OnOnlineServicesCreated.Remove(OnOnlineServicesCreatedDelegateHandle)
```

<a id="sym-558944"></a>

## UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 39 · function

```
FName UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier(const FWorldContext & WorldContext) const
```

AST · строки 39–48

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (WorldContext.WorldType == EWorldType::PIE)
44     Возвращает WorldContext.ContextHandle
47 Возвращает NAME_None
```

<a id="sym-558945"></a>

## UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 50 · function

```
FName UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier(const UWorld * World) const
```

AST · строки 50–59

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (const FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World))
55     Возвращает GetOnlineIdentifier(*WorldContext)
58 Возвращает NAME_None
```

<a id="sym-558946"></a>

## UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 61 · function

```
void UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated(TSharedRef<class IOnlineServices> NewServices)
```

AST · строки 61–74

```
63 Если (OnExternalUIChangeDelegate.IsBound())
65   Объявляет — IExternalUIPtr ExternalUI = NewServices->GetExternalUIInterface();
66   Если (ExternalUI.IsValid())
68     Вызывает ExternalUIDelegateHandles.Emplace(ExternalUI->OnExternalUIStatusChanged().Add([this](const FExternalUIStatusChanged& EventParams) { OnExternalUIChangeDelegate.ExecuteIfBound(EventParams.bIsOpening); }))
```

<a id="sym-558947"></a>

## UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated::__anon44cb804f0102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 69 · function

```
UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated::__anon44cb804f0102(const FExternalUIStatusChanged& EventParams)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Вызывает OnExternalUIChangeDelegate.ExecuteIfBound(EventParams.bIsOpening)
```

<a id="sym-558948"></a>

## UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 76 · function

```
void UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding(const FOnExternalUIChangeDelegate & InOnExternalUIChangeDelegate)
```

AST · строки 76–91

```
78 Записывает в OnExternalUIChangeDelegate значение InOnExternalUIChangeDelegate
79 Объявляет — TArray<TSharedRef<IOnlineServices>> ServicesInstances;
80 Вызывает FOnlineServicesRegistry::Get().GetAllServicesInstances(ServicesInstances)
81 Перебор — for (const TSharedRef<IOnlineServices>& ServiceInstance : ServicesInstances)
83   Если (IExternalUIPtr ExternalUI = ServiceInstance->GetExternalUIInterface())
85     Вызывает ExternalUIDelegateHandles.Emplace(ExternalUI->OnExternalUIStatusChanged().Add([this](const FExternalUIStatusChanged& EventParams) { OnExternalUIChangeDelegate.ExecuteIfBound(EventParams.bIsOpening); }))
90 Операция — ;
```

<a id="sym-558949"></a>

## UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding::__anon44cb804f0202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 86 · function

```
UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding::__anon44cb804f0202(const FExternalUIStatusChanged& EventParams)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает OnExternalUIChangeDelegate.ExecuteIfBound(EventParams.bIsOpening)
```

<a id="sym-558950"></a>

## UE::Online::FOnlineServicesEngineUtilsHelper::HasAuthCommandLine

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 97 · function

```
bool UE::Online::FOnlineServicesEngineUtilsHelper::HasAuthCommandLine(UE::Online::FAuthLogin::Params & LoginParameters)
```

AST · строки 97–103

```
99 Вызывает check(LoginParameters.CredentialsToken.IsType<FString>())
100 Возвращает FParse::Value(FCommandLine::Get(), TEXT("AUTH_LOGIN="), LoginParameters.CredentialsId ) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), LoginParameters.CredentialsToken.Get<FString>()) && FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), LoginParameters.CredentialsType)
```

<a id="sym-558951"></a>

## UE::Online::FOnlineServicesEngineUtilsHelper::HasAuthCommandLine

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 104 · function

```
bool UE::Online::FOnlineServicesEngineUtilsHelper::HasAuthCommandLine()
```

AST · строки 104–108

```
106 Объявляет — UE::Online::FAuthLogin::Params LoginParameters;
107 Возвращает HasAuthCommandLine(LoginParameters)
```

<a id="sym-558952"></a>

## UE::Online::FOnlineServicesEngineUtils::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 111 · function

```
bool UE::Online::FOnlineServicesEngineUtils::SupportsOnlinePIE() const
```

AST · строки 111–128

```
113 Вызывает check(UObjectInitialized())
114 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
115 Если ((OnlinePIESettings->bOnlinePIEEnabled && GetNumPIELogins() > 0) || FOnlineServicesEngineUtilsHelper::HasAuthCommandLine())
118   Объявляет — EOnlineServices OnlineServicesType = EOnlineServices::Epic;
119   Если (IOnlineServicesPtr OnlineServices = GetServices(OnlineServicesType))
121     Если (IAuthPtr AuthPtr = OnlineServices->GetAuthInterface())
123       Возвращает true
127 Возвращает false
```

<a id="sym-558953"></a>

## UE::Online::FOnlineServicesEngineUtils::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 130 · function

```
void UE::Online::FOnlineServicesEngineUtils::SetShouldTryOnlinePIE(bool bShouldTry)
```

AST · строки 130–137

```
132 Если (bShouldTryOnlinePIE != bShouldTry)
134   Записывает в bShouldTryOnlinePIE значение bShouldTry
```

<a id="sym-558954"></a>

## UE::Online::FOnlineServicesEngineUtils::IsOnlinePIEEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 139 · function

```
bool UE::Online::FOnlineServicesEngineUtils::IsOnlinePIEEnabled() const
```

AST · строки 139–148

```
141 Вызывает check(UObjectInitialized())
142 Если (!bShouldTryOnlinePIE)
144   Возвращает false
146 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
147 Возвращает OnlinePIESettings->bOnlinePIEEnabled || FOnlineServicesEngineUtilsHelper::HasAuthCommandLine()
```

<a id="sym-558955"></a>

## UE::Online::FOnlineServicesEngineUtils::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 150 · function

```
int32 UE::Online::FOnlineServicesEngineUtils::GetNumPIELogins() const
```

AST · строки 150–169

```
152 Вызывает check(UObjectInitialized())
154 Объявляет — int32 NumValidLogins = 0;
155 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
156 Перебор — for (const FOnlineAccountStoredCredentials& Login : OnlinePIESettings->Logins)
158   Если (Login.IsValid())
160     Операция — NumValidLogins++
163 Если (NumValidLogins == 0 && FOnlineServicesEngineUtilsHelper::HasAuthCommandLine())
165   Операция — NumValidLogins++
168 Возвращает NumValidLogins
```

<a id="sym-558956"></a>

## UE::Online::FOnlineServicesEngineUtils::GetPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 171 · function

```
void UE::Online::FOnlineServicesEngineUtils::GetPIELogins(TArray<FAuthLogin::Params> & Logins) const
```

AST · строки 171–191

```
173 Вызывает check(UObjectInitialized())
174 Объявляет — const UOnlinePIESettings* OnlinePIESettings = GetDefault<UOnlinePIESettings>();
175 Перебор — for (const FOnlineAccountStoredCredentials& PIELoginCredentials : OnlinePIESettings->Logins)
177   Объявляет — UE::Online::FAuthLogin::Params LoginParameters;
178   Записывает в LoginParameters.CredentialsId значение PIELoginCredentials.Id
179   Вызывает LoginParameters.CredentialsToken.Set<FString>(PIELoginCredentials.Token)
180   Записывает в LoginParameters.CredentialsType значение *PIELoginCredentials.Type
181   Вызывает Logins.Emplace(MoveTemp(LoginParameters))
183 Если (Logins.IsEmpty())
185   Объявляет — UE::Online::FAuthLogin::Params LoginParameters;
186   Если (FOnlineServicesEngineUtilsHelper::HasAuthCommandLine(LoginParameters))
188     Вызывает Logins.Emplace(MoveTemp(LoginParameters))
```

<a id="sym-558957"></a>

## UE::Online::FOnlineServicesEngineUtils::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.cpp, строка 195 · function

```
void UE::Online::FOnlineServicesEngineUtils::Init()
```

AST · строки 195–198

```
197 Записывает в OnOnlineServicesCreatedDelegateHandle значение UE::Online::OnOnlineServicesCreated.AddRaw(this, &FOnlineServicesEngineUtils::OnOnlineServicesCreated)
```

<a id="sym-558958"></a>

## UE::Online::FOnlineServicesEngineUtils::FOnlineServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 22 · function

```
UE::Online::FOnlineServicesEngineUtils::FOnlineServicesEngineUtils()
```

AST · строки 22–25

```
23 Инициализирует — : bShouldTryOnlinePIE(true)
24 Пустое тело функции.
```

<a id="sym-558959"></a>

## UE::Online::FOnlineServicesEngineUtils::~FOnlineServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 27 · prototype

```
UE::Online::FOnlineServicesEngineUtils::~FOnlineServicesEngineUtils()
```

[Разбор связанной реализации](symbols-0559.md#sym-558943)

<a id="sym-558960"></a>

## UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 29 · prototype

```
FName UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier(const FWorldContext & WorldContext) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558944)

<a id="sym-558961"></a>

## UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 30 · prototype

```
FName UE::Online::FOnlineServicesEngineUtils::GetOnlineIdentifier(const UWorld * World) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558945)

<a id="sym-558962"></a>

## UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 31 · prototype

```
void UE::Online::FOnlineServicesEngineUtils::SetEngineExternalUIBinding(const FOnExternalUIChangeDelegate & InOnExternalUIChangeDelegate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558948)

<a id="sym-558963"></a>

## UE::Online::FOnlineServicesEngineUtils::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 34 · prototype

```
bool UE::Online::FOnlineServicesEngineUtils::SupportsOnlinePIE() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558952)

<a id="sym-558964"></a>

## UE::Online::FOnlineServicesEngineUtils::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 35 · prototype

```
void UE::Online::FOnlineServicesEngineUtils::SetShouldTryOnlinePIE(bool bShouldTry)
```

[Разбор связанной реализации](symbols-0559.md#sym-558953)

<a id="sym-558965"></a>

## UE::Online::FOnlineServicesEngineUtils::IsOnlinePIEEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 36 · prototype

```
bool UE::Online::FOnlineServicesEngineUtils::IsOnlinePIEEnabled() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558954)

<a id="sym-558966"></a>

## UE::Online::FOnlineServicesEngineUtils::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 37 · prototype

```
int32 UE::Online::FOnlineServicesEngineUtils::GetNumPIELogins() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558955)

<a id="sym-558967"></a>

## UE::Online::FOnlineServicesEngineUtils::GetPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 38 · prototype

```
void UE::Online::FOnlineServicesEngineUtils::GetPIELogins(TArray<FAuthLogin::Params> & Logins) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558956)

<a id="sym-558968"></a>

## UE::Online::FOnlineServicesEngineUtils::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 43 · prototype

```
void UE::Online::FOnlineServicesEngineUtils::Init()
```

[Разбор связанной реализации](symbols-0559.md#sym-558957)

<a id="sym-558969"></a>

## UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineServicesEngineUtilsImpl.h, строка 44 · prototype

```
void UE::Online::FOnlineServicesEngineUtils::OnOnlineServicesCreated(TSharedRef<class IOnlineServices> NewServices)
```

[Разбор связанной реализации](symbols-0559.md#sym-558946)

<a id="sym-558970"></a>

## UOnlineSessionClient::UOnlineSessionClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 15 · function

```
UOnlineSessionClient::UOnlineSessionClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bHandlingDisconnect значение false
19 Записывает в bIsFromInvite значение false
```

<a id="sym-558971"></a>

## UOnlineSessionClient::GetGameInstance

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 22 · function

```
UGameInstance * UOnlineSessionClient::GetGameInstance() const
```

AST · строки 22–25

```
24 Возвращает CastChecked<UGameInstance>(GetOuter())
```

<a id="sym-558972"></a>

## UOnlineSessionClient::GetWorld

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 27 · function

```
UWorld * UOnlineSessionClient::GetWorld() const
```

AST · строки 27–30

```
29 Возвращает GetGameInstance()->GetWorld()
```

<a id="sym-558973"></a>

## UOnlineSessionClient::GetSessionInt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 32 · function

```
IOnlineSessionPtr UOnlineSessionClient::GetSessionInt()
```

AST · строки 32–42

```
34 Объявляет — UWorld* World = GetWorld();
35 Если (World == nullptr)
37   Вызывает UE_LOG_ONLINE(Warning, TEXT("UOnlineSessionClient::GetSessionInt: Called with NULL world."))
38   Возвращает nullptr
41 Возвращает Online::GetSessionInterface(World)
```

<a id="sym-558974"></a>

## UOnlineSessionClient::RegisterOnlineDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 44 · function

```
void UOnlineSessionClient::RegisterOnlineDelegates()
```

AST · строки 44–57

```
46 Записывает в OnJoinSessionCompleteDelegate значение FOnJoinSessionCompleteDelegate ::CreateUObject(this, &ThisClass::OnJoinSessionComplete)
47 Записывает в OnEndForJoinSessionCompleteDelegate значение FOnEndSessionCompleteDelegate ::CreateUObject(this, &ThisClass::OnEndForJoinSessionComplete)
48 Записывает в OnDestroyForJoinSessionCompleteDelegate значение FOnDestroySessionCompleteDelegate::CreateUObject(this, &ThisClass::OnDestroyForJoinSessionComplete)
49 Записывает в OnDestroyForMainMenuCompleteDelegate значение FOnDestroySessionCompleteDelegate::CreateUObject(this, &ThisClass::OnDestroyForMainMenuComplete)
50 Записывает в OnSessionUserInviteAcceptedDelegate значение FOnSessionUserInviteAcceptedDelegate::CreateUObject(this, &ThisClass::OnSessionUserInviteAccepted)
52 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
53 Если (SessionInt.IsValid())
55   Записывает в OnSessionUserInviteAcceptedDelegateHandle значение SessionInt->AddOnSessionUserInviteAcceptedDelegate_Handle(OnSessionUserInviteAcceptedDelegate)
```

<a id="sym-558975"></a>

## UOnlineSessionClient::ClearOnlineDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 59 · function

```
void UOnlineSessionClient::ClearOnlineDelegates()
```

AST · строки 59–66

```
61 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
62 Если (SessionInt.IsValid())
64   Вызывает SessionInt->ClearOnSessionUserInviteAcceptedDelegate_Handle(OnSessionUserInviteAcceptedDelegateHandle)
```

<a id="sym-558976"></a>

## UOnlineSessionClient::OnSessionUserInviteAccepted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 68 · function

```
void UOnlineSessionClient::OnSessionUserInviteAccepted(bool bWasSuccessful,int32 ControllerId,FUniqueNetIdPtr UserId,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 68–85

```
70 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnSessionUserInviteAccepted LocalUserNum: %d bSuccess: %d"), ControllerId, bWasSuccessful)
73 Если (bWasSuccessful)
75   Если (SearchResult.IsValid())
77     Записывает в bIsFromInvite значение true
78     Вызывает JoinSession(NAME_GameSession, SearchResult)
80   Иначе
82     Вызывает UE_LOG_ONLINE(Warning, TEXT("Invite accept returned no search result."))
```

<a id="sym-558977"></a>

## UOnlineSessionClient::OnEndForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 87 · function

```
void UOnlineSessionClient::OnEndForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 87–96

```
89 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnEndForJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
90 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
91 Если (SessionInt.IsValid())
93   Вызывает SessionInt->ClearOnEndSessionCompleteDelegate_Handle(OnEndForJoinSessionCompleteDelegateHandle)
95 Вызывает DestroyExistingSession_Impl(OnDestroyForJoinSessionCompleteDelegateHandle, SessionName, OnDestroyForJoinSessionCompleteDelegate)
```

<a id="sym-558978"></a>

## UOnlineSessionClient::EndExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 98 · function

```
void UOnlineSessionClient::EndExistingSession(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

Передаёт управление EndExistingSession_Impl с аргументами SessionName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает EndExistingSession_Impl(SessionName, Delegate)
```

<a id="sym-558979"></a>

## UOnlineSessionClient::EndExistingSession_Impl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 103 · function

```
FDelegateHandle UOnlineSessionClient::EndExistingSession_Impl(FName SessionName,FOnEndSessionCompleteDelegate & Delegate)
```

AST · строки 103–120

```
105 Объявляет — FDelegateHandle Result;
107 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
109 Если (SessionInt.IsValid())
111   Записывает в Result значение SessionInt->AddOnEndSessionCompleteDelegate_Handle(Delegate)
112   Вызывает SessionInt->EndSession(SessionName)
114 Иначе
116   Вызывает Delegate.ExecuteIfBound(SessionName, true)
119 Возвращает Result
```

<a id="sym-558980"></a>

## UOnlineSessionClient::OnDestroyForJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 122 · function

```
void UOnlineSessionClient::OnDestroyForJoinSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 122–139

```
124 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnDestroyForJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
126 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
128 Если (SessionInt.IsValid())
130   Вызывает SessionInt->ClearOnDestroySessionCompleteDelegate_Handle(OnDestroyForJoinSessionCompleteDelegateHandle)
133 Если (bWasSuccessful)
135   Вызывает JoinSession(SessionName, CachedSessionResult)
138 Записывает в bHandlingDisconnect значение false
```

<a id="sym-558981"></a>

## UOnlineSessionClient::OnDestroyForMainMenuComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 141 · function

```
void UOnlineSessionClient::OnDestroyForMainMenuComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 141–159

```
143 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnDestroyForMainMenuComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
145 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
147 Если (SessionInt.IsValid())
149   Вызывает SessionInt->ClearOnDestroySessionCompleteDelegate_Handle(OnDestroyForMainMenuCompleteDelegateHandle)
152 Объявляет — UWorld* World = GetWorld();
153 Объявляет — UNetDriver* NetDriver = World ? World->GetNetDriver() : nullptr;
156 Вызывает GEngine->HandleDisconnect(World, NetDriver)
158 Записывает в bHandlingDisconnect значение false
```

<a id="sym-558982"></a>

## UOnlineSessionClient::DestroyExistingSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 161 · function

```
void UOnlineSessionClient::DestroyExistingSession(FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

AST · строки 161–165

```
163 Объявляет — FDelegateHandle UnusedHandle;
164 Вызывает DestroyExistingSession_Impl(UnusedHandle, SessionName, Delegate)
```

<a id="sym-558983"></a>

## UOnlineSessionClient::DestroyExistingSession_Impl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 167 · function

```
void UOnlineSessionClient::DestroyExistingSession_Impl(FDelegateHandle & OutResult,FName SessionName,FOnDestroySessionCompleteDelegate & Delegate)
```

AST · строки 167–181

```
169 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
171 Если (SessionInt.IsValid())
173   Записывает в OutResult значение SessionInt->AddOnDestroySessionCompleteDelegate_Handle(Delegate)
174   Вызывает SessionInt->DestroySession(SessionName)
176 Иначе
178   Вызывает OutResult.Reset()
179   Вызывает Delegate.ExecuteIfBound(SessionName, true)
```

<a id="sym-558984"></a>

## UOnlineSessionClient::OnJoinSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 183 · function

```
void UOnlineSessionClient::OnJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 183–215

```
185 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnJoinSessionComplete %s bSuccess: %d"), *SessionName.ToString(), static_cast<int32>(Result))
187 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
189 Если (SessionInt.IsValid())
191   Вызывает SessionInt->ClearOnJoinSessionCompleteDelegate_Handle(OnJoinSessionCompleteDelegateHandle)
193   Если (Result == EOnJoinSessionCompleteResult::Success)
195     Объявляет — FString URL;
196     Если (SessionInt->GetResolvedConnectString(SessionName, URL))
198       Объявляет — APlayerController* PC = GetGameInstance()->GetFirstLocalPlayerController(GetWorld());
199       Если (PC)
201         Если (bIsFromInvite)
203           Обновляет URL операцией += с TEXT("?bIsFromInvite")
204           Записывает в bIsFromInvite значение false
206         Вызывает PC->ClientTravel(URL, TRAVEL_Absolute)
209     Иначе
211       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to join session %s"), *SessionName.ToString())
```

<a id="sym-558985"></a>

## UOnlineSessionClient::JoinSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 217 · function

```
void UOnlineSessionClient::JoinSession(FName SessionName,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 217–235

```
220 Объявляет — IOnlineSessionPtr SessionInt = GetSessionInt();
222 Если (SessionInt.IsValid())
224   Объявляет — EOnlineSessionState::Type SessionState = SessionInt->GetSessionState(SessionName);
225   Если (SessionState != EOnlineSessionState::NoSession)
227     Записывает в CachedSessionResult значение SearchResult
228     Записывает в OnEndForJoinSessionCompleteDelegateHandle значение EndExistingSession_Impl(SessionName, OnEndForJoinSessionCompleteDelegate)
230   Иначе
232     Вызывает GetGameInstance()->JoinSession(GetGameInstance()->GetFirstGamePlayer(), SearchResult)
```

<a id="sym-558986"></a>

## UOnlineSessionClient::HandleDisconnect

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 237 · function

```
void UOnlineSessionClient::HandleDisconnect(UWorld * World,UNetDriver * NetDriver)
```

AST · строки 237–247

```
239 Объявляет — bool bWasHandled = HandleDisconnectInternal(World, NetDriver);
241 Если (!bWasHandled)
245   Вызывает GEngine->HandleDisconnect(World, NetDriver)
```

<a id="sym-558987"></a>

## UOnlineSessionClient::HandleDisconnectInternal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 249 · function

```
bool UOnlineSessionClient::HandleDisconnectInternal(UWorld * World,UNetDriver * NetDriver)
```

AST · строки 249–265

```
252 Если (GetWorld() == World)
255   Если (!bHandlingDisconnect)
257     Записывает в bHandlingDisconnect значение true
258     Вызывает DestroyExistingSession_Impl(OnDestroyForMainMenuCompleteDelegateHandle, NAME_GameSession, OnDestroyForMainMenuCompleteDelegate)
261   Возвращает true
264 Возвращает false
```

<a id="sym-558988"></a>

## UOnlineSessionClient::StartOnlineSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 267 · function

```
void UOnlineSessionClient::StartOnlineSession(FName SessionName)
```

AST · строки 267–280

```
269 Объявляет — IOnlineSessionPtr SessionInterface = Online::GetSessionInterface(GetWorld());
270 Если (SessionInterface.IsValid())
272   Объявляет — FNamedOnlineSession* Session = SessionInterface->GetNamedSession(SessionName);
273   Если (Session && (Session->SessionState == EOnlineSessionState::Pending || Session->SessionState == EOnlineSessionState::Ended))
276     Записывает в StartSessionCompleteHandle значение SessionInterface->AddOnStartSessionCompleteDelegate_Handle(FOnStartSessionCompleteDelegate::CreateUObject(this, &UOnlineSessionClient::OnStartSessionComplete))
277     Вызывает SessionInterface->StartSession(SessionName)
```

<a id="sym-558989"></a>

## UOnlineSessionClient::OnStartSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 282 · function

```
void UOnlineSessionClient::OnStartSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 282–291

```
284 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnStartSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
286 Объявляет — IOnlineSessionPtr SessionInterface = Online::GetSessionInterface(GetWorld());
287 Если (SessionInterface.IsValid())
289   Вызывает SessionInterface->ClearOnStartSessionCompleteDelegate_Handle(StartSessionCompleteHandle)
```

<a id="sym-558990"></a>

## UOnlineSessionClient::EndOnlineSession

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 293 · function

```
void UOnlineSessionClient::EndOnlineSession(FName SessionName)
```

AST · строки 293–306

```
295 Объявляет — IOnlineSessionPtr SessionInterface = Online::GetSessionInterface(GetWorld());
296 Если (SessionInterface.IsValid())
298   Объявляет — FNamedOnlineSession* Session = SessionInterface->GetNamedSession(SessionName);
299   Если (Session && Session->SessionState == EOnlineSessionState::InProgress)
302     Записывает в EndSessionCompleteHandle значение SessionInterface->AddOnEndSessionCompleteDelegate_Handle(FOnStartSessionCompleteDelegate::CreateUObject(this, &UOnlineSessionClient::OnEndSessionComplete))
303     Вызывает SessionInterface->EndSession(SessionName)
```

<a id="sym-558991"></a>

## UOnlineSessionClient::OnEndSessionComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 308 · function

```
void UOnlineSessionClient::OnEndSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 308–317

```
310 Вызывает UE_LOG_ONLINE(Verbose, TEXT("OnEndSessionComplete %s bSuccess: %d"), *SessionName.ToString(), bWasSuccessful)
312 Объявляет — IOnlineSessionPtr SessionInterface = Online::GetSessionInterface(GetWorld());
313 Если (SessionInterface.IsValid())
315   Вызывает SessionInterface->ClearOnEndSessionCompleteDelegate_Handle(EndSessionCompleteHandle)
```

<a id="sym-558992"></a>

## UOnlineSessionClient::SetInviteFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSessionClient.cpp, строка 319 · function

```
void UOnlineSessionClient::SetInviteFlags(UWorld * World,const FJoinabilitySettings & Settings)
```

AST · строки 319–335

```
321 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
322 Если (SessionInt.IsValid())
324   Объявляет — FOnlineSessionSettings* GameSettings = SessionInt->GetSessionSettings(Settings.SessionName);
325   Если (GameSettings != NULL)
327     Записывает в GameSettings->bShouldAdvertise значение Settings.bPublicSearchable
328     Записывает в GameSettings->bAllowInvites значение Settings.bAllowInvites
329     Записывает в GameSettings->bAllowJoinViaPresence значение Settings.bJoinViaPresence && !Settings.bJoinViaPresenceFriendsOnly
330     Записывает в GameSettings->bAllowJoinViaPresenceFriendsOnly значение Settings.bJoinViaPresenceFriendsOnly
331     Записывает в GameSettings->NumPublicConnections значение Settings.MaxPlayers
332     Вызывает SessionInt->UpdateSession(Settings.SessionName, *GameSettings, false)
```

<a id="sym-558993"></a>

## FOnlineSubsystemBPCallHelper::FOnlineSubsystemBPCallHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemBPCallHelper.h, строка 14 · prototype

```
FOnlineSubsystemBPCallHelper::FOnlineSubsystemBPCallHelper(const TCHAR * CallFunctionContext,UObject * WorldContextObject,FName SystemName=NAME_None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559025)

<a id="sym-558994"></a>

## FOnlineSubsystemBPCallHelper::QueryIDFromPlayerController

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemBPCallHelper.h, строка 16 · prototype

```
void FOnlineSubsystemBPCallHelper::QueryIDFromPlayerController(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0560.md#sym-559026)

<a id="sym-558995"></a>

## FOnlineSubsystemBPCallHelper::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemBPCallHelper.h, строка 18 · function

```
bool FOnlineSubsystemBPCallHelper::IsValid() const
```

AST · строки 18–21

```
20 Возвращает UserID.IsValid() && (OnlineSub != nullptr)
```

<a id="sym-558996"></a>

## __anon9c587d320102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 47 · function

```
__anon9c587d320102(const TArray< FString >& Args)
```

Лямбда AST · строки 47–68

```
46 Захват лямбды — []
48 Объявляет — IOnlineSubsystem* PlatformSubsystem = IOnlineSubsystem::Get();
49 Объявляет — IOnlineVoicePtr PlatformVoiceInterface = PlatformSubsystem ? PlatformSubsystem->GetVoiceInterface() : nullptr;
51 Вызывает check(PlatformVoiceInterface.IsValid())
53 Если (Args.Num() == 0)
55   Вызывает PlatformVoiceInterface->DisconnectAllEndpoints()
57 Иначе
59   Объявляет — FString DeviceName;
60   Цикл — for (int32 Index = 0; Index < Args.Num(); Index++)
62     Вызывает DeviceName.Append(Args[Index])
63     Вызывает DeviceName.Append(TEXT(" "), 1)
66   Вызывает PlatformVoiceInterface->PatchRemoteTalkerOutputToEndpoint(DeviceName)
```

<a id="sym-558997"></a>

## __anon9c587d320202

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 76 · function

```
__anon9c587d320202(const TArray< FString >& Args)
```

Лямбда AST · строки 76–98

```
75 Захват лямбды — []
77 Объявляет — IOnlineSubsystem* PlatformSubsystem = IOnlineSubsystem::Get();
78 Объявляет — IOnlineVoicePtr PlatformVoiceInterface = PlatformSubsystem ? PlatformSubsystem->GetVoiceInterface() : nullptr;
80 Вызывает check(PlatformVoiceInterface.IsValid())
83 Если (Args.Num() == 0)
85   Вызывает PlatformVoiceInterface->DisconnectAllEndpoints()
87 Иначе
89   Объявляет — FString DeviceName;
90   Цикл — for (int32 Index = 0; Index < Args.Num(); Index++)
92     Вызывает DeviceName.Append(Args[Index])
93     Вызывает DeviceName.Append(TEXT(" "), 1)
96   Вызывает PlatformVoiceInterface->PatchLocalTalkerOutputToEndpoint(DeviceName)
```

<a id="sym-558998"></a>

## CreateVoiceAudioComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 109 · function

```
UAudioComponent * CreateVoiceAudioComponent(uint32 SampleRate,int32 NumChannels)
```

AST · строки 109–146

```
111 Объявляет — UAudioComponent* AudioComponent = nullptr;
112 Если (GEngine != nullptr)
114   Если (FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice())
116     Объявляет — USoundWaveProcedural* SoundStreaming = NewObject<USoundWaveProcedural>();
117     Вызывает SoundStreaming->SetSampleRate(SampleRate)
118     Записывает в SoundStreaming->NumChannels значение NumChannels
119     Записывает в SoundStreaming->Duration значение INDEFINITELY_LOOPING_DURATION
120     Записывает в SoundStreaming->SoundGroup значение SOUNDGROUP_Voice
121     Записывает в SoundStreaming->bLooping значение false
123     Записывает в SoundStreaming->bCanProcessAsync значение true
125     Записывает в AudioComponent значение AudioDevice->CreateComponent(SoundStreaming)
126     Если (AudioComponent)
128       Записывает в AudioComponent->bIsUISound значение true
129       Записывает в AudioComponent->bAllowSpatialization значение false
130       Вызывает AudioComponent->SetVolumeMultiplier(1.5f)
132       Объявляет — const FSoftObjectPath VoiPSoundClassName = GetDefault<UAudioSettings>()->VoiPSoundClass;
133       Если (VoiPSoundClassName.IsValid())
135         Записывает в AudioComponent->SoundClassOverride значение LoadObject<USoundClass>(nullptr, *VoiPSoundClassName.ToString())
138     Иначе
140       Вызывает UE_LOGF(LogVoiceDecode, Warning, "Unable to create voice audio component!")
145 Возвращает AudioComponent
```

<a id="sym-558999"></a>

## CreateVoiceSynthComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 148 · function

```
UVoipListenerSynthComponent * CreateVoiceSynthComponent(UWorld * World,uint32 SampleRate)
```

AST · строки 148–177

```
150 Объявляет — UVoipListenerSynthComponent* SynthComponentPtr = nullptr;
152 Если (World)
154   Если (FAudioDeviceHandle AudioDeviceHandle = World->GetAudioDevice())
156     Записывает в SynthComponentPtr значение NewObject<UVoipListenerSynthComponent>()
157     Если (SynthComponentPtr)
159       Объявляет — const FSoftObjectPath VoiPSoundClassName = GetDefault<UAudioSettings>()->VoiPSoundClass;
160       Если (VoiPSoundClassName.IsValid())
162         Записывает в SynthComponentPtr->SoundClass значение LoadObject<USoundClass>(nullptr, *VoiPSoundClassName.ToString())
165       Записывает в SynthComponentPtr->bAlwaysPlay значение CvarAlwaysPlayVoipComponent
166       Вызывает SynthComponentPtr->RegisterComponentWithWorld(World)
167       Вызывает SynthComponentPtr->Initialize(SampleRate)
169     Иначе
171       Вызывает UE_LOGF(LogVoiceDecode, Warning, "Unable to create voice synth component!")
176 Возвращает SynthComponentPtr
```

<a id="sym-559000"></a>

## ApplyVoiceSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/OnlineSubsystemUtils.cpp, строка 179 · function

```
void ApplyVoiceSettings(UVoipListenerSynthComponent * InSynthComponent,const FVoiceSettings & InSettings)
```

AST · строки 179–223

```
181 Вызывает InSynthComponent->CreateAudioComponent()
183 Записывает в InSynthComponent->bAllowSpatialization значение true
184 Объявляет — UAudioComponent* AudioComponent = InSynthComponent->GetAudioComponent();
186 Вызывает check(AudioComponent != nullptr)
188 Если (InSettings.ComponentToAttachTo)
191   Вызывает check(AudioComponent->IsSimulatingPhysics() == false)
193   Если (AudioComponent->GetAttachParent() == nullptr)
195     Вызывает AudioComponent->SetupAttachment(InSettings.ComponentToAttachTo)
197   Иначе
199     Вызывает AudioComponent->AttachToComponent(InSettings.ComponentToAttachTo, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
204   Если (!AudioComponent->IsRegistered())
206     Вызывает AudioComponent->RegisterComponentWithWorld(InSettings.ComponentToAttachTo->GetWorld())
210     Записывает в AudioComponent->AudioDeviceID значение INDEX_NONE
214 Если (InSettings.AttenuationSettings != nullptr)
216   Записывает в InSynthComponent->AttenuationSettings значение InSettings.AttenuationSettings
219 Если (InSettings.SourceEffectChain != nullptr)
221   Записывает в InSynthComponent->SourceEffectChain значение InSettings.SourceEffectChain
```

