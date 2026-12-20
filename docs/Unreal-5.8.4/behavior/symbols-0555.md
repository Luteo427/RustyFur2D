# Записи 554001–555000

[По модулям](README.md) · [Предыдущий том](symbols-0554.md) · [Следующий том](symbols-0556.md)

<a id="sym-554001"></a>

## FUserManagerEOS::ShowWebURL

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 302 · prototype

```
bool FUserManagerEOS::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553868)

<a id="sym-554002"></a>

## FUserManagerEOS::CloseWebURL

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 303 · prototype

```
bool FUserManagerEOS::CloseWebURL()
```

[Разбор связанной реализации](symbols-0554.md#sym-553870)

<a id="sym-554003"></a>

## FUserManagerEOS::ShowProfileUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 304 · prototype

```
bool FUserManagerEOS::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553871)

<a id="sym-554004"></a>

## FUserManagerEOS::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 305 · prototype

```
bool FUserManagerEOS::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553873)

<a id="sym-554005"></a>

## FUserManagerEOS::ShowStoreUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 306 · prototype

```
bool FUserManagerEOS::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553874)

<a id="sym-554006"></a>

## FUserManagerEOS::ShowSendMessageUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 307 · prototype

```
bool FUserManagerEOS::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553876)

<a id="sym-554007"></a>

## FUserManagerEOS::ReadFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 311 · prototype

```
bool FUserManagerEOS::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553887)

Комментарий исходника

```
IOnlineFriends Interface
```

<a id="sym-554008"></a>

## FUserManagerEOS::DeleteFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 312 · prototype

```
bool FUserManagerEOS::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553896)

<a id="sym-554009"></a>

## FUserManagerEOS::SendInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 313 · prototype

```
bool FUserManagerEOS::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553898)

<a id="sym-554010"></a>

## FUserManagerEOS::AcceptInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 314 · prototype

```
bool FUserManagerEOS::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553900)

<a id="sym-554011"></a>

## FUserManagerEOS::RejectInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 315 · prototype

```
bool FUserManagerEOS::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553903)

<a id="sym-554012"></a>

## FUserManagerEOS::DeleteFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 316 · prototype

```
bool FUserManagerEOS::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553904)

<a id="sym-554013"></a>

## FUserManagerEOS::GetFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 317 · prototype

```
bool FUserManagerEOS::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0554.md#sym-553906)

<a id="sym-554014"></a>

## FUserManagerEOS::GetFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 318 · prototype

```
TSharedPtr<FOnlineFriend> FUserManagerEOS::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553908)

<a id="sym-554015"></a>

## FUserManagerEOS::IsFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 319 · prototype

```
bool FUserManagerEOS::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553909)

<a id="sym-554016"></a>

## FUserManagerEOS::QueryRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 320 · prototype

```
bool FUserManagerEOS::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0554.md#sym-553910)

<a id="sym-554017"></a>

## FUserManagerEOS::GetRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 321 · prototype

```
bool FUserManagerEOS::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0554.md#sym-553912)

<a id="sym-554018"></a>

## FUserManagerEOS::BlockPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 322 · prototype

```
bool FUserManagerEOS::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553913)

<a id="sym-554019"></a>

## FUserManagerEOS::UnblockPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 323 · prototype

```
bool FUserManagerEOS::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553915)

<a id="sym-554020"></a>

## FUserManagerEOS::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 324 · prototype

```
bool FUserManagerEOS::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553917)

<a id="sym-554021"></a>

## FUserManagerEOS::GetBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 325 · prototype

```
bool FUserManagerEOS::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0554.md#sym-553919)

<a id="sym-554022"></a>

## FUserManagerEOS::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 326 · prototype

```
void FUserManagerEOS::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553920)

<a id="sym-554023"></a>

## FUserManagerEOS::SetFriendAlias

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 327 · prototype

```
void FUserManagerEOS::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553892)

<a id="sym-554024"></a>

## FUserManagerEOS::DeleteFriendAlias

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 328 · prototype

```
void FUserManagerEOS::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553894)

<a id="sym-554025"></a>

## FUserManagerEOS::DumpRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 329 · prototype

```
void FUserManagerEOS::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553921)

<a id="sym-554026"></a>

## FUserManagerEOS::HandleFriendsExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 332 · prototype

```
bool FUserManagerEOS::HandleFriendsExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553922)

<a id="sym-554027"></a>

## FUserManagerEOS::SetPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 335 · prototype

```
void FUserManagerEOS::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553925)

Комментарий исходника

```
IOnlinePresence Interface
```

<a id="sym-554028"></a>

## FUserManagerEOS::QueryPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 336 · prototype

```
void FUserManagerEOS::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553927)

<a id="sym-554029"></a>

## FUserManagerEOS::GetCachedPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 337 · prototype

```
EOnlineCachedResult::Type FUserManagerEOS::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0554.md#sym-553932)

<a id="sym-554030"></a>

## FUserManagerEOS::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 338 · prototype

```
EOnlineCachedResult::Type FUserManagerEOS::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0554.md#sym-553933)

<a id="sym-554031"></a>

## FUserManagerEOS::QueryUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 342 · prototype

```
bool FUserManagerEOS::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

[Разбор связанной реализации](symbols-0554.md#sym-553934)

Комментарий исходника

```
IOnlineUser Interface
```

<a id="sym-554032"></a>

## FUserManagerEOS::GetAllUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 343 · prototype

```
bool FUserManagerEOS::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<class FOnlineUser>> & OutUsers)
```

[Разбор связанной реализации](symbols-0554.md#sym-553938)

<a id="sym-554033"></a>

## FUserManagerEOS::GetUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 344 · prototype

```
TSharedPtr<FOnlineUser> FUserManagerEOS::GetUserInfo(int32 LocalUserNum,const class FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553939)

<a id="sym-554034"></a>

## FUserManagerEOS::QueryUserIdMapping

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 345 · prototype

```
bool FUserManagerEOS::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate=FOnQueryUserMappingComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553941)

<a id="sym-554035"></a>

## FUserManagerEOS::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 346 · prototype

```
bool FUserManagerEOS::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate=FOnQueryExternalIdMappingsComplete ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553947)

<a id="sym-554036"></a>

## FUserManagerEOS::GetExternalIdMappings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 347 · prototype

```
void FUserManagerEOS::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

[Разбор связанной реализации](symbols-0554.md#sym-553949)

<a id="sym-554037"></a>

## FUserManagerEOS::GetExternalIdMapping

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 348 · prototype

```
FUniqueNetIdPtr FUserManagerEOS::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553950)

<a id="sym-554038"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 351 · prototype

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553820)

<a id="sym-554039"></a>

## FUserManagerEOS::GetLocalEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 352 · prototype

```
EOS_EpicAccountId FUserManagerEOS::GetLocalEpicAccountId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553821)

<a id="sym-554040"></a>

## FUserManagerEOS::GetLocalProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 353 · prototype

```
EOS_ProductUserId FUserManagerEOS::GetLocalProductUserId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553822)

<a id="sym-554041"></a>

## FUserManagerEOS::GetLocalUserNumFromUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 355 · prototype

```
int32 FUserManagerEOS::GetLocalUserNumFromUniqueNetId(const FUniqueNetId & NetId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553823)

<a id="sym-554042"></a>

## FUserManagerEOS::GetLocalUserNumFromEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 356 · prototype

```
int32 FUserManagerEOS::GetLocalUserNumFromEpicAccountId(const EOS_EpicAccountId & EpicAccountId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553824)

<a id="sym-554043"></a>

## FUserManagerEOS::GetLocalUserNumFromProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 357 · prototype

```
int32 FUserManagerEOS::GetLocalUserNumFromProductUserId(const EOS_ProductUserId & ProductUserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553825)

<a id="sym-554044"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 359 · prototype

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(const EOS_EpicAccountId & EpicAccountId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553826)

<a id="sym-554045"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 360 · prototype

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(const EOS_ProductUserId & ProductUserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553827)

<a id="sym-554046"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 362 · prototype

```
bool FUserManagerEOS::IsLocalUser(const FUniqueNetId & NetId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553828)

<a id="sym-554047"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 363 · prototype

```
bool FUserManagerEOS::IsLocalUser(const EOS_EpicAccountId & EpicAccountId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553829)

<a id="sym-554048"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 364 · prototype

```
bool FUserManagerEOS::IsLocalUser(const EOS_ProductUserId & ProductUserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553830)

<a id="sym-554049"></a>

## FUserManagerEOS::GetEpicAccountIdFromProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 370 · prototype

```
bool FUserManagerEOS::GetEpicAccountIdFromProductUserId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,EOS_EpicAccountId & OutEpicAccountId,FOnlineError & Error) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553831)

<a id="sym-554050"></a>

## FUserManagerEOS::ResolveUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 371 · prototype

```
void FUserManagerEOS::ResolveUniqueNetId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,const FResolveUniqueNetIdCallback & Callback) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553832)

<a id="sym-554051"></a>

## FUserManagerEOS::ResolveUniqueNetIds

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 372 · prototype

```
void FUserManagerEOS::ResolveUniqueNetIds(int32 LocalUserNum,const TArray<EOS_ProductUserId> & ProductUserIds,const FResolveUniqueNetIdsCallback & Callback) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553834)

<a id="sym-554052"></a>

## FUserManagerEOS::ResolveUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 373 · prototype

```
void FUserManagerEOS::ResolveUniqueNetId(int32 LocalUserNum,const EOS_EpicAccountId & EpicAccountId,const FResolveUniqueNetIdCallback & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553837)

<a id="sym-554053"></a>

## FUserManagerEOS::ResolveUniqueNetIds

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 374 · prototype

```
void FUserManagerEOS::ResolveUniqueNetIds(int32 LocalUserNum,const TArray<EOS_EpicAccountId> & EpicAccountId,const FResolveEpicAccountIdsCallback & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553839)

<a id="sym-554054"></a>

## FUserManagerEOS::GetLocalOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 376 · prototype

```
FOnlineUserPtr FUserManagerEOS::GetLocalOnlineUser(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553842)

<a id="sym-554055"></a>

## FUserManagerEOS::GetOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 377 · prototype

```
FOnlineUserPtr FUserManagerEOS::GetOnlineUser(EOS_ProductUserId UserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553843)

<a id="sym-554056"></a>

## FUserManagerEOS::GetOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 378 · prototype

```
FOnlineUserPtr FUserManagerEOS::GetOnlineUser(EOS_EpicAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553844)

<a id="sym-554057"></a>

## FUserManagerEOS::FUserManagerEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 383 · prototype

```
FUserManagerEOS::FUserManagerEOS()
```

Явное объявление · строки 383–383

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-554058"></a>

## FUserManagerEOS::ConnectLoginEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 385 · prototype

```
bool FUserManagerEOS::ConnectLoginEAS(int32 LocalUserNum,EOS_EpicAccountId AccountId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553795)

<a id="sym-554059"></a>

## FUserManagerEOS::LoginViaPersistentAuth

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 386 · prototype

```
void FUserManagerEOS::LoginViaPersistentAuth(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553774)

<a id="sym-554060"></a>

## FUserManagerEOS::LoginViaExternalAuth

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 387 · prototype

```
void FUserManagerEOS::LoginViaExternalAuth(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553776)

<a id="sym-554061"></a>

## FUserManagerEOS::CreateConnectedLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 388 · prototype

```
void FUserManagerEOS::CreateConnectedLogin(int32 LocalUserNum,EOS_EpicAccountId AccountId,EOS_ContinuanceToken Token)
```

[Разбор связанной реализации](symbols-0554.md#sym-553804)

<a id="sym-554062"></a>

## FUserManagerEOS::LinkEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 389 · prototype

```
void FUserManagerEOS::LinkEAS(int32 LocalUserNum,EOS_ContinuanceToken Token)
```

[Разбор связанной реализации](symbols-0554.md#sym-553787)

<a id="sym-554063"></a>

## FUserManagerEOS::AutoRefreshConnectLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 390 · prototype

```
void FUserManagerEOS::AutoRefreshConnectLogin(const EOS_Connect_AuthExpirationCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553798)

<a id="sym-554064"></a>

## FUserManagerEOS::ConnectLoginNoEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 391 · prototype

```
bool FUserManagerEOS::ConnectLoginNoEAS(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553793)

<a id="sym-554065"></a>

## FUserManagerEOS::FullLoginCallback

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 393 · prototype

```
void FUserManagerEOS::FullLoginCallback(int32 LocalUserNum,EOS_EpicAccountId AccountId,EOS_ProductUserId UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553806)

<a id="sym-554066"></a>

## FUserManagerEOS::FriendStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 394 · prototype

```
void FUserManagerEOS::FriendStatusChanged(const EOS_Friends_OnFriendsUpdateInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553878)

<a id="sym-554067"></a>

## FUserManagerEOS::FriendStatusChangedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 395 · prototype

```
void FUserManagerEOS::FriendStatusChangedImpl(EOS_EpicAccountId LocalUserId,EOS_EpicAccountId TargetUserId,EOS_EFriendsStatus PreviousStatus,EOS_EFriendsStatus CurrentStatus)
```

[Разбор связанной реализации](symbols-0554.md#sym-553880)

<a id="sym-554068"></a>

## FUserManagerEOS::AuthLoginStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 396 · prototype

```
void FUserManagerEOS::AuthLoginStatusChanged(const EOS_Auth_LoginStatusChangedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553765)

<a id="sym-554069"></a>

## FUserManagerEOS::ConnectLoginStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 397 · prototype

```
void FUserManagerEOS::ConnectLoginStatusChanged(const EOS_Connect_LoginStatusChangedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553767)

<a id="sym-554070"></a>

## FUserManagerEOS::PresenceChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 398 · prototype

```
void FUserManagerEOS::PresenceChanged(const EOS_Presence_PresenceChangedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553929)

<a id="sym-554071"></a>

## FUserManagerEOS::GetDefaultLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 400 · function

```
int32 FUserManagerEOS::GetDefaultLocalUser() const
```

AST · строки 400–400

```
400 Возвращает DefaultLocalUser
```

<a id="sym-554072"></a>

## FUserManagerEOS::GetBestDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 402 · prototype

```
FString FUserManagerEOS::GetBestDisplayName(EOS_EpicAccountId TargetUserId,const FStringView & RequestedPlatform) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553815)

<a id="sym-554073"></a>

## FUserManagerEOS::IsLocalUserValid

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 405 · prototype

```
bool FUserManagerEOS::IsLocalUserValid(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553778)

<a id="sym-554074"></a>

## FUserManagerEOS::GetLocalUserChecked

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 406 · prototype

```
FLocalUserEOS & FUserManagerEOS::GetLocalUserChecked(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553779)

<a id="sym-554075"></a>

## FUserManagerEOS::CallEOSAuthLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 408 · prototype

```
void FUserManagerEOS::CallEOSAuthLogin(int32 LocalUserNum,const FOnlineAccountCredentials & Credentials,bool bIsAutoLogin)
```

[Разбор связанной реализации](symbols-0554.md#sym-553780)

<a id="sym-554076"></a>

## FUserManagerEOS::CopyAndSaveEpicAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 409 · prototype

```
void FUserManagerEOS::CopyAndSaveEpicAuthToken(int32 LocalUserNum,const EOS_EpicAccountId & EpicAccountId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553782)

<a id="sym-554077"></a>

## FUserManagerEOS::OnEOSAuthLoginComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 410 · prototype

```
void FUserManagerEOS::OnEOSAuthLoginComplete(int32 LocalUserNum,const EOS_ELoginCredentialType LoginCredentialType,const bool bIsAutoLogin,const EOS_Auth_LoginCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0554.md#sym-553783)

<a id="sym-554078"></a>

## FUserManagerEOS::CallEOSConnectLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 411 · prototype

```
void FUserManagerEOS::CallEOSConnectLogin(int32 LocalUserNum,const FOnlineAccountCredentials & Credentials)
```

[Разбор связанной реализации](symbols-0554.md#sym-553791)

<a id="sym-554079"></a>

## FUserManagerEOS::CallEOSAuthLogout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 413 · prototype

```
void FUserManagerEOS::CallEOSAuthLogout(int32 LocalUserNum,FUniqueNetIdEOSPtr UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553808)

<a id="sym-554080"></a>

## FUserManagerEOS::CallEOSConnectLogout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 414 · prototype

```
void FUserManagerEOS::CallEOSConnectLogout(int32 LocalUserNum,FUniqueNetIdEOSPtr UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553811)

<a id="sym-554081"></a>

## FUserManagerEOS::AddLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 416 · prototype

```
FLocalUserEOS & FUserManagerEOS::AddLocalUser(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553845)

<a id="sym-554082"></a>

## FUserManagerEOS::UpdateLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 417 · prototype

```
FLocalUserEOS & FUserManagerEOS::UpdateLocalUser(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,EOS_ProductUserId UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553814)

<a id="sym-554083"></a>

## FUserManagerEOS::RemoveLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 418 · prototype

```
void FUserManagerEOS::RemoveLocalUser(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553846)

<a id="sym-554084"></a>

## FUserManagerEOS::AddRemotePlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 421 · prototype

```
void FUserManagerEOS::AddRemotePlayer(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,const FRemoteUserProcessedCallback & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553882)

<a id="sym-554085"></a>

## FUserManagerEOS::AddRemotePlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 423 · prototype

```
void FUserManagerEOS::AddRemotePlayers(int32 LocalUserNum,TArray<EOS_EpicAccountId> EpicAccountIds,const FRemoteUsersProcessedCallback & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553884)

<a id="sym-554086"></a>

## FUserManagerEOS::ReadUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 424 · prototype

```
void FUserManagerEOS::ReadUserInfo(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,const FRemoteUserProcessedCallback & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553936)

<a id="sym-554087"></a>

## FUserManagerEOS::AddFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 427 · prototype

```
FOnlineFriendEOSRef FUserManagerEOS::AddFriend(int32 LocalUserNum,const FUniqueNetIdEOS & FriendNetId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553881)

Комментарий исходника

```
This method does not call AddRemotePlayer, only registers an already existing remote player as a friend for a local user
```

<a id="sym-554088"></a>

## FUserManagerEOS::UpdateUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 429 · prototype

```
void FUserManagerEOS::UpdateUserInfo(IAttributeAccessInterfaceRef AttriubteAccessRef,EOS_EpicAccountId LocalId,EOS_EpicAccountId TargetId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553816)

<a id="sym-554089"></a>

## FUserManagerEOS::IsFriendQueryUserInfoOngoing

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 430 · prototype

```
bool FUserManagerEOS::IsFriendQueryUserInfoOngoing(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553890)

<a id="sym-554090"></a>

## FUserManagerEOS::ProcessReadFriendsListComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 431 · prototype

```
void FUserManagerEOS::ProcessReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0554.md#sym-553891)

<a id="sym-554091"></a>

## FUserManagerEOS::UpdatePresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 433 · prototype

```
void FUserManagerEOS::UpdatePresence(int32 LocalUserNum,EOS_EpicAccountId AccountId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553930)

<a id="sym-554092"></a>

## FUserManagerEOS::UpdateFriendPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 434 · prototype

```
void FUserManagerEOS::UpdateFriendPresence(const FUniqueNetIdEOSRef & FriendId,FOnlineUserPresenceRef Presence)
```

[Разбор связанной реализации](symbols-0554.md#sym-553931)

<a id="sym-554093"></a>

## FUserManagerEOS::GetPlatformAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 436 · prototype

```
void FUserManagerEOS::GetPlatformAuthToken(int32 LocalUserNum,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553769)

<a id="sym-554094"></a>

## FUserManagerEOS::GetPlatformDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 437 · prototype

```
FString FUserManagerEOS::GetPlatformDisplayName(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553771)

<a id="sym-554095"></a>

## FUserManagerEOS::GetEOSAuthTokenFilename

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 440 · prototype

```
FString FUserManagerEOS::GetEOSAuthTokenFilename()
```

[Разбор связанной реализации](symbols-0554.md#sym-553773)

Комментарий исходника

```
Get the file name for the Epic Auth Token file used in Persistent Auth
```

<a id="sym-554096"></a>

## FWindowsEOSHelpers::CreatePlatform

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/Windows/WindowsEOSHelpers.cpp, строка 14 · function

```
IEOSPlatformHandlePtr FWindowsEOSHelpers::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

AST · строки 14–32

```
16 Ветка препроцессора — #if WITH_EOS_RTC
17   Объявляет — const FTCHARToUTF8 Utf8XAudioPath(*IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/XAudio2_9/x64/xaudio2_9redist.dll"))));
19   Объявляет — EOS_Windows_RTCOptions WindowsRtcOptions = { 0 };
20   Записывает в WindowsRtcOptions.ApiVersion значение 1
21   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_WINDOWS_RTCOPTIONS_API_LATEST, 1)
22   Записывает в WindowsRtcOptions.XAudio29DllPath значение Utf8XAudioPath.Get()
24   Объявляет — EOS_Platform_RTCOptions* RTCOptions = const_cast<EOS_Platform_RTCOptions*>(PlatformOptions.RTCOptions);
25   Если (RTCOptions)
27     Записывает в RTCOptions->PlatformSpecificOptions значение &WindowsRtcOptions
31 Возвращает FEOSHelpers::CreatePlatform(PlatformOptions)
```

<a id="sym-554097"></a>

## FWindowsEOSHelpers::~FWindowsEOSHelpers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/Windows/WindowsEOSHelpers.h, строка 12 · prototype

```
FWindowsEOSHelpers::~FWindowsEOSHelpers()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554098"></a>

## FWindowsEOSHelpers::CreatePlatform

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/Windows/WindowsEOSHelpers.h, строка 14 · prototype

```
IEOSPlatformHandlePtr FWindowsEOSHelpers::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554096)

<a id="sym-554099"></a>

## UDEPRECATED_EOSArtifactSettings::UDEPRECATED_EOSArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 32 · function

```
UDEPRECATED_EOSArtifactSettings::UDEPRECATED_EOSArtifactSettings()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-554100"></a>

## FArtifactSettings::ToNative

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 66 · prototype

```
FEOSArtifactSettings FArtifactSettings::ToNative() const
```

[Разбор связанной реализации](symbols-0553.md#sym-552686)

<a id="sym-554101"></a>

## FEOSSettings::FEOSSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 72 · prototype

```
FEOSSettings::FEOSSettings()
```

[Разбор связанной реализации](symbols-0553.md#sym-552689)

<a id="sym-554102"></a>

## FEOSSettings::FEOSSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 75 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FEOSSettings::FEOSSettings(const FEOSSettings & Other)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554103"></a>

## FEOSSettings::FEOSSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 76 · prototype

```
FEOSSettings::FEOSSettings(FEOSSettings && Other)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554104"></a>

## UEOSSettings::GetSelectedArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 219 · prototype

```
UE_API bool UEOSSettings::GetSelectedArtifactSettings(FEOSArtifactSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552694)

Комментарий исходника

```
Get the settings for the selected artifact
```

<a id="sym-554105"></a>

## UEOSSettings::GetSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 221 · prototype

```
UE_API FEOSSettings UEOSSettings::GetSettings()
```

[Разбор связанной реализации](symbols-0553.md#sym-552690)

<a id="sym-554106"></a>

## UEOSSettings::ToNative

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 222 · prototype

```
UE_API FEOSSettings UEOSSettings::ToNative() const
```

[Разбор связанной реализации](symbols-0553.md#sym-552693)

<a id="sym-554107"></a>

## UEOSSettings::PostEditChangeProperty

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 226 · prototype

```
UE_API void UEOSSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0553.md#sym-552704)

<a id="sym-554108"></a>

## UEOSSettings::GetDefaultArtifactName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 229 · prototype

```
UE_API FString UEOSSettings::GetDefaultArtifactName()
```

[Разбор связанной реализации](symbols-0553.md#sym-552695)

<a id="sym-554109"></a>

## UEOSSettings::GetArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 231 · prototype

```
UE_API bool UEOSSettings::GetArtifactSettings(const FString & ArtifactName,FEOSArtifactSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552696)

<a id="sym-554110"></a>

## UEOSSettings::GetArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 232 · prototype

```
UE_API bool UEOSSettings::GetArtifactSettings(const FString & ArtifactName,const FString & SandboxId,FEOSArtifactSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552697)

<a id="sym-554111"></a>

## UEOSSettings::GetArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 233 · prototype

```
UE_API bool UEOSSettings::GetArtifactSettings(const FString & ArtifactName,const FString & SandboxId,const FString & DeploymentId,FEOSArtifactSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552698)

<a id="sym-554112"></a>

## UEOSSettings::GetArtifactSettingsImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 234 · prototype

```
UE_API bool UEOSSettings::GetArtifactSettingsImpl(const FString & ArtifactName,const TOptional<FString> & SandboxId,const TOptional<FString> & DeploymentId,FEOSArtifactSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552699)

<a id="sym-554113"></a>

## UEOSSettings::GetCachedArtifactSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 236 · prototype

```
UE_API const TArray<FEOSArtifactSettings> & UEOSSettings::GetCachedArtifactSettings()
```

[Разбор связанной реализации](symbols-0553.md#sym-552702)

<a id="sym-554114"></a>

## UEOSSettings::AutoGetSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 238 · prototype

```
UE_API FEOSSettings UEOSSettings::AutoGetSettings()
```

[Разбор связанной реализации](symbols-0553.md#sym-552691)

<a id="sym-554115"></a>

## UEOSSettings::ManualGetSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 239 · prototype

```
UE_API const FEOSSettings & UEOSSettings::ManualGetSettings()
```

[Разбор связанной реализации](symbols-0553.md#sym-552692)

<a id="sym-554116"></a>

## UEOSSettings::ModuleInit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 242 · prototype

```
UE_API void UEOSSettings::ModuleInit()
```

[Разбор связанной реализации](symbols-0553.md#sym-552705)

<a id="sym-554117"></a>

## UEOSSettings::ModuleShutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/EOSSettings.h, строка 243 · prototype

```
UE_API void UEOSSettings::ModuleShutdown()
```

[Разбор связанной реализации](symbols-0553.md#sym-552707)

<a id="sym-554118"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnQueryUniqueNetIdComplete,FUniqueNetIdEOSRef,const FOnlineError &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryUniqueNetIdComplete,FUniqueNetIdEOSRef,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-554119"></a>

## IOnlineSubsystemEOS::IOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 26 · function

```
IOnlineSubsystemEOS::IOnlineSubsystemEOS(FName InSubsystemName,FName InInstanceName)
```

AST · строки 26–26

```
26 Инициализирует — : FOnlineSubsystemImpl(InSubsystemName, InInstanceName)
26 Пустое тело функции.
```

<a id="sym-554120"></a>

## IOnlineSubsystemEOS::~IOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 27 · prototype

```
IOnlineSubsystemEOS::~IOnlineSubsystemEOS()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554121"></a>

## IOnlineSubsystemEOS::GetVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 29 · prototype

```
IVoiceChatUser * IOnlineSubsystemEOS::GetVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554122"></a>

## IOnlineSubsystemEOS::GetEOSPlatformHandle

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 30 · prototype

```
IEOSPlatformHandlePtr IOnlineSubsystemEOS::GetEOSPlatformHandle() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554123"></a>

## IOnlineSubsystemEOS::GetPlayerSanctionEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 31 · prototype

```
IOnlinePlayerSanctionEOSPtr IOnlineSubsystemEOS::GetPlayerSanctionEOSInterface() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554124"></a>

## IOnlineSubsystemEOS::GetPlayerReportEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 32 · prototype

```
IOnlinePlayerReportEOSPtr IOnlineSubsystemEOS::GetPlayerReportEOSInterface() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554125"></a>

## IOnlineSubsystemEOS::QueryUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/IOnlineSubsystemEOS.h, строка 34 · prototype

```
void IOnlineSubsystemEOS::QueryUniqueNetId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,const FOnQueryUniqueNetIdComplete & Callback)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554126"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerReportEOSInterface.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSendPlayerReportComplete,const bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSendPlayerReportComplete,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554127"></a>

## IOnlinePlayerReportEOS::~IOnlinePlayerReportEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerReportEOSInterface.h, строка 22 · prototype

```
IOnlinePlayerReportEOS::~IOnlinePlayerReportEOS()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554128"></a>

## IOnlinePlayerReportEOS::SendPlayerReport

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerReportEOSInterface.h, строка 59 · prototype

```
void IOnlinePlayerReportEOS::SendPlayerReport(const FUniqueNetId & LocalUserId,const FUniqueNetId & TargetUserId,FSendPlayerReportSettings && SendPlayerReportSettings,FOnSendPlayerReportComplete && Delegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554129"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCreatePlayerSanctionAppealComplete,const bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreatePlayerSanctionAppealComplete,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554130"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryActivePlayerSanctionsComplete,const bool)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryActivePlayerSanctionsComplete,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554131"></a>

## IOnlinePlayerSanctionEOS::~IOnlinePlayerSanctionEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 28 · prototype

```
IOnlinePlayerSanctionEOS::~IOnlinePlayerSanctionEOS()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554132"></a>

## IOnlinePlayerSanctionEOS::CreatePlayerSanctionAppeal

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 77 · prototype

```
void IOnlinePlayerSanctionEOS::CreatePlayerSanctionAppeal(const FUniqueNetId & LocalUserId,FPlayerSanctionAppealSettings && SanctionAppealSettings,FOnCreatePlayerSanctionAppealComplete && Delegate)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554133"></a>

## IOnlinePlayerSanctionEOS::QueryActivePlayerSanctions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 84 · prototype

```
void IOnlinePlayerSanctionEOS::QueryActivePlayerSanctions(const FUniqueNetId & LocalUserId,const FUniqueNetId & TargetUserId,FOnQueryActivePlayerSanctionsComplete && Delegate)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554134"></a>

## IOnlinePlayerSanctionEOS::GetCachedActivePlayerSanctions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/Interfaces/OnlinePlayerSanctionEOSInterface.h, строка 91 · prototype

```
EOnlineCachedResult::Type IOnlinePlayerSanctionEOS::GetCachedActivePlayerSanctions(const FUniqueNetId & TargetUserId,TArray<FOnlinePlayerSanction> & OutPlayerSanctions)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554135"></a>

## IUniqueNetIdEOS::GetEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/OnlineSubsystemEOSTypesPublic.h, строка 23 · prototype

```
const EOS_EpicAccountId IUniqueNetIdEOS::GetEpicAccountId() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554136"></a>

## IUniqueNetIdEOS::GetProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Public/OnlineSubsystemEOSTypesPublic.h, строка 28 · prototype

```
const EOS_ProductUserId IUniqueNetIdEOS::GetProductUserId() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554137"></a>

## FOnlineExternalUIFacebook::FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.cpp, строка 8 · function

```
FOnlineExternalUIFacebook::FOnlineExternalUIFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 8–11

```
8 Инициализирует — : FOnlineExternalUIFacebookCommon(InSubsystem)
10 Пустое тело функции.
```

<a id="sym-554138"></a>

## FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.cpp, строка 13 · function

```
FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-554139"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.cpp, строка 17 · function

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 17–40

```
19 Объявляет — IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface();
21 Если (FUniqueNetIdPtr UniqueNetId = OnlineIdentity->GetUniquePlayerId(ControllerIndex); UniqueNetId && UniqueNetId->IsValid())
23   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
24   Возвращает true
27 Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
28 Записывает в *DelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateLambda([this, DelegateHandle, Delegate](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString) { FOnlineError Error(bWasSuccessful); Error.SetFromErrorCode(ErrorString); Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error); IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface(); OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle); }))
38 Вызывает OnlineIdentity->Login(ControllerIndex, FOnlineAccountCredentials())
39 Возвращает true
```

<a id="sym-554140"></a>

## FOnlineExternalUIFacebook::ShowLoginUI::__anon3ca8c3a30102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.cpp, строка 29 · function

```
FOnlineExternalUIFacebook::ShowLoginUI::__anon3ca8c3a30102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString)
```

Лямбда AST · строки 29–37

```
28 Захват лямбды — [this, DelegateHandle, Delegate]
30 Объявляет — FOnlineError Error(bWasSuccessful);
31 Вызывает Error.SetFromErrorCode(ErrorString)
33 Вызывает Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error)
35 Объявляет — IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface();
36 Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
```

<a id="sym-554141"></a>

## FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.h, строка 31 · prototype

```
FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554138) · [вариант 2](symbols-0555.md#sym-554227) · [вариант 3](symbols-0555.md#sym-554650)

Комментарий исходника

```
Destructor.
```

<a id="sym-554142"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineExternalUIInterfaceFacebook.h, строка 34 · prototype

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554139) · [вариант 2](symbols-0555.md#sym-554228) · [вариант 3](symbols-0555.md#sym-554642)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554143"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineFriendsFacebook.cpp, строка 8 · function

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 8–11

```
9 Инициализирует — : FOnlineFriendsFacebookCommon(InSubsystem)
10 Пустое тело функции.
```

<a id="sym-554144"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineFriendsFacebook.cpp, строка 13 · function

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-554145"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineFriendsFacebook.h, строка 24 · prototype

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554143) · [вариант 2](symbols-0555.md#sym-554656)

Комментарий исходника

```
Constructor

@param InSubsystem Facebook subsystem being used
```

<a id="sym-554146"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineFriendsFacebook.h, строка 29 · prototype

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554144) · [вариант 2](symbols-0555.md#sym-554233) · [вариант 3](symbols-0555.md#sym-554657)

Комментарий исходника

```
Destructor
```

<a id="sym-554147"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineFriendsFacebook.h, строка 36 · prototype

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-554148"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 15 · function

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 15–28

```
16 Инициализирует — : FOnlineIdentityFacebookCommon(InSubsystem)
19 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("ScopeFields"), ScopeFields, GEngineIni)
21 Вызывает ScopeFields.AddUnique(TEXT(PERM_PUBLIC_PROFILE))
23 Объявляет — FOnFacebookLoginCompleteDelegate LoginDelegate = FOnFacebookLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityFacebook::OnLoginComplete);
24 Записывает в OnFBLoginCompleteHandle значение AddOnFacebookLoginCompleteDelegate_Handle(LoginDelegate)
26 Объявляет — FOnFacebookLogoutCompleteDelegate LogoutDelegate = FOnFacebookLogoutCompleteDelegate::CreateRaw(this, &FOnlineIdentityFacebook::OnLogoutComplete);
27 Записывает в OnFBLogoutCompleteHandle значение AddOnFacebookLogoutCompleteDelegate_Handle(LogoutDelegate)
```

<a id="sym-554149"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 30 · function

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 30–90

```
32 Объявляет — bool bTriggeredLogin = false;
33 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
34 Если (!bPendingOp)
36   Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
37   Если (LoginStatus == ELoginStatus::NotLoggedIn)
39     Записывает в LoginCompletionDelegate значение FOnInternalLoginComplete::CreateLambda( [this, LocalUserNum](EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions) { UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLoginComplete %s %s"), ToString(InResponseCode), *InAccessToken); if (InResponseCode == EFacebookLoginResponse::RESPONSE_OK && !InAccessToken.IsEmpty()) { TSharedPtr<FOnlineSharingFacebook> Sharing = StaticCastSharedPtr<FOnlineSharingFacebook>(FacebookSubsystem->GetSharingInterface()); Sharing->SetCurrentPermissions(GrantedPermissions, DeclinedPermissions); FOnProfileRequestComplete CompletionDelegate = FOnProfileRequestComplete::CreateLambda([this](int32 LocalUserNumFromRequest, bool bWasProfileRequestSuccessful, const FString& ErrorStr) { OnLoginAttemptComplete(LocalUserNumFromRequest, ErrorStr); }); ProfileRequest(LocalUserNum, InAccessToken, ProfileFields, CompletionDelegate); } else { FString ErrorStr; if (InResponseCode == EFacebookLoginResponse::RESPONSE_CANCELED) { ErrorStr = LOGIN_CANCELLED; } else { ErrorStr = FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode)); } OnLoginAttemptComplete(LocalUserNum, ErrorStr); } })
70     Объявляет — extern bool AndroidThunkCpp_Facebook_Login(const TArray<FString>&);
71     Записывает в bTriggeredLogin значение AndroidThunkCpp_Facebook_Login(ScopeFields)
72     Если (!bTriggeredLogin)
75       Вызывает OnLoginFailed()
78   Иначе
80     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *GetUniquePlayerId(LocalUserNum), TEXT("Already logged in"))
83 Иначе
85   Объявляет — FString ErrorStr = FString::Printf(TEXT("Operation already in progress"));
86   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
89 Возвращает bTriggeredLogin
```

<a id="sym-554150"></a>

## FOnlineIdentityFacebook::Login::__anonbefa74fb0102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 41 · function

```
FOnlineIdentityFacebook::Login::__anonbefa74fb0102(EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions)
```

Лямбда AST · строки 41–68

```
40 Захват лямбды — [this, LocalUserNum]
42 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLoginComplete %s %s"), ToString(InResponseCode), *InAccessToken)
43 Если (InResponseCode == EFacebookLoginResponse::RESPONSE_OK && !InAccessToken.IsEmpty())
46   Объявляет — TSharedPtr<FOnlineSharingFacebook> Sharing = StaticCastSharedPtr<FOnlineSharingFacebook>(FacebookSubsystem->GetSharingInterface());
47   Вызывает Sharing->SetCurrentPermissions(GrantedPermissions, DeclinedPermissions)
48   Объявляет — FOnProfileRequestComplete CompletionDelegate = FOnProfileRequestComplete::CreateLambda([this](int32 LocalUserNumFromRequest, bool bWasProfileRequestSuccessful, const FString& ErrorStr) { OnLoginAttemptComplete(LocalUserNumFromRequest, ErrorStr); });
53   Вызывает ProfileRequest(LocalUserNum, InAccessToken, ProfileFields, CompletionDelegate)
55 Иначе
57   Объявляет — FString ErrorStr;
58   Если (InResponseCode == EFacebookLoginResponse::RESPONSE_CANCELED)
60     Записывает в ErrorStr значение LOGIN_CANCELLED
62   Иначе
64     Записывает в ErrorStr значение FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode))
66   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-554151"></a>

## FOnlineIdentityFacebook::Login::__anonbefa74fb0102::__anonbefa74fb0202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 49 · function

```
FOnlineIdentityFacebook::Login::__anonbefa74fb0102::__anonbefa74fb0202(int32 LocalUserNumFromRequest, bool bWasProfileRequestSuccessful, const FString& ErrorStr)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Вызывает OnLoginAttemptComplete(LocalUserNumFromRequest, ErrorStr)
```

<a id="sym-554152"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 92 · function

```
void FOnlineIdentityFacebook::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

AST · строки 92–140

```
94 Объявляет — const FString ErrorStrCopy(ErrorStr);
96 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
98   Объявляет — extern FString AndroidThunkCpp_Facebook_GetAccessToken();
99   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Facebook login was successful %s"), *AndroidThunkCpp_Facebook_GetAccessToken())
100   Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
101   Вызывает check(UserId.IsValid())
103   Вызывает FacebookSubsystem->ExecuteNextTick([this, UserId, LocalUserNum, ErrorStrCopy]() { TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId); })
109 Иначе
111   Записывает в LogoutCompletionDelegate значение FOnInternalLogoutComplete::CreateLambda( [this, LocalUserNum, ErrorStrCopy](EFacebookLoginResponse InResponseCode) { UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Facebook login failed: %s"), *ErrorStrCopy); FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum); if (UserId.IsValid()) { // remove cached user account UserAccounts.Remove(UserId->ToString()); } else { UserId = FUniqueNetIdFacebook::EmptyId(); } // remove cached user id UserIds.Remove(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, ErrorStrCopy); })
133   Объявляет — extern bool AndroidThunkCpp_Facebook_Logout();
134   Если (!AndroidThunkCpp_Facebook_Logout())
137     Вызывает OnLogoutComplete(EFacebookLoginResponse::RESPONSE_ERROR)
```

<a id="sym-554153"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete::__anonbefa74fb0302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 104 · function

```
FOnlineIdentityFacebook::OnLoginAttemptComplete::__anonbefa74fb0302()
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [this, UserId, LocalUserNum, ErrorStrCopy]
105 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy)
106 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId)
```

<a id="sym-554154"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete::__anonbefa74fb0402

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 113 · function

```
FOnlineIdentityFacebook::OnLoginAttemptComplete::__anonbefa74fb0402(EFacebookLoginResponse InResponseCode)
```

Лямбда AST · строки 113–130

```
112 Захват лямбды — [this, LocalUserNum, ErrorStrCopy]
114 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Facebook login failed: %s"), *ErrorStrCopy)
116 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
117 Если (UserId.IsValid())
120   Вызывает UserAccounts.Remove(UserId->ToString())
122 Иначе
124   Записывает в UserId значение FUniqueNetIdFacebook::EmptyId()
127 Вызывает UserIds.Remove(LocalUserNum)
129 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, ErrorStrCopy)
```

<a id="sym-554155"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 142 · function

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 142–202

```
144 Объявляет — bool bTriggeredLogout = false;
145 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
146 Если (!bPendingOp)
148   Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
149   Если (LoginStatus == ELoginStatus::LoggedIn)
151     Записывает в LogoutCompletionDelegate значение FOnInternalLogoutComplete::CreateLambda( [this, LocalUserNum](EFacebookLoginResponse InResponseCode) { UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode)); FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum); if (UserId.IsValid()) { // remove cached user account UserAccounts.Remove(UserId->ToString()); } else { UserId = FUniqueNetIdFacebook::EmptyId(); } // remove cached user id UserIds.Remove(LocalUserNum); FacebookSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); }); })
175     Объявляет — extern bool AndroidThunkCpp_Facebook_Logout();
176     Записывает в bTriggeredLogout значение AndroidThunkCpp_Facebook_Logout()
177     Если (!bTriggeredLogout)
180       Вызывает OnLogoutComplete(EFacebookLoginResponse::RESPONSE_ERROR)
183   Иначе
185     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
188 Иначе
190   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Operation already in progress"))
193 Если (!bTriggeredLogout)
195   Вызывает FacebookSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, false); })
201 Возвращает bTriggeredLogout
```

<a id="sym-554156"></a>

## FOnlineIdentityFacebook::Logout::__anonbefa74fb0502

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 153 · function

```
FOnlineIdentityFacebook::Logout::__anonbefa74fb0502(EFacebookLoginResponse InResponseCode)
```

Лямбда AST · строки 153–173

```
152 Захват лямбды — [this, LocalUserNum]
154 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode))
155 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
156 Если (UserId.IsValid())
159   Вызывает UserAccounts.Remove(UserId->ToString())
161 Иначе
163   Записывает в UserId значение FUniqueNetIdFacebook::EmptyId()
166 Вызывает UserIds.Remove(LocalUserNum)
168 Вызывает FacebookSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); })
```

<a id="sym-554157"></a>

## FOnlineIdentityFacebook::Logout::__anonbefa74fb0502::__anonbefa74fb0602

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 169 · function

```
FOnlineIdentityFacebook::Logout::__anonbefa74fb0502::__anonbefa74fb0602()
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [this, UserId, LocalUserNum]
170 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
171 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-554158"></a>

## FOnlineIdentityFacebook::Logout::__anonbefa74fb0702

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 196 · function

```
FOnlineIdentityFacebook::Logout::__anonbefa74fb0702()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [this, LocalUserNum]
197 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-554159"></a>

## FOnlineIdentityFacebook::OnLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 204 · function

```
void FOnlineIdentityFacebook::OnLoginComplete(EFacebookLoginResponse InResponseCode,const FString & InAccessToken,const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

AST · строки 204–209

```
206 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnLoginComplete %s %s"), ToString(InResponseCode), *InAccessToken)
207 Вызывает LoginCompletionDelegate.ExecuteIfBound(InResponseCode, InAccessToken, GrantedPermissions, DeclinedPermissions)
208 Вызывает LoginCompletionDelegate.Unbind()
```

<a id="sym-554160"></a>

## FOnlineIdentityFacebook::OnLoginFailed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 211 · function

```
void FOnlineIdentityFacebook::OnLoginFailed()
```

AST · строки 211–216

```
213 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnLoginFailed"))
214 Вызывает LoginCompletionDelegate.ExecuteIfBound(EFacebookLoginResponse::RESPONSE_ERROR, "", {}, {})
215 Вызывает LoginCompletionDelegate.Unbind()
```

<a id="sym-554161"></a>

## FOnlineIdentityFacebook::OnLogoutComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 218 · function

```
void FOnlineIdentityFacebook::OnLogoutComplete(EFacebookLoginResponse InResponseCode)
```

AST · строки 218–223

```
220 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnLogoutComplete %s"), ToString(InResponseCode))
221 Вызывает LogoutCompletionDelegate.ExecuteIfBound(InResponseCode)
222 Вызывает LogoutCompletionDelegate.Unbind()
```

<a id="sym-554162"></a>

## AndroidThunkCpp_Facebook_GetAccessToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 227 · function

```
FString AndroidThunkCpp_Facebook_GetAccessToken()
```

AST · строки 227–242

```
229 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("AndroidThunkCpp_Facebook_GetAccessToken"))
231 Объявляет — FString AccessToken;
232 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
234   Объявляет — const bool bIsOptional = false;
235   Объявляет — static jmethodID FacebookGetAccessTokenMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Facebook_GetAccessToken", "()Ljava/lang/String;", bIsOptional);
236   Вызывает CHECK_JNI_METHOD(FacebookGetAccessTokenMethod)
238   Записывает в AccessToken значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FacebookGetAccessTokenMethod))
241 Возвращает AccessToken
```

<a id="sym-554163"></a>

## AndroidThunkCpp_Facebook_Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 244 · function

```
bool AndroidThunkCpp_Facebook_Login(const TArray<FString> & InScopeFields)
```

AST · строки 244–266

```
246 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("AndroidThunkCpp_Facebook_Login"))
247 Объявляет — bool bSuccess = false;
248 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
250   Объявляет — const bool bIsOptional = false;
251   Объявляет — static jmethodID FacebookLoginMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Facebook_Login", "([Ljava/lang/String;)Z", bIsOptional);
252   Вызывает CHECK_JNI_METHOD(FacebookLoginMethod)
255   Объявляет — auto ScopeIDArray = NewScopedJavaObject(Env, (jobjectArray)Env->NewObjectArray(InScopeFields.Num(), FJavaWrapper::JavaStringClass, nullptr));
256   Цикл — for (uint32 Param = 0; Param < InScopeFields.Num(); Param++)
258     Объявляет — auto StringValue = FJavaHelper::ToJavaString(Env, InScopeFields[Param]);
259     Вызывает Env->SetObjectArrayElement(*ScopeIDArray, Param, *StringValue)
262   Записывает в bSuccess значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FacebookLoginMethod, *ScopeIDArray)
265 Возвращает bSuccess
```

<a id="sym-554164"></a>

## UE::Jni::FFacebookLogin::nativeLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 268 · function

```
void JNICALL UE::Jni::FFacebookLogin::nativeLoginComplete(JNIEnv * jenv,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

Границы Ctags · строки 268–296

```
270 Объявляет — EFacebookLoginResponse LoginResponse = (EFacebookLoginResponse)responseCode;
272 Объявляет — auto AccessToken = FJavaHelper::FStringFromParam(jenv, accessToken);
273 Объявляет — TArray<FString> GrantedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, grantedPermissions);
274 Объявляет — TArray<FString> DeclinedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, declinedPermissions);
276 Вызывает UE_LOG_ONLINE_IDENTITY(VeryVerbose, TEXT("nativeLoginComplete Response: %d Token: %s"), (int)LoginResponse, *AccessToken)
278 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.ProcessFacebookLogin"), STAT_FSimpleDelegateGraphTask_ProcessFacebookLogin, STATGROUP_TaskGraphTasks)
279 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook login completed %s\n"), ToString(LoginResponse)); if (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM)) { FOnlineIdentityFacebookPtr IdentityFBInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(OnlineSub->GetIdentityInterface()); if (IdentityFBInt.IsValid()) { IdentityFBInt->TriggerOnFacebookLoginCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions); } } }), GET_STATID(STAT_FSimpleDelegateGraphTask_ProcessFacebookLogin), nullptr, ENamedThreads::GameThread )
```

<a id="sym-554165"></a>

## UE::Jni::FFacebookLogin::nativeLoginComplete::__anonbefa74fb0802

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 281 · function

```
UE::Jni::FFacebookLogin::nativeLoginComplete::__anonbefa74fb0802()
```

Лямбда AST · строки 281–291

```
280 Захват лямбды — [=]
282 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook login completed %s\n"), ToString(LoginResponse))
283 Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM))
285   Объявляет — FOnlineIdentityFacebookPtr IdentityFBInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(OnlineSub->GetIdentityInterface());
286   Если (IdentityFBInt.IsValid())
288     Вызывает IdentityFBInt->TriggerOnFacebookLoginCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions)
```

<a id="sym-554166"></a>

## AndroidThunkCpp_Facebook_Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 298 · function

```
bool AndroidThunkCpp_Facebook_Logout()
```

AST · строки 298–311

```
300 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("AndroidThunkCpp_Facebook_Logout"))
301 Объявляет — bool bSuccess = false;
302 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
304   Объявляет — const bool bIsOptional = false;
305   Объявляет — static jmethodID FacebookLogoutMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Facebook_Logout", "()Z", bIsOptional);
306   Вызывает CHECK_JNI_METHOD(FacebookLogoutMethod)
307   Записывает в bSuccess значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FacebookLogoutMethod)
310 Возвращает bSuccess
```

<a id="sym-554167"></a>

## UE::Jni::FFacebookLogin::nativeLogoutComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 313 · function

```
void JNICALL UE::Jni::FFacebookLogin::nativeLogoutComplete(JNIEnv * jenv,jobject thiz,jsize responseCode)
```

Границы Ctags · строки 313–336

```
315 Объявляет — EFacebookLoginResponse LogoutResponse = (EFacebookLoginResponse)responseCode;
316 Вызывает UE_LOG_ONLINE_IDENTITY(VeryVerbose, TEXT("nativeLogoutComplete %s"), ToString(LogoutResponse))
318 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.ProcessFacebookLogout"), STAT_FSimpleDelegateGraphTask_ProcessFacebookLogout, STATGROUP_TaskGraphTasks)
319 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook logout completed %s\n"), ToString(LogoutResponse)); if (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM)) { FOnlineIdentityFacebookPtr IdentityFBInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(OnlineSub->GetIdentityInterface()); if (IdentityFBInt.IsValid()) { IdentityFBInt->TriggerOnFacebookLogoutCompleteDelegates(LogoutResponse); } } }), GET_STATID(STAT_FSimpleDelegateGraphTask_ProcessFacebookLogout), nullptr, ENamedThreads::GameThread )
```

<a id="sym-554168"></a>

## UE::Jni::FFacebookLogin::nativeLogoutComplete::__anonbefa74fb0902

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.cpp, строка 321 · function

```
UE::Jni::FFacebookLogin::nativeLogoutComplete::__anonbefa74fb0902()
```

Лямбда AST · строки 321–331

```
320 Захват лямбды — [=]
322 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook logout completed %s\n"), ToString(LogoutResponse))
323 Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM))
325   Объявляет — FOnlineIdentityFacebookPtr IdentityFBInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(OnlineSub->GetIdentityInterface());
326   Если (IdentityFBInt.IsValid())
328     Вызывает IdentityFBInt->TriggerOnFacebookLogoutCompleteDelegates(LogoutResponse)
```

<a id="sym-554169"></a>

## ToString

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 23 · function

```
const TCHAR * ToString(EFacebookLoginResponse Response)
```

AST · строки 23–36

```
25 Выбор ветви — switch (Response)
27   Ветка EFacebookLoginResponse::RESPONSE_OK
28     Возвращает TEXT("RESPONSE_OK")
29   Ветка EFacebookLoginResponse::RESPONSE_CANCELED
30     Возвращает TEXT("RESPONSE_CANCELED")
31   Ветка EFacebookLoginResponse::RESPONSE_ERROR
32     Возвращает TEXT("RESPONSE_ERROR")
35 Возвращает TEXT("")
```

<a id="sym-554170"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnFacebookLoginComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFacebookLoginComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-554171"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnFacebookLogoutComplete,EFacebookLoginResponse)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFacebookLogoutComplete,EFacebookLoginResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554172"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 69 · prototype

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554149) · [вариант 2](symbols-0555.md#sym-554246) · [вариант 3](symbols-0555.md#sym-554662)

<a id="sym-554173"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 70 · prototype

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554155) · [вариант 2](symbols-0555.md#sym-554671)

<a id="sym-554174"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 74 · prototype

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554148) · [вариант 2](symbols-0555.md#sym-554239) · [вариант 3](symbols-0555.md#sym-554661)

<a id="sym-554175"></a>

## FOnlineIdentityFacebook::~FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 79 · function

```
FOnlineIdentityFacebook::~FOnlineIdentityFacebook()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-554176"></a>

## FOnlineIdentityFacebook::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 100 · prototype

```
FOnlineIdentityFacebook::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnFacebookLogoutComplete,EFacebookLoginResponse)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired internally when the Java Facebook SDK has completed, notifying any OSS listeners
Not meant for external use

@param InResponseCode response from the FacebookSDK
```

<a id="sym-554177"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 106 · prototype

```
void FOnlineIdentityFacebook::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554152)

Комментарий исходника

```
Last function called for any single login attempt
```

<a id="sym-554178"></a>

## FOnlineIdentityFacebook::OnLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 109 · prototype

```
void FOnlineIdentityFacebook::OnLoginComplete(EFacebookLoginResponse InResponseCode,const FString & InAccessToken,const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554159)

Комментарий исходника

```
Generic handler for the Java SDK login callback
```

<a id="sym-554179"></a>

## FOnlineIdentityFacebook::OnLoginFailed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 111 · prototype

```
void FOnlineIdentityFacebook::OnLoginFailed()
```

[Разбор связанной реализации](symbols-0555.md#sym-554160)

<a id="sym-554180"></a>

## FOnlineIdentityFacebook::OnLogoutComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 113 · prototype

```
void FOnlineIdentityFacebook::OnLogoutComplete(EFacebookLoginResponse InResponseCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554161)

Комментарий исходника

```
Generic handler for the Java SDK logout callback
```

<a id="sym-554181"></a>

## FOnlineIdentityFacebook::DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 116 · prototype

```
FOnlineIdentityFacebook::DECLARE_DELEGATE_FourParams(FOnInternalLoginComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLoginComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-554182"></a>

## FOnlineIdentityFacebook::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineIdentityFacebook.h, строка 119 · prototype

```
FOnlineIdentityFacebook::DECLARE_DELEGATE_OneParam(FOnInternalLogoutComplete,EFacebookLoginResponse)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLogoutComplete,EFacebookLoginResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554183"></a>

## UE::Jni::FFacebookLogin::nativeLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineJniFacebookLogin.h, строка 15 · prototype

```
void JNICALL UE::Jni::FFacebookLogin::nativeLoginComplete(JNIEnv * env,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554164)

<a id="sym-554184"></a>

## UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineJniFacebookLogin.h, строка 16 · prototype

```
void JNICALL UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete(JNIEnv * env,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554196)

<a id="sym-554185"></a>

## UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineJniFacebookLogin.h, строка 17 · prototype

```
void JNICALL UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete(JNIEnv * env,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554199)

<a id="sym-554186"></a>

## UE::Jni::FFacebookLogin::nativeLogoutComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineJniFacebookLogin.h, строка 18 · prototype

```
void JNICALL UE::Jni::FFacebookLogin::nativeLogoutComplete(JNIEnv * env,jobject thiz,jsize responseCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554167)

<a id="sym-554187"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 15 · function

```
FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 15–20

```
16 Инициализирует — : FOnlineSharingFacebookCommon(InSubsystem)
18 Объявляет — FOnFacebookRequestPermissionsOpCompleteDelegate RequestPermissionsOpDelegate = FOnFacebookRequestPermissionsOpCompleteDelegate::CreateRaw(this, &FOnlineSharingFacebook::OnPermissionsOpComplete);
19 Записывает в OnFBRequestPermissionsOpCompleteHandle значение AddOnFacebookRequestPermissionsOpCompleteDelegate_Handle(RequestPermissionsOpDelegate)
```

<a id="sym-554188"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 22 · function

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-554189"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 26 · function

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 26–80

```
28 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::ReadPermissionMask) == EOnlineSharingCategory::None)
30 Объявляет — bool bTriggeredRequest = false;
31 Объявляет — bool bPendingOp = PermissionsOpCompletionDelegate.IsBound();
32 Если (!bPendingOp)
34   Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
35   Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
38     Объявляет — TArray<FSharingPermission> PermissionsNeeded;
39     Объявляет — const bool bHasPermission = CurrentPermissions.HasPermission(NewPermissions, PermissionsNeeded);
40     Если (!bHasPermission)
42       Записывает в PermissionsOpCompletionDelegate значение FOnPermissionsOpComplete::CreateLambda([this, LocalUserNum](EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions) { UE_LOG_ONLINE(Display, TEXT("RequestNewReadPermissions : %s"), ToString(InResponseCode)); const bool bIsOk = (InResponseCode == EFacebookLoginResponse::RESPONSE_OK); if (bIsOk) { CurrentPermissions.RefreshPermissions(GrantedPermissions, DeclinedPermissions); } TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, bIsOk); })
53       Объявляет — extern bool AndroidThunkCpp_Facebook_RequestReadPermissions(const TArray<FSharingPermission>&);
54       Записывает в bTriggeredRequest значение AndroidThunkCpp_Facebook_RequestReadPermissions(PermissionsNeeded)
55       Если (!bTriggeredRequest)
58         Вызывает OnPermissionsOpFailed()
61     Иначе
64       Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, true)
67   Иначе
70     Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false)
73 Иначе
75   Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("Operation already in progress"))
76   Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false)
79 Возвращает bTriggeredRequest
```

<a id="sym-554190"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions::__anon89723ffd0102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 43 · function

```
FOnlineSharingFacebook::RequestNewReadPermissions::__anon89723ffd0102(EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions)
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — [this, LocalUserNum]
44 Вызывает UE_LOG_ONLINE(Display, TEXT("RequestNewReadPermissions : %s"), ToString(InResponseCode))
45 Объявляет — const bool bIsOk = (InResponseCode == EFacebookLoginResponse::RESPONSE_OK);
46 Если (bIsOk)
48   Вызывает CurrentPermissions.RefreshPermissions(GrantedPermissions, DeclinedPermissions)
50 Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, bIsOk)
```

<a id="sym-554191"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 82 · function

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 82–136

```
84 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::PublishPermissionMask) == EOnlineSharingCategory::None)
86 Объявляет — bool bTriggeredRequest = false;
87 Объявляет — bool bPendingOp = PermissionsOpCompletionDelegate.IsBound();
88 Если (!bPendingOp)
90   Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
91   Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
94     Объявляет — TArray<FSharingPermission> PermissionsNeeded;
95     Объявляет — const bool bHasPermission = CurrentPermissions.HasPermission(NewPermissions, PermissionsNeeded);
96     Если (!bHasPermission)
98       Записывает в PermissionsOpCompletionDelegate значение FOnPermissionsOpComplete::CreateLambda([this, LocalUserNum](EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions) { UE_LOG_ONLINE(Display, TEXT("RequestNewPublishPermissions : %s"), ToString(InResponseCode)); const bool bIsOk = (InResponseCode == EFacebookLoginResponse::RESPONSE_OK); if (bIsOk) { CurrentPermissions.RefreshPermissions(GrantedPermissions, DeclinedPermissions); } TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, bIsOk); })
109       Объявляет — extern bool AndroidThunkCpp_Facebook_RequestPublishPermissions(const TArray<FSharingPermission>&);
110       Записывает в bTriggeredRequest значение AndroidThunkCpp_Facebook_RequestPublishPermissions(PermissionsNeeded)
111       Если (!bTriggeredRequest)
114         Вызывает OnPermissionsOpFailed()
117     Иначе
120       Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, true)
123   Иначе
126     Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false)
129 Иначе
131   Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("Operation already in progress"))
132   Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false)
135 Возвращает bTriggeredRequest
```

<a id="sym-554192"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions::__anon89723ffd0202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 99 · function

```
FOnlineSharingFacebook::RequestNewPublishPermissions::__anon89723ffd0202(EFacebookLoginResponse InResponseCode, const FString& InAccessToken, const TArray<FString>& GrantedPermissions, const TArray<FString>& DeclinedPermissions)
```

Лямбда AST · строки 99–107

```
98 Захват лямбды — [this, LocalUserNum]
100 Вызывает UE_LOG_ONLINE(Display, TEXT("RequestNewPublishPermissions : %s"), ToString(InResponseCode))
101 Объявляет — const bool bIsOk = (InResponseCode == EFacebookLoginResponse::RESPONSE_OK);
102 Если (bIsOk)
104   Вызывает CurrentPermissions.RefreshPermissions(GrantedPermissions, DeclinedPermissions)
106 Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, bIsOk)
```

<a id="sym-554193"></a>

## FOnlineSharingFacebook::OnPermissionsOpFailed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 138 · function

```
void FOnlineSharingFacebook::OnPermissionsOpFailed()
```

AST · строки 138–143

```
140 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("OnPermissionsOpFailed"))
141 Вызывает PermissionsOpCompletionDelegate.ExecuteIfBound(EFacebookLoginResponse::RESPONSE_ERROR, TEXT(""), {}, {})
142 Вызывает PermissionsOpCompletionDelegate.Unbind()
```

<a id="sym-554194"></a>

## FOnlineSharingFacebook::OnPermissionsOpComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 145 · function

```
void FOnlineSharingFacebook::OnPermissionsOpComplete(EFacebookLoginResponse InResponseCode,const FString & InAccessToken,const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

AST · строки 145–150

```
147 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("OnPermissionsOpComplete %s %s"), ToString(InResponseCode), *InAccessToken)
148 Вызывает PermissionsOpCompletionDelegate.ExecuteIfBound(InResponseCode, InAccessToken, GrantedPermissions, DeclinedPermissions)
149 Вызывает PermissionsOpCompletionDelegate.Unbind()
```

<a id="sym-554195"></a>

## AndroidThunkCpp_Facebook_RequestReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 154 · function

```
bool AndroidThunkCpp_Facebook_RequestReadPermissions(const TArray<FSharingPermission> & InNewPermissions)
```

AST · строки 154–176

```
156 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("AndroidThunkCpp_Facebook_RequestReadPermissions"))
157 Объявляет — bool bSuccess = false;
158 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
160   Объявляет — const bool bIsOptional = false;
161   Объявляет — static jmethodID FacebookRequestReadMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Facebook_RequestReadPermissions", "([Ljava/lang/String;)Z", bIsOptional);
162   Вызывает CHECK_JNI_METHOD(FacebookRequestReadMethod)
165   Объявляет — auto PermsIDArray = NewScopedJavaObject(Env, (jobjectArray)Env->NewObjectArray(InNewPermissions.Num(), FJavaWrapper::JavaStringClass, nullptr));
166   Цикл — for (uint32 Param = 0; Param < InNewPermissions.Num(); Param++)
168     Объявляет — auto StringValue = FJavaHelper::ToJavaString(Env, InNewPermissions[Param].Name);
169     Вызывает Env->SetObjectArrayElement(*PermsIDArray, Param, *StringValue)
172   Записывает в bSuccess значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FacebookRequestReadMethod, *PermsIDArray)
175 Возвращает bSuccess
```

<a id="sym-554196"></a>

## UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 178 · function

```
void JNICALL UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete(JNIEnv * jenv,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

Границы Ctags · строки 178–206

```
180 Объявляет — EFacebookLoginResponse LoginResponse = (EFacebookLoginResponse)responseCode;
182 Объявляет — auto AccessToken = FJavaHelper::FStringFromParam(jenv, accessToken);
183 Объявляет — TArray<FString> GrantedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, grantedPermissions);
184 Объявляет — TArray<FString> DeclinedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, declinedPermissions);
186 Вызывает UE_LOG_ONLINE_SHARING(VeryVerbose, TEXT("nativeRequestReadPermissionsComplete Response: %d Token: %s"), (int)LoginResponse, *AccessToken)
188 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.ProcessFacebookReadPermissions"), STAT_FSimpleDelegateGraphTask_ProcessFacebookReadPermissions, STATGROUP_TaskGraphTasks)
189 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook request read permissions completed %s\n"), ToString(LoginResponse)); if (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM)) { FOnlineSharingFacebookPtr SharingFBInt = StaticCastSharedPtr<FOnlineSharingFacebook>(OnlineSub->GetSharingInterface()); if (SharingFBInt.IsValid()) { SharingFBInt->TriggerOnFacebookRequestPermissionsOpCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions); } } }), GET_STATID(STAT_FSimpleDelegateGraphTask_ProcessFacebookReadPermissions), nullptr, ENamedThreads::GameThread )
```

<a id="sym-554197"></a>

## UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete::__anon89723ffd0302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 191 · function

```
UE::Jni::FFacebookLogin::nativeRequestReadPermissionsComplete::__anon89723ffd0302()
```

Лямбда AST · строки 191–201

```
190 Захват лямбды — [=]
192 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook request read permissions completed %s\n"), ToString(LoginResponse))
193 Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM))
195   Объявляет — FOnlineSharingFacebookPtr SharingFBInt = StaticCastSharedPtr<FOnlineSharingFacebook>(OnlineSub->GetSharingInterface());
196   Если (SharingFBInt.IsValid())
198     Вызывает SharingFBInt->TriggerOnFacebookRequestPermissionsOpCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions)
```

<a id="sym-554198"></a>

## AndroidThunkCpp_Facebook_RequestPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 208 · function

```
bool AndroidThunkCpp_Facebook_RequestPublishPermissions(const TArray<FSharingPermission> & InNewPermissions)
```

AST · строки 208–230

```
210 Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("AndroidThunkCpp_Facebook_RequestPublishPermissions"))
211 Объявляет — bool bSuccess = false;
212 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
214   Объявляет — const bool bIsOptional = false;
215   Объявляет — static jmethodID FacebookRequestPublishMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_Facebook_RequestPublishPermissions", "([Ljava/lang/String;)Z", bIsOptional);
216   Вызывает CHECK_JNI_METHOD(FacebookRequestPublishMethod)
219   Объявляет — auto PermsIDArray = NewScopedJavaObject(Env, (jobjectArray)Env->NewObjectArray(InNewPermissions.Num(), FJavaWrapper::JavaStringClass, nullptr));
220   Цикл — for (uint32 Param = 0; Param < InNewPermissions.Num(); Param++)
222     Объявляет — auto StringValue = FJavaHelper::ToJavaString(Env, InNewPermissions[Param].Name);
223     Вызывает Env->SetObjectArrayElement(*PermsIDArray, Param, *StringValue)
226   Записывает в bSuccess значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FacebookRequestPublishMethod, *PermsIDArray)
229 Возвращает bSuccess
```

<a id="sym-554199"></a>

## UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 232 · function

```
void JNICALL UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete(JNIEnv * jenv,jobject thiz,jsize responseCode,jstring accessToken,Java::Lang::TArray<jstring> * grantedPermissions,Java::Lang::TArray<jstring> * declinedPermissions)
```

Границы Ctags · строки 232–260

```
234 Объявляет — EFacebookLoginResponse LoginResponse = (EFacebookLoginResponse)responseCode;
236 Объявляет — auto AccessToken = FJavaHelper::FStringFromParam(jenv, accessToken);
237 Объявляет — TArray<FString> GrantedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, grantedPermissions);
238 Объявляет — TArray<FString> DeclinedPermissions = FJavaHelper::ObjectArrayToFStringTArray(jenv, declinedPermissions);
240 Вызывает UE_LOG_ONLINE_SHARING(VeryVerbose, TEXT("nativeRequestPublishPermissionsComplete Response: %d Token: %s"), (int)LoginResponse, *AccessToken)
242 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.ProcessFacebookPublishPermissions"), STAT_FSimpleDelegateGraphTask_ProcessFacebookPublishPermissions, STATGROUP_TaskGraphTasks)
243 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook request publish permissions completed %s\n"), ToString(LoginResponse)); if (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM)) { FOnlineSharingFacebookPtr SharingFBInt = StaticCastSharedPtr<FOnlineSharingFacebook>(OnlineSub->GetSharingInterface()); if (SharingFBInt.IsValid()) { SharingFBInt->TriggerOnFacebookRequestPermissionsOpCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions); } } }), GET_STATID(STAT_FSimpleDelegateGraphTask_ProcessFacebookPublishPermissions), nullptr, ENamedThreads::GameThread )
```

<a id="sym-554200"></a>

## UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete::__anon89723ffd0402

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.cpp, строка 245 · function

```
UE::Jni::FFacebookLogin::nativeRequestPublishPermissionsComplete::__anon89723ffd0402()
```

Лямбда AST · строки 245–255

```
244 Захват лямбды — [=]
246 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Facebook request publish permissions completed %s\n"), ToString(LoginResponse))
247 Если (IOnlineSubsystem* const OnlineSub = IOnlineSubsystem::Get(FACEBOOK_SUBSYSTEM))
249   Объявляет — FOnlineSharingFacebookPtr SharingFBInt = StaticCastSharedPtr<FOnlineSharingFacebook>(OnlineSub->GetSharingInterface());
250   Если (SharingFBInt.IsValid())
252     Вызывает SharingFBInt->TriggerOnFacebookRequestPermissionsOpCompleteDelegates(LoginResponse, AccessToken, GrantedPermissions, DeclinedPermissions)
```

<a id="sym-554201"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnFacebookRequestPermissionsOpComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFacebookRequestPermissionsOpComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-554202"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 30 · prototype

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554189) · [вариант 2](symbols-0555.md#sym-554271) · [вариант 3](symbols-0555.md#sym-554690)

Комментарий исходника

```
~ Begin IOnlineSharing Interface
```

<a id="sym-554203"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 31 · prototype

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554191) · [вариант 2](symbols-0555.md#sym-554273) · [вариант 3](symbols-0555.md#sym-554692)

<a id="sym-554204"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 37 · prototype

```
FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554187) · [вариант 2](symbols-0555.md#sym-554688)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554205"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 42 · prototype

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554188) · [вариант 2](symbols-0555.md#sym-554269) · [вариант 3](symbols-0555.md#sym-554689)

Комментарий исходника

```
Default destructor
```

<a id="sym-554206"></a>

## FOnlineSharingFacebook::OnPermissionsOpFailed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 60 · prototype

```
void FOnlineSharingFacebook::OnPermissionsOpFailed()
```

[Разбор связанной реализации](symbols-0555.md#sym-554193)

Комментарий исходника

```
Generic handler for both read/publish permissions requests
```

<a id="sym-554207"></a>

## FOnlineSharingFacebook::OnPermissionsOpComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 61 · prototype

```
void FOnlineSharingFacebook::OnPermissionsOpComplete(EFacebookLoginResponse InResponseCode,const FString & InAccessToken,const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554194)

<a id="sym-554208"></a>

## FOnlineSharingFacebook::DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSharingFacebook.h, строка 64 · prototype

```
FOnlineSharingFacebook::DECLARE_DELEGATE_FourParams(FOnPermissionsOpComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPermissionsOpComplete,EFacebookLoginResponse,const FString &,const TArray<FString> &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-554209"></a>

## FOnlineSubsystemFacebook::FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSubsystemFacebook.cpp, строка 11 · function

```
FOnlineSubsystemFacebook::FOnlineSubsystemFacebook(FName InInstanceName)
```

AST · строки 11–14

```
12 Инициализирует — : FOnlineSubsystemFacebookCommon(InInstanceName)
13 Пустое тело функции.
```

<a id="sym-554210"></a>

## FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSubsystemFacebook.cpp, строка 16 · function

```
FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-554211"></a>

## FOnlineSubsystemFacebook::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSubsystemFacebook.cpp, строка 20 · function

```
bool FOnlineSubsystemFacebook::Init()
```

AST · строки 20–32

```
22 Ветка препроцессора — #if WITH_FACEBOOK
23   Записывает в FacebookIdentity значение MakeShared<FOnlineIdentityFacebook>(this)
24   Записывает в FacebookFriends значение MakeShared<FOnlineFriendsFacebook>(this)
25   Записывает в FacebookSharing значение MakeShared<FOnlineSharingFacebook>(this)
26   Записывает в FacebookUser значение MakeShared<FOnlineUserFacebook>(this)
27   Записывает в FacebookExternalUI значение MakeShared<FOnlineExternalUIFacebook>(this)
28   Возвращает true
29   Ветка препроцессора — #else
30     Возвращает false
```

<a id="sym-554212"></a>

## FOnlineSubsystemFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSubsystemFacebook.cpp, строка 34 · function

```
bool FOnlineSubsystemFacebook::Shutdown()
```

AST · строки 34–38

```
36 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemFacebook::Shutdown()"))
37 Возвращает FOnlineSubsystemFacebookCommon::Shutdown()
```

<a id="sym-554213"></a>

## FOnlineSubsystemFacebook::IsEnabled

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineSubsystemFacebook.cpp, строка 40 · function

```
bool FOnlineSubsystemFacebook::IsEnabled() const
```

Возвращает результат FOnlineSubsystemFacebookCommon::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает FOnlineSubsystemFacebookCommon::IsEnabled()
```

<a id="sym-554214"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineUserFacebook.cpp, строка 9 · function

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 9–12

```
10 Инициализирует — : FOnlineUserFacebookCommon(InSubsystem)
11 Пустое тело функции.
```

<a id="sym-554215"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineUserFacebook.cpp, строка 14 · function

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FACEBOOK
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-554216"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineUserFacebook.h, строка 24 · prototype

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554214) · [вариант 2](symbols-0555.md#sym-554291) · [вариант 3](symbols-0555.md#sym-554707)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554217"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Android/OnlineUserFacebook.h, строка 29 · prototype

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554215) · [вариант 2](symbols-0555.md#sym-554292) · [вариант 3](symbols-0555.md#sym-554708)

Комментарий исходника

```
Default destructor
```

<a id="sym-554218"></a>

## FIOSFacebookNotificationDelegate::OnFacebookTokenChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/FacebookHelper.h, строка 23 · prototype

```
void FIOSFacebookNotificationDelegate::OnFacebookTokenChange(FBSDKAccessToken * OldToken,FBSDKAccessToken * NewToken)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554219"></a>

## FIOSFacebookNotificationDelegate::OnFacebookUserIdChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/FacebookHelper.h, строка 28 · prototype

```
void FIOSFacebookNotificationDelegate::OnFacebookUserIdChange()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554220"></a>

## FIOSFacebookNotificationDelegate::OnFacebookProfileChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/FacebookHelper.h, строка 36 · prototype

```
void FIOSFacebookNotificationDelegate::OnFacebookProfileChange(FBSDKProfile * OldProfile,FBSDKProfile * NewProfile)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-554221"></a>

## FIOSFacebookNotificationDelegate::~FIOSFacebookNotificationDelegate

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/FacebookHelper.h, строка 38 · prototype

```
FIOSFacebookNotificationDelegate::~FIOSFacebookNotificationDelegate()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554222"></a>

## FUserOnlineAccountFacebookIOS::FUserOnlineAccountFacebookIOS

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineAccountFacebookIOS.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FUserOnlineAccountFacebookIOS::FUserOnlineAccountFacebookIOS(FBSDKProfile * FromProfile)
```

AST · строки 14–24

```
16 Записывает в UserId значение FString(FromProfile.userID)
17 Записывает в UserIdPtr значение FUniqueNetIdFacebook::Create(UserId)
18 Записывает в RealName значение FString(FromProfile.name)
19 Записывает в FirstName значение FString(FromProfile.firstName)
20 Записывает в LastName значение FString(FromProfile.lastName)
21 Записывает в Picture.PictureData.PictureURL значение FString(FromProfile.imageURL.absoluteString)
23 Записывает в AuthToken значение FString(FBSDKAuthenticationToken.currentAuthenticationToken.tokenString)
```

<a id="sym-554223"></a>

## FUserOnlineAccountFacebookIOS::~FUserOnlineAccountFacebookIOS

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineAccountFacebookIOS.cpp, строка 26 · function

```
FUserOnlineAccountFacebookIOS::~FUserOnlineAccountFacebookIOS()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-554224"></a>

## FUserOnlineAccountFacebookIOS::FUserOnlineAccountFacebookIOS

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineAccountFacebookIOS.h, строка 24 · prototype

```
FUserOnlineAccountFacebookIOS::FUserOnlineAccountFacebookIOS(FBSDKProfile * FromProfile)
```

Комментарий исходника

```
Create from FBSDKProfile when using limited login
```

<a id="sym-554225"></a>

## FUserOnlineAccountFacebookIOS::~FUserOnlineAccountFacebookIOS

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineAccountFacebookIOS.h, строка 29 · prototype

```
FUserOnlineAccountFacebookIOS::~FUserOnlineAccountFacebookIOS()
```

[Разбор связанной реализации](symbols-0555.md#sym-554223)

Комментарий исходника

```
Default destructor
```

<a id="sym-554226"></a>

## FOnlineExternalUIFacebook::FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.cpp, строка 8 · function

```
FOnlineExternalUIFacebook::FOnlineExternalUIFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 8–11

```
8 Инициализирует — : FOnlineExternalUIFacebookCommon(InSubsystem)
10 Пустое тело функции.
```

<a id="sym-554227"></a>

## FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.cpp, строка 13 · function

```
FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-554228"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.cpp, строка 17 · function

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 17–40

```
19 Объявляет — IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface();
21 Если (FUniqueNetIdPtr UniqueNetId = OnlineIdentity->GetUniquePlayerId(ControllerIndex); UniqueNetId && UniqueNetId->IsValid())
23   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
24   Возвращает true
27 Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
28 Записывает в *DelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateLambda([this, DelegateHandle, Delegate](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString) { FOnlineError Error(bWasSuccessful); Error.SetFromErrorCode(ErrorString); Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error); IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface(); OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle); }))
38 Вызывает OnlineIdentity->Login(ControllerIndex, FOnlineAccountCredentials())
39 Возвращает true
```

<a id="sym-554229"></a>

## FOnlineExternalUIFacebook::ShowLoginUI::__anon59c7e5cd0102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.cpp, строка 29 · function

```
FOnlineExternalUIFacebook::ShowLoginUI::__anon59c7e5cd0102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString)
```

Лямбда AST · строки 29–37

```
28 Захват лямбды — [this, DelegateHandle, Delegate]
30 Объявляет — FOnlineError Error(bWasSuccessful);
31 Вызывает Error.SetFromErrorCode(ErrorString)
33 Вызывает Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error)
35 Объявляет — IOnlineIdentityPtr OnlineIdentity = FacebookSubsystem->GetIdentityInterface();
36 Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
```

<a id="sym-554230"></a>

## FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.h, строка 31 · prototype

```
FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554138) · [вариант 2](symbols-0555.md#sym-554227) · [вариант 3](symbols-0555.md#sym-554650)

Комментарий исходника

```
Destructor.
```

<a id="sym-554231"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineExternalUIInterfaceFacebook.h, строка 34 · prototype

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554139) · [вариант 2](symbols-0555.md#sym-554228) · [вариант 3](symbols-0555.md#sym-554642)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554232"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.cpp, строка 13 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineFriendsFacebook::FOnlineFriendsFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 13–16

```
14 Инициализирует — : FOnlineFriendsFacebookCommon(InSubsystem)
15 Пустое тело функции.
```

<a id="sym-554233"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.cpp, строка 18 · function

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-554234"></a>

## FOnlineFriendsFacebook::ReadFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.cpp, строка 22 · function

```
bool FOnlineFriendsFacebook::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST с фрагментами · строки 22–62

```
24 Объявляет — TSharedPtr<FOnlineIdentityFacebook> Identity = StaticCastSharedPtr<FOnlineIdentityFacebook>(FacebookSubsystem->GetIdentityInterface());
25 Если (Identity->IsUsingClassicLogin())
27   Возвращает FOnlineFriendsFacebookCommon::ReadFriendsList(LocalUserNum, ListName, Delegate)
29 Иначе
31   Объявляет — FString ErrorStr;
32   Если (Identity->GetLoginStatus(LocalUserNum) != ELoginStatus::LoggedIn)
34     Записывает в ErrorStr значение FString::Printf(TEXT("User LocalUserNum=%d not logged in."), LocalUserNum)
36   Иначе
36     Если (!ListName.Equals(EFriendsLists::ToString(EFriendsLists::Default), ESearchCase::IgnoreCase))
39       Записывает в ErrorStr значение TEXT("Only the default friends list is supported")
41     Иначе
41       Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
44         Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
47   Если (ErrorStr.IsEmpty())
49     Объявляет — FOnlineFriendsList& FriendsList = FriendsMap.FindOrAdd(LocalUserNum);
50     Вызывает FriendsList.Friends.Empty()
52     Операция — FriendsList.Friends.Reserve([FBSDKProfile.currentProfile.friendIDs
53     Фрагмент с неоднозначным синтаксисом — for ( NSString* FriendId in FBSDKProfile.currentProfile.friendIDs) { TSharedRef<FOnlineFriendFacebook> FriendEntry = MakeShared<FOnlineFriendFacebook>(FString(FriendId)); FriendsList.Friends.Add(FriendEntry); } } Delegate.ExecuteIfBound(LocalUserNum, ErrorStr.IsEmpty(), EFriendsLists::ToString(EFriendsLists::Default), ErrorStr); return ErrorStr.IsEmpty();
```

<a id="sym-554235"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.h, строка 31 · prototype

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554144) · [вариант 2](symbols-0555.md#sym-554233) · [вариант 3](symbols-0555.md#sym-554657)

Комментарий исходника

```
Destructor
```

<a id="sym-554236"></a>

## FOnlineFriendsFacebook::ReadFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.h, строка 34 · prototype

```
bool FOnlineFriendsFacebook::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554234)

Комментарий исходника

```
IOnlineFriends
```

<a id="sym-554237"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineFriendsFacebook.h, строка 41 · prototype

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook()
```

Комментарий исходника

```
Should use the OSS param constructor instead
```

<a id="sym-554238"></a>

## ShouldUseClassicLogin

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 29 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END TOptional<bool> ShouldUseClassicLogin()
```

AST · строки 29–66

```
31 Объявляет — bool bUseClassicLogin = true;
32 Объявляет — bool bFallbackToLimitedLogin = false;
34 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemFacebook"), TEXT("bUseClassicLogin"), bUseClassicLogin, GEngineIni)
35 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemFacebook"), TEXT("bFallbackToLimitedLogin"), bFallbackToLimitedLogin, GEngineIni)
37 Объявляет — bool bClassicLoginAllowed = false;
38 Ветка препроцессора — #if UE_WITH_CLASSIC_FACEBOOK_LOGIN
39   Выбор ветви — switch(ATTrackingManager.trackingAuthorizationStatus)
41     Ветка ATTrackingManagerAuthorizationStatusAuthorized
42       Записывает в bClassicLoginAllowed значение true
43       Выходит из ближайшего цикла или switch — break;
44     Ветка ATTrackingManagerAuthorizationStatusDenied
45     Ветка ATTrackingManagerAuthorizationStatusNotDetermined
46     Ветка ATTrackingManagerAuthorizationStatusRestricted
47       Записывает в bClassicLoginAllowed значение false
48       Выходит из ближайшего цикла или switch — break;
52 Если (bUseClassicLogin && !bClassicLoginAllowed)
54   Если (bFallbackToLimitedLogin)
56     Записывает в bUseClassicLogin значение false
57     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Falling back to Limited Facebook login because application tracking was not authorized"))
59   Иначе
61     Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Classic Facebook login is not supported if application tracking was not authorized"))
62     Возвращает NullOpt
65 Возвращает bUseClassicLogin
```

<a id="sym-554239"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 68 · function

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 68–76

```
69 Инициализирует — : FOnlineIdentityFacebookCommon(InSubsystem)
72 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("ScopeFields"), ScopeFields, GEngineIni)
74 Вызывает ScopeFields.AddUnique(TEXT(PERM_PUBLIC_PROFILE))
```

<a id="sym-554240"></a>

## FOnlineIdentityFacebook::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 78 · function

```
void FOnlineIdentityFacebook::Init()
```

AST с фрагментами · строки 78–81

```
80 Обновляет FacebookHelper операцией = [[FFacebookHelper alloc] initWithOwner: с AsShared()
```

<a id="sym-554241"></a>

## FOnlineIdentityFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 83 · function

```
void FOnlineIdentityFacebook::Shutdown()
```

AST с фрагментами · строки 83–87

```
85 Фрагмент с неоднозначным синтаксисом — [FacebookHelper Shutdown]
85 Операция — ;
86 Записывает в FacebookHelper значение nil
```

<a id="sym-554242"></a>

## FOnlineIdentityFacebook::OnFacebookTokenChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 89 · function

```
void FOnlineIdentityFacebook::OnFacebookTokenChange(FBSDKAccessToken * OldToken,FBSDKAccessToken * NewToken)
```

AST · строки 89–92

```
91 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentityFacebook::OnFacebookTokenChange Old: %p New: %p"), OldToken, NewToken)
```

<a id="sym-554243"></a>

## FOnlineIdentityFacebook::OnFacebookUserIdChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 94 · function

```
void FOnlineIdentityFacebook::OnFacebookUserIdChange()
```

AST · строки 94–97

```
96 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentityFacebook::OnFacebookUserIdChange"))
```

<a id="sym-554244"></a>

## FOnlineIdentityFacebook::OnFacebookProfileChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 99 · function

```
void FOnlineIdentityFacebook::OnFacebookProfileChange(FBSDKProfile * OldProfile,FBSDKProfile * NewProfile)
```

AST · строки 99–102

```
101 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentityFacebook::OnFacebookProfileChange Old: %p New: %p"), OldProfile, NewProfile)
```

<a id="sym-554245"></a>

## FOnlineIdentityFacebook::IsUsingClassicLogin

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 104 · function

```
bool FOnlineIdentityFacebook::IsUsingClassicLogin() const
```

AST · строки 104–107

```
106 Возвращает bIsUsingClassicLogin
```

<a id="sym-554246"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 109 · function

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST с фрагментами · строки 109–252

```
111 Объявляет — bool bTriggeredLogin = true;
113 Если (bIsLoginInProgress)
115   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdFacebook::EmptyId(), TEXT("Login already in progress"))
116   Возвращает false
119 Если (GetLoginStatus(LocalUserNum) != ELoginStatus::NotLoggedIn)
121   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *GetUniquePlayerId(LocalUserNum), TEXT("Already logged in"))
122   Возвращает false
125 Объявляет — TOptional<bool> UseClassicLogin = ShouldUseClassicLogin();
126 Если (!UseClassicLogin.IsSet())
128   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdFacebook::EmptyId(), TEXT("Login type unsupported"))
129   Возвращает false
132 Записывает в bIsLoginInProgress значение true
133 Записывает в bIsUsingClassicLogin значение *UseClassicLogin
135 Вызывает dispatch_async(dispatch_get_main_queue(),^ { if ((bIsUsingClassicLogin && (FBSDKAccessToken.currentAccessToken == nil || [FBSDKAccessToken.currentAccessToken isExpired])) || (!bIsUsingClassicLogin && FBSDKProfile.currentProfile == nil) ) { FBSDKLoginManager* loginManager = [[FBSDKLoginManager alloc] init]; NSMutableArray* Permissions = [[NSMutableArray alloc] initWithCapacity:ScopeFields.Num()]; for (int32 ScopeIdx = 0; ScopeIdx < ScopeFields.Num(); ScopeIdx++) { NSString* ScopeStr = [NSString stringWithFString:ScopeFields[ScopeIdx]]; [Permissions addObject: ScopeStr]; } FBSDKLoginConfiguration *Configuration = [[FBSDKLoginConfiguration alloc] initWithPermissions: Permissions tracking: bIsUsingClassicLogin? FBSDKLoginTrackingEnabled : FBSDKLoginTrackingLimited]; [loginManager logInFromViewController: nil configuration: Configuration completion: ^(FBSDKLoginManagerLoginResult* result, NSError* error) { UE_LOG_ONLINE_IDENTITY(Display, TEXT("[FBSDKLoginManager logInFromViewController]")); bool bSuccessfulLogin = false; FString ErrorStr; if(error) { ErrorStr = FString::Printf(TEXT("[%lld] %s"), [error code], *FString([error localizedDescription])); UE_LOG_ONLINE_IDENTITY(Display, TEXT("[FBSDKLoginManager logInFromViewController = %s]"), *ErrorStr); } else if(result.isCancelled) { ErrorStr = LOGIN_CANCELLED; UE_LOG_ONLINE_IDENTITY(Display, TEXT("[FBSDKLoginManager logInFromViewController = cancelled")); } else { UE_LOG_ONLINE_IDENTITY(Display, TEXT("[FBSDKLoginManager logInFromViewController = true]")); bSuccessfulLogin = true; } TArray<FString> GrantedPermissions, DeclinedPermissions; GrantedPermissions.Reserve(result.grantedPermissions.count); for(NSString* permission in result.grantedPermissions) { GrantedPermissions.Add(permission); } DeclinedPermissions.Reserve(result.declinedPermissions.count); for(NSString* permission in result.declinedPermissions) { DeclinedPermissions.Add(permission); } [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { // Trigger this on the game thread if (bSuccessfulLogin) { TSharedPtr<FOnlineSharingFacebook> Sharing = StaticCastSharedPtr<FOnlineSharingFacebook>(FacebookSubsystem->GetSharingInterface()); if (bIsUsingClassicLogin) { const FString AccessToken([[result token] tokenString]); if (Sharing) { Sharing->SetCurrentPermissions(GrantedPermissions, DeclinedPermissions); } Login(LocalUserNum, AccessToken); } else { if (Sharing) { Sharing->SetCurrentPermissions(GrantedPermissions, DeclinedPermissions); } LoginLimited(LocalUserNum); } } else { OnLoginAttemptComplete(LocalUserNum, false, ErrorStr); } return true; }]; } ]; } else { // Skip right to attempting to use the token to query user profile // or the current profile in case of limited login // Could fail with an expired auth token (eg. user revoked app) if (bIsUsingClassicLogin)
232 Объявляет — const FString AccessToken([FBSDKAccessToken.currentAccessToken tokenString]);
233 Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask CreateTaskWithBlock : ^
233 Вложенное определение — bool(void)
237 Фрагмент с неоднозначным синтаксисом — ]
237 Операция — ;
239 Фрагмент с неоднозначным синтаксисом — else { [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { LoginLimited(LocalUserNum); return true; }]; } } } )
249 Операция — ;
251 Возвращает bTriggeredLogin
```

<a id="sym-554247"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 254 · function

```
void FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FString & AccessToken)
```

AST · строки 254–262

```
256 Объявляет — FOnProfileRequestComplete CompletionDelegate = FOnProfileRequestComplete::CreateLambda([this](int32 LocalUserNumFromRequest, bool bWasProfileRequestSuccessful, const FString& ErrorStr) { OnLoginAttemptComplete(LocalUserNumFromRequest, bWasProfileRequestSuccessful, ErrorStr); });
261 Вызывает ProfileRequest(LocalUserNum, AccessToken, ProfileFields, CompletionDelegate)
```

<a id="sym-554248"></a>

## FOnlineIdentityFacebook::Login::__anondeafed650102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 257 · function

```
FOnlineIdentityFacebook::Login::__anondeafed650102(int32 LocalUserNumFromRequest, bool bWasProfileRequestSuccessful, const FString& ErrorStr)
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [this]
258 Вызывает OnLoginAttemptComplete(LocalUserNumFromRequest, bWasProfileRequestSuccessful, ErrorStr)
```

<a id="sym-554249"></a>

## FOnlineIdentityFacebook::LoginLimited

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 264 · function

```
void FOnlineIdentityFacebook::LoginLimited(int32 LocalUserNum)
```

AST · строки 264–272

```
267 Объявляет — TSharedRef<FUserOnlineAccountFacebookIOS> User = MakeShared<FUserOnlineAccountFacebookIOS>(FBSDKProfile.currentProfile);
268 Вызывает UserAccounts.Add(User->GetUserId()->ToString(), User)
269 Вызывает UserIds.Add(LocalUserNum, User->GetUserId())
271 Вызывает OnLoginAttemptComplete(LocalUserNum, true, TEXT(""))
```

<a id="sym-554250"></a>

## FOnlineIdentityFacebook::GetAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 274 · function

```
FString FOnlineIdentityFacebook::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 274–294

```
276 Если (IsUsingClassicLogin())
278   Возвращает FOnlineIdentityFacebookCommon::GetAuthToken(LocalUserNum)
280 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
281 Если (UserId.IsValid())
283   Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(*UserId);
284   Если (UserAccount.IsValid())
286     Объявляет — FString AuthToken;
287     Если (UserAccount->GetAuthAttribute(AUTH_ATTR_ID_TOKEN, AuthToken))
289       Возвращает AuthToken
293 Возвращает FString()
```

<a id="sym-554251"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 296 · function

```
void FOnlineIdentityFacebook::OnLoginAttemptComplete(int32 LocalUserNum,bool bSucceeded,const FString & ErrorStr)
```

Текст тела в диапазоне Ctags · строки 296–341

```
298 Строка реализации — LoginStatus = bSucceeded ? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn;
299 Условие в исходнике — if (LoginStatus == ELoginStatus::LoggedIn)
301 Строка реализации — UE_LOG_ONLINE_IDENTITY(Display, TEXT("Facebook login was successful"));
302 Строка реализации — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
303 Строка реализации — check(UserId.IsValid());
304 Строка реализации — bIsLoginInProgress = false;
305 Строка реализации — TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStr);
306 Строка реализации — TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId);
308 Альтернативная ветвь — else
310 Строка реализации — const FString NewErrorStr(ErrorStr);
312 Строка реализации — dispatch_async(dispatch_get_main_queue(),^
314 Строка реализации — FBSDKLoginManager* loginManager = [[FBSDKLoginManager alloc] init];
315 Строка реализации — [loginManager logOut];
317 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
320 Строка реализации — UE_LOG_ONLINE_IDENTITY(Display, TEXT("Facebook login failed: %s"), *NewErrorStr);
322 Строка реализации — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
323 Условие в исходнике — if (UserId.IsValid())
326 Строка реализации — UserAccounts.Remove(UserId->ToString());
328 Альтернативная ветвь — else
330 Строка реализации — UserId = FUniqueNetIdFacebook::EmptyId();
333 Строка реализации — UserIds.Remove(LocalUserNum);
335 Строка реализации — bIsLoginInProgress = false;
336 Строка реализации — TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, NewErrorStr);
337 Возвращает — return true;
338 Строка реализации — }];
339 Строка реализации — });
```

<a id="sym-554252"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 343 · function

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

Текст тела в диапазоне Ctags · строки 343–386

```
345 Условие в исходнике — if (LoginStatus == ELoginStatus::LoggedIn)
347 Строка реализации — dispatch_async(dispatch_get_main_queue(),^
349 Строка реализации — FBSDKLoginManager* loginManager = [[FBSDKLoginManager alloc] init];
350 Строка реализации — [loginManager logOut];
352 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
355 Строка реализации — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
356 Условие в исходнике — if (UserId.IsValid())
359 Строка реализации — UserAccounts.Remove(UserId->ToString());
361 Альтернативная ветвь — else
363 Строка реализации — UserId = FUniqueNetIdFacebook::EmptyId();
366 Строка реализации — UserIds.Remove(LocalUserNum);
368 Строка реализации — FacebookSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() {
369 Строка реализации — LoginStatus = ELoginStatus::NotLoggedIn;
370 Строка реализации — TriggerOnLogoutCompleteDelegates(LocalUserNum, true);
371 Строка реализации — TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId);
372 Строка реализации — });
373 Возвращает — return true;
374 Строка реализации — }];
375 Строка реализации — });
377 Альтернативная ветвь — else
379 Строка реализации — UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum);
380 Строка реализации — FacebookSubsystem->ExecuteNextTick([this, LocalUserNum](){
381 Строка реализации — TriggerOnLogoutCompleteDelegates(LocalUserNum, false);
382 Строка реализации — });
385 Возвращает — return true;
```

<a id="sym-554253"></a>

## FOnlineIdentityFacebook::Logout::__anondeafed650202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 368 · function

```
FOnlineIdentityFacebook::Logout::__anondeafed650202()
```

Лямбда AST · строки 368–372

```
368 Захват лямбды — [this, UserId, LocalUserNum]
369 Записывает в LoginStatus значение ELoginStatus::NotLoggedIn
370 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
371 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-554254"></a>

## FOnlineIdentityFacebook::Logout::__anondeafed650302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.cpp, строка 380 · function

```
FOnlineIdentityFacebook::Logout::__anondeafed650302()
```

Лямбда AST · строки 380–382

```
380 Захват лямбды — [this, LocalUserNum]
381 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-554255"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 34 · prototype

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554149) · [вариант 2](symbols-0555.md#sym-554246) · [вариант 3](symbols-0555.md#sym-554662)

Комментарий исходника

```
~ Begin IOnlineIdentity Interface
```

<a id="sym-554256"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 35 · prototype

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554155) · [вариант 2](symbols-0555.md#sym-554671)

<a id="sym-554257"></a>

## FOnlineIdentityFacebook::GetAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 36 · prototype

```
FString FOnlineIdentityFacebook::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554250)

<a id="sym-554258"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 44 · prototype

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554148) · [вариант 2](symbols-0555.md#sym-554239) · [вариант 3](symbols-0555.md#sym-554661)

Комментарий исходника

```
Default constructor
```

<a id="sym-554259"></a>

## FOnlineIdentityFacebook::~FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 49 · function

```
FOnlineIdentityFacebook::~FOnlineIdentityFacebook()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-554260"></a>

## FOnlineIdentityFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 59 · prototype

```
void FOnlineIdentityFacebook::Shutdown()
```

[Разбор связанной реализации](symbols-0555.md#sym-554241)

Комментарий исходника

```
Shutdown the interface
```

<a id="sym-554261"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 67 · prototype

```
void FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FString & AccessToken)
```

[Разбор связанной реализации](symbols-0555.md#sym-554247)

Комментарий исходника

```
Login user to Facebook using classic login, given a valid access token

@param LocalUserNum local id of the requesting user
@param AccessToken opaque Facebook supplied access token
```

<a id="sym-554262"></a>

## FOnlineIdentityFacebook::LoginLimited

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 74 · prototype

```
void FOnlineIdentityFacebook::LoginLimited(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554249)

Комментарий исходника

```
Gathers login information from limited login token

@param LocalUserNum local id of the requesting user
```

<a id="sym-554263"></a>

## FOnlineIdentityFacebook::IsUsingClassicLogin

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 81 · prototype

```
bool FOnlineIdentityFacebook::IsUsingClassicLogin() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554245)

Комментарий исходника

```
Returns whether we are using classic login or limited login

@return true if using classic login. false if using limited login
```

<a id="sym-554264"></a>

## FOnlineIdentityFacebook::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 91 · prototype

```
void FOnlineIdentityFacebook::OnLoginAttemptComplete(int32 LocalUserNum,bool bSucceeded,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554251)

Комментарий исходника

```
Generic callback for all attempts at login, called to end the attempt

@param local id of the requesting user
@param bSucceeded was login succesful?
@param ErrorStr any error as a result of the login attempt
```

<a id="sym-554265"></a>

## FOnlineIdentityFacebook::OnFacebookTokenChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 93 · prototype

```
void FOnlineIdentityFacebook::OnFacebookTokenChange(FBSDKAccessToken * OldToken,FBSDKAccessToken * NewToken)
```

[Разбор связанной реализации](symbols-0555.md#sym-554242)

<a id="sym-554266"></a>

## FOnlineIdentityFacebook::OnFacebookUserIdChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 94 · prototype

```
void FOnlineIdentityFacebook::OnFacebookUserIdChange()
```

[Разбор связанной реализации](symbols-0555.md#sym-554243)

<a id="sym-554267"></a>

## FOnlineIdentityFacebook::OnFacebookProfileChange

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineIdentityFacebook.h, строка 95 · prototype

```
void FOnlineIdentityFacebook::OnFacebookProfileChange(FBSDKProfile * OldProfile,FBSDKProfile * NewProfile)
```

[Разбор связанной реализации](symbols-0555.md#sym-554244)

<a id="sym-554268"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 21 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 21–24

```
22 Инициализирует — : FOnlineSharingFacebookCommon(InSubsystem)
23 Пустое тело функции.
```

<a id="sym-554269"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 26 · function

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-554270"></a>

## FOnlineSharingFacebook::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 30 · function

```
void FOnlineSharingFacebook::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & CompletionDelegate)
```

AST с фрагментами · строки 30–55

```
32 Объявляет — TSharedPtr<FOnlineIdentityFacebook> IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(Subsystem->GetIdentityInterface());
33 Если (IdentityInt.IsValid() && IdentityInt->IsUsingClassicLogin())
35   Вызывает FOnlineSharingFacebookCommon::RequestCurrentPermissions(LocalUserNum, CompletionDelegate)
37 Иначе
39   Объявляет — bool bSuccess = FBSDKProfile.currentProfile != nil;
40   Если (bSuccess)
42     Объявляет — TArray<FString> GrantedPermissions;
44     Фрагмент с неоднозначным синтаксисом — for(NSString* Permission in FBSDKProfile.currentProfile.permissions)
46     Вызывает GrantedPermissions.Add(FString(Permission))
49     Вызывает SetCurrentPermissions(GrantedPermissions, TArray<FString>{})
51   Объявляет — TArray<FSharingPermission> StoredPermissions;
52   Вызывает GetCurrentPermissions(LocalUserNum, StoredPermissions)
53   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, bSuccess, StoredPermissions)
```

<a id="sym-554271"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 57 · function

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

AST с фрагментами · строки 57–124

```
59 Объявляет — bool bTriggeredRequest = false;
61 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::ReadPermissionMask) == EOnlineSharingCategory::None)
63 Объявляет — TSharedPtr<FOnlineIdentityFacebook> IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(Subsystem->GetIdentityInterface());
64 Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
66   Записывает в bTriggeredRequest значение true
68   Вызывает dispatch_async(dispatch_get_main_queue(),^ { // Fill in an nsarray with the permissions which match those that the user has set, // Here we iterate over each category, adding each individual permission linked with it in the ::SetupPermissionMaps TArray<FSharingPermission> PermissionsNeeded; const bool bHasPermission = CurrentPermissions.HasPermission(NewPermissions, PermissionsNeeded); if (!bHasPermission) { NSMutableArray* PermissionsRequested = [[NSMutableArray alloc] init]; for (const FSharingPermission& Permission : PermissionsNeeded) { [PermissionsRequested addObject:[NSString stringWithFString:Permission.Name]]; } FBSDKLoginConfiguration *Configuration = [[FBSDKLoginConfiguration alloc] initWithPermissions: PermissionsRequested tracking: IdentityInt->IsUsingClassicLogin()? FBSDKLoginTrackingEnabled : FBSDKLoginTrackingLimited]; FBSDKLoginManager *loginManager = [[FBSDKLoginManager alloc] init]; [loginManager logInFromViewController: nil configuration: Configuration completion: ^(FBSDKLoginManagerLoginResult* Result, NSError* Error) { UE_LOG_ONLINE_SHARING(Display, TEXT("logInFromViewController : Success - %d"), Error == nil); [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { if (Error == nil) { FOnRequestCurrentPermissionsComplete PermsDelegate = FOnRequestCurrentPermissionsComplete::CreateRaw(this, &FOnlineSharingFacebook::OnRequestCurrentReadPermissionsComplete); RequestCurrentPermissions(LocalUserNum, PermsDelegate); } else { TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false); } return true; }]; } ]; } else { // All permissions were already granted, no need to reauthorize TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, true); } } )
116 Иначе
119   Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false)
123 Возвращает bTriggeredRequest
```

<a id="sym-554272"></a>

## FOnlineSharingFacebook::OnRequestCurrentReadPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 126 · function

```
void FOnlineSharingFacebook::OnRequestCurrentReadPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & Permissions)
```

Передаёт управление TriggerOnRequestNewReadPermissionsCompleteDelegates с аргументами LocalUserNum, bWasSuccessful. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, bWasSuccessful)
```

<a id="sym-554273"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 131 · function

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

AST с фрагментами · строки 131–198

```
133 Объявляет — bool bTriggeredRequest = false;
135 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::PublishPermissionMask) == EOnlineSharingCategory::None)
137 Объявляет — TSharedPtr<FOnlineIdentityFacebook> IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(Subsystem->GetIdentityInterface());
138 Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
140   Записывает в bTriggeredRequest значение true
142   Вызывает dispatch_async(dispatch_get_main_queue(),^ { // Fill in an nsarray with the permissions which match those that the user has set, // Here we iterate over each category, adding each individual permission linked with it in the ::SetupPermissionMaps TArray<FSharingPermission> PermissionsNeeded; const bool bHasPermission = CurrentPermissions.HasPermission(NewPermissions, PermissionsNeeded); if (!bHasPermission) { NSMutableArray* PermissionsRequested = [[NSMutableArray alloc] init]; for (const FSharingPermission& Permission : PermissionsNeeded) { [PermissionsRequested addObject:[NSString stringWithFString:Permission.Name]]; } FBSDKLoginConfiguration *Configuration = [[FBSDKLoginConfiguration alloc] initWithPermissions: PermissionsRequested tracking: IdentityInt->IsUsingClassicLogin()? FBSDKLoginTrackingEnabled : FBSDKLoginTrackingLimited]; FBSDKLoginManager *loginManager = [[FBSDKLoginManager alloc] init]; [loginManager logInFromViewController: nil configuration: Configuration completion: ^(FBSDKLoginManagerLoginResult* Result, NSError* Error) { UE_LOG_ONLINE_SHARING(Display, TEXT("logInWithPublishPermissions : Success - %d"), Error == nil); [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { if (Error == nil) { FOnRequestCurrentPermissionsComplete PermsDelegate = FOnRequestCurrentPermissionsComplete::CreateRaw(this, &FOnlineSharingFacebook::OnRequestCurrentPublishPermissionsComplete); RequestCurrentPermissions(LocalUserNum, PermsDelegate); } else { TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false); } return true; }]; } ]; } else { // All permissions were already granted, no need to reauthorize TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, true); } } )
190 Иначе
193   Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false)
197 Возвращает bTriggeredRequest
```

<a id="sym-554274"></a>

## FOnlineSharingFacebook::OnRequestCurrentPublishPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.cpp, строка 200 · function

```
void FOnlineSharingFacebook::OnRequestCurrentPublishPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & Permissions)
```

Передаёт управление TriggerOnRequestNewPublishPermissionsCompleteDelegates с аргументами LocalUserNum, bWasSuccessful. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, bWasSuccessful)
```

<a id="sym-554275"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 20 · prototype

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554189) · [вариант 2](symbols-0555.md#sym-554271) · [вариант 3](symbols-0555.md#sym-554690)

Комментарий исходника

```
~ Begin IOnlineSharing Interface
```

<a id="sym-554276"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 21 · prototype

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554191) · [вариант 2](symbols-0555.md#sym-554273) · [вариант 3](symbols-0555.md#sym-554692)

<a id="sym-554277"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 29 · prototype

```
FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554187) · [вариант 2](symbols-0555.md#sym-554688)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554278"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 34 · prototype

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554188) · [вариант 2](symbols-0555.md#sym-554269) · [вариант 3](symbols-0555.md#sym-554689)

Комментарий исходника

```
Default destructor
```

<a id="sym-554279"></a>

## FOnlineSharingFacebook::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 37 · prototype

```
void FOnlineSharingFacebook::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554270)

Комментарий исходника

```
IOnlineSharing
```

<a id="sym-554280"></a>

## FOnlineSharingFacebook::OnRequestCurrentReadPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 48 · prototype

```
void FOnlineSharingFacebook::OnRequestCurrentReadPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & Permissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554272)

Комментарий исходника

```
Delegate fired when current permissions have been updated after a read permissions request

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true permission query was successful
@param Permissions set of all known permissions
```

<a id="sym-554281"></a>

## FOnlineSharingFacebook::OnRequestCurrentPublishPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSharingFacebook.h, строка 57 · prototype

```
void FOnlineSharingFacebook::OnRequestCurrentPublishPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & Permissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554274)

Комментарий исходника

```
Delegate fired when current permissions have been updated after a publish permissions request

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true permission query was successful
@param Permissions set of all known permissions
```

<a id="sym-554282"></a>

## FOnlineSubsystemFacebook::FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 26 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineSubsystemFacebook::FOnlineSubsystemFacebook(FName InInstanceName)
```

AST · строки 26–29

```
27 Инициализирует — : FOnlineSubsystemFacebookCommon(InInstanceName)
28 Пустое тело функции.
```

<a id="sym-554283"></a>

## FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 31 · function

```
FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-554284"></a>

## OnFacebookOpenURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 35 · function

```
void OnFacebookOpenURL(UIApplication * application,NSURL * url,NSString * sourceApplication,id annotation)
```

AST с фрагментами · строки 35–41

```
37 Операция — [[FBSDKApplicationDelegate sharedInstance] application:application openURL : url sourceApplication : sourceApplication annotation : annotation];
```

<a id="sym-554285"></a>

## OnFacebookAppDidBecomeActive

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 43 · function

```
void OnFacebookAppDidBecomeActive()
```

AST с фрагментами · строки 43–51

```
45 Ветка препроцессора — #if 0 // turn off analytics
46   Вызывает dispatch_async(dispatch_get_main_queue(), ^ { [[FBSDKAppEvents shared] activateApp]; })
```

<a id="sym-554286"></a>

## SetFBLoggingBehavior

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 54 · function

```
void SetFBLoggingBehavior()
```

AST с фрагментами · строки 54–69

```
56 Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorAppEvents]
56 Операция — ;
57 Ветка препроцессора — #if FACEBOOK_DEBUG_ENABLED
58   Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorAccessTokens]; [[FBSDKSettings sharedSettings]
59   Операция — enableLoggingBehavior:FBSDKLoggingBehaviorPerformanceCharacteristics];
60   Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorAppEvents]; [[FBSDKSettings sharedSettings]
61   Операция — enableLoggingBehavior:FBSDKLoggingBehaviorInformational];
62   Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorCacheErrors]; [[FBSDKSettings sharedSettings]
63   Операция — enableLoggingBehavior:FBSDKLoggingBehaviorUIControlErrors];
64   Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorGraphAPIDebugWarning]; [[FBSDKSettings sharedSettings]
65   Операция — enableLoggingBehavior:FBSDKLoggingBehaviorGraphAPIDebugInfo];
66   Фрагмент с неоднозначным синтаксисом — [[FBSDKSettings sharedSettings] enableLoggingBehavior:FBSDKLoggingBehaviorNetworkRequests]; [[FBSDKSettings sharedSettings]
67   Операция — enableLoggingBehavior:FBSDKLoggingBehaviorDeveloperErrors];
```

<a id="sym-554287"></a>

## PrintSDKStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 72 · function

```
void PrintSDKStatus()
```

AST с фрагментами · строки 72–93

```
74 Объявляет — NSString* AppId = [[FBSDKSettings sharedSettings] appID]; NSString* SDKVersion = [[FBSDKSettings sharedSettings] sdkVersion]; NSString* GraphVer = [[FBSDKSettings sharedSettings] graphAPIVersion]; NSString* OverrideAppId = [[FBSDKAppEvents shared] loggingOverrideAppID]; NSSet* LoggingBehaviors = [[FBSDKSettings sharedSettings] loggingBehaviors]; UE_LOG_ONLINE(Log, TEXT("Facebook SDK:%s"), *FString(SDKVersion));
81 Вызывает UE_LOG_ONLINE(Log, TEXT("AppId:%s"), *FString(AppId))
82 Вызывает UE_LOG_ONLINE(Log, TEXT("OverrideAppId:%s"), *FString(OverrideAppId))
83 Вызывает UE_LOG_ONLINE(Log, TEXT("GraphVer:%s"), *FString(GraphVer))
85 Если (LoggingBehaviors != nil && [LoggingBehaviors count] > 0)
87   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Logging:"))
88   Фрагмент с неоднозначным синтаксисом — for (NSString* loggingBehavior in LoggingBehaviors) { UE_LOG_ONLINE(Verbose, TEXT(" - %s"), *FString(loggingBehavior)); }
```

<a id="sym-554288"></a>

## FOnlineSubsystemFacebook::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 95 · function

```
bool FOnlineSubsystemFacebook::Init()
```

AST с фрагментами · строки 95–142

```
97 Если (!FOnlineSubsystemFacebookCommon::Init())
99   Возвращает false
101 Вызывает FIOSCoreDelegates::OnOpenURL.AddStatic(&OnFacebookOpenURL)
102 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddStatic(&OnFacebookAppDidBecomeActive)
104 Объявляет — auto IosIdentity = MakeShared<FOnlineIdentityFacebook>(this);
105 Вызывает IosIdentity->Init()
107 Записывает в FacebookIdentity значение MoveTemp(IosIdentity)
108 Записывает в FacebookSharing значение MakeShared<FOnlineSharingFacebook>(this)
109 Записывает в FacebookFriends значение MakeShared<FOnlineFriendsFacebook>(this)
110 Записывает в FacebookUser значение MakeShared<FOnlineUserFacebook>(this)
111 Записывает в FacebookExternalUI значение MakeShared<FOnlineExternalUIFacebook>(this)
113 Объявляет — FString AnalyticsId;
114 Вызывает GConfig->GetString(TEXT("OnlineSubsystemFacebook"), TEXT("AnalyticsId"), AnalyticsId, GEngineIni)
116 Объявляет — NSString* APIVerStr = [NSString stringWithFString:GetAPIVer()];
117 Операция — [[FBSDKSettings sharedSettings] setGraphAPIVersion:APIVerStr]; SetFBLoggingBehavior();
121 Операция — [[FBSDKSettings sharedSettings] setIsEventDataUsageLimited:TRUE]; // Trigger Facebook SDK last now that everything is setup dispatch_async(dispatch_get_main_queue(), ^ { UIApplication* sharedApp = [UIApplication sharedApplication]; NSDictionary* launchDict = [IOSAppDelegate GetDelegate].launchOptions; if ([[FBSDKSettings sharedSettings] isAdvertiserIDCollectionEnabled]) { if (!AnalyticsId.IsEmpty()) { NSString* AnalyticsStr = [NSString stringWithFString:AnalyticsId]; [[FBSDKAppEvents shared] setLoggingOverrideAppID:AnalyticsStr]; } [[FBSDKAppEvents shared] activateApp]; } [[FBSDKApplicationDelegate sharedInstance] application:sharedApp didFinishLaunchingWithOptions: launchDict]; PrintSDKStatus(); });
141 Возвращает true
```

<a id="sym-554289"></a>

## FOnlineSubsystemFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 144 · function

```
bool FOnlineSubsystemFacebook::Shutdown()
```

AST · строки 144–149

```
146 Вызывает StaticCastSharedPtr<FOnlineIdentityFacebook>(FacebookIdentity)->Shutdown()
148 Возвращает FOnlineSubsystemFacebookCommon::Shutdown()
```

<a id="sym-554290"></a>

## FOnlineSubsystemFacebook::IsEnabled

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineSubsystemFacebook.cpp, строка 151 · function

```
bool FOnlineSubsystemFacebook::IsEnabled() const
```

Возвращает результат FOnlineSubsystemFacebookCommon::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FOnlineSubsystemFacebookCommon::IsEnabled()
```

<a id="sym-554291"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineUserFacebook.cpp, строка 9 · function

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 9–12

```
10 Инициализирует — : FOnlineUserFacebookCommon(InSubsystem)
11 Пустое тело функции.
```

<a id="sym-554292"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineUserFacebook.cpp, строка 14 · function

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-554293"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineUserFacebook.h, строка 24 · prototype

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554214) · [вариант 2](symbols-0555.md#sym-554291) · [вариант 3](symbols-0555.md#sym-554707)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554294"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/IOS/OnlineUserFacebook.h, строка 29 · prototype

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554215) · [вариант 2](symbols-0555.md#sym-554292) · [вариант 3](symbols-0555.md#sym-554708)

Комментарий исходника

```
Default destructor
```

<a id="sym-554295"></a>

## FUserOnlineAccountFacebookCommon::Parse

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 6 · function

```
bool FUserOnlineAccountFacebookCommon::Parse(const FString & InAuthTicket,const FString & JsonStr)
```

AST · строки 6–45

```
8 Объявляет — bool bResult = false;
9 Если (!InAuthTicket.IsEmpty())
11   Если (!JsonStr.IsEmpty())
13     Если (FromJson(JsonStr))
15       Если (!UserId.IsEmpty())
17         Записывает в UserIdPtr значение FUniqueNetIdFacebook::Create(UserId)
20         Записывает в AuthTicket значение InAuthTicket
22         Записывает в bResult значение true
24       Иначе
26         Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountFacebookCommon: Missing user id. payload=%s"), *JsonStr)
29     Иначе
31       Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountFacebookCommon: Invalid response payload=%s"), *JsonStr)
34   Иначе
36     Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountFacebookCommon: Empty Json string"))
39 Иначе
41   Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountFacebookCommon: Empty auth ticket string"))
44 Возвращает bResult
```

<a id="sym-554296"></a>

## FUserOnlineAccountFacebookCommon::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 47 · function

```
FUniqueNetIdRef FUserOnlineAccountFacebookCommon::GetUserId() const
```

AST · строки 47–50

```
49 Возвращает UserIdPtr
```

<a id="sym-554297"></a>

## FUserOnlineAccountFacebookCommon::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 52 · function

```
FString FUserOnlineAccountFacebookCommon::GetRealName() const
```

AST · строки 52–55

```
54 Возвращает RealName
```

<a id="sym-554298"></a>

## FUserOnlineAccountFacebookCommon::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 57 · function

```
FString FUserOnlineAccountFacebookCommon::GetDisplayName(const FString & Platform) const
```

AST · строки 57–60

```
59 Возвращает RealName
```

<a id="sym-554299"></a>

## FUserOnlineAccountFacebookCommon::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 62 · function

```
bool FUserOnlineAccountFacebookCommon::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-554300"></a>

## FUserOnlineAccountFacebookCommon::SetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 67 · function

```
bool FUserOnlineAccountFacebookCommon::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

Возвращает результат SetAccountData с аргументами AttrName, AttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает SetAccountData(AttrName, AttrValue)
```

<a id="sym-554301"></a>

## FUserOnlineAccountFacebookCommon::GetAccessToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 72 · function

```
FString FUserOnlineAccountFacebookCommon::GetAccessToken() const
```

AST · строки 72–75

```
74 Возвращает AuthTicket
```

<a id="sym-554302"></a>

## FUserOnlineAccountFacebookCommon::GetAuthAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.cpp, строка 77 · function

```
bool FUserOnlineAccountFacebookCommon::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 77–92

```
79 Если (AttrName == AUTH_ATTR_REFRESH_TOKEN)
81   Записывает в OutAttrValue значение AuthTicket
82   Возвращает true
85 Если (AttrName == AUTH_ATTR_ID_TOKEN)
87   Записывает в OutAttrValue значение AuthToken
88   Возвращает true
91 Возвращает false
```

<a id="sym-554303"></a>

## FUserOnlineAccountFacebookCommon::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 28 · prototype

```
FUniqueNetIdRef FUserOnlineAccountFacebookCommon::GetUserId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554296)

<a id="sym-554304"></a>

## FUserOnlineAccountFacebookCommon::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 29 · prototype

```
FString FUserOnlineAccountFacebookCommon::GetRealName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554297)

<a id="sym-554305"></a>

## FUserOnlineAccountFacebookCommon::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 30 · prototype

```
FString FUserOnlineAccountFacebookCommon::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554298)

<a id="sym-554306"></a>

## FUserOnlineAccountFacebookCommon::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 31 · prototype

```
bool FUserOnlineAccountFacebookCommon::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554299)

<a id="sym-554307"></a>

## FUserOnlineAccountFacebookCommon::SetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 32 · prototype

```
bool FUserOnlineAccountFacebookCommon::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0555.md#sym-554300)

<a id="sym-554308"></a>

## FUserOnlineAccountFacebookCommon::GetAccessToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 36 · prototype

```
FString FUserOnlineAccountFacebookCommon::GetAccessToken() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554301)

<a id="sym-554309"></a>

## FUserOnlineAccountFacebookCommon::GetAuthAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 37 · prototype

```
bool FUserOnlineAccountFacebookCommon::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554302)

<a id="sym-554310"></a>

## FUserOnlineAccountFacebookCommon::FUserOnlineAccountFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 41 · function

```
FUserOnlineAccountFacebookCommon::FUserOnlineAccountFacebookCommon(const FString & InUserId=FString (),const FString & InAuthTicket=FString ())
```

AST · строки 41–46

```
42 Инициализирует — : UserIdPtr(FUniqueNetIdFacebook::Create(InUserId)) , UserId(InUserId) , AuthTicket(InAuthTicket)
45 Пустое тело функции.
```

<a id="sym-554311"></a>

## FUserOnlineAccountFacebookCommon::~FUserOnlineAccountFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 48 · function

```
FUserOnlineAccountFacebookCommon::~FUserOnlineAccountFacebookCommon()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-554312"></a>

## FUserOnlineAccountFacebookCommon::Parse

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 58 · prototype

```
bool FUserOnlineAccountFacebookCommon::Parse(const FString & InAuthTicket,const FString & JsonStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554295)

Комментарий исходника

```
Parse Json profile request data into the user account

@param InAuthTicket previously associated auth ticket with this Json response
@param JsonStr a json payload from a /me request
```

<a id="sym-554313"></a>

## FUserOnlineAccountFacebookCommon::GetAccountData

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 70 · function

```
bool FUserOnlineAccountFacebookCommon::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 70–79

```
72 Объявляет — const FString* FoundVal = AccountData.Find(Key);
73 Если (FoundVal != NULL)
75   Записывает в OutVal значение *FoundVal
76   Возвращает true
78 Возвращает false
```

<a id="sym-554314"></a>

## FUserOnlineAccountFacebookCommon::SetAccountData

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 89 · function

```
bool FUserOnlineAccountFacebookCommon::SetAccountData(const FString & Key,const FString & Val)
```

AST · строки 89–98

```
91 Объявляет — const FString* FoundVal = AccountData.Find(Key);
92 Если (FoundVal == NULL || *FoundVal != Val)
94   Вызывает AccountData.Add(Key, Val)
95   Возвращает true
97 Возвращает false
```

<a id="sym-554315"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 124 · prototype

```
BEGIN_JSON_SERIALIZER FUserOnlineAccountFacebookCommon::JSON_SERIALIZE(ME_FIELD_ID,UserId)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554316"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 125 · prototype

```
FUserOnlineAccountFacebookCommon::JSON_SERIALIZE(ME_FIELD_NAME,RealName)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554317"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 126 · prototype

```
FUserOnlineAccountFacebookCommon::JSON_SERIALIZE(ME_FIELD_FIRSTNAME,FirstName)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554318"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 127 · prototype

```
FUserOnlineAccountFacebookCommon::JSON_SERIALIZE(ME_FIELD_LASTNAME,LastName)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554319"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE_OBJECT_SERIALIZABLE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 128 · prototype

```
FUserOnlineAccountFacebookCommon::JSON_SERIALIZE_OBJECT_SERIALIZABLE(ME_FIELD_PICTURE,Picture)
```

[Одноимённые определения макроса](macros.md#macro-716)

<a id="sym-554320"></a>

## FUserOnlineAccountFacebookCommon::JSON_SERIALIZE_SIMPLECOPY

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineAccountFacebookCommon.h, строка 129 · prototype

```
FUserOnlineAccountFacebookCommon::JSON_SERIALIZE_SIMPLECOPY(AccountData)
```

[Одноимённые определения макроса](macros.md#macro-718)

<a id="sym-554321"></a>

## FOnlineExternalUIFacebookCommon::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 6 · function

```
bool FOnlineExternalUIFacebookCommon::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 6–16

```
8 Объявляет — bool bStarted = false;
10 Вызывает FacebookSubsystem->ExecuteNextTick([ControllerIndex, Delegate]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, FOnlineError(EOnlineErrorResult::Unknown)); })
15 Возвращает bStarted
```

<a id="sym-554322"></a>

## FOnlineExternalUIFacebookCommon::ShowLoginUI::__anon23f51b4b0102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 11 · function

```
FOnlineExternalUIFacebookCommon::ShowLoginUI::__anon23f51b4b0102()
```

Лямбда AST · строки 11–13

```
10 Захват лямбды — [ControllerIndex, Delegate]
12 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, FOnlineError(EOnlineErrorResult::Unknown))
```

<a id="sym-554323"></a>

## FOnlineExternalUIFacebookCommon::ShowFriendsUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 18 · function

```
bool FOnlineExternalUIFacebookCommon::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–21

```
20 Возвращает false
```

<a id="sym-554324"></a>

## FOnlineExternalUIFacebookCommon::ShowInviteUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 23 · function

```
bool FOnlineExternalUIFacebookCommon::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-554325"></a>

## FOnlineExternalUIFacebookCommon::ShowAchievementsUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 28 · function

```
bool FOnlineExternalUIFacebookCommon::ShowAchievementsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-554326"></a>

## FOnlineExternalUIFacebookCommon::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 33 · function

```
bool FOnlineExternalUIFacebookCommon::ShowLeaderboardUI(const FString & LeaderboardName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-554327"></a>

## FOnlineExternalUIFacebookCommon::ShowWebURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 38 · function

```
bool FOnlineExternalUIFacebookCommon::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-554328"></a>

## FOnlineExternalUIFacebookCommon::CloseWebURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 43 · function

```
bool FOnlineExternalUIFacebookCommon::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-554329"></a>

## FOnlineExternalUIFacebookCommon::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 48 · function

```
bool FOnlineExternalUIFacebookCommon::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-554330"></a>

## FOnlineExternalUIFacebookCommon::ShowStoreUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 53 · function

```
bool FOnlineExternalUIFacebookCommon::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-554331"></a>

## FOnlineExternalUIFacebookCommon::ShowSendMessageUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 58 · function

```
bool FOnlineExternalUIFacebookCommon::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-554332"></a>

## FOnlineExternalUIFacebookCommon::ShowProfileUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.cpp, строка 63 · function

```
bool FOnlineExternalUIFacebookCommon::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-554333"></a>

## FOnlineExternalUIFacebookCommon::~FOnlineExternalUIFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 37 · function

```
FOnlineExternalUIFacebookCommon::~FOnlineExternalUIFacebookCommon()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-554334"></a>

## FOnlineExternalUIFacebookCommon::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 42 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554321)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554335"></a>

## FOnlineExternalUIFacebookCommon::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 43 · function

```
bool FOnlineExternalUIFacebookCommon::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-554336"></a>

## FOnlineExternalUIFacebookCommon::ShowFriendsUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 44 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554323)

<a id="sym-554337"></a>

## FOnlineExternalUIFacebookCommon::ShowInviteUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 45 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0555.md#sym-554324)

<a id="sym-554338"></a>

## FOnlineExternalUIFacebookCommon::ShowAchievementsUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 46 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554325)

<a id="sym-554339"></a>

## FOnlineExternalUIFacebookCommon::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 47 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554326)

<a id="sym-554340"></a>

## FOnlineExternalUIFacebookCommon::ShowWebURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 48 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554327)

<a id="sym-554341"></a>

## FOnlineExternalUIFacebookCommon::CloseWebURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 49 · prototype

```
bool FOnlineExternalUIFacebookCommon::CloseWebURL()
```

[Разбор связанной реализации](symbols-0555.md#sym-554328)

<a id="sym-554342"></a>

## FOnlineExternalUIFacebookCommon::ShowProfileUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 50 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554332)

<a id="sym-554343"></a>

## FOnlineExternalUIFacebookCommon::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 51 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554329)

<a id="sym-554344"></a>

## FOnlineExternalUIFacebookCommon::ShowStoreUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 52 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554330)

<a id="sym-554345"></a>

## FOnlineExternalUIFacebookCommon::ShowSendMessageUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineExternalUIFacebookCommon.h, строка 53 · prototype

```
bool FOnlineExternalUIFacebookCommon::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554331)

<a id="sym-554346"></a>

## FOnlineFriendFacebook::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 24 · function

```
FUniqueNetIdRef FOnlineFriendFacebook::GetUserId() const
```

AST · строки 24–27

```
26 Возвращает UserIdPtr
```

<a id="sym-554347"></a>

## FOnlineFriendFacebook::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 29 · function

```
FString FOnlineFriendFacebook::GetRealName() const
```

AST · строки 29–35

```
31 Объявляет — static FString NameField(TEXT(FRIEND_FIELD_NAME));
32 Объявляет — FString Result;
33 Вызывает GetAccountData(NameField, Result)
34 Возвращает Result
```

<a id="sym-554348"></a>

## FOnlineFriendFacebook::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 37 · function

```
FString FOnlineFriendFacebook::GetDisplayName(const FString & Platform) const
```

AST · строки 37–43

```
39 Объявляет — static FString NameField(TEXT(FRIEND_FIELD_NAME));
40 Объявляет — FString Result;
41 Вызывает GetAccountData(NameField, Result)
42 Возвращает Result
```

<a id="sym-554349"></a>

## FOnlineFriendFacebook::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 45 · function

```
bool FOnlineFriendFacebook::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-554350"></a>

## FOnlineFriendFacebook::GetInviteStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 50 · function

```
EInviteStatus::Type FOnlineFriendFacebook::GetInviteStatus() const
```

AST · строки 50–53

```
52 Возвращает EInviteStatus::Accepted
```

<a id="sym-554351"></a>

## FOnlineFriendFacebook::GetPresence

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 55 · function

```
const FOnlineUserPresence & FOnlineFriendFacebook::GetPresence() const
```

Границы Ctags · строки 55–58

```
57 Возвращает Presence
```

<a id="sym-554352"></a>

## FOnlineFriendFacebook::Parse

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 60 · function

```
bool FOnlineFriendFacebook::Parse(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 60–74

```
62 Объявляет — bool bSuccess = false;
64 Если (FromJson(JsonObject))
66   Если (!UserIdStr.IsEmpty())
68     Записывает в UserIdPtr значение FUniqueNetIdFacebook::Create(UserIdStr)
69     Записывает в bSuccess значение true
73 Возвращает bSuccess
```

<a id="sym-554353"></a>

## FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 78 · function

```
FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 78–98

```
79 Инициализирует — : FacebookSubsystem(InSubsystem)
81 Вызывает check(FacebookSubsystem)
83 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook.OnlineFriendsFacebook"), TEXT("FriendsUrl"), FriendsUrl, GEngineIni))
85   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Missing FriendsUrl= in [OnlineSubsystemFacebook.OnlineFriendsFacebook] of DefaultEngine.ini"))
88 Вызывает FriendsUrl.ReplaceInline(TEXT("`ver"), *InSubsystem->GetAPIVer())
90 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineFriendsFacebook"), TEXT("FriendsFields"), FriendsFields, GEngineIni)
93 Вызывает FriendsFields.AddUnique(TEXT(FRIEND_FIELD_ID))
94 Вызывает FriendsFields.AddUnique(TEXT(FRIEND_FIELD_NAME))
95 Вызывает FriendsFields.AddUnique(TEXT(FRIEND_FIELD_FIRSTNAME))
96 Вызывает FriendsFields.AddUnique(TEXT(FRIEND_FIELD_LASTNAME))
97 Вызывает FriendsFields.AddUnique(TEXT(FRIEND_FIELD_PICTURE))
```

<a id="sym-554354"></a>

## FOnlineFriendsFacebookCommon::~FOnlineFriendsFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 100 · function

```
FOnlineFriendsFacebookCommon::~FOnlineFriendsFacebookCommon()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-554355"></a>

## FOnlineFriendsFacebookCommon::ReadFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 104 · function

```
bool FOnlineFriendsFacebookCommon::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 104–166

```
106 Объявляет — FString AccessToken;
107 Объявляет — FString ErrorStr;
109 Если (!ListName.Equals(EFriendsLists::ToString(EFriendsLists::Default), ESearchCase::IgnoreCase))
112   Записывает в ErrorStr значение TEXT("Only the default friends list is supported")
114 Иначе
114   Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
117     Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
119   Иначе
122     Цикл — for (TMap<IHttpRequest*, FPendingFriendsQuery>::TConstIterator It(FriendsQueryRequests); It; ++It)
124       Объявляет — const FPendingFriendsQuery& PendingFriendsQuery = It.Value();
125       Если (PendingFriendsQuery.LocalUserNum == LocalUserNum)
127         Записывает в ErrorStr значение FString::Printf(TEXT("Already pending friends read for LocalUserNum=%d."), LocalUserNum)
128         Выходит из ближайшего цикла или switch — break;
132     Записывает в AccessToken значение FacebookSubsystem->GetIdentityInterface()->GetAuthToken(LocalUserNum)
133     Если (AccessToken.IsEmpty())
135       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid access token for LocalUserNum=%d."), LocalUserNum)
139 Если (!ErrorStr.IsEmpty())
141   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("ReadFriendsList request failed. %s"), *ErrorStr)
142   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, ErrorStr)
143   Возвращает false
147 Объявляет — FOnlineFriendsList& FriendsList = FriendsMap.FindOrAdd(LocalUserNum);
148 Вызывает FriendsList.Friends.Empty()
150 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
151 Вызывает FriendsQueryRequests.Add(&HttpRequest.Get(), FPendingFriendsQuery(LocalUserNum))
154 Объявляет — FString FieldsStr = FString::Join(FriendsFields, TEXT(","));
157 Объявляет — FString FriendsQueryUrl = FriendsUrl.Replace(TEXT("`fields"), *FieldsStr, ESearchCase::IgnoreCase);
158 Записывает в FriendsQueryUrl значение FriendsQueryUrl.Replace(TEXT("`token"), *AccessToken, ESearchCase::IgnoreCase)
161 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete, Delegate)
162 Вызывает HttpRequest->SetURL(FriendsQueryUrl)
163 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
164 Вызывает HttpRequest->SetVerb(TEXT("GET"))
165 Возвращает HttpRequest->ProcessRequest()
```

<a id="sym-554356"></a>

## FOnlineFriendsFacebookCommon::DeleteFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 168 · function

```
bool FOnlineFriendsFacebookCommon::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 168–172

```
170 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, FString(TEXT("DeleteFriendsList() is not supported")))
171 Возвращает false
```

<a id="sym-554357"></a>

## FOnlineFriendsFacebookCommon::SendInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 174 · function

```
bool FOnlineFriendsFacebookCommon::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 174–178

```
176 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("SendInvite() is not supported")))
177 Возвращает false
```

<a id="sym-554358"></a>

## FOnlineFriendsFacebookCommon::AcceptInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 180 · function

```
bool FOnlineFriendsFacebookCommon::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 180–184

```
182 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("AcceptInvite() is not supported")))
183 Возвращает false
```

<a id="sym-554359"></a>

## FOnlineFriendsFacebookCommon::RejectInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 186 · function

```
bool FOnlineFriendsFacebookCommon::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 186–190

```
188 Вызывает TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("RejectInvite() is not supported")))
189 Возвращает false
```

<a id="sym-554360"></a>

## FOnlineFriendsFacebookCommon::SetFriendAlias

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 192 · function

```
void FOnlineFriendsFacebookCommon::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 192–200

```
194 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
195 Вызывает FacebookSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsFacebookCommon::SetFriendAlias is not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-554361"></a>

## FOnlineFriendsFacebookCommon::SetFriendAlias::__anonc686ff750102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 196 · function

```
FOnlineFriendsFacebookCommon::SetFriendAlias::__anonc686ff750102()
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
197 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsFacebookCommon::SetFriendAlias is not supported"))
198 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-554362"></a>

## FOnlineFriendsFacebookCommon::DeleteFriendAlias

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 202 · function

```
void FOnlineFriendsFacebookCommon::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 202–210

```
204 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
205 Вызывает FacebookSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsFacebookCommon::DeleteFriendAlias is not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-554363"></a>

## FOnlineFriendsFacebookCommon::DeleteFriendAlias::__anonc686ff750202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 206 · function

```
FOnlineFriendsFacebookCommon::DeleteFriendAlias::__anonc686ff750202()
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
207 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsFacebookCommon::DeleteFriendAlias is not supported"))
208 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-554364"></a>

## FOnlineFriendsFacebookCommon::DeleteFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 212 · function

```
bool FOnlineFriendsFacebookCommon::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 212–216

```
214 Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("DeleteFriend() is not supported")))
215 Возвращает false
```

<a id="sym-554365"></a>

## FOnlineFriendsFacebookCommon::GetFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 218 · function

```
bool FOnlineFriendsFacebookCommon::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST · строки 218–243

```
220 Объявляет — bool bResult = false;
221 Если (ListName.Equals(EFriendsLists::ToString(EFriendsLists::Default), ESearchCase::IgnoreCase))
224   Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
227     Объявляет — const FOnlineFriendsList* FriendsList = FriendsMap.Find(LocalUserNum);
228     Если (FriendsList != NULL)
230       Цикл — for (int32 FriendIdx = 0; FriendIdx < FriendsList->Friends.Num(); FriendIdx++)
232         Вызывает OutFriends.Add(FriendsList->Friends[FriendIdx])
234       Записывает в bResult значение true
238 Иначе
240   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Only the default friends list is supported"))
242 Возвращает bResult
```

<a id="sym-554366"></a>

## FOnlineFriendsFacebookCommon::GetFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 245 · function

```
TSharedPtr<FOnlineFriend> FOnlineFriendsFacebookCommon::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 245–274

```
247 Объявляет — TSharedPtr<FOnlineFriend> Result = nullptr;
248 Если (ListName.Equals(EFriendsLists::ToString(EFriendsLists::Default), ESearchCase::IgnoreCase))
251   Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
254     Объявляет — const FOnlineFriendsList* FriendsList = FriendsMap.Find(LocalUserNum);
255     Если (FriendsList != NULL)
257       Цикл — for (int32 FriendIdx = 0; FriendIdx < FriendsList->Friends.Num(); FriendIdx++)
259         Если (*FriendsList->Friends[FriendIdx]->GetUserId() == FriendId)
261           Записывает в Result значение FriendsList->Friends[FriendIdx]
262           Выходит из ближайшего цикла или switch — break;
268 Иначе
270   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Only the default friends list is supported"))
273 Возвращает Result
```

<a id="sym-554367"></a>

## FOnlineFriendsFacebookCommon::IsFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 276 · function

```
bool FOnlineFriendsFacebookCommon::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 276–293

```
278 Если (ListName.Equals(EFriendsLists::ToString(EFriendsLists::Default), ESearchCase::IgnoreCase))
280   Объявляет — TSharedPtr<FOnlineFriend> Friend = GetFriend(LocalUserNum, FriendId, ListName);
281   Если (Friend.IsValid() && Friend->GetInviteStatus() == EInviteStatus::Accepted)
284     Возвращает true
287 Иначе
289   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Only the default friends list is supported"))
292 Возвращает false
```

<a id="sym-554368"></a>

## FOnlineFriendsFacebookCommon::QueryRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 295 · function

```
bool FOnlineFriendsFacebookCommon::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 295–302

```
297 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsFacebookCommon::QueryRecentPlayers()"))
299 Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(UserId, Namespace, false, TEXT("not implemented"))
301 Возвращает false
```

<a id="sym-554369"></a>

## FOnlineFriendsFacebookCommon::GetRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 304 · function

```
bool FOnlineFriendsFacebookCommon::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 304–307

```
306 Возвращает false
```

<a id="sym-554370"></a>

## FOnlineFriendsFacebookCommon::DumpRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 309 · function

```
void FOnlineFriendsFacebookCommon::DumpRecentPlayers() const
```

AST · строки 309–312

```
310 Пустое тело функции.
```

<a id="sym-554371"></a>

## FOnlineFriendsFacebookCommon::BlockPlayer

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 314 · function

```
bool FOnlineFriendsFacebookCommon::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 314–317

```
316 Возвращает false
```

<a id="sym-554372"></a>

## FOnlineFriendsFacebookCommon::UnblockPlayer

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 319 · function

```
bool FOnlineFriendsFacebookCommon::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 319–322

```
321 Возвращает false
```

<a id="sym-554373"></a>

## FOnlineFriendsFacebookCommon::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 324 · function

```
bool FOnlineFriendsFacebookCommon::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 324–327

```
326 Возвращает false
```

<a id="sym-554374"></a>

## FOnlineFriendsFacebookCommon::GetBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 329 · function

```
bool FOnlineFriendsFacebookCommon::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 329–332

```
331 Возвращает false
```

<a id="sym-554375"></a>

## FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 334 · function

```
void FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FOnReadFriendsListComplete Delegate)
```

AST · строки 334–429

```
336 Объявляет — bool bResult = false;
337 Объявляет — bool bMoreToProcess = false;
338 Объявляет — FString ResponseStr, ErrorStr;
340 Объявляет — FPendingFriendsQuery PendingFriendsQuery = FriendsQueryRequests.FindRef(HttpRequest.Get());
342 Вызывает FriendsQueryRequests.Remove(HttpRequest.Get())
344 Если (bSucceeded && HttpResponse.IsValid())
347   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
348   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
350     Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("Query friends request complete. url=%s code=%d response=%s"), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
354     Объявляет — TSharedPtr<FJsonObject> JsonObject;
355     Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(ResponseStr);
357     Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
360       Объявляет — const TSharedPtr<FJsonObject>* PagingObject = nullptr;
361       Объявляет — FString NextURL;
362       Если (JsonObject->TryGetObjectField(TEXT(FRIEND_JSON_PAGING), PagingObject))
365         Вызывает (*PagingObject)->TryGetStringField(TEXT(FRIEND_JSON_NEXTURL), NextURL)
366         Записывает в bMoreToProcess значение !NextURL.IsEmpty()
369       Объявляет — const TSharedPtr<FJsonObject>* JsonSummary = nullptr;
370       Если (JsonObject->TryGetObjectField(TEXT(FRIEND_JSON_SUMMARY), JsonSummary))
373         Объявляет — int32 TotalCount = 0;
374         Вызывает (*JsonSummary)->TryGetNumberField(TEXT(FRIEND_JSON_FRIENDCOUNT), TotalCount)
375         Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("Total friend count %d"), TotalCount)
378       Объявляет — FOnlineFriendsList& FriendsList = FriendsMap.FindOrAdd(PendingFriendsQuery.LocalUserNum);
381       Объявляет — TArray<TSharedPtr<FJsonValue> > JsonFriends = JsonObject->GetArrayField(TEXT(FRIEND_JSON_FRIENDSLIST));
382       Цикл — for (TArray<TSharedPtr<FJsonValue> >::TConstIterator FriendIt(JsonFriends); FriendIt; ++FriendIt)
384         Объявляет — TSharedPtr<FJsonObject> JsonFriendEntry = (*FriendIt)->AsObject();
385         Объявляет — TSharedRef<FOnlineFriendFacebook> FriendEntry = MakeShared<FOnlineFriendFacebook>();
386         Если (FriendEntry->Parse(JsonFriendEntry))
389           Вызывает FriendsList.Friends.Add(FriendEntry)
393       Если (bMoreToProcess)
395         Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> NextHttpRequest = FHttpModule::Get().CreateRequest();
396         Вызывает FriendsQueryRequests.Add(&NextHttpRequest.Get(), FPendingFriendsQuery(PendingFriendsQuery.LocalUserNum))
399         Вызывает NextHttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete, Delegate)
400         Вызывает NextHttpRequest->SetURL(NextURL)
401         Вызывает NextHttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
402         Вызывает NextHttpRequest->SetVerb(TEXT("GET"))
403         Вызывает NextHttpRequest->ProcessRequest()
406       Записывает в bResult значение true
409   Иначе
411     Записывает в ErrorStr значение FString::Printf(TEXT("Invalid response. code=%d error=%s"), HttpResponse->GetResponseCode(), *ResponseStr)
415 Иначе
417   Записывает в ErrorStr значение TEXT("No response")
420 Если (!ErrorStr.IsEmpty())
422   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Query friends list request failed. %s"), *ErrorStr)
425 Если (!bMoreToProcess)
427   Вызывает Delegate.ExecuteIfBound(PendingFriendsQuery.LocalUserNum, bResult, EFriendsLists::ToString(EFriendsLists::Default), ErrorStr)
```

<a id="sym-554376"></a>

## FOnlineFriendsFacebookCommon::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.cpp, строка 431 · function

```
void FOnlineFriendsFacebookCommon::DumpBlockedPlayers() const
```

AST · строки 431–433

```
432 Пустое тело функции.
```

<a id="sym-554377"></a>

## FOnlineFriendFacebook::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 33 · prototype

```
FUniqueNetIdRef FOnlineFriendFacebook::GetUserId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554346)

<a id="sym-554378"></a>

## FOnlineFriendFacebook::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 34 · prototype

```
FString FOnlineFriendFacebook::GetRealName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554347)

<a id="sym-554379"></a>

## FOnlineFriendFacebook::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 35 · prototype

```
FString FOnlineFriendFacebook::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554348)

<a id="sym-554380"></a>

## FOnlineFriendFacebook::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 36 · prototype

```
bool FOnlineFriendFacebook::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554349)

<a id="sym-554381"></a>

## FOnlineFriendFacebook::GetInviteStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 40 · prototype

```
EInviteStatus::Type FOnlineFriendFacebook::GetInviteStatus() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554350)

<a id="sym-554382"></a>

## FOnlineFriendFacebook::GetPresence

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 41 · prototype

```
const FOnlineUserPresence & FOnlineFriendFacebook::GetPresence() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554351)

<a id="sym-554383"></a>

## FOnlineFriendFacebook::FOnlineFriendFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 48 · function

```
FOnlineFriendFacebook::FOnlineFriendFacebook(const FString & InUserId=TEXT (""))
```

AST · строки 48–51

```
49 Инициализирует — : UserIdPtr(FUniqueNetIdFacebook::Create(InUserId))
50 Пустое тело функции.
```

<a id="sym-554384"></a>

## FOnlineFriendFacebook::~FOnlineFriendFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 56 · function

```
FOnlineFriendFacebook::~FOnlineFriendFacebook()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-554385"></a>

## FOnlineFriendFacebook::Parse

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 65 · prototype

```
bool FOnlineFriendFacebook::Parse(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0555.md#sym-554352)

Комментарий исходника

```
Parse Json friend request data

@param JsonObject a json payload from a friend request
```

<a id="sym-554386"></a>

## FOnlineFriendFacebook::GetAccountData

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 77 · function

```
bool FOnlineFriendFacebook::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 77–86

```
79 Объявляет — const FString* FoundVal = AccountData.Find(Key);
80 Если (FoundVal != NULL)
82   Записывает в OutVal значение *FoundVal
83   Возвращает true
85 Возвращает false
```

<a id="sym-554387"></a>

## FOnlineFriendFacebook::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 101 · prototype

```
BEGIN_JSON_SERIALIZER FOnlineFriendFacebook::JSON_SERIALIZE(FRIEND_FIELD_ID,UserIdStr)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554388"></a>

## FOnlineFriendFacebook::JSON_SERIALIZE_OBJECT_SERIALIZABLE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 102 · prototype

```
FOnlineFriendFacebook::JSON_SERIALIZE_OBJECT_SERIALIZABLE(FRIEND_FIELD_PICTURE,Picture)
```

[Одноимённые определения макроса](macros.md#macro-716)

<a id="sym-554389"></a>

## FOnlineFriendFacebook::JSON_SERIALIZE_SIMPLECOPY

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 103 · prototype

```
FOnlineFriendFacebook::JSON_SERIALIZE_SIMPLECOPY(AccountData)
```

[Одноимённые определения макроса](macros.md#macro-718)

<a id="sym-554390"></a>

## FOnlineFriendsFacebookCommon::ReadFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 121 · prototype

```
bool FOnlineFriendsFacebookCommon::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554355)

<a id="sym-554391"></a>

## FOnlineFriendsFacebookCommon::DeleteFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 122 · prototype

```
bool FOnlineFriendsFacebookCommon::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554356)

<a id="sym-554392"></a>

## FOnlineFriendsFacebookCommon::SendInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 123 · prototype

```
bool FOnlineFriendsFacebookCommon::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554357)

<a id="sym-554393"></a>

## FOnlineFriendsFacebookCommon::AcceptInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 124 · prototype

```
bool FOnlineFriendsFacebookCommon::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554358)

<a id="sym-554394"></a>

## FOnlineFriendsFacebookCommon::RejectInvite

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 125 · prototype

```
bool FOnlineFriendsFacebookCommon::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554359)

<a id="sym-554395"></a>

## FOnlineFriendsFacebookCommon::SetFriendAlias

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 126 · prototype

```
void FOnlineFriendsFacebookCommon::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554360)

<a id="sym-554396"></a>

## FOnlineFriendsFacebookCommon::DeleteFriendAlias

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 127 · prototype

```
void FOnlineFriendsFacebookCommon::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554362)

<a id="sym-554397"></a>

## FOnlineFriendsFacebookCommon::DeleteFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 128 · prototype

```
bool FOnlineFriendsFacebookCommon::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554364)

<a id="sym-554398"></a>

## FOnlineFriendsFacebookCommon::GetFriendsList

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 129 · prototype

```
bool FOnlineFriendsFacebookCommon::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0555.md#sym-554365)

<a id="sym-554399"></a>

## FOnlineFriendsFacebookCommon::GetFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 130 · prototype

```
TSharedPtr<FOnlineFriend> FOnlineFriendsFacebookCommon::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554366)

<a id="sym-554400"></a>

## FOnlineFriendsFacebookCommon::IsFriend

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 131 · prototype

```
bool FOnlineFriendsFacebookCommon::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554367)

<a id="sym-554401"></a>

## FOnlineFriendsFacebookCommon::QueryRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 132 · prototype

```
bool FOnlineFriendsFacebookCommon::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0555.md#sym-554368)

<a id="sym-554402"></a>

## FOnlineFriendsFacebookCommon::GetRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 133 · prototype

```
bool FOnlineFriendsFacebookCommon::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0555.md#sym-554369)

<a id="sym-554403"></a>

## FOnlineFriendsFacebookCommon::DumpRecentPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 134 · prototype

```
void FOnlineFriendsFacebookCommon::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554370)

<a id="sym-554404"></a>

## FOnlineFriendsFacebookCommon::BlockPlayer

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 135 · prototype

```
bool FOnlineFriendsFacebookCommon::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554371)

<a id="sym-554405"></a>

## FOnlineFriendsFacebookCommon::UnblockPlayer

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 136 · prototype

```
bool FOnlineFriendsFacebookCommon::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554372)

<a id="sym-554406"></a>

## FOnlineFriendsFacebookCommon::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 137 · prototype

```
bool FOnlineFriendsFacebookCommon::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554373)

<a id="sym-554407"></a>

## FOnlineFriendsFacebookCommon::GetBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 138 · prototype

```
bool FOnlineFriendsFacebookCommon::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0555.md#sym-554374)

<a id="sym-554408"></a>

## FOnlineFriendsFacebookCommon::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 139 · prototype

```
void FOnlineFriendsFacebookCommon::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554376)

<a id="sym-554409"></a>

## FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 148 · prototype

```
FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554353)

Комментарий исходника

```
Constructor

@param InSubsystem Facebook subsystem being used
```

<a id="sym-554410"></a>

## FOnlineFriendsFacebookCommon::~FOnlineFriendsFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 153 · prototype

```
FOnlineFriendsFacebookCommon::~FOnlineFriendsFacebookCommon()
```

[Разбор связанной реализации](symbols-0555.md#sym-554354)

Комментарий исходника

```
Destructor
```

<a id="sym-554411"></a>

## FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 171 · prototype

```
FOnlineFriendsFacebookCommon::FOnlineFriendsFacebookCommon()
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-554412"></a>

## FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 176 · prototype

```
void FOnlineFriendsFacebookCommon::QueryFriendsList_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FOnReadFriendsListComplete Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554375)

Комментарий исходника

```
Delegate called when a user /me request from Facebook is complete
```

<a id="sym-554413"></a>

## FOnlineFriendsFacebookCommon::FPendingFriendsQuery::FPendingFriendsQuery

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineFriendsFacebookCommon.h, строка 187 · function

```
FOnlineFriendsFacebookCommon::FPendingFriendsQuery::FPendingFriendsQuery(int32 InLocalUserNum=0)
```

AST · строки 187–190

```
188 Инициализирует — : LocalUserNum(InLocalUserNum)
189 Пустое тело функции.
```

<a id="sym-554414"></a>

## FOnlineIdentityFacebookCommon::FOnlineIdentityFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 16 · function

```
FOnlineIdentityFacebookCommon::FOnlineIdentityFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 16–34

```
17 Инициализирует — : FacebookSubsystem(InSubsystem)
19 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("MeURL"), MeURL, GEngineIni))
21   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing MeURL= in [OnlineSubsystemFacebook.OnlineIdentityFacebook] of DefaultEngine.ini"))
24 Вызывает MeURL.ReplaceInline(TEXT("`ver"), *InSubsystem->GetAPIVer())
27 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("ProfileFields"), ProfileFields, GEngineIni)
29 Вызывает ProfileFields.AddUnique(TEXT(ME_FIELD_ID))
30 Вызывает ProfileFields.AddUnique(TEXT(ME_FIELD_NAME))
31 Вызывает ProfileFields.AddUnique(TEXT(ME_FIELD_FIRSTNAME))
32 Вызывает ProfileFields.AddUnique(TEXT(ME_FIELD_LASTNAME))
33 Вызывает ProfileFields.AddUnique(TEXT(ME_FIELD_PICTURE))
```

<a id="sym-554415"></a>

## FOnlineIdentityFacebookCommon::GetUserAccount

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 36 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityFacebookCommon::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 36–47

```
38 Объявляет — TSharedPtr<FUserOnlineAccount> Result;
40 Объявляет — const TSharedRef<FUserOnlineAccountFacebookCommon>* FoundUserAccount = UserAccounts.Find(UserId.ToString());
41 Если (FoundUserAccount != nullptr)
43   Записывает в Result значение *FoundUserAccount
46 Возвращает Result
```

<a id="sym-554416"></a>

## FOnlineIdentityFacebookCommon::GetAllUserAccounts

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 49 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityFacebookCommon::GetAllUserAccounts() const
```

AST · строки 49–59

```
51 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
53 Цикл — for (FUserOnlineAccountFacebookMap::TConstIterator It(UserAccounts); It; ++It)
55   Вызывает Result.Add(It.Value())
58 Возвращает Result
```

<a id="sym-554417"></a>

## FOnlineIdentityFacebookCommon::GetUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 61 · function

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 61–69

```
63 Объявляет — const FUniqueNetIdPtr* FoundId = UserIds.Find(LocalUserNum);
64 Если (FoundId != nullptr)
66   Возвращает *FoundId
68 Возвращает nullptr
```

<a id="sym-554418"></a>

## FOnlineIdentityFacebookCommon::ProfileRequest

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 71 · function

```
void FOnlineIdentityFacebookCommon::ProfileRequest(int32 LocalUserNum,const FString & AccessToken,const TArray<FString> & InProfileFields,FOnProfileRequestComplete & InCompletionDelegate)
```

AST · строки 71–118

```
73 Объявляет — FString ErrorStr;
74 Объявляет — bool bStarted = false;
75 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
77   Если (!MeURL.IsEmpty())
79     Если (!AccessToken.IsEmpty())
81       Записывает в bStarted значение true
84       Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
85       Вызывает LoginUserRequests.Add(&HttpRequest.Get(), FPendingLoginUser(LocalUserNum, AccessToken))
87       Объявляет — FString FinalURL = MeURL.Replace(TEXT("`token"), *AccessToken, ESearchCase::IgnoreCase);
88       Если (InProfileFields.Num() > 0)
90         Обновляет FinalURL операцией += с FString::Printf(TEXT("&fields=%s"), *FString::Join(InProfileFields, TEXT(",")))
93       Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineIdentityFacebookCommon::MeUser_HttpRequestComplete, InCompletionDelegate)
94       Вызывает HttpRequest->SetURL(FinalURL)
95       Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
96       Вызывает HttpRequest->SetVerb(TEXT("GET"))
97       Вызывает HttpRequest->ProcessRequest()
99     Иначе
101       Записывает в ErrorStr значение TEXT("No access token specified")
104   Иначе
106     Записывает в ErrorStr значение TEXT("No MeURL specified in DefaultEngine.ini")
109 Иначе
111   Записывает в ErrorStr значение TEXT("Invalid local user num")
114 Если (!bStarted)
116   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, ErrorStr)
```

<a id="sym-554419"></a>

## FOnlineIdentityFacebookCommon::MeUser_HttpRequestComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 120 · function

```
void FOnlineIdentityFacebookCommon::MeUser_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FOnProfileRequestComplete InCompletionDelegate)
```

AST · строки 120–186

```
122 Объявляет — bool bResult = false;
123 Объявляет — FString ResponseStr, ErrorStr;
125 Объявляет — FPendingLoginUser PendingRegisterUser = LoginUserRequests.FindRef(HttpRequest.Get());
127 Вызывает LoginUserRequests.Remove(HttpRequest.Get())
129 Если (bSucceeded && HttpResponse.IsValid())
132   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
133   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
135     Ветка препроцессора — #if UE_BUILD_SHIPPING
136       Объявляет — static const FString URL = TEXT("[REDACTED]");
137       Ветка препроцессора — #else
138         Объявляет — const FString URL = HttpRequest->GetURL();
140     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("RegisterUser request complete. url=%s code=%d response=%s"), *URL, HttpResponse->GetResponseCode(), *ResponseStr)
143     Объявляет — TSharedRef<FUserOnlineAccountFacebook> User = MakeShared<FUserOnlineAccountFacebook>();
144     Если (User->Parse(PendingRegisterUser.AccessToken, ResponseStr))
147       Вызывает UserAccounts.Add(User->GetUserId()->ToString(), User)
149       Вызывает UserIds.Add(PendingRegisterUser.LocalUserNum, User->GetUserId())
151       Записывает в bResult значение true
153     Иначе
155       Записывает в ErrorStr значение FString::Printf(TEXT("Error parsing login. payload=%s"), *ResponseStr)
159   Иначе
161     Объявляет — FErrorFacebook Error;
162     Вызывает Error.FromJson(ResponseStr)
163     Если (Error.Error.Type == TEXT("OAuthException"))
165       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("OAuthError: %s"), *Error.ToDebugString())
166       Записывает в ErrorStr значение FB_AUTH_EXPIRED_CREDS
168     Иначе
170       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid response. code=%d error=%s"), HttpResponse->GetResponseCode(), *ResponseStr)
175 Иначе
177   Записывает в ErrorStr значение TEXT("No response")
180 Если (!ErrorStr.IsEmpty())
182   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("RegisterUser request failed. %s"), *ErrorStr)
185 Вызывает InCompletionDelegate.ExecuteIfBound(PendingRegisterUser.LocalUserNum, bResult, ErrorStr)
```

<a id="sym-554420"></a>

## FOnlineIdentityFacebookCommon::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 188 · function

```
void FOnlineIdentityFacebookCommon::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & InCompletionDelegate)
```

AST · строки 188–201

```
190 Объявляет — IOnlineSharingPtr SharingInt = FacebookSubsystem->GetSharingInterface();
191 Если (ensure(SharingInt.IsValid()))
193   Вызывает SharingInt->RequestCurrentPermissions(LocalUserNum, InCompletionDelegate)
195 Иначе
197   Объявляет — FString ErrorStr = TEXT("No sharing interface, unable to request current sharing permissions");
198   Объявляет — TArray<FSharingPermission> EmptyPermissions;
199   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, EmptyPermissions)
```

<a id="sym-554421"></a>

## FOnlineIdentityFacebookCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 203 · function

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 203–211

```
205 Если (Bytes != nullptr && Size > 0)
207   Объявляет — FString StrId = FString::ConstructFromPtrSize((TCHAR*)Bytes, Size);
208   Возвращает FUniqueNetIdFacebook::Create(StrId)
210 Возвращает nullptr
```

<a id="sym-554422"></a>

## FOnlineIdentityFacebookCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 213 · function

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdFacebook::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает FUniqueNetIdFacebook::Create(Str)
```

<a id="sym-554423"></a>

## FOnlineIdentityFacebookCommon::AutoLogin

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 218 · function

```
bool FOnlineIdentityFacebookCommon::AutoLogin(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 218–221

```
220 Возвращает false
```

<a id="sym-554424"></a>

## FOnlineIdentityFacebookCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 223 · function

```
ELoginStatus::Type FOnlineIdentityFacebookCommon::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 223–231

```
225 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
226 Если (UserId.IsValid())
228   Возвращает GetLoginStatus(*UserId)
230 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-554425"></a>

## FOnlineIdentityFacebookCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 233 · function

```
ELoginStatus::Type FOnlineIdentityFacebookCommon::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 233–243

```
235 Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(UserId);
236 Если (UserAccount.IsValid() && UserAccount->GetUserId()->IsValid() && !UserAccount->GetAccessToken().IsEmpty())
240   Возвращает ELoginStatus::LoggedIn
242 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-554426"></a>

## FOnlineIdentityFacebookCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 245 · function

```
FString FOnlineIdentityFacebookCommon::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 245–253

```
247 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
248 Если (UserId.IsValid())
250   Возвращает GetPlayerNickname(*UserId)
252 Возвращает TEXT("")
```

<a id="sym-554427"></a>

## FOnlineIdentityFacebookCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 255 · function

```
FString FOnlineIdentityFacebookCommon::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 255–264

```
257 Объявляет — const TSharedRef<FUserOnlineAccountFacebookCommon>* FoundUserAccount = UserAccounts.Find(UserId.ToString());
258 Если (FoundUserAccount != nullptr)
260   Объявляет — const TSharedRef<FUserOnlineAccountFacebookCommon>& UserAccount = *FoundUserAccount;
261   Возвращает UserAccount->GetRealName()
263 Возвращает TEXT("")
```

<a id="sym-554428"></a>

## FOnlineIdentityFacebookCommon::GetAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 266 · function

```
FString FOnlineIdentityFacebookCommon::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 266–278

```
268 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
269 Если (UserId.IsValid())
271   Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(*UserId);
272   Если (UserAccount.IsValid())
274     Возвращает UserAccount->GetAccessToken()
277 Возвращает FString()
```

<a id="sym-554429"></a>

## FOnlineIdentityFacebookCommon::RevokeAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 280 · function

```
void FOnlineIdentityFacebookCommon::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 280–288

```
282 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityFacebookCommon::RevokeAuthToken not implemented"))
283 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
284 Вызывает FacebookSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-554430"></a>

## FOnlineIdentityFacebookCommon::RevokeAuthToken::__anona2065b940102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 285 · function

```
FOnlineIdentityFacebookCommon::RevokeAuthToken::__anona2065b940102()
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [UserIdRef, Delegate]
286 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-554431"></a>

## FOnlineIdentityFacebookCommon::GetUserPrivilege

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 290 · function

```
void FOnlineIdentityFacebookCommon::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 290–293

```
292 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-554432"></a>

## FOnlineIdentityFacebookCommon::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 295 · function

```
FPlatformUserId FOnlineIdentityFacebookCommon::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 295–307

```
297 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
299   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
300   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == UniqueNetId))
302     Возвращает GetPlatformUserIdFromLocalUserNum(i)
306 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-554433"></a>

## FOnlineIdentityFacebookCommon::GetAuthType

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.cpp, строка 309 · function

```
FString FOnlineIdentityFacebookCommon::GetAuthType() const
```

AST · строки 309–312

```
311 Возвращает AUTH_TYPE_FACEBOOK
```

<a id="sym-554434"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 23 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnProfileRequestComplete,int32,bool,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProfileRequestComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-554435"></a>

## FOnlineIdentityFacebookCommon::AutoLogin

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 49 · prototype

```
bool FOnlineIdentityFacebookCommon::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554423)

Комментарий исходника

```
IOnlineIdentity
```

<a id="sym-554436"></a>

## FOnlineIdentityFacebookCommon::GetUserAccount

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 50 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityFacebookCommon::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554415)

<a id="sym-554437"></a>

## FOnlineIdentityFacebookCommon::GetAllUserAccounts

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 51 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityFacebookCommon::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554416)

<a id="sym-554438"></a>

## FOnlineIdentityFacebookCommon::GetUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 52 · prototype

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554417)

<a id="sym-554439"></a>

## FOnlineIdentityFacebookCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 53 · prototype

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0555.md#sym-554421)

<a id="sym-554440"></a>

## FOnlineIdentityFacebookCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 54 · prototype

```
FUniqueNetIdPtr FOnlineIdentityFacebookCommon::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0555.md#sym-554422)

<a id="sym-554441"></a>

## FOnlineIdentityFacebookCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 55 · prototype

```
ELoginStatus::Type FOnlineIdentityFacebookCommon::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554424)

<a id="sym-554442"></a>

## FOnlineIdentityFacebookCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 56 · prototype

```
ELoginStatus::Type FOnlineIdentityFacebookCommon::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554425)

<a id="sym-554443"></a>

## FOnlineIdentityFacebookCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 57 · prototype

```
FString FOnlineIdentityFacebookCommon::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554426)

<a id="sym-554444"></a>

## FOnlineIdentityFacebookCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 58 · prototype

```
FString FOnlineIdentityFacebookCommon::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554427)

<a id="sym-554445"></a>

## FOnlineIdentityFacebookCommon::GetAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 59 · prototype

```
FString FOnlineIdentityFacebookCommon::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554428)

<a id="sym-554446"></a>

## FOnlineIdentityFacebookCommon::RevokeAuthToken

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 60 · prototype

```
void FOnlineIdentityFacebookCommon::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554429)

<a id="sym-554447"></a>

## FOnlineIdentityFacebookCommon::GetUserPrivilege

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 61 · prototype

```
void FOnlineIdentityFacebookCommon::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0555.md#sym-554431)

<a id="sym-554448"></a>

## FOnlineIdentityFacebookCommon::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 62 · prototype

```
FPlatformUserId FOnlineIdentityFacebookCommon::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554432)

<a id="sym-554449"></a>

## FOnlineIdentityFacebookCommon::GetAuthType

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 63 · prototype

```
FString FOnlineIdentityFacebookCommon::GetAuthType() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554433)

<a id="sym-554450"></a>

## FOnlineIdentityFacebookCommon::FOnlineIdentityFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 67 · prototype

```
FOnlineIdentityFacebookCommon::FOnlineIdentityFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554414)

<a id="sym-554451"></a>

## FOnlineIdentityFacebookCommon::~FOnlineIdentityFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 72 · function

```
FOnlineIdentityFacebookCommon::~FOnlineIdentityFacebookCommon()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-554452"></a>

## FOnlineIdentityFacebookCommon::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 94 · prototype

```
void FOnlineIdentityFacebookCommon::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554420)

Комментарий исходника

```
Retrieve the permissions for a given user and access token

@param LocalUserNum the controller number of the associated user
@param InCompletionDelegate delegate to fire when request is completed
```

<a id="sym-554453"></a>

## FOnlineIdentityFacebookCommon::MeUser_HttpRequestComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 106 · prototype

```
void FOnlineIdentityFacebookCommon::MeUser_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FOnProfileRequestComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554419)

Комментарий исходника

```
Delegate called when a user /me request from Facebook is complete
```

<a id="sym-554454"></a>

## FOnlineIdentityFacebookCommon::FPendingLoginUser::FPendingLoginUser

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineIdentityFacebookCommon.h, строка 111 · function

```
FOnlineIdentityFacebookCommon::FPendingLoginUser::FPendingLoginUser(int32 InLocalUserNum=0,const FString & InAccessToken=FString ())
```

AST · строки 111–119

```
115 Инициализирует — : LocalUserNum(InLocalUserNum) , AccessToken(InAccessToken)
117 Пустое тело функции.
```

<a id="sym-554455"></a>

## FFacebookPermissions::GetPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 10 · function

```
void FFacebookPermissions::GetPermissions(TArray<FSharingPermission> & OutPermissions)
```

AST · строки 10–15

```
12 Вызывает OutPermissions.Empty(GrantedPerms.Num() + DeclinedPerms.Num())
13 Вызывает OutPermissions.Append(GrantedPerms)
14 Вызывает OutPermissions.Append(DeclinedPerms)
```

<a id="sym-554456"></a>

## FFacebookPermissions::Setup

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 17 · function

```
void FFacebookPermissions::Setup()
```

AST · строки 17–24

```
21 Вызывает SharingPermissionsMap.Add(EOnlineSharingCategory::Friends, { TEXT(PERM_READ_FRIENDS) })
22 Вызывает SharingPermissionsMap.Add(EOnlineSharingCategory::Email, { TEXT(PERM_READ_EMAIL) })
23 Вызывает SharingPermissionsMap.Add(EOnlineSharingCategory::ProfileInfo, { TEXT(PERM_PUBLIC_PROFILE), TEXT(PERM_PUBLIC_GAMING_PROFILE) })
```

<a id="sym-554457"></a>

## FFacebookPermissions::Reset

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 26 · function

```
void FFacebookPermissions::Reset()
```

AST · строки 26–30

```
28 Вызывает GrantedPerms.Empty()
29 Вызывает DeclinedPerms.Empty()
```

<a id="sym-554458"></a>

## FFacebookPermissions::GetCategoryFromFacebookPermission

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 32 · function

```
EOnlineSharingCategory FFacebookPermissions::GetCategoryFromFacebookPermission(const FString & FacebookPermission) const
```

AST · строки 32–46

```
34 Объявляет — EOnlineSharingCategory Cat = EOnlineSharingCategory::None;
35 Перебор — for (const auto& Iter : SharingPermissionsMap)
37   Объявляет — EOnlineSharingCategory TmpCat = Iter.Key;
38   Объявляет — const TArray<FString>& TmpValue = Iter.Value;
39   Если (TmpValue.Contains(FacebookPermission))
41     Записывает в Cat значение TmpCat
42     Выходит из ближайшего цикла или switch — break;
45 Возвращает Cat
```

<a id="sym-554459"></a>

## FFacebookPermissions::RefreshPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 48 · function

```
bool FFacebookPermissions::RefreshPermissions(const FString & NewJsonStr)
```

AST · строки 48–92

```
50 Если (!NewJsonStr.IsEmpty())
52   Объявляет — FFacebookPermissionsJson Data;
53   Если (Data.FromJson(NewJsonStr))
55     Вызывает GrantedPerms.Empty(Data.Permissions.Num())
56     Вызывает DeclinedPerms.Empty(Data.Permissions.Num())
58     Объявляет — const FString Granted(TEXT(PERM_GRANTED));
59     Объявляет — const FString Declined(TEXT(PERM_DECLINED));
60     Перебор — for (const FFacebookPermissionsJson::FFacebookPermissionJson& Perm : Data.Permissions)
62       Объявляет — const EOnlineSharingCategory Cat = GetCategoryFromFacebookPermission(Perm.Name);
64       Если (Cat != EOnlineSharingCategory::None)
66         Объявляет — FSharingPermission NewPerm(Perm.Name, Cat);
67         Если (Perm.Status == Granted)
69           Записывает в NewPerm.Status значение EOnlineSharingPermissionState::Granted
70           Вызывает GrantedPerms.Add(MoveTemp(NewPerm))
72         Иначе
72           Если (Perm.Status == Declined)
74             Записывает в NewPerm.Status значение EOnlineSharingPermissionState::Declined
75             Вызывает DeclinedPerms.Add(MoveTemp(NewPerm))
77           Иначе
79             Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Unknown permission status %s %s"), *Perm.Name, *Perm.Status)
82       Иначе
84         Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Permission not mapped to any category %s"), *Perm.Name)
87     Возвращает true
91 Возвращает false
```

<a id="sym-554460"></a>

## FFacebookPermissions::RefreshPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 94 · function

```
void FFacebookPermissions::RefreshPermissions(const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

AST · строки 94–128

```
96 Вызывает GrantedPerms.Empty(GrantedPermissions.Num())
97 Вызывает DeclinedPerms.Empty(DeclinedPermissions.Num())
99 Перебор — for (const FString& PermissionName : GrantedPermissions)
101   Объявляет — const EOnlineSharingCategory Cat = GetCategoryFromFacebookPermission(PermissionName);
103   Если (Cat != EOnlineSharingCategory::None)
105     Объявляет — FSharingPermission NewPerm(PermissionName, Cat);
106     Вызывает GrantedPerms.Add(MoveTemp(NewPerm))
108   Иначе
110     Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Permission not mapped to any category %s"), *PermissionName)
114 Перебор — for (const FString& PermissionName : DeclinedPermissions)
116   Объявляет — const EOnlineSharingCategory Cat = GetCategoryFromFacebookPermission(PermissionName);
118   Если (Cat != EOnlineSharingCategory::None)
120     Объявляет — FSharingPermission NewPerm(PermissionName, Cat);
121     Вызывает DeclinedPerms.Add(MoveTemp(NewPerm))
123   Иначе
125     Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Permission not mapped to any category %s"), *PermissionName)
```

<a id="sym-554461"></a>

## FFacebookPermissions::HasPermission

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 130 · function

```
bool FFacebookPermissions::HasPermission(EOnlineSharingCategory RequestedPermission,TArray<FSharingPermission> & OutMissingPermissions) const
```

AST · строки 130–156

```
132 Цикл — for (FSharingPermissionsMap::TConstIterator It(SharingPermissionsMap); It; ++It)
134   Объявляет — EOnlineSharingCategory Category = It.Key();
135   Если ((RequestedPermission & Category) != EOnlineSharingCategory::None)
137     Объявляет — const TArray<FString>& PermsReqd = It.Value();
138     Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("PermissionsMap[%s] - [%i]"), ToString(Category), PermsReqd.Num())
139     Перебор — for (const FString& PermReqd : PermsReqd)
141       Если (!GrantedPerms.ContainsByPredicate([PermReqd](FSharingPermission& PermToCheck) { return PermToCheck.Name == PermReqd; }))
143         Объявляет — FSharingPermission Permission(PermReqd, Category);
144         Если (DeclinedPerms.ContainsByPredicate([PermReqd](FSharingPermission& PermToCheck) { return PermToCheck.Name == PermReqd; }))
146           Записывает в Permission.Status значение EOnlineSharingPermissionState::Declined
149         Вызывает OutMissingPermissions.AddUnique(Permission)
155 Возвращает (OutMissingPermissions.Num() == 0)
```

<a id="sym-554462"></a>

## FFacebookPermissions::HasPermission::__anon19c186160102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 141 · function

```
FFacebookPermissions::HasPermission::__anon19c186160102(FSharingPermission& PermToCheck)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [PermReqd]
141 Возвращает PermToCheck.Name == PermReqd
```

<a id="sym-554463"></a>

## FFacebookPermissions::HasPermission::__anon19c186160202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 144 · function

```
FFacebookPermissions::HasPermission::__anon19c186160202(FSharingPermission& PermToCheck)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [PermReqd]
144 Возвращает PermToCheck.Name == PermReqd
```

<a id="sym-554464"></a>

## FOnlineSharingFacebookCommon::FOnlineSharingFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 158 · function

```
FOnlineSharingFacebookCommon::FOnlineSharingFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

AST · строки 158–176

```
159 Инициализирует — : Subsystem(InSubsystem)
161 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook.OnlineSharingFacebook"), TEXT("PermissionsURL"), PermissionsURL, GEngineIni))
163   Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Missing PermissionsURL= in [OnlineSubsystemFacebook.OnlineSharingFacebook] of DefaultEngine.ini"))
166 Вызывает PermissionsURL.ReplaceInline(TEXT("`ver"), *InSubsystem->GetAPIVer())
168 Вызывает CurrentPermissions.Setup()
170 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
171 Вызывает check(IdentityInt.IsValid())
172 Цикл — for (int32 i = 0; i < MAX_LOCAL_PLAYERS; i++)
174   Записывает в LoginStatusChangedDelegates[i] значение IdentityInt->AddOnLoginStatusChangedDelegate_Handle(i, FOnLoginStatusChangedDelegate::CreateRaw(this, &FOnlineSharingFacebookCommon::OnLoginStatusChanged))
```

<a id="sym-554465"></a>

## FOnlineSharingFacebookCommon::~FOnlineSharingFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 178 · function

```
FOnlineSharingFacebookCommon::~FOnlineSharingFacebookCommon()
```

AST · строки 178–188

```
180 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
181 Если (IdentityInt.IsValid())
183   Цикл — for (int32 i = 0; i < MAX_LOCAL_PLAYERS; i++)
185     Вызывает IdentityInt->ClearOnLoginStatusChangedDelegate_Handle(i, LoginStatusChangedDelegates[i])
```

<a id="sym-554466"></a>

## FOnlineSharingFacebookCommon::SetCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 190 · function

```
void FOnlineSharingFacebookCommon::SetCurrentPermissions(const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

Передаёт управление CurrentPermissions.RefreshPermissions с аргументами GrantedPermissions, DeclinedPermissions. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает CurrentPermissions.RefreshPermissions(GrantedPermissions, DeclinedPermissions)
```

<a id="sym-554467"></a>

## FOnlineSharingFacebookCommon::OnLoginStatusChanged

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 195 · function

```
void FOnlineSharingFacebookCommon::OnLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & UserId)
```

AST · строки 195–201

```
197 Если (OldStatus == ELoginStatus::LoggedIn && NewStatus == ELoginStatus::NotLoggedIn)
199   Вызывает CurrentPermissions.Reset()
```

<a id="sym-554468"></a>

## FOnlineSharingFacebookCommon::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 203 · function

```
void FOnlineSharingFacebookCommon::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & CompletionDelegate)
```

AST · строки 203–247

```
205 Объявляет — FString Error;
206 Объявляет — bool bStarted = false;
207 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
209   Если (!PermissionsURL.IsEmpty())
211     Объявляет — const FString AccessToken = Subsystem->GetIdentityInterface()->GetAuthToken(LocalUserNum);
212     Если (!AccessToken.IsEmpty())
214       Записывает в bStarted значение true
217       Объявляет — FString FinalURL = PermissionsURL.Replace(TEXT("`token"), *AccessToken, ESearchCase::IgnoreCase);
219       Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
220       Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineSharingFacebookCommon::Permissions_HttpComplete, LocalUserNum, CompletionDelegate)
221       Вызывает HttpRequest->SetURL(FinalURL)
222       Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
223       Вызывает HttpRequest->SetVerb(TEXT("GET"))
224       Вызывает HttpRequest->ProcessRequest()
226     Иначе
228       Записывает в Error значение TEXT("No access token specified")
231   Иначе
233     Записывает в Error значение TEXT("No MeURL specified in DefaultEngine.ini")
236 Иначе
238   Записывает в Error значение TEXT("Invalid local user num")
241 Если (!bStarted)
243   Объявляет — TArray<FSharingPermission> Permissions;
244   Вызывает CurrentPermissions.GetPermissions(Permissions)
245   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false, Permissions)
```

<a id="sym-554469"></a>

## FOnlineSharingFacebookCommon::Permissions_HttpComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 249 · function

```
void FOnlineSharingFacebookCommon::Permissions_HttpComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 LocalUserNum,FOnRequestCurrentPermissionsComplete CompletionDelegate)
```

AST · строки 249–306

```
251 Объявляет — bool bResult = false;
252 Объявляет — FString ResponseStr, ErrorStr;
254 Если (bSucceeded && HttpResponse.IsValid())
257   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
258   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
260     Ветка препроцессора — #if UE_BUILD_SHIPPING
261       Объявляет — static const FString URL = TEXT("[REDACTED]");
262       Ветка препроцессора — #else
263         Объявляет — const FString URL = HttpRequest->GetURL();
265     Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("Permissions request complete. url=%s code=%d response=%s"), *URL, HttpResponse->GetResponseCode(), *ResponseStr)
268     Если (CurrentPermissions.RefreshPermissions(ResponseStr))
270       Записывает в bResult значение true
272     Иначе
274       Вызывает UE_LOG_ONLINE_SHARING(Verbose, TEXT("Failed to parse permissions"))
277   Иначе
279     Объявляет — FErrorFacebook Error;
280     Вызывает Error.FromJson(ResponseStr)
281     Если (Error.Error.Type == TEXT("OAuthException"))
283       Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("OAuthError: %s"), *Error.ToDebugString())
284       Записывает в ErrorStr значение FB_AUTH_EXPIRED_CREDS
286     Иначе
288       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid response. code=%d error=%s"), HttpResponse->GetResponseCode(), *ResponseStr)
293 Иначе
295   Записывает в ErrorStr значение TEXT("No response")
298 Если (!ErrorStr.IsEmpty())
300   Вызывает UE_LOG_ONLINE_SHARING(Warning, TEXT("Permissions request failed. %s"), *ErrorStr)
303 Объявляет — TArray<FSharingPermission> Permissions;
304 Вызывает GetCurrentPermissions(LocalUserNum, Permissions)
305 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, bResult, Permissions)
```

<a id="sym-554470"></a>

## FOnlineSharingFacebookCommon::GetCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 308 · function

```
void FOnlineSharingFacebookCommon::GetCurrentPermissions(int32 LocalUserNum,TArray<FSharingPermission> & OutPermissions)
```

Возвращает результат CurrentPermissions.GetPermissions с аргументами OutPermissions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает CurrentPermissions.GetPermissions(OutPermissions)
```

<a id="sym-554471"></a>

## FOnlineSharingFacebookCommon::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 313 · function

```
bool FOnlineSharingFacebookCommon::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

AST · строки 313–320

```
316 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::ReadPermissionMask) == EOnlineSharingCategory::None)
317 Объявляет — bool bTriggeredRequest = false;
318 Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false)
319 Возвращает bTriggeredRequest
```

<a id="sym-554472"></a>

## FOnlineSharingFacebookCommon::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 322 · function

```
bool FOnlineSharingFacebookCommon::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

AST · строки 322–329

```
325 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::PublishPermissionMask) == EOnlineSharingCategory::None)
326 Объявляет — bool bTriggeredRequest = false;
327 Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false)
328 Возвращает bTriggeredRequest
```

<a id="sym-554473"></a>

## FOnlineSharingFacebookCommon::ShareStatusUpdate

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 331 · function

```
bool FOnlineSharingFacebookCommon::ShareStatusUpdate(int32 LocalUserNum,const FOnlineStatusUpdate & StatusUpdate)
```

AST · строки 331–337

```
334 Объявляет — bool bTriggeredRequest = false;
335 Вызывает TriggerOnSharePostCompleteDelegates(LocalUserNum, false)
336 Возвращает bTriggeredRequest
```

<a id="sym-554474"></a>

## FOnlineSharingFacebookCommon::ReadNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 339 · function

```
bool FOnlineSharingFacebookCommon::ReadNewsFeed(int32 LocalUserNum,int32 NumPostsToRead)
```

AST · строки 339–345

```
342 Объявляет — bool bTriggeredRequest = false;
343 Вызывает TriggerOnReadNewsFeedCompleteDelegates(LocalUserNum, false)
344 Возвращает bTriggeredRequest
```

<a id="sym-554475"></a>

## FOnlineSharingFacebookCommon::GetCachedNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 347 · function

```
EOnlineCachedResult::Type FOnlineSharingFacebookCommon::GetCachedNewsFeed(int32 LocalUserNum,int32 NewsFeedIdx,FOnlineStatusUpdate & OutNewsFeed)
```

AST · строки 347–352

```
349 Вызывает check(NewsFeedIdx >= 0)
350 Вызывает UE_LOG_ONLINE_SHARING(Error, TEXT("FOnlineSharingFacebookCommon::GetCachedNewsFeed not yet implemented"))
351 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-554476"></a>

## FOnlineSharingFacebookCommon::GetCachedNewsFeeds

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.cpp, строка 354 · function

```
EOnlineCachedResult::Type FOnlineSharingFacebookCommon::GetCachedNewsFeeds(int32 LocalUserNum,TArray<FOnlineStatusUpdate> & OutNewsFeeds)
```

AST · строки 354–358

```
356 Вызывает UE_LOG_ONLINE_SHARING(Error, TEXT("FOnlineSharingFacebookCommon::GetCachedNewsFeeds not yet implemented"))
357 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-554477"></a>

## FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::FFacebookPermissionJson

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 57 · function

```
FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::FFacebookPermissionJson()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-554478"></a>

## FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 61 · prototype

```
BEGIN_JSON_SERIALIZER FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::JSON_SERIALIZE(PERM_JSON_PERMISSION_NAME,Name)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554479"></a>

## FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 62 · prototype

```
FFacebookPermissions::FFacebookPermissionsJson::FFacebookPermissionJson::JSON_SERIALIZE(PERM_JSON_PERMISSION_STATUS,Status)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554480"></a>

## FFacebookPermissions::FFacebookPermissionsJson::JSON_SERIALIZE_ARRAY_SERIALIZABLE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 71 · prototype

```
BEGIN_JSON_SERIALIZER FFacebookPermissions::FFacebookPermissionsJson::JSON_SERIALIZE_ARRAY_SERIALIZABLE(PERM_JSON_PERMISSIONS,Permissions,FFacebookPermissionJson)
```

[Одноимённые определения макроса](macros.md#macro-714)

<a id="sym-554481"></a>

## FFacebookPermissions::GetCategoryFromFacebookPermission

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 75 · prototype

```
EOnlineSharingCategory FFacebookPermissions::GetCategoryFromFacebookPermission(const FString & FacebookPermission) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554458)

<a id="sym-554482"></a>

## FFacebookPermissions::FFacebookPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 84 · function

```
FFacebookPermissions::FFacebookPermissions()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-554483"></a>

## FFacebookPermissions::~FFacebookPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 85 · function

```
FFacebookPermissions::~FFacebookPermissions()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-554484"></a>

## FFacebookPermissions::GetPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 92 · prototype

```
void FFacebookPermissions::GetPermissions(TArray<FSharingPermission> & OutPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554455)

Комментарий исходника

```
Get the current list of permissions, granted and denied

@param OutPermission store the current permissions
```

<a id="sym-554485"></a>

## FFacebookPermissions::Setup

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 97 · prototype

```
void FFacebookPermissions::Setup()
```

[Разбор связанной реализации](symbols-0555.md#sym-554456)

Комментарий исходника

```
Setup the permission categories with the relevant Facebook entries
```

<a id="sym-554486"></a>

## FFacebookPermissions::Reset

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 102 · prototype

```
void FFacebookPermissions::Reset()
```

[Разбор связанной реализации](symbols-0555.md#sym-554457)

Комментарий исходника

```
Clear out all permissions
```

<a id="sym-554487"></a>

## FFacebookPermissions::RefreshPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 109 · prototype

```
bool FFacebookPermissions::RefreshPermissions(const FString & NewJsonStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554459)

Комментарий исходника

```
Reset the current permissions, filling them in from a json string

@param NewJsonStr valid json response from Facebook permissions request
```

<a id="sym-554488"></a>

## FFacebookPermissions::RefreshPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 117 · prototype

```
void FFacebookPermissions::RefreshPermissions(const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554460)

Комментарий исходника

```
Reset the current permissions, filling them from string arrays

@param GrantedPermissions array of accepted Facebook permissions
@param DeclinedPermissions array of declined Facebook permissions
```

<a id="sym-554489"></a>

## FFacebookPermissions::HasPermission

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 127 · prototype

```
bool FFacebookPermissions::HasPermission(EOnlineSharingCategory RequestedPermission,TArray<FSharingPermission> & OutMissingPermissions) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554461)

Комментарий исходника

```
Has this user granted the proper permissions for a given category

@param RequestedPermission type of permission to check for
@param OutMissingPermissions if the function returns false, this is the list of permissions still needed to proceed

@return true if the user has granted all permissions related to the category, false if there are missing permissions
```

<a id="sym-554490"></a>

## FOnlineSharingFacebookCommon::RequestCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 140 · prototype

```
void FOnlineSharingFacebookCommon::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554468)

Комментарий исходника

```
~ Begin IOnlineSharing Interface
```

<a id="sym-554491"></a>

## FOnlineSharingFacebookCommon::GetCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 141 · prototype

```
void FOnlineSharingFacebookCommon::GetCurrentPermissions(int32 LocalUserNum,TArray<FSharingPermission> & OutPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554470)

<a id="sym-554492"></a>

## FOnlineSharingFacebookCommon::ReadNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 142 · prototype

```
bool FOnlineSharingFacebookCommon::ReadNewsFeed(int32 LocalUserNum,int32 NumPostsToRead)
```

[Разбор связанной реализации](symbols-0555.md#sym-554474)

<a id="sym-554493"></a>

## FOnlineSharingFacebookCommon::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 143 · prototype

```
bool FOnlineSharingFacebookCommon::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554471)

<a id="sym-554494"></a>

## FOnlineSharingFacebookCommon::ShareStatusUpdate

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 144 · prototype

```
bool FOnlineSharingFacebookCommon::ShareStatusUpdate(int32 LocalUserNum,const FOnlineStatusUpdate & StatusUpdate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554473)

<a id="sym-554495"></a>

## FOnlineSharingFacebookCommon::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 145 · prototype

```
bool FOnlineSharingFacebookCommon::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

[Разбор связанной реализации](symbols-0555.md#sym-554472)

<a id="sym-554496"></a>

## FOnlineSharingFacebookCommon::GetCachedNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 146 · prototype

```
EOnlineCachedResult::Type FOnlineSharingFacebookCommon::GetCachedNewsFeed(int32 LocalUserNum,int32 NewsFeedIdx,FOnlineStatusUpdate & OutNewsFeed)
```

[Разбор связанной реализации](symbols-0555.md#sym-554475)

<a id="sym-554497"></a>

## FOnlineSharingFacebookCommon::GetCachedNewsFeeds

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 147 · prototype

```
EOnlineCachedResult::Type FOnlineSharingFacebookCommon::GetCachedNewsFeeds(int32 LocalUserNum,TArray<FOnlineStatusUpdate> & OutNewsFeeds)
```

[Разбор связанной реализации](symbols-0555.md#sym-554476)

<a id="sym-554498"></a>

## FOnlineSharingFacebookCommon::FOnlineSharingFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 155 · prototype

```
FOnlineSharingFacebookCommon::FOnlineSharingFacebookCommon(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554464)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554499"></a>

## FOnlineSharingFacebookCommon::~FOnlineSharingFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 160 · prototype

```
FOnlineSharingFacebookCommon::~FOnlineSharingFacebookCommon()
```

[Разбор связанной реализации](symbols-0555.md#sym-554465)

Комментарий исходника

```
Default destructor
```

<a id="sym-554500"></a>

## FOnlineSharingFacebookCommon::SetCurrentPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 168 · prototype

```
void FOnlineSharingFacebookCommon::SetCurrentPermissions(const TArray<FString> & GrantedPermissions,const TArray<FString> & DeclinedPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554466)

Комментарий исходника

```
Reset the current permissions, filling them from string arrays

@param GrantedPermissions array of accepted Facebook permissions
@param DeclinedPermissions array of declined Facebook permissions
```

<a id="sym-554501"></a>

## FOnlineSharingFacebookCommon::Permissions_HttpComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 190 · prototype

```
void FOnlineSharingFacebookCommon::Permissions_HttpComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 LocalUserNum,FOnRequestCurrentPermissionsComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554469)

Комментарий исходника

```
Delegate fired when the current permissions request completes

@param HttpRequest the permission request
@param HttpResposne the permission response
@param bSucceeded did the request succeed
@param LocalUserNum local user that made the request
@param CompletionDelegate follow up delegate to fire now that this request is complete
```

<a id="sym-554502"></a>

## FOnlineSharingFacebookCommon::OnLoginStatusChanged

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSharingFacebookCommon.h, строка 201 · prototype

```
void FOnlineSharingFacebookCommon::OnLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554467)

Комментарий исходника

```
Delegate fired when login status changes
need to reset permissions on logout

@param LocalUserNum local user of interest
@param OldStatus previous login status
@param NewStatus current login status
@param UserId user id of interest
```

<a id="sym-554503"></a>

## FOnlineSubsystemFacebookCommon::FOnlineSubsystemFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 17 · function

```
FOnlineSubsystemFacebookCommon::FOnlineSubsystemFacebookCommon(FName InInstanceName)
```

AST · строки 17–25

```
18 Инициализирует — : FOnlineSubsystemImpl(FACEBOOK_SUBSYSTEM, InInstanceName) , FacebookIdentity(nullptr) , FacebookFriends(nullptr) , FacebookSharing(nullptr) , FacebookUser(nullptr) , FacebookExternalUI(nullptr)
24 Пустое тело функции.
```

<a id="sym-554504"></a>

## FOnlineSubsystemFacebookCommon::~FOnlineSubsystemFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 27 · function

```
FOnlineSubsystemFacebookCommon::~FOnlineSubsystemFacebookCommon()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-554505"></a>

## FOnlineSubsystemFacebookCommon::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 31 · function

```
bool FOnlineSubsystemFacebookCommon::Init()
```

AST · строки 31–45

```
33 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook"), TEXT("ClientId"), ClientId, GEngineIni))
35   Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing ClientId= in [OnlineSubsystemFacebook] of DefaultEngine.ini"))
38 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook"), TEXT("APIVer"), APIVer, GEngineIni))
40   Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing APIVer= in [OnlineSubsystemFacebook] of DefaultEngine.ini"))
41   Записывает в APIVer значение FACEBOOK_API_VER
44 Возвращает true
```

<a id="sym-554506"></a>

## FOnlineSubsystemFacebookCommon::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 47 · function

```
bool FOnlineSubsystemFacebookCommon::Shutdown()
```

AST · строки 47–69

```
49 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemFacebookCommon::Shutdown()"))
51 Вызывает FOnlineSubsystemImpl::Shutdown()
53 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
60 Вызывает DESTRUCT_INTERFACE(FacebookSharing)
61 Вызывает DESTRUCT_INTERFACE(FacebookExternalUI)
62 Вызывает DESTRUCT_INTERFACE(FacebookFriends)
63 Вызывает DESTRUCT_INTERFACE(FacebookUser)
64 Вызывает DESTRUCT_INTERFACE(FacebookIdentity)
66 Операция — #undef DESTRUCT_INTERFACE
68 Возвращает true
```

<a id="sym-554507"></a>

## FOnlineSubsystemFacebookCommon::Tick

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 71 · function

```
bool FOnlineSubsystemFacebookCommon::Tick(float DeltaTime)
```

AST · строки 71–81

```
73 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemFacebookCommon_Tick)
75 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
77   Возвращает false
80 Возвращает true
```

<a id="sym-554508"></a>

## FOnlineSubsystemFacebookCommon::GetAppId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 83 · function

```
FString FOnlineSubsystemFacebookCommon::GetAppId() const
```

AST · строки 83–86

```
85 Возвращает ClientId
```

<a id="sym-554509"></a>

## FOnlineSubsystemFacebookCommon::Exec

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 88 · function

```
bool FOnlineSubsystemFacebookCommon::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 88–100

```
90 Объявляет — bool bWasHandled = false;
91 Если (FParse::Command(&Cmd, TEXT("FACEBOOK")))
93   Записывает в bWasHandled значение HandleFacebookExecCommands(InWorld, Cmd, Ar)
95 Иначе
95   Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
97     Записывает в bWasHandled значение true
99 Возвращает bWasHandled
```

<a id="sym-554510"></a>

## FOnlineSubsystemFacebookCommon::GetSessionInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 102 · function

```
IOnlineSessionPtr FOnlineSubsystemFacebookCommon::GetSessionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 102–105

```
104 Возвращает nullptr
```

<a id="sym-554511"></a>

## FOnlineSubsystemFacebookCommon::GetFriendsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 107 · function

```
IOnlineFriendsPtr FOnlineSubsystemFacebookCommon::GetFriendsInterface() const
```

AST · строки 107–110

```
109 Возвращает FacebookFriends
```

<a id="sym-554512"></a>

## FOnlineSubsystemFacebookCommon::GetPartyInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 112 · function

```
IOnlinePartyPtr FOnlineSubsystemFacebookCommon::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 112–115

```
114 Возвращает nullptr
```

<a id="sym-554513"></a>

## FOnlineSubsystemFacebookCommon::GetGroupsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 117 · function

```
IOnlineGroupsPtr FOnlineSubsystemFacebookCommon::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–120

```
119 Возвращает nullptr
```

<a id="sym-554514"></a>

## FOnlineSubsystemFacebookCommon::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 122 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemFacebookCommon::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–125

```
124 Возвращает nullptr
```

<a id="sym-554515"></a>

## FOnlineSubsystemFacebookCommon::GetUserCloudInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 127 · function

```
IOnlineUserCloudPtr FOnlineSubsystemFacebookCommon::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–130

```
129 Возвращает nullptr
```

<a id="sym-554516"></a>

## FOnlineSubsystemFacebookCommon::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 132 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemFacebookCommon::GetLeaderboardsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–135

```
134 Возвращает nullptr
```

<a id="sym-554517"></a>

## FOnlineSubsystemFacebookCommon::GetVoiceInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 137 · function

```
IOnlineVoicePtr FOnlineSubsystemFacebookCommon::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 137–140

```
139 Возвращает nullptr
```

<a id="sym-554518"></a>

## FOnlineSubsystemFacebookCommon::GetExternalUIInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 142 · function

```
IOnlineExternalUIPtr FOnlineSubsystemFacebookCommon::GetExternalUIInterface() const
```

AST · строки 142–145

```
144 Возвращает FacebookExternalUI
```

<a id="sym-554519"></a>

## FOnlineSubsystemFacebookCommon::GetTimeInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 147 · function

```
IOnlineTimePtr FOnlineSubsystemFacebookCommon::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–150

```
149 Возвращает nullptr
```

<a id="sym-554520"></a>

## FOnlineSubsystemFacebookCommon::GetIdentityInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 152 · function

```
IOnlineIdentityPtr FOnlineSubsystemFacebookCommon::GetIdentityInterface() const
```

AST · строки 152–155

```
154 Возвращает FacebookIdentity
```

<a id="sym-554521"></a>

## FOnlineSubsystemFacebookCommon::GetTitleFileInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 157 · function

```
IOnlineTitleFilePtr FOnlineSubsystemFacebookCommon::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 157–160

```
159 Возвращает nullptr
```

<a id="sym-554522"></a>

## FOnlineSubsystemFacebookCommon::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 162 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemFacebookCommon::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–165

```
164 Возвращает nullptr
```

<a id="sym-554523"></a>

## FOnlineSubsystemFacebookCommon::GetEventsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 167 · function

```
IOnlineEventsPtr FOnlineSubsystemFacebookCommon::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–170

```
169 Возвращает nullptr
```

<a id="sym-554524"></a>

## FOnlineSubsystemFacebookCommon::GetAchievementsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 172 · function

```
IOnlineAchievementsPtr FOnlineSubsystemFacebookCommon::GetAchievementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 172–175

```
174 Возвращает nullptr
```

<a id="sym-554525"></a>

## FOnlineSubsystemFacebookCommon::GetSharingInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 177 · function

```
IOnlineSharingPtr FOnlineSubsystemFacebookCommon::GetSharingInterface() const
```

AST · строки 177–180

```
179 Возвращает FacebookSharing
```

<a id="sym-554526"></a>

## FOnlineSubsystemFacebookCommon::GetUserInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 182 · function

```
IOnlineUserPtr FOnlineSubsystemFacebookCommon::GetUserInterface() const
```

AST · строки 182–185

```
184 Возвращает FacebookUser
```

<a id="sym-554527"></a>

## FOnlineSubsystemFacebookCommon::GetMessageInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 187 · function

```
IOnlineMessagePtr FOnlineSubsystemFacebookCommon::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–190

```
189 Возвращает nullptr
```

<a id="sym-554528"></a>

## FOnlineSubsystemFacebookCommon::GetPresenceInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 192 · function

```
IOnlinePresencePtr FOnlineSubsystemFacebookCommon::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 192–195

```
194 Возвращает nullptr
```

<a id="sym-554529"></a>

## FOnlineSubsystemFacebookCommon::GetChatInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 197 · function

```
IOnlineChatPtr FOnlineSubsystemFacebookCommon::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 197–200

```
199 Возвращает nullptr
```

<a id="sym-554530"></a>

## FOnlineSubsystemFacebookCommon::GetStatsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 202 · function

```
IOnlineStatsPtr FOnlineSubsystemFacebookCommon::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 202–205

```
204 Возвращает nullptr
```

<a id="sym-554531"></a>

## FOnlineSubsystemFacebookCommon::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 207 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemFacebookCommon::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 207–210

```
209 Возвращает nullptr
```

<a id="sym-554532"></a>

## FOnlineSubsystemFacebookCommon::GetTournamentInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 212 · function

```
IOnlineTournamentPtr FOnlineSubsystemFacebookCommon::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 212–215

```
214 Возвращает nullptr
```

<a id="sym-554533"></a>

## FOnlineSubsystemFacebookCommon::GetOnlineServiceName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 217 · function

```
FText FOnlineSubsystemFacebookCommon::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemFacebook", "OnlineServiceName", "Facebook". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает NSLOCTEXT("OnlineSubsystemFacebook", "OnlineServiceName", "Facebook")
```

<a id="sym-554534"></a>

## ParseFacebookCommandArgsLocalNum

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 222 · function

```
bool ParseFacebookCommandArgsLocalNum(const TCHAR * Cmd,int32 & LocalNum)
```

AST · строки 222–227

```
224 Объявляет — FString LocalNumStr = FParse::Token(Cmd, false);
225 Записывает в LocalNum значение FCString::Atoi(*LocalNumStr)
226 Возвращает (!LocalNumStr.IsEmpty() && LocalNum >= 0 && LocalNum <= MAX_LOCAL_PLAYERS)
```

<a id="sym-554535"></a>

## ParseFacebookCommandArgsScopesAndLocalNum

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 229 · function

```
bool ParseFacebookCommandArgsScopesAndLocalNum(const TCHAR * Cmd,EOnlineSharingCategory Mask,EOnlineSharingCategory & Scope,int32 & LocalNum)
```

AST · строки 229–239

```
231 Объявляет — FString ScopeStr = FParse::Token(Cmd, false);
232 Записывает в Scope значение EOnlineSharingCategory(FParse::HexNumber(*ScopeStr))
233 Если ((Scope & Mask) == EOnlineSharingCategory::None)
235   Возвращает false
238 Возвращает ParseFacebookCommandArgsLocalNum(Cmd, LocalNum)
```

<a id="sym-554536"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookExecCommands

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 241 · function

```
bool FOnlineSubsystemFacebookCommon::HandleFacebookExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 241–320

```
243 Объявляет — bool bWasHandled = false;
245 Если (FParse::Command(&Cmd, TEXT("LOGIN")))
247   Записывает в bWasHandled значение true
249   Объявляет — int32 LocalNum = 0;
250   Если (!ParseFacebookCommandArgsLocalNum(Cmd, LocalNum))
252     Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: LOGIN <localnum>"))
254   Иначе
256     Вызывает HandleFacebookLoginCommand(LocalNum)
259 Иначе
259   Если (FParse::Command(&Cmd, TEXT("LOGOUT")))
261     Записывает в bWasHandled значение true
263     Объявляет — int32 LocalNum = 0;
264     Если (!ParseFacebookCommandArgsLocalNum(Cmd, LocalNum))
266       Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: LOGOUT <localnum>"))
268     Иначе
270       Вызывает HandleFacebookLogoutCommand(LocalNum)
273   Иначе
273     Если (FParse::Command(&Cmd, TEXT("FRIENDS")))
275       Записывает в bWasHandled значение true
277       Объявляет — int32 LocalNum = 0;
278       Если (!ParseFacebookCommandArgsLocalNum(Cmd, LocalNum))
280         Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: LOGOUT <localnum>"))
282       Иначе
284         Вызывает HandleFacebookFriendsCommand(LocalNum)
287     Иначе
287       Если (FParse::Command(&Cmd, TEXT("REQUESTREADSCOPES")))
289         Записывает в bWasHandled значение true
291         Объявляет — EOnlineSharingCategory Scope = EOnlineSharingCategory::None;
292         Объявляет — int32 LocalNum = 0;
294         Если (!ParseFacebookCommandArgsScopesAndLocalNum(Cmd, EOnlineSharingCategory::ReadPermissionMask, Scope, LocalNum))
296           Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: REQUESTREADSCOPES <read categories> <localnum>"))
298         Иначе
300           Вызывает HandleFacebookRequestReadScopesCommand(Scope, LocalNum)
303       Иначе
303         Если (FParse::Command(&Cmd, TEXT("REQUESTPUBLISHSCOPES")))
305           Записывает в bWasHandled значение true
307           Объявляет — EOnlineSharingCategory Scope = EOnlineSharingCategory::None;
308           Объявляет — int32 LocalNum = 0;
310           Если (!ParseFacebookCommandArgsScopesAndLocalNum(Cmd, EOnlineSharingCategory::PublishPermissionMask, Scope, LocalNum))
312             Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: REQUESTPUBLISHSCOPES <publish categories> <localnum>"))
314           Иначе
316             Вызывает HandleFacebookRequestPublishScopesCommand(Scope, LocalNum)
319 Возвращает bWasHandled
```

<a id="sym-554537"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 322 · function

```
void FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand(int32 LocalNum)
```

AST · строки 322–351

```
324 Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
325 Если (IdentityInt.IsValid())
327   Если (IdentityInt->GetLoginStatus(LocalNum) == ELoginStatus::LoggedIn)
329     Вызывает UE_LOG_ONLINE(Warning, TEXT("User %d already logged into Facebook. Nickname %s"), LocalNum, *IdentityInt->GetPlayerNickname(LocalNum))
331   Иначе
333     Объявляет — FOnlineAccountCredentials AccountCredentials("", "", IdentityInt->GetAuthType());
335     Объявляет — TSharedPtr<FDelegateHandle> LoginCompleteHandle = MakeShared<FDelegateHandle>();
336     Записывает в *LoginCompleteHandle значение IdentityInt->AddOnLoginCompleteDelegate_Handle(LocalNum, FOnLoginCompleteDelegate::CreateLambda([IdentityInt = FacebookIdentity.Get(), LoginCompleteHandle](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& /*UserId*/, const FString& Error) { if (bWasSuccessful) { UE_LOG_ONLINE(Log, TEXT("Facebook login succeeded for player %d. User nickname %s"), LocalUserNum, *IdentityInt->GetPlayerNickname(LocalUserNum)); } else { UE_LOG_ONLINE(Log, TEXT("Facebook login failed for player %d: Error: %s"), LocalUserNum, *Error); } IdentityInt->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *LoginCompleteHandle); }))
348     Вызывает IdentityInt->Login(LocalNum, AccountCredentials)
```

<a id="sym-554538"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand::__anonfa78e0d90102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 337 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand::__anonfa78e0d90102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& , const FString& Error)
```

Лямбда AST · строки 337–347

```
336 Захват лямбды — [IdentityInt = FacebookIdentity.Get(), LoginCompleteHandle]
338 Если (bWasSuccessful)
340   Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook login succeeded for player %d. User nickname %s"), LocalUserNum, *IdentityInt->GetPlayerNickname(LocalUserNum))
342 Иначе
344   Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook login failed for player %d: Error: %s"), LocalUserNum, *Error)
346 Вызывает IdentityInt->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *LoginCompleteHandle)
```

<a id="sym-554539"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 353 · function

```
void FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand(int32 LocalNum)
```

AST · строки 353–371

```
355 Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
356 Если (IdentityInt.IsValid())
358   Если (IdentityInt->GetLoginStatus(LocalNum) == ELoginStatus::NotLoggedIn)
360     Вызывает UE_LOG_ONLINE(Warning, TEXT("User %d not logged into Facebook"), LocalNum)
361     Завершает вызов без значения
363   Объявляет — TSharedPtr<FDelegateHandle> LogoutCompleteHandle = MakeShared<FDelegateHandle>();
364   Записывает в *LogoutCompleteHandle значение IdentityInt->AddOnLogoutCompleteDelegate_Handle(LocalNum, FOnLogoutCompleteDelegate::CreateLambda([IdentityInt = IdentityInt.Get(), LogoutCompleteHandle](int32 LocalUserNum, bool bWasSuccessful) { UE_LOG_ONLINE(Log, TEXT("Facebook logout %s for player %d"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), LocalUserNum); IdentityInt->ClearOnLogoutCompleteDelegate_Handle(LocalUserNum, *LogoutCompleteHandle); }))
369   Вызывает IdentityInt->Logout(LocalNum)
```

<a id="sym-554540"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand::__anonfa78e0d90202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 365 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand::__anonfa78e0d90202(int32 LocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [IdentityInt = IdentityInt.Get(), LogoutCompleteHandle]
366 Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook logout %s for player %d"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), LocalUserNum)
367 Вызывает IdentityInt->ClearOnLogoutCompleteDelegate_Handle(LocalUserNum, *LogoutCompleteHandle)
```

<a id="sym-554541"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 373 · function

```
void FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand(int32 LocalNum)
```

AST · строки 373–392

```
375 Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
376 Если (FriendsInt.IsValid())
378   Вызывает FriendsInt->ReadFriendsList(LocalNum, ToString(EFriendsLists::Default), FOnReadFriendsListComplete::CreateLambda([FriendsInt = FriendsInt.Get()](int32 LocalUserNum, bool bWasSuccessful, const FString& ListName, const FString& ErrorStr) { if (bWasSuccessful) { UE_LOG_ONLINE(Log, TEXT("Retrieve Facebook friends list %s for player %d succeeded"), *ListName, LocalUserNum); TArray<TSharedRef<FOnlineFriend>> Friends; FriendsInt->GetFriendsList(LocalUserNum, ListName, Friends); UE_LOG_ONLINE(Log, TEXT("List of %d friends: %s"), Friends.Num(), *FString::JoinBy(Friends, TEXT(", "), [](const TSharedRef<FOnlineFriend>& Friend) { return Friend->GetRealName(); })); } else { UE_LOG_ONLINE(Warning, TEXT("Retrieve Facebook friends list %s for player %d failed: Error: %s"), *ListName, LocalUserNum, *ErrorStr); } }))
```

<a id="sym-554542"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand::__anonfa78e0d90302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 378 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand::__anonfa78e0d90302(int32 LocalUserNum, bool bWasSuccessful, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 378–390

```
378 Захват лямбды — [FriendsInt = FriendsInt.Get()]
379 Если (bWasSuccessful)
381   Вызывает UE_LOG_ONLINE(Log, TEXT("Retrieve Facebook friends list %s for player %d succeeded"), *ListName, LocalUserNum)
382   Объявляет — TArray<TSharedRef<FOnlineFriend>> Friends;
383   Вызывает FriendsInt->GetFriendsList(LocalUserNum, ListName, Friends)
384   Вызывает UE_LOG_ONLINE(Log, TEXT("List of %d friends: %s"), Friends.Num(), *FString::JoinBy(Friends, TEXT(", "), [](const TSharedRef<FOnlineFriend>& Friend) { return Friend->GetRealName(); }))
386 Иначе
388   Вызывает UE_LOG_ONLINE(Warning, TEXT("Retrieve Facebook friends list %s for player %d failed: Error: %s"), *ListName, LocalUserNum, *ErrorStr)
```

<a id="sym-554543"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand::__anonfa78e0d90302::__anonfa78e0d90402

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 384 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand::__anonfa78e0d90302::__anonfa78e0d90402(const TSharedRef<FOnlineFriend>& Friend)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — []
384 Возвращает Friend->GetRealName()
```

<a id="sym-554544"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 394 · function

```
void FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand(EOnlineSharingCategory Scopes,int32 LocalNum)
```

AST · строки 394–407

```
396 Объявляет — IOnlineSharingPtr SharingInt = GetSharingInterface();
397 Если (SharingInt.IsValid())
399   Объявляет — TSharedPtr<FDelegateHandle> Handle = MakeShared<FDelegateHandle>();
400   Записывает в *Handle значение SharingInt->AddOnRequestNewPublishPermissionsCompleteDelegate_Handle(LocalNum, FOnRequestNewPublishPermissionsCompleteDelegate::CreateLambda([Handle, Scopes](int32 LocalUserNum, bool bWasSuccessful) mutable { UE_LOG_ONLINE(Log, TEXT("Publish permission request for player %d %s"), LocalUserNum, bWasSuccessful?TEXT("succeeded"):TEXT("failed")); Handle.Reset(); }))
405   Вызывает SharingInt->RequestNewPublishPermissions(LocalNum, Scopes, EOnlineStatusUpdatePrivacy::Everyone)
```

<a id="sym-554545"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand::__anonfa78e0d90502

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 401 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand::__anonfa78e0d90502(int32 LocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 401–404

```
400 Захват лямбды — [Handle, Scopes]
402 Вызывает UE_LOG_ONLINE(Log, TEXT("Publish permission request for player %d %s"), LocalUserNum, bWasSuccessful?TEXT("succeeded"):TEXT("failed"))
403 Вызывает Handle.Reset()
```

<a id="sym-554546"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 409 · function

```
void FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand(EOnlineSharingCategory Scopes,int32 LocalNum)
```

AST · строки 409–422

```
411 Объявляет — IOnlineSharingPtr SharingInt = GetSharingInterface();
412 Если (SharingInt.IsValid())
414   Объявляет — TSharedPtr<FDelegateHandle> Handle = MakeShared<FDelegateHandle>();
415   Записывает в *Handle значение SharingInt->AddOnRequestNewReadPermissionsCompleteDelegate_Handle(LocalNum, FOnRequestNewReadPermissionsCompleteDelegate::CreateLambda([Handle, Scopes](int32 LocalUserNum, bool bWasSuccessful) mutable { UE_LOG_ONLINE(Log, TEXT("Read permission request for player %d %s"), LocalUserNum, bWasSuccessful?TEXT("succeeded"):TEXT("failed")); Handle.Reset(); }))
420   Вызывает SharingInt->RequestNewReadPermissions(LocalNum, Scopes)
```

<a id="sym-554547"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand::__anonfa78e0d90602

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.cpp, строка 416 · function

```
FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand::__anonfa78e0d90602(int32 LocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 416–419

```
415 Захват лямбды — [Handle, Scopes]
417 Вызывает UE_LOG_ONLINE(Log, TEXT("Read permission request for player %d %s"), LocalUserNum, bWasSuccessful?TEXT("succeeded"):TEXT("failed"))
418 Вызывает Handle.Reset()
```

<a id="sym-554548"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookExecCommands

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 28 · prototype

```
bool FOnlineSubsystemFacebookCommon::HandleFacebookExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0555.md#sym-554536)

Комментарий исходника

```
Exec function handling for Exec() call
```

<a id="sym-554549"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 31 · prototype

```
void FOnlineSubsystemFacebookCommon::HandleFacebookLoginCommand(int32 LocalNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554537)

Комментарий исходника

```
Handle facebook login console command
```

<a id="sym-554550"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 33 · prototype

```
void FOnlineSubsystemFacebookCommon::HandleFacebookLogoutCommand(int32 LocalNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554539)

Комментарий исходника

```
Handle facebook logout console command
```

<a id="sym-554551"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 35 · prototype

```
void FOnlineSubsystemFacebookCommon::HandleFacebookFriendsCommand(int32 LocalNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554541)

Комментарий исходника

```
Handle facebook friends console command
```

<a id="sym-554552"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 37 · prototype

```
void FOnlineSubsystemFacebookCommon::HandleFacebookRequestReadScopesCommand(EOnlineSharingCategory Scopes,int32 LocalNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554546)

Комментарий исходника

```
Handle facebook request additional scopes console command
```

<a id="sym-554553"></a>

## FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 38 · prototype

```
void FOnlineSubsystemFacebookCommon::HandleFacebookRequestPublishScopesCommand(EOnlineSharingCategory Scopes,int32 LocalNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554544)

<a id="sym-554554"></a>

## FOnlineSubsystemFacebookCommon::GetSessionInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 43 · prototype

```
IOnlineSessionPtr FOnlineSubsystemFacebookCommon::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554510)

Комментарий исходника

```
IOnlineSubsystem Interface
```

<a id="sym-554555"></a>

## FOnlineSubsystemFacebookCommon::GetFriendsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 44 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemFacebookCommon::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554511)

<a id="sym-554556"></a>

## FOnlineSubsystemFacebookCommon::GetPartyInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 45 · prototype

```
IOnlinePartyPtr FOnlineSubsystemFacebookCommon::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554512)

<a id="sym-554557"></a>

## FOnlineSubsystemFacebookCommon::GetGroupsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 46 · prototype

```
IOnlineGroupsPtr FOnlineSubsystemFacebookCommon::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554513)

<a id="sym-554558"></a>

## FOnlineSubsystemFacebookCommon::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 47 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemFacebookCommon::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554514)

<a id="sym-554559"></a>

## FOnlineSubsystemFacebookCommon::GetUserCloudInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 48 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemFacebookCommon::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554515)

<a id="sym-554560"></a>

## FOnlineSubsystemFacebookCommon::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 49 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemFacebookCommon::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554516)

<a id="sym-554561"></a>

## FOnlineSubsystemFacebookCommon::GetVoiceInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 50 · prototype

```
IOnlineVoicePtr FOnlineSubsystemFacebookCommon::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554517)

<a id="sym-554562"></a>

## FOnlineSubsystemFacebookCommon::GetExternalUIInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 51 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemFacebookCommon::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554518)

<a id="sym-554563"></a>

## FOnlineSubsystemFacebookCommon::GetTimeInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 52 · prototype

```
IOnlineTimePtr FOnlineSubsystemFacebookCommon::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554519)

<a id="sym-554564"></a>

## FOnlineSubsystemFacebookCommon::GetIdentityInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 53 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemFacebookCommon::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554520)

<a id="sym-554565"></a>

## FOnlineSubsystemFacebookCommon::GetTitleFileInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 54 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemFacebookCommon::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554521)

<a id="sym-554566"></a>

## FOnlineSubsystemFacebookCommon::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 55 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemFacebookCommon::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554522)

<a id="sym-554567"></a>

## FOnlineSubsystemFacebookCommon::GetStoreV2Interface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 56 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemFacebookCommon::GetStoreV2Interface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-554568"></a>

## FOnlineSubsystemFacebookCommon::GetPurchaseInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 57 · function

```
IOnlinePurchasePtr FOnlineSubsystemFacebookCommon::GetPurchaseInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-554569"></a>

## FOnlineSubsystemFacebookCommon::GetEventsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 58 · prototype

```
IOnlineEventsPtr FOnlineSubsystemFacebookCommon::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554523)

<a id="sym-554570"></a>

## FOnlineSubsystemFacebookCommon::GetAchievementsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 59 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemFacebookCommon::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554524)

<a id="sym-554571"></a>

## FOnlineSubsystemFacebookCommon::GetSharingInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 60 · prototype

```
IOnlineSharingPtr FOnlineSubsystemFacebookCommon::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554525)

<a id="sym-554572"></a>

## FOnlineSubsystemFacebookCommon::GetUserInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 61 · prototype

```
IOnlineUserPtr FOnlineSubsystemFacebookCommon::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554526)

<a id="sym-554573"></a>

## FOnlineSubsystemFacebookCommon::GetMessageInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 62 · prototype

```
IOnlineMessagePtr FOnlineSubsystemFacebookCommon::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554527)

<a id="sym-554574"></a>

## FOnlineSubsystemFacebookCommon::GetPresenceInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 63 · prototype

```
IOnlinePresencePtr FOnlineSubsystemFacebookCommon::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554528)

<a id="sym-554575"></a>

## FOnlineSubsystemFacebookCommon::GetChatInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 64 · prototype

```
IOnlineChatPtr FOnlineSubsystemFacebookCommon::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554529)

<a id="sym-554576"></a>

## FOnlineSubsystemFacebookCommon::GetStatsInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 65 · prototype

```
IOnlineStatsPtr FOnlineSubsystemFacebookCommon::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554530)

<a id="sym-554577"></a>

## FOnlineSubsystemFacebookCommon::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 66 · prototype

```
IOnlineTurnBasedPtr FOnlineSubsystemFacebookCommon::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554531)

<a id="sym-554578"></a>

## FOnlineSubsystemFacebookCommon::GetTournamentInterface

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 67 · prototype

```
IOnlineTournamentPtr FOnlineSubsystemFacebookCommon::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554532)

<a id="sym-554579"></a>

## FOnlineSubsystemFacebookCommon::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 68 · prototype

```
bool FOnlineSubsystemFacebookCommon::Init()
```

[Разбор связанной реализации](symbols-0555.md#sym-554505)

<a id="sym-554580"></a>

## FOnlineSubsystemFacebookCommon::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 69 · prototype

```
bool FOnlineSubsystemFacebookCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0555.md#sym-554506)

<a id="sym-554581"></a>

## FOnlineSubsystemFacebookCommon::GetAppId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 70 · prototype

```
FString FOnlineSubsystemFacebookCommon::GetAppId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554508)

<a id="sym-554582"></a>

## FOnlineSubsystemFacebookCommon::Exec

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 71 · prototype

```
bool FOnlineSubsystemFacebookCommon::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0555.md#sym-554509)

<a id="sym-554583"></a>

## FOnlineSubsystemFacebookCommon::GetOnlineServiceName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 72 · prototype

```
FText FOnlineSubsystemFacebookCommon::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554533)

<a id="sym-554584"></a>

## FOnlineSubsystemFacebookCommon::Tick

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 76 · prototype

```
bool FOnlineSubsystemFacebookCommon::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0555.md#sym-554507)

<a id="sym-554585"></a>

## FOnlineSubsystemFacebookCommon::GetAPIVer

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 81 · function

```
const FString & FOnlineSubsystemFacebookCommon::GetAPIVer() const
```

Границы Ctags · строки 81–81

```
81 Возвращает APIVer
```

<a id="sym-554586"></a>

## FOnlineSubsystemFacebookCommon::~FOnlineSubsystemFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 86 · prototype

```
FOnlineSubsystemFacebookCommon::~FOnlineSubsystemFacebookCommon()
```

[Разбор связанной реализации](symbols-0555.md#sym-554504)

Комментарий исходника

```
Destructor
```

<a id="sym-554587"></a>

## FOnlineSubsystemFacebookCommon::FOnlineSubsystemFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookCommon.h, строка 92 · prototype

```
FOnlineSubsystemFacebookCommon::FOnlineSubsystemFacebookCommon(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554503)

<a id="sym-554588"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemFacebookModule,OnlineSubsystemFacebook)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-554589"></a>

## FOnlineFactoryFacebook::FOnlineFactoryFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 15 · function

```
FOnlineFactoryFacebook::FOnlineFactoryFacebook()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-554590"></a>

## FOnlineFactoryFacebook::~FOnlineFactoryFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 16 · function

```
FOnlineFactoryFacebook::~FOnlineFactoryFacebook()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-554591"></a>

## FOnlineFactoryFacebook::CreateSubsystem

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 18 · function

```
IOnlineSubsystemPtr FOnlineFactoryFacebook::CreateSubsystem(FName InstanceName)
```

AST · строки 18–40

```
20 Объявляет — FOnlineSubsystemFacebookPtr OnlineSub = MakeShared<FOnlineSubsystemFacebook, ESPMode::ThreadSafe>(InstanceName);
21 Если (OnlineSub->IsEnabled())
23   Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook API is being initialized."))
25   Если (!OnlineSub->Init())
27     Вызывает UE_LOG_ONLINE(Warning, TEXT("Facebook API failed to initialize!"))
28     Вызывает OnlineSub->Shutdown()
29     Вызывает OnlineSub.Reset()
32 Иначе
34   Вызывает UE_LOG_ONLINE(Warning, TEXT("Facebook API disabled!"))
35   Вызывает OnlineSub->Shutdown()
36   Вызывает OnlineSub.Reset()
39 Возвращает OnlineSub
```

<a id="sym-554592"></a>

## FOnlineSubsystemFacebookModule::StartupModule

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 43 · function

```
void FOnlineSubsystemFacebookModule::StartupModule()
```

AST · строки 43–52

```
45 Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook Module Startup!"))
47 Записывает в FacebookFactory значение new FOnlineFactoryFacebook()
50 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
51 Вызывает OSS.RegisterPlatformService(FACEBOOK_SUBSYSTEM, FacebookFactory)
```

<a id="sym-554593"></a>

## FOnlineSubsystemFacebookModule::ShutdownModule

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookModule.cpp, строка 54 · function

```
void FOnlineSubsystemFacebookModule::ShutdownModule()
```

AST · строки 54–63

```
56 Вызывает UE_LOG_ONLINE(Log, TEXT("Facebook Module Shutdown!"))
58 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
59 Вызывает OSS.UnregisterPlatformService(FACEBOOK_SUBSYSTEM)
61 Операция — delete FacebookFactory
62 Записывает в FacebookFactory значение NULL
```

<a id="sym-554594"></a>

## FUniqueNetIdFacebook::Create

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 28 · function

```
FUniqueNetIdFacebookRef FUniqueNetIdFacebook::Create(TArgs &&...Args)
```

AST · строки 28–31

```
30 Возвращает MakeShareable(new FUniqueNetIdFacebook(Forward<TArgs>(Args)...))
```

<a id="sym-554595"></a>

## FUniqueNetIdFacebook::GetType

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 34 · function

```
FName FUniqueNetIdFacebook::GetType() const
```

AST · строки 34–37

```
36 Возвращает FACEBOOK_SUBSYSTEM
```

<a id="sym-554596"></a>

## FUniqueNetIdFacebook::GetBytes

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 39 · function

```
const uint8 * FUniqueNetIdFacebook::GetBytes() const
```

AST · строки 39–42

```
41 Возвращает (uint8*)&UniqueNetId
```

<a id="sym-554597"></a>

## FUniqueNetIdFacebook::GetSize

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 45 · function

```
int32 FUniqueNetIdFacebook::GetSize() const
```

Возвращает результат sizeof с аргументами uint64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает sizeof(uint64)
```

<a id="sym-554598"></a>

## FUniqueNetIdFacebook::IsValid

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 50 · function

```
bool FUniqueNetIdFacebook::IsValid() const
```

Результат определяет оператор != для левого операнда UniqueNetId и правого операнда 0.

AST · строки 50–53

```
52 Возвращает UniqueNetId != 0
```

<a id="sym-554599"></a>

## FUniqueNetIdFacebook::ToString

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 56 · function

```
FString FUniqueNetIdFacebook::ToString() const
```

AST · строки 56–59

```
58 Возвращает FString::Printf(TEXT("%I64d"), UniqueNetId)
```

<a id="sym-554600"></a>

## FUniqueNetIdFacebook::ToDebugString

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 62 · function

```
FString FUniqueNetIdFacebook::ToDebugString() const
```

AST · строки 62–66

```
64 Объявляет — const FString UniqueNetIdStr = FString::Printf(TEXT("0%I64X"), UniqueNetId);
65 Возвращает OSS_UNIQUEID_REDACT(*this, UniqueNetIdStr)
```

<a id="sym-554601"></a>

## FUniqueNetIdFacebook::GetTypeHash

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 68 · function

```
uint32 FUniqueNetIdFacebook::GetTypeHash() const
```

AST · строки 68–71

```
70 Возвращает ::GetTypeHash(UniqueNetId)
```

<a id="sym-554602"></a>

## FUniqueNetIdFacebook::EmptyId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 75 · function

```
const FUniqueNetIdRef & FUniqueNetIdFacebook::EmptyId()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static const FUniqueNetIdRef EmptyId(Create());
78 Возвращает EmptyId
```

<a id="sym-554603"></a>

## FUniqueNetIdFacebook::FUniqueNetIdFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 83 · function

```
FUniqueNetIdFacebook::FUniqueNetIdFacebook()
```

AST · строки 83–86

```
83 Инициализирует — : UniqueNetId(0)
85 Пустое тело функции.
```

<a id="sym-554604"></a>

## FUniqueNetIdFacebook::FUniqueNetIdFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 93 · function

```
FUniqueNetIdFacebook::FUniqueNetIdFacebook(const FUniqueNetIdFacebook & Src)
```

AST · строки 93–96

```
93 Инициализирует — : UniqueNetId(Src.UniqueNetId)
95 Пустое тело функции.
```

<a id="sym-554605"></a>

## FUniqueNetIdFacebook::FUniqueNetIdFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 103 · function

```
FUniqueNetIdFacebook::FUniqueNetIdFacebook(uint64 InUniqueNetId)
```

AST · строки 103–106

```
103 Инициализирует — : UniqueNetId(InUniqueNetId)
105 Пустое тело функции.
```

<a id="sym-554606"></a>

## FUniqueNetIdFacebook::FUniqueNetIdFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 108 · function

```
FUniqueNetIdFacebook::FUniqueNetIdFacebook(const FString & Str)
```

AST · строки 108–111

```
108 Инициализирует — : UniqueNetId(FCString::Strtoui64(*Str, nullptr, 10))
110 Пустое тело функции.
```

<a id="sym-554607"></a>

## FErrorFacebook::FErrorFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 125 · function

```
FErrorFacebook::FErrorFacebook()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-554608"></a>

## FErrorFacebook::FErrorBody::FErrorBody

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 145 · function

```
FErrorFacebook::FErrorBody::FErrorBody()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-554609"></a>

## FErrorFacebook::ToDebugString

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 161 · function

```
FString FErrorFacebook::ToDebugString() const
```

AST · строки 161–161

```
161 Возвращает FString::Printf(TEXT("%s [Type:%s Code:%d SubCode:%d Trace:%s]"), *Error.Message, *Error.Type, Error.Code, Error.ErrorSubCode, *Error.FBTraceId)
```

<a id="sym-554610"></a>

## FUserOnlineFacebookPicture::FPictureData::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 183 · prototype

```
BEGIN_JSON_SERIALIZER FUserOnlineFacebookPicture::FPictureData::JSON_SERIALIZE(PICTURE_DATA_SILHOUETTE,bIsSilhouette)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554611"></a>

## FUserOnlineFacebookPicture::FPictureData::JSON_SERIALIZE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 184 · prototype

```
FUserOnlineFacebookPicture::FPictureData::JSON_SERIALIZE(PICTURE_DATA_URL,PictureURL)
```

[Одноимённые определения макроса](macros.md#macro-713)

<a id="sym-554612"></a>

## FUserOnlineFacebookPicture::JSON_SERIALIZE_OBJECT_SERIALIZABLE

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineSubsystemFacebookTypes.h, строка 193 · prototype

```
BEGIN_JSON_SERIALIZER FUserOnlineFacebookPicture::JSON_SERIALIZE_OBJECT_SERIALIZABLE(PICTURE_DATA,PictureData)
```

[Одноимённые определения макроса](macros.md#macro-716)

<a id="sym-554613"></a>

## FOnlineUserInfoFacebook::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 10 · function

```
FUniqueNetIdRef FOnlineUserInfoFacebook::GetUserId() const
```

AST · строки 10–13

```
12 Возвращает UserId
```

<a id="sym-554614"></a>

## FOnlineUserInfoFacebook::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 15 · function

```
FString FOnlineUserInfoFacebook::GetRealName() const
```

AST · строки 15–20

```
17 Объявляет — FString Result;
18 Вызывает GetAccountData(TEXT("name"), Result)
19 Возвращает Result
```

<a id="sym-554615"></a>

## FOnlineUserInfoFacebook::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 22 · function

```
FString FOnlineUserInfoFacebook::GetDisplayName(const FString & Platform) const
```

AST · строки 22–27

```
24 Объявляет — FString Result;
25 Вызывает GetAccountData(TEXT("username"), Result)
26 Возвращает Result
```

<a id="sym-554616"></a>

## FOnlineUserInfoFacebook::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 29 · function

```
bool FOnlineUserInfoFacebook::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-554617"></a>

## FOnlineUserFacebookCommon::FOnlineUserFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 36 · function

```
FOnlineUserFacebookCommon::FOnlineUserFacebookCommon(FOnlineSubsystemFacebookCommon * InSubsystem)
```

AST · строки 36–39

```
37 Инициализирует — : Subsystem(InSubsystem)
38 Пустое тело функции.
```

<a id="sym-554618"></a>

## FOnlineUserFacebookCommon::~FOnlineUserFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 41 · function

```
FOnlineUserFacebookCommon::~FOnlineUserFacebookCommon()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-554619"></a>

## FOnlineUserFacebookCommon::QueryUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 45 · function

```
bool FOnlineUserFacebookCommon::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

AST · строки 45–50

```
47 Объявляет — bool bTriggeredRequest = false;
48 Вызывает TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, false, UserIds, TEXT("Not implemented"))
49 Возвращает bTriggeredRequest
```

<a id="sym-554620"></a>

## FOnlineUserFacebookCommon::GetAllUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 52 · function

```
bool FOnlineUserFacebookCommon::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<FOnlineUser>> & OutUsers)
```

AST · строки 52–61

```
54 Вызывает UE_LOG_ONLINE_USER(Verbose, TEXT("FOnlineUserFacebookCommon::GetAllUserInfo()"))
55 Цикл — for (int32 Idx=0; Idx < CachedUsers.Num(); Idx++)
57   Вызывает OutUsers.Add(CachedUsers[Idx])
60 Возвращает true
```

<a id="sym-554621"></a>

## FOnlineUserFacebookCommon::GetUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 63 · function

```
TSharedPtr<FOnlineUser> FOnlineUserFacebookCommon::GetUserInfo(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 63–78

```
65 Объявляет — TSharedPtr<FOnlineUser> Result;
67 Вызывает UE_LOG_ONLINE_USER(Verbose, TEXT("FOnlineUserFacebookCommon::GetUserInfo()"))
69 Цикл — for (int32 Idx=0; Idx < CachedUsers.Num(); Idx++)
71   Если (*(CachedUsers[Idx]->GetUserId()) == UserId)
73     Записывает в Result значение CachedUsers[Idx]
74     Выходит из ближайшего цикла или switch — break;
77 Возвращает Result
```

<a id="sym-554622"></a>

## FOnlineUserFacebookCommon::QueryUserIdMapping

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 80 · function

```
bool FOnlineUserFacebookCommon::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate)
```

AST · строки 80–84

```
82 Вызывает Delegate.ExecuteIfBound(false, UserId, DisplayNameOrEmail, *FUniqueNetIdFacebook::EmptyId(), TEXT("not implemented"))
83 Возвращает false
```

<a id="sym-554623"></a>

## FOnlineUserFacebookCommon::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 86 · function

```
bool FOnlineUserFacebookCommon::QueryExternalIdMappings(const FUniqueNetId & LocalUserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate)
```

AST · строки 86–90

```
88 Вызывает Delegate.ExecuteIfBound(false, LocalUserId, QueryOptions, ExternalIds, TEXT("not implemented"))
89 Возвращает false
```

<a id="sym-554624"></a>

## FOnlineUserFacebookCommon::GetExternalIdMappings

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 92 · function

```
void FOnlineUserFacebookCommon::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

AST · строки 92–96

```
95 Вызывает OutIds.SetNum(ExternalIds.Num())
```

<a id="sym-554625"></a>

## FOnlineUserFacebookCommon::GetExternalIdMapping

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.cpp, строка 98 · function

```
FUniqueNetIdPtr FOnlineUserFacebookCommon::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

Возвращает результат FUniqueNetIdPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FUniqueNetIdPtr()
```

<a id="sym-554626"></a>

## FOnlineUserInfoFacebook::GetUserId

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 23 · prototype

```
FUniqueNetIdRef FOnlineUserInfoFacebook::GetUserId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554613)

<a id="sym-554627"></a>

## FOnlineUserInfoFacebook::GetRealName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 24 · prototype

```
FString FOnlineUserInfoFacebook::GetRealName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554614)

<a id="sym-554628"></a>

## FOnlineUserInfoFacebook::GetDisplayName

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 25 · prototype

```
FString FOnlineUserInfoFacebook::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554615)

<a id="sym-554629"></a>

## FOnlineUserInfoFacebook::GetUserAttribute

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 26 · prototype

```
bool FOnlineUserInfoFacebook::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554616)

<a id="sym-554630"></a>

## FOnlineUserInfoFacebook::FOnlineUserInfoFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 33 · function

```
FOnlineUserInfoFacebook::FOnlineUserInfoFacebook(const FString & InUserId=TEXT (""))
```

AST · строки 33–36

```
34 Инициализирует — : UserId(FUniqueNetIdFacebook::Create(InUserId))
35 Пустое тело функции.
```

<a id="sym-554631"></a>

## FOnlineUserInfoFacebook::~FOnlineUserInfoFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 41 · function

```
FOnlineUserInfoFacebook::~FOnlineUserInfoFacebook()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-554632"></a>

## FOnlineUserInfoFacebook::GetAccountData

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 53 · function

```
bool FOnlineUserInfoFacebook::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 53–62

```
55 Объявляет — const FString* FoundVal = AccountData.Find(Key);
56 Если (FoundVal != NULL)
58   Записывает в OutVal значение *FoundVal
59   Возвращает true
61 Возвращает false
```

<a id="sym-554633"></a>

## FOnlineUserFacebookCommon::QueryUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 81 · prototype

```
bool FOnlineUserFacebookCommon::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

[Разбор связанной реализации](symbols-0555.md#sym-554619)

<a id="sym-554634"></a>

## FOnlineUserFacebookCommon::GetAllUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 82 · prototype

```
bool FOnlineUserFacebookCommon::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<class FOnlineUser>> & OutUsers)
```

[Разбор связанной реализации](symbols-0555.md#sym-554620)

<a id="sym-554635"></a>

## FOnlineUserFacebookCommon::GetUserInfo

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 83 · prototype

```
TSharedPtr<FOnlineUser> FOnlineUserFacebookCommon::GetUserInfo(int32 LocalUserNum,const class FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554621)

<a id="sym-554636"></a>

## FOnlineUserFacebookCommon::QueryUserIdMapping

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 84 · prototype

```
bool FOnlineUserFacebookCommon::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate=FOnQueryUserMappingComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554622)

<a id="sym-554637"></a>

## FOnlineUserFacebookCommon::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 85 · prototype

```
bool FOnlineUserFacebookCommon::QueryExternalIdMappings(const FUniqueNetId & LocalUserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate=FOnQueryExternalIdMappingsComplete ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554623)

<a id="sym-554638"></a>

## FOnlineUserFacebookCommon::GetExternalIdMappings

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 86 · prototype

```
void FOnlineUserFacebookCommon::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

[Разбор связанной реализации](symbols-0555.md#sym-554624)

<a id="sym-554639"></a>

## FOnlineUserFacebookCommon::GetExternalIdMapping

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 87 · prototype

```
FUniqueNetIdPtr FOnlineUserFacebookCommon::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554625)

<a id="sym-554640"></a>

## FOnlineUserFacebookCommon::FOnlineUserFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 94 · prototype

```
FOnlineUserFacebookCommon::FOnlineUserFacebookCommon(FOnlineSubsystemFacebookCommon * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554617)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554641"></a>

## FOnlineUserFacebookCommon::~FOnlineUserFacebookCommon

Plugins/Online/OnlineSubsystemFacebook/Source/Private/OnlineUserFacebookCommon.h, строка 99 · prototype

```
FOnlineUserFacebookCommon::~FOnlineUserFacebookCommon()
```

[Разбор связанной реализации](symbols-0555.md#sym-554618)

Комментарий исходника

```
Default destructor
```

<a id="sym-554642"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 16 · function

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 16–63

```
18 Объявляет — bool bStarted = false;
19 Объявляет — FString ErrorStr;
20 Если (ControllerIndex >= 0 && ControllerIndex < MAX_LOCAL_PLAYERS)
22   Объявляет — FOnlineIdentityFacebookPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(FacebookSubsystem->GetIdentityInterface());
23   Если (IdentityInt.IsValid())
25     Объявляет — const FFacebookLoginURL& URLDetails = IdentityInt->GetLoginURLDetails();
26     Если (URLDetails.IsValid())
28       Объявляет — const FString RequestedURL = URLDetails.GetURL();
29       Объявляет — bool bShouldContinueLoginFlow = false;
30       Объявляет — FOnLoginRedirectURL OnRedirectURLDelegate = FOnLoginRedirectURL::CreateRaw(this, &FOnlineExternalUIFacebook::OnLoginRedirectURL);
31       Объявляет — FOnLoginFlowComplete OnExternalLoginFlowCompleteDelegate = FOnLoginFlowComplete::CreateRaw(this, &FOnlineExternalUIFacebook::OnExternalLoginFlowComplete, ControllerIndex, Delegate);
32       Вызывает TriggerOnLoginFlowUIRequiredDelegates(RequestedURL, OnRedirectURLDelegate, OnExternalLoginFlowCompleteDelegate, bShouldContinueLoginFlow)
33       Записывает в bStarted значение bShouldContinueLoginFlow
35     Иначе
37       Записывает в ErrorStr значение TEXT("ShowLoginUI: Url Details not properly configured")
40   Иначе
42     Записывает в ErrorStr значение TEXT("ShowLoginUI: Missing identity interface")
45 Иначе
47   Записывает в ErrorStr значение FString::Printf(TEXT("ShowLoginUI: Invalid controller index (%d)"), ControllerIndex)
50 Если (!bStarted)
52   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("%s"), *ErrorStr)
54   Объявляет — FOnlineError Error;
55   Вызывает Error.SetFromErrorCode(MoveTemp(ErrorStr))
56   Вызывает FacebookSubsystem->ExecuteNextTick([ControllerIndex, Delegate, Error = MoveTemp(Error)]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error); })
62 Возвращает bStarted
```

<a id="sym-554643"></a>

## FOnlineExternalUIFacebook::ShowLoginUI::__anond045539e0102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 57 · function

```
FOnlineExternalUIFacebook::ShowLoginUI::__anond045539e0102()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [ControllerIndex, Delegate, Error = MoveTemp(Error)]
58 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error)
```

<a id="sym-554644"></a>

## FOnlineExternalUIFacebook::ParseRedirectResult

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 65 · function

```
FLoginFlowResult FOnlineExternalUIFacebook::ParseRedirectResult(const FFacebookLoginURL & URLDetails,const FString & RedirectURL)
```

AST · строки 65–170

```
67 Объявляет — FLoginFlowResult Result;
69 Объявляет — TMap<FString, FString> ParamsMap;
71 Объявляет — FStringView QueryParams;
72 Объявляет — FStringView UriFragment;
74 Объявляет — int32 QueryParamsStart = RedirectURL.Find(TEXT("?"));
75 Объявляет — int32 FragmentStart = RedirectURL.Find(TEXT("#"), ESearchCase::IgnoreCase, ESearchDir::FromStart, QueryParamsStart);
77 Объявляет — bool HasQueryParams = QueryParamsStart != INDEX_NONE;
78 Объявляет — bool HasUriFragment = FragmentStart != INDEX_NONE;
80 Если (HasQueryParams)
83   Обновляет QueryParamsStart операцией += с 1
84   Объявляет — int32 QueryParamsLength = HasUriFragment ? (FragmentStart - QueryParamsStart) : (RedirectURL.Len() - 1);
85   Записывает в QueryParams значение FStringView(RedirectURL).Mid(QueryParamsStart, QueryParamsLength)
86   Записывает в HasQueryParams значение QueryParams.IsEmpty()
89 Если (HasUriFragment)
91   Записывает в UriFragment значение FStringView(RedirectURL).RightChop(FragmentStart)
95   Если (UriFragment.Equals(TEXT("#_=_")))
97     Вызывает UriFragment.Reset()
98     Записывает в HasUriFragment значение false
100   Иначе
102     Вызывает UriFragment.RemovePrefix(1)
108 Объявляет — TArray<FString> Params;
109 Если (HasUriFragment)
111   Вызывает FString(UriFragment).ParseIntoArray(Params, TEXT("&"))
113 Иначе
115   Вызывает FString(QueryParams).ParseIntoArray(Params, TEXT("&"))
118 Перебор — for (FString& Param : Params)
120   Объявляет — FString Key, Value;
121   Если (Param.Split(TEXT("="), &Key, &Value))
123     Вызывает ParamsMap.Add(Key, Value)
130 Объявляет — const FString* State = ParamsMap.Find(FB_STATE_TOKEN);
131 Если (State)
133   Если (URLDetails.State == *State)
135     Объявляет — const FString* AccessToken = ParamsMap.Find(FB_ACCESS_TOKEN);
136     Если (AccessToken)
138       Записывает в Result.Error.bSucceeded значение true
139       Записывает в Result.Token значение *AccessToken
141     Иначе
143       Объявляет — const FString* ErrorCode = ParamsMap.Find(FB_ERRORCODE_TOKEN);
144       Если (ErrorCode)
146         Записывает в Result.Error.ErrorRaw значение RedirectURL
148         Объявляет — const FString* ErrorDesc = ParamsMap.Find(FB_ERRORDESC_TOKEN);
149         Если (ErrorDesc)
151           Записывает в Result.Error.ErrorMessage значение FText::FromString(*ErrorDesc)
154         Записывает в Result.Error.ErrorCode значение *ErrorCode
155         Записывает в Result.NumericErrorCode значение FPlatformString::Atoi(**ErrorCode)
157       Иначе
160         Записывает в Result.Error.ErrorRaw значение LOGIN_ERROR_UNKNOWN
161         Записывает в Result.Error.ErrorMessage значение FText::FromString(LOGIN_ERROR_UNKNOWN)
162         Записывает в Result.Error.ErrorCode значение LOGIN_ERROR_UNKNOWN
163         Записывает в Result.NumericErrorCode значение -1
169 Возвращает Result
```

<a id="sym-554645"></a>

## FOnlineExternalUIFacebook::OnLoginRedirectURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 172 · function

```
FLoginFlowResult FOnlineExternalUIFacebook::OnLoginRedirectURL(const FString & RedirectURL)
```

AST · строки 172–205

```
174 Объявляет — FLoginFlowResult Result;
176 Объявляет — FOnlineIdentityFacebookPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(FacebookSubsystem->GetIdentityInterface());
177 Если (IdentityInt.IsValid())
179   Объявляет — const FFacebookLoginURL& URLDetails = IdentityInt->GetLoginURLDetails();
180   Если (URLDetails.IsValid())
183     Если (!RedirectURL.Contains(FPlatformHttp::UrlEncode(URLDetails.LoginUrl)))
185       Если (RedirectURL.StartsWith(URLDetails.LoginRedirectUrl))
187         Записывает в Result значение ParseRedirectResult(URLDetails, RedirectURL)
189       Иначе
191         Объявляет — static const FString FacebookHelpURL = TEXT("https://www.facebook.com/login/help.php");
192         Если (RedirectURL.StartsWith(FacebookHelpURL))
194           Записывает в Result.Error.ErrorRaw значение LOGIN_ERROR_AUTH_FAILURE
195           Записывает в Result.Error.ErrorMessage значение FText::FromString(LOGIN_ERROR_AUTH_FAILURE)
196           Записывает в Result.Error.ErrorCode значение LOGIN_ERROR_AUTH_FAILURE
197           Записывает в Result.NumericErrorCode значение -2
204 Возвращает Result
```

<a id="sym-554646"></a>

## FOnlineExternalUIFacebook::OnExternalLoginFlowComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 207 · function

```
void FOnlineExternalUIFacebook::OnExternalLoginFlowComplete(const FLoginFlowResult & Result,int ControllerIndex,const FOnLoginUIClosedDelegate Delegate)
```

AST · строки 207–233

```
209 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("OnExternalLoginFlowComplete %s"), *Result.ToDebugString())
211 Объявляет — bool bStarted = false;
212 Если (Result.IsValid())
214   Объявляет — FOnlineIdentityFacebookPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityFacebook>(FacebookSubsystem->GetIdentityInterface());
215   Если (IdentityInt.IsValid())
217     Записывает в bStarted значение true
219     Объявляет — FOnLoginCompleteDelegate CompletionDelegate;
220     Записывает в CompletionDelegate значение FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineExternalUIFacebook::OnAccessTokenLoginComplete, Delegate)
221     Вызывает IdentityInt->Login(ControllerIndex, Result.Token, CompletionDelegate)
225 Если (!bStarted)
227   Объявляет — FOnlineError LoginFlowError = Result.Error;
228   Вызывает FacebookSubsystem->ExecuteNextTick([ControllerIndex, LoginFlowError, Delegate]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, LoginFlowError); })
```

<a id="sym-554647"></a>

## FOnlineExternalUIFacebook::OnExternalLoginFlowComplete::__anond045539e0202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 229 · function

```
FOnlineExternalUIFacebook::OnExternalLoginFlowComplete::__anond045539e0202()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [ControllerIndex, LoginFlowError, Delegate]
230 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, LoginFlowError)
```

<a id="sym-554648"></a>

## FOnlineExternalUIFacebook::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 235 · function

```
void FOnlineExternalUIFacebook::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

AST · строки 235–242

```
237 Объявляет — FUniqueNetIdPtr StrongUserId = UserId.AsShared();
238 Вызывает FacebookSubsystem->ExecuteNextTick([StrongUserId, LocalUserNum, bWasSuccessful, Delegate]() { Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful)); })
```

<a id="sym-554649"></a>

## FOnlineExternalUIFacebook::OnAccessTokenLoginComplete::__anond045539e0302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.cpp, строка 239 · function

```
FOnlineExternalUIFacebook::OnAccessTokenLoginComplete::__anond045539e0302()
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [StrongUserId, LocalUserNum, bWasSuccessful, Delegate]
240 Вызывает Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful))
```

<a id="sym-554650"></a>

## FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 38 · function

```
FOnlineExternalUIFacebook::~FOnlineExternalUIFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-554651"></a>

## FOnlineExternalUIFacebook::ShowLoginUI

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 43 · prototype

```
bool FOnlineExternalUIFacebook::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554642)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554652"></a>

## FOnlineExternalUIFacebook::ParseRedirectResult

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 53 · prototype

```
FLoginFlowResult FOnlineExternalUIFacebook::ParseRedirectResult(const FFacebookLoginURL & URLDetails,const FString & RedirectURL)
```

[Разбор связанной реализации](symbols-0555.md#sym-554644)

Комментарий исходника

```
Parse a successful URL redirect from Facebook

@param URLDetails URL config settings
@param RedirectURL an URL knowns to start with the redirect URI
```

<a id="sym-554653"></a>

## FOnlineExternalUIFacebook::OnLoginRedirectURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 61 · prototype

```
FLoginFlowResult FOnlineExternalUIFacebook::OnLoginRedirectURL(const FString & RedirectURL)
```

[Разбор связанной реализации](symbols-0555.md#sym-554645)

Комментарий исходника

```
Delegate fired when redirect URLs from the login flow are passed back for parsing
We are looking for the success or error completion state from Facebook to grab the access token or complete the flow

@param RedirectURL URL received from the login flow for parsing
```

<a id="sym-554654"></a>

## FOnlineExternalUIFacebook::OnExternalLoginFlowComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 70 · prototype

```
void FOnlineExternalUIFacebook::OnExternalLoginFlowComplete(const FLoginFlowResult & Result,int ControllerIndex,const FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554646)

Комментарий исходника

```
Delegate fired when the login flow is complete

@param Result final result of the login flow action
@param ControllerIndex index of the local user initiating the request
@param Delegate UI closed delegate to fire, completing the external UIs part in the login process
```

<a id="sym-554655"></a>

## FOnlineExternalUIFacebook::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineExternalUIInterfaceFacebookRest.h, строка 81 · prototype

```
void FOnlineExternalUIFacebook::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554648)

Комментарий исходника

```
Delegate fired when the Facebook identity interface has completed login using the token retrieved from the login flow

@param LocalUserNum index of the local user initiating the request
@param bWasSuccessful was the login call successful
@param UserId user id of the logged in user, or null if login failed
@param Error error string if applicable
@param Delegate UI closed delegate to fire, completing the external UIs part in the login process
```

<a id="sym-554656"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineFriendsFacebookRest.cpp, строка 8 · function

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 8–11

```
9 Инициализирует — : FOnlineFriendsFacebookCommon(InSubsystem)
10 Пустое тело функции.
```

<a id="sym-554657"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineFriendsFacebookRest.cpp, строка 13 · function

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-554658"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineFriendsFacebookRest.h, строка 26 · prototype

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554656)

Комментарий исходника

```
Constructor

@param InSubsystem Facebook subsystem being used
```

<a id="sym-554659"></a>

## FOnlineFriendsFacebook::~FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineFriendsFacebookRest.h, строка 31 · prototype

```
FOnlineFriendsFacebook::~FOnlineFriendsFacebook()
```

[Разбор связанной реализации](symbols-0555.md#sym-554657)

Комментарий исходника

```
Destructor
```

<a id="sym-554660"></a>

## FOnlineFriendsFacebook::FOnlineFriendsFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineFriendsFacebookRest.h, строка 38 · prototype

```
FOnlineFriendsFacebook::FOnlineFriendsFacebook()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-554661"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 10 · function

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 10–41

```
11 Инициализирует — : FOnlineIdentityFacebookCommon(InSubsystem) , bHasLoginOutstanding(false)
14 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("LoginUrl"), LoginURLDetails.LoginUrl, GEngineIni))
16   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing LoginUrl= in [OnlineSubsystemFacebook.OnlineIdentityFacebook] of DefaultEngine.ini"))
18 Если (!GConfig->GetString(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("LoginRedirectUrl"), LoginURLDetails.LoginRedirectUrl, GEngineIni))
20   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing LoginRedirectUrl= in [OnlineSubsystemFacebook.OnlineIdentityFacebook] of DefaultEngine.ini"))
22 Если (!GConfig->GetBool(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("bUsePopup"), LoginURLDetails.bUsePopup, GEngineIni))
24   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing bUsePopup= in [OnlineSubsystemFacebook.OnlineIdentityFacebook] of DefaultEngine.ini"))
27 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("LoginDomains"), LoginDomains, GEngineIni)
29 Записывает в LoginURLDetails.ClientId значение InSubsystem->GetAppId()
30 Если (LoginURLDetails.ClientId.IsEmpty())
32   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing ClientId= in [OnlineSubsystemFacebook] of DefaultEngine.ini"))
35 Вызывает LoginURLDetails.LoginUrl.ReplaceInline(TEXT("`ver"), *InSubsystem->GetAPIVer())
38 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("ScopeFields"), LoginURLDetails.ScopeFields, GEngineIni)
40 Вызывает LoginURLDetails.ScopeFields.AddUnique(TEXT(PERM_PUBLIC_PROFILE))
```

<a id="sym-554662"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 43 · function

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 43–100

```
45 Объявляет — FString ErrorStr;
47 Если (bHasLoginOutstanding)
49   Записывает в ErrorStr значение FString::Printf(TEXT("Registration already pending for user"))
51 Иначе
51   Если (!LoginURLDetails.IsValid())
53     Записывает в ErrorStr значение FString::Printf(TEXT("OnlineSubsystemFacebook is improperly configured in DefaultEngine.ini LoginURL=%s LoginRedirectUrl=%s ClientId=%s"), *LoginURLDetails.LoginUrl, *LoginURLDetails.LoginRedirectUrl, *LoginURLDetails.ClientId)
56   Иначе
58     Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
60       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
62     Иначе
64       Если (!AccountCredentials.Id.IsEmpty() && !AccountCredentials.Token.IsEmpty() && AccountCredentials.Type == GetAuthType())
66         Записывает в bHasLoginOutstanding значение true
68         Вызывает Login(LocalUserNum, AccountCredentials.Token, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityFacebook::OnAccessTokenLoginComplete))
70       Иначе
72         Объявляет — IOnlineExternalUIPtr OnlineExternalUI = FacebookSubsystem->GetExternalUIInterface();
73         Если (OnlineExternalUI.IsValid())
75           Вызывает LoginURLDetails.GenerateNonce()
77           Записывает в bHasLoginOutstanding значение true
79           Объявляет — FOnLoginUIClosedDelegate CompletionDelegate = FOnLoginUIClosedDelegate::CreateRaw(this, &FOnlineIdentityFacebook::OnExternalUILoginComplete);
80           Вызывает OnlineExternalUI->ShowLoginUI(LocalUserNum, true, true, CompletionDelegate)
82         Иначе
84           Записывает в ErrorStr значение FString::Printf(TEXT("External interface missing"))
90 Если (!ErrorStr.IsEmpty())
92   Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("RegisterUser() failed: %s"), *ErrorStr)
95   Записывает в bHasLoginOutstanding значение false
96   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
97   Возвращает false
99 Возвращает true
```

<a id="sym-554663"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 102 · function

```
void FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FString & AccessToken,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

AST · строки 102–122

```
104 Объявляет — FOnProfileRequestComplete CompletionDelegate = FOnProfileRequestComplete::CreateLambda([this, InCompletionDelegate](int32 LocalUserNumFromRequest, bool bWasSuccessful, const FString& ErrorStr) { FOnRequestCurrentPermissionsComplete NextCompletionDelegate = FOnRequestCurrentPermissionsComplete::CreateLambda([this, InCompletionDelegate](int32 LocalUserNumFromPerms, bool bWasSuccessful, const TArray<FSharingPermission>& Permissions) { OnRequestCurrentPermissionsComplete(LocalUserNumFromPerms, bWasSuccessful, Permissions, InCompletionDelegate); }); if (bWasSuccessful) { RequestCurrentPermissions(LocalUserNumFromRequest, NextCompletionDelegate); } else { InCompletionDelegate.ExecuteIfBound(LocalUserNumFromRequest, bWasSuccessful, *FUniqueNetIdFacebook::EmptyId(), ErrorStr); } });
121 Вызывает ProfileRequest(LocalUserNum, AccessToken, ProfileFields, CompletionDelegate)
```

<a id="sym-554664"></a>

## FOnlineIdentityFacebook::Login::__anon4a7c5d160102

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 105 · function

```
FOnlineIdentityFacebook::Login::__anon4a7c5d160102(int32 LocalUserNumFromRequest, bool bWasSuccessful, const FString& ErrorStr)
```

Лямбда AST · строки 105–119

```
104 Захват лямбды — [this, InCompletionDelegate]
106 Объявляет — FOnRequestCurrentPermissionsComplete NextCompletionDelegate = FOnRequestCurrentPermissionsComplete::CreateLambda([this, InCompletionDelegate](int32 LocalUserNumFromPerms, bool bWasSuccessful, const TArray<FSharingPermission>& Permissions) { OnRequestCurrentPermissionsComplete(LocalUserNumFromPerms, bWasSuccessful, Permissions, InCompletionDelegate); });
111 Если (bWasSuccessful)
113   Вызывает RequestCurrentPermissions(LocalUserNumFromRequest, NextCompletionDelegate)
115 Иначе
117   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNumFromRequest, bWasSuccessful, *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
```

<a id="sym-554665"></a>

## FOnlineIdentityFacebook::Login::__anon4a7c5d160102::__anon4a7c5d160202

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 107 · function

```
FOnlineIdentityFacebook::Login::__anon4a7c5d160102::__anon4a7c5d160202(int32 LocalUserNumFromPerms, bool bWasSuccessful, const TArray<FSharingPermission>& Permissions)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this, InCompletionDelegate]
108 Вызывает OnRequestCurrentPermissionsComplete(LocalUserNumFromPerms, bWasSuccessful, Permissions, InCompletionDelegate)
```

<a id="sym-554666"></a>

## FOnlineIdentityFacebook::OnRequestCurrentPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 124 · function

```
void FOnlineIdentityFacebook::OnRequestCurrentPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & NewPermissions,FOnLoginCompleteDelegate CompletionDelegate)
```

AST · строки 124–145

```
126 Объявляет — FString ErrorStr;
127 Если (!bWasSuccessful)
129   Записывает в ErrorStr значение TEXT("Failure to request current sharing permissions")
132 Вызывает LoginURLDetails.ScopeFields.Empty(NewPermissions.Num())
133 Перебор — for (const FSharingPermission& Perm : NewPermissions)
135   Если (Perm.Status == EOnlineSharingPermissionState::Granted)
137     Вызывает LoginURLDetails.ScopeFields.Add(Perm.Name)
141 Вызывает LoginURLDetails.NewScopeFields.Empty()
142 Вызывает LoginURLDetails.RerequestScopeFields.Empty()
144 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, *GetUniquePlayerId(LocalUserNum), ErrorStr)
```

<a id="sym-554667"></a>

## FOnlineIdentityFacebook::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 147 · function

```
void FOnlineIdentityFacebook::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UniqueId,const FString & Error)
```

AST · строки 147–157

```
149 Записывает в bHasLoginOutstanding значение false
151 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, bWasSuccessful, UniqueId, Error)
152 Если (bWasSuccessful)
155   Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, UniqueId)
```

<a id="sym-554668"></a>

## FOnlineIdentityFacebook::OnExternalUILoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 159 · function

```
void FOnlineIdentityFacebook::OnExternalUILoginComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error)
```

AST · строки 159–164

```
161 Объявляет — const FString& ErrorStr = Error.GetErrorCode();
162 Объявляет — const bool bWasSuccessful = Error.WasSuccessful() && UniqueId.IsValid() && UniqueId->IsValid();
163 Вызывает OnAccessTokenLoginComplete(ControllerIndex, bWasSuccessful, bWasSuccessful ? *UniqueId : *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
```

<a id="sym-554669"></a>

## FOnlineIdentityFacebook::RequestElevatedPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 166 · function

```
void FOnlineIdentityFacebook::RequestElevatedPermissions(int32 LocalUserNum,const TArray<FSharingPermission> & AddlPermissions,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

AST · строки 166–237

```
168 Объявляет — FString ErrorStr;
170 Если (bHasLoginOutstanding)
172   Записывает в ErrorStr значение FString::Printf(TEXT("Registration already pending for user"))
174 Иначе
174   Если (!LoginURLDetails.IsValid())
176     Записывает в ErrorStr значение FString::Printf(TEXT("OnlineSubsystemFacebook is improperly configured in DefaultEngine.ini LoginURL=%s LoginRedirectUrl=%s ClientId=%s"), *LoginURLDetails.LoginUrl, *LoginURLDetails.LoginRedirectUrl, *LoginURLDetails.ClientId)
179   Иначе
181     Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
183       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
185     Иначе
187       Объявляет — IOnlineExternalUIPtr OnlineExternalUI = FacebookSubsystem->GetExternalUIInterface();
188       Если (OnlineExternalUI.IsValid())
190         Вызывает LoginURLDetails.GenerateNonce()
192         Объявляет — TArray<FString> NewPerms;
193         Объявляет — TArray<FString> RerequestPerms;
194         Перебор — for (const FSharingPermission& NewPermission : AddlPermissions)
196           Если (!LoginURLDetails.ScopeFields.Contains(NewPermission.Name))
198             Если (NewPermission.Status == EOnlineSharingPermissionState::Declined)
200               Вызывает RerequestPerms.AddUnique(NewPermission.Name)
202             Иначе
204               Вызывает NewPerms.AddUnique(NewPermission.Name)
209         Если (NewPerms.Num() > 0 || RerequestPerms.Num() > 0)
211           Записывает в bHasLoginOutstanding значение true
212           Записывает в LoginURLDetails.NewScopeFields значение NewPerms
213           Записывает в LoginURLDetails.RerequestScopeFields значение RerequestPerms
214           Объявляет — FOnLoginUIClosedDelegate CompletionDelegate = FOnLoginUIClosedDelegate::CreateRaw(this, &FOnlineIdentityFacebook::OnExternalUIElevatedPermissionsComplete, InCompletionDelegate);
215           Вызывает OnlineExternalUI->ShowLoginUI(LocalUserNum, true, true, CompletionDelegate)
217         Иначе
220           Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
221           Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, true, *UserId, ErrorStr)
224       Иначе
226         Записывает в ErrorStr значение FString::Printf(TEXT("External interface missing"))
231 Если (!ErrorStr.IsEmpty())
233   Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("RequestElevatedPermissions() failed: %s"), *ErrorStr)
234   Записывает в bHasLoginOutstanding значение false
235   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
```

<a id="sym-554670"></a>

## FOnlineIdentityFacebook::OnExternalUIElevatedPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 239 · function

```
void FOnlineIdentityFacebook::OnExternalUIElevatedPermissionsComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error,FOnLoginCompleteDelegate InCompletionDelegate)
```

AST · строки 239–253

```
241 Объявляет — FString ErrorStr;
242 Объявляет — bool bWasSuccessful = UniqueId.IsValid() && UniqueId->IsValid();
243 Записывает в bHasLoginOutstanding значение false
245 Если (!bWasSuccessful)
247   Записывает в ErrorStr значение TEXT("com.epicgames.elevated_perms_failed")
250 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("RequestElevatedPermissions() %s"), bWasSuccessful ? TEXT("success") : TEXT("failed"))
251 Объявляет — FUniqueNetIdPtr ExistingUserId = GetUniquePlayerId(ControllerIndex);
252 Вызывает InCompletionDelegate.ExecuteIfBound(ControllerIndex, bWasSuccessful, ExistingUserId.IsValid() ? *ExistingUserId : *FUniqueNetIdFacebook::EmptyId(), ErrorStr)
```

<a id="sym-554671"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 255 · function

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 255–287

```
257 Объявляет — bool bResult = false;
258 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
259 Если (UserId.IsValid())
262   Вызывает UserAccounts.Remove(UserId->ToString())
264   Вызывает UserIds.Remove(LocalUserNum)
266   Вызывает GConfig->GetArray(TEXT("OnlineSubsystemFacebook.OnlineIdentityFacebook"), TEXT("ScopeFields"), LoginURLDetails.ScopeFields, GEngineIni)
268   Вызывает TriggerOnLoginFlowLogoutDelegates(LoginDomains)
271   Вызывает FacebookSubsystem->ExecuteNextTick([this, LocalUserNum, UserId]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); })
276   Записывает в bResult значение true
278 Иначе
280   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
281   Вызывает FacebookSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, false); })
286 Возвращает bResult
```

<a id="sym-554672"></a>

## FOnlineIdentityFacebook::Logout::__anon4a7c5d160302

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 271 · function

```
FOnlineIdentityFacebook::Logout::__anon4a7c5d160302()
```

Лямбда AST · строки 271–274

```
271 Захват лямбды — [this, LocalUserNum, UserId]
272 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
273 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-554673"></a>

## FOnlineIdentityFacebook::Logout::__anon4a7c5d160402

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.cpp, строка 281 · function

```
FOnlineIdentityFacebook::Logout::__anon4a7c5d160402()
```

Лямбда AST · строки 281–283

```
281 Захват лямбды — [this, LocalUserNum]
282 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-554674"></a>

## FFacebookLoginURL::FFacebookLoginURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 39 · function

```
FFacebookLoginURL::FFacebookLoginURL()
```

AST · строки 39–41

```
40 Инициализирует — : bUsePopup(false)
41 Пустое тело функции.
```

<a id="sym-554675"></a>

## FFacebookLoginURL::IsValid

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 43 · function

```
bool FFacebookLoginURL::IsValid() const
```

AST · строки 43–46

```
45 Возвращает !LoginUrl.IsEmpty() && !LoginRedirectUrl.IsEmpty() && !ClientId.IsEmpty()
```

<a id="sym-554676"></a>

## FFacebookLoginURL::GenerateNonce

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 48 · function

```
FString FFacebookLoginURL::GenerateNonce()
```

AST · строки 48–53

```
51 Записывает в State значение FString::FromInt(FMath::Rand() % 100000)
52 Возвращает State
```

<a id="sym-554677"></a>

## FFacebookLoginURL::GetURL

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 55 · function

```
FString FFacebookLoginURL::GetURL() const
```

AST · строки 55–73

```
57 Объявляет — FString Scopes = FString::Join(ScopeFields, TEXT(","));
58 Если (NewScopeFields.Num() > 0)
60   Объявляет — const FString AddlScopes = FString::Join(NewScopeFields, TEXT(","));
61   Обновляет Scopes операцией += с FString::Printf(TEXT(",%s"), *AddlScopes)
64 Если (RerequestScopeFields.Num() > 0)
66   Объявляет — const FString AddlScopes = FString::Join(RerequestScopeFields, TEXT(","));
67   Обновляет Scopes операцией += с FString::Printf(TEXT(",%s&auth_type=rerequest"), *AddlScopes)
71 Возвращает FString::Printf(TEXT("%s?redirect_uri=%s&client_id=%s&state=%s&response_type=token&scope=%s%s"), *LoginUrl, *LoginRedirectUrl, *ClientId, *State, *Scopes, bUsePopup ? TEXT("&display=popup") : TEXT(""))
```

<a id="sym-554678"></a>

## FOnlineIdentityFacebook::Login

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 93 · prototype

```
bool FOnlineIdentityFacebook::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0555.md#sym-554662)

<a id="sym-554679"></a>

## FOnlineIdentityFacebook::Logout

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 94 · prototype

```
bool FOnlineIdentityFacebook::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554671)

<a id="sym-554680"></a>

## FOnlineIdentityFacebook::FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 98 · prototype

```
FOnlineIdentityFacebook::FOnlineIdentityFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554661)

<a id="sym-554681"></a>

## FOnlineIdentityFacebook::~FOnlineIdentityFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 103 · function

```
FOnlineIdentityFacebook::~FOnlineIdentityFacebook()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-554682"></a>

## FOnlineIdentityFacebook::RequestElevatedPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 125 · prototype

```
void FOnlineIdentityFacebook::RequestElevatedPermissions(int32 LocalUserNum,const TArray<FSharingPermission> & AddlPermissions,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554669)

Комментарий исходника

```
Request additional permissions for an already logged in user.  Activates the external UI for user interaction

@param LocalUserNum id of the local user initiating the request
@param AddlPermissions list of additional permissions that are been requested
@param InCompletionDelegate delegate to fire when request has completed
```

<a id="sym-554683"></a>

## FOnlineIdentityFacebook::GetLoginURLDetails

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 128 · function

```
const FFacebookLoginURL & FOnlineIdentityFacebook::GetLoginURLDetails() const
```

Границы Ctags · строки 128–128

```
128 Возвращает LoginURLDetails
```

<a id="sym-554684"></a>

## FOnlineIdentityFacebook::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 140 · prototype

```
void FOnlineIdentityFacebook::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0555.md#sym-554667)

Комментарий исходника

```
Delegate fired when the internal call to Login() with AccessToken is specified

@param LocalUserNum index of the local user initiating the request
@param bWasSuccessful was the login call successful
@param UserId user id of the logged in user, or null if login failed
@param Error error string if applicable
```

<a id="sym-554685"></a>

## FOnlineIdentityFacebook::OnExternalUILoginComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 145 · prototype

```
void FOnlineIdentityFacebook::OnExternalUILoginComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0555.md#sym-554668)

Комментарий исходника

```
Delegate fired when the call to ShowLoginUI completes
```

<a id="sym-554686"></a>

## FOnlineIdentityFacebook::OnExternalUIElevatedPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 150 · prototype

```
void FOnlineIdentityFacebook::OnExternalUIElevatedPermissionsComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error,FOnLoginCompleteDelegate InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554670)

Комментарий исходника

```
Delegate fired when the call to ShowLoginUI completes for requesting elevated permissions
```

<a id="sym-554687"></a>

## FOnlineIdentityFacebook::OnRequestCurrentPermissionsComplete

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineIdentityFacebookRest.h, строка 160 · prototype

```
void FOnlineIdentityFacebook::OnRequestCurrentPermissionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FSharingPermission> & NewPermissions,FOnLoginCompleteDelegate CompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554666)

Комментарий исходника

```
Delegate called when current permission request completes

@param LocalUserNum user that made the request
@param bWasSuccessful was the request successful
@param NewPermissions array of all known permissions
@param CompletionDelegate follow up delegate after this request is complete
```

<a id="sym-554688"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 9 · function

```
FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 9–12

```
10 Инициализирует — : FOnlineSharingFacebookCommon(InSubsystem)
11 Пустое тело функции.
```

<a id="sym-554689"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 14 · function

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-554690"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 18 · function

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 18–53

```
20 Объявляет — bool bTriggeredRequest = false;
22 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::ReadPermissionMask) == EOnlineSharingCategory::None)
24 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
25 Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
27   Записывает в bTriggeredRequest значение true
29   Объявляет — TArray<FSharingPermission> PermissionsNeeded;
30   Объявляет — const bool bHasPermission = CurrentPermissions.HasPermission(NewPermissions, PermissionsNeeded);
31   Если (!bHasPermission)
33     Объявляет — FOnlineIdentityFacebookPtr IdentityIntFB = StaticCastSharedPtr<FOnlineIdentityFacebook>(IdentityInt);
34     Если (IdentityIntFB.IsValid())
36       Вызывает IdentityIntFB->RequestElevatedPermissions(LocalUserNum, PermissionsNeeded, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineSharingFacebook::OnPermissionsLevelRequest))
39   Иначе
42     Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, true)
45 Иначе
48   Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, false)
52 Возвращает bTriggeredRequest
```

<a id="sym-554691"></a>

## FOnlineSharingFacebook::OnPermissionsLevelRequest

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 55 · function

```
void FOnlineSharingFacebook::OnPermissionsLevelRequest(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

AST · строки 55–59

```
57 Вызывает UE_LOG_ONLINE_SHARING(Display, TEXT("OnPermissionsLevelRequest : Success - %d %s"), bWasSuccessful, *Error)
58 Вызывает TriggerOnRequestNewReadPermissionsCompleteDelegates(LocalUserNum, bWasSuccessful)
```

<a id="sym-554692"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 61 · function

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 61–69

```
64 Вызывает ensure((NewPermissions & ~EOnlineSharingCategory::PublishPermissionMask) == EOnlineSharingCategory::None)
66 Объявляет — bool bTriggeredRequest = false;
67 Вызывает TriggerOnRequestNewPublishPermissionsCompleteDelegates(LocalUserNum, false)
68 Возвращает bTriggeredRequest
```

<a id="sym-554693"></a>

## FOnlineSharingFacebook::ShareStatusUpdate

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 71 · function

```
bool FOnlineSharingFacebook::ShareStatusUpdate(int32 LocalUserNum,const FOnlineStatusUpdate & StatusUpdate)
```

AST · строки 71–77

```
74 Объявляет — bool bTriggeredRequest = false;
75 Вызывает TriggerOnSharePostCompleteDelegates(LocalUserNum, false)
76 Возвращает bTriggeredRequest
```

<a id="sym-554694"></a>

## FOnlineSharingFacebook::ReadNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.cpp, строка 79 · function

```
bool FOnlineSharingFacebook::ReadNewsFeed(int32 LocalUserNum,int32 NumPostsToRead)
```

AST · строки 79–85

```
82 Объявляет — bool bTriggeredRequest = false;
83 Вызывает TriggerOnReadNewsFeedCompleteDelegates(LocalUserNum, false)
84 Возвращает bTriggeredRequest
```

<a id="sym-554695"></a>

## FOnlineSharingFacebook::ReadNewsFeed

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 22 · prototype

```
bool FOnlineSharingFacebook::ReadNewsFeed(int32 LocalUserNum,int32 NumPostsToRead)
```

[Разбор связанной реализации](symbols-0555.md#sym-554694)

Комментарий исходника

```
~ Begin IOnlineSharing Interface
```

<a id="sym-554696"></a>

## FOnlineSharingFacebook::RequestNewReadPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 23 · prototype

```
bool FOnlineSharingFacebook::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

[Разбор связанной реализации](symbols-0555.md#sym-554690)

<a id="sym-554697"></a>

## FOnlineSharingFacebook::ShareStatusUpdate

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 24 · prototype

```
bool FOnlineSharingFacebook::ShareStatusUpdate(int32 LocalUserNum,const FOnlineStatusUpdate & StatusUpdate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554693)

<a id="sym-554698"></a>

## FOnlineSharingFacebook::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 25 · prototype

```
bool FOnlineSharingFacebook::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

[Разбор связанной реализации](symbols-0555.md#sym-554692)

<a id="sym-554699"></a>

## FOnlineSharingFacebook::FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 33 · prototype

```
FOnlineSharingFacebook::FOnlineSharingFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554688)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554700"></a>

## FOnlineSharingFacebook::~FOnlineSharingFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 38 · prototype

```
FOnlineSharingFacebook::~FOnlineSharingFacebook()
```

[Разбор связанной реализации](symbols-0555.md#sym-554689)

Комментарий исходника

```
Default destructor
```

<a id="sym-554701"></a>

## FOnlineSharingFacebook::OnPermissionsLevelRequest

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSharingFacebookRest.h, строка 42 · prototype

```
void FOnlineSharingFacebook::OnPermissionsLevelRequest(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0555.md#sym-554691)

<a id="sym-554702"></a>

## FOnlineSubsystemFacebook::FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSubsystemFacebookRest.cpp, строка 12 · function

```
FOnlineSubsystemFacebook::FOnlineSubsystemFacebook(FName InInstanceName)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 12–15

```
13 Инициализирует — : FOnlineSubsystemFacebookCommon(InInstanceName)
14 Пустое тело функции.
```

<a id="sym-554703"></a>

## FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSubsystemFacebookRest.cpp, строка 17 · function

```
FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-554704"></a>

## FOnlineSubsystemFacebook::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSubsystemFacebookRest.cpp, строка 21 · function

```
bool FOnlineSubsystemFacebook::Init()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 21–33

```
23 Если (FOnlineSubsystemFacebookCommon::Init())
25   Записывает в FacebookIdentity значение MakeShareable(new FOnlineIdentityFacebook(this))
26   Записывает в FacebookFriends значение MakeShareable(new FOnlineFriendsFacebook(this))
27   Записывает в FacebookExternalUI значение MakeShareable(new FOnlineExternalUIFacebook(this))
28   Записывает в FacebookSharing значение MakeShareable(new FOnlineSharingFacebook(this))
29   Возвращает true
32 Возвращает false
```

<a id="sym-554705"></a>

## FOnlineSubsystemFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSubsystemFacebookRest.cpp, строка 35 · function

```
bool FOnlineSubsystemFacebook::Shutdown()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 35–39

```
37 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemFacebook::Shutdown()"))
38 Возвращает FOnlineSubsystemFacebookCommon::Shutdown()
```

<a id="sym-554706"></a>

## FOnlineSubsystemFacebook::IsEnabled

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineSubsystemFacebookRest.cpp, строка 41 · function

```
bool FOnlineSubsystemFacebook::IsEnabled() const
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

Возвращает результат FOnlineSubsystemFacebookCommon::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–45

```
44 Возвращает FOnlineSubsystemFacebookCommon::IsEnabled()
```

<a id="sym-554707"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineUserFacebookRest.cpp, строка 8 · function

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 8–11

```
9 Инициализирует — : FOnlineUserFacebookCommon(InSubsystem)
10 Пустое тело функции.
```

<a id="sym-554708"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineUserFacebookRest.cpp, строка 13 · function

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_FACEBOOK
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-554709"></a>

## FOnlineUserFacebook::FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineUserFacebookRest.h, строка 26 · prototype

```
FOnlineUserFacebook::FOnlineUserFacebook(FOnlineSubsystemFacebook * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554707)

Комментарий исходника

```
Constructor used to indicate which OSS we are a part of
```

<a id="sym-554710"></a>

## FOnlineUserFacebook::~FOnlineUserFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Private/Rest/OnlineUserFacebookRest.h, строка 31 · prototype

```
FOnlineUserFacebook::~FOnlineUserFacebook()
```

[Разбор связанной реализации](symbols-0555.md#sym-554708)

Комментарий исходника

```
Default destructor
```

<a id="sym-554711"></a>

## FOnlineSubsystemFacebook::Init

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebook.h, строка 24 · prototype

```
bool FOnlineSubsystemFacebook::Init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554211) · [вариант 2](symbols-0555.md#sym-554288) · [вариант 3](symbols-0555.md#sym-554704)

Комментарий исходника

```
FOnlineSubsystemFacebookCommon Interface
```

<a id="sym-554712"></a>

## FOnlineSubsystemFacebook::Shutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebook.h, строка 25 · prototype

```
bool FOnlineSubsystemFacebook::Shutdown()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554212) · [вариант 2](symbols-0555.md#sym-554289) · [вариант 3](symbols-0555.md#sym-554705)

<a id="sym-554713"></a>

## FOnlineSubsystemFacebook::IsEnabled

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebook.h, строка 26 · prototype

```
bool FOnlineSubsystemFacebook::IsEnabled() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554213) · [вариант 2](symbols-0555.md#sym-554290) · [вариант 3](symbols-0555.md#sym-554706)

<a id="sym-554714"></a>

## FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebook.h, строка 33 · prototype

```
FOnlineSubsystemFacebook::~FOnlineSubsystemFacebook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554210) · [вариант 2](symbols-0555.md#sym-554283) · [вариант 3](symbols-0555.md#sym-554703)

Комментарий исходника

```
Destructor
```

<a id="sym-554715"></a>

## FOnlineSubsystemFacebook::FOnlineSubsystemFacebook

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebook.h, строка 39 · prototype

```
FOnlineSubsystemFacebook::FOnlineSubsystemFacebook(FName InInstanceName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554209) · [вариант 2](symbols-0555.md#sym-554702)

<a id="sym-554716"></a>

## FOnlineSubsystemFacebookModule::StartupModule

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 24 · prototype

```
void FOnlineSubsystemFacebookModule::StartupModule()
```

[Разбор связанной реализации](symbols-0555.md#sym-554592)

<a id="sym-554717"></a>

## FOnlineSubsystemFacebookModule::ShutdownModule

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 25 · prototype

```
void FOnlineSubsystemFacebookModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0555.md#sym-554593)

<a id="sym-554718"></a>

## FOnlineSubsystemFacebookModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 26 · function

```
bool FOnlineSubsystemFacebookModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-554719"></a>

## FOnlineSubsystemFacebookModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 30 · function

```
bool FOnlineSubsystemFacebookModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-554720"></a>

## FOnlineSubsystemFacebookModule::FOnlineSubsystemFacebookModule

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 40 · function

```
FOnlineSubsystemFacebookModule::FOnlineSubsystemFacebookModule()
```

AST · строки 40–42

```
40 Инициализирует — : FacebookFactory(NULL)
42 Пустое тело функции.
```

<a id="sym-554721"></a>

## FOnlineSubsystemFacebookModule::~FOnlineSubsystemFacebookModule

Plugins/Online/OnlineSubsystemFacebook/Source/Public/OnlineSubsystemFacebookModule.h, строка 47 · function

```
FOnlineSubsystemFacebookModule::~FOnlineSubsystemFacebookModule()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-554722"></a>

## FGoogleLoginWrapper::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 11 · function

```
bool FGoogleLoginWrapper::Init(const FString & ServerClientId,bool bRequestServerAuthCode)
```

AST · строки 11–57

```
13 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
15   Если (!GoogleLoginInstance)
17     Объявляет — static jmethodID GetGoogleLoginMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "getGoogleLogin", "()Lcom/epicgames/unreal/GoogleLogin;", false);
18     Если (!GetGoogleLoginMethod)
20       Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to find getGoogleLogin in GameActivity class"))
21       Возвращает false
24     Объявляет — auto Instance = NewScopedJavaObject(Env, FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, GetGoogleLoginMethod));
25     Если (Env->ExceptionCheck())
27       Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to get GoogleLogin instance"))
28       Вызывает Env->ExceptionDescribe()
29       Вызывает Env->ExceptionClear()
30       Возвращает false
33     Записывает в GoogleLoginInstance значение Env->NewGlobalRef(*Instance)
35     Записывает в InitMethod значение FJavaWrapper::FindMethod(Env, UE::Jni::Class<UE::Jni::FGoogleLogin>, "Init", "(Ljava/lang/String;Z)Z", false)
36     Вызывает UE_CLOG_ONLINE_IDENTITY(InitMethod == nullptr, Error, TEXT("Failed to find Init in GoogleLogin class"))
37     Записывает в LoginMethod значение FJavaWrapper::FindMethod(Env, UE::Jni::Class<UE::Jni::FGoogleLogin>, "Login", "([Ljava/lang/String;)V", false)
38     Вызывает UE_CLOG_ONLINE_IDENTITY(LoginMethod == nullptr, Error, TEXT("Failed to find Login in GoogleLogin class"))
39     Записывает в LogoutMethod значение FJavaWrapper::FindMethod(Env, UE::Jni::Class<UE::Jni::FGoogleLogin>, "Logout", "()V", false)
40     Вызывает UE_CLOG_ONLINE_IDENTITY(LogoutMethod == nullptr, Error, TEXT("Failed to find Logout in GoogleLogin class"))
43   Объявляет — auto jServerClientId = FJavaHelper::ToJavaString(Env, ServerClientId);
44   Объявляет — jboolean jbRequestServerAuthCode = bRequestServerAuthCode ? JNI_TRUE : JNI_FALSE;
46   Объявляет — bool Ret = FJavaWrapper::CallBooleanMethod(Env, GoogleLoginInstance, InitMethod, *jServerClientId, jbRequestServerAuthCode);
47   Если (Env->ExceptionCheck())
49     Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to call Init method"))
50     Вызывает Env->ExceptionDescribe()
51     Вызывает Env->ExceptionClear()
52     Возвращает false
54   Возвращает Ret
56 Возвращает false
```

<a id="sym-554723"></a>

## FGoogleLoginWrapper::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 59 · function

```
void FGoogleLoginWrapper::Shutdown()
```

AST · строки 59–69

```
61 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
63   Если (GoogleLoginInstance)
65     Вызывает Env->DeleteGlobalRef(GoogleLoginInstance)
68 Записывает в GoogleLoginInstance значение nullptr
```

<a id="sym-554724"></a>

## FGoogleLoginWrapper::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 72 · function

```
bool FGoogleLoginWrapper::Login(const TArray<FString> & InScopeFields)
```

AST · строки 72–98

```
74 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
76   Если (GoogleLoginInstance && LoginMethod)
79     Объявляет — auto ScopeIDArray = NewScopedJavaObject(Env, (jobjectArray)Env->NewObjectArray(InScopeFields.Num(), FJavaWrapper::JavaStringClass, nullptr));
80     Цикл — for (uint32 Param = 0; Param < InScopeFields.Num(); Param++)
82       Объявляет — auto StringValue = FJavaHelper::ToJavaString(Env, InScopeFields[Param]);
83       Вызывает Env->SetObjectArrayElement(*ScopeIDArray, Param, *StringValue)
86     Вызывает FJavaWrapper::CallVoidMethod(Env, GoogleLoginInstance, LoginMethod, *ScopeIDArray)
87     Если (Env->ExceptionCheck())
89       Вызывает Env->ExceptionDescribe()
90       Вызывает Env->ExceptionClear()
91       Возвращает false
93     Возвращает true
96 Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to call Login method in Java GoogleLogin class"))
97 Возвращает false
```

<a id="sym-554725"></a>

## FGoogleLoginWrapper::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 100 · function

```
bool FGoogleLoginWrapper::Logout()
```

AST · строки 100–118

```
102 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
104   Если (GoogleLoginInstance && LogoutMethod)
106     Вызывает FJavaWrapper::CallVoidMethod(Env, GoogleLoginInstance, LogoutMethod)
107     Если (Env->ExceptionCheck())
109       Вызывает Env->ExceptionDescribe()
110       Вызывает Env->ExceptionClear()
111       Возвращает false
113     Возвращает true
116 Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Failed to call Logout method in Java GoogleLogin class"))
117 Возвращает false
```

<a id="sym-554726"></a>

## UE::Jni::FGoogleLogin::nativeLoginSuccess

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 120 · function

```
void JNICALL UE::Jni::FGoogleLogin::nativeLoginSuccess(JNIEnv * jenv,jobject thiz,jstring InUserId,jstring InGivenName,jstring InFamilyName,jstring InDisplayName,jstring InPhotoUrl,jstring InIdToken,jstring InServerAuthCode)
```

Границы Ctags · строки 120–154

```
122 Объявляет — auto UserId = FJavaHelper::FStringFromParam(jenv, InUserId);
123 Объявляет — auto GivenName = FJavaHelper::FStringFromParam(jenv, InGivenName);
124 Объявляет — auto FamilyName = FJavaHelper::FStringFromParam(jenv, InFamilyName);
125 Объявляет — auto DisplayName = FJavaHelper::FStringFromParam(jenv, InDisplayName);
126 Объявляет — auto PhotoUrl = FJavaHelper::FStringFromParam(jenv, InPhotoUrl);
127 Объявляет — auto ServerAuthCode = FJavaHelper::FStringFromParam(jenv, InServerAuthCode);
129 Объявляет — FAuthTokenGoogle AuthToken;
130 Записывает в AuthToken.IdToken значение FJavaHelper::FStringFromParam(jenv, InIdToken)
132 Если (!AuthToken.IdToken.IsEmpty() && AuthToken.IdTokenJWT.Parse(AuthToken.IdToken))
134   Вызывает AuthToken.AddAuthData(AUTH_ATTR_ID_TOKEN, AuthToken.IdToken)
137 Если (!ServerAuthCode.IsEmpty())
139   Вызывает AuthToken.AddAuthData(AUTH_ATTR_AUTHORIZATION_CODE, FString(ServerAuthCode))
142 Объявляет — TSharedRef<FUserOnlineAccountGoogle> User = MakeShared<FUserOnlineAccountGoogle>(MoveTemp(UserId), MoveTemp(GivenName), MoveTemp(FamilyName), MoveTemp(DisplayName), MoveTemp(PhotoUrl), AuthToken);
144 Если (auto SubsystemGoogle = static_cast<FOnlineSubsystemGoogle* const>(IOnlineSubsystem::Get(GOOGLE_SUBSYSTEM)))
146   Вызывает SubsystemGoogle->ExecuteNextTick([SubsystemGoogle, User]() { if (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface())) { IdentityGoogleInt->OnLoginComplete(EGoogleLoginResponse::RESPONSE_OK, User); } })
```

<a id="sym-554727"></a>

## UE::Jni::FGoogleLogin::nativeLoginSuccess::__anona1d0304c0102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 147 · function

```
UE::Jni::FGoogleLogin::nativeLoginSuccess::__anona1d0304c0102()
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [SubsystemGoogle, User]
148 Если (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface()))
150   Вызывает IdentityGoogleInt->OnLoginComplete(EGoogleLoginResponse::RESPONSE_OK, User)
```

<a id="sym-554728"></a>

## UE::Jni::FGoogleLogin::nativeLoginFailed

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 156 · function

```
void JNICALL UE::Jni::FGoogleLogin::nativeLoginFailed(JNIEnv * jenv,jobject thiz,jint ResponseCode)
```

Границы Ctags · строки 156–171

```
158 Объявляет — EGoogleLoginResponse LoginResponse = (EGoogleLoginResponse)ResponseCode;
159 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("nativeLoginSuccess Response: %s"), ToString(LoginResponse))
161 Если (auto SubsystemGoogle = static_cast<FOnlineSubsystemGoogle* const>(IOnlineSubsystem::Get(GOOGLE_SUBSYSTEM)))
163   Вызывает SubsystemGoogle->ExecuteNextTick([SubsystemGoogle, LoginResponse]() { if (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface())) { IdentityGoogleInt->OnLoginComplete(LoginResponse, nullptr); } })
```

<a id="sym-554729"></a>

## UE::Jni::FGoogleLogin::nativeLoginFailed::__anona1d0304c0202

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 164 · function

```
UE::Jni::FGoogleLogin::nativeLoginFailed::__anona1d0304c0202()
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [SubsystemGoogle, LoginResponse]
165 Если (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface()))
167   Вызывает IdentityGoogleInt->OnLoginComplete(LoginResponse, nullptr)
```

<a id="sym-554730"></a>

## UE::Jni::FGoogleLogin::nativeLogoutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 173 · function

```
void JNICALL UE::Jni::FGoogleLogin::nativeLogoutComplete(JNIEnv * jenv,jobject thiz,jsize responseCode)
```

Границы Ctags · строки 173–188

```
175 Объявляет — EGoogleLoginResponse LogoutResponse = (EGoogleLoginResponse)responseCode;
176 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("nativeLogoutComplete Response: %s"), ToString(LogoutResponse))
178 Если (auto SubsystemGoogle = static_cast<FOnlineSubsystemGoogle* const>(IOnlineSubsystem::Get(GOOGLE_SUBSYSTEM)))
180   Вызывает SubsystemGoogle->ExecuteNextTick([SubsystemGoogle, LogoutResponse]() { if (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface())) { IdentityGoogleInt->OnLogoutComplete(LogoutResponse); } })
```

<a id="sym-554731"></a>

## UE::Jni::FGoogleLogin::nativeLogoutComplete::__anona1d0304c0302

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.cpp, строка 181 · function

```
UE::Jni::FGoogleLogin::nativeLogoutComplete::__anona1d0304c0302()
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — [SubsystemGoogle, LogoutResponse]
182 Если (FOnlineIdentityGooglePtr IdentityGoogleInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(SubsystemGoogle->GetIdentityInterface()))
184   Вызывает IdentityGoogleInt->OnLogoutComplete(LogoutResponse)
```

<a id="sym-554732"></a>

## FGoogleLoginWrapper::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.h, строка 18 · prototype

```
bool FGoogleLoginWrapper::Init(const FString & ServerClientId,bool bRequestServerAuthCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554722)

<a id="sym-554733"></a>

## FGoogleLoginWrapper::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.h, строка 19 · prototype

```
void FGoogleLoginWrapper::Shutdown()
```

[Разбор связанной реализации](symbols-0555.md#sym-554723)

<a id="sym-554734"></a>

## FGoogleLoginWrapper::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.h, строка 21 · prototype

```
bool FGoogleLoginWrapper::Login(const TArray<FString> & ScopeFields)
```

[Разбор связанной реализации](symbols-0555.md#sym-554724)

<a id="sym-554735"></a>

## FGoogleLoginWrapper::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/GoogleLoginWrapper.h, строка 22 · prototype

```
bool FGoogleLoginWrapper::Logout()
```

[Разбор связанной реализации](symbols-0555.md#sym-554725)

<a id="sym-554736"></a>

## FOnlineExternalUIGoogle::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineExternalUIInterfaceGoogle.cpp, строка 9 · function

```
bool FOnlineExternalUIGoogle::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 9–28

```
11 Объявляет — IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface();
12 Если (FUniqueNetIdPtr UniqueNetId = OnlineIdentity->GetUniquePlayerId(ControllerIndex); UniqueNetId && UniqueNetId->IsValid())
14   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
15   Возвращает true
17 Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
18 Записывает в *DelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateLambda([this, DelegateHandle, Delegate](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString) { FOnlineError Error(bWasSuccessful); Error.SetFromErrorCode(ErrorString); Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error); IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface(); OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle); }))
26 Вызывает OnlineIdentity->Login(ControllerIndex, FOnlineAccountCredentials())
27 Возвращает true
```

<a id="sym-554737"></a>

## FOnlineExternalUIGoogle::ShowLoginUI::__anonb1e030490102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineExternalUIInterfaceGoogle.cpp, строка 19 · function

```
FOnlineExternalUIGoogle::ShowLoginUI::__anonb1e030490102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString)
```

Лямбда AST · строки 19–25

```
18 Захват лямбды — [this, DelegateHandle, Delegate]
20 Объявляет — FOnlineError Error(bWasSuccessful);
21 Вызывает Error.SetFromErrorCode(ErrorString)
22 Вызывает Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error)
23 Объявляет — IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface();
24 Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
```

<a id="sym-554738"></a>

## FOnlineExternalUIGoogle::~FOnlineExternalUIGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineExternalUIInterfaceGoogle.h, строка 33 · function

```
FOnlineExternalUIGoogle::~FOnlineExternalUIGoogle()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-554739"></a>

## FOnlineExternalUIGoogle::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineExternalUIInterfaceGoogle.h, строка 38 · prototype

```
bool FOnlineExternalUIGoogle::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554736)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554740"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 13 · function

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

AST · строки 13–24

```
14 Инициализирует — : FOnlineIdentityGoogleCommon(InSubsystem)
16 Записывает в bAccessTokenAvailableToPlatform значение false
18 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityGoogle::FOnlineIdentityGoogle()"))
21 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("ScopeFields"), ScopeFields, GEngineIni)
23 Вызывает ScopeFields.AddUnique(TEXT(GOOGLE_PERM_PUBLIC_PROFILE))
```

<a id="sym-554741"></a>

## FOnlineIdentityGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 26 · function

```
bool FOnlineIdentityGoogle::Init()
```

AST · строки 26–44

```
28 Если (ensure(GoogleSubsystem))
30   Объявляет — bool bRequestServerAuthCode = ShouldRequestOfflineAccess();
32   Объявляет — FString ServerClientId = GoogleSubsystem->GetServerClientId();
34   Если (ServerClientId.IsEmpty())
36     Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("Init failed: ServerClientId not found in config"))
37     Возвращает false
40   Возвращает GoogleLoginWrapper.Init(ServerClientId, bRequestServerAuthCode)
43 Возвращает false
```

<a id="sym-554742"></a>

## FOnlineIdentityGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 46 · function

```
void FOnlineIdentityGoogle::Shutdown()
```

Передаёт управление GoogleLoginWrapper.Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает GoogleLoginWrapper.Shutdown()
```

<a id="sym-554743"></a>

## FOnlineIdentityGoogle::RemoveUserId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 51 · function

```
FUniqueNetIdPtr FOnlineIdentityGoogle::RemoveUserId(int LocalUserNum)
```

AST · строки 51–66

```
53 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
54 Если (UserId.IsValid())
57   Вызывает UserAccounts.Remove(UserId->ToString())
59 Иначе
61   Записывает в UserId значение FUniqueNetIdGoogle::EmptyId()
64 Вызывает UserIds.Remove(LocalUserNum)
65 Возвращает UserId
```

<a id="sym-554744"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 68 · function

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 68–126

```
70 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Login"))
71 Объявляет — bool bTriggeredLogin = false;
72 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
73 Если (!bPendingOp)
75   Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
76   Если (LoginStatus == ELoginStatus::NotLoggedIn)
78     Записывает в LoginCompletionDelegate значение FOnInternalLoginComplete::CreateLambda( [this, LocalUserNum](EGoogleLoginResponse InResponseCode, TSharedPtr<FUserOnlineAccountGoogle> User) { UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLoginComplete %s"), ToString(InResponseCode)); if (InResponseCode == EGoogleLoginResponse::RESPONSE_OK) { // update/add cached entry for user UserAccounts.Add(User->GetUserId()->ToString(), User.ToSharedRef()); // keep track of user ids for local users UserIds.Add(LocalUserNum, User->GetUserId()); OnLoginAttemptComplete(LocalUserNum, ""); } else { FString ErrorStr; if (InResponseCode == EGoogleLoginResponse::RESPONSE_CANCELED) { ErrorStr = LOGIN_CANCELLED; } else { ErrorStr = FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode)); } OnLoginAttemptComplete(LocalUserNum, ErrorStr); } })
106     Записывает в bTriggeredLogin значение GoogleLoginWrapper.Login(ScopeFields)
107     Если (!bTriggeredLogin)
109       Вызывает OnLoginComplete(EGoogleLoginResponse::RESPONSE_ERROR, nullptr)
110       Возвращает false
113   Иначе
115     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *GetUniquePlayerId(LocalUserNum), TEXT("Already logged in"))
118 Иначе
120   Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Login Operation already in progress!"))
121   Объявляет — FString ErrorStr = FString::Printf(TEXT("Operation already in progress"));
122   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
125 Возвращает bTriggeredLogin
```

<a id="sym-554745"></a>

## FOnlineIdentityGoogle::Login::__anon237e2b810102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 80 · function

```
FOnlineIdentityGoogle::Login::__anon237e2b810102(EGoogleLoginResponse InResponseCode, TSharedPtr<FUserOnlineAccountGoogle> User)
```

Лямбда AST · строки 80–104

```
79 Захват лямбды — [this, LocalUserNum]
81 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLoginComplete %s"), ToString(InResponseCode))
82 Если (InResponseCode == EGoogleLoginResponse::RESPONSE_OK)
85   Вызывает UserAccounts.Add(User->GetUserId()->ToString(), User.ToSharedRef())
87   Вызывает UserIds.Add(LocalUserNum, User->GetUserId())
89   Вызывает OnLoginAttemptComplete(LocalUserNum, "")
91 Иначе
93   Объявляет — FString ErrorStr;
94   Если (InResponseCode == EGoogleLoginResponse::RESPONSE_CANCELED)
96     Записывает в ErrorStr значение LOGIN_CANCELLED
98   Иначе
100     Записывает в ErrorStr значение FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode))
102   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-554746"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 128 · function

```
void FOnlineIdentityGoogle::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

AST · строки 128–159

```
130 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
132   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Google login was successful."))
133   Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
134   Вызывает check(UserId.IsValid())
136   Вызывает GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, FString()); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId); })
142 Иначе
144   Записывает в LogoutCompletionDelegate значение FOnInternalLogoutComplete::CreateLambda( [this, LocalUserNum, ErrorStr](EGoogleLoginResponse InResponseCode) { UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google login failed: %s"), *ErrorStr); FUniqueNetIdPtr UserId = RemoveUserId(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, ErrorStr); })
154   Если (!GoogleLoginWrapper.Logout())
156     Вызывает OnLogoutComplete(EGoogleLoginResponse::RESPONSE_ERROR)
```

<a id="sym-554747"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anon237e2b810202

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 137 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anon237e2b810202()
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [this, UserId, LocalUserNum]
138 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, FString())
139 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId)
```

<a id="sym-554748"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anon237e2b810302

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 146 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anon237e2b810302(EGoogleLoginResponse InResponseCode)
```

Лямбда AST · строки 146–152

```
145 Захват лямбды — [this, LocalUserNum, ErrorStr]
147 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google login failed: %s"), *ErrorStr)
149 Объявляет — FUniqueNetIdPtr UserId = RemoveUserId(LocalUserNum);
151 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, ErrorStr)
```

<a id="sym-554749"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 161 · function

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

AST · строки 161–210

```
163 Объявляет — bool bTriggeredLogout = false;
164 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
165 Если (!bPendingOp)
167   Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
168   Если (LoginStatus == ELoginStatus::LoggedIn)
170     Записывает в LogoutCompletionDelegate значение FOnInternalLogoutComplete::CreateLambda( [this, LocalUserNum](EGoogleLoginResponse InResponseCode) { UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode)); FUniqueNetIdPtr UserId = RemoveUserId(LocalUserNum); GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); }); })
183     Записывает в bTriggeredLogout значение GoogleLoginWrapper.Logout()
184     Если (!bTriggeredLogout)
186       Вызывает OnLogoutComplete(EGoogleLoginResponse::RESPONSE_ERROR)
187       Возвращает false
190   Иначе
192     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
195 Иначе
197   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentityGoogle::Logout - Operation already in progress"))
200 Если (!bTriggeredLogout)
202   Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Logout didn't trigger logout"))
203   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, false); })
209 Возвращает bTriggeredLogout
```

<a id="sym-554750"></a>

## FOnlineIdentityGoogle::Logout::__anon237e2b810402

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 172 · function

```
FOnlineIdentityGoogle::Logout::__anon237e2b810402(EGoogleLoginResponse InResponseCode)
```

Лямбда AST · строки 172–181

```
171 Захват лямбды — [this, LocalUserNum]
173 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode))
174 Объявляет — FUniqueNetIdPtr UserId = RemoveUserId(LocalUserNum);
176 Вызывает GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); })
```

<a id="sym-554751"></a>

## FOnlineIdentityGoogle::Logout::__anon237e2b810402::__anon237e2b810502

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 177 · function

```
FOnlineIdentityGoogle::Logout::__anon237e2b810402::__anon237e2b810502()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this, UserId, LocalUserNum]
178 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
179 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-554752"></a>

## FOnlineIdentityGoogle::Logout::__anon237e2b810602

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 204 · function

```
FOnlineIdentityGoogle::Logout::__anon237e2b810602()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this, LocalUserNum]
205 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-554753"></a>

## FOnlineIdentityGoogle::OnLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 212 · function

```
void FOnlineIdentityGoogle::OnLoginComplete(EGoogleLoginResponse InResponseCode,const TSharedPtr<FUserOnlineAccountGoogle> & User)
```

AST · строки 212–218

```
214 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnLoginComplete %s"), ToString(InResponseCode))
215 Вызывает ensure(LoginCompletionDelegate.IsBound())
216 Вызывает LoginCompletionDelegate.ExecuteIfBound(InResponseCode, User)
217 Вызывает LoginCompletionDelegate.Unbind()
```

<a id="sym-554754"></a>

## FOnlineIdentityGoogle::OnLogoutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.cpp, строка 220 · function

```
void FOnlineIdentityGoogle::OnLogoutComplete(EGoogleLoginResponse InResponseCode)
```

AST · строки 220–226

```
222 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnLogoutComplete %s"), ToString(InResponseCode))
223 Вызывает ensure(LogoutCompletionDelegate.IsBound())
224 Вызывает LogoutCompletionDelegate.ExecuteIfBound(InResponseCode)
225 Вызывает LogoutCompletionDelegate.Unbind()
```

<a id="sym-554755"></a>

## ToString

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 27 · function

```
const TCHAR * ToString(EGoogleLoginResponse Response)
```

AST · строки 27–42

```
29 Выбор ветви — switch (Response)
31   Ветка EGoogleLoginResponse::RESPONSE_OK
32     Возвращает TEXT("RESPONSE_OK")
33   Ветка EGoogleLoginResponse::RESPONSE_CANCELED
34     Возвращает TEXT("RESPONSE_CANCELED")
35   Ветка EGoogleLoginResponse::RESPONSE_ERROR
36     Возвращает TEXT("RESPONSE_ERROR")
37   Ветка EGoogleLoginResponse::RESPONSE_DEVELOPER_ERROR
38     Возвращает TEXT("RESPONSE_DEVELOPER_ERROR")
41 Возвращает TEXT("")
```

<a id="sym-554756"></a>

## FUserOnlineAccountGoogle::FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 49 · function

```
FUserOnlineAccountGoogle::FUserOnlineAccountGoogle()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-554757"></a>

## FUserOnlineAccountGoogle::FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 53 · function

```
FUserOnlineAccountGoogle::FUserOnlineAccountGoogle(FString && InUserId,FString && InGivenName,FString && InFamilyName,FString && InDisplayName,FString && InPicture,const FAuthTokenGoogle & InAuthToken)
```

AST · строки 53–72

```
59 Инициализирует — : FUserOnlineAccountGoogleCommon(InUserId, InAuthToken)
61 Записывает в RealName значение InDisplayName
62 Записывает в FirstName значение InGivenName
63 Записывает в LastName значение InFamilyName
64 Вызывает SetAccountData(TEXT("sub"), MoveTemp(InUserId))
65 Вызывает SetAccountData(TEXT("given_name"), MoveTemp(InGivenName))
66 Вызывает SetAccountData(TEXT("family_name"), MoveTemp(InFamilyName))
67 Вызывает SetAccountData(TEXT("name"), MoveTemp(InDisplayName))
68 Если (!InPicture.IsEmpty())
70   Вызывает SetAccountData(TEXT("picture"), MoveTemp(InPicture))
```

<a id="sym-554758"></a>

## FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 74 · function

```
FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-554759"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 89 · prototype

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554744) · [вариант 2](symbols-0555.md#sym-554797) · [вариант 3](symbols-0556.md#sym-555002)

<a id="sym-554760"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 90 · prototype

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554749) · [вариант 2](symbols-0555.md#sym-554806) · [вариант 3](symbols-0556.md#sym-555019)

<a id="sym-554761"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 94 · prototype

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554740) · [вариант 2](symbols-0555.md#sym-554792) · [вариант 3](symbols-0555.md#sym-555000)

<a id="sym-554762"></a>

## FOnlineIdentityGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 101 · prototype

```
bool FOnlineIdentityGoogle::Init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554741) · [вариант 2](symbols-0555.md#sym-554794)

Комментарий исходника

```
Initialize the interface

@return true if successful, false if there was an issue
```

<a id="sym-554763"></a>

## FOnlineIdentityGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 107 · prototype

```
void FOnlineIdentityGoogle::Shutdown()
```

[Разбор связанной реализации](symbols-0555.md#sym-554742)

Комментарий исходника

```
Shuts down the interface
```

<a id="sym-554764"></a>

## FOnlineIdentityGoogle::~FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 112 · function

```
FOnlineIdentityGoogle::~FOnlineIdentityGoogle()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-554765"></a>

## FOnlineIdentityGoogle::OnLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 122 · prototype

```
void FOnlineIdentityGoogle::OnLoginComplete(EGoogleLoginResponse InResponseCode,const TSharedPtr<FUserOnlineAccountGoogle> & User)
```

[Разбор связанной реализации](symbols-0555.md#sym-554753)

Комментарий исходника

```
Generic handler for the Java SDK login callback
```

<a id="sym-554766"></a>

## FOnlineIdentityGoogle::OnLogoutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 124 · prototype

```
void FOnlineIdentityGoogle::OnLogoutComplete(EGoogleLoginResponse InResponseCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554754)

Комментарий исходника

```
Generic handler for the Java SDK logout callback
```

<a id="sym-554767"></a>

## FOnlineIdentityGoogle::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 134 · prototype

```
FOnlineIdentityGoogle::DECLARE_DELEGATE_TwoParams(FOnInternalLoginComplete,EGoogleLoginResponse,TSharedPtr<FUserOnlineAccountGoogle>)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLoginComplete,EGoogleLoginResponse,TSharedPtr<FUserOnlineAccountGoogle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-554768"></a>

## FOnlineIdentityGoogle::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 137 · prototype

```
FOnlineIdentityGoogle::DECLARE_DELEGATE_OneParam(FOnInternalLogoutComplete,EGoogleLoginResponse)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLogoutComplete,EGoogleLoginResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554769"></a>

## FOnlineIdentityGoogle::RemoveUserId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineIdentityGoogle.h, строка 140 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGoogle::RemoveUserId(int LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554743)

<a id="sym-554770"></a>

## UE::Jni::FGoogleLogin::nativeLoginSuccess

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineJniGoogleLogin.h, строка 15 · prototype

```
void JNICALL UE::Jni::FGoogleLogin::nativeLoginSuccess(JNIEnv * env,jobject thiz,jstring InUserId,jstring InGivenName,jstring InFamilyName,jstring InDisplayName,jstring InPhotoUrl,jstring InIdToken,jstring InServerAuthCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554726)

<a id="sym-554771"></a>

## UE::Jni::FGoogleLogin::nativeLoginFailed

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineJniGoogleLogin.h, строка 16 · prototype

```
void JNICALL UE::Jni::FGoogleLogin::nativeLoginFailed(JNIEnv * env,jobject thiz,jint ResponseCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554728)

<a id="sym-554772"></a>

## UE::Jni::FGoogleLogin::nativeLogoutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineJniGoogleLogin.h, строка 17 · prototype

```
void JNICALL UE::Jni::FGoogleLogin::nativeLogoutComplete(JNIEnv * env,jobject thiz,jsize responseCode)
```

[Разбор связанной реализации](symbols-0555.md#sym-554730)

<a id="sym-554773"></a>

## FOnlineSubsystemGoogle::FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineSubsystemGoogle.cpp, строка 10 · function

```
FOnlineSubsystemGoogle::FOnlineSubsystemGoogle(FName InInstanceName)
```

AST · строки 10–16

```
11 Инициализирует — : FOnlineSubsystemGoogleCommon(InInstanceName)
13 Записывает в bPlatformRequiresClientId значение false
14 Записывает в bPlatformAllowsClientIdOverride значение false
15 Записывает в bPlatformRequiresServerClientId значение true
```

<a id="sym-554774"></a>

## FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineSubsystemGoogle.cpp, строка 18 · function

```
FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-554775"></a>

## FOnlineSubsystemGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineSubsystemGoogle.cpp, строка 22 · function

```
bool FOnlineSubsystemGoogle::Init()
```

AST · строки 22–37

```
24 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemGoogle::Init()"))
25 Если (FOnlineSubsystemGoogleCommon::Init())
27   Объявляет — FOnlineIdentityGooglePtr TempPtr = MakeShareable(new FOnlineIdentityGoogle(this));
28   Если (TempPtr->Init())
30     Записывает в GoogleIdentity значение TempPtr
33   Записывает в GoogleExternalUI значение MakeShareable(new FOnlineExternalUIGoogle(this))
36 Возвращает GoogleIdentity.IsValid() && GoogleExternalUI.IsValid()
```

<a id="sym-554776"></a>

## FOnlineSubsystemGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Android/OnlineSubsystemGoogle.cpp, строка 39 · function

```
bool FOnlineSubsystemGoogle::Shutdown()
```

AST · строки 39–49

```
41 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemGoogle::Shutdown()"))
43 Если (auto Identity = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleIdentity))
45   Вызывает Identity->Shutdown()
48 Возвращает FOnlineSubsystemGoogleCommon::Shutdown()
```

<a id="sym-554777"></a>

## GetAuthTokenFromSignInResult

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 12 · function

```
bool GetAuthTokenFromSignInResult(GIDGoogleUser * User,NSString * ServerAuthCode,FAuthTokenGoogle & OutAuthToken)
```

AST · строки 12–48

```
14 Объявляет — bool bSuccess = false;
16 Записывает в OutAuthToken.AccessToken значение User.accessToken.tokenString
17 Если (!OutAuthToken.AccessToken.IsEmpty())
19   Записывает в OutAuthToken.IdToken значение User.idToken.tokenString
20   Если (!OutAuthToken.IdToken.IsEmpty() && OutAuthToken.IdTokenJWT.Parse(OutAuthToken.IdToken))
22     Записывает в OutAuthToken.TokenType значение TEXT("Bearer")
23     Записывает в OutAuthToken.ExpiresIn значение 3600.0
24     Записывает в OutAuthToken.RefreshToken значение User.refreshToken.tokenString
26     Вызывает OutAuthToken.AddAuthData(AUTH_ATTR_REFRESH_TOKEN, OutAuthToken.RefreshToken)
27     Вызывает OutAuthToken.AddAuthData(TEXT("access_token"), OutAuthToken.AccessToken)
28     Вызывает OutAuthToken.AddAuthData(AUTH_ATTR_ID_TOKEN, OutAuthToken.IdToken)
29     Если (ServerAuthCode)
31       Вызывает OutAuthToken.AddAuthData(AUTH_ATTR_AUTHORIZATION_CODE, FString(ServerAuthCode))
33     Записывает в OutAuthToken.AuthType значение EGoogleAuthTokenType::AccessToken
34     Записывает в OutAuthToken.ExpiresInUTC значение FDateTime::UtcNow() + FTimespan(OutAuthToken.ExpiresIn * ETimespan::TicksPerSecond)
35     Записывает в bSuccess значение true
37   Иначе
39     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("GetAuthTokenFromGoogleUser: Failed to parse id token"))
42 Иначе
44   Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("GetAuthTokenFromGoogleUser: Access token missing"))
47 Возвращает bSuccess
```

<a id="sym-554778"></a>

## dispatch_get_main_queue

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 56 · prototype

```
dispatch_async (,^{ [GIDSignIn.sharedInstance restorePreviousSignInWithCompletion:^(GIDGoogleUser* User, NSError* Error) { UE_CLOG_ONLINE_IDENTITY(User != nil, Display, TEXT("Restored previous sign in")); [self PrintAuthStatus]; }]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-554779"></a>

## Add

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 70 · prototype

```
_OnSignInComplete. Add(Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-554780"></a>

## Add

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 76 · prototype

```
_OnSignOutComplete. Add(Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-554781"></a>

## dispatch_get_main_queue

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 95 · prototype

```
dispatch_async (,^{ GIDGoogleUser* User = [GIDSignIn.sharedInstance currentUser]; if (User == nil || !bAttemptSilentSignIn) { [self ShowLoginUI: InScopes]; } else { NSMutableArray *MissingScopes = [NSMutableArray arrayWithArray:InScopes]; [MissingScopes removeObjectsInArray: User.grantedScopes]; if (MissingScopes.count == 0) { [User refreshTokensIfNeededWithCompletion: ^(GIDGoogleUser* SignedInUser, NSError* Error) { if (Error != nil) { [self ShowLoginUI: InScopes]; } else { [self DidSignIn: SignedInUser withServerAuthCode: nil withError: nil]; } }]; } else { [User addScopes: MissingScopes presentingViewController: (UIViewController*)[IOSAppDelegate GetDelegate].IOSController completion: ^(GIDSignInResult* Result, NSError* Error) { [self DidSignIn: Result.user withServerAuthCode: Result.serverAuthCode withError: Error]; }]; } } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-554782"></a>

## dispatch_get_main_queue

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.cpp, строка 138 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-554783"></a>

## ToString

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.h, строка 24 · function

```
const TCHAR * ToString(EGoogleLoginResponse Response)
```

AST · строки 24–41

```
26 Выбор ветви — switch (Response)
28   Ветка EGoogleLoginResponse::RESPONSE_OK
29     Возвращает TEXT("RESPONSE_OK")
30   Ветка EGoogleLoginResponse::RESPONSE_NOAUTH
31     Возвращает TEXT("RESPONSE_NOAUTH")
32   Ветка EGoogleLoginResponse::RESPONSE_CANCELED
33     Возвращает TEXT("RESPONSE_CANCELED")
34   Ветка EGoogleLoginResponse::RESPONSE_ERROR
35     Возвращает TEXT("RESPONSE_ERROR")
36   Ветка default
37     Выходит из ближайшего цикла или switch — break;
40 Возвращает TEXT("")
```

<a id="sym-554784"></a>

## FGoogleSignInData::ToDebugString

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.h, строка 47 · function

```
FString FGoogleSignInData::ToDebugString() const
```

AST · строки 47–53

```
49 Возвращает FString::Printf(TEXT("Response: %s Valid: %d Error: %s"), ToString(Response), AuthToken.IsValid(), *ErrorStr)
```

<a id="sym-554785"></a>

## FGoogleSignOutData::ToDebugString

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.h, строка 66 · function

```
FString FGoogleSignOutData::ToDebugString() const
```

AST · строки 66–71

```
68 Возвращает FString::Printf(TEXT("Response: %s Error: %s"), ToString(Response), *ErrorStr)
```

<a id="sym-554786"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.h, строка 84 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGoogleSignInComplete,const FGoogleSignInData &)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGoogleSignInComplete,const FGoogleSignInData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554787"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/GoogleHelper.h, строка 92 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGoogleSignOutComplete,const FGoogleSignOutData &)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGoogleSignOutComplete,const FGoogleSignOutData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554788"></a>

## FOnlineExternalUIGoogleIOS::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineExternalUIInterfaceGoogleIOS.cpp, строка 9 · function

```
bool FOnlineExternalUIGoogleIOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 9–32

```
11 Объявляет — IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface();
13 Если (FUniqueNetIdPtr UniqueNetId = OnlineIdentity->GetUniquePlayerId(ControllerIndex); UniqueNetId && UniqueNetId->IsValid())
15   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
16   Возвращает true
19 Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
20 Записывает в *DelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateLambda([this, DelegateHandle, Delegate](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString) { FOnlineError Error(bWasSuccessful); Error.SetFromErrorCode(ErrorString); Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error); IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface(); OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle); }))
30 Вызывает OnlineIdentity->Login(ControllerIndex, FOnlineAccountCredentials())
31 Возвращает true
```

<a id="sym-554789"></a>

## FOnlineExternalUIGoogleIOS::ShowLoginUI::__anona7f08dbe0102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineExternalUIInterfaceGoogleIOS.cpp, строка 21 · function

```
FOnlineExternalUIGoogleIOS::ShowLoginUI::__anona7f08dbe0102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString)
```

Лямбда AST · строки 21–29

```
20 Захват лямбды — [this, DelegateHandle, Delegate]
22 Объявляет — FOnlineError Error(bWasSuccessful);
23 Вызывает Error.SetFromErrorCode(ErrorString)
25 Вызывает Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error)
27 Объявляет — IOnlineIdentityPtr OnlineIdentity = GoogleSubsystem->GetIdentityInterface();
28 Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
```

<a id="sym-554790"></a>

## FOnlineExternalUIGoogleIOS::~FOnlineExternalUIGoogleIOS

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineExternalUIInterfaceGoogleIOS.h, строка 33 · function

```
FOnlineExternalUIGoogleIOS::~FOnlineExternalUIGoogleIOS()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-554791"></a>

## FOnlineExternalUIGoogleIOS::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineExternalUIInterfaceGoogleIOS.h, строка 38 · prototype

```
bool FOnlineExternalUIGoogleIOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554788)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554792"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 15 · function

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

AST · строки 15–25

```
16 Инициализирует — : FOnlineIdentityGoogleCommon(InSubsystem) , bAllowSilentSignIn(false)
19 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("bAllowedSilentSignIn"), bAllowSilentSignIn, GEngineIni)
22 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("ScopeFields"), ScopeFields, GEngineIni)
24 Вызывает ScopeFields.AddUnique(TEXT(GOOGLE_PERM_PUBLIC_PROFILE))
```

<a id="sym-554793"></a>

## FOnlineIdentityGoogle::~FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 27 · function

```
FOnlineIdentityGoogle::~FOnlineIdentityGoogle()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-554794"></a>

## FOnlineIdentityGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 31 · function

```
bool FOnlineIdentityGoogle::Init()
```

AST с фрагментами · строки 31–50

```
33 Если (ShouldRequestOfflineAccess())
35   Объявляет — NSString *ServerClientId = [[NSBundle mainBundle] objectForInfoDictionaryKey:@"GIDServerClientID"]; UE_CLOG_ONLINE_IDENTITY([ServerClientId length] == 0, Warning, TEXT("ServerClientId not found in config. Server Auth Code won't be requested"));
39 Операция — GoogleHelper
41 Объявляет — FOnGoogleSignInCompleteDelegate OnSignInDelegate;
42 Вызывает OnSignInDelegate.BindRaw(this, &FOnlineIdentityGoogle::OnSignInComplete)
43 Фрагмент с неоднозначным синтаксисом — [GoogleHelper AddOnGoogleSignInComplete: OnSignInDelegate]
43 Операция — ;
45 Объявляет — FOnGoogleSignOutCompleteDelegate OnSignOutDelegate;
46 Вызывает OnSignOutDelegate.BindRaw(this, &FOnlineIdentityGoogle::OnSignOutComplete)
47 Фрагмент с неоднозначным синтаксисом — [GoogleHelper AddOnGoogleSignOutComplete: OnSignOutDelegate]
47 Операция — ;
49 Возвращает true
```

<a id="sym-554795"></a>

## FOnlineIdentityGoogle::OnSignInComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 52 · function

```
void FOnlineIdentityGoogle::OnSignInComplete(const FGoogleSignInData & InSignInData)
```

AST · строки 52–61

```
54 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnSignInComplete %s"), ToString(InSignInData.Response))
56 Если (LoginCompletionDelegate.IsBound())
58   Вызывает LoginCompletionDelegate.ExecuteIfBound(InSignInData.Response, InSignInData.AuthToken)
59   Вызывает LoginCompletionDelegate.Unbind()
```

<a id="sym-554796"></a>

## FOnlineIdentityGoogle::OnSignOutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 63 · function

```
void FOnlineIdentityGoogle::OnSignOutComplete(const FGoogleSignOutData & InSignOutData)
```

AST · строки 63–69

```
65 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("OnSignOutComplete %s"), ToString(InSignOutData.Response))
66 Вызывает ensure(LogoutCompletionDelegate.IsBound())
67 Вызывает LogoutCompletionDelegate.ExecuteIfBound(InSignOutData.Response)
68 Вызывает LogoutCompletionDelegate.Unbind()
```

<a id="sym-554797"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 71 · function

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST с фрагментами · строки 71–140

```
73 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Login"))
75 Объявляет — bool bTriggeredLogin = false;
76 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
77 Если (!bPendingOp)
79   Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
80   Если (LoginStatus == ELoginStatus::NotLoggedIn)
82     Объявляет — PendingLoginRequestCb PendingLoginFn = [this, LocalUserNum](bool bWasSuccessful) { if (bWasSuccessful) { NSMutableArray* Permissions = [[NSMutableArray alloc] initWithCapacity:ScopeFields.Num()]; for (int32 ScopeIdx = 0; ScopeIdx < ScopeFields.Num(); ScopeIdx++) { NSString* ScopeStr = [NSString stringWithFString:ScopeFields[ScopeIdx]]; [Permissions addObject: ScopeStr]; } LoginCompletionDelegate = FOnInternalLoginComplete::CreateLambda([this, LocalUserNum](EGoogleLoginResponse InResponseCode, const FAuthTokenGoogle& InAccessToken) { if (InResponseCode == EGoogleLoginResponse::RESPONSE_OK) { Login(LocalUserNum, InAccessToken, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnAccessTokenLoginComplete)); } else { FString ErrorStr; if (InResponseCode == EGoogleLoginResponse::RESPONSE_CANCELED) { ErrorStr = LOGIN_CANCELLED; } else { ErrorStr = FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode)); } OnLoginAttemptComplete(LocalUserNum, ErrorStr); } }); [GoogleHelper Login: Permissions attemptSilentSignIn: bAllowSilentSignIn]; } else { const FString ErrorStr = TEXT("Error retrieving discovery service"); OnLoginAttemptComplete(LocalUserNum, ErrorStr); } };
124     Записывает в bTriggeredLogin значение true
125     Вызывает RetrieveDiscoveryDocument(MoveTemp(PendingLoginFn))
127   Иначе
129     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *GetUniquePlayerId(LocalUserNum), TEXT("Already logged in"))
132 Иначе
134   Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Login Operation already in progress!"))
135   Объявляет — FString ErrorStr = FString::Printf(TEXT("Operation already in progress"));
136   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
139 Возвращает bTriggeredLogin
```

<a id="sym-554798"></a>

## FOnlineIdentityGoogle::Login::__anona88617eb0102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 83 · function

```
FOnlineIdentityGoogle::Login::__anona88617eb0102(bool bWasSuccessful)
```

Лямбда AST с фрагментами · строки 83–122

```
82 Захват лямбды — [this, LocalUserNum]
84 Если (bWasSuccessful)
86   Объявляет — NSMutableArray* Permissions = [[NSMutableArray alloc] initWithCapacity:ScopeFields.Num()];
87   Цикл — for (int32 ScopeIdx = 0; ScopeIdx < ScopeFields.Num(); ScopeIdx++)
89     Объявляет — NSString* ScopeStr = [NSString stringWithFString:ScopeFields[ScopeIdx]]; [Permissions addObject: ScopeStr];
93   Записывает в LoginCompletionDelegate значение FOnInternalLoginComplete::CreateLambda([this, LocalUserNum](EGoogleLoginResponse InResponseCode, const FAuthTokenGoogle& InAccessToken) { if (InResponseCode == EGoogleLoginResponse::RESPONSE_OK) { Login(LocalUserNum, InAccessToken, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnAccessTokenLoginComplete)); } else { FString ErrorStr; if (InResponseCode == EGoogleLoginResponse::RESPONSE_CANCELED) { ErrorStr = LOGIN_CANCELLED; } else { ErrorStr = FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode)); } OnLoginAttemptComplete(LocalUserNum, ErrorStr); } })
115   Фрагмент с неоднозначным синтаксисом — [GoogleHelper Login: Permissions attemptSilentSignIn: bAllowSilentSignIn]
115   Операция — ;
117 Иначе
119   Объявляет — const FString ErrorStr = TEXT("Error retrieving discovery service");
120   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-554799"></a>

## FOnlineIdentityGoogle::Login::__anona88617eb0102::__anona88617eb0202

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 94 · function

```
FOnlineIdentityGoogle::Login::__anona88617eb0102::__anona88617eb0202(EGoogleLoginResponse InResponseCode, const FAuthTokenGoogle& InAccessToken)
```

Лямбда AST · строки 94–113

```
93 Захват лямбды — [this, LocalUserNum]
95 Если (InResponseCode == EGoogleLoginResponse::RESPONSE_OK)
97   Вызывает Login(LocalUserNum, InAccessToken, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnAccessTokenLoginComplete))
99 Иначе
101   Объявляет — FString ErrorStr;
102   Если (InResponseCode == EGoogleLoginResponse::RESPONSE_CANCELED)
104     Записывает в ErrorStr значение LOGIN_CANCELLED
106   Иначе
108     Записывает в ErrorStr значение FString::Printf(TEXT("Login failure %s"), ToString(InResponseCode))
111   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-554800"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 142 · function

```
void FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FAuthTokenGoogle & InToken,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

AST · строки 142–157

```
144 Объявляет — FOnProfileRequestComplete ProfileCompletionDelegate = FOnProfileRequestComplete::CreateLambda([this, InCompletionDelegate](int32 ProfileLocalUserNum, bool bWasSuccessful, const FString& ErrorStr) { if (bWasSuccessful) { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *GetUniquePlayerId(ProfileLocalUserNum), ErrorStr); } else { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr); } });
156 Вызывает ProfileRequest(LocalUserNum, InToken, ProfileCompletionDelegate)
```

<a id="sym-554801"></a>

## FOnlineIdentityGoogle::Login::__anona88617eb0302

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 145 · function

```
FOnlineIdentityGoogle::Login::__anona88617eb0302(int32 ProfileLocalUserNum, bool bWasSuccessful, const FString& ErrorStr)
```

Лямбда AST · строки 145–154

```
144 Захват лямбды — [this, InCompletionDelegate]
146 Если (bWasSuccessful)
148   Вызывает InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *GetUniquePlayerId(ProfileLocalUserNum), ErrorStr)
150 Иначе
152   Вызывает InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
```

<a id="sym-554802"></a>

## FOnlineIdentityGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 159 · function

```
void FOnlineIdentityGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UniqueId,const FString & Error)
```

Передаёт управление OnLoginAttemptComplete с аргументами LocalUserNum, Error. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает OnLoginAttemptComplete(LocalUserNum, Error)
```

<a id="sym-554803"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 164 · function

```
void FOnlineIdentityGoogle::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

AST · строки 164–186

```
166 Объявляет — const FString ErrorStrCopy(ErrorStr);
167 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
169   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Google login was successful"))
170   Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
171   Вызывает check(UserId.IsValid())
173   Вызывает GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum, ErrorStrCopy]() { TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId); })
179 Иначе
181   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum, ErrorStrCopy]() { TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStrCopy); })
```

<a id="sym-554804"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anona88617eb0402

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 174 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anona88617eb0402()
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [this, UserId, LocalUserNum, ErrorStrCopy]
175 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy)
176 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId)
```

<a id="sym-554805"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anona88617eb0502

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 182 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anona88617eb0502()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this, LocalUserNum, ErrorStrCopy]
183 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStrCopy)
```

<a id="sym-554806"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 188 · function

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

AST с фрагментами · строки 188–244

```
190 Объявляет — bool bTriggeredLogout = false;
192 Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatus(LocalUserNum);
193 Объявляет — bool bPendingOp = LoginCompletionDelegate.IsBound() || LogoutCompletionDelegate.IsBound();
194 Если (!bPendingOp)
196   Если (LoginStatus == ELoginStatus::LoggedIn)
198     Записывает в LogoutCompletionDelegate значение FOnInternalLogoutComplete::CreateLambda([this, LocalUserNum](EGoogleLoginResponse InResponseCode) { UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode)); FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum); if (UserId.IsValid()) { // remove cached user account UserAccounts.Remove(UserId->ToString()); } else { UserId = FUniqueNetIdGoogle::EmptyId(); } // remove cached user id UserIds.Remove(LocalUserNum); GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); }); })
221     Записывает в bTriggeredLogout значение true
222     Фрагмент с неоднозначным синтаксисом — [GoogleHelper Logout]
222     Операция — ;
224   Иначе
226     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
229 Иначе
231   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentityGoogle::Logout - Operation already in progress"))
234 Если (!bTriggeredLogout)
236   Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnlineIdentityGoogle::Logout didn't trigger logout"))
237   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, false); })
243 Возвращает bTriggeredLogout
```

<a id="sym-554807"></a>

## FOnlineIdentityGoogle::Logout::__anona88617eb0602

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 199 · function

```
FOnlineIdentityGoogle::Logout::__anona88617eb0602(EGoogleLoginResponse InResponseCode)
```

Лямбда AST · строки 199–219

```
198 Захват лямбды — [this, LocalUserNum]
200 Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("FOnInternalLogoutComplete %s"), ToString(InResponseCode))
201 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
202 Если (UserId.IsValid())
205   Вызывает UserAccounts.Remove(UserId->ToString())
207 Иначе
209   Записывает в UserId значение FUniqueNetIdGoogle::EmptyId()
212 Вызывает UserIds.Remove(LocalUserNum)
214 Вызывает GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); })
```

<a id="sym-554808"></a>

## FOnlineIdentityGoogle::Logout::__anona88617eb0602::__anona88617eb0702

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 215 · function

```
FOnlineIdentityGoogle::Logout::__anona88617eb0602::__anona88617eb0702()
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [this, UserId, LocalUserNum]
216 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
217 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-554809"></a>

## FOnlineIdentityGoogle::Logout::__anona88617eb0802

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.cpp, строка 238 · function

```
FOnlineIdentityGoogle::Logout::__anona88617eb0802()
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [this, LocalUserNum]
239 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-554810"></a>

## FUserOnlineAccountGoogle::FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 22 · function

```
FUserOnlineAccountGoogle::FUserOnlineAccountGoogle(const FString & InUserId=FString (),const FAuthTokenGoogle & InAuthToken=FAuthTokenGoogle ())
```

AST · строки 22–25

```
23 Инициализирует — : FUserOnlineAccountGoogleCommon(InUserId, InAuthToken)
24 Пустое тело функции.
```

<a id="sym-554811"></a>

## FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 27 · function

```
FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-554812"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 42 · prototype

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554744) · [вариант 2](symbols-0555.md#sym-554797) · [вариант 3](symbols-0556.md#sym-555002)

<a id="sym-554813"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 43 · prototype

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554749) · [вариант 2](symbols-0555.md#sym-554806) · [вариант 3](symbols-0556.md#sym-555019)

<a id="sym-554814"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 47 · prototype

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554740) · [вариант 2](symbols-0555.md#sym-554792) · [вариант 3](symbols-0555.md#sym-555000)

<a id="sym-554815"></a>

## FOnlineIdentityGoogle::~FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 52 · prototype

```
FOnlineIdentityGoogle::~FOnlineIdentityGoogle()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554764) · [вариант 2](symbols-0555.md#sym-554793) · [вариант 3](symbols-0556.md#sym-555033)

Комментарий исходника

```
Destructor
```

<a id="sym-554816"></a>

## FOnlineIdentityGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 54 · prototype

```
bool FOnlineIdentityGoogle::Init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554741) · [вариант 2](symbols-0555.md#sym-554794)

<a id="sym-554817"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 68 · prototype

```
void FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FAuthTokenGoogle & InToken,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554800) · [вариант 2](symbols-0556.md#sym-555005)

Комментарий исходника

```
Login with an existing token

@param LocalUserNum id of the local user initiating the request
@param InToken exchange or refresh token already received from Google
@param InCompletionDelegate delegate to fire when operation completes
```

<a id="sym-554818"></a>

## FOnlineIdentityGoogle::OnSignInComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 71 · prototype

```
void FOnlineIdentityGoogle::OnSignInComplete(const FGoogleSignInData & InSignInData)
```

[Разбор связанной реализации](symbols-0555.md#sym-554795)

<a id="sym-554819"></a>

## FOnlineIdentityGoogle::OnSignOutComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 72 · prototype

```
void FOnlineIdentityGoogle::OnSignOutComplete(const FGoogleSignOutData & InSignOutData)
```

[Разбор связанной реализации](symbols-0555.md#sym-554796)

<a id="sym-554820"></a>

## FOnlineIdentityGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 74 · prototype

```
void FOnlineIdentityGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UniqueId,const FString & Error)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554802) · [вариант 2](symbols-0556.md#sym-555010)

Употребления имени в той же области · [строка 181](symbols-0556.md#sym-555011)

<a id="sym-554821"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 75 · prototype

```
void FOnlineIdentityGoogle::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554746) · [вариант 2](symbols-0555.md#sym-554803) · [вариант 3](symbols-0556.md#sym-555012)

Употребления имени в той же области · [строка 161](symbols-0555.md#sym-554802) · [строка 119](symbols-0556.md#sym-555002) · [строка 174](symbols-0556.md#sym-555010)

<a id="sym-554822"></a>

## FOnlineIdentityGoogle::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 87 · prototype

```
FOnlineIdentityGoogle::DECLARE_DELEGATE_TwoParams(FOnInternalLoginComplete,EGoogleLoginResponse,const FAuthTokenGoogle &)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLoginComplete,EGoogleLoginResponse,const FAuthTokenGoogle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-554823"></a>

## FOnlineIdentityGoogle::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineIdentityGoogle.h, строка 90 · prototype

```
FOnlineIdentityGoogle::DECLARE_DELEGATE_OneParam(FOnInternalLogoutComplete,EGoogleLoginResponse)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInternalLogoutComplete,EGoogleLoginResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-554824"></a>

## OnGoogleOpenURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineSubsystemGoogle.cpp, строка 15 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void OnGoogleOpenURL(UIApplication * application,NSURL * url,NSString * sourceApplication,id annotation)
```

AST с фрагментами · строки 15–19

```
17 Объявляет — bool bResult = [[GIDSignIn sharedInstance] handleURL:url]; UE_LOG_ONLINE(Display, TEXT("OnGoogleOpenURL %s %d"), *FString(url.absoluteString), bResult);
```

<a id="sym-554825"></a>

## FOnlineSubsystemGoogle::FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineSubsystemGoogle.cpp, строка 21 · function

```
FOnlineSubsystemGoogle::FOnlineSubsystemGoogle(FName InInstanceName)
```

AST · строки 21–27

```
22 Инициализирует — : FOnlineSubsystemGoogleCommon(InInstanceName)
24 Записывает в bPlatformRequiresClientId значение true
25 Записывает в bPlatformAllowsClientIdOverride значение false
26 Записывает в bPlatformRequiresServerClientId значение FOnlineIdentityGoogle::ShouldRequestOfflineAccess()
```

<a id="sym-554826"></a>

## FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineSubsystemGoogle.cpp, строка 29 · function

```
FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-554827"></a>

## FOnlineSubsystemGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineSubsystemGoogle.cpp, строка 33 · function

```
bool FOnlineSubsystemGoogle::Init()
```

AST · строки 33–50

```
35 Вызывает FIOSCoreDelegates::OnOpenURL.AddStatic(&OnGoogleOpenURL)
37 Если (FOnlineSubsystemGoogleCommon::Init())
39   Объявляет — FOnlineIdentityGooglePtr TempPtr = MakeShareable(new FOnlineIdentityGoogle(this));
40   Если (TempPtr->Init())
42     Записывает в GoogleIdentity значение TempPtr
45   Записывает в GoogleExternalUI значение MakeShareable(new FOnlineExternalUIGoogleIOS(this))
46   Возвращает GoogleIdentity.IsValid()
49 Возвращает false
```

<a id="sym-554828"></a>

## FOnlineSubsystemGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/IOS/OnlineSubsystemGoogle.cpp, строка 52 · function

```
bool FOnlineSubsystemGoogle::Shutdown()
```

AST · строки 52–56

```
54 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemGoogle::Shutdown()"))
55 Возвращает FOnlineSubsystemGoogleCommon::Shutdown()
```

<a id="sym-554829"></a>

## FUserOnlineAccountGoogleCommon::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 6 · function

```
bool FUserOnlineAccountGoogleCommon::Parse(const FAuthTokenGoogle & InAuthToken,const FString & InJsonStr)
```

AST · строки 6–37

```
8 Объявляет — bool bResult = false;
9 Если (InAuthToken.IsValid())
11   Если (!InJsonStr.IsEmpty())
13     Объявляет — TSharedPtr<FJsonObject> JsonUser;
14     Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(InJsonStr);
16     Если (FJsonSerializer::Deserialize(JsonReader, JsonUser) && JsonUser.IsValid())
19       Записывает в bResult значение Parse(InAuthToken, JsonUser)
21     Иначе
23       Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Can't deserialize payload=%s"), *InJsonStr)
26   Иначе
28     Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Empty Json string"))
31 Иначе
33   Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Invalid auth token"))
36 Возвращает bResult
```

<a id="sym-554830"></a>

## FUserOnlineAccountGoogleCommon::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 39 · function

```
bool FUserOnlineAccountGoogleCommon::Parse(const FAuthTokenGoogle & InAuthToken,TSharedPtr<FJsonObject> InJsonObject)
```

AST · строки 39–78

```
41 Объявляет — bool bResult = false;
42 Если (InAuthToken.IsValid())
44   Если (InJsonObject.IsValid())
46     Если (FromJson(InJsonObject))
48       Если (!UserId.IsEmpty())
50         Записывает в UserIdPtr значение FUniqueNetIdGoogle::Create(UserId)
53         Записывает в AuthToken значение InAuthToken
55         Записывает в bResult значение true
57       Иначе
59         Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Missing user id in json object"))
62     Иначе
64       Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Invalid json object"))
67   Иначе
69     Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Invalid json object pointer"))
72 Иначе
74   Вызывает UE_LOG_ONLINE(Warning, TEXT("FUserOnlineAccountGoogleCommon: Invalid auth token"))
77 Возвращает bResult
```

<a id="sym-554831"></a>

## FUserOnlineAccountGoogleCommon::GetUserId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 80 · function

```
FUniqueNetIdRef FUserOnlineAccountGoogleCommon::GetUserId() const
```

AST · строки 80–83

```
82 Возвращает UserIdPtr
```

<a id="sym-554832"></a>

## FUserOnlineAccountGoogleCommon::GetRealName

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 85 · function

```
FString FUserOnlineAccountGoogleCommon::GetRealName() const
```

AST · строки 85–88

```
87 Возвращает RealName
```

<a id="sym-554833"></a>

## FUserOnlineAccountGoogleCommon::GetDisplayName

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 90 · function

```
FString FUserOnlineAccountGoogleCommon::GetDisplayName(const FString & Platform) const
```

AST · строки 90–93

```
92 Возвращает RealName
```

<a id="sym-554834"></a>

## FUserOnlineAccountGoogleCommon::GetUserAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 95 · function

```
bool FUserOnlineAccountGoogleCommon::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-554835"></a>

## FUserOnlineAccountGoogleCommon::SetUserAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 100 · function

```
bool FUserOnlineAccountGoogleCommon::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

Возвращает результат SetAccountData с аргументами AttrName, AttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает SetAccountData(AttrName, AttrValue)
```

<a id="sym-554836"></a>

## FUserOnlineAccountGoogleCommon::GetAccessToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 105 · function

```
FString FUserOnlineAccountGoogleCommon::GetAccessToken() const
```

AST · строки 105–108

```
107 Возвращает AuthToken.AccessToken
```

<a id="sym-554837"></a>

## FUserOnlineAccountGoogleCommon::GetAuthAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.cpp, строка 110 · function

```
bool FUserOnlineAccountGoogleCommon::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат AuthToken.GetAuthData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает AuthToken.GetAuthData(AttrName, OutAttrValue)
```

<a id="sym-554838"></a>

## FUserOnlineAccountGoogleCommon::GetUserId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 21 · prototype

```
FUniqueNetIdRef FUserOnlineAccountGoogleCommon::GetUserId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554831)

<a id="sym-554839"></a>

## FUserOnlineAccountGoogleCommon::GetRealName

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 22 · prototype

```
FString FUserOnlineAccountGoogleCommon::GetRealName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554832)

<a id="sym-554840"></a>

## FUserOnlineAccountGoogleCommon::GetDisplayName

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 23 · prototype

```
FString FUserOnlineAccountGoogleCommon::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554833)

<a id="sym-554841"></a>

## FUserOnlineAccountGoogleCommon::GetUserAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 24 · prototype

```
bool FUserOnlineAccountGoogleCommon::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554834)

<a id="sym-554842"></a>

## FUserOnlineAccountGoogleCommon::SetUserAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 25 · prototype

```
bool FUserOnlineAccountGoogleCommon::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0555.md#sym-554835)

<a id="sym-554843"></a>

## FUserOnlineAccountGoogleCommon::GetAccessToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 29 · prototype

```
FString FUserOnlineAccountGoogleCommon::GetAccessToken() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554836)

<a id="sym-554844"></a>

## FUserOnlineAccountGoogleCommon::GetAuthAttribute

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 30 · prototype

```
bool FUserOnlineAccountGoogleCommon::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554837)

<a id="sym-554845"></a>

## FUserOnlineAccountGoogleCommon::FUserOnlineAccountGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 34 · function

```
FUserOnlineAccountGoogleCommon::FUserOnlineAccountGoogleCommon(const FString & InUserId=FString (),const FAuthTokenGoogle & InAuthToken=FAuthTokenGoogle ())
```

AST · строки 34–39

```
35 Инициализирует — : UserIdPtr(FUniqueNetIdGoogle::Create(InUserId)) , UserId(InUserId) , AuthToken(InAuthToken)
38 Пустое тело функции.
```

<a id="sym-554846"></a>

## FUserOnlineAccountGoogleCommon::~FUserOnlineAccountGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 41 · function

```
FUserOnlineAccountGoogleCommon::~FUserOnlineAccountGoogleCommon()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-554847"></a>

## FUserOnlineAccountGoogleCommon::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 51 · prototype

```
bool FUserOnlineAccountGoogleCommon::Parse(const FAuthTokenGoogle & InAuthToken,const FString & InJsonStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554829)

Комментарий исходника

```
Parse Json profile request data into the user account

@param InAuthToken previously associated auth token with this Json response
@param InJsonStr a json payload from a /me request
```

<a id="sym-554848"></a>

## FUserOnlineAccountGoogleCommon::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 59 · prototype

```
bool FUserOnlineAccountGoogleCommon::Parse(const FAuthTokenGoogle & InAuthToken,TSharedPtr<FJsonObject> InJsonObject)
```

[Разбор связанной реализации](symbols-0555.md#sym-554830)

Комментарий исходника

```
Parse Json profile request data into the user account

@param InAuthToken previously associated auth token with this Json response
@param InJsonObject a json payload from a /me request
```

<a id="sym-554849"></a>

## FUserOnlineAccountGoogleCommon::GetAccountData

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 71 · function

```
bool FUserOnlineAccountGoogleCommon::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 71–80

```
73 Объявляет — const FString* FoundVal = AccountData.Find(Key);
74 Если (FoundVal != NULL)
76   Записывает в OutVal значение *FoundVal
77   Возвращает true
79 Возвращает false
```

<a id="sym-554850"></a>

## FUserOnlineAccountGoogleCommon::SetAccountData

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 90 · function

```
bool FUserOnlineAccountGoogleCommon::SetAccountData(const FString & Key,const FString & Val)
```

AST · строки 90–99

```
92 Объявляет — const FString* FoundVal = AccountData.Find(Key);
93 Если (FoundVal == NULL || *FoundVal != Val)
95   Вызывает AccountData.Add(Key, Val)
96   Возвращает true
98 Возвращает false
```

<a id="sym-554851"></a>

## FUserOnlineAccountGoogleCommon::JSON_SERIALIZE_SIMPLECOPY

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineAccountGoogleCommon.h, строка 125 · prototype

```
FUserOnlineAccountGoogleCommon::JSON_SERIALIZE_SIMPLECOPY(AccountData)
```

[Одноимённые определения макроса](macros.md#macro-718)

<a id="sym-554852"></a>

## FOnlineExternalUIGoogleCommon::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 11 · function

```
bool FOnlineExternalUIGoogleCommon::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 11–21

```
13 Объявляет — bool bStarted = false;
15 Вызывает GoogleSubsystem->ExecuteNextTick([ControllerIndex, Delegate]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, FOnlineError(EOnlineErrorResult::Unknown)); })
20 Возвращает bStarted
```

<a id="sym-554853"></a>

## FOnlineExternalUIGoogleCommon::ShowLoginUI::__anon30ef4a510102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 16 · function

```
FOnlineExternalUIGoogleCommon::ShowLoginUI::__anon30ef4a510102()
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [ControllerIndex, Delegate]
17 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, FOnlineError(EOnlineErrorResult::Unknown))
```

<a id="sym-554854"></a>

## FOnlineExternalUIGoogleCommon::ShowFriendsUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 23 · function

```
bool FOnlineExternalUIGoogleCommon::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-554855"></a>

## FOnlineExternalUIGoogleCommon::ShowInviteUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 28 · function

```
bool FOnlineExternalUIGoogleCommon::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-554856"></a>

## FOnlineExternalUIGoogleCommon::ShowAchievementsUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 33 · function

```
bool FOnlineExternalUIGoogleCommon::ShowAchievementsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-554857"></a>

## FOnlineExternalUIGoogleCommon::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 38 · function

```
bool FOnlineExternalUIGoogleCommon::ShowLeaderboardUI(const FString & LeaderboardName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-554858"></a>

## FOnlineExternalUIGoogleCommon::ShowWebURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 43 · function

```
bool FOnlineExternalUIGoogleCommon::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-554859"></a>

## FOnlineExternalUIGoogleCommon::CloseWebURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 48 · function

```
bool FOnlineExternalUIGoogleCommon::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-554860"></a>

## FOnlineExternalUIGoogleCommon::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 53 · function

```
bool FOnlineExternalUIGoogleCommon::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-554861"></a>

## FOnlineExternalUIGoogleCommon::ShowStoreUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 58 · function

```
bool FOnlineExternalUIGoogleCommon::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-554862"></a>

## FOnlineExternalUIGoogleCommon::ShowSendMessageUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 63 · function

```
bool FOnlineExternalUIGoogleCommon::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-554863"></a>

## FOnlineExternalUIGoogleCommon::ShowProfileUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.cpp, строка 68 · function

```
bool FOnlineExternalUIGoogleCommon::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-554864"></a>

## FOnlineExternalUIGoogleCommon::~FOnlineExternalUIGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 38 · function

```
FOnlineExternalUIGoogleCommon::~FOnlineExternalUIGoogleCommon()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-554865"></a>

## FOnlineExternalUIGoogleCommon::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 43 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554852)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554866"></a>

## FOnlineExternalUIGoogleCommon::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 44 · function

```
bool FOnlineExternalUIGoogleCommon::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-554867"></a>

## FOnlineExternalUIGoogleCommon::ShowFriendsUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 45 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554854)

<a id="sym-554868"></a>

## FOnlineExternalUIGoogleCommon::ShowInviteUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 46 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0555.md#sym-554855)

<a id="sym-554869"></a>

## FOnlineExternalUIGoogleCommon::ShowAchievementsUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 47 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554856)

<a id="sym-554870"></a>

## FOnlineExternalUIGoogleCommon::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 48 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554857)

<a id="sym-554871"></a>

## FOnlineExternalUIGoogleCommon::ShowWebURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 49 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554858)

<a id="sym-554872"></a>

## FOnlineExternalUIGoogleCommon::CloseWebURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 50 · prototype

```
bool FOnlineExternalUIGoogleCommon::CloseWebURL()
```

[Разбор связанной реализации](symbols-0555.md#sym-554859)

<a id="sym-554873"></a>

## FOnlineExternalUIGoogleCommon::ShowProfileUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 51 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554863)

<a id="sym-554874"></a>

## FOnlineExternalUIGoogleCommon::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 52 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0555.md#sym-554860)

<a id="sym-554875"></a>

## FOnlineExternalUIGoogleCommon::ShowStoreUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 53 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554861)

<a id="sym-554876"></a>

## FOnlineExternalUIGoogleCommon::ShowSendMessageUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineExternalUIGoogleCommon.h, строка 54 · prototype

```
bool FOnlineExternalUIGoogleCommon::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554862)

<a id="sym-554877"></a>

## FJsonWebTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 18 · function

```
bool FJsonWebTokenGoogle::Parse(const FString & InJWTStr)
```

AST · строки 18–137

```
20 Объявляет — bool bSuccess = false;
22 Объявляет — TArray<FString> Tokens;
23 Вызывает InJWTStr.ParseIntoArray(Tokens, TEXT("."))
24 Если (Tokens.Num() == 3)
27   Объявляет — static const TCHAR* const Padding = TEXT("==");
28   Объявляет — int32 Padding1 = (4 - (Tokens[0].Len() % 4)) % 4;
29   Объявляет — int32 Padding2 = (4 - (Tokens[1].Len() % 4)) % 4;
30   Объявляет — int32 Padding3 = (4 - (Tokens[2].Len() % 4)) % 4;
31   Если (Padding1 < 3 && Padding2 < 3 && Padding3 < 3)
33     Вызывает Tokens[0].AppendChars(Padding, Padding1)
34     Вызывает Tokens[1].AppendChars(Padding, Padding2)
35     Вызывает Tokens[2].AppendChars(Padding, Padding3)
38     Объявляет — FString HeaderStr;
39     Если (FBase64::Decode(Tokens[0], HeaderStr))
42       Если (Header.FromJson(HeaderStr))
45         Объявляет — FString PayloadStr;
46         Если (FBase64::Decode(Tokens[1], PayloadStr))
49           Если (Payload.FromJson(PayloadStr))
55             Объявляет — static const FString Issuer1 = TEXT("https://accounts.google.com");
56             Объявляет — static const FString Issuer2 = TEXT("accounts.google.com");
57             Если ((Payload.ISS == Issuer1) || (Payload.ISS == Issuer2))
60               Объявляет — FOnlineSubsystemGoogle* GoogleSubsystem = static_cast<FOnlineSubsystemGoogle*>(IOnlineSubsystem::Get(GOOGLE_SUBSYSTEM));
61               Если (ensure(GoogleSubsystem))
63                 Если (Payload.Aud == GoogleSubsystem->GetAppId() || Payload.Aud == GoogleSubsystem->GetServerClientId())
71                   Объявляет — FDateTime ExpiryTime = FDateTime::FromUnixTimestamp(Payload.EXP);
72                   Объявляет — FDateTime IssueTime = FDateTime::FromUnixTimestamp(Payload.IAT);
73                   Если ((ExpiryTime - IssueTime) <= FTimespan(ETimespan::TicksPerHour) && ExpiryTime > FDateTime::UtcNow())
75                     Записывает в bSuccess значение true
76                     Ветка препроцессора — #if 0
77                       Объявляет — TArray<uint8> Signature;
78                       Если (FBase64::Decode(Tokens[2], Signature))
80                         Записывает в bSuccess значение true
84                   Иначе
86                     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Expiry Time inconsistency"))
87                     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	Expiry: %s"), *ExpiryTime.ToString())
88                     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	Issue: %s"), *IssueTime.ToString())
91                 Иначе
93                   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Audience inconsistency"))
94                   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	Payload: %s"), *Payload.Aud)
95                   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	ClientId: %s"), *GoogleSubsystem->GetAppId())
96                   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	ServerClientId: %s"), *GoogleSubsystem->GetServerClientId())
99               Иначе
101                 Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: missing OSS"))
104             Иначе
106               Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Issuer inconsistency"))
107               Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("	ISS: %s"), *Payload.ISS)
110           Иначе
112             Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Payload data inconsistency"))
115         Иначе
117           Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Payload format inconsistency"))
120       Иначе
122         Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Header data inconsistency"))
125     Иначе
127       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: Header format inconsistency"))
130   Иначе
132     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google auth: JWT format inconsistency"))
136 Возвращает bSuccess
```

<a id="sym-554878"></a>

## FAuthTokenGoogle::AddAuthAttributes

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 139 · function

```
void FAuthTokenGoogle::AddAuthAttributes(const TSharedPtr<FJsonObject> & JsonUser)
```

AST · строки 139–159

```
141 Цикл — for (auto It = JsonUser->Values.CreateConstIterator(); It; ++It)
143   Если (It.Value().IsValid())
145     Если (It.Value()->Type == EJson::String)
147       Вызывает AuthData.Add(FString(It.Key()), It.Value()->AsString())
149     Иначе
149       Если (It.Value()->Type == EJson::Boolean)
151         Вызывает AuthData.Add(FString(It.Key()), It.Value()->AsBool() ? TEXT("true") : TEXT("false"))
153       Иначе
153         Если (It.Value()->Type == EJson::Number)
155           Вызывает AuthData.Add(FString(It.Key()), FString::Printf(TEXT("%f"), (double)It.Value()->AsNumber()))
```

<a id="sym-554879"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 161 · function

```
bool FAuthTokenGoogle::Parse(const FString & InJsonStr,const FAuthTokenGoogle & InOldAuthToken)
```

AST · строки 161–172

```
163 Объявляет — bool bSuccess = false;
164 Если ((InOldAuthToken.AuthType == EGoogleAuthTokenType::RefreshToken) && Parse(InJsonStr))
166   Записывает в RefreshToken значение InOldAuthToken.RefreshToken
167   Вызывает AuthData.Add(TEXT("refresh_token"), InOldAuthToken.RefreshToken)
168   Записывает в bSuccess значение true
171 Возвращает bSuccess
```

<a id="sym-554880"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 174 · function

```
bool FAuthTokenGoogle::Parse(const FString & InJsonStr)
```

AST · строки 174–195

```
176 Объявляет — bool bSuccess = false;
178 Если (!InJsonStr.IsEmpty())
180   Объявляет — TSharedPtr<FJsonObject> JsonAuth;
181   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(InJsonStr);
183   Если (FJsonSerializer::Deserialize(JsonReader, JsonAuth) && JsonAuth.IsValid())
186     Записывает в bSuccess значение Parse(JsonAuth)
189 Иначе
191   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FAuthTokenGoogle: Empty Json string"))
194 Возвращает bSuccess
```

<a id="sym-554881"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 197 · function

```
bool FAuthTokenGoogle::Parse(TSharedPtr<FJsonObject> InJsonObject)
```

AST · строки 197–223

```
199 Объявляет — bool bSuccess = false;
201 Если (InJsonObject.IsValid())
203   Если (FromJson(InJsonObject))
205     Если (!AccessToken.IsEmpty())
207       Если (IdTokenJWT.Parse(IdToken))
209         Вызывает AddAuthAttributes(InJsonObject)
210         Записывает в AuthType значение EGoogleAuthTokenType::AccessToken
211         Записывает в ExpiresInUTC значение FDateTime::UtcNow() + FTimespan(ExpiresIn * ETimespan::TicksPerSecond)
212         Записывает в bSuccess значение true
217 Иначе
219   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FAuthTokenGoogle: Invalid Json pointer"))
222 Возвращает bSuccess
```

<a id="sym-554882"></a>

## FOnlineIdentityGoogleCommon::ShouldRequestOfflineAccess

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 225 · function

```
bool FOnlineIdentityGoogleCommon::ShouldRequestOfflineAccess()
```

AST · строки 225–230

```
227 Объявляет — bool bRequestOfflineAccess = false;
228 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("bRequestOfflineAccess"), bRequestOfflineAccess, GEngineIni)
229 Возвращает bRequestOfflineAccess
```

<a id="sym-554883"></a>

## FOnlineIdentityGoogleCommon::FOnlineIdentityGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 232 · function

```
FOnlineIdentityGoogleCommon::FOnlineIdentityGoogleCommon(FOnlineSubsystemGoogle * InSubsystem)
```

AST · строки 232–235

```
233 Инициализирует — : GoogleSubsystem(InSubsystem)
234 Пустое тело функции.
```

<a id="sym-554884"></a>

## FOnlineIdentityGoogleCommon::GetUserAccount

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 237 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGoogleCommon::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 237–248

```
239 Объявляет — TSharedPtr<FUserOnlineAccount> Result;
241 Объявляет — const TSharedRef<FUserOnlineAccountGoogleCommon>* FoundUserAccount = UserAccounts.Find(UserId.ToString());
242 Если (FoundUserAccount != nullptr)
244   Записывает в Result значение *FoundUserAccount
247 Возвращает Result
```

<a id="sym-554885"></a>

## FOnlineIdentityGoogleCommon::GetAllUserAccounts

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 250 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGoogleCommon::GetAllUserAccounts() const
```

AST · строки 250–260

```
252 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
254 Цикл — for (FUserOnlineAccountGoogleMap::TConstIterator It(UserAccounts); It; ++It)
256   Вызывает Result.Add(It.Value())
259 Возвращает Result
```

<a id="sym-554886"></a>

## FOnlineIdentityGoogleCommon::GetUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 262 · function

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 262–270

```
264 Объявляет — const FUniqueNetIdPtr* FoundId = UserIds.Find(LocalUserNum);
265 Если (FoundId != nullptr)
267   Возвращает *FoundId
269 Возвращает nullptr
```

<a id="sym-554887"></a>

## FOnlineIdentityGoogleCommon::RetrieveDiscoveryDocument

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 273 · function

```
void FOnlineIdentityGoogleCommon::RetrieveDiscoveryDocument(PendingLoginRequestCb && LoginCb)
```

AST · строки 273–290

```
275 Если (!Endpoints.IsValid())
277   Объявляет — static const FString DiscoveryURL = TEXT("https://accounts.google.com/.well-known/openid-configuration");
279   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
281   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete, LoginCb)
282   Вызывает HttpRequest->SetURL(DiscoveryURL)
283   Вызывает HttpRequest->SetVerb(TEXT("GET"))
284   Вызывает HttpRequest->ProcessRequest()
286 Иначе
288   Вызывает LoginCb(true)
```

<a id="sym-554888"></a>

## FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 292 · function

```
void FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,PendingLoginRequestCb LoginCb)
```

AST · строки 292–318

```
294 Если (bSucceeded && HttpResponse.IsValid())
297   Объявляет — FString ResponseStr = HttpResponse->GetContentAsString();
298   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
300     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("Discovery request complete. url=%s code=%d response=%s"), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
302     Если (!Endpoints.Parse(ResponseStr))
304       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Failed to parse Google discovery endpoint"))
307   Иначе
309     Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Bad response from Google discovery endpoint"))
312 Иначе
314   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Google discovery endpoint failure"))
317 Вызывает LoginCb(Endpoints.IsValid())
```

<a id="sym-554889"></a>

## FOnlineIdentityGoogleCommon::ProfileRequest

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 320 · function

```
void FOnlineIdentityGoogleCommon::ProfileRequest(int32 LocalUserNum,const FAuthTokenGoogle & InAuthToken,FOnProfileRequestComplete & InCompletionDelegate)
```

AST · строки 320–364

```
322 Объявляет — FString ErrorStr;
323 Объявляет — bool bStarted = false;
324 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
326   Если (Endpoints.IsValid() && !Endpoints.UserInfoEndpoint.IsEmpty())
328     Если (InAuthToken.IsValid())
330       Вызывает check(InAuthToken.AuthType == EGoogleAuthTokenType::AccessToken)
331       Записывает в bStarted значение true
334       Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
336       Объявляет — const FString BearerToken = FString::Printf(TEXT("Bearer %s"), *InAuthToken.AccessToken);
338       Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineIdentityGoogleCommon::MeUser_HttpRequestComplete, LocalUserNum, InAuthToken, InCompletionDelegate)
339       Вызывает HttpRequest->SetURL(Endpoints.UserInfoEndpoint)
340       Вызывает HttpRequest->SetHeader(TEXT("Authorization"), BearerToken)
341       Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
342       Вызывает HttpRequest->SetVerb(TEXT("GET"))
343       Вызывает HttpRequest->ProcessRequest()
345     Иначе
347       Записывает в ErrorStr значение TEXT("Invalid access token specified")
350   Иначе
352     Записывает в ErrorStr значение TEXT("No MeURL specified in DefaultEngine.ini")
355 Иначе
357   Записывает в ErrorStr значение TEXT("Invalid local user num")
360 Если (!bStarted)
362   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, ErrorStr)
```

<a id="sym-554890"></a>

## FOnlineIdentityGoogleCommon::MeUser_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 366 · function

```
void FOnlineIdentityGoogleCommon::MeUser_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InAuthToken,FOnProfileRequestComplete InCompletionDelegate)
```

AST · строки 366–420

```
368 Объявляет — bool bResult = false;
369 Объявляет — FString ResponseStr, ErrorStr;
371 Если (bSucceeded && HttpResponse.IsValid())
374   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
375   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
377     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("RegisterUser request complete. url=%s code=%d response=%s"), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
380     Объявляет — TSharedRef<FUserOnlineAccountGoogle> User = MakeShared<FUserOnlineAccountGoogle>();
381     Если (User->Parse(InAuthToken, ResponseStr))
384       Вызывает UserAccounts.Add(User->GetUserId()->ToString(), User)
386       Вызывает UserIds.Add(InLocalUserNum, User->GetUserId())
388       Записывает в bResult значение true
390     Иначе
392       Записывает в ErrorStr значение FString::Printf(TEXT("Error parsing login. payload=%s"), *ResponseStr)
396   Иначе
398     Объявляет — FErrorGoogle Error;
399     Если (Error.FromJson(ResponseStr) && !Error.Error_Description.IsEmpty())
401       Записывает в ErrorStr значение Error.Error_Description
403     Иначе
405       Записывает в ErrorStr значение FString::Printf(TEXT("Failed to parse Google error %s"), *ResponseStr)
409 Иначе
411   Записывает в ErrorStr значение TEXT("No response")
414 Если (!ErrorStr.IsEmpty())
416   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("RegisterUser request failed. %s"), *ErrorStr)
419 Вызывает InCompletionDelegate.ExecuteIfBound(InLocalUserNum, bResult, ErrorStr)
```

<a id="sym-554891"></a>

## FOnlineIdentityGoogleCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 422 · function

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 422–430

```
424 Если (Bytes != nullptr && Size > 0)
426   Объявляет — FString StrId = FString::ConstructFromPtrSize((TCHAR*)Bytes, Size);
427   Возвращает FUniqueNetIdGoogle::Create(StrId)
429 Возвращает nullptr
```

<a id="sym-554892"></a>

## FOnlineIdentityGoogleCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 432 · function

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdGoogle::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FUniqueNetIdGoogle::Create(Str)
```

<a id="sym-554893"></a>

## FOnlineIdentityGoogleCommon::AutoLogin

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 437 · function

```
bool FOnlineIdentityGoogleCommon::AutoLogin(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 437–440

```
439 Возвращает false
```

<a id="sym-554894"></a>

## FOnlineIdentityGoogleCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 442 · function

```
ELoginStatus::Type FOnlineIdentityGoogleCommon::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 442–450

```
444 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
445 Если (UserId.IsValid())
447   Возвращает GetLoginStatus(*UserId)
449 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-554895"></a>

## FOnlineIdentityGoogleCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 452 · function

```
ELoginStatus::Type FOnlineIdentityGoogleCommon::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 452–462

```
454 Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(UserId);
455 Если (UserAccount.IsValid() && UserAccount->GetUserId()->IsValid() && (!bAccessTokenAvailableToPlatform || !UserAccount->GetAccessToken().IsEmpty()))
459   Возвращает ELoginStatus::LoggedIn
461 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-554896"></a>

## FOnlineIdentityGoogleCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 464 · function

```
FString FOnlineIdentityGoogleCommon::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 464–472

```
466 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
467 Если (UserId.IsValid())
469   Возвращает GetPlayerNickname(*UserId)
471 Возвращает TEXT("")
```

<a id="sym-554897"></a>

## FOnlineIdentityGoogleCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 474 · function

```
FString FOnlineIdentityGoogleCommon::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 474–483

```
476 Объявляет — const TSharedRef<FUserOnlineAccountGoogleCommon>* FoundUserAccount = UserAccounts.Find(UserId.ToString());
477 Если (FoundUserAccount != nullptr)
479   Объявляет — const TSharedRef<FUserOnlineAccountGoogleCommon>& UserAccount = *FoundUserAccount;
480   Возвращает UserAccount->GetRealName()
482 Возвращает TEXT("")
```

<a id="sym-554898"></a>

## FOnlineIdentityGoogleCommon::GetAuthToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 485 · function

```
FString FOnlineIdentityGoogleCommon::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 485–497

```
487 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
488 Если (UserId.IsValid())
490   Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(*UserId);
491   Если (UserAccount.IsValid())
493     Возвращает UserAccount->GetAccessToken()
496 Возвращает FString()
```

<a id="sym-554899"></a>

## FOnlineIdentityGoogleCommon::GetUserPrivilege

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 499 · function

```
void FOnlineIdentityGoogleCommon::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 499–502

```
501 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-554900"></a>

## FOnlineIdentityGoogleCommon::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 504 · function

```
FPlatformUserId FOnlineIdentityGoogleCommon::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 504–516

```
506 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
508   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
509   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == UniqueNetId))
511     Возвращает GetPlatformUserIdFromLocalUserNum(i)
515 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-554901"></a>

## FOnlineIdentityGoogleCommon::GetAuthType

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 518 · function

```
FString FOnlineIdentityGoogleCommon::GetAuthType() const
```

AST · строки 518–521

```
520 Возвращает AUTH_TYPE_GOOGLE
```

<a id="sym-554902"></a>

## FOnlineIdentityGoogleCommon::RevokeAuthToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 523 · function

```
void FOnlineIdentityGoogleCommon::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 523–531

```
525 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityGoogleCommon::RevokeAuthToken not implemented"))
526 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
527 Вызывает GoogleSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-554903"></a>

## FOnlineIdentityGoogleCommon::RevokeAuthToken::__anon89b4979a0102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.cpp, строка 528 · function

```
FOnlineIdentityGoogleCommon::RevokeAuthToken::__anon89b4979a0102()
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [UserIdRef, Delegate]
529 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-554904"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 30 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnProfileRequestComplete,int32,bool,const FString &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProfileRequestComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-554905"></a>

## FOnlineIdentityGoogleCommon::AutoLogin

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 60 · prototype

```
bool FOnlineIdentityGoogleCommon::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0555.md#sym-554893)

Комментарий исходника

```
IOnlineIdentity
```

<a id="sym-554906"></a>

## FOnlineIdentityGoogleCommon::GetUserAccount

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 61 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGoogleCommon::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554884)

<a id="sym-554907"></a>

## FOnlineIdentityGoogleCommon::GetAllUserAccounts

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 62 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGoogleCommon::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554885)

<a id="sym-554908"></a>

## FOnlineIdentityGoogleCommon::GetUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 63 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554886)

<a id="sym-554909"></a>

## FOnlineIdentityGoogleCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 64 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0555.md#sym-554891)

<a id="sym-554910"></a>

## FOnlineIdentityGoogleCommon::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 65 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGoogleCommon::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0555.md#sym-554892)

<a id="sym-554911"></a>

## FOnlineIdentityGoogleCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 66 · prototype

```
ELoginStatus::Type FOnlineIdentityGoogleCommon::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554894)

<a id="sym-554912"></a>

## FOnlineIdentityGoogleCommon::GetLoginStatus

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 67 · prototype

```
ELoginStatus::Type FOnlineIdentityGoogleCommon::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554895)

<a id="sym-554913"></a>

## FOnlineIdentityGoogleCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 68 · prototype

```
FString FOnlineIdentityGoogleCommon::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554896)

<a id="sym-554914"></a>

## FOnlineIdentityGoogleCommon::GetPlayerNickname

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 69 · prototype

```
FString FOnlineIdentityGoogleCommon::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554897)

<a id="sym-554915"></a>

## FOnlineIdentityGoogleCommon::GetAuthToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 70 · prototype

```
FString FOnlineIdentityGoogleCommon::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554898)

<a id="sym-554916"></a>

## FOnlineIdentityGoogleCommon::GetUserPrivilege

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 71 · prototype

```
void FOnlineIdentityGoogleCommon::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0555.md#sym-554899)

<a id="sym-554917"></a>

## FOnlineIdentityGoogleCommon::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 72 · prototype

```
FPlatformUserId FOnlineIdentityGoogleCommon::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0555.md#sym-554900)

<a id="sym-554918"></a>

## FOnlineIdentityGoogleCommon::GetAuthType

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 73 · prototype

```
FString FOnlineIdentityGoogleCommon::GetAuthType() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554901)

<a id="sym-554919"></a>

## FOnlineIdentityGoogleCommon::RevokeAuthToken

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 74 · prototype

```
void FOnlineIdentityGoogleCommon::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554902)

<a id="sym-554920"></a>

## FOnlineIdentityGoogleCommon::FOnlineIdentityGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 78 · prototype

```
FOnlineIdentityGoogleCommon::FOnlineIdentityGoogleCommon(FOnlineSubsystemGoogle * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-554883)

<a id="sym-554921"></a>

## FOnlineIdentityGoogleCommon::~FOnlineIdentityGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 83 · function

```
FOnlineIdentityGoogleCommon::~FOnlineIdentityGoogleCommon()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-554922"></a>

## FOnlineIdentityGoogleCommon::ProfileRequest

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 99 · prototype

```
void FOnlineIdentityGoogleCommon::ProfileRequest(int32 LocalUserNum,const FAuthTokenGoogle & InAuthToken,FOnProfileRequestComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554889)

Комментарий исходника

```
Retrieve the profile for a given user and access token

@param LocalUserNum the controller number of the associated user
@param AccessToken associated access token to make the request
@param InCompletionDelegate delegate to fire when request is completed
```

<a id="sym-554923"></a>

## FOnlineIdentityGoogleCommon::RetrieveDiscoveryDocument

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 107 · prototype

```
void FOnlineIdentityGoogleCommon::RetrieveDiscoveryDocument(PendingLoginRequestCb && LoginCb)
```

[Разбор связанной реализации](symbols-0555.md#sym-554887)

Комментарий исходника

```
Retrieve auth endpoints from Google discovery service

@param LoginCb the login function to call after this request completes
```

<a id="sym-554924"></a>

## FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 113 · prototype

```
void FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,PendingLoginRequestCb LoginCb)
```

[Разбор связанной реализации](symbols-0555.md#sym-554888)

Комментарий исходника

```
Delegate fired when the discover service request has completed
```

<a id="sym-554925"></a>

## FOnlineIdentityGoogleCommon::MeUser_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineIdentityGoogleCommon.h, строка 120 · prototype

```
void FOnlineIdentityGoogleCommon::MeUser_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InAuthToken,FOnProfileRequestComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554890)

Комментарий исходника

```
Delegate called when a user /me request from Google is complete
```

<a id="sym-554926"></a>

## FOnlineSubsystemGoogleCommon::FOnlineSubsystemGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 14 · function

```
FOnlineSubsystemGoogleCommon::FOnlineSubsystemGoogleCommon(FName InInstanceName)
```

AST · строки 14–20

```
15 Инициализирует — : FOnlineSubsystemImpl(GOOGLE_SUBSYSTEM, InInstanceName) , bPlatformRequiresClientId(false) , bPlatformAllowsClientIdOverride(false) , bPlatformRequiresServerClientId(false)
19 Пустое тело функции.
```

<a id="sym-554927"></a>

## FOnlineSubsystemGoogleCommon::~FOnlineSubsystemGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 22 · function

```
FOnlineSubsystemGoogleCommon::~FOnlineSubsystemGoogleCommon()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-554928"></a>

## FOnlineSubsystemGoogleCommon::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 26 · function

```
bool FOnlineSubsystemGoogleCommon::Init()
```

AST · строки 26–89

```
28 Объявляет — static FString ConfigSection(TEXT("OnlineSubsystemGoogle"));
29 Если (bPlatformRequiresClientId)
31   Если (!GConfig->GetString(*ConfigSection, GOOGLE_CLIENTAUTH_ID, ClientId, GEngineIni))
33     Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing ClientId= in [%s] of DefaultEngine.ini"), *ConfigSection)
37 Если (bPlatformRequiresServerClientId)
39   Если (!GConfig->GetString(*ConfigSection, GOOGLE_SERVERAUTH_ID, ServerClientId, GEngineIni))
41     Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing ServerClientId= in [%s] of DefaultEngine.ini"), *ConfigSection)
45 Объявляет — FString ConfigOverride;
46 Объявляет — FGoogleAuthConfig NewConfig;
47 Если (GetConfigurationDelegate().ExecuteIfBound(ConfigOverride, NewConfig))
49   Если (!NewConfig.Backend.IsEmpty())
51     Объявляет — FString IniSection = ConfigSection + FString(TEXT(" ")) + NewConfig.Backend;
52     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGoogleCommon::Init IniSection:%s"), *IniSection)
54     Объявляет — FString NewClientAuthId;
55     Если (GConfig->GetString(*IniSection, GOOGLE_CLIENTAUTH_ID, NewClientAuthId, GEngineIni) && !NewClientAuthId.IsEmpty())
57       Если (bPlatformRequiresClientId && bPlatformAllowsClientIdOverride)
59         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGoogleCommon::Init ClientId:%s"), *NewClientAuthId)
60         Записывает в ClientId значение NewClientAuthId
62       Иначе
64         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGoogleCommon::Init Platform does not support ClientId override"), *NewClientAuthId)
68     Объявляет — FString NewServerAuthId;
69     Если (GConfig->GetString(*IniSection, GOOGLE_SERVERAUTH_ID, NewServerAuthId, GEngineIni) && !NewServerAuthId.IsEmpty())
71       Если (bPlatformRequiresServerClientId)
73         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGoogleCommon::Init ServerClientId:%s"), *NewServerAuthId)
74         Записывает в ServerClientId значение NewServerAuthId
76       Иначе
78         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGoogleCommon::Init Platform does not support ServerClientId override"), *NewServerAuthId)
83 Иначе
85   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("GetConfigurationDelegate was not bound!"))
88 Возвращает true
```

<a id="sym-554929"></a>

## FOnlineSubsystemGoogleCommon::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 91 · function

```
bool FOnlineSubsystemGoogleCommon::Shutdown()
```

AST · строки 91–110

```
93 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemGoogleCommon::Shutdown()"))
95 Вызывает FOnlineSubsystemImpl::Shutdown()
97 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
104 Вызывает DESTRUCT_INTERFACE(GoogleExternalUI)
105 Вызывает DESTRUCT_INTERFACE(GoogleIdentity)
107 Операция — #undef DESTRUCT_INTERFACE
109 Возвращает true
```

<a id="sym-554930"></a>

## FOnlineSubsystemGoogleCommon::GetConfigurationDelegate

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 112 · function

```
FOnlineSubsystemGoogleCommon::FGoogleConfigurationDelegate & FOnlineSubsystemGoogleCommon::GetConfigurationDelegate()
```

Границы Ctags · строки 112–116

```
114 Объявляет — static FGoogleConfigurationDelegate Delegate;
115 Возвращает Delegate
```

<a id="sym-554931"></a>

## FOnlineSubsystemGoogleCommon::Tick

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 118 · function

```
bool FOnlineSubsystemGoogleCommon::Tick(float DeltaTime)
```

AST · строки 118–128

```
120 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGoogleCommon_Tick)
122 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
124   Возвращает false
127 Возвращает true
```

<a id="sym-554932"></a>

## FOnlineSubsystemGoogleCommon::GetAppId

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 130 · function

```
FString FOnlineSubsystemGoogleCommon::GetAppId() const
```

AST · строки 130–133

```
132 Возвращает ClientId
```

<a id="sym-554933"></a>

## FOnlineSubsystemGoogleCommon::Exec

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 135 · function

```
bool FOnlineSubsystemGoogleCommon::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 135–142

```
137 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
139   Возвращает true
141 Возвращает false
```

<a id="sym-554934"></a>

## FOnlineSubsystemGoogleCommon::GetSessionInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 144 · function

```
IOnlineSessionPtr FOnlineSubsystemGoogleCommon::GetSessionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 144–147

```
146 Возвращает nullptr
```

<a id="sym-554935"></a>

## FOnlineSubsystemGoogleCommon::GetFriendsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 149 · function

```
IOnlineFriendsPtr FOnlineSubsystemGoogleCommon::GetFriendsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–152

```
151 Возвращает nullptr
```

<a id="sym-554936"></a>

## FOnlineSubsystemGoogleCommon::GetPartyInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 154 · function

```
IOnlinePartyPtr FOnlineSubsystemGoogleCommon::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–157

```
156 Возвращает nullptr
```

<a id="sym-554937"></a>

## FOnlineSubsystemGoogleCommon::GetGroupsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 159 · function

```
IOnlineGroupsPtr FOnlineSubsystemGoogleCommon::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–162

```
161 Возвращает nullptr
```

<a id="sym-554938"></a>

## FOnlineSubsystemGoogleCommon::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 164 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemGoogleCommon::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 164–167

```
166 Возвращает nullptr
```

<a id="sym-554939"></a>

## FOnlineSubsystemGoogleCommon::GetUserCloudInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 169 · function

```
IOnlineUserCloudPtr FOnlineSubsystemGoogleCommon::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 169–172

```
171 Возвращает nullptr
```

<a id="sym-554940"></a>

## FOnlineSubsystemGoogleCommon::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 174 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemGoogleCommon::GetLeaderboardsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–177

```
176 Возвращает nullptr
```

<a id="sym-554941"></a>

## FOnlineSubsystemGoogleCommon::GetVoiceInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 179 · function

```
IOnlineVoicePtr FOnlineSubsystemGoogleCommon::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 179–182

```
181 Возвращает nullptr
```

<a id="sym-554942"></a>

## FOnlineSubsystemGoogleCommon::GetExternalUIInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 184 · function

```
IOnlineExternalUIPtr FOnlineSubsystemGoogleCommon::GetExternalUIInterface() const
```

AST · строки 184–187

```
186 Возвращает GoogleExternalUI
```

<a id="sym-554943"></a>

## FOnlineSubsystemGoogleCommon::GetTimeInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 189 · function

```
IOnlineTimePtr FOnlineSubsystemGoogleCommon::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–192

```
191 Возвращает nullptr
```

<a id="sym-554944"></a>

## FOnlineSubsystemGoogleCommon::GetIdentityInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 194 · function

```
IOnlineIdentityPtr FOnlineSubsystemGoogleCommon::GetIdentityInterface() const
```

AST · строки 194–197

```
196 Возвращает GoogleIdentity
```

<a id="sym-554945"></a>

## FOnlineSubsystemGoogleCommon::GetTitleFileInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 199 · function

```
IOnlineTitleFilePtr FOnlineSubsystemGoogleCommon::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 199–202

```
201 Возвращает nullptr
```

<a id="sym-554946"></a>

## FOnlineSubsystemGoogleCommon::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 204 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemGoogleCommon::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–207

```
206 Возвращает nullptr
```

<a id="sym-554947"></a>

## FOnlineSubsystemGoogleCommon::GetEventsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 209 · function

```
IOnlineEventsPtr FOnlineSubsystemGoogleCommon::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–212

```
211 Возвращает nullptr
```

<a id="sym-554948"></a>

## FOnlineSubsystemGoogleCommon::GetAchievementsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 214 · function

```
IOnlineAchievementsPtr FOnlineSubsystemGoogleCommon::GetAchievementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–217

```
216 Возвращает nullptr
```

<a id="sym-554949"></a>

## FOnlineSubsystemGoogleCommon::GetSharingInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 219 · function

```
IOnlineSharingPtr FOnlineSubsystemGoogleCommon::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-554950"></a>

## FOnlineSubsystemGoogleCommon::GetUserInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 224 · function

```
IOnlineUserPtr FOnlineSubsystemGoogleCommon::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–227

```
226 Возвращает nullptr
```

<a id="sym-554951"></a>

## FOnlineSubsystemGoogleCommon::GetMessageInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 229 · function

```
IOnlineMessagePtr FOnlineSubsystemGoogleCommon::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–232

```
231 Возвращает nullptr
```

<a id="sym-554952"></a>

## FOnlineSubsystemGoogleCommon::GetPresenceInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 234 · function

```
IOnlinePresencePtr FOnlineSubsystemGoogleCommon::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–237

```
236 Возвращает nullptr
```

<a id="sym-554953"></a>

## FOnlineSubsystemGoogleCommon::GetChatInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 239 · function

```
IOnlineChatPtr FOnlineSubsystemGoogleCommon::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 239–242

```
241 Возвращает nullptr
```

<a id="sym-554954"></a>

## FOnlineSubsystemGoogleCommon::GetStatsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 244 · function

```
IOnlineStatsPtr FOnlineSubsystemGoogleCommon::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–247

```
246 Возвращает nullptr
```

<a id="sym-554955"></a>

## FOnlineSubsystemGoogleCommon::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 249 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemGoogleCommon::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 249–252

```
251 Возвращает nullptr
```

<a id="sym-554956"></a>

## FOnlineSubsystemGoogleCommon::GetTournamentInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 254 · function

```
IOnlineTournamentPtr FOnlineSubsystemGoogleCommon::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 254–257

```
256 Возвращает nullptr
```

<a id="sym-554957"></a>

## FOnlineSubsystemGoogleCommon::GetOnlineServiceName

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleCommon.cpp, строка 259 · function

```
FText FOnlineSubsystemGoogleCommon::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemGoogleCommon", "OnlineServiceName", "Google". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает NSLOCTEXT("OnlineSubsystemGoogleCommon", "OnlineServiceName", "Google")
```

<a id="sym-554958"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemGoogleModule,OnlineSubsystemGoogle)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-554959"></a>

## FOnlineFactoryGoogle::FOnlineFactoryGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 15 · function

```
FOnlineFactoryGoogle::FOnlineFactoryGoogle()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-554960"></a>

## FOnlineFactoryGoogle::~FOnlineFactoryGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 16 · function

```
FOnlineFactoryGoogle::~FOnlineFactoryGoogle()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-554961"></a>

## FOnlineFactoryGoogle::CreateSubsystem

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 18 · function

```
IOnlineSubsystemPtr FOnlineFactoryGoogle::CreateSubsystem(FName InstanceName)
```

AST · строки 18–38

```
20 Объявляет — FOnlineSubsystemGooglePtr OnlineSub = MakeShared<FOnlineSubsystemGoogle, ESPMode::ThreadSafe>(InstanceName);
21 Если (OnlineSub->IsEnabled())
23   Если (!OnlineSub->Init())
25     Вызывает UE_LOG_ONLINE(Warning, TEXT("Google API failed to initialize!"))
26     Вызывает OnlineSub->Shutdown()
27     Записывает в OnlineSub значение nullptr
30 Иначе
32   Вызывает UE_LOG_ONLINE(Warning, TEXT("Google API disabled!"))
33   Вызывает OnlineSub->Shutdown()
34   Записывает в OnlineSub значение nullptr
37 Возвращает OnlineSub
```

<a id="sym-554962"></a>

## FOnlineSubsystemGoogleModule::StartupModule

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 41 · function

```
void FOnlineSubsystemGoogleModule::StartupModule()
```

AST · строки 41–50

```
43 Вызывает UE_LOG_ONLINE(Log, TEXT("Google Startup!"))
45 Записывает в GoogleFactory значение new FOnlineFactoryGoogle()
48 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
49 Вызывает OSS.RegisterPlatformService(GOOGLE_SUBSYSTEM, GoogleFactory)
```

<a id="sym-554963"></a>

## FOnlineSubsystemGoogleModule::ShutdownModule

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleModule.cpp, строка 52 · function

```
void FOnlineSubsystemGoogleModule::ShutdownModule()
```

AST · строки 52–61

```
54 Вызывает UE_LOG_ONLINE(Log, TEXT("Google Shutdown!"))
56 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
57 Вызывает OSS.UnregisterPlatformService(GOOGLE_SUBSYSTEM)
59 Операция — delete GoogleFactory
60 Записывает в GoogleFactory значение nullptr
```

<a id="sym-554964"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 15 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdGoogle,GOOGLE_SUBSYSTEM)
```

[Одноимённые определения макроса](macros.md#macro-1858)

Комментарий исходника

```
from OnlineSubsystemTypes.h
```

<a id="sym-554965"></a>

## FJsonWebTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 42 · prototype

```
bool FJsonWebTokenGoogle::Parse(const FString & InJWTStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554877)

Комментарий исходника

```
Parse a Google JWT into its constituent parts

@param InJWTStr JWT id token representations

@return true if parsing was successful, false otherwise
```

<a id="sym-554966"></a>

## FAuthTokenGoogle::FAuthTokenGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 127 · function

```
FAuthTokenGoogle::FAuthTokenGoogle()
```

AST · строки 127–132

```
128 Инициализирует — : AuthType(EGoogleAuthTokenType::ExchangeToken) , ExpiresIn(0) , ExpiresInUTC(0)
131 Пустое тело функции.
```

<a id="sym-554967"></a>

## FAuthTokenGoogle::FAuthTokenGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 134 · function

```
FAuthTokenGoogle::FAuthTokenGoogle(const FString & InExchangeToken,EGoogleExchangeToken)
```

AST · строки 134–140

```
135 Инициализирует — : AuthType(EGoogleAuthTokenType::ExchangeToken) , AccessToken(InExchangeToken) , ExpiresIn(0) , ExpiresInUTC(0)
139 Пустое тело функции.
```

<a id="sym-554968"></a>

## FAuthTokenGoogle::FAuthTokenGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 142 · function

```
FAuthTokenGoogle::FAuthTokenGoogle(const FString & InRefreshToken,EGoogleRefreshToken)
```

AST · строки 142–148

```
143 Инициализирует — : AuthType(EGoogleAuthTokenType::RefreshToken) , ExpiresIn(0) , RefreshToken(InRefreshToken) , ExpiresInUTC(0)
147 Пустое тело функции.
```

<a id="sym-554969"></a>

## FAuthTokenGoogle::FAuthTokenGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 150 · prototype

```
FAuthTokenGoogle::FAuthTokenGoogle(FAuthTokenGoogle &&)
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554970"></a>

## FAuthTokenGoogle::FAuthTokenGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 151 · prototype

```
FAuthTokenGoogle::FAuthTokenGoogle(const FAuthTokenGoogle &)
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-554971"></a>

## FAuthTokenGoogle::operator =

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 152 · prototype

```
FAuthTokenGoogle & FAuthTokenGoogle::operator =(FAuthTokenGoogle &&)
```

Явное объявление · строки 152–152

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-554972"></a>

## FAuthTokenGoogle::operator =

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 153 · prototype

```
FAuthTokenGoogle & FAuthTokenGoogle::operator =(const FAuthTokenGoogle &)
```

Явное объявление · строки 153–153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-554973"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 162 · prototype

```
bool FAuthTokenGoogle::Parse(const FString & InJsonStr)
```

[Разбор связанной реализации](symbols-0555.md#sym-554880)

Комментарий исходника

```
Parse a Google json auth response into an access/refresh token

@param InJsonStr json response containing the token information

@return true if parsing was successful, false otherwise
```

<a id="sym-554974"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 171 · prototype

```
bool FAuthTokenGoogle::Parse(TSharedPtr<FJsonObject> InJsonObject)
```

[Разбор связанной реализации](symbols-0555.md#sym-554881)

Комментарий исходника

```
Parse a Google json auth response into an access/refresh token

@param InJsonObject json object containing the token information

@return true if parsing was successful, false otherwise
```

<a id="sym-554975"></a>

## FAuthTokenGoogle::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 181 · prototype

```
bool FAuthTokenGoogle::Parse(const FString & InJsonStr,const FAuthTokenGoogle & InOldAuthToken)
```

[Разбор связанной реализации](symbols-0555.md#sym-554879)

Комментарий исходника

```
Parse a Google json auth refresh response into an access/refresh token

@param InJsonStr json response containing the token information
@param InOldAuthToken previous auth token with refresh token information

@return true if parsing was successful, false otherwise
```

<a id="sym-554976"></a>

## FAuthTokenGoogle::IsValid

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 184 · function

```
bool FAuthTokenGoogle::IsValid() const
```

AST · строки 184–198

```
186 Если (AuthType == EGoogleAuthTokenType::ExchangeToken)
188   Возвращает !AccessToken.IsEmpty() && RefreshToken.IsEmpty()
190 Иначе
190   Если (AuthType == EGoogleAuthTokenType::RefreshToken)
192     Возвращает AccessToken.IsEmpty() && !RefreshToken.IsEmpty()
194   Иначе
196     Возвращает !AccessToken.IsEmpty()
```

<a id="sym-554977"></a>

## FAuthTokenGoogle::IsExpired

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 201 · function

```
bool FAuthTokenGoogle::IsExpired() const
```

AST · строки 201–210

```
203 Если (AuthType == EGoogleAuthTokenType::AccessToken)
205   Возвращает (FDateTime::UtcNow() > ExpiresInUTC)
209 Возвращает false
```

<a id="sym-554978"></a>

## FAuthTokenGoogle::GetAuthData

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 212 · function

```
bool FAuthTokenGoogle::GetAuthData(const FString & Key,FString & OutVal) const
```

AST · строки 212–221

```
214 Объявляет — const FString* FoundVal = AuthData.Find(Key);
215 Если (FoundVal != NULL)
217   Записывает в OutVal значение *FoundVal
218   Возвращает true
220 Возвращает false
```

<a id="sym-554979"></a>

## FAuthTokenGoogle::AddAuthData

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 223 · function

```
void FAuthTokenGoogle::AddAuthData(FString Key,const FString & Value)
```

AST · строки 223–226

```
225 Вызывает AuthData.Add(MoveTemp(Key), Value)
```

<a id="sym-554980"></a>

## FAuthTokenGoogle::AddAuthAttributes

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 247 · prototype

```
void FAuthTokenGoogle::AddAuthAttributes(const TSharedPtr<FJsonObject> & JsonUser)
```

[Разбор связанной реализации](symbols-0555.md#sym-554878)

<a id="sym-554981"></a>

## FGoogleOpenIDConfiguration::FGoogleOpenIDConfiguration

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 272 · function

```
FGoogleOpenIDConfiguration::FGoogleOpenIDConfiguration()
```

AST · строки 272–279

```
273 Инициализирует — : bInitialized(false) , AuthEndpoint(TEXT("https://accounts.google.com/o/oauth2/v2/auth")) , TokenEndpoint(TEXT("https://www.googleapis.com/oauth2/v4/token")) , UserInfoEndpoint(TEXT("https://www.googleapis.com/oauth2/v2/userinfo")) //"https://www.googleapis.com/userinfo/v2/me" , RevocationEndpoint(TEXT("https://accounts.google.com/o/oauth2/revoke"))
278 Пустое тело функции.
```

<a id="sym-554982"></a>

## FGoogleOpenIDConfiguration::IsValid

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 282 · function

```
bool FGoogleOpenIDConfiguration::IsValid() const
```

AST · строки 282–282

```
282 Возвращает bInitialized
```

<a id="sym-554983"></a>

## FGoogleOpenIDConfiguration::Parse

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 289 · function

```
bool FGoogleOpenIDConfiguration::Parse(const FString & InJsonStr)
```

AST · строки 289–297

```
291 Если (!InJsonStr.IsEmpty() && FromJson(InJsonStr))
293   Записывает в bInitialized значение true
296 Возвращает bInitialized
```

<a id="sym-554984"></a>

## FErrorGoogle::FErrorGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 337 · function

```
FErrorGoogle::FErrorGoogle()
```

AST · строки 337–339

```
338 Пустое тело функции.
```

<a id="sym-554985"></a>

## FErrorGoogle::ToDebugString

Plugins/Online/OnlineSubsystemGoogle/Source/Private/OnlineSubsystemGoogleTypes.h, строка 346 · function

```
FString FErrorGoogle::ToDebugString() const
```

AST · строки 346–346

```
346 Возвращает FString::Printf(TEXT("%s [Desc:%s]"), *Error, *Error_Description)
```

<a id="sym-554986"></a>

## FOnlineExternalUIGoogle::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 15 · function

```
bool FOnlineExternalUIGoogle::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 15–92

```
17 Объявляет — FString ErrorStr;
18 Объявляет — bool bStarted = false;
19 Если (ControllerIndex >= 0 && ControllerIndex < MAX_LOCAL_PLAYERS)
21   Объявляет — FOnlineIdentityGooglePtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleSubsystem->GetIdentityInterface());
22   Если (IdentityInt.IsValid())
24     Вызывает IdentityInt->RetrieveDiscoveryDocument([this, ControllerIndex, Delegate](bool bWasSuccessful) { FString ErrorStr; if (bWasSuccessful) { FOnlineIdentityGooglePtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleSubsystem->GetIdentityInterface()); IdentityInt->UpdateLoginURLWithEndpointData(); const FGoogleLoginURL& URLDetails = IdentityInt->GetLoginURLDetails(); if (URLDetails.IsValid()) { const FString RequestedURL = URLDetails.GetURL(); bool bShouldContinueLoginFlow = false; FOnLoginRedirectURL OnRedirectURLDelegate = FOnLoginRedirectURL::CreateRaw(this, &FOnlineExternalUIGoogle::OnLoginRedirectURL); FOnLoginFlowComplete OnExternalLoginFlowCompleteDelegate = FOnLoginFlowComplete::CreateRaw(this, &FOnlineExternalUIGoogle::OnExternalLoginFlowComplete, ControllerIndex, Delegate); TriggerOnLoginFlowUIRequiredDelegates(RequestedURL, OnRedirectURLDelegate, OnExternalLoginFlowCompleteDelegate, bShouldContinueLoginFlow); if (bShouldContinueLoginFlow) { return; } else { ErrorStr = TEXT("ShowLoginUI: Login Flow interrupted"); } } else { ErrorStr = TEXT("ShowLoginUI: Url Details not properly configured"); } } else { ErrorStr = TEXT("ShowLoginUI: Could not retrieve Discovery Document"); } FOnlineError Error; Error.SetFromErrorCode(TEXT("")); GoogleSubsystem->ExecuteNextTick([ControllerIndex, Delegate, Error = MoveTemp(Error)]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error); }); })
66     Записывает в bStarted значение true
68   Иначе
70     Записывает в ErrorStr значение TEXT("ShowLoginUI: Missing identity interface")
73 Иначе
75   Записывает в ErrorStr значение FString::Printf(TEXT("ShowLoginUI: Invalid controller index (%d)"), ControllerIndex)
78 Если (!bStarted)
80   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("%s"), *ErrorStr)
82   Объявляет — FOnlineError Error;
83   Вызывает Error.SetFromErrorCode(MoveTemp(ErrorStr))
85   Вызывает GoogleSubsystem->ExecuteNextTick([ControllerIndex, Delegate, Error = MoveTemp(Error)]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error); })
91 Возвращает bStarted
```

<a id="sym-554987"></a>

## FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 25 · function

```
FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40102(bool bWasSuccessful)
```

Лямбда AST · строки 25–65

```
24 Захват лямбды — [this, ControllerIndex, Delegate]
26 Объявляет — FString ErrorStr;
27 Если (bWasSuccessful)
29   Объявляет — FOnlineIdentityGooglePtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleSubsystem->GetIdentityInterface());
30   Вызывает IdentityInt->UpdateLoginURLWithEndpointData()
31   Объявляет — const FGoogleLoginURL& URLDetails = IdentityInt->GetLoginURLDetails();
32   Если (URLDetails.IsValid())
34     Объявляет — const FString RequestedURL = URLDetails.GetURL();
35     Объявляет — bool bShouldContinueLoginFlow = false;
36     Объявляет — FOnLoginRedirectURL OnRedirectURLDelegate = FOnLoginRedirectURL::CreateRaw(this, &FOnlineExternalUIGoogle::OnLoginRedirectURL);
37     Объявляет — FOnLoginFlowComplete OnExternalLoginFlowCompleteDelegate = FOnLoginFlowComplete::CreateRaw(this, &FOnlineExternalUIGoogle::OnExternalLoginFlowComplete, ControllerIndex, Delegate);
38     Вызывает TriggerOnLoginFlowUIRequiredDelegates(RequestedURL, OnRedirectURLDelegate, OnExternalLoginFlowCompleteDelegate, bShouldContinueLoginFlow)
39     Если (bShouldContinueLoginFlow)
41       Завершает вызов без значения
43     Иначе
45       Записывает в ErrorStr значение TEXT("ShowLoginUI: Login Flow interrupted")
48   Иначе
50     Записывает в ErrorStr значение TEXT("ShowLoginUI: Url Details not properly configured")
53 Иначе
55   Записывает в ErrorStr значение TEXT("ShowLoginUI: Could not retrieve Discovery Document")
58 Объявляет — FOnlineError Error;
59 Вызывает Error.SetFromErrorCode(TEXT(""))
61 Вызывает GoogleSubsystem->ExecuteNextTick([ControllerIndex, Delegate, Error = MoveTemp(Error)]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error); })
```

<a id="sym-554988"></a>

## FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40102::__anon4e5582e40202

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 62 · function

```
FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40102::__anon4e5582e40202()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [ControllerIndex, Delegate, Error = MoveTemp(Error)]
63 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error)
```

<a id="sym-554989"></a>

## FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40302

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 86 · function

```
FOnlineExternalUIGoogle::ShowLoginUI::__anon4e5582e40302()
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [ControllerIndex, Delegate, Error = MoveTemp(Error)]
87 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, Error)
```

<a id="sym-554990"></a>

## FOnlineExternalUIGoogle::OnLoginRedirectURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 94 · function

```
FLoginFlowResult FOnlineExternalUIGoogle::OnLoginRedirectURL(const FString & RedirectURL)
```

AST · строки 94–189

```
96 Объявляет — FLoginFlowResult Result;
97 Объявляет — FOnlineIdentityGooglePtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleSubsystem->GetIdentityInterface());
98 Если (IdentityInt.IsValid())
100   Объявляет — const FGoogleLoginURL& URLDetails = IdentityInt->GetLoginURLDetails();
101   Если (URLDetails.IsValid())
104     Если (!RedirectURL.Contains(FPlatformHttp::UrlEncode(URLDetails.LoginUrl)) && RedirectURL.StartsWith(URLDetails.LoginRedirectUrl))
106       Объявляет — TMap<FString, FString> ParamsMap;
109       Объявляет — FString URLPrefix;
110       Объявляет — FString ParamsOnly;
111       Если (!RedirectURL.Split(TEXT("?"), &URLPrefix, &ParamsOnly))
113         Записывает в ParamsOnly значение RedirectURL
116       Если (ParamsOnly[ParamsOnly.Len() - 1] == TEXT('#'))
118         Записывает в ParamsOnly[ParamsOnly.Len() - 1] значение TEXT('\0')
121       Объявляет — TArray<FString> Params;
122       Вызывает ParamsOnly.ParseIntoArray(Params, TEXT("&"))
123       Перебор — for (FString& Param : Params)
125         Объявляет — FString Key, Value;
126         Если (Param.Split(TEXT("="), &Key, &Value))
128           Вызывает ParamsMap.Add(Key, Value)
133       Объявляет — const FString* State = ParamsMap.Find(GOOGLE_STATE_TOKEN);
134       Если ((URLDetails.State.IsEmpty() && !State) || (!URLDetails.State.IsEmpty() && State && URLDetails.State == *State))
137         Объявляет — const FString* AccessToken = ParamsMap.Find(GOOGLE_ACCESS_TOKEN);
138         Если (AccessToken)
140           Записывает в Result.Error.bSucceeded значение true
141           Записывает в Result.Token значение *AccessToken
143         Иначе
145           Объявляет — const FString* ErrorCode = ParamsMap.Find(GOOGLE_ERRORCODE_TOKEN);
146           Если (ErrorCode)
148             Если (*ErrorCode == GOOGLE_ERRORCODE_DENY)
150               Записывает в Result.Error.ErrorRaw значение LOGIN_CANCELLED
151               Записывает в Result.Error.ErrorMessage значение FText::FromString(LOGIN_CANCELLED)
152               Записывает в Result.Error.ErrorCode значение LOGIN_CANCELLED
153               Записывает в Result.Error.ErrorMessage значение NSLOCTEXT("GoogleAuth", "GoogleAuthDeny", "Google Auth Denied")
154               Записывает в Result.NumericErrorCode значение -1
156             Иначе
158               Записывает в Result.Error.ErrorRaw значение RedirectURL
159               Записывает в Result.Error.ErrorCode значение *ErrorCode
161               Записывает в Result.Error.ErrorMessage значение NSLOCTEXT("GoogleAuth", "GoogleAuthError", "Google Auth Error")
163               Записывает в Result.NumericErrorCode значение 0
166           Иначе
169             Записывает в Result.Error.ErrorRaw значение LOGIN_ERROR_UNKNOWN
170             Записывает в Result.Error.ErrorMessage значение FText::FromString(LOGIN_ERROR_UNKNOWN)
171             Записывает в Result.Error.ErrorCode значение LOGIN_ERROR_UNKNOWN
172             Записывает в Result.NumericErrorCode значение -2
176       Иначе
179         Записывает в Result.Error.ErrorRaw значение LOGIN_ERROR_UNKNOWN
180         Записывает в Result.Error.ErrorMessage значение FText::FromString(LOGIN_ERROR_UNKNOWN)
181         Записывает в Result.Error.ErrorCode значение LOGIN_ERROR_UNKNOWN
182         Записывает в Result.NumericErrorCode значение -2
188 Возвращает Result
```

<a id="sym-554991"></a>

## FOnlineExternalUIGoogle::OnExternalLoginFlowComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 191 · function

```
void FOnlineExternalUIGoogle::OnExternalLoginFlowComplete(const FLoginFlowResult & Result,int ControllerIndex,const FOnLoginUIClosedDelegate Delegate)
```

AST · строки 191–219

```
193 Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("OnExternalLoginFlowComplete %s"), *Result.ToDebugString())
195 Объявляет — bool bStarted = false;
196 Если (Result.IsValid())
198   Объявляет — FOnlineIdentityGooglePtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityGoogle>(GoogleSubsystem->GetIdentityInterface());
199   Если (IdentityInt.IsValid())
201     Записывает в bStarted значение true
203     Объявляет — FOnLoginCompleteDelegate CompletionDelegate;
204     Записывает в CompletionDelegate значение FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineExternalUIGoogle::OnAccessTokenLoginComplete, Delegate)
206     Объявляет — FAuthTokenGoogle AuthToken(Result.Token, EGoogleExchangeToken::GoogleExchangeToken);
207     Вызывает IdentityInt->Login(ControllerIndex, AuthToken, CompletionDelegate)
211 Если (!bStarted)
213   Объявляет — FOnlineError LoginFlowError = Result.Error;
214   Вызывает GoogleSubsystem->ExecuteNextTick([ControllerIndex, LoginFlowError, Delegate]() { Delegate.ExecuteIfBound(nullptr, ControllerIndex, LoginFlowError); })
```

<a id="sym-554992"></a>

## FOnlineExternalUIGoogle::OnExternalLoginFlowComplete::__anon4e5582e40402

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 215 · function

```
FOnlineExternalUIGoogle::OnExternalLoginFlowComplete::__anon4e5582e40402()
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [ControllerIndex, LoginFlowError, Delegate]
216 Вызывает Delegate.ExecuteIfBound(nullptr, ControllerIndex, LoginFlowError)
```

<a id="sym-554993"></a>

## FOnlineExternalUIGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 221 · function

```
void FOnlineExternalUIGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

AST · строки 221–228

```
223 Объявляет — FUniqueNetIdPtr StrongUserId = UserId.AsShared();
224 Вызывает GoogleSubsystem->ExecuteNextTick([StrongUserId, LocalUserNum, bWasSuccessful, Delegate]() { Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful)); })
```

<a id="sym-554994"></a>

## FOnlineExternalUIGoogle::OnAccessTokenLoginComplete::__anon4e5582e40502

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.cpp, строка 225 · function

```
FOnlineExternalUIGoogle::OnAccessTokenLoginComplete::__anon4e5582e40502()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [StrongUserId, LocalUserNum, bWasSuccessful, Delegate]
226 Вызывает Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful))
```

<a id="sym-554995"></a>

## FOnlineExternalUIGoogle::~FOnlineExternalUIGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.h, строка 35 · function

```
FOnlineExternalUIGoogle::~FOnlineExternalUIGoogle()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-554996"></a>

## FOnlineExternalUIGoogle::ShowLoginUI

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.h, строка 40 · prototype

```
bool FOnlineExternalUIGoogle::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0555.md#sym-554986)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-554997"></a>

## FOnlineExternalUIGoogle::OnLoginRedirectURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.h, строка 50 · prototype

```
FLoginFlowResult FOnlineExternalUIGoogle::OnLoginRedirectURL(const FString & RedirectURL)
```

[Разбор связанной реализации](symbols-0555.md#sym-554990)

Комментарий исходника

```
Delegate fired when redirect URLs from the login flow are passed back for parsing
We are looking for the success or error completion state from Google to grab the access token or complete the flow

@param RedirectURL URL received from the login flow for parsing
```

<a id="sym-554998"></a>

## FOnlineExternalUIGoogle::OnExternalLoginFlowComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.h, строка 59 · prototype

```
void FOnlineExternalUIGoogle::OnExternalLoginFlowComplete(const FLoginFlowResult & Result,int ControllerIndex,const FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554991)

Комментарий исходника

```
Delegate fired when the login flow is complete

@param Result final result of the login flow action
@param ControllerIndex index of the local user initiating the request
@param Delegate UI closed delegate to fire, completing the external UIs part in the login process
```

<a id="sym-554999"></a>

## FOnlineExternalUIGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineExternalUIInterfaceGoogleRest.h, строка 70 · prototype

```
void FOnlineExternalUIGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0555.md#sym-554993)

Комментарий исходника

```
Delegate fired when the Google identity interface has completed login using the token retrieved from the login flow

@param LocalUserNum index of the local user initiating the request
@param bWasSuccessful was the login call successful
@param UserId user id of the logged in user, or null if login failed
@param Error error string if applicable
@param Delegate UI closed delegate to fire, completing the external UIs part in the login process
```

<a id="sym-555000"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 10 · function

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 10–36

```
11 Инициализирует — : FOnlineIdentityGoogleCommon(InSubsystem) , bHasLoginOutstanding(false)
14 Если (!GConfig->GetString(TEXT("OnlineSubsystemGoogle"), TEXT("ClientSecret"), ClientSecret, GEngineIni))
16   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing ClientSecret= in [OnlineSubsystemGoogle] of DefaultEngine.ini"))
18 Если (!GConfig->GetString(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("LoginRedirectUrl"), LoginURLDetails.LoginRedirectUrl, GEngineIni))
20   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing LoginRedirectUrl= in [OnlineSubsystemGoogle.OnlineIdentityGoogle] of DefaultEngine.ini"))
22 Если (!GConfig->GetInt(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("RedirectPort"), LoginURLDetails.RedirectPort, GEngineIni))
24   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Missing RedirectPort= in [OnlineSubsystemGoogle.OnlineIdentityGoogle] of DefaultEngine.ini"))
27 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("LoginDomains"), LoginDomains, GEngineIni)
29 Записывает в LoginURLDetails.ClientId значение InSubsystem->GetAppId()
32 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("ScopeFields"), LoginURLDetails.ScopeFields, GEngineIni)
34 Вызывает LoginURLDetails.ScopeFields.AddUnique(TEXT(GOOGLE_PERM_PUBLIC_PROFILE))
35 Записывает в LoginURLDetails.bRequestOfflineAccess значение ShouldRequestOfflineAccess()
```

