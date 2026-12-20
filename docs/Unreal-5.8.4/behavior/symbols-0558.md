# Записи 557001–558000

[По модулям](README.md) · [Предыдущий том](symbols-0557.md) · [Следующий том](symbols-0559.md)

<a id="sym-557001"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2007 · function

```
FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers(FOnlineSubsystemTencent * InSubsystem,const TArray<FReportPlayedWithUser> & InUsersReported,const FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete & InCompletionDelegate)
```

AST · строки 2007–2012

```
2008 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsReportPlayedWithUserListResult}) , CompletionDelegate(InCompletionDelegate)
2011 Вызывает TaskResult.UsersReported.Append(InUsersReported)
```

<a id="sym-557002"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2014 · function

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::Initialize()
```

AST · строки 2014–2057

```
2016 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
2017 Если (TaskResult.UsersReported.Num() > 0)
2019   Если (TaskResult.UsersReported.Num() < kRailMaxPlayedWithUsersCount)
2021     Если (rail::IRailFriends* const RailFriends = RailSdkWrapper::Get().RailFriends())
2023       Вызывает FOnlineAsyncTaskRail::Initialize()
2025       Объявляет — rail::RailArray<rail::RailUserPlayedWith> RailPlayedWith(TaskResult.UsersReported.Num());
2026       Перебор — for (const FReportPlayedWithUser& UserReport : TaskResult.UsersReported)
2028         Объявляет — rail::RailUserPlayedWith PlayedWith;
2029         Записывает в PlayedWith.rail_id значение StaticCastSharedRef<const FUniqueNetIdRail>(UserReport.UserId)->RailID
2030         Если (UserReport.PresenceStr.Len() < kRailMaxPlayedWithUserContentLen)
2032           Вызывает ToRailString(UserReport.PresenceStr, PlayedWith.user_rich_content)
2035         Вызывает RailPlayedWith.push_back(PlayedWith)
2038       Записывает в Result значение RailFriends->AsyncReportPlayedWithUserList(RailPlayedWith, RailString())
2041   Иначе
2043     Вызывает UE_LOG_ONLINE(Warning, TEXT("Too many users to report to RailSDK %d"), TaskResult.UsersReported.Num())
2046 Иначе
2048   Вызывает UE_LOG_ONLINE(Warning, TEXT("Report users called with empty user list"))
2051 Если (Result != rail::RailResult::kSuccess)
2053   Вызывает ParseRailResult(Result, TaskResult.Error)
2054   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2055   Записывает в bIsComplete значение true
```

<a id="sym-557003"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2059 · function

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2059–2062

```
2061 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-557004"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2064 · function

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 2064–2067

```
2066 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557005"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2069 · function

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 2069–2080

```
2071 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEvent"))
2072 Выбор ветви — switch (event_id)
2074   Ветка rail::kRailEventFriendsReportPlayedWithUserListResult
2075     Вызывает OnRailEventReportPlayedWithUsers(static_cast<rail_event::RailFriendsReportPlayedWithUserListResult *>(param))
2076     Выходит из ближайшего цикла или switch — break;
2077   Ветка default
2078     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557006"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEventReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2082 · function

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEventReportPlayedWithUsers(const rail::rail_event::RailFriendsReportPlayedWithUserListResult * PlayedWithUsersResult)
```

AST · строки 2082–2089

```
2084 Вызывает ParseRailResult(PlayedWithUsersResult, TaskResult.Error)
2085 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventReportPlayedWithUsers Result: %s"), *TaskResult.Error.ToLogString())
2087 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2088 Записывает в bIsComplete значение true
```

<a id="sym-557007"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2091 · function

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList(FOnlineSubsystemTencent * InSubsystem,const FOnOnlineAsyncTaskRailQueryPlayedWithFriendsListComplete & InCompletionDelegate)
```

AST · строки 2091–2096

```
2092 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsQueryPlayedWithFriendsListResult}) , CompletionDelegate(InCompletionDelegate)
2094 Пустое тело функции.
```

<a id="sym-557008"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2098 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Initialize()
```

AST · строки 2098–2114

```
2100 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
2102 Если (rail::IRailFriends* const RailFriends = RailSdkWrapper::Get().RailFriends())
2104   Вызывает FOnlineAsyncTaskRail::Initialize()
2105   Записывает в Result значение RailFriends->AsyncQueryPlayedWithFriendsList(RailString())
2108 Если (Result != rail::RailResult::kSuccess)
2110   Вызывает ParseRailResult(Result, TaskResult.Error)
2111   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2112   Записывает в bIsComplete значение true
```

<a id="sym-557009"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2116 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2116–2119

```
2118 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-557010"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2121 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 2121–2124

```
2123 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557011"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2126 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 2126–2137

```
2128 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEvent"))
2129 Выбор ветви — switch (event_id)
2131   Ветка rail::kRailEventFriendsQueryPlayedWithFriendsListResult
2132     Вызывает OnRailEventPlayedWithFriendsList(static_cast<rail_event::RailFriendsQueryPlayedWithFriendsListResult*>(param))
2133     Выходит из ближайшего цикла или switch — break;
2134   Ветка default
2135     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557012"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEventPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2139 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEventPlayedWithFriendsList(const rail::rail_event::RailFriendsQueryPlayedWithFriendsListResult * PlayedFriendsList)
```

AST · строки 2139–2157

```
2141 Вызывает ParseRailResult(PlayedFriendsList, TaskResult.Error)
2142 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventPlayedWithFriendsList Result: %s"), *TaskResult.Error.ToLogString())
2144 Если (PlayedFriendsList)
2146   Цикл — for (uint32 RailIdx = 0; RailIdx < PlayedFriendsList->played_with_friends_list.size(); ++RailIdx)
2148     Если (PlayedFriendsList->played_with_friends_list[RailIdx] != kInvalidRailId)
2150       Вызывает TaskResult.UsersPlayedWith.Add(FUniqueNetIdRail::Create(PlayedFriendsList->played_with_friends_list[RailIdx]))
2155 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2156 Записывает в bIsComplete значение true
```

<a id="sym-557013"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2159 · function

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime(FOnlineSubsystemTencent * InSubsystem,const TArray<FUniqueNetIdRef> & InUserIds,const FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete & InCompletionDelegate)
```

AST · строки 2159–2164

```
2160 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsQueryPlayedWithFriendsTimeResult}) , CompletionDelegate(InCompletionDelegate)
2163 Вызывает TaskResult.UserIds.Append(InUserIds)
```

<a id="sym-557014"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2166 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Initialize()
```

AST · строки 2166–2189

```
2168 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
2170 Если (rail::IRailFriends* const RailFriends = RailSdkWrapper::Get().RailFriends())
2172   Вызывает FOnlineAsyncTaskRail::Initialize()
2174   Объявляет — rail::RailArray<rail::RailID> RailIds;
2175   Перебор — for (const FUniqueNetIdRef& UserId : TaskResult.UserIds)
2177     Вызывает RailIds.push_back(StaticCastSharedRef<const FUniqueNetIdRail>(UserId)->RailID)
2180   Записывает в Result значение RailFriends->AsyncQueryPlayedWithFriendsTime(RailIds, RailString())
2183 Если (Result != rail::RailResult::kSuccess)
2185   Вызывает ParseRailResult(Result, TaskResult.Error)
2186   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2187   Записывает в bIsComplete значение true
```

<a id="sym-557015"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2191 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Finalize()
```

Передаёт управление FOnlineAsyncTaskRail::Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2191–2194

```
2193 Вызывает FOnlineAsyncTaskRail::Finalize()
```

<a id="sym-557016"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2196 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 2196–2199

```
2198 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557017"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2201 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

AST · строки 2201–2212

```
2203 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEvent"))
2204 Выбор ветви — switch (event_id)
2206   Ветка rail::kRailEventFriendsQueryPlayedWithFriendsTimeResult
2207     Вызывает OnRailEventPlayedWithFriendsTime(static_cast<rail_event::RailFriendsQueryPlayedWithFriendsTimeResult *>(param))
2208     Выходит из ближайшего цикла или switch — break;
2209   Ветка default
2210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557018"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEventPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2214 · function

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEventPlayedWithFriendsTime(const rail::rail_event::RailFriendsQueryPlayedWithFriendsTimeResult * PlayedTimeResult)
```

AST · строки 2214–2233

```
2216 Вызывает ParseRailResult(PlayedTimeResult, TaskResult.Error)
2217 Вызывает UE_LOG_ONLINE(Log, TEXT("OnRailEventPlayedWithFriendsTime Result: %s"), *TaskResult.Error.ToLogString())
2219 Если (PlayedTimeResult)
2221   Цикл — for (uint32 RailIdx = 0; RailIdx < PlayedTimeResult->played_with_friends_time_list.size(); ++RailIdx)
2223     Объявляет — const RailPlayedWithFriendsTimeItem& FriendItem = PlayedTimeResult->played_with_friends_time_list[RailIdx];
2224     Если (FriendItem.rail_id != kInvalidRailId)
2226       Вызывает TaskResult.LastPlayedWithUsers.Emplace(FUniqueNetIdRail::Create(FriendItem.rail_id), FDateTime::FromUnixTimestamp(FriendItem.play_time))
2231 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2232 Записывает в bIsComplete значение true
```

<a id="sym-557019"></a>

## FOnlineAsyncTaskRailRequestAllAssets::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2235 · function

```
void FOnlineAsyncTaskRailRequestAllAssets::Initialize()
```

AST · строки 2235–2255

```
2237 Объявляет — rail::RailResult Result = rail::RailResult::kErrorUnknown;
2238 Если (rail::IRailAssets* const RailAssets = RailSdkWrapper::Get().RailAssets())
2240   Вызывает FOnlineAsyncTaskRail::Initialize()
2241   Объявляет — rail::RailString UserData;
2242   Записывает в Result значение RailAssets->AsyncRequestAllAssets(UserData)
2244 Иначе
2246   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskRailRequestAllAssets: Could not find IRailAssets"))
2249 Если (Result != rail::RailResult::kSuccess)
2251   Вызывает ParseRailResult(Result, TaskResult.Error)
2252   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2253   Записывает в bIsComplete значение true
```

<a id="sym-557020"></a>

## FOnlineAsyncTaskRailRequestAllAssets::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2257 · function

```
void FOnlineAsyncTaskRailRequestAllAssets::TriggerDelegates()
```

AST · строки 2257–2261

```
2259 Вызывает FOnlineAsyncTaskRail::TriggerDelegates()
2260 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557021"></a>

## FOnlineAsyncTaskRailRequestAllAssets::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2263 · function

```
void FOnlineAsyncTaskRailRequestAllAssets::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

AST · строки 2263–2272

```
2265 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailRequestAllAssets::OnRailEvent"))
2266 Выбор ветви — switch (EventId)
2268   Ветка rail::kRailEventAssetsRequestAllAssetsFinished
2269     Вызывает OnRailRequestAllAssetsFinished(static_cast<rail_event::RequestAllAssetsFinished*>(Param))
2270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557022"></a>

## FOnlineAsyncTaskRailRequestAllAssets::OnRailRequestAllAssetsFinished

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2274 · function

```
void FOnlineAsyncTaskRailRequestAllAssets::OnRailRequestAllAssetsFinished(const rail::rail_event::RequestAllAssetsFinished * AssetsResponse)
```

AST с фрагментами · строки 2274–2292

```
2276 Вызывает ParseRailResult(AssetsResponse, TaskResult.Error)
2277 Если (TaskResult.Error.WasSuccessful())
2279   Объявляет — const rail::RailArray<rail::RailAssetInfo>& AssetInfos(AssetsResponse->assetinfo_list);
2280   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("RequestAllAssets: %u assets"), AssetInfos.size())
2281   Цикл — for (uint32 AssetIndex = 0; AssetIndex < AssetInfos.size(); ++AssetIndex)
2283     Объявляет — const rail::RailAssetInfo& AssetInfo(AssetInfos[AssetIndex]);
2284     Вызывает UE_LOG_ONLINE_PURCHASE(VeryVerbose, TEXT(" %u: %s"), AssetIndex, *RailAssetInfoToJsonString(AssetInfo))
2287   Вызывает RailAssetInfosToPurchaseReceipt(*UserId, AssetInfos, TaskResult.PurchaseReceipt)
2290 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2291 Записывает в bIsComplete значение true
```

<a id="sym-557023"></a>

## FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2294 · function

```
FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailAssetsChanged * InParams)
```

AST · строки 2294–2298

```
2295 Инициализирует — : FOnlineAsyncEventRail(InSubsystem)
2296 Пустое тело функции.
```

<a id="sym-557024"></a>

## FOnlineAsyncEventRailAssetsChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2300 · function

```
void FOnlineAsyncEventRailAssetsChanged::TriggerDelegates()
```

AST · строки 2300–2328

```
2302 Объявляет — IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
2303 Объявляет — FOnlinePurchaseTencentPtr PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseTencent>(Subsystem->GetPurchaseInterface());
2304 Если (LIKELY(IdentityInt.IsValid() && PurchaseInt.IsValid()))
2306   Объявляет — const FUniqueNetIdPtr UniqueNetId = GetFirstSignedInUser(IdentityInt);
2307   Если (UniqueNetId.IsValid())
2309     Объявляет — const ELoginStatus::Type LoginStatus = IdentityInt->GetLoginStatus(*UniqueNetId);
2310     Если (LoginStatus == ELoginStatus::LoggedIn)
2312       Вызывает PurchaseInt->OnRailAssetsChanged(*UniqueNetId)
2314     Иначе
2316       Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncEventRailAssetsChanged: User %s is not logged in, status is %s"), *UniqueNetId->ToDebugString(), ELoginStatus::ToString(LoginStatus))
2319   Иначе
2321     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncEventRailAssetsChanged: No signed in user"))
2324 Иначе
2326   Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncEventRailAssetsChanged: Missing identity or purchase interface"))
```

<a id="sym-557025"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2330 · function

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::Initialize()
```

AST · строки 2330–2353

```
2332 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailSetSessionMetadata::Initialize"))
2334 Объявляет — rail::IRailInGamePurchase* const RailInGamePurchase = RailSdkWrapper::Get().RailInGamePurchase();
2335 Если (RailInGamePurchase)
2337   Вызывает FOnlineAsyncTaskRail::Initialize()
2338   Объявляет — rail::RailString UserData;
2339   Объявляет — const rail::RailResult RailResult = RailInGamePurchase->AsyncRequestAllPurchasableProducts(UserData);
2340   Вызывает ParseRailResult(RailResult, TaskResult.Error)
2342 Иначе
2344   Вызывает TaskResult.Error.SetFromErrorCode(TEXT("missing RailInGamePurchase"))
2347 Если (!TaskResult.Error.WasSuccessful())
2349   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskRailRequestAllPurchasableProducts::Initialize failed with result=[%s]"), *TaskResult.Error.ToLogString())
2350   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2351   Записывает в bIsComplete значение true
```

<a id="sym-557026"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2355 · function

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 2355–2358

```
2357 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557027"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2360 · function

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

AST · строки 2360–2371

```
2362 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailEvent"))
2363 Выбор ветви — switch (EventId)
2365   Ветка rail::kRailEventInGamePurchaseAllPurchasableProductsInfoReceived
2366     Вызывает OnRailRequestAllPurchasableProductsResponse(static_cast<rail_event::RailInGamePurchaseRequestAllPurchasableProductsResponse*>(Param))
2367     Выходит из ближайшего цикла или switch — break;
2368   Ветка default
2369     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557028"></a>

## AdjustPriceForLocalization

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2373 · function

```
int32 AdjustPriceForLocalization(const FString & InCurrencyCode,const double InPrice)
```

AST · строки 2373–2383

```
2376 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2377 Объявляет — const FCulture& Culture = *I18N.GetCurrentCulture();
2379 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(InCurrencyCode);
2380 Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
2381 Объявляет — double FormattedPrice = InPrice * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
2382 Возвращает FMath::TruncToInt(FormattedPrice + 0.5)
```

<a id="sym-557029"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailRequestAllPurchasableProductsResponse

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2385 · function

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailRequestAllPurchasableProductsResponse(rail::rail_event::RailInGamePurchaseRequestAllPurchasableProductsResponse * Response)
```

AST с фрагментами · строки 2385–2444

```
2387 Вызывает ParseRailResult(Response, TaskResult.Error)
2388 Если (TaskResult.Error.WasSuccessful())
2390   Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
2391   Вызывает TaskResult.Offers.Reserve(Response->purchasable_products.size())
2392   Цикл — for (int32 Index = 0; Index < Response->purchasable_products.size(); ++Index)
2394     Объявляет — const rail::RailPurchaseProductInfo& ProductInfo(Response->purchasable_products[Index]);
2396     Объявляет — FOnlineStoreOfferRef StoreOffer = MakeShared<FOnlineStoreOffer>();
2397     Операция — static_assert(std::is_same_v<decltype(ProductInfo.product_id), uint32>, "Change how we construct string from ProductInfo.product_id");
2398     Записывает в StoreOffer->OfferId значение FString::Printf(TEXT("%u"), ProductInfo.product_id)
2399     Записывает в StoreOffer->Title значение FText::FromString(LexToString(ProductInfo.name))
2400     Записывает в StoreOffer->Description значение FText::FromString(LexToString(ProductInfo.description))
2401     Записывает в StoreOffer->LongDescription значение StoreOffer->Description
2402     Записывает в StoreOffer->CurrencyCode значение LexToString(ProductInfo.currency_type)
2403     Записывает в StoreOffer->RegularPrice значение AdjustPriceForLocalization(StoreOffer->CurrencyCode, ProductInfo.original_price)
2405     Выбор ветви — switch (ProductInfo.discount.type)
2407       Ветка kPurchaseProductDiscountTypeInvalid
2408         Выходит из ближайшего цикла или switch — break;
2409       Ветка kPurchaseProductDiscountTypeNone
2410         Записывает в StoreOffer->NumericPrice значение AdjustPriceForLocalization(StoreOffer->CurrencyCode, ProductInfo.original_price)
2411         Выходит из ближайшего цикла или switch — break;
2412       Ветка kPurchaseProductDiscountTypePermanent
2413         Записывает в StoreOffer->NumericPrice значение AdjustPriceForLocalization(StoreOffer->CurrencyCode, ProductInfo.discount.discount_price)
2414         Выходит из ближайшего цикла или switch — break;
2415       Ветка kPurchaseProductDiscountTypeTimed
2417         Объявляет — const FDateTime UtcStartTime = FDateTime::FromUnixTimestamp(ProductInfo.discount.start_time);
2418         Объявляет — const FDateTime UtcEndTime = FDateTime::FromUnixTimestamp(ProductInfo.discount.end_time);
2419         Если (UtcNow >= UtcStartTime && UtcNow <= UtcEndTime)
2421           Записывает в StoreOffer->NumericPrice значение AdjustPriceForLocalization(StoreOffer->CurrencyCode, ProductInfo.discount.discount_price)
2423         Иначе
2425           Записывает в StoreOffer->NumericPrice значение AdjustPriceForLocalization(StoreOffer->CurrencyCode, ProductInfo.original_price)
2428         Если (UtcNow < UtcStartTime)
2430           Записывает в StoreOffer->ExpirationDate значение UtcStartTime
2432         Иначе
2432           Если (UtcNow < UtcEndTime)
2434             Записывает в StoreOffer->ExpirationDate значение UtcEndTime
2436         Выходит из ближайшего цикла или switch — break;
2439     Вызывает TaskResult.Offers.Emplace(StoreOffer)
2442 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2443 Записывает в bIsComplete значение true
```

<a id="sym-557030"></a>

## FOnlineAsyncTaskRailPurchaseProducts::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2446 · function

```
void FOnlineAsyncTaskRailPurchaseProducts::Initialize()
```

AST · строки 2446–2486

```
2448 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineAsyncTaskRailPurchaseProducts::Initialize"))
2450 Объявляет — rail::IRailInGamePurchase* const RailInGamePurchase = RailSdkWrapper::Get().RailInGamePurchase();
2451 Если (RailInGamePurchase)
2453   Вызывает FOnlineAsyncTaskRail::Initialize()
2455   Объявляет — rail::RailArray<rail::RailProductItem> RailProductItems;
2456   Перебор — for (const FPurchaseCheckoutRequest::FPurchaseOfferEntry& OfferEntry : CheckoutRequest.PurchaseOffers)
2458     Объявляет — rail::RailProductItem ProductItem;
2459     Записывает в ProductItem.product_id значение FCString::Atoi(*OfferEntry.OfferId)
2460     Записывает в ProductItem.quantity значение OfferEntry.Quantity
2461     Вызывает RailProductItems.push_back(ProductItem)
2464   Объявляет — rail::RailString UserData;
2465   Объявляет — const rail::RailResult RailResult = RailInGamePurchase->AsyncPurchaseProductsToAssets(RailProductItems, UserData);
2466   Если (RailResult == rail::kSuccess)
2468     Записывает в TaskResult.Error.bSucceeded значение true
2470   Иначе
2472     Вызывает HandlePurchaseProductsResult(RailResult)
2475 Иначе
2477   Вызывает TaskResult.Error.SetFromErrorCode(TEXT("com.epicgames.purchase.missing_ingamepurchase"))
2480 Если (!TaskResult.Error.bSucceeded)
2482   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskRailPurchaseProducts::Initialize failed with result=[%s]"), *TaskResult.Error.ToLogString())
2483   Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2484   Записывает в bIsComplete значение true
```

<a id="sym-557031"></a>

## FOnlineAsyncTaskRailPurchaseProducts::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2488 · function

```
void FOnlineAsyncTaskRailPurchaseProducts::TriggerDelegates()
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами TaskResult. Сам вызов записан как отдельная инструкция.

AST · строки 2488–2491

```
2490 Вызывает CompletionDelegate.ExecuteIfBound(TaskResult)
```

<a id="sym-557032"></a>

## FOnlineAsyncTaskRailPurchaseProducts::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2493 · function

```
void FOnlineAsyncTaskRailPurchaseProducts::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

AST · строки 2493–2504

```
2495 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskRailPurchaseProducts::OnRailEvent"))
2496 Выбор ветви — switch (EventId)
2498   Ветка rail::kRailEventInGamePurchasePurchaseProductsToAssetsResult
2499     Вызывает OnRailPurchaseProductsToAssetsResult(static_cast<rail_event::RailInGamePurchasePurchaseProductsToAssetsResponse*>(Param))
2500     Выходит из ближайшего цикла или switch — break;
2501   Ветка default
2502     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-557033"></a>

## FOnlineAsyncTaskRailPurchaseProducts::HandlePurchaseProductsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2506 · function

```
void FOnlineAsyncTaskRailPurchaseProducts::HandlePurchaseProductsResult(const TOptional<rail::RailResult> RailResult)
```

AST · строки 2506–2543

```
2508 Записывает в TaskResult.Error.bSucceeded значение false
2509 Если (RailResult.IsSet())
2511   Записывает в TaskResult.Error.ErrorRaw значение FString::Printf(TEXT("0x%08x"), static_cast<int32>(RailResult.GetValue()))
2512   Выбор ветви — switch (RailResult.GetValue())
2514     Ветка rail::kErrorInGamePurchasePaymentCancle
2516       Вызывает TaskResult.Error.SetFromErrorCode(TEXT("com.epicgames.catalog_helper.user_cancelled"))
2517       Выходит из ближайшего цикла или switch — break;
2519     Ветка rail::kErrorInGamePurchaseProductInfoExpired
2520     Ветка rail::kErrorInGamePurchaseProductIsNotExist
2522       Вызывает TaskResult.Error.SetFromErrorCode(TEXT("com.epicgames.purchase.offers_out_of_date"))
2523       Выходит из ближайшего цикла или switch — break;
2525     Ветка rail::kErrorInGamePurchasePaymentFailed
2526     Ветка rail::kErrorInGamePurchaseAcquireSessionTicketFailed
2527     Ветка rail::kErrorInGamePurchaseParseWebContentFaild
2528     Ветка rail::kErrorInGamePurchaseOrderIDIsNotExist
2529     Ветка rail::kErrorInGamePurchasePreparePaymentRequestTimeout
2530     Ветка rail::kErrorInGamePurchaseCreateOrderFailed
2531     Ветка rail::kErrorInGamePurchaseQueryOrderFailed
2532     Ветка rail::kErrorInGamePurchaseFinishOrderFailed
2533     Ветка rail::kErrorInGamePurchaseCreatePaymentBrowserFailed
2534     Ветка default
2535       Вызывает TaskResult.Error.SetFromErrorCode(TEXT("com.epicgames.purchase.failure"))
2536       Выходит из ближайшего цикла или switch — break;
2539 Иначе
2541   Вызывает TaskResult.Error.SetFromErrorCode(TEXT("com.epicgames.purchase.noresponse"))
```

<a id="sym-557034"></a>

## FOnlineAsyncTaskRailPurchaseProducts::OnRailPurchaseProductsToAssetsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.cpp, строка 2545 · function

```
void FOnlineAsyncTaskRailPurchaseProducts::OnRailPurchaseProductsToAssetsResult(rail::rail_event::RailInGamePurchasePurchaseProductsToAssetsResponse * Response)
```

AST с фрагментами · строки 2545–2573

```
2548 Если (Response && Response->result == rail::kSuccess)
2550   Записывает в TaskResult.PurchaseReceipt значение MakeShared<FPurchaseReceipt>()
2552   Объявляет — const rail::RailArray<rail::RailAssetInfo>& AssetInfos(Response->delivered_assets);
2553   Вызывает RailAssetInfosToPurchaseReceipt(*UserId, AssetInfos, *TaskResult.PurchaseReceipt)
2555   Объявляет — FString OrderId = LexToString(Response->order_id);
2556   Объявляет — FString DeliveredAssetsLogString;
2557   Цикл — for (uint32 AssetIndex = 0; AssetIndex < AssetInfos.size(); ++AssetIndex)
2559     Если (AssetIndex != 0)
2561       Обновляет DeliveredAssetsLogString операцией += с TEXT(",")
2563     Обновляет DeliveredAssetsLogString операцией += с RailAssetInfoToJsonString(AssetInfos[AssetIndex])
2565   Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("PurchaseProductsToAssets: Successful with OrderId=[%s] DeliveredAssets=[%s]"), *OrderId, *DeliveredAssetsLogString)
2567 Иначе
2569   Вызывает HandlePurchaseProductsResult(Response ? Response->result : TOptional<rail::RailResult>())
2571 Записывает в bWasSuccessful значение TaskResult.Error.WasSuccessful()
2572 Записывает в bIsComplete значение true
```

<a id="sym-557035"></a>

## FOnlineAsyncTaskRail::FOnlineAsyncTaskRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 37 · prototype

```
FOnlineAsyncTaskRail::FOnlineAsyncTaskRail()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557036"></a>

## FOnlineAsyncTaskRail::FOnlineAsyncTaskRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 38 · function

```
FOnlineAsyncTaskRail::FOnlineAsyncTaskRail(FOnlineSubsystemTencent * InSubsystem,TSet<rail::RAIL_EVENT_ID> InRegisteredRailEvents)
```

AST · строки 38–42

```
39 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , RegisteredRailEvents(InRegisteredRailEvents)
41 Пустое тело функции.
```

<a id="sym-557037"></a>

## FOnlineAsyncTaskRail::~FOnlineAsyncTaskRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 44 · prototype

```
FOnlineAsyncTaskRail::~FOnlineAsyncTaskRail()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557038"></a>

## FOnlineAsyncTaskRail::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 47 · prototype

```
void FOnlineAsyncTaskRail::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556880)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557039"></a>

## FOnlineAsyncTaskRail::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 48 · prototype

```
void FOnlineAsyncTaskRail::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556882)

<a id="sym-557040"></a>

## FOnlineAsyncTaskRail::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 49 · prototype

```
void FOnlineAsyncTaskRail::Tick()
```

[Разбор связанной реализации](symbols-0557.md#sym-556881)

<a id="sym-557041"></a>

## FOnlineAsyncTaskRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 60 · prototype

```
void FOnlineAsyncTaskRail::ParseRailResult(rail::RailResult InResult,FOnlineError & OutOnlineError) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556883)

Комментарий исходника

```
Convert a raw Rail result into something resembling an FOnlineError

@param InResult any rail result
@param OutOnlineError the converted error result
```

<a id="sym-557042"></a>

## FOnlineAsyncTaskRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 68 · prototype

```
void FOnlineAsyncTaskRail::ParseRailResult(const rail::EventBase * InResult,FOnlineError & OutOnlineError) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556884)

Комментарий исходника

```
Parse a Rail event into something resembling an FOnlineError

@param InResult any rail event
@param OutOnlineError the converted error result
```

<a id="sym-557043"></a>

## FOnlineAsyncEventRail::FOnlineAsyncEventRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 85 · prototype

```
FOnlineAsyncEventRail::FOnlineAsyncEventRail()
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557044"></a>

## FOnlineAsyncEventRail::FOnlineAsyncEventRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 86 · function

```
FOnlineAsyncEventRail::FOnlineAsyncEventRail(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 86–89

```
87 Инициализирует — : FOnlineAsyncEvent(InSubsystem)
88 Пустое тело функции.
```

<a id="sym-557045"></a>

## FOnlineAsyncEventRail::~FOnlineAsyncEventRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 91 · prototype

```
FOnlineAsyncEventRail::~FOnlineAsyncEventRail()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557046"></a>

## FOnlineAsyncEventRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 99 · prototype

```
void FOnlineAsyncEventRail::ParseRailResult(rail::RailResult InResult,FOnlineError & OutOnlineError) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556885)

Комментарий исходника

```
Convert a raw Rail result into something resembling an FOnlineError

@param InResult any rail result
@param OutOnlineError the converted error result
```

<a id="sym-557047"></a>

## FOnlineAsyncEventRail::ParseRailResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 107 · prototype

```
void FOnlineAsyncEventRail::ParseRailResult(const rail::EventBase * InResult,FOnlineError & OutOnlineError) const
```

[Разбор связанной реализации](symbols-0557.md#sym-556886)

Комментарий исходника

```
Parse a Rail event into something resembling an FOnlineError

@param InResult any rail event
@param OutOnlineError the converted error result
```

<a id="sym-557048"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 115 · prototype

```
FOnlineAsyncTaskRailAcquireSessionTicket::DECLARE_DELEGATE_TwoParams(FCompletionDelegate,const FOnlineError &,const FString &)
```

Явное объявление · строки 115–115

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompletionDelegate,const FOnlineError &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-557049"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::FOnlineAsyncTaskRailAcquireSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 117 · prototype

```
FOnlineAsyncTaskRailAcquireSessionTicket::FOnlineAsyncTaskRailAcquireSessionTicket()
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557050"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::FOnlineAsyncTaskRailAcquireSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 118 · function

```
FOnlineAsyncTaskRailAcquireSessionTicket::FOnlineAsyncTaskRailAcquireSessionTicket(FOnlineSubsystemTencent * InSubsystem,rail::RailID InPlayerId,const FCompletionDelegate & InCompletionDelegate)
```

AST · строки 118–123

```
119 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventSessionTicketGetSessionTicket}) , PlayerId(InPlayerId) , CompletionDelegate(InCompletionDelegate)
122 Пустое тело функции.
```

<a id="sym-557051"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::~FOnlineAsyncTaskRailAcquireSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 125 · function

```
FOnlineAsyncTaskRailAcquireSessionTicket::~FOnlineAsyncTaskRailAcquireSessionTicket()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-557052"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 130 · prototype

```
void FOnlineAsyncTaskRailAcquireSessionTicket::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556887)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557053"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 131 · prototype

```
void FOnlineAsyncTaskRailAcquireSessionTicket::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556888)

<a id="sym-557054"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 132 · function

```
FString FOnlineAsyncTaskRailAcquireSessionTicket::ToString() const
```

AST · строки 132–132

```
132 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailAcquireSessionTicket OnlineError: %s"), *OnlineError.ToLogString())
```

<a id="sym-557055"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 136 · prototype

```
void FOnlineAsyncTaskRailAcquireSessionTicket::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556889)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557056"></a>

## FOnlineAsyncTaskRailAcquireSessionTicket::OnRailGetSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 141 · prototype

```
void FOnlineAsyncTaskRailAcquireSessionTicket::OnRailGetSessionTicket(const rail::rail_event::AcquireSessionTicketResponse * SessionTicketResponse)
```

[Разбор связанной реализации](symbols-0557.md#sym-556890)

<a id="sym-557057"></a>

## FFloatingWindowTaskResult::FFloatingWindowTaskResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 158 · function

```
FFloatingWindowTaskResult::FFloatingWindowTaskResult()
```

AST · строки 158–161

```
159 Инициализирует — : bOpened(false)
160 Пустое тело функции.
```

<a id="sym-557058"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::FOnlineAsyncTaskRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 175 · prototype

```
FOnlineAsyncTaskRailShowFloatingWindow::FOnlineAsyncTaskRailShowFloatingWindow()
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557059"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::FOnlineAsyncTaskRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 176 · function

```
FOnlineAsyncTaskRailShowFloatingWindow::FOnlineAsyncTaskRailShowFloatingWindow(FOnlineSubsystemTencent * InSubsystem,rail::EnumRailWindowType InWindowType)
```

AST · строки 176–180

```
177 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventShowFloatingWindow}) , WindowType(InWindowType)
179 Пустое тело функции.
```

<a id="sym-557060"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::~FOnlineAsyncTaskRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 182 · function

```
FOnlineAsyncTaskRailShowFloatingWindow::~FOnlineAsyncTaskRailShowFloatingWindow()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-557061"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 187 · prototype

```
void FOnlineAsyncTaskRailShowFloatingWindow::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556891)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557062"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 188 · prototype

```
void FOnlineAsyncTaskRailShowFloatingWindow::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556892)

<a id="sym-557063"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 189 · prototype

```
void FOnlineAsyncTaskRailShowFloatingWindow::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556893)

<a id="sym-557064"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 190 · function

```
FString FOnlineAsyncTaskRailShowFloatingWindow::ToString() const
```

AST · строки 190–190

```
190 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailShowFloatingWindow bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557065"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 194 · prototype

```
void FOnlineAsyncTaskRailShowFloatingWindow::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557066"></a>

## FOnlineAsyncTaskRailShowFloatingWindow::OnRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 199 · prototype

```
void FOnlineAsyncTaskRailShowFloatingWindow::OnRailShowFloatingWindow(rail::rail_event::ShowFloatingWindowResult * param)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 502](symbols-0557.md#sym-556894)

<a id="sym-557067"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 223 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailSetUserMetadataComplete,const FSetUserMetadataTaskResult &)
```

Явное объявление · строки 223–223

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailSetUserMetadataComplete,const FSetUserMetadataTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557068"></a>

## FOnlineAsyncTaskRailSetUserMetadata::FOnlineAsyncTaskRailSetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 231 · prototype

```
FOnlineAsyncTaskRailSetUserMetadata::FOnlineAsyncTaskRailSetUserMetadata()
```

Явное объявление · строки 231–231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557069"></a>

## FOnlineAsyncTaskRailSetUserMetadata::FOnlineAsyncTaskRailSetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 232 · function

```
FOnlineAsyncTaskRailSetUserMetadata::FOnlineAsyncTaskRailSetUserMetadata(FOnlineSubsystemTencent * InSubsystem,const FMetadataPropertiesRail & InMetdata,const FOnOnlineAsyncTaskRailSetUserMetadataComplete & InCompletionDelegate)
```

AST · строки 232–237

```
233 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsSetMetadataResult}) , Metadata(InMetdata) , CompletionDelegate(InCompletionDelegate)
236 Пустое тело функции.
```

<a id="sym-557070"></a>

## FOnlineAsyncTaskRailSetUserMetadata::~FOnlineAsyncTaskRailSetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 239 · function

```
FOnlineAsyncTaskRailSetUserMetadata::~FOnlineAsyncTaskRailSetUserMetadata()
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-557071"></a>

## FOnlineAsyncTaskRailSetUserMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 244 · prototype

```
void FOnlineAsyncTaskRailSetUserMetadata::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556897)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557072"></a>

## FOnlineAsyncTaskRailSetUserMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 245 · prototype

```
void FOnlineAsyncTaskRailSetUserMetadata::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556900)

<a id="sym-557073"></a>

## FOnlineAsyncTaskRailSetUserMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 246 · prototype

```
void FOnlineAsyncTaskRailSetUserMetadata::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556901)

<a id="sym-557074"></a>

## FOnlineAsyncTaskRailSetUserMetadata::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 247 · function

```
FString FOnlineAsyncTaskRailSetUserMetadata::ToString() const
```

AST · строки 247–247

```
247 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailSetUserMetadata bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557075"></a>

## FOnlineAsyncTaskRailSetUserMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 251 · prototype

```
void FOnlineAsyncTaskRailSetUserMetadata::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557076"></a>

## FOnlineAsyncTaskRailSetUserMetadata::GenerateRailMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 263 · prototype

```
bool FOnlineAsyncTaskRailSetUserMetadata::GenerateRailMetadata(FMetadataPropertiesRail & InMetadata,TMap<FString,FString> & OutFinalData,rail::RailArray<rail::RailKeyValue> & OutRailKeyValuePairs)
```

[Разбор связанной реализации](symbols-0557.md#sym-556896)

Комментарий исходника

```
Given an input of local metadata, populate a list of key value pairs for consumption by RailSDK

@param InMetadata local metadata to convert to RailSDK
@param OutFinalData map of data in final format
@param OutRailKeyValuePairs list of keys and their values
```

<a id="sym-557077"></a>

## FOnlineAsyncTaskRailSetUserMetadata::OnRailEventFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 264 · prototype

```
void FOnlineAsyncTaskRailSetUserMetadata::OnRailEventFriendsSetMetadataResult(const rail::rail_event::RailFriendsSetMetadataResult * MetadataResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 616](symbols-0557.md#sym-556898)

<a id="sym-557078"></a>

## FOnlineAsyncTaskRailSetUserPresence::FOnlineAsyncTaskRailSetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 284 · prototype

```
FOnlineAsyncTaskRailSetUserPresence::FOnlineAsyncTaskRailSetUserPresence()
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557079"></a>

## FOnlineAsyncTaskRailSetUserPresence::FOnlineAsyncTaskRailSetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 285 · function

```
FOnlineAsyncTaskRailSetUserPresence::FOnlineAsyncTaskRailSetUserPresence(FOnlineSubsystemTencent * InSubsystem,const FMetadataPropertiesRail & InMetdata,const FOnOnlineAsyncTaskRailSetUserMetadataComplete & InCompletionDelegate)
```

AST · строки 285–288

```
286 Инициализирует — : FOnlineAsyncTaskRailSetUserMetadata(InSubsystem, InMetdata, InCompletionDelegate)
287 Пустое тело функции.
```

<a id="sym-557080"></a>

## FOnlineAsyncTaskRailSetUserPresence::~FOnlineAsyncTaskRailSetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 290 · function

```
FOnlineAsyncTaskRailSetUserPresence::~FOnlineAsyncTaskRailSetUserPresence()
```

AST · строки 290–292

```
291 Пустое тело функции.
```

<a id="sym-557081"></a>

## FOnlineAsyncTaskRailSetUserPresence::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 295 · function

```
FString FOnlineAsyncTaskRailSetUserPresence::ToString() const
```

AST · строки 295–295

```
295 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailSetUserPresence bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557082"></a>

## FOnlineAsyncTaskRailSetUserPresence::GenerateRailMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 301 · prototype

```
bool FOnlineAsyncTaskRailSetUserPresence::GenerateRailMetadata(FMetadataPropertiesRail & InMetadata,TMap<FString,FString> & OutFinalData,rail::RailArray<rail::RailKeyValue> & OutRailKeyValuePairs)
```

[Разбор связанной реализации](symbols-0557.md#sym-556902)

Комментарий исходника

```
~ Begin FOnlineAsyncTaskRailSetUserMetadata interface
```

<a id="sym-557083"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::FOnlineAsyncTaskRailSetSessionMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 311 · prototype

```
FOnlineAsyncTaskRailSetSessionMetadata::FOnlineAsyncTaskRailSetSessionMetadata()
```

Явное объявление · строки 311–311

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557084"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::FOnlineAsyncTaskRailSetSessionMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 312 · function

```
FOnlineAsyncTaskRailSetSessionMetadata::FOnlineAsyncTaskRailSetSessionMetadata(FOnlineSubsystemTencent * InSubsystem,const FMetadataPropertiesRail & InMetdata,const FOnOnlineAsyncTaskRailSetUserMetadataComplete & InCompletionDelegate)
```

AST · строки 312–315

```
313 Инициализирует — : FOnlineAsyncTaskRailSetUserMetadata(InSubsystem, InMetdata, InCompletionDelegate)
314 Пустое тело функции.
```

<a id="sym-557085"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::~FOnlineAsyncTaskRailSetSessionMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 317 · function

```
FOnlineAsyncTaskRailSetSessionMetadata::~FOnlineAsyncTaskRailSetSessionMetadata()
```

AST · строки 317–319

```
318 Пустое тело функции.
```

<a id="sym-557086"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 322 · prototype

```
void FOnlineAsyncTaskRailSetSessionMetadata::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556903)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557087"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 323 · prototype

```
void FOnlineAsyncTaskRailSetSessionMetadata::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556904)

<a id="sym-557088"></a>

## FOnlineAsyncTaskRailSetSessionMetadata::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 324 · function

```
FString FOnlineAsyncTaskRailSetSessionMetadata::ToString() const
```

AST · строки 324–324

```
324 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailSetSessionMetadata bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557089"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 328 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailSetInviteCommandlineComplete,const FSetUserMetadataTaskResult &)
```

Явное объявление · строки 328–328

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailSetInviteCommandlineComplete,const FSetUserMetadataTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557090"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::FOnlineAsyncTaskRailSetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 336 · prototype

```
FOnlineAsyncTaskRailSetInviteCommandline::FOnlineAsyncTaskRailSetInviteCommandline()
```

Явное объявление · строки 336–336

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557091"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::FOnlineAsyncTaskRailSetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 337 · function

```
FOnlineAsyncTaskRailSetInviteCommandline::FOnlineAsyncTaskRailSetInviteCommandline(FOnlineSubsystemTencent * InSubsystem,const FString & InCmdline,const FOnOnlineAsyncTaskRailSetInviteCommandlineComplete & InCompletionDelegate)
```

AST · строки 337–342

```
338 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventFriendsSetMetadataResult}) , Cmdline(InCmdline) , CompletionDelegate(InCompletionDelegate)
341 Пустое тело функции.
```

<a id="sym-557092"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::~FOnlineAsyncTaskRailSetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 344 · function

```
FOnlineAsyncTaskRailSetInviteCommandline::~FOnlineAsyncTaskRailSetInviteCommandline()
```

AST · строки 344–346

```
345 Пустое тело функции.
```

<a id="sym-557093"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 349 · prototype

```
void FOnlineAsyncTaskRailSetInviteCommandline::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556905)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557094"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 350 · prototype

```
void FOnlineAsyncTaskRailSetInviteCommandline::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556908)

<a id="sym-557095"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 351 · prototype

```
void FOnlineAsyncTaskRailSetInviteCommandline::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556909)

<a id="sym-557096"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 352 · function

```
FString FOnlineAsyncTaskRailSetInviteCommandline::ToString() const
```

AST · строки 352–352

```
352 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailSetCommandline bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557097"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 356 · prototype

```
void FOnlineAsyncTaskRailSetInviteCommandline::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557098"></a>

## FOnlineAsyncTaskRailSetInviteCommandline::OnRailEventFriendsSetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 361 · prototype

```
void FOnlineAsyncTaskRailSetInviteCommandline::OnRailEventFriendsSetMetadataResult(const rail::rail_event::RailFriendsSetMetadataResult * MetadataResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 792](symbols-0557.md#sym-556906)

<a id="sym-557099"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 389 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailGetUserMetadataComplete,const FGetUserMetadataTaskResult &)
```

Явное объявление · строки 389–389

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailGetUserMetadataComplete,const FGetUserMetadataTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557100"></a>

## FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 397 · prototype

```
FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata()
```

Явное объявление · строки 397–397

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557101"></a>

## FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 398 · prototype

```
FOnlineAsyncTaskRailGetUserMetadata::FOnlineAsyncTaskRailGetUserMetadata(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const TArray<FString> & InMetadataKeys,const FOnOnlineAsyncTaskRailGetUserMetadataComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556910)

<a id="sym-557102"></a>

## FOnlineAsyncTaskRailGetUserMetadata::~FOnlineAsyncTaskRailGetUserMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 399 · prototype

```
FOnlineAsyncTaskRailGetUserMetadata::~FOnlineAsyncTaskRailGetUserMetadata()
```

[Разбор связанной реализации](symbols-0557.md#sym-556911)

<a id="sym-557103"></a>

## FOnlineAsyncTaskRailGetUserMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 402 · prototype

```
void FOnlineAsyncTaskRailGetUserMetadata::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556912)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557104"></a>

## FOnlineAsyncTaskRailGetUserMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 403 · prototype

```
void FOnlineAsyncTaskRailGetUserMetadata::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556916)

<a id="sym-557105"></a>

## FOnlineAsyncTaskRailGetUserMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 404 · prototype

```
void FOnlineAsyncTaskRailGetUserMetadata::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556917)

<a id="sym-557106"></a>

## FOnlineAsyncTaskRailGetUserMetadata::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 405 · prototype

```
FString FOnlineAsyncTaskRailGetUserMetadata::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556918)

<a id="sym-557107"></a>

## FOnlineAsyncTaskRailGetUserMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 409 · prototype

```
void FOnlineAsyncTaskRailGetUserMetadata::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557108"></a>

## FOnlineAsyncTaskRailGetUserMetadata::QueryMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 419 · prototype

```
rail::RailResult FOnlineAsyncTaskRailGetUserMetadata::QueryMetadata(const TArray<FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0557.md#sym-556913)

Комментарий исходника

```
Retrieve a list of metadata key value pairs

@param InMetadata list of keys to retrieve from the user specified by this task
```

<a id="sym-557109"></a>

## FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 420 · prototype

```
void FOnlineAsyncTaskRailGetUserMetadata::OnRailEventFriendsGetMetadataResult(const rail::rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 877](symbols-0557.md#sym-556914) · [строка 953](symbols-0557.md#sym-556923)

<a id="sym-557110"></a>

## FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 442 · prototype

```
FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence()
```

Явное объявление · строки 442–442

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557111"></a>

## FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 443 · prototype

```
FOnlineAsyncTaskRailGetUserPresence::FOnlineAsyncTaskRailGetUserPresence(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetUserMetadataComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556919)

<a id="sym-557112"></a>

## FOnlineAsyncTaskRailGetUserPresence::~FOnlineAsyncTaskRailGetUserPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 444 · prototype

```
FOnlineAsyncTaskRailGetUserPresence::~FOnlineAsyncTaskRailGetUserPresence()
```

[Разбор связанной реализации](symbols-0557.md#sym-556920)

<a id="sym-557113"></a>

## FOnlineAsyncTaskRailGetUserPresence::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 447 · prototype

```
void FOnlineAsyncTaskRailGetUserPresence::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556921)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557114"></a>

## FOnlineAsyncTaskRailGetUserPresence::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 448 · prototype

```
FString FOnlineAsyncTaskRailGetUserPresence::ToString() const
```

[Разбор связанной реализации](symbols-0557.md#sym-556922)

<a id="sym-557115"></a>

## FOnlineAsyncTaskRailGetUserPresence::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 455 · prototype

```
void FOnlineAsyncTaskRailGetUserPresence::OnRailEventFriendsGetMetadataResult(const rail::rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

[Разбор связанной реализации](symbols-0557.md#sym-556923)

<a id="sym-557116"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 471 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailGetInviteCommandLineComplete,const FGetInviteCommandLineTaskResult &)
```

Явное объявление · строки 471–471

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailGetInviteCommandLineComplete,const FGetInviteCommandLineTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557117"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 479 · prototype

```
FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline()
```

Явное объявление · строки 479–479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557118"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 480 · prototype

```
FOnlineAsyncTaskRailGetInviteCommandline::FOnlineAsyncTaskRailGetInviteCommandline(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetInviteCommandLineComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556924)

<a id="sym-557119"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::~FOnlineAsyncTaskRailGetInviteCommandline

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 481 · prototype

```
FOnlineAsyncTaskRailGetInviteCommandline::~FOnlineAsyncTaskRailGetInviteCommandline()
```

[Разбор связанной реализации](symbols-0557.md#sym-556925)

<a id="sym-557120"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 484 · prototype

```
void FOnlineAsyncTaskRailGetInviteCommandline::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556926)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557121"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 485 · prototype

```
void FOnlineAsyncTaskRailGetInviteCommandline::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556929)

<a id="sym-557122"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 486 · prototype

```
void FOnlineAsyncTaskRailGetInviteCommandline::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556930)

<a id="sym-557123"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 487 · function

```
FString FOnlineAsyncTaskRailGetInviteCommandline::ToString() const
```

AST · строки 487–487

```
487 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetInviteCommandline bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557124"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 491 · prototype

```
void FOnlineAsyncTaskRailGetInviteCommandline::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557125"></a>

## FOnlineAsyncTaskRailGetInviteCommandline::OnRailEventFriendsGetInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 496 · prototype

```
void FOnlineAsyncTaskRailGetInviteCommandline::OnRailEventFriendsGetInviteCommandLine(const rail::rail_event::RailFriendsGetInviteCommandLine * InviteResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1055](symbols-0557.md#sym-556927)

<a id="sym-557126"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 521 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailGetUserInviteComplete,const FGetUserInviteTaskResult &)
```

Явное объявление · строки 521–521

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailGetUserInviteComplete,const FGetUserInviteTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557127"></a>

## FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 529 · prototype

```
FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite()
```

Явное объявление · строки 529–529

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557128"></a>

## FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 530 · prototype

```
FOnlineAsyncTaskRailGetUserInvite::FOnlineAsyncTaskRailGetUserInvite(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetUserInviteComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556931)

<a id="sym-557129"></a>

## FOnlineAsyncTaskRailGetUserInvite::~FOnlineAsyncTaskRailGetUserInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 531 · prototype

```
FOnlineAsyncTaskRailGetUserInvite::~FOnlineAsyncTaskRailGetUserInvite()
```

[Разбор связанной реализации](symbols-0557.md#sym-556932)

<a id="sym-557130"></a>

## FOnlineAsyncTaskRailGetUserInvite::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 534 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556933)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557131"></a>

## FOnlineAsyncTaskRailGetUserInvite::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 535 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556939)

<a id="sym-557132"></a>

## FOnlineAsyncTaskRailGetUserInvite::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 536 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556940)

<a id="sym-557133"></a>

## FOnlineAsyncTaskRailGetUserInvite::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 537 · function

```
FString FOnlineAsyncTaskRailGetUserInvite::ToString() const
```

AST · строки 537–537

```
537 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetUserInvite Meta: %d CmdLine: %d"), static_cast<int32>(MetadataReceivedResult), static_cast<int32>(CommandLineResult))
```

<a id="sym-557134"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 541 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557135"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 546 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetMetadataResult(const rail::rail_event::RailFriendsGetMetadataResult * MetadataResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1142](symbols-0557.md#sym-556934)

<a id="sym-557136"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 547 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::OnRailEventFriendsGetInviteCommandLine(const rail::rail_event::RailFriendsGetInviteCommandLine * InviteResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1145](symbols-0557.md#sym-556934)

<a id="sym-557137"></a>

## FOnlineAsyncTaskRailGetUserInvite::OnEventComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 549 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::OnEventComplete()
```

[Разбор связанной реализации](symbols-0557.md#sym-556938)

Комментарий исходника

```
Called when each event completes to check for total completion
```

<a id="sym-557138"></a>

## FOnlineAsyncTaskRailGetUserInvite::RetrieveFromInviteCommandLine

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 556 · prototype

```
void FOnlineAsyncTaskRailGetUserInvite::RetrieveFromInviteCommandLine(const FString & InviteCommandline)
```

[Разбор связанной реализации](symbols-0557.md#sym-556937)

Комментарий исходника

```
Get the session invite keys out of the command line 

@param InviteCommandLine string containing a list of session invite related keys to retrieve from a remote user
```

<a id="sym-557139"></a>

## FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 583 · prototype

```
FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata()
```

Явное объявление · строки 583–583

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557140"></a>

## FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 584 · prototype

```
FOnlineAsyncTaskRailClearAllMetadata::FOnlineAsyncTaskRailClearAllMetadata(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId)
```

[Разбор связанной реализации](symbols-0557.md#sym-556941)

<a id="sym-557141"></a>

## FOnlineAsyncTaskRailClearAllMetadata::~FOnlineAsyncTaskRailClearAllMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 585 · prototype

```
FOnlineAsyncTaskRailClearAllMetadata::~FOnlineAsyncTaskRailClearAllMetadata()
```

[Разбор связанной реализации](symbols-0557.md#sym-556942)

<a id="sym-557142"></a>

## FOnlineAsyncTaskRailClearAllMetadata::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 588 · prototype

```
void FOnlineAsyncTaskRailClearAllMetadata::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556943)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557143"></a>

## FOnlineAsyncTaskRailClearAllMetadata::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 589 · prototype

```
void FOnlineAsyncTaskRailClearAllMetadata::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556946)

<a id="sym-557144"></a>

## FOnlineAsyncTaskRailClearAllMetadata::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 590 · prototype

```
void FOnlineAsyncTaskRailClearAllMetadata::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556947)

<a id="sym-557145"></a>

## FOnlineAsyncTaskRailClearAllMetadata::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 591 · function

```
FString FOnlineAsyncTaskRailClearAllMetadata::ToString() const
```

AST · строки 591–591

```
591 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailClearAllMetadata bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557146"></a>

## FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 595 · prototype

```
void FOnlineAsyncTaskRailClearAllMetadata::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557147"></a>

## FOnlineAsyncTaskRailClearAllMetadata::OnRailEventFriendsClearAllMetadataResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 600 · prototype

```
void FOnlineAsyncTaskRailClearAllMetadata::OnRailEventFriendsClearAllMetadataResult(const rail::rail_event::RailFriendsClearMetadataResult * MetadataResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1299](symbols-0557.md#sym-556944)

<a id="sym-557148"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 612 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailAddFriendComplete,const FOnlineError &)
```

Явное объявление · строки 612–612

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailAddFriendComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557149"></a>

## FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 620 · prototype

```
FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend()
```

Явное объявление · строки 620–620

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557150"></a>

## FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 627 · prototype

```
FOnlineAsyncTaskRailAddFriend::FOnlineAsyncTaskRailAddFriend(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailAddFriendComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556948)

Комментарий исходника

```
Constructor
@param InSubsystem the owning subsystem
@param InUserId the rail id of the player you want to friend
@param InCompletionDelegate the delegate to trigger when this request has completed
```

<a id="sym-557151"></a>

## FOnlineAsyncTaskRailAddFriend::~FOnlineAsyncTaskRailAddFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 628 · prototype

```
FOnlineAsyncTaskRailAddFriend::~FOnlineAsyncTaskRailAddFriend()
```

[Разбор связанной реализации](symbols-0557.md#sym-556949)

<a id="sym-557152"></a>

## FOnlineAsyncTaskRailAddFriend::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 631 · prototype

```
void FOnlineAsyncTaskRailAddFriend::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556950)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557153"></a>

## FOnlineAsyncTaskRailAddFriend::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 632 · prototype

```
void FOnlineAsyncTaskRailAddFriend::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556953)

<a id="sym-557154"></a>

## FOnlineAsyncTaskRailAddFriend::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 633 · function

```
FString FOnlineAsyncTaskRailAddFriend::ToString() const
```

AST · строки 633–633

```
633 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailAddFriend bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557155"></a>

## FOnlineAsyncTaskRailAddFriend::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 637 · prototype

```
void FOnlineAsyncTaskRailAddFriend::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557156"></a>

## FOnlineAsyncTaskRailAddFriend::OnRailEventFriendsAddFriendResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 642 · prototype

```
void FOnlineAsyncTaskRailAddFriend::OnRailEventFriendsAddFriendResult(const rail::rail_event::RailFriendsAddFriendResult * AddFriendResult)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1366](symbols-0557.md#sym-556951)

<a id="sym-557157"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 668 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailGetUsersInfoComplete,const FGetUsersInfoTaskResult &)
```

Явное объявление · строки 668–668

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailGetUsersInfoComplete,const FGetUsersInfoTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557158"></a>

## FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 675 · prototype

```
FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo()
```

Явное объявление · строки 675–675

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557159"></a>

## FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 676 · prototype

```
FOnlineAsyncTaskRailGetUsersInfo::FOnlineAsyncTaskRailGetUsersInfo(FOnlineSubsystemTencent * InSubsystem,const TArray<FUniqueNetIdRef> & InUserIds,const FOnOnlineAsyncTaskRailGetUsersInfoComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556954)

<a id="sym-557160"></a>

## FOnlineAsyncTaskRailGetUsersInfo::~FOnlineAsyncTaskRailGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 677 · prototype

```
FOnlineAsyncTaskRailGetUsersInfo::~FOnlineAsyncTaskRailGetUsersInfo()
```

Явное объявление · строки 677–677

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557161"></a>

## FOnlineAsyncTaskRailGetUsersInfo::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 680 · prototype

```
void FOnlineAsyncTaskRailGetUsersInfo::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556955)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557162"></a>

## FOnlineAsyncTaskRailGetUsersInfo::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 681 · prototype

```
void FOnlineAsyncTaskRailGetUsersInfo::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556958)

<a id="sym-557163"></a>

## FOnlineAsyncTaskRailGetUsersInfo::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 682 · function

```
FString FOnlineAsyncTaskRailGetUsersInfo::ToString() const
```

AST · строки 682–682

```
682 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetUsersInfo bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557164"></a>

## FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 686 · prototype

```
void FOnlineAsyncTaskRailGetUsersInfo::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557165"></a>

## FOnlineAsyncTaskRailGetUsersInfo::OnRailEventUsersGetUsersInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 690 · prototype

```
void FOnlineAsyncTaskRailGetUsersInfo::OnRailEventUsersGetUsersInfo(const rail::rail_event::RailUsersInfoData * UsersInfoData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1434](symbols-0557.md#sym-556956)

<a id="sym-557166"></a>

## FOnlineAsyncEventRailSystemStateChanged::FOnlineAsyncEventRailSystemStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 710 · prototype

```
FOnlineAsyncEventRailSystemStateChanged::FOnlineAsyncEventRailSystemStateChanged()
```

Явное объявление · строки 710–710

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557167"></a>

## FOnlineAsyncEventRailSystemStateChanged::FOnlineAsyncEventRailSystemStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 711 · function

```
FOnlineAsyncEventRailSystemStateChanged::FOnlineAsyncEventRailSystemStateChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailSystemStateChanged * InParams)
```

AST · строки 711–715

```
712 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , State(InParams ? InParams->state : rail::RailSystemState::kSystemStateUnknown)
714 Пустое тело функции.
```

<a id="sym-557168"></a>

## FOnlineAsyncEventRailSystemStateChanged::~FOnlineAsyncEventRailSystemStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 717 · prototype

```
FOnlineAsyncEventRailSystemStateChanged::~FOnlineAsyncEventRailSystemStateChanged()
```

Явное объявление · строки 717–717

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557169"></a>

## FOnlineAsyncEventRailSystemStateChanged::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 720 · prototype

```
void FOnlineAsyncEventRailSystemStateChanged::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556959)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557170"></a>

## FOnlineAsyncEventRailSystemStateChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 721 · prototype

```
void FOnlineAsyncEventRailSystemStateChanged::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556960)

<a id="sym-557171"></a>

## FOnlineAsyncEventRailSystemStateChanged::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 722 · function

```
FString FOnlineAsyncEventRailSystemStateChanged::ToString() const
```

AST · строки 722–725

```
724 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailSystemStateChanged State: %s"), *LexToString(State))
```

<a id="sym-557172"></a>

## FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 739 · prototype

```
FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow()
```

Явное объявление · строки 739–739

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557173"></a>

## FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 740 · prototype

```
FOnlineAsyncEventRailShowFloatingWindow::FOnlineAsyncEventRailShowFloatingWindow(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::ShowFloatingWindowResult * InParams)
```

[Разбор связанной реализации](symbols-0557.md#sym-556961)

<a id="sym-557174"></a>

## FOnlineAsyncEventRailShowFloatingWindow::~FOnlineAsyncEventRailShowFloatingWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 742 · function

```
FOnlineAsyncEventRailShowFloatingWindow::~FOnlineAsyncEventRailShowFloatingWindow()
```

AST · строки 742–744

```
743 Пустое тело функции.
```

<a id="sym-557175"></a>

## FOnlineAsyncEventRailShowFloatingWindow::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 747 · prototype

```
void FOnlineAsyncEventRailShowFloatingWindow::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556962)

Комментарий исходника

```
~ Begin FOnlineAsyncEvent interface
```

<a id="sym-557176"></a>

## FOnlineAsyncEventRailShowFloatingWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 748 · prototype

```
void FOnlineAsyncEventRailShowFloatingWindow::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556963)

<a id="sym-557177"></a>

## FOnlineAsyncEventRailShowFloatingWindow::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 749 · function

```
FString FOnlineAsyncEventRailShowFloatingWindow::ToString() const
```

AST · строки 749–749

```
749 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailShowFloatingWindow Result: %s bWasOpened: %d"), *TaskResult.Error.ToLogString(), TaskResult.bOpened)
```

<a id="sym-557178"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 783 · prototype

```
FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow()
```

Явное объявление · строки 783–783

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557179"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 784 · prototype

```
FOnlineAsyncEventRailShowFloatingNotifyWindow::FOnlineAsyncEventRailShowFloatingNotifyWindow(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::ShowNotifyWindow * InParams)
```

[Разбор связанной реализации](symbols-0557.md#sym-556964)

<a id="sym-557180"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::~FOnlineAsyncEventRailShowFloatingNotifyWindow

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 786 · function

```
FOnlineAsyncEventRailShowFloatingNotifyWindow::~FOnlineAsyncEventRailShowFloatingNotifyWindow()
```

AST · строки 786–788

```
787 Пустое тело функции.
```

<a id="sym-557181"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 791 · prototype

```
void FOnlineAsyncEventRailShowFloatingNotifyWindow::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556965)

Комментарий исходника

```
~ Begin FOnlineAsyncEvent interface
```

<a id="sym-557182"></a>

## FOnlineAsyncEventRailShowFloatingNotifyWindow::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 792 · function

```
FString FOnlineAsyncEventRailShowFloatingNotifyWindow::ToString() const
```

AST · строки 792–792

```
792 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailShowFloatingNotifyWindow"))
```

<a id="sym-557183"></a>

## FOnlineAsyncEventRailInviteSent::FOnlineAsyncEventRailInviteSent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 806 · prototype

```
FOnlineAsyncEventRailInviteSent::FOnlineAsyncEventRailInviteSent()
```

Явное объявление · строки 806–806

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557184"></a>

## FOnlineAsyncEventRailInviteSent::FOnlineAsyncEventRailInviteSent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 807 · function

```
FOnlineAsyncEventRailInviteSent::FOnlineAsyncEventRailInviteSent(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailUsersNotifyInviter * InParams)
```

AST · строки 807–814

```
808 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , Result(InParams ? InParams->get_result() : rail::kErrorUnknown) , InviterId(InParams ? InParams->rail_id : rail::kInvalidRailId) , InviteeId(InParams ? InParams->invitee_id : rail::kInvalidRailId) , UserData(InParams ? InParams->user_data : rail::RailString())
813 Пустое тело функции.
```

<a id="sym-557185"></a>

## FOnlineAsyncEventRailInviteSent::~FOnlineAsyncEventRailInviteSent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 816 · function

```
FOnlineAsyncEventRailInviteSent::~FOnlineAsyncEventRailInviteSent()
```

AST · строки 816–818

```
817 Пустое тело функции.
```

<a id="sym-557186"></a>

## FOnlineAsyncEventRailInviteSent::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 821 · prototype

```
void FOnlineAsyncEventRailInviteSent::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556966)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557187"></a>

## FOnlineAsyncEventRailInviteSent::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 822 · prototype

```
void FOnlineAsyncEventRailInviteSent::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556967)

<a id="sym-557188"></a>

## FOnlineAsyncEventRailInviteSent::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 823 · function

```
FString FOnlineAsyncEventRailInviteSent::ToString() const
```

AST · строки 823–823

```
823 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailInviteSent Inviter: %llu Invitee: %llu bWasSuccessful: %d"), InviterId.get_id(), InviteeId.get_id(), (Result == rail::kSuccess))
```

<a id="sym-557189"></a>

## FOnlineAsyncEventRailInviteSentEx::FOnlineAsyncEventRailInviteSentEx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 844 · prototype

```
FOnlineAsyncEventRailInviteSentEx::FOnlineAsyncEventRailInviteSentEx()
```

Явное объявление · строки 844–844

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557190"></a>

## FOnlineAsyncEventRailInviteSentEx::FOnlineAsyncEventRailInviteSentEx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 845 · function

```
FOnlineAsyncEventRailInviteSentEx::FOnlineAsyncEventRailInviteSentEx(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailUsersInviteUsersResult * InParams)
```

AST · строки 845–851

```
846 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , Result(InParams ? InParams->get_result() : rail::kErrorUnknown) , InviteType(InParams ? InParams->invite_type : rail::kRailUsersInviteTypeGame) , UserData(InParams ? InParams->user_data : rail::RailString())
850 Пустое тело функции.
```

<a id="sym-557191"></a>

## FOnlineAsyncEventRailInviteSentEx::~FOnlineAsyncEventRailInviteSentEx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 853 · function

```
FOnlineAsyncEventRailInviteSentEx::~FOnlineAsyncEventRailInviteSentEx()
```

AST · строки 853–855

```
854 Пустое тело функции.
```

<a id="sym-557192"></a>

## FOnlineAsyncEventRailInviteSentEx::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 858 · prototype

```
void FOnlineAsyncEventRailInviteSentEx::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556968)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557193"></a>

## FOnlineAsyncEventRailInviteSentEx::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 859 · prototype

```
void FOnlineAsyncEventRailInviteSentEx::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556969)

<a id="sym-557194"></a>

## FOnlineAsyncEventRailInviteSentEx::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 860 · function

```
FString FOnlineAsyncEventRailInviteSentEx::ToString() const
```

AST · строки 860–860

```
860 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailInviteSentEx bWasSuccessful: %d"), (Result == rail::kSuccess))
```

<a id="sym-557195"></a>

## FOnlineAsyncEventRailInviteResponse::FOnlineAsyncEventRailInviteResponse

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 879 · prototype

```
FOnlineAsyncEventRailInviteResponse::FOnlineAsyncEventRailInviteResponse()
```

Явное объявление · строки 879–879

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557196"></a>

## FOnlineAsyncEventRailInviteResponse::FOnlineAsyncEventRailInviteResponse

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 880 · function

```
FOnlineAsyncEventRailInviteResponse::FOnlineAsyncEventRailInviteResponse(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailUsersRespondInvitation * InParams)
```

AST · строки 880–888

```
881 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , Result(InParams ? InParams->get_result() : rail::kErrorUnknown) , InviterId(InParams ? InParams->inviter_id : rail::kInvalidRailId) , InviteeId(InParams ? InParams->rail_id : rail::kInvalidRailId) , UserData(InParams ? InParams->user_data : rail::RailString()) , Response(InParams ? InParams->response : rail::kRailInviteResponseTypeUnknown)
887 Пустое тело функции.
```

<a id="sym-557197"></a>

## FOnlineAsyncEventRailInviteResponse::~FOnlineAsyncEventRailInviteResponse

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 890 · function

```
FOnlineAsyncEventRailInviteResponse::~FOnlineAsyncEventRailInviteResponse()
```

AST · строки 890–892

```
891 Пустое тело функции.
```

<a id="sym-557198"></a>

## FOnlineAsyncEventRailInviteResponse::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 895 · prototype

```
void FOnlineAsyncEventRailInviteResponse::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556970)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557199"></a>

## FOnlineAsyncEventRailInviteResponse::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 896 · prototype

```
void FOnlineAsyncEventRailInviteResponse::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556971)

<a id="sym-557200"></a>

## FOnlineAsyncEventRailInviteResponse::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 897 · function

```
FString FOnlineAsyncEventRailInviteResponse::ToString() const
```

AST · строки 897–897

```
897 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailInviteResponse Inviter: %llu Invitee: %llu bWasSuccessful: %d"), InviterId.get_id(), InviteeId.get_id(), (Result == rail::kSuccess))
```

<a id="sym-557201"></a>

## FOnlineAsyncEventRailJoinGameByUser::FOnlineAsyncEventRailJoinGameByUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 920 · prototype

```
FOnlineAsyncEventRailJoinGameByUser::FOnlineAsyncEventRailJoinGameByUser()
```

Явное объявление · строки 920–920

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557202"></a>

## FOnlineAsyncEventRailJoinGameByUser::FOnlineAsyncEventRailJoinGameByUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 921 · function

```
FOnlineAsyncEventRailJoinGameByUser::FOnlineAsyncEventRailJoinGameByUser(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailPlatformNotifyEventJoinGameByUser * InParams)
```

AST · строки 921–927

```
922 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , Result(InParams ? InParams->get_result() : rail::kErrorUnknown) , UserToJoin(InParams ? InParams->rail_id_to_join : rail::kInvalidRailId) , CommandLine(InParams ? InParams->commandline_info : rail::RailString())
926 Пустое тело функции.
```

<a id="sym-557203"></a>

## FOnlineAsyncEventRailJoinGameByUser::~FOnlineAsyncEventRailJoinGameByUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 929 · function

```
FOnlineAsyncEventRailJoinGameByUser::~FOnlineAsyncEventRailJoinGameByUser()
```

AST · строки 929–931

```
930 Пустое тело функции.
```

<a id="sym-557204"></a>

## FOnlineAsyncEventRailJoinGameByUser::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 934 · prototype

```
void FOnlineAsyncEventRailJoinGameByUser::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556972)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557205"></a>

## FOnlineAsyncEventRailJoinGameByUser::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 935 · prototype

```
void FOnlineAsyncEventRailJoinGameByUser::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556973)

<a id="sym-557206"></a>

## FOnlineAsyncEventRailJoinGameByUser::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 936 · function

```
FString FOnlineAsyncEventRailJoinGameByUser::ToString() const
```

AST · строки 936–936

```
936 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailJoinGameByUser RemoteUser: %llu Commandline: %s bWasSuccessful: %d"), UserToJoin.get_id(), ANSI_TO_TCHAR(CommandLine.c_str()), (Result == rail::kSuccess))
```

<a id="sym-557207"></a>

## FOnlineAsyncEventRailJoinGameResult::FOnlineAsyncEventRailJoinGameResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 955 · prototype

```
FOnlineAsyncEventRailJoinGameResult::FOnlineAsyncEventRailJoinGameResult()
```

Явное объявление · строки 955–955

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557208"></a>

## FOnlineAsyncEventRailJoinGameResult::FOnlineAsyncEventRailJoinGameResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 956 · function

```
FOnlineAsyncEventRailJoinGameResult::FOnlineAsyncEventRailJoinGameResult(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailUsersInviteJoinGameResult * InParams)
```

AST · строки 956–965

```
957 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , Result(InParams ? InParams->get_result() : rail::kErrorUnknown) , InviterId(InParams ? InParams->rail_id : rail::kInvalidRailId) , InviteeId(InParams ? InParams->invitee_id : rail::kInvalidRailId) , UserData(InParams ? InParams->user_data : rail::RailString()) , Response(InParams ? InParams->response_value : rail::kRailInviteResponseTypeUnknown) , InviteType(InParams ? InParams->invite_type : rail::kRailUsersInviteTypeGame)
964 Пустое тело функции.
```

<a id="sym-557209"></a>

## FOnlineAsyncEventRailJoinGameResult::~FOnlineAsyncEventRailJoinGameResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 967 · function

```
FOnlineAsyncEventRailJoinGameResult::~FOnlineAsyncEventRailJoinGameResult()
```

AST · строки 967–969

```
968 Пустое тело функции.
```

<a id="sym-557210"></a>

## FOnlineAsyncEventRailJoinGameResult::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 972 · prototype

```
void FOnlineAsyncEventRailJoinGameResult::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556974)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557211"></a>

## FOnlineAsyncEventRailJoinGameResult::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 973 · prototype

```
void FOnlineAsyncEventRailJoinGameResult::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556975)

<a id="sym-557212"></a>

## FOnlineAsyncEventRailJoinGameResult::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 974 · function

```
FString FOnlineAsyncEventRailJoinGameResult::ToString() const
```

AST · строки 974–974

```
974 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailJoinGameResult Inviter: %llu Invitee: %llu bWasSuccessful: %d"), InviterId.get_id(), InviteeId.get_id(), (Result == rail::kSuccess))
```

<a id="sym-557213"></a>

## FOnlineAsyncEventRailFriendsListChanged::FOnlineAsyncEventRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 998 · prototype

```
FOnlineAsyncEventRailFriendsListChanged::FOnlineAsyncEventRailFriendsListChanged()
```

Явное объявление · строки 998–998

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557214"></a>

## FOnlineAsyncEventRailFriendsListChanged::FOnlineAsyncEventRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 999 · function

```
FOnlineAsyncEventRailFriendsListChanged::FOnlineAsyncEventRailFriendsListChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailFriendsListChanged * InParams)
```

AST · строки 999–1003

```
1000 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , UserId(InParams->rail_id)
1002 Пустое тело функции.
```

<a id="sym-557215"></a>

## FOnlineAsyncEventRailFriendsListChanged::~FOnlineAsyncEventRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1005 · prototype

```
FOnlineAsyncEventRailFriendsListChanged::~FOnlineAsyncEventRailFriendsListChanged()
```

Явное объявление · строки 1005–1005

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557216"></a>

## FOnlineAsyncEventRailFriendsListChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1008 · prototype

```
void FOnlineAsyncEventRailFriendsListChanged::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556976)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557217"></a>

## FOnlineAsyncEventRailFriendsListChanged::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1009 · function

```
FString FOnlineAsyncEventRailFriendsListChanged::ToString() const
```

AST · строки 1009–1012

```
1011 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailFriendsListChanged"))
```

<a id="sym-557218"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::FOnlineAsyncEventRailFriendsOnlineStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1025 · prototype

```
FOnlineAsyncEventRailFriendsOnlineStateChanged::FOnlineAsyncEventRailFriendsOnlineStateChanged()
```

Явное объявление · строки 1025–1025

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557219"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::FOnlineAsyncEventRailFriendsOnlineStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1026 · function

```
FOnlineAsyncEventRailFriendsOnlineStateChanged::FOnlineAsyncEventRailFriendsOnlineStateChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailFriendsOnlineStateChanged * InParams)
```

AST · строки 1026–1030

```
1027 Инициализирует — : FOnlineAsyncEventRail(InSubsystem) , OnlineState(InParams ? InParams->friend_online_state : rail::RailFriendOnLineState())
1029 Пустое тело функции.
```

<a id="sym-557220"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::~FOnlineAsyncEventRailFriendsOnlineStateChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1032 · prototype

```
FOnlineAsyncEventRailFriendsOnlineStateChanged::~FOnlineAsyncEventRailFriendsOnlineStateChanged()
```

Явное объявление · строки 1032–1032

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557221"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1035 · prototype

```
void FOnlineAsyncEventRailFriendsOnlineStateChanged::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556977)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557222"></a>

## FOnlineAsyncEventRailFriendsOnlineStateChanged::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1036 · function

```
FString FOnlineAsyncEventRailFriendsOnlineStateChanged::ToString() const
```

AST · строки 1036–1040

```
1038 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailFriendsOnlineStateChanged friend_rail_id=%llu, friend_online_state=%s, game_define_game_playing_state=%u"), OnlineState.friend_rail_id.get_id(), *LexToString(OnlineState.friend_online_state), OnlineState.game_define_game_playing_state)
```

<a id="sym-557223"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1053 · prototype

```
FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged()
```

Явное объявление · строки 1053–1053

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557224"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1054 · prototype

```
FOnlineAsyncEventRailFriendsMetadataChanged::FOnlineAsyncEventRailFriendsMetadataChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailFriendsMetadataChanged * InParams)
```

[Разбор связанной реализации](symbols-0557.md#sym-556978)

<a id="sym-557225"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::~FOnlineAsyncEventRailFriendsMetadataChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1056 · prototype

```
FOnlineAsyncEventRailFriendsMetadataChanged::~FOnlineAsyncEventRailFriendsMetadataChanged()
```

Явное объявление · строки 1056–1056

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557226"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1059 · prototype

```
void FOnlineAsyncEventRailFriendsMetadataChanged::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556979)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557227"></a>

## FOnlineAsyncEventRailFriendsMetadataChanged::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1060 · function

```
FString FOnlineAsyncEventRailFriendsMetadataChanged::ToString() const
```

AST · строки 1060–1063

```
1062 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailFriendsMetadataChanged size: %d"), ChangedMetadata.Num())
```

<a id="sym-557228"></a>

## FQueryUserPresenceTaskResult::FQueryUserPresenceTaskResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1076 · function

```
FQueryUserPresenceTaskResult::FQueryUserPresenceTaskResult()
```

AST · строки 1076–1079

```
1077 Инициализирует — : QueryCount(0) , SuccessCount(0)
1079 Пустое тело функции.
```

<a id="sym-557229"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1099 · prototype

```
FOnlineAsyncTaskRailQueryFriendsPresence::DECLARE_DELEGATE_OneParam(FCompletionDelegate,const FQueryUserPresenceTaskResult &)
```

Явное объявление · строки 1099–1099

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompletionDelegate,const FQueryUserPresenceTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557230"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::FOnlineAsyncTaskRailQueryFriendsPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1101 · prototype

```
FOnlineAsyncTaskRailQueryFriendsPresence::FOnlineAsyncTaskRailQueryFriendsPresence()
```

Явное объявление · строки 1101–1101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557231"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::FOnlineAsyncTaskRailQueryFriendsPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1102 · function

```
FOnlineAsyncTaskRailQueryFriendsPresence::FOnlineAsyncTaskRailQueryFriendsPresence(FOnlineSubsystemTencent * InSubsystem,TArray<FUniqueNetIdRef> & InFriends,const FCompletionDelegate & InCompletionDelegate)
```

AST · строки 1102–1107

```
1103 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , CompletionDelegate(InCompletionDelegate) , FriendsList(InFriends)
1106 Пустое тело функции.
```

<a id="sym-557232"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::~FOnlineAsyncTaskRailQueryFriendsPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1109 · function

```
FOnlineAsyncTaskRailQueryFriendsPresence::~FOnlineAsyncTaskRailQueryFriendsPresence()
```

AST · строки 1109–1111

```
1110 Пустое тело функции.
```

<a id="sym-557233"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1114 · prototype

```
void FOnlineAsyncTaskRailQueryFriendsPresence::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556980)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557234"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1115 · prototype

```
void FOnlineAsyncTaskRailQueryFriendsPresence::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556982)

<a id="sym-557235"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1116 · prototype

```
void FOnlineAsyncTaskRailQueryFriendsPresence::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556983)

<a id="sym-557236"></a>

## FOnlineAsyncTaskRailQueryFriendsPresence::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1117 · function

```
FString FOnlineAsyncTaskRailQueryFriendsPresence::ToString() const
```

AST · строки 1117–1117

```
1117 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailQueryFriendsPresence bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557237"></a>

## FSendInviteTaskResult::FSendInviteTaskResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1135 · prototype

```
FSendInviteTaskResult::FSendInviteTaskResult()
```

Явное объявление · строки 1135–1135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557238"></a>

## FSendInviteTaskResult::FSendInviteTaskResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1136 · function

```
FSendInviteTaskResult::FSendInviteTaskResult(const FString & InInviteStr)
```

AST · строки 1136–1138

```
1137 Инициализирует — : InviteStr(InInviteStr)
1138 Пустое тело функции.
```

<a id="sym-557239"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1151 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailSendInviteComplete,const FSendInviteTaskResult &)
```

Явное объявление · строки 1151–1151

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailSendInviteComplete,const FSendInviteTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557240"></a>

## FOnlineAsyncTaskRailSendInvite::FOnlineAsyncTaskRailSendInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1163 · prototype

```
FOnlineAsyncTaskRailSendInvite::FOnlineAsyncTaskRailSendInvite()
```

Явное объявление · строки 1163–1163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557241"></a>

## FOnlineAsyncTaskRailSendInvite::FOnlineAsyncTaskRailSendInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1164 · function

```
FOnlineAsyncTaskRailSendInvite::FOnlineAsyncTaskRailSendInvite(FOnlineSubsystemTencent * InSubsystem,const FString & InInviteStr,const TArray<FUniqueNetIdRef> & InUserIds,const FOnOnlineAsyncTaskRailSendInviteComplete & InCompletionDelegate)
```

AST · строки 1164–1170

```
1165 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventUsersInviteUsersResult}) , UserIds(InUserIds) , CompletionDelegate(InCompletionDelegate) , TaskResult(InInviteStr)
1169 Пустое тело функции.
```

<a id="sym-557242"></a>

## FOnlineAsyncTaskRailSendInvite::~FOnlineAsyncTaskRailSendInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1172 · function

```
FOnlineAsyncTaskRailSendInvite::~FOnlineAsyncTaskRailSendInvite()
```

AST · строки 1172–1174

```
1173 Пустое тело функции.
```

<a id="sym-557243"></a>

## FOnlineAsyncTaskRailSendInvite::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1177 · prototype

```
void FOnlineAsyncTaskRailSendInvite::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556984)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557244"></a>

## FOnlineAsyncTaskRailSendInvite::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1178 · prototype

```
void FOnlineAsyncTaskRailSendInvite::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556985)

<a id="sym-557245"></a>

## FOnlineAsyncTaskRailSendInvite::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1179 · prototype

```
void FOnlineAsyncTaskRailSendInvite::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556986)

<a id="sym-557246"></a>

## FOnlineAsyncTaskRailSendInvite::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1180 · function

```
FString FOnlineAsyncTaskRailSendInvite::ToString() const
```

AST · строки 1180–1180

```
1180 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailSendInvite bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557247"></a>

## FOnlineAsyncTaskRailSendInvite::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1184 · prototype

```
void FOnlineAsyncTaskRailSendInvite::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556987)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557248"></a>

## FOnlineAsyncTaskRailSendInvite::OnRailEventFriendsSendInviteResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1189 · prototype

```
void FOnlineAsyncTaskRailSendInvite::OnRailEventFriendsSendInviteResult(const rail::rail_event::RailUsersInviteUsersResult * InviteResult)
```

[Разбор связанной реализации](symbols-0557.md#sym-556988)

<a id="sym-557249"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1215 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailGetInviteDetailsComplete,const FGetInviteDetailsTaskResult &)
```

Явное объявление · строки 1215–1215

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailGetInviteDetailsComplete,const FGetInviteDetailsTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557250"></a>

## FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1226 · prototype

```
FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails()
```

Явное объявление · строки 1226–1226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557251"></a>

## FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1227 · prototype

```
FOnlineAsyncTaskRailGetInviteDetails::FOnlineAsyncTaskRailGetInviteDetails(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailGetInviteDetailsComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556989)

<a id="sym-557252"></a>

## FOnlineAsyncTaskRailGetInviteDetails::~FOnlineAsyncTaskRailGetInviteDetails

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1229 · function

```
FOnlineAsyncTaskRailGetInviteDetails::~FOnlineAsyncTaskRailGetInviteDetails()
```

AST · строки 1229–1231

```
1230 Пустое тело функции.
```

<a id="sym-557253"></a>

## FOnlineAsyncTaskRailGetInviteDetails::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1234 · prototype

```
void FOnlineAsyncTaskRailGetInviteDetails::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556990)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557254"></a>

## FOnlineAsyncTaskRailGetInviteDetails::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1235 · prototype

```
void FOnlineAsyncTaskRailGetInviteDetails::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556991)

<a id="sym-557255"></a>

## FOnlineAsyncTaskRailGetInviteDetails::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1236 · prototype

```
void FOnlineAsyncTaskRailGetInviteDetails::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556992)

<a id="sym-557256"></a>

## FOnlineAsyncTaskRailGetInviteDetails::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1237 · function

```
FString FOnlineAsyncTaskRailGetInviteDetails::ToString() const
```

AST · строки 1237–1237

```
1237 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailGetInviteDetails bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557257"></a>

## FOnlineAsyncTaskRailGetInviteDetails::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1241 · prototype

```
void FOnlineAsyncTaskRailGetInviteDetails::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556993)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557258"></a>

## FOnlineAsyncTaskRailGetInviteDetails::OnRailEventFriendsGetInviteDetailsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1246 · prototype

```
void FOnlineAsyncTaskRailGetInviteDetails::OnRailEventFriendsGetInviteDetailsResult(const rail::rail_event::RailUsersGetInviteDetailResult * InviteDetails)
```

[Разбор связанной реализации](symbols-0557.md#sym-556994)

<a id="sym-557259"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1291 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailQueryFriendPlayedGamesComplete,const FQueryFriendPlayedGamesTaskResult &)
```

Явное объявление · строки 1291–1291

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailQueryFriendPlayedGamesComplete,const FQueryFriendPlayedGamesTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557260"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1303 · prototype

```
FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo()
```

Явное объявление · строки 1303–1303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557261"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1304 · prototype

```
FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRail & InUserId,const FOnOnlineAsyncTaskRailQueryFriendPlayedGamesComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0557.md#sym-556995)

<a id="sym-557262"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::~FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1306 · function

```
FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::~FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo()
```

AST · строки 1306–1308

```
1307 Пустое тело функции.
```

<a id="sym-557263"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1311 · prototype

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Initialize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556996)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557264"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1312 · prototype

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::Finalize()
```

[Разбор связанной реализации](symbols-0557.md#sym-556997)

<a id="sym-557265"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1313 · prototype

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0557.md#sym-556998)

<a id="sym-557266"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1314 · function

```
FString FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::ToString() const
```

AST · строки 1314–1314

```
1314 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557267"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1318 · prototype

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0557.md#sym-556999)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557268"></a>

## FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEventQueryFriendPlayedGamesResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1323 · prototype

```
void FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo::OnRailEventQueryFriendPlayedGamesResult(const rail::rail_event::RailFriendsQueryFriendPlayedGamesResult * PlayedGamesDetail)
```

[Разбор связанной реализации](symbols-0557.md#sym-557000)

<a id="sym-557269"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1347 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete,const FReportPlayedWithUsersTaskResult &)
```

Явное объявление · строки 1347–1347

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete,const FReportPlayedWithUsersTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557270"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1358 · prototype

```
FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers()
```

Явное объявление · строки 1358–1358

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557271"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1359 · prototype

```
FOnlineAsyncTaskRailReportPlayedWithUsers::FOnlineAsyncTaskRailReportPlayedWithUsers(FOnlineSubsystemTencent * InSubsystem,const TArray<FReportPlayedWithUser> & InUsersReported,const FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557001)

<a id="sym-557272"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::~FOnlineAsyncTaskRailReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1361 · function

```
FOnlineAsyncTaskRailReportPlayedWithUsers::~FOnlineAsyncTaskRailReportPlayedWithUsers()
```

AST · строки 1361–1363

```
1362 Пустое тело функции.
```

<a id="sym-557273"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1366 · prototype

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557002)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557274"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1367 · prototype

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::Finalize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557003)

<a id="sym-557275"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1368 · prototype

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557004)

<a id="sym-557276"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1369 · function

```
FString FOnlineAsyncTaskRailReportPlayedWithUsers::ToString() const
```

AST · строки 1369–1369

```
1369 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailReportPlayedWithUsers bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557277"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1373 · prototype

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557005)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557278"></a>

## FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEventReportPlayedWithUsers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1378 · prototype

```
void FOnlineAsyncTaskRailReportPlayedWithUsers::OnRailEventReportPlayedWithUsers(const rail::rail_event::RailFriendsReportPlayedWithUserListResult * PlayedGamesDetail)
```

[Разбор связанной реализации](symbols-0558.md#sym-557006)

<a id="sym-557279"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1402 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailQueryPlayedWithFriendsListComplete,const FQueryPlayedWithFriendsListTaskResult &)
```

Явное объявление · строки 1402–1402

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailQueryPlayedWithFriendsListComplete,const FQueryPlayedWithFriendsListTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557280"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1413 · prototype

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList()
```

Явное объявление · строки 1413–1413

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557281"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1414 · prototype

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsList::FOnlineAsyncTaskRailQueryPlayedWithFriendsList(FOnlineSubsystemTencent * InSubsystem,const FOnOnlineAsyncTaskRailQueryPlayedWithFriendsListComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557007)

<a id="sym-557282"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::~FOnlineAsyncTaskRailQueryPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1416 · function

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsList::~FOnlineAsyncTaskRailQueryPlayedWithFriendsList()
```

AST · строки 1416–1418

```
1417 Пустое тело функции.
```

<a id="sym-557283"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1421 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557008)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557284"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1422 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::Finalize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557009)

<a id="sym-557285"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1423 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557010)

<a id="sym-557286"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1424 · function

```
FString FOnlineAsyncTaskRailQueryPlayedWithFriendsList::ToString() const
```

AST · строки 1424–1424

```
1424 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailQueryPlayedWithFriendsList bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557287"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1428 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557011)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557288"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEventPlayedWithFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1433 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsList::OnRailEventPlayedWithFriendsList(const rail::rail_event::RailFriendsQueryPlayedWithFriendsListResult * PlayedFriendsList)
```

[Разбор связанной реализации](symbols-0558.md#sym-557012)

<a id="sym-557289"></a>

## FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers::FRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1453 · prototype

```
FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers::FRecentPlayers()
```

Явное объявление · строки 1453–1453

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557290"></a>

## FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers::FRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1454 · function

```
FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers::FRecentPlayers(const FUniqueNetIdRef InUserId,const FDateTime & InLastPlayed)
```

AST · строки 1454–1459

```
1455 Инициализирует — : UserId(InUserId) , LastPlayed(InLastPlayed)
1457 Пустое тело функции.
```

<a id="sym-557291"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1472 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete,const FQueryPlayedWithFriendsTimeTaskResult &)
```

Явное объявление · строки 1472–1472

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete,const FQueryPlayedWithFriendsTimeTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557292"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1483 · prototype

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime()
```

Явное объявление · строки 1483–1483

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557293"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1484 · prototype

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::FOnlineAsyncTaskRailQueryPlayedWithFriendsTime(FOnlineSubsystemTencent * InSubsystem,const TArray<FUniqueNetIdRef> & InUserIds,const FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557013)

<a id="sym-557294"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::~FOnlineAsyncTaskRailQueryPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1486 · function

```
FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::~FOnlineAsyncTaskRailQueryPlayedWithFriendsTime()
```

AST · строки 1486–1488

```
1487 Пустое тело функции.
```

<a id="sym-557295"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1491 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557014)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557296"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Finalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1492 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::Finalize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557015)

<a id="sym-557297"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1493 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557016)

<a id="sym-557298"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1494 · function

```
FString FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::ToString() const
```

AST · строки 1494–1494

```
1494 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailQueryPlayedWithFriendsTime bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557299"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1498 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEvent(rail::RAIL_EVENT_ID event_id,rail::EventBase * param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557017)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557300"></a>

## FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEventPlayedWithFriendsTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1503 · prototype

```
void FOnlineAsyncTaskRailQueryPlayedWithFriendsTime::OnRailEventPlayedWithFriendsTime(const rail::rail_event::RailFriendsQueryPlayedWithFriendsTimeResult * PlayedTimeResult)
```

[Разбор связанной реализации](symbols-0558.md#sym-557018)

<a id="sym-557301"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1527 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailRequestAllAssetsComplete,const FRequestAllAssetsTaskResult &)
```

Явное объявление · строки 1527–1527

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailRequestAllAssetsComplete,const FRequestAllAssetsTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557302"></a>

## FOnlineAsyncTaskRailRequestAllAssets::FOnlineAsyncTaskRailRequestAllAssets

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1533 · prototype

```
FOnlineAsyncTaskRailRequestAllAssets::FOnlineAsyncTaskRailRequestAllAssets()
```

Явное объявление · строки 1533–1533

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557303"></a>

## FOnlineAsyncTaskRailRequestAllAssets::FOnlineAsyncTaskRailRequestAllAssets

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1534 · function

```
FOnlineAsyncTaskRailRequestAllAssets::FOnlineAsyncTaskRailRequestAllAssets(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRef & InUserId,const FOnOnlineAsyncTaskRailRequestAllAssetsComplete & InCompletionDelegate)
```

AST · строки 1534–1539

```
1535 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventAssetsRequestAllAssetsFinished}) , UserId(InUserId) , CompletionDelegate(InCompletionDelegate)
1538 Пустое тело функции.
```

<a id="sym-557304"></a>

## FOnlineAsyncTaskRailRequestAllAssets::~FOnlineAsyncTaskRailRequestAllAssets

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1541 · function

```
FOnlineAsyncTaskRailRequestAllAssets::~FOnlineAsyncTaskRailRequestAllAssets()
```

AST · строки 1541–1543

```
1542 Пустое тело функции.
```

<a id="sym-557305"></a>

## FOnlineAsyncTaskRailRequestAllAssets::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1546 · prototype

```
void FOnlineAsyncTaskRailRequestAllAssets::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557019)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557306"></a>

## FOnlineAsyncTaskRailRequestAllAssets::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1547 · prototype

```
void FOnlineAsyncTaskRailRequestAllAssets::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557020)

<a id="sym-557307"></a>

## FOnlineAsyncTaskRailRequestAllAssets::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1548 · function

```
FString FOnlineAsyncTaskRailRequestAllAssets::ToString() const
```

AST · строки 1548–1548

```
1548 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailRequestAllAssets bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557308"></a>

## FOnlineAsyncTaskRailRequestAllAssets::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1552 · prototype

```
void FOnlineAsyncTaskRailRequestAllAssets::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557021)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557309"></a>

## FOnlineAsyncTaskRailRequestAllAssets::OnRailRequestAllAssetsFinished

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1556 · prototype

```
void FOnlineAsyncTaskRailRequestAllAssets::OnRailRequestAllAssetsFinished(const rail::rail_event::RequestAllAssetsFinished * AssetsResponse)
```

[Разбор связанной реализации](symbols-0558.md#sym-557022)

<a id="sym-557310"></a>

## FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1571 · prototype

```
FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged()
```

Явное объявление · строки 1571–1571

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557311"></a>

## FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1572 · prototype

```
FOnlineAsyncEventRailAssetsChanged::FOnlineAsyncEventRailAssetsChanged(FOnlineSubsystemTencent * InSubsystem,const rail::rail_event::RailAssetsChanged * InParams)
```

[Разбор связанной реализации](symbols-0558.md#sym-557023)

<a id="sym-557312"></a>

## FOnlineAsyncEventRailAssetsChanged::~FOnlineAsyncEventRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1574 · prototype

```
FOnlineAsyncEventRailAssetsChanged::~FOnlineAsyncEventRailAssetsChanged()
```

Явное объявление · строки 1574–1574

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557313"></a>

## FOnlineAsyncEventRailAssetsChanged::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1577 · prototype

```
void FOnlineAsyncEventRailAssetsChanged::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557024)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557314"></a>

## FOnlineAsyncEventRailAssetsChanged::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1578 · function

```
FString FOnlineAsyncEventRailAssetsChanged::ToString() const
```

AST · строки 1578–1581

```
1580 Возвращает FString::Printf(TEXT("FOnlineAsyncEventRailAssetsChanged"))
```

<a id="sym-557315"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1603 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailRequestAllPurchasableProductsComplete,const FRequestAllPurchasableProductsTaskResult &)
```

Явное объявление · строки 1603–1603

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailRequestAllPurchasableProductsComplete,const FRequestAllPurchasableProductsTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557316"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::FOnlineAsyncTaskRailRequestAllPurchasableProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1611 · prototype

```
FOnlineAsyncTaskRailRequestAllPurchasableProducts::FOnlineAsyncTaskRailRequestAllPurchasableProducts()
```

Явное объявление · строки 1611–1611

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557317"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::FOnlineAsyncTaskRailRequestAllPurchasableProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1612 · function

```
FOnlineAsyncTaskRailRequestAllPurchasableProducts::FOnlineAsyncTaskRailRequestAllPurchasableProducts(FOnlineSubsystemTencent * InSubsystem,const FOnOnlineAsyncTaskRailRequestAllPurchasableProductsComplete & InCompletionDelegate)
```

AST · строки 1612–1616

```
1613 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventInGamePurchaseAllPurchasableProductsInfoReceived}) , CompletionDelegate(InCompletionDelegate)
1615 Пустое тело функции.
```

<a id="sym-557318"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::~FOnlineAsyncTaskRailRequestAllPurchasableProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1618 · function

```
FOnlineAsyncTaskRailRequestAllPurchasableProducts::~FOnlineAsyncTaskRailRequestAllPurchasableProducts()
```

AST · строки 1618–1620

```
1619 Пустое тело функции.
```

<a id="sym-557319"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1623 · prototype

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557025)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557320"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1624 · prototype

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557026)

<a id="sym-557321"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1625 · function

```
FString FOnlineAsyncTaskRailRequestAllPurchasableProducts::ToString() const
```

AST · строки 1625–1625

```
1625 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailRequestAllPurchasableProducts bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557322"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1629 · prototype

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557027)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557323"></a>

## FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailRequestAllPurchasableProductsResponse

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1634 · prototype

```
void FOnlineAsyncTaskRailRequestAllPurchasableProducts::OnRailRequestAllPurchasableProductsResponse(rail::rail_event::RailInGamePurchaseRequestAllPurchasableProductsResponse * Response)
```

[Разбор связанной реализации](symbols-0558.md#sym-557029)

<a id="sym-557324"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1658 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOnlineAsyncTaskRailPurchaseProductsComplete,const FPurchaseProductsTaskResult &)
```

Явное объявление · строки 1658–1658

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnlineAsyncTaskRailPurchaseProductsComplete,const FPurchaseProductsTaskResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-557325"></a>

## FOnlineAsyncTaskRailPurchaseProducts::FOnlineAsyncTaskRailPurchaseProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1666 · prototype

```
FOnlineAsyncTaskRailPurchaseProducts::FOnlineAsyncTaskRailPurchaseProducts()
```

Явное объявление · строки 1666–1666

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557326"></a>

## FOnlineAsyncTaskRailPurchaseProducts::FOnlineAsyncTaskRailPurchaseProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1667 · function

```
FOnlineAsyncTaskRailPurchaseProducts::FOnlineAsyncTaskRailPurchaseProducts(FOnlineSubsystemTencent * InSubsystem,const FUniqueNetIdRef & InUserId,const FPurchaseCheckoutRequest & InCheckoutRequest,const FOnOnlineAsyncTaskRailPurchaseProductsComplete & InCompletionDelegate)
```

AST · строки 1667–1675

```
1668 Инициализирует — : FOnlineAsyncTaskRail(InSubsystem, {rail::kRailEventInGamePurchasePurchaseProductsToAssetsResult}) , UserId(InUserId) , CheckoutRequest(InCheckoutRequest) , CompletionDelegate(InCompletionDelegate)
1674 Записывает в bCanTimeout значение false
```

<a id="sym-557327"></a>

## FOnlineAsyncTaskRailPurchaseProducts::~FOnlineAsyncTaskRailPurchaseProducts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1677 · function

```
FOnlineAsyncTaskRailPurchaseProducts::~FOnlineAsyncTaskRailPurchaseProducts()
```

AST · строки 1677–1679

```
1678 Пустое тело функции.
```

<a id="sym-557328"></a>

## FOnlineAsyncTaskRailPurchaseProducts::Initialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1682 · prototype

```
void FOnlineAsyncTaskRailPurchaseProducts::Initialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557030)

Комментарий исходника

```
~ Begin FOnlineAsyncTask interface
```

<a id="sym-557329"></a>

## FOnlineAsyncTaskRailPurchaseProducts::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1683 · prototype

```
void FOnlineAsyncTaskRailPurchaseProducts::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557031)

<a id="sym-557330"></a>

## FOnlineAsyncTaskRailPurchaseProducts::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1684 · function

```
FString FOnlineAsyncTaskRailPurchaseProducts::ToString() const
```

AST · строки 1684–1684

```
1684 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskRailPurchaseProducts bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-557331"></a>

## FOnlineAsyncTaskRailPurchaseProducts::OnRailEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1688 · prototype

```
void FOnlineAsyncTaskRailPurchaseProducts::OnRailEvent(rail::RAIL_EVENT_ID EventId,rail::EventBase * Param)
```

[Разбор связанной реализации](symbols-0558.md#sym-557032)

Комментарий исходника

```
~ Begin IRailEvent interface
```

<a id="sym-557332"></a>

## FOnlineAsyncTaskRailPurchaseProducts::OnRailPurchaseProductsToAssetsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1693 · prototype

```
void FOnlineAsyncTaskRailPurchaseProducts::OnRailPurchaseProductsToAssetsResult(rail::rail_event::RailInGamePurchasePurchaseProductsToAssetsResponse * Response)
```

[Разбор связанной реализации](symbols-0558.md#sym-557034)

<a id="sym-557333"></a>

## FOnlineAsyncTaskRailPurchaseProducts::HandlePurchaseProductsResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineAsyncTasksTencent.h, строка 1694 · prototype

```
void FOnlineAsyncTaskRailPurchaseProducts::HandlePurchaseProductsResult(const TOptional<rail::RailResult> RailResult)
```

[Разбор связанной реализации](symbols-0558.md#sym-557033)

<a id="sym-557334"></a>

## FOnlineExternalUITencent::ShowLoginUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 11 · function

```
bool FOnlineExternalUITencent::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 11–14

```
13 Возвращает false
```

<a id="sym-557335"></a>

## FOnlineExternalUITencent::ShowFriendsUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 16 · function

```
bool FOnlineExternalUITencent::ShowFriendsUI(int32 LocalUserNum)
```

AST · строки 16–21

```
18 Объявляет — FOnlineAsyncTaskRailShowFloatingWindow* NewTask = new FOnlineAsyncTaskRailShowFloatingWindow(TencentSubsystem, rail::EnumRailWindowType::kRailWindowFriendList);
19 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
20 Возвращает true
```

<a id="sym-557336"></a>

## FOnlineExternalUITencent::ShowInviteUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 23 · function

```
bool FOnlineExternalUITencent::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-557337"></a>

## FOnlineExternalUITencent::ShowAchievementsUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 28 · function

```
bool FOnlineExternalUITencent::ShowAchievementsUI(int32 LocalUserNum)
```

AST · строки 28–33

```
30 Объявляет — FOnlineAsyncTaskRailShowFloatingWindow* NewTask = new FOnlineAsyncTaskRailShowFloatingWindow(TencentSubsystem, rail::EnumRailWindowType::kRailWindowAchievement);
31 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
32 Возвращает true
```

<a id="sym-557338"></a>

## FOnlineExternalUITencent::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 35 · function

```
bool FOnlineExternalUITencent::ShowLeaderboardUI(const FString & LeaderboardName)
```

AST · строки 35–40

```
37 Объявляет — FOnlineAsyncTaskRailShowFloatingWindow* NewTask = new FOnlineAsyncTaskRailShowFloatingWindow(TencentSubsystem, rail::EnumRailWindowType::kRailWindowLeaderboard);
38 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
39 Возвращает true
```

<a id="sym-557339"></a>

## FOnlineExternalUITencent::ShowWebURL

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 42 · function

```
bool FOnlineExternalUITencent::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-557340"></a>

## FOnlineExternalUITencent::CloseWebURL

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 47 · function

```
bool FOnlineExternalUITencent::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-557341"></a>

## FOnlineExternalUITencent::ShowProfileUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 52 · function

```
bool FOnlineExternalUITencent::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-557342"></a>

## FOnlineExternalUITencent::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 57 · function

```
bool FOnlineExternalUITencent::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-557343"></a>

## FOnlineExternalUITencent::ShowStoreUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 62 · function

```
bool FOnlineExternalUITencent::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-557344"></a>

## FOnlineExternalUITencent::ShowSendMessageUI

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineExternalUITencent.cpp, строка 67 · function

```
bool FOnlineExternalUITencent::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-557345"></a>

## FOnlineFriendTencent::FOnlineFriendTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 15 · function

```
FOnlineFriendTencent::FOnlineFriendTencent(FOnlineSubsystemTencent * InTencentSubsystem,const FUniqueNetIdRailRef InUserId)
```

AST · строки 15–19

```
16 Инициализирует — : TencentSubsystem(InTencentSubsystem) , UserId(InUserId)
18 Пустое тело функции.
```

<a id="sym-557346"></a>

## FOnlineFriendTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 21 · function

```
FUniqueNetIdRef FOnlineFriendTencent::GetUserId() const
```

AST · строки 21–24

```
23 Возвращает UserId
```

<a id="sym-557347"></a>

## FOnlineFriendTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 26 · function

```
FString FOnlineFriendTencent::GetRealName() const
```

AST · строки 26–31

```
28 Объявляет — FString Result;
29 Вызывает GetAccountData(USER_ATTR_REALNAME, Result)
30 Возвращает Result
```

<a id="sym-557348"></a>

## FOnlineFriendTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 33 · function

```
FString FOnlineFriendTencent::GetDisplayName(const FString & Platform) const
```

AST · строки 33–38

```
35 Объявляет — FString Result;
36 Вызывает GetAccountData(USER_ATTR_DISPLAYNAME, Result)
37 Возвращает Result
```

<a id="sym-557349"></a>

## FOnlineFriendTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 40 · function

```
bool FOnlineFriendTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-557350"></a>

## FOnlineFriendTencent::GetInviteStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 45 · function

```
EInviteStatus::Type FOnlineFriendTencent::GetInviteStatus() const
```

AST · строки 45–49

```
48 Возвращает EInviteStatus::Accepted
```

<a id="sym-557351"></a>

## FOnlineFriendTencent::GetPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 51 · function

```
const FOnlineUserPresence & FOnlineFriendTencent::GetPresence() const
```

Границы Ctags · строки 51–66

```
53 Объявляет — TSharedPtr<FOnlineUserPresence> Presence;
54 Если (TencentSubsystem != nullptr && TencentSubsystem->GetPresenceInterface().IsValid() && TencentSubsystem->GetPresenceInterface()->GetCachedPresence(*UserId, Presence) == EOnlineCachedResult::Success && Presence.IsValid())
59   Возвращает *Presence
61 Иначе
63   Объявляет — static FOnlineUserPresence DefaultPresence;
64   Возвращает DefaultPresence
```

<a id="sym-557352"></a>

## FOnlineRecentPlayerTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 68 · function

```
FUniqueNetIdRef FOnlineRecentPlayerTencent::GetUserId() const
```

AST · строки 68–71

```
70 Возвращает UserId
```

<a id="sym-557353"></a>

## FOnlineRecentPlayerTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 73 · function

```
FString FOnlineRecentPlayerTencent::GetRealName() const
```

AST · строки 73–78

```
75 Объявляет — FString Result;
76 Вызывает GetAccountData(USER_ATTR_REALNAME, Result)
77 Возвращает Result
```

<a id="sym-557354"></a>

## FOnlineRecentPlayerTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 80 · function

```
FString FOnlineRecentPlayerTencent::GetDisplayName(const FString & Platform) const
```

AST · строки 80–85

```
82 Объявляет — FString Result;
83 Вызывает GetAccountData(USER_ATTR_DISPLAYNAME, Result)
84 Возвращает Result
```

<a id="sym-557355"></a>

## FOnlineRecentPlayerTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 87 · function

```
bool FOnlineRecentPlayerTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-557356"></a>

## FOnlineRecentPlayerTencent::GetLastSeen

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 92 · function

```
FDateTime FOnlineRecentPlayerTencent::GetLastSeen() const
```

AST · строки 92–95

```
94 Возвращает LastSeen
```

<a id="sym-557357"></a>

## FOnlineFriendsTencent::FOnlineFriendsTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 97 · function

```
FOnlineFriendsTencent::FOnlineFriendsTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 97–100

```
98 Инициализирует — : TencentSubsystem(InSubsystem)
99 Пустое тело функции.
```

<a id="sym-557358"></a>

## FOnlineFriendsTencent::~FOnlineFriendsTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 102 · function

```
FOnlineFriendsTencent::~FOnlineFriendsTencent()
```

AST · строки 102–109

```
104 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
105 Если (IdentityInt.IsValid())
107   Вызывает IdentityInt->ClearOnLoginChangedDelegate_Handle(OnLoginChangedHandle)
```

<a id="sym-557359"></a>

## FOnlineFriendsTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 111 · function

```
bool FOnlineFriendsTencent::Init()
```

AST · строки 111–121

```
113 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
114 Если (IdentityInt.IsValid())
116   Записывает в OnLoginChangedHandle значение IdentityInt->AddOnLoginChangedDelegate_Handle(FOnLoginChangedDelegate::CreateThreadSafeSP(this, &FOnlineFriendsTencent::OnLoginChanged))
117   Возвращает true
120 Возвращает false
```

<a id="sym-557360"></a>

## FOnlineFriendsTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 123 · function

```
void FOnlineFriendsTencent::OnLoginChanged(int32 LocalUserNum)
```

AST · строки 123–140

```
125 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
126 Если (IdentityInt.IsValid())
128   Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->GetUniquePlayerId(LocalUserNum));
129   Если (UserId.IsValid())
131     Объявляет — ELoginStatus::Type LoginStatus = IdentityInt->GetLoginStatus(LocalUserNum);
132     Если (LoginStatus == ELoginStatus::NotLoggedIn)
135       Вызывает FriendsLists.Remove(static_cast<rail::RailID>(*UserId))
136       Вызывает RecentPlayersLists.Remove(UserId.ToSharedRef())
```

<a id="sym-557361"></a>

## FOnlineFriendsTencent::ReadFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 142 · function

```
bool FOnlineFriendsTencent::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 142–241

```
144 Объявляет — FOnlineError Error(EOnlineErrorResult::Unknown);
145 Объявляет — bool bIsQueryingUsers = false;
147 Если (!OnQueryUsersForFriendsListCompleteDelegate.IsValid())
149   Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
151     Объявляет — IOnlineUserPtr TencentUser = TencentSubsystem->GetUserInterface();
152     Если (TencentUser.IsValid())
154       Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
155       Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
156       Если (Result == rail::kSuccess)
158         Объявляет — FOnlinePresenceTencentPtr PresenceInt = StaticCastSharedPtr<FOnlinePresenceTencent>(TencentSubsystem->GetPresenceInterface());
160         Объявляет — TArray<FUniqueNetIdRef> FriendIds;
161         Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
163           Объявляет — const rail::RailFriendInfo& RailFriendInfo(Friends[RailIdx]);
164           Если (RailFriendInfo.friend_rail_id != rail::kInvalidRailId)
166             Объявляет — FUniqueNetIdRef FriendId(FUniqueNetIdRail::Create(RailFriendInfo.friend_rail_id));
167             Вызывает UE_LOG_ONLINE_FRIEND(VeryVerbose, TEXT("Friend Id: %s State: %s"), *FriendId->ToDebugString(), *LexToString(RailFriendInfo.online_state.friend_online_state))
169             Вызывает PresenceInt->SetUserOnlineState(*FriendId, RailOnlineStateToOnlinePresence(RailFriendInfo.online_state.friend_online_state))
170             Вызывает FriendIds.Add(FriendId)
172           Иначе
174             Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Invalid friend in friends list"))
178         Записывает в Error значение FOnlineError::Success()
179         Если (FriendIds.Num() > 0)
181           Объявляет — FOnQueryUserInfoCompleteDelegate CompletionDelegate;
182           Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineFriendsTencent::OnQueryUsersForFriendsListComplete, ListName, FriendIds)
184           Записывает в OnQueryUsersForFriendsListCompleteDelegate значение TencentUser->AddOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, CompletionDelegate)
185           Вызывает UE_LOG_ONLINE_FRIEND(VeryVerbose, TEXT("ReadFriendsList: Starting lookup of %d FriendIds user infos"), FriendIds.Num())
186           Записывает в bIsQueryingUsers значение TencentUser->QueryUserInfo(LocalUserNum, FriendIds)
187           Если (!bIsQueryingUsers)
189             Записывает в Error.bSucceeded значение false
190             Вызывает Error.SetFromErrorCode(TEXT("QueryUserInfo request failed"))
193         Иначе
196           Вызывает UE_LOG_ONLINE_FRIEND(VeryVerbose, TEXT("ReadFriendsList: No friends to lookup"))
199       Иначе
201         Вызывает Error.SetFromErrorCode(FString::Printf(TEXT("IRailFriends.GetFriendsList failed: %s"), *LexToString(Result)))
204     Иначе
206       Вызывает Error.SetFromErrorCode(TEXT("No TencentUser interface"))
209   Иначе
211     Вызывает Error.SetFromErrorCode(TEXT("No RailFriends interface"))
214 Иначе
218   Записывает в Error.bSucceeded значение true
219   Записывает в bIsQueryingUsers значение true
222 Если (!Error.WasSuccessful())
224   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("ReadFriendsList request failed. %s"), *Error.ToLogString())
227 Объявляет — const bool bSucceeded = Error.WasSuccessful();
228 Если (!bSucceeded || !bIsQueryingUsers)
230   Вызывает TencentSubsystem->ExecuteNextTick([Delegate, LocalUserNum, ListName, MovedError = MoveTemp(Error)]() { Delegate.ExecuteIfBound(LocalUserNum, MovedError.WasSuccessful(), ListName, MovedError.GetErrorCode()); })
235 Иначе
237   Вызывает OnReadFriendsListCompleteDelegates.Add(Delegate)
240 Возвращает bSucceeded
```

<a id="sym-557362"></a>

## FOnlineFriendsTencent::ReadFriendsList::__anon3de9abfa0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 231 · function

```
FOnlineFriendsTencent::ReadFriendsList::__anon3de9abfa0102()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [Delegate, LocalUserNum, ListName, MovedError = MoveTemp(Error)]
232 Вызывает Delegate.ExecuteIfBound(LocalUserNum, MovedError.WasSuccessful(), ListName, MovedError.GetErrorCode())
```

<a id="sym-557363"></a>

## FOnlineFriendsTencent::OnQueryUsersForFriendsListComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 243 · function

```
void FOnlineFriendsTencent::OnQueryUsersForFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FUniqueNetIdRef> & UserIds,const FString & ErrorStr,FString ListName,TArray<FUniqueNetIdRef> ExpectedFriendIds)
```

AST · строки 243–351

```
245 Если (UserIds.Num() != ExpectedFriendIds.Num())
248   Завершает вызов без значения
252 Перебор — for (const FUniqueNetIdRef& UserId : UserIds)
254   Цикл — for (int32 FriendIdx = 0; FriendIdx < ExpectedFriendIds.Num(); ++FriendIdx)//FUniqueNetIdRef ExpectedId : ExpectedFriendIds)
256     Объявляет — const FUniqueNetIdRef& ExpectedId = ExpectedFriendIds[FriendIdx];
257     Если (*ExpectedId == *UserId)
260       Вызывает ExpectedFriendIds.RemoveAtSwap(FriendIdx)
261       Выходит из ближайшего цикла или switch — break;
266 Если (ExpectedFriendIds.Num() > 0)
269   Завершает вызов без значения
273 Объявляет — uint32 Status = ONLINE_FAIL;
274 Объявляет — IOnlineUserPtr TencentUser = TencentSubsystem->GetUserInterface();
275 Если (TencentUser.IsValid())
277   Вызывает TencentUser->ClearOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, OnQueryUsersForFriendsListCompleteDelegate)
278   Если (bWasSuccessful)
280     Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
281     Если (IdentityInt.IsValid())
283       Объявляет — FUniqueNetIdRailPtr LocalUserId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->GetUniquePlayerId(LocalUserNum));
284       Если (LocalUserId.IsValid())
287         Объявляет — FOnlineFriendsListTencent& FriendList = FriendsLists.FindOrAdd(static_cast<rail::RailID>(*LocalUserId));
290         Объявляет — TArray<FUniqueNetIdRef> PresenceUserIds;
291         Вызывает PresenceUserIds.Empty(UserIds.Num())
292         Вызывает FriendList.Friends.Empty(UserIds.Num())
293         Перебор — for (const FUniqueNetIdRef& FriendUserId : UserIds)
295           Если (*FriendUserId != *LocalUserId)
297             Объявляет — TSharedPtr<FOnlineUser> FriendUser = TencentUser->GetUserInfo(LocalUserNum, *FriendUserId);
298             Если (FriendUser.IsValid())
300               Объявляет — FUniqueNetIdRailRef FriendRailUserId = StaticCastSharedRef<const FUniqueNetIdRail>(FriendUserId);
302               Вызывает UE_LOG_ONLINE_FRIEND(VeryVerbose, TEXT("  Id: %s"), *FriendRailUserId->ToDebugString())
303               Вызывает UE_LOG_ONLINE_FRIEND(VeryVerbose, TEXT("  Display name: %s"), *FriendUser->GetDisplayName())
305               Объявляет — TSharedRef<FOnlineFriendTencent> FriendEntry = MakeShared<FOnlineFriendTencent>(TencentSubsystem, FriendRailUserId);
306               Вызывает FriendEntry->AccountData.Add(USER_ATTR_DISPLAYNAME, FriendUser->GetDisplayName())
309               Вызывает FriendList.Friends.Add(FriendEntry)
310               Вызывает PresenceUserIds.Add(FriendUserId)
315         Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("You have %d friends."), FriendList.Friends.Num())
317         Если (PresenceUserIds.Num() > 0)
320           Объявляет — FOnlineAsyncTaskRailQueryFriendsPresence::FCompletionDelegate CompletionDelegate;
321           Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineFriendsTencent::OnQueryFriendsPresenceComplete, LocalUserNum, ListName)
322           Объявляет — FOnlineAsyncTaskRailQueryFriendsPresence* AsyncTask = new FOnlineAsyncTaskRailQueryFriendsPresence(TencentSubsystem, PresenceUserIds, CompletionDelegate);
323           Вызывает TencentSubsystem->QueueAsyncParallelTask(AsyncTask)
326         Записывает в Status значение PresenceUserIds.Num() > 0 ? ONLINE_IO_PENDING : ONLINE_SUCCESS
330   Иначе
332     Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("Query failed with error %s"), *ErrorStr)
336 Если (Status != ONLINE_IO_PENDING)
338   Если (Status == ONLINE_SUCCESS)
341     Вызывает TriggerOnFriendsChangeDelegates(LocalUserNum)
344   Объявляет — TArray<FOnReadFriendsListComplete> Delegates = MoveTemp(OnReadFriendsListCompleteDelegates);
345   Вызывает OnReadFriendsListCompleteDelegates.Empty()
346   Перебор — for (FOnReadFriendsListComplete& Delegate : Delegates)
348     Вызывает Delegate.ExecuteIfBound(LocalUserNum, (Status == ONLINE_SUCCESS), ListName, ErrorStr)
```

<a id="sym-557364"></a>

## FOnlineFriendsTencent::OnQueryFriendsPresenceComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 353 · function

```
void FOnlineFriendsTencent::OnQueryFriendsPresenceComplete(const FQueryUserPresenceTaskResult & TaskResult,int32 LocalUserNum,FString ListName)
```

AST · строки 353–367

```
355 Если (TaskResult.Error.WasSuccessful())
358   Вызывает TriggerOnFriendsChangeDelegates(LocalUserNum)
361 Объявляет — TArray<FOnReadFriendsListComplete> Delegates = MoveTemp(OnReadFriendsListCompleteDelegates);
362 Вызывает OnReadFriendsListCompleteDelegates.Empty()
363 Перебор — for (FOnReadFriendsListComplete& Delegate : Delegates)
365   Вызывает Delegate.ExecuteIfBound(LocalUserNum, TaskResult.Error.WasSuccessful(), ListName, TaskResult.Error.GetErrorMessage().ToString())
```

<a id="sym-557365"></a>

## FOnlineFriendsTencent::DeleteFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 369 · function

```
bool FOnlineFriendsTencent::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 369–380

```
372 Объявляет — FString ErrorStr;
373 Объявляет — bool bStarted = false;
374 Если (!bStarted)
376   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("DeleteFriendsList request failed. %s"), *ErrorStr)
377   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, ErrorStr)
379 Возвращает bStarted
```

<a id="sym-557366"></a>

## FOnlineFriendsTencent::SendInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 382 · function

```
bool FOnlineFriendsTencent::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 382–428

```
384 Объявляет — FString ErrorStr;
385 Объявляет — bool bStarted = false;
387 Объявляет — const FUniqueNetIdRail& RailFriendId = *static_cast<const FUniqueNetIdRail*>(&FriendId);
388 Если (RailFriendId.IsValid())
390   Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
391   Если (IdentityInt.IsValid())
393     Объявляет — FUniqueNetIdPtr LocalUserId = TencentSubsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum);
394     Если (LocalUserId.IsValid())
396       Объявляет — FOnOnlineAsyncTaskRailAddFriendComplete CompletionDelegate;
397       Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineFriendsTencent::SendInvite_Complete, LocalUserNum, FriendId.AsShared(), ListName, Delegate)
398       Объявляет — FOnlineAsyncTaskRailAddFriend* AsyncTask = new FOnlineAsyncTaskRailAddFriend(TencentSubsystem, RailFriendId, CompletionDelegate);
399       Вызывает TencentSubsystem->QueueAsyncTask(AsyncTask)
400       Записывает в bStarted значение true
402     Иначе
404       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid user %d"), LocalUserNum)
407   Иначе
409     Записывает в ErrorStr значение TEXT("Identity interface missing")
412 Иначе
414   Записывает в ErrorStr значение TEXT("Invalid friend id")
417 Если (!bStarted)
419   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("SendInvite request failed. %s"), *ErrorStr)
421   Объявляет — FUniqueNetIdRef FriendIdRef(FriendId.AsShared());
422   Вызывает TencentSubsystem->ExecuteNextTick([Delegate, LocalUserNum, FriendIdRef, ListName, ErrorStr]() { Delegate.ExecuteIfBound(LocalUserNum, false, *FriendIdRef, ListName, ErrorStr); })
427 Возвращает bStarted
```

<a id="sym-557367"></a>

## FOnlineFriendsTencent::SendInvite::__anon3de9abfa0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 423 · function

```
FOnlineFriendsTencent::SendInvite::__anon3de9abfa0202()
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [Delegate, LocalUserNum, FriendIdRef, ListName, ErrorStr]
424 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, *FriendIdRef, ListName, ErrorStr)
```

<a id="sym-557368"></a>

## FOnlineFriendsTencent::SendInvite_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 430 · function

```
void FOnlineFriendsTencent::SendInvite_Complete(const FOnlineError & Result,const int32 LocalUserNum,const FUniqueNetIdRef FriendId,const FString ListName,const FOnSendInviteComplete CompletionDelegate)
```

AST · строки 430–445

```
432 Если (Result.WasSuccessful())
434   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("Friend invite successfully sent to %s"), *FriendId->ToDebugString())
436 Иначе
438   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Failed to send friend invitation to %s: %s"), *FriendId->ToString(), *Result.ToLogString())
441 Вызывает TencentSubsystem->ExecuteNextTick([CompletionDelegate, LocalUserNum, FriendId, ListName, Result]() { CompletionDelegate.ExecuteIfBound(LocalUserNum, Result.WasSuccessful(), *FriendId, ListName, Result.GetErrorCode()); })
```

<a id="sym-557369"></a>

## FOnlineFriendsTencent::SendInvite_Complete::__anon3de9abfa0302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 442 · function

```
FOnlineFriendsTencent::SendInvite_Complete::__anon3de9abfa0302()
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — [CompletionDelegate, LocalUserNum, FriendId, ListName, Result]
443 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, Result.WasSuccessful(), *FriendId, ListName, Result.GetErrorCode())
```

<a id="sym-557370"></a>

## FOnlineFriendsTencent::AcceptInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 447 · function

```
bool FOnlineFriendsTencent::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 447–459

```
450 Объявляет — FString ErrorStr;
451 Объявляет — bool bStarted = false;
453 Если (!bStarted)
455   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("AcceptInvite request failed. %s"), *ErrorStr)
456   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, ErrorStr)
458 Возвращает bStarted
```

<a id="sym-557371"></a>

## FOnlineFriendsTencent::RejectInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 461 · function

```
bool FOnlineFriendsTencent::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 461–473

```
464 Объявляет — FString ErrorStr;
465 Объявляет — bool bStarted = false;
467 Если (!bStarted)
469   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("RejectInvite request failed. %s"), *ErrorStr)
470   Вызывает TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, FriendId, ListName, ErrorStr)
472 Возвращает bStarted
```

<a id="sym-557372"></a>

## FOnlineFriendsTencent::SetFriendAlias

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 475 · function

```
void FOnlineFriendsTencent::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 475–483

```
477 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
478 Вызывает TencentSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::SetFriendAlias is not implemented")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-557373"></a>

## FOnlineFriendsTencent::SetFriendAlias::__anon3de9abfa0402

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 479 · function

```
FOnlineFriendsTencent::SetFriendAlias::__anon3de9abfa0402()
```

Лямбда AST · строки 479–482

```
478 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
480 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::SetFriendAlias is not implemented"))
481 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-557374"></a>

## FOnlineFriendsTencent::DeleteFriendAlias

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 485 · function

```
void FOnlineFriendsTencent::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 485–493

```
487 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
488 Вызывает TencentSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::DeleteFriendAlias is not implemented")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-557375"></a>

## FOnlineFriendsTencent::DeleteFriendAlias::__anon3de9abfa0502

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 489 · function

```
FOnlineFriendsTencent::DeleteFriendAlias::__anon3de9abfa0502()
```

Лямбда AST · строки 489–492

```
488 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
490 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::DeleteFriendAlias is not implemented"))
491 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-557376"></a>

## FOnlineFriendsTencent::DeleteFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 495 · function

```
bool FOnlineFriendsTencent::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 495–507

```
498 Объявляет — FString ErrorStr;
499 Объявляет — bool bStarted = false;
501 Если (!bStarted)
503   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("DeleteFriend request failed. %s"), *ErrorStr)
504   Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, FriendId, ListName, ErrorStr)
506 Возвращает bStarted
```

<a id="sym-557377"></a>

## FOnlineFriendsTencent::GetFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 509 · function

```
bool FOnlineFriendsTencent::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST · строки 509–544

```
511 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
512 Если (IdentityInt.IsValid())
514   Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->GetUniquePlayerId(LocalUserNum));
515   Если (UserId.IsValid())
517     Объявляет — FOnlineFriendsListTencent* FriendList = FriendsLists.Find(static_cast<rail::RailID>(*UserId));
518     Если (FriendList != nullptr)
520       Вызывает OutFriends.Empty(FriendList->Friends.Num())
521       Перебор — for (const TSharedRef<FOnlineFriendTencent>& Friend : FriendList->Friends)
523         Вызывает OutFriends.Add(Friend)
525       Возвращает true
527     Иначе
529       Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsTencent::GetFriendsList - Unable to find friends lists for %s"), *UserId->ToDebugString())
532   Иначе
534     Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::GetFriendsList - UserId invalid"))
537 Иначе
539   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::GetFriendsList - OssIdentityTencent invalid"))
542 Вызывает OutFriends.Empty()
543 Возвращает false
```

<a id="sym-557378"></a>

## FOnlineFriendsTencent::GetFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 546 · function

```
TSharedPtr<FOnlineFriend> FOnlineFriendsTencent::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 546–549

```
548 Возвращает FindFriendEntry(LocalUserNum, (const FUniqueNetIdRail&)FriendId, false)
```

<a id="sym-557379"></a>

## FOnlineFriendsTencent::IsFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 551 · function

```
bool FOnlineFriendsTencent::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 551–556

```
553 Объявляет — TSharedPtr<const FOnlineFriend> TencentFriend = GetFriend(LocalUserNum, FriendId, ListName);
554 Объявляет — const bool bIsFriend = TencentFriend.IsValid() && TencentFriend->GetInviteStatus() == EInviteStatus::Accepted;
555 Возвращает bIsFriend
```

<a id="sym-557380"></a>

## FOnlineFriendsTencent::AddRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 558 · function

```
void FOnlineFriendsTencent::AddRecentPlayers(const FUniqueNetId & UserId,const TArray<FReportPlayedWithUser> & InRecentPlayers,const FString & ListName,const FOnAddRecentPlayersComplete & InCompletionDelegate)
```

AST · строки 558–658

```
560 Объявляет — bool bTriggerDelegate = true;
561 Объявляет — FOnlineError Error(EOnlineErrorResult::Unknown);
563 Объявляет — FUniqueNetIdRef UserIdRef = UserId.AsShared();
564 Если (InRecentPlayers.Num() > 0)
566   Объявляет — FOnlineIdentityTencentPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityTencent>(TencentSubsystem->GetIdentityInterface());
568   Объявляет — TArray<FReportPlayedWithUser> RecentPlayersCopy = InRecentPlayers;
569   Вызывает RecentPlayersCopy.RemoveAll([IdentityInt](const FReportPlayedWithUser& Candidate) { // Remove local players from report int32 LocalUserNum = INDEX_NONE; return IdentityInt->GetLocalUserIdx(*Candidate.UserId, LocalUserNum); })
576   Если (RecentPlayersCopy.Num() > 0)
578     Записывает в Error значение FOnlineError::Success()
580     Объявляет — static FTimespan TenMinutes(10 * ETimespan::TicksPerMinute);
581     Объявляет — const FDateTime TenMinutesAgo = FDateTime::UtcNow() - TenMinutes;
584     Объявляет — TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayersMap = RecentPlayersLists.FindOrAdd(UserIdRef);
585     Перебор — for (const TSharedRef<FOnlineRecentPlayerTencent>& CachedPlayer : RecentPlayersMap)
587       Цикл — for (int32 PlayerIdx = 0; PlayerIdx < RecentPlayersCopy.Num(); ++PlayerIdx)
589         Если ((*CachedPlayer->GetUserId() == *RecentPlayersCopy[PlayerIdx].UserId) && (CachedPlayer->LastSeen > TenMinutesAgo))
592           Вызывает RecentPlayersCopy.RemoveAtSwap(PlayerIdx)
593           Выходит из ближайшего цикла или switch — break;
598     Если (RecentPlayersCopy.Num() > 0)
600       Объявляет — TWeakPtr<FOnlineFriendsTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
601       Объявляет — FOnlineAsyncTaskRailReportPlayedWithUsers* NewTask = new FOnlineAsyncTaskRailReportPlayedWithUsers(TencentSubsystem, RecentPlayersCopy, FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete::CreateLambda([LocalWeakThis, UserIdRef, InCompletionDelegate](const FReportPlayedWithUsersTaskResult& Result) { if (Result.Error.WasSuccessful()) { FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayersMap = StrongThis->RecentPlayersLists.FindOrAdd(UserIdRef); for (const FReportPlayedWithUser& UserReport : Result.UsersReported) { TSharedRef<FOnlineRecentPlayerTencent>* FoundPlayer = RecentPlayersMap.FindByPredicate([UserReport](const TSharedRef<FOnlineRecentPlayerTencent>& Candidate) { return *Candidate->GetUserId() == *UserReport.UserId; }); if (FoundPlayer) { (*FoundPlayer)->LastSeen = FDateTime::UtcNow(); } else { TSharedRef<FOnlineRecentPlayerTencent> RecentPlayer = MakeShared<FOnlineRecentPlayerTencent>(UserReport.UserId); RecentPlayer->LastSeen = FDateTime::UtcNow(); RecentPlayersMap.Emplace(RecentPlayer); } } } } InCompletionDelegate.ExecuteIfBound(*UserIdRef, Result.Error); }));
632       Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
633       Записывает в bTriggerDelegate значение false
635     Иначе
637       Вызывает Error.SetFromErrorCode(TEXT("only_cached_players"))
640   Иначе
642     Вызывает Error.SetFromErrorCode(TEXT("only_local_players"))
643     Записывает в Error.bSucceeded значение true
646 Иначе
648   Вызывает Error.SetFromErrorCode(TEXT("no_recent_players"))
651 Если (bTriggerDelegate)
653   Вызывает TencentSubsystem->ExecuteNextTick([UserIdRef, MoveError = MoveTemp(Error), InCompletionDelegate]() { InCompletionDelegate.ExecuteIfBound(*UserIdRef, MoveError); })
```

<a id="sym-557381"></a>

## FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0602

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 570 · function

```
FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0602(const FReportPlayedWithUser& Candidate)
```

Лямбда AST · строки 570–574

```
569 Захват лямбды — [IdentityInt]
572 Объявляет — int32 LocalUserNum = INDEX_NONE;
573 Возвращает IdentityInt->GetLocalUserIdx(*Candidate.UserId, LocalUserNum)
```

<a id="sym-557382"></a>

## FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0702

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 602 · function

```
FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0702(const FReportPlayedWithUsersTaskResult& Result)
```

Лямбда AST · строки 602–630

```
601 Захват лямбды — [LocalWeakThis, UserIdRef, InCompletionDelegate]
603 Если (Result.Error.WasSuccessful())
605   Объявляет — FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin());
606   Если (StrongThis.IsValid())
608     Объявляет — TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayersMap = StrongThis->RecentPlayersLists.FindOrAdd(UserIdRef);
609     Перебор — for (const FReportPlayedWithUser& UserReport : Result.UsersReported)
611       Объявляет — TSharedRef<FOnlineRecentPlayerTencent>* FoundPlayer = RecentPlayersMap.FindByPredicate([UserReport](const TSharedRef<FOnlineRecentPlayerTencent>& Candidate) { return *Candidate->GetUserId() == *UserReport.UserId; });
616       Если (FoundPlayer)
618         Записывает в (*FoundPlayer)->LastSeen значение FDateTime::UtcNow()
620       Иначе
622         Объявляет — TSharedRef<FOnlineRecentPlayerTencent> RecentPlayer = MakeShared<FOnlineRecentPlayerTencent>(UserReport.UserId);
623         Записывает в RecentPlayer->LastSeen значение FDateTime::UtcNow()
624         Вызывает RecentPlayersMap.Emplace(RecentPlayer)
629 Вызывает InCompletionDelegate.ExecuteIfBound(*UserIdRef, Result.Error)
```

<a id="sym-557383"></a>

## FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0702::__anon3de9abfa0802

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 612 · function

```
FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0702::__anon3de9abfa0802(const TSharedRef<FOnlineRecentPlayerTencent>& Candidate)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [UserReport]
613 Возвращает *Candidate->GetUserId() == *UserReport.UserId
```

<a id="sym-557384"></a>

## FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0902

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 654 · function

```
FOnlineFriendsTencent::AddRecentPlayers::__anon3de9abfa0902()
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [UserIdRef, MoveError = MoveTemp(Error), InCompletionDelegate]
655 Вызывает InCompletionDelegate.ExecuteIfBound(*UserIdRef, MoveError)
```

<a id="sym-557385"></a>

## FOnlineFriendsTencent::QueryRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 660 · function

```
bool FOnlineFriendsTencent::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 660–739

```
662 Объявляет — FOnlineError Error(EOnlineErrorResult::Unknown);
663 Объявляет — bool bStarted = false;
664 Если (UserId.IsValid())
666   Объявляет — FUniqueNetIdRef UserIdRef = UserId.AsShared();
667   Объявляет — TWeakPtr<FOnlineFriendsTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
668   Объявляет — FOnlineAsyncTaskRailQueryPlayedWithFriendsList* NewTask = new FOnlineAsyncTaskRailQueryPlayedWithFriendsList(TencentSubsystem, FOnOnlineAsyncTaskRailQueryPlayedWithFriendsListComplete::CreateLambda([LocalWeakThis, UserIdRef, Namespace](const FQueryPlayedWithFriendsListTaskResult& Result) { FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (Result.Error.WasSuccessful()) { if (Result.UsersPlayedWith.Num() > 0) { FOnlineAsyncTaskRailQueryPlayedWithFriendsTime* InnerTask = new FOnlineAsyncTaskRailQueryPlayedWithFriendsTime(StrongThis->TencentSubsystem, Result.UsersPlayedWith, FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete::CreateLambda([LocalWeakThis, UserIdRef, Namespace](const FQueryPlayedWithFriendsTimeTaskResult& Result) { FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (Result.Error.WasSuccessful()) { TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayerList = StrongThis->RecentPlayersLists.FindOrAdd(UserIdRef); for (const FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers& LastPlayedWith : Result.LastPlayedWithUsers) { TSharedPtr<FOnlineRecentPlayerTencent> ExistingPlayer = nullptr; for (TSharedRef<FOnlineRecentPlayerTencent> RecentPlayer : RecentPlayerList) { if (*RecentPlayer->GetUserId() == *LastPlayedWith.UserId) { ExistingPlayer = RecentPlayer; break; } } if (!ExistingPlayer.IsValid()) { ExistingPlayer = MakeShared<FOnlineRecentPlayerTencent>(LastPlayedWith.UserId); RecentPlayerList.Add(ExistingPlayer.ToSharedRef()); } ExistingPlayer->LastSeen = LastPlayedWith.LastPlayed; } } StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, Result.Error.WasSuccessful(), Result.Error.GetErrorMessage().ToString()); } })); StrongThis->TencentSubsystem->QueueAsyncTask(InnerTask); } else { StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, true, FString()); } } else { StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, false, Result.Error.GetErrorMessage().ToString()); } } }));
724   Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
725   Записывает в Error значение FOnlineError::Success()
727 Иначе
729   Вызывает Error.SetFromErrorCode(TEXT("invalid_user_id"))
732 Если (!Error.WasSuccessful())
734   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("QueryRecentPlayers request failed. %s"), *Error.ToLogString())
735   Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(UserId, Namespace, false, Error.GetErrorMessage().ToString())
738 Возвращает Error.WasSuccessful()
```

<a id="sym-557386"></a>

## FOnlineFriendsTencent::QueryRecentPlayers::__anon3de9abfa0a02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 669 · function

```
FOnlineFriendsTencent::QueryRecentPlayers::__anon3de9abfa0a02(const FQueryPlayedWithFriendsListTaskResult& Result)
```

Лямбда AST · строки 669–722

```
668 Захват лямбды — [LocalWeakThis, UserIdRef, Namespace]
670 Объявляет — FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin());
671 Если (StrongThis.IsValid())
673   Если (Result.Error.WasSuccessful())
675     Если (Result.UsersPlayedWith.Num() > 0)
677       Объявляет — FOnlineAsyncTaskRailQueryPlayedWithFriendsTime* InnerTask = new FOnlineAsyncTaskRailQueryPlayedWithFriendsTime(StrongThis->TencentSubsystem, Result.UsersPlayedWith, FOnOnlineAsyncTaskRailQueryPlayedWithFriendsTimeComplete::CreateLambda([LocalWeakThis, UserIdRef, Namespace](const FQueryPlayedWithFriendsTimeTaskResult& Result) { FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (Result.Error.WasSuccessful()) { TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayerList = StrongThis->RecentPlayersLists.FindOrAdd(UserIdRef); for (const FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers& LastPlayedWith : Result.LastPlayedWithUsers) { TSharedPtr<FOnlineRecentPlayerTencent> ExistingPlayer = nullptr; for (TSharedRef<FOnlineRecentPlayerTencent> RecentPlayer : RecentPlayerList) { if (*RecentPlayer->GetUserId() == *LastPlayedWith.UserId) { ExistingPlayer = RecentPlayer; break; } } if (!ExistingPlayer.IsValid()) { ExistingPlayer = MakeShared<FOnlineRecentPlayerTencent>(LastPlayedWith.UserId); RecentPlayerList.Add(ExistingPlayer.ToSharedRef()); } ExistingPlayer->LastSeen = LastPlayedWith.LastPlayed; } } StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, Result.Error.WasSuccessful(), Result.Error.GetErrorMessage().ToString()); } }));
710       Вызывает StrongThis->TencentSubsystem->QueueAsyncTask(InnerTask)
712     Иначе
714       Вызывает StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, true, FString())
717   Иначе
719     Вызывает StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, false, Result.Error.GetErrorMessage().ToString())
```

<a id="sym-557387"></a>

## FOnlineFriendsTencent::QueryRecentPlayers::__anon3de9abfa0a02::__anon3de9abfa0b02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 678 · function

```
FOnlineFriendsTencent::QueryRecentPlayers::__anon3de9abfa0a02::__anon3de9abfa0b02(const FQueryPlayedWithFriendsTimeTaskResult& Result)
```

Лямбда AST · строки 678–709

```
677 Захват лямбды — [LocalWeakThis, UserIdRef, Namespace]
679 Объявляет — FOnlineFriendsTencentPtr StrongThis = StaticCastSharedPtr<FOnlineFriendsTencent>(LocalWeakThis.Pin());
680 Если (StrongThis.IsValid())
682   Если (Result.Error.WasSuccessful())
684     Объявляет — TArray<TSharedRef<FOnlineRecentPlayerTencent>>& RecentPlayerList = StrongThis->RecentPlayersLists.FindOrAdd(UserIdRef);
685     Перебор — for (const FQueryPlayedWithFriendsTimeTaskResult::FRecentPlayers& LastPlayedWith : Result.LastPlayedWithUsers)
687       Объявляет — TSharedPtr<FOnlineRecentPlayerTencent> ExistingPlayer = nullptr;
688       Перебор — for (TSharedRef<FOnlineRecentPlayerTencent> RecentPlayer : RecentPlayerList)
690         Если (*RecentPlayer->GetUserId() == *LastPlayedWith.UserId)
692           Записывает в ExistingPlayer значение RecentPlayer
693           Выходит из ближайшего цикла или switch — break;
697       Если (!ExistingPlayer.IsValid())
699         Записывает в ExistingPlayer значение MakeShared<FOnlineRecentPlayerTencent>(LastPlayedWith.UserId)
700         Вызывает RecentPlayerList.Add(ExistingPlayer.ToSharedRef())
703       Записывает в ExistingPlayer->LastSeen значение LastPlayedWith.LastPlayed
707   Вызывает StrongThis->TriggerOnQueryRecentPlayersCompleteDelegates(*UserIdRef, Namespace, Result.Error.WasSuccessful(), Result.Error.GetErrorMessage().ToString())
```

<a id="sym-557388"></a>

## FOnlineFriendsTencent::GetRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 741 · function

```
bool FOnlineFriendsTencent::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

AST · строки 741–754

```
744 Вызывает OutRecentPlayers.Empty()
746 Если (UserId.IsValid())
749 Иначе
751   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::GetRecentPlayers - UserId invalid"))
753 Возвращает false
```

<a id="sym-557389"></a>

## FOnlineFriendsTencent::DumpRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 756 · function

```
void FOnlineFriendsTencent::DumpRecentPlayers() const
```

AST · строки 756–769

```
758 Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("Recent Players"))
759 Перебор — for (const TPair<FUniqueNetIdRef, TArray<TSharedRef<FOnlineRecentPlayerTencent>>>& SingleUserList : RecentPlayersLists)
761   Объявляет — const FUniqueNetIdRef& UserId = SingleUserList.Key;
762   Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("LocalUser: %s"), *UserId->ToDebugString())
763   Перебор — for (const TSharedRef<FOnlineRecentPlayerTencent>& RecentPlayer : SingleUserList.Value)
765     Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("    User: %s"), *RecentPlayer->GetUserId()->ToDebugString())
766     Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("    LastSeen: %s"), *RecentPlayer->GetLastSeen().ToString())
```

<a id="sym-557390"></a>

## FOnlineFriendsTencent::BlockPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 771 · function

```
bool FOnlineFriendsTencent::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

AST · строки 771–782

```
774 Объявляет — FString ErrorStr;
775 Объявляет — bool bStarted = false;
777 Если (!bStarted)
779   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Block Player request failed. %s"), *ErrorStr)
781 Возвращает bStarted
```

<a id="sym-557391"></a>

## FOnlineFriendsTencent::UnblockPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 784 · function

```
bool FOnlineFriendsTencent::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

AST · строки 784–795

```
787 Объявляет — FString ErrorStr;
788 Объявляет — bool bStarted = false;
790 Если (!bStarted)
792   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Unblock request failed. %s"), *ErrorStr)
794 Возвращает bStarted
```

<a id="sym-557392"></a>

## FOnlineFriendsTencent::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 797 · function

```
bool FOnlineFriendsTencent::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

AST · строки 797–809

```
800 Объявляет — FString ErrorStr;
801 Объявляет — bool bStarted = false;
803 Если (!bStarted)
805   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("QueryBlockedPlayers request failed. %s"), *ErrorStr)
806   Вызывает TriggerOnQueryBlockedPlayersCompleteDelegates(UserId, false, ErrorStr)
808 Возвращает bStarted
```

<a id="sym-557393"></a>

## FOnlineFriendsTencent::GetBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 811 · function

```
bool FOnlineFriendsTencent::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

AST · строки 811–824

```
814 Вызывает OutBlockedPlayers.Empty()
816 Если (UserId.IsValid())
819 Иначе
821   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::GetBlockedPlayers - UserId invalid"))
823 Возвращает false
```

<a id="sym-557394"></a>

## FOnlineFriendsTencent::IsPlayerBlocked

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 826 · function

```
bool FOnlineFriendsTencent::IsPlayerBlocked(const FUniqueNetId & LocalUserId,const FUniqueNetId & PeerUserId) const
```

AST · строки 826–839

```
829 Если (LocalUserId.IsValid() && PeerUserId.IsValid())
832 Иначе
834   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsTencent::IsPlayerBlocked - LocalUserId %s, PeerUserId %s"), LocalUserId.IsValid() ? TEXT("valid") : TEXT("invalid"), PeerUserId.IsValid() ? TEXT("valid") : TEXT("invalid"))
838 Возвращает false
```

<a id="sym-557395"></a>

## FOnlineFriendsTencent::OnRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 841 · function

```
void FOnlineFriendsTencent::OnRailFriendsListChanged(const FUniqueNetIdRail & UserId)
```

AST · строки 841–860

```
844 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
845 Если (IdentityInt.IsValid())
847   Объявляет — const FPlatformUserId PlatformUserId = IdentityInt->GetPlatformUserIdFromUniqueNetId(UserId);
848   Объявляет — static const FString FriendsListName(TEXT(""));
849   Объявляет — static const FOnReadFriendsListComplete CompletionDelegate;
850   Объявляет — const bool bReadFriendsListResult = ReadFriendsList(PlatformUserId, FriendsListName, CompletionDelegate);
851   Если (!bReadFriendsListResult)
853     Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsTencent::OnRailFriendsListChanged: ReadFriendsList failed"))
856 Иначе
858   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsTencent::OnRailFriendsListChanged: No identity interface"))
```

<a id="sym-557396"></a>

## FOnlineFriendsTencent::FindFriendEntry

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 862 · function

```
TSharedPtr<FOnlineFriendTencent> FOnlineFriendsTencent::FindFriendEntry(int32 LocalUserNum,const FUniqueNetIdRail & FriendId,bool bAddIfMissing)
```

AST · строки 862–898

```
864 Объявляет — TSharedPtr<FOnlineFriendTencent> Result;
865 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
866 Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->GetUniquePlayerId(LocalUserNum));
867 Если (UserId.IsValid())
870   Объявляет — FOnlineFriendsListTencent* FriendList = FriendsLists.Find((rail::RailID)(*UserId));
872   Если (bAddIfMissing && FriendList == nullptr)
874     Записывает в FriendList значение &FriendsLists.Add((rail::RailID)(*UserId), FOnlineFriendsListTencent())
876   Если (FriendList != nullptr)
879     Перебор — for (auto Friend : FriendList->Friends)
881       Если (*Friend->GetUserId() == FriendId)
883         Записывает в Result значение Friend
884         Выходит из ближайшего цикла или switch — break;
888     Если (bAddIfMissing && !Result.IsValid())
890       Объявляет — FUniqueNetIdRailRef FriendUserId = StaticCastSharedRef<const FUniqueNetIdRail>(FriendId.AsShared());
891       Объявляет — TSharedRef<FOnlineFriendTencent> FriendEntry = MakeShared<FOnlineFriendTencent>(TencentSubsystem, FriendUserId);
892       Вызывает FriendList->Friends.Add(FriendEntry)
893       Записывает в Result значение FriendEntry
897 Возвращает Result
```

<a id="sym-557397"></a>

## FOnlineFriendsTencent::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.cpp, строка 900 · function

```
void FOnlineFriendsTencent::DumpBlockedPlayers() const
```

AST · строки 900–903

```
902 Вызывает UE_LOG_ONLINE_FRIEND(Display, TEXT("Blocked Players NYI"))
```

<a id="sym-557398"></a>

## FOnlineFriendTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 28 · prototype

```
FUniqueNetIdRef FOnlineFriendTencent::GetUserId() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557346)

<a id="sym-557399"></a>

## FOnlineFriendTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 29 · prototype

```
FString FOnlineFriendTencent::GetRealName() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557347)

<a id="sym-557400"></a>

## FOnlineFriendTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 30 · prototype

```
FString FOnlineFriendTencent::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557348)

<a id="sym-557401"></a>

## FOnlineFriendTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 31 · prototype

```
bool FOnlineFriendTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557349)

<a id="sym-557402"></a>

## FOnlineFriendTencent::GetInviteStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 35 · prototype

```
EInviteStatus::Type FOnlineFriendTencent::GetInviteStatus() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557350)

<a id="sym-557403"></a>

## FOnlineFriendTencent::GetPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 36 · prototype

```
const FOnlineUserPresence & FOnlineFriendTencent::GetPresence() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557351)

<a id="sym-557404"></a>

## FOnlineFriendTencent::FOnlineFriendTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 41 · prototype

```
FOnlineFriendTencent::FOnlineFriendTencent(FOnlineSubsystemTencent * InTencentSubsystem,const FUniqueNetIdRailRef InUserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557345)

Комментарий исходника

```
Init constructor
```

<a id="sym-557405"></a>

## FOnlineFriendTencent::~FOnlineFriendTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 46 · function

```
FOnlineFriendTencent::~FOnlineFriendTencent()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-557406"></a>

## FOnlineFriendTencent::GetAccountData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 58 · function

```
bool FOnlineFriendTencent::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 58–67

```
60 Объявляет — const FString* FoundVal = AccountData.Find(Key);
61 Если (FoundVal != NULL)
63   Записывает в OutVal значение *FoundVal
64   Возвращает true
66 Возвращает false
```

<a id="sym-557407"></a>

## FOnlineFriendsListTencent::FOnlineFriendsListTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 87 · function

```
FOnlineFriendsListTencent::FOnlineFriendsListTencent(const FString & InListName=TEXT (""))
```

AST · строки 87–90

```
88 Инициализирует — : ListName(InListName)
89 Пустое тело функции.
```

<a id="sym-557408"></a>

## FOnlineRecentPlayerTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 110 · prototype

```
FUniqueNetIdRef FOnlineRecentPlayerTencent::GetUserId() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557352)

<a id="sym-557409"></a>

## FOnlineRecentPlayerTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 111 · prototype

```
FString FOnlineRecentPlayerTencent::GetRealName() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557353)

<a id="sym-557410"></a>

## FOnlineRecentPlayerTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 112 · prototype

```
FString FOnlineRecentPlayerTencent::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557354)

<a id="sym-557411"></a>

## FOnlineRecentPlayerTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 113 · prototype

```
bool FOnlineRecentPlayerTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557355)

<a id="sym-557412"></a>

## FOnlineRecentPlayerTencent::GetLastSeen

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 117 · prototype

```
FDateTime FOnlineRecentPlayerTencent::GetLastSeen() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557356)

<a id="sym-557413"></a>

## FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 122 · function

```
FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent(const FUniqueNetId & InUserId)
```

AST · строки 122–125

```
123 Инициализирует — : UserId(InUserId.AsShared())
124 Пустое тело функции.
```

<a id="sym-557414"></a>

## FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 127 · function

```
FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent(const FUniqueNetIdRef & InUserId)
```

AST · строки 127–130

```
128 Инициализирует — : UserId(InUserId)
129 Пустое тело функции.
```

<a id="sym-557415"></a>

## FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 132 · function

```
FOnlineRecentPlayerTencent::FOnlineRecentPlayerTencent(const FString & InUserId=TEXT (""))
```

AST · строки 132–135

```
133 Инициализирует — : UserId(FUniqueNetIdRail::Create(InUserId))
134 Пустое тело функции.
```

<a id="sym-557416"></a>

## FOnlineRecentPlayerTencent::~FOnlineRecentPlayerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 140 · function

```
FOnlineRecentPlayerTencent::~FOnlineRecentPlayerTencent()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-557417"></a>

## FOnlineRecentPlayerTencent::GetAccountData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 152 · function

```
bool FOnlineRecentPlayerTencent::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 152–161

```
154 Объявляет — const FString* FoundVal = AccountData.Find(Key);
155 Если (FoundVal != NULL)
157   Записывает в OutVal значение *FoundVal
158   Возвращает true
160 Возвращает false
```

<a id="sym-557418"></a>

## FOnlineFriendsTencent::ReadFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 184 · prototype

```
bool FOnlineFriendsTencent::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557361)

Комментарий исходника

```
~ Begin IOnlineFriends Interface
```

<a id="sym-557419"></a>

## FOnlineFriendsTencent::DeleteFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 185 · prototype

```
bool FOnlineFriendsTencent::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557365)

<a id="sym-557420"></a>

## FOnlineFriendsTencent::SendInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 186 · prototype

```
bool FOnlineFriendsTencent::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557366)

<a id="sym-557421"></a>

## FOnlineFriendsTencent::AcceptInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 187 · prototype

```
bool FOnlineFriendsTencent::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557370)

<a id="sym-557422"></a>

## FOnlineFriendsTencent::RejectInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 188 · prototype

```
bool FOnlineFriendsTencent::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557371)

<a id="sym-557423"></a>

## FOnlineFriendsTencent::SetFriendAlias

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 189 · prototype

```
void FOnlineFriendsTencent::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557372)

<a id="sym-557424"></a>

## FOnlineFriendsTencent::DeleteFriendAlias

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 190 · prototype

```
void FOnlineFriendsTencent::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557374)

<a id="sym-557425"></a>

## FOnlineFriendsTencent::DeleteFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 191 · prototype

```
bool FOnlineFriendsTencent::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557376)

<a id="sym-557426"></a>

## FOnlineFriendsTencent::GetFriendsList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 192 · prototype

```
bool FOnlineFriendsTencent::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0558.md#sym-557377)

<a id="sym-557427"></a>

## FOnlineFriendsTencent::GetFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 193 · prototype

```
TSharedPtr<FOnlineFriend> FOnlineFriendsTencent::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557378)

<a id="sym-557428"></a>

## FOnlineFriendsTencent::IsFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 194 · prototype

```
bool FOnlineFriendsTencent::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557379)

<a id="sym-557429"></a>

## FOnlineFriendsTencent::AddRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 195 · prototype

```
void FOnlineFriendsTencent::AddRecentPlayers(const FUniqueNetId & UserId,const TArray<FReportPlayedWithUser> & InRecentPlayers,const FString & ListName,const FOnAddRecentPlayersComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557380)

<a id="sym-557430"></a>

## FOnlineFriendsTencent::QueryRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 196 · prototype

```
bool FOnlineFriendsTencent::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0558.md#sym-557385)

<a id="sym-557431"></a>

## FOnlineFriendsTencent::GetRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 197 · prototype

```
bool FOnlineFriendsTencent::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0558.md#sym-557388)

<a id="sym-557432"></a>

## FOnlineFriendsTencent::DumpRecentPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 198 · prototype

```
void FOnlineFriendsTencent::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557389)

<a id="sym-557433"></a>

## FOnlineFriendsTencent::BlockPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 199 · prototype

```
bool FOnlineFriendsTencent::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557390)

<a id="sym-557434"></a>

## FOnlineFriendsTencent::UnblockPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 200 · prototype

```
bool FOnlineFriendsTencent::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557391)

<a id="sym-557435"></a>

## FOnlineFriendsTencent::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 201 · prototype

```
bool FOnlineFriendsTencent::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557392)

<a id="sym-557436"></a>

## FOnlineFriendsTencent::GetBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 202 · prototype

```
bool FOnlineFriendsTencent::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0558.md#sym-557393)

<a id="sym-557437"></a>

## FOnlineFriendsTencent::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 203 · prototype

```
void FOnlineFriendsTencent::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557397)

<a id="sym-557438"></a>

## FOnlineFriendsTencent::FOnlineFriendsTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 213 · prototype

```
FOnlineFriendsTencent::FOnlineFriendsTencent(FOnlineSubsystemTencent * InSubsystem)
```

[Разбор связанной реализации](symbols-0558.md#sym-557357)

Комментарий исходника

```
Constructor

@param InSubsystem subsystem being used
```

<a id="sym-557439"></a>

## FOnlineFriendsTencent::~FOnlineFriendsTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 218 · prototype

```
FOnlineFriendsTencent::~FOnlineFriendsTencent()
```

[Разбор связанной реализации](symbols-0558.md#sym-557358)

Комментарий исходника

```
Destructor
```

<a id="sym-557440"></a>

## FOnlineFriendsTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 225 · prototype

```
bool FOnlineFriendsTencent::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557359)

Комментарий исходника

```
Initialize the interface

@return true if successful, false otherwise
```

<a id="sym-557441"></a>

## FOnlineFriendsTencent::IsPlayerBlocked

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 235 · prototype

```
bool FOnlineFriendsTencent::IsPlayerBlocked(const FUniqueNetId & LocalUserId,const FUniqueNetId & PeerUserId) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557394)

Комментарий исходника

```
Check to see if a single player is blocked.  Used as an alternative to GetBlockedPlayers which involves array copying

@param LocalUserId User whose block list we will be checking against
@param PeerUserId User who we want to check if they are blocked

@return true if the peer user is blocked, false if not
```

<a id="sym-557442"></a>

## FOnlineFriendsTencent::OnRailFriendsListChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 240 · prototype

```
void FOnlineFriendsTencent::OnRailFriendsListChanged(const FUniqueNetIdRail & UserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557395)

Комментарий исходника

```
Called when Rail informs us the friends list has changed
```

<a id="sym-557443"></a>

## FOnlineFriendsTencent::OnQueryUsersForFriendsListComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 253 · prototype

```
void FOnlineFriendsTencent::OnQueryUsersForFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FUniqueNetIdRef> & UserIds,const FString & ErrorStr,FString ListName,TArray<FUniqueNetIdRef> ExpectedFriendIds)
```

[Разбор связанной реализации](symbols-0558.md#sym-557363)

Комментарий исходника

```
Delegate fired when query user info is complete for a list of Tencent friends

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param UserIds list of user ids that were queried
@param ErrorStr string representing the error condition
@param ListName name of the friends list to use
```

<a id="sym-557444"></a>

## FOnlineFriendsTencent::OnQueryFriendsPresenceComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 262 · prototype

```
void FOnlineFriendsTencent::OnQueryFriendsPresenceComplete(const FQueryUserPresenceTaskResult & TaskResult,int32 LocalUserNum,FString ListName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557364)

Комментарий исходника

```
Delegate fired when query presence is complete for a list of Tencent friends

@param TaskResult result of the async action
@param LocalUserNum the controller number of the associated user that made the request
@param ListName name of the friends list to use
```

<a id="sym-557445"></a>

## FOnlineFriendsTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 269 · prototype

```
void FOnlineFriendsTencent::OnLoginChanged(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0558.md#sym-557360)

Комментарий исходника

```
Notification that login status has changed for a user

@param LocalUserNum id of local user whose login status has changed
```

<a id="sym-557446"></a>

## FOnlineFriendsTencent::FindFriendEntry

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 280 · prototype

```
TSharedPtr<FOnlineFriendTencent> FOnlineFriendsTencent::FindFriendEntry(int32 LocalUserNum,const FUniqueNetIdRail & FriendId,bool bAddIfMissing)
```

[Разбор связанной реализации](symbols-0558.md#sym-557396)

Комментарий исходника

```
Find an existing friend entry that is cached

@param LocalUserNum user with friends list to operate on
@param FriendId id of friend to find
@param bAddIfMissing add new entry to cache if true

@return friend entry pointer if found or NULL if not found
```

<a id="sym-557447"></a>

## FOnlineFriendsTencent::SendInvite_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 283 · prototype

```
void FOnlineFriendsTencent::SendInvite_Complete(const FOnlineError & Result,const int32 LocalUserNum,const FUniqueNetIdRef FriendId,const FString ListName,const FOnSendInviteComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557368)

Комментарий исходника

```
Called when the SendInvite async task has completed
```

<a id="sym-557448"></a>

## FOnlineFriendsTencent::FOnlineFriendsTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineFriendsTencent.h, строка 288 · prototype

```
FOnlineFriendsTencent::FOnlineFriendsTencent()
```

Явное объявление · строки 288–288

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557449"></a>

## FOnlineIdentityTencent::GetLocalUserIdx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 6 · function

```
bool FOnlineIdentityTencent::GetLocalUserIdx(const FUniqueNetId & UserId,int32 & OutLocalIdx) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 6–17

```
8 Цикл — for (TMap<int32, FUniqueNetIdPtr >::TConstIterator It(UserIds); It; ++It)
10   Если (*It->Value == UserId)
12     Записывает в OutLocalIdx значение It->Key
13     Возвращает true
16 Возвращает false
```

<a id="sym-557450"></a>

## FOnlineIdentityTencent::FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 22 · function

```
FOnlineIdentityTencent::FOnlineIdentityTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-557451"></a>

## FOnlineIdentityTencent::~FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 23 · function

```
FOnlineIdentityTencent::~FOnlineIdentityTencent()
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-557452"></a>

## FOnlineIdentityTencent::GetUserAccountTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 24 · function

```
TSharedPtr<FUserOnlineAccountTencent> FOnlineIdentityTencent::GetUserAccountTencent(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-557453"></a>

## FOnlineIdentityTencent::Login

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 25 · function

```
bool FOnlineIdentityTencent::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-557454"></a>

## FOnlineIdentityTencent::Logout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 26 · function

```
bool FOnlineIdentityTencent::Logout(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-557455"></a>

## FOnlineIdentityTencent::AutoLogin

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 27 · function

```
bool FOnlineIdentityTencent::AutoLogin(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-557456"></a>

## FOnlineIdentityTencent::GetUserAccount

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 28 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityTencent::GetUserAccount(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-557457"></a>

## FOnlineIdentityTencent::GetAllUserAccounts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 29 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityTencent::GetAllUserAccounts() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 29–29

```
29 Возвращает TArray<TSharedPtr<FUserOnlineAccount> >()
```

<a id="sym-557458"></a>

## FOnlineIdentityTencent::GetUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 30 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::GetUniquePlayerId(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-557459"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 31 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-557460"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 32 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(const FString & Str)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-557461"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 33 · function

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 33–33

```
33 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-557462"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 34 · function

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 34–34

```
34 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-557463"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 35 · function

```
FString FOnlineIdentityTencent::GetPlayerNickname(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FString()
```

<a id="sym-557464"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 36 · function

```
FString FOnlineIdentityTencent::GetPlayerNickname(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FString()
```

<a id="sym-557465"></a>

## FOnlineIdentityTencent::GetAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 37 · function

```
FString FOnlineIdentityTencent::GetAuthToken(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FString()
```

<a id="sym-557466"></a>

## FOnlineIdentityTencent::GetUserPrivilege

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 38 · function

```
void FOnlineIdentityTencent::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-557467"></a>

## FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 39 · function

```
FPlatformUserId FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает результат FPlatformUserId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FPlatformUserId()
```

<a id="sym-557468"></a>

## FOnlineIdentityTencent::GetAuthType

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 40 · function

```
FString FOnlineIdentityTencent::GetAuthType() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FString()
```

<a id="sym-557469"></a>

## FOnlineIdentityTencent::RevokeAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 41 · function

```
void FOnlineIdentityTencent::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-557470"></a>

## FOnlineIdentityTencent::GetLocalUserIdx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentCommon.cpp, строка 42 · function

```
bool FOnlineIdentityTencent::GetLocalUserIdx(const FUniqueNetId & UserId,int32 & OutLocalIdx) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_TENCENT_RAIL_SDK
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-557471"></a>

## FUserOnlineAccountTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 18 · function

```
FUniqueNetIdRef FUserOnlineAccountTencent::GetUserId() const
```

AST · строки 18–21

```
20 Возвращает UserId
```

<a id="sym-557472"></a>

## FUserOnlineAccountTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 23 · function

```
FString FUserOnlineAccountTencent::GetRealName() const
```

AST · строки 23–28

```
25 Объявляет — FString Result;
26 Вызывает GetAccountData(TEXT("name"), Result)
27 Возвращает Result
```

<a id="sym-557473"></a>

## FUserOnlineAccountTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 30 · function

```
FString FUserOnlineAccountTencent::GetDisplayName(const FString & Platform) const
```

AST · строки 30–35

```
32 Объявляет — FString Result;
33 Вызывает GetAccountData(USER_ATTR_DISPLAYNAME, Result)
34 Возвращает Result
```

<a id="sym-557474"></a>

## FUserOnlineAccountTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 37 · function

```
bool FUserOnlineAccountTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 37–46

```
39 Если (AttrName.Equals(USER_ATTR_ID, ESearchCase::IgnoreCase))
41   Записывает в OutAttrValue значение UserId->ToString()
42   Возвращает true
45 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-557475"></a>

## FUserOnlineAccountTencent::SetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 48 · function

```
bool FUserOnlineAccountTencent::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

Возвращает результат SetAccountData с аргументами AttrName, AttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает SetAccountData(AttrName, AttrValue)
```

<a id="sym-557476"></a>

## FUserOnlineAccountTencent::GetAccessToken

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 53 · function

```
FString FUserOnlineAccountTencent::GetAccessToken() const
```

AST · строки 53–56

```
55 Возвращает AuthToken
```

<a id="sym-557477"></a>

## FUserOnlineAccountTencent::GetAuthAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 58 · function

```
bool FUserOnlineAccountTencent::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetUserAttribute с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetUserAttribute(AttrName, OutAttrValue)
```

<a id="sym-557478"></a>

## FOnlineIdentityTencent::GetUserAccountTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 63 · function

```
TSharedPtr<FUserOnlineAccountTencent> FOnlineIdentityTencent::GetUserAccountTencent(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 63–74

```
65 Объявляет — TSharedPtr<FUserOnlineAccountTencent> Result;
67 Если (UserAccount.IsValid() && *UserAccount->GetUserId() == UserId)
70   Записывает в Result значение UserAccount
73 Возвращает Result
```

<a id="sym-557479"></a>

## FOnlineIdentityTencent::GetUserAccount

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 76 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityTencent::GetUserAccount(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

Возвращает результат GetUserAccountTencent с аргументами UserId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetUserAccountTencent(UserId)
```

<a id="sym-557480"></a>

## FOnlineIdentityTencent::GetAllUserAccounts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 81 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityTencent::GetAllUserAccounts() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 81–91

```
83 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
85 Если (UserAccount.IsValid())
87   Вызывает Result.Add(UserAccount)
90 Возвращает Result
```

<a id="sym-557481"></a>

## FOnlineIdentityTencent::GetUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 93 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::GetUniquePlayerId(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 93–104

```
95 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
97   Объявляет — const FUniqueNetIdPtr* FoundId = UserIds.Find(LocalUserNum);
98   Если (FoundId != nullptr)
100     Возвращает *FoundId
103 Возвращает nullptr
```

<a id="sym-557482"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 106 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 106–113

```
108 Если (Bytes != nullptr && Size == sizeof(rail::RailID))
110   Возвращает FUniqueNetIdRail::Create(*reinterpret_cast<const rail::RailID*>(Bytes))
112 Возвращает nullptr
```

<a id="sym-557483"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 115 · function

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(const FString & Str)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

Возвращает результат FUniqueNetIdRail::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FUniqueNetIdRail::Create(Str)
```

<a id="sym-557484"></a>

## FOnlineIdentityTencent::Login

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 120 · function

```
bool FOnlineIdentityTencent::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 120–199

```
122 Объявляет — FString ErrorStr;
124 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Login starting for user %d"), LocalUserNum)
127 Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
129   Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
133 Объявляет — rail::IRailPlayer* RailPlayer = nullptr;
134 Если (ErrorStr.IsEmpty())
136   Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
137   Если (RailSDK.IsInitialized())
139     Объявляет — rail::IRailFactory* const RailFactory = RailSDK.RailFactory();
140     Если (RailFactory)
142       Записывает в RailPlayer значение RailFactory->RailPlayer()
143       Если (!RailPlayer)
145         Записывает в ErrorStr значение TEXT("Failed to get RailPlayer")
148     Иначе
150       Записывает в ErrorStr значение TEXT("Failed to get RailFactory")
153   Иначе
155     Записывает в ErrorStr значение TEXT("Failed to initialize Rail")
159 Если (ErrorStr.IsEmpty())
161   Объявляет — const bool bIsNewAccount = !UserAccount.IsValid();
162   Объявляет — const rail::RailID RailId = RailPlayer->GetRailID();
163   Если (bIsNewAccount)
165     Объявляет — FUniqueNetIdRef UserId = FUniqueNetIdRail::Create(RailId);
166     Записывает в UserAccount значение MakeShared<FUserOnlineAccountTencent>(UserId)
168     Объявляет — rail::RailString RailPlayerName;
169     Объявляет — rail::RailResult RailPlayerNameResult = RailPlayer->GetPlayerName(&RailPlayerName);
170     Если (RailPlayerNameResult == rail::RailResult::kSuccess)
172       Объявляет — FString PlayerName = LexToString(RailPlayerName);
173       Вызывает UserAccount->AccountData.Emplace(USER_ATTR_DISPLAYNAME, MoveTemp(PlayerName))
175     Иначе
177       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Failed to get RailPlayer PlayerName with result %s"), *LexToString(RailPlayerNameResult))
181     Вызывает UserIds.Emplace(LocalUserNum, UserAccount->GetUserId())
184   Объявляет — FOnlineAsyncTaskRailAcquireSessionTicket::FCompletionDelegate CompletionDelegate;
185   Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineIdentityTencent::OnRailAcquireSessionTicket, LocalUserNum, bIsNewAccount)
186   Вызывает Subsystem->QueueAsyncTask(new FOnlineAsyncTaskRailAcquireSessionTicket(Subsystem, RailId, CompletionDelegate))
188   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Logged in user %d with token=%s"), LocalUserNum, *UserAccount->AuthToken)
191 Объявляет — const bool bWasSuccessful = ErrorStr.IsEmpty();
192 Если (!bWasSuccessful)
194   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Login request failed. %s"), *ErrorStr)
195   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, bWasSuccessful, *FUniqueNetIdRail::EmptyId(), ErrorStr)
198 Возвращает bWasSuccessful
```

<a id="sym-557485"></a>

## FOnlineIdentityTencent::OnRailAcquireSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 201 · function

```
void FOnlineIdentityTencent::OnRailAcquireSessionTicket(const FOnlineError & OnlineError,const FString & SessionTicket,int32 LocalUserNum,const bool bIsNewUser)
```

AST · строки 201–227

```
203 Если (OnlineError.WasSuccessful())
205   Если (UserAccount.IsValid())
207     Объявляет — const FUniqueNetIdRail& UserId = static_cast<const FUniqueNetIdRail&>(*UserAccount->GetUserId());
208     Записывает в UserAccount->AuthToken значение FString::Printf(TEXT("%llu:%s:%s"), UserId.RailID.get_id(), *Subsystem->GetAppId(), *SessionTicket)
209     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, UserId, OnlineError.GetErrorCode())
210     Если (bIsNewUser)
212       Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, UserId)
213       Вызывает TriggerOnLoginChangedDelegates(LocalUserNum)
216   Иначе
218     Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("FOnlineIdentityTencent::OnRailAcquireSessionTicket: Missing UserAccount! Did we call logout?"))
221 Иначе
224   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Login request failed (delegate). %s"), *OnlineError.ToLogString())
225   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdRail::EmptyId(), OnlineError.GetErrorCode())
```

<a id="sym-557486"></a>

## FOnlineIdentityTencent::Logout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 229 · function

```
bool FOnlineIdentityTencent::Logout(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 229–256

```
231 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Logout user %d"), LocalUserNum)
233 Объявляет — const ELoginStatus::Type LastLoginStatus = GetLoginStatus(LocalUserNum);
234 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
236 Если (UserAccount.IsValid())
238   Вызывает UserAccount.Reset()
239   Вызывает UserIds.Remove(LocalUserNum)
240   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
242 Иначе
244   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
245   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
249 Если (LastLoginStatus != ELoginStatus::NotLoggedIn && UserId.IsValid())
251   Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, LastLoginStatus, ELoginStatus::NotLoggedIn, *UserId)
252   Вызывает TriggerOnLoginChangedDelegates(LocalUserNum)
255 Возвращает true
```

<a id="sym-557487"></a>

## FOnlineIdentityTencent::AutoLogin

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 258 · function

```
bool FOnlineIdentityTencent::AutoLogin(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 258–261

```
260 Возвращает Login(LocalUserNum, FOnlineAccountCredentials())
```

<a id="sym-557488"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 263 · function

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 263–271

```
265 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
266 Если (UserId.IsValid())
268   Возвращает GetLoginStatus(*UserId)
270 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-557489"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 273 · function

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 273–284

```
277 Если (UserAccount.IsValid() && *UserAccount->GetUserId() == UserId && !UserAccount->GetAccessToken().IsEmpty())
281   Возвращает ELoginStatus::LoggedIn
283 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-557490"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 286 · function

```
FString FOnlineIdentityTencent::GetPlayerNickname(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 286–294

```
288 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
289 Если (UserId.IsValid())
291   Возвращает GetPlayerNickname(*UserId)
293 Возвращает InvalidWeGameDisplayName
```

<a id="sym-557491"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 296 · function

```
FString FOnlineIdentityTencent::GetPlayerNickname(const FUniqueNetId & UserId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 296–309

```
299 Объявляет — TSharedPtr<FUserOnlineAccountTencent> FoundUserAccount = GetUserAccountTencent(UserId);
300 Если (FoundUserAccount.IsValid())
302   Объявляет — FString DisplayName = FoundUserAccount->GetDisplayName();
303   Если (!DisplayName.IsEmpty())
305     Возвращает DisplayName
308 Возвращает InvalidWeGameDisplayName
```

<a id="sym-557492"></a>

## FOnlineIdentityTencent::GetAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 311 · function

```
FString FOnlineIdentityTencent::GetAuthToken(int32 LocalUserNum) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 311–326

```
313 Объявляет — FString AuthToken;
315 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
316 Если (UserId.IsValid())
318   Объявляет — TSharedPtr<FUserOnlineAccountTencent> FoundUserAccount = GetUserAccountTencent(*UserId);
319   Если (FoundUserAccount.IsValid())
321     Записывает в AuthToken значение FoundUserAccount->GetAccessToken()
325 Возвращает AuthToken
```

<a id="sym-557493"></a>

## FOnlineIdentityTencent::FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 328 · function

```
FOnlineIdentityTencent::FOnlineIdentityTencent(class FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 328–331

```
329 Инициализирует — : Subsystem(InSubsystem)
330 Пустое тело функции.
```

<a id="sym-557494"></a>

## FOnlineIdentityTencent::~FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 333 · function

```
FOnlineIdentityTencent::~FOnlineIdentityTencent()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-557495"></a>

## FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 337 · function

```
FPlatformUserId FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 337–349

```
339 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
341   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
342   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == UniqueNetId))
344     Возвращает GetPlatformUserIdFromLocalUserNum(i)
348 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-557496"></a>

## FOnlineIdentityTencent::GetUserPrivilege

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 351 · function

```
void FOnlineIdentityTencent::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 351–354

```
353 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-557497"></a>

## FOnlineIdentityTencent::GetAuthType

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 356 · function

```
FString FOnlineIdentityTencent::GetAuthType() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

Возвращает результат TEXT с аргументами "wegame". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает TEXT("wegame")
```

<a id="sym-557498"></a>

## FOnlineIdentityTencent::RevokeAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 361 · function

```
void FOnlineIdentityTencent::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TENCENTSDK
#if WITH_TENCENT_RAIL_SDK
```

AST · строки 361–369

```
363 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityTencent::RevokeAuthToken not implemented"))
364 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
365 Вызывает Subsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-557499"></a>

## FOnlineIdentityTencent::RevokeAuthToken::__anon8f6115810102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineIdentityTencentRail.cpp, строка 366 · function

```
FOnlineIdentityTencent::RevokeAuthToken::__anon8f6115810102()
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [UserIdRef, Delegate]
367 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-557500"></a>

## FilterProfanity

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 12 · function

```
bool FilterProfanity(FString & InOutString)
```

AST · строки 12–33

```
14 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
16   Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
17   Если (rail::IRailUtils* RailUtils = RailSdkWrapper::Get().RailUtils())
21     Объявляет — rail::RailDirtyWordsCheckResult DirtyWordResult;
22     Объявляет — rail::RailString InRailString;
23     Вызывает ToRailString(InOutString, InRailString)
24     Объявляет — rail::RailResult Result = RailUtils->DirtyWordsFilter(InRailString, true, &DirtyWordResult);
25     Если (Result == rail::RailResult::kSuccess && DirtyWordResult.dirty_type != rail::kRailDirtyWordsTypeNormalAllowWords)
27       Записывает в InOutString значение LexToString(DirtyWordResult.replace_string)
28       Возвращает true
32 Возвращает false
```

<a id="sym-557501"></a>

## FSanitizeMessage::Filter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 35 · function

```
void FSanitizeMessage::Filter()
```

Передаёт управление FilterProfanity с аргументами RawMessage. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FilterProfanity(RawMessage)
```

<a id="sym-557502"></a>

## FSanitizeMessage::TriggerDelegate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 40 · function

```
void FSanitizeMessage::TriggerDelegate(bool bSuccess)
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами bSuccess, RawMessage. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает CompletionDelegate.ExecuteIfBound(bSuccess, RawMessage)
```

<a id="sym-557503"></a>

## FSanitizeMessageArray::Filter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 45 · function

```
void FSanitizeMessageArray::Filter()
```

AST · строки 45–51

```
47 Перебор — for (FString& RawMessage : RawMessageArray)
49   Вызывает FilterProfanity(RawMessage)
```

<a id="sym-557504"></a>

## FSanitizeMessageArray::TriggerDelegate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 53 · function

```
void FSanitizeMessageArray::TriggerDelegate(bool bSuccess)
```

Передаёт управление CompletionDelegate.ExecuteIfBound с аргументами bSuccess, RawMessageArray. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает CompletionDelegate.ExecuteIfBound(bSuccess, RawMessageArray)
```

<a id="sym-557505"></a>

## FMessageSanitizerTask::DoWork

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 58 · function

```
void FMessageSanitizerTask::DoWork()
```

AST · строки 58–71

```
61 Вызывает Data.Message->Filter()
62 Записывает в Data.bSuccess значение true
65 Объявляет — FOnlineAsyncTaskManagerTencent* TaskManager = TencentSubsystem->GetAsyncTaskManager();
66 Если (TaskManager)
68   Объявляет — FAsyncEventSanitizerTaskCompleted* NewEvent = new FAsyncEventSanitizerTaskCompleted(TencentSubsystem, Data);
69   Вызывает TaskManager->AddToOutQueue(NewEvent)
```

<a id="sym-557506"></a>

## FAsyncEventSanitizerTaskCompleted::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 73 · function

```
void FAsyncEventSanitizerTaskCompleted::TriggerDelegates()
```

AST · строки 73–80

```
76 Вызывает check(IsInGameThread())
78 Вызывает FOnlineAsyncEvent::TriggerDelegates()
79 Вызывает Data.Message->TriggerDelegate(Data.bSuccess)
```

<a id="sym-557507"></a>

## FMessageSanitizerTencent::SanitizeDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 82 · function

```
void FMessageSanitizerTencent::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

AST · строки 82–95

```
84 Объявляет — const FString* FoundString = WordMap.Find(DisplayName);
85 Если (FoundString)
87   Вызывает CompletionDelegate.ExecuteIfBound(true, *FoundString)
89 Иначе
91   Объявляет — FOnMessageProcessed MessageSanitizerCallback = FOnMessageProcessed::CreateThreadSafeSP(this, &FMessageSanitizerTencent::HandleMessageSanitized, CompletionDelegate, DisplayName);
92   Объявляет — TSharedRef<FSanitizeMessage, ESPMode::ThreadSafe> SanitizeMessage = MakeShared<FSanitizeMessage, ESPMode::ThreadSafe>(DisplayName, MessageSanitizerCallback);
93   Вызывает ProcessList.Add(SanitizeMessage)
```

<a id="sym-557508"></a>

## FMessageSanitizerTencent::SanitizeDisplayNames

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 97 · function

```
void FMessageSanitizerTencent::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

AST · строки 97–135

```
99 Объявляет — TArray<FString> AlreadyProcessedMessages;
100 Объявляет — TArray<int32> AlreadyProcessedIndex;
102 Объявляет — TArray<FString> MessagesToProcess;
104 Цикл — for (int32 iMessageIndex = 0; iMessageIndex < DisplayNames.Num(); iMessageIndex++)
106   Объявляет — const FString& DisplayName = DisplayNames[iMessageIndex];
107   Объявляет — const FString* FoundString = WordMap.Find(DisplayName);
108   Если (!FoundString)
110     Вызывает MessagesToProcess.Add(*DisplayName)
112   Иначе
114     Вызывает AlreadyProcessedMessages.Add(*FoundString)
115     Вызывает AlreadyProcessedIndex.Add(iMessageIndex)
120 Если (MessagesToProcess.Num() != 0)
122   Объявляет — TSharedRef<FMultiPartMessage> MultiPartMessage = MakeShared<FMultiPartMessage>();
123   Записывает в MultiPartMessage->MessagesToSanitize значение MessagesToProcess
124   Записывает в MultiPartMessage->AlreadyProcessedMessages значение MoveTemp(AlreadyProcessedMessages)
125   Записывает в MultiPartMessage->AlreadyProcessedIndex значение AlreadyProcessedIndex
126   Объявляет — FOnMessageArrayProcessed MessageSanitizerCallback = FOnMessageArrayProcessed::CreateRaw(this, &FMessageSanitizerTencent::HandleMessageArraySanitized, CompletionDelegate, MultiPartMessage);
127   Объявляет — TSharedRef<FSanitizeMessageArray, ESPMode::ThreadSafe> SanitizeMessageArray = MakeShared<FSanitizeMessageArray, ESPMode::ThreadSafe>(MoveTemp(MessagesToProcess), MessageSanitizerCallback);
128   Вызывает ProcessList.Add(SanitizeMessageArray)
131 Иначе
133   Вызывает CompletionDelegate.ExecuteIfBound(true, MoveTemp(AlreadyProcessedMessages))
```

<a id="sym-557509"></a>

## FMessageSanitizerTencent::QueryBlockedUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 137 · function

```
void FMessageSanitizerTencent::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserId,const FString & FromPlatform,const FOnQueryUserBlockedResponse & CompletionDelegate)
```

AST · строки 137–144

```
140 Объявляет — FBlockedQueryResult Result;
141 Записывает в Result.UserId значение FromUserId
142 Записывает в Result.bIsBlocked значение false
143 Вызывает CompletionDelegate.ExecuteIfBound(Result)
```

<a id="sym-557510"></a>

## FMessageSanitizerTencent::HandleTicker

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 146 · function

```
bool FMessageSanitizerTencent::HandleTicker(float DeltaTime)
```

AST · строки 146–160

```
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerTencent_HandleTicker)
149 Если (ProcessList.Num())
151   Объявляет — FSanitizerTaskData Data(ProcessList[0]);
152   Объявляет — TSharedRef<MessageSanitizerTask> SanitizerTask = MakeShared<MessageSanitizerTask>(TencentSubsystem, Data);
153   Вызывает SanitizerTask->StartBackgroundTask()
154   Вызывает CurrentTasks.Add(SanitizerTask)
155   Вызывает ProcessList.RemoveAt(0)
158 Вызывает CleanTaskList()
159 Возвращает true
```

<a id="sym-557511"></a>

## FMessageSanitizerTencent::CleanTaskList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 162 · function

```
void FMessageSanitizerTencent::CleanTaskList()
```

AST · строки 162–171

```
164 Цикл — for (int i = CurrentTasks.Num() - 1; i >= 0; --i)
166   Если (CurrentTasks[i]->IsDone())
168     Вызывает CurrentTasks.RemoveAt(i)
```

<a id="sym-557512"></a>

## FMessageSanitizerTencent::HandleMessageSanitized

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 173 · function

```
void FMessageSanitizerTencent::HandleMessageSanitized(bool bSuccess,const FString & SanitizedMessage,FOnMessageProcessed CompletionDelegate,FString UnsanitizedMessage)
```

AST · строки 173–181

```
176 Если (!WordMap.Find(UnsanitizedMessage))
178   Вызывает WordMap.Add(UnsanitizedMessage, SanitizedMessage)
180 Вызывает CompletionDelegate.ExecuteIfBound(bSuccess, SanitizedMessage)
```

<a id="sym-557513"></a>

## FMessageSanitizerTencent::HandleMessageArraySanitized

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 183 · function

```
void FMessageSanitizerTencent::HandleMessageArraySanitized(bool bSuccess,const TArray<FString> & SanitizedMessages,FOnMessageArrayProcessed CompletionDelegate,TSharedRef<FMultiPartMessage> MultiPartMessage)
```

AST с фрагментами · строки 183–217

```
189 Объявляет — TArray<FString> SanitizedStrings;
190 Если (bSuccess == false)
192   Вызывает CompletionDelegate.ExecuteIfBound(false, SanitizedStrings)
194 Иначе
196   Записывает в SanitizedStrings значение SanitizedMessages
198   Объявляет — TArray<FString>& UnsanitizedStrings = MultiPartMessage->MessagesToSanitize;
200   Вызывает check(SanitizedStrings.Num() == UnsanitizedStrings.Num())
202   Цикл — for (int32 iMessageIndex = 0; iMessageIndex < UnsanitizedStrings.Num(); iMessageIndex++)
204     Если (!WordMap.Find(UnsanitizedStrings[iMessageIndex]))
206       Вызывает WordMap.Add(UnsanitizedStrings[iMessageIndex], SanitizedStrings[iMessageIndex])
210   Цикл — for (int32 MessageIndex = 0; MessageIndex < MultiPartMessage->AlreadyProcessedMessages.Num(); MessageIndex++)
212     Вызывает SanitizedStrings.Insert(MultiPartMessage->AlreadyProcessedMessages[MessageIndex], MultiPartMessage->AlreadyProcessedIndex[MessageIndex])
215   Вызывает CompletionDelegate.ExecuteIfBound(true, SanitizedStrings)
```

<a id="sym-557514"></a>

## FMessageSanitizerTencent::~FMessageSanitizerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.cpp, строка 219 · function

```
FMessageSanitizerTencent::~FMessageSanitizerTencent()
```

AST · строки 219–223

```
221 Вызывает ProcessList.Empty()
222 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
```

<a id="sym-557515"></a>

## ISanitizeMessage::~ISanitizeMessage

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 15 · function

```
ISanitizeMessage::~ISanitizeMessage()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-557516"></a>

## ISanitizeMessage::Filter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 17 · prototype

```
void ISanitizeMessage::Filter()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-557517"></a>

## ISanitizeMessage::TriggerDelegate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 18 · prototype

```
void ISanitizeMessage::TriggerDelegate(bool bSuccess)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-557518"></a>

## FSanitizeMessage::FSanitizeMessage

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 24 · function

```
FSanitizeMessage::FSanitizeMessage(const FString & InRawMessage,FOnMessageProcessed InProcessCompleteDelegate)
```

AST · строки 24–28

```
25 Инициализирует — : CompletionDelegate(InProcessCompleteDelegate) , RawMessage(InRawMessage)
27 Пустое тело функции.
```

<a id="sym-557519"></a>

## FSanitizeMessage::~FSanitizeMessage

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 30 · function

```
FSanitizeMessage::~FSanitizeMessage()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-557520"></a>

## FSanitizeMessage::Filter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 32 · prototype

```
void FSanitizeMessage::Filter()
```

[Разбор связанной реализации](symbols-0558.md#sym-557501)

<a id="sym-557521"></a>

## FSanitizeMessage::TriggerDelegate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 33 · prototype

```
void FSanitizeMessage::TriggerDelegate(bool bSuccess)
```

[Разбор связанной реализации](symbols-0558.md#sym-557502)

<a id="sym-557522"></a>

## FSanitizeMessageArray::FSanitizeMessageArray

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 42 · function

```
FSanitizeMessageArray::FSanitizeMessageArray(TArray<FString> && InRawMessageArray,FOnMessageArrayProcessed InProcessCompleteDelegate)
```

AST · строки 42–46

```
43 Инициализирует — : CompletionDelegate(InProcessCompleteDelegate) , RawMessageArray(InRawMessageArray)
45 Пустое тело функции.
```

<a id="sym-557523"></a>

## FSanitizeMessageArray::~FSanitizeMessageArray

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 48 · function

```
FSanitizeMessageArray::~FSanitizeMessageArray()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-557524"></a>

## FSanitizeMessageArray::Filter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 50 · prototype

```
void FSanitizeMessageArray::Filter()
```

[Разбор связанной реализации](symbols-0558.md#sym-557503)

<a id="sym-557525"></a>

## FSanitizeMessageArray::TriggerDelegate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 51 · prototype

```
void FSanitizeMessageArray::TriggerDelegate(bool bSuccess)
```

[Разбор связанной реализации](symbols-0558.md#sym-557504)

<a id="sym-557526"></a>

## FSanitizerTaskData::FSanitizerTaskData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 67 · function

```
FSanitizerTaskData::FSanitizerTaskData(TSharedRef<ISanitizeMessage,ESPMode::ThreadSafe> InMessage)
```

AST · строки 67–70

```
68 Инициализирует — : Message(InMessage) , bSuccess(false)
70 Пустое тело функции.
```

<a id="sym-557527"></a>

## FMessageSanitizerTask::FMessageSanitizerTask

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 82 · function

```
FMessageSanitizerTask::FMessageSanitizerTask(FOnlineSubsystemTencent * InTencentSubsystem,const FSanitizerTaskData & InData)
```

AST · строки 82–85

```
83 Инициализирует — : TencentSubsystem(InTencentSubsystem), Data(InData)
84 Пустое тело функции.
```

<a id="sym-557528"></a>

## FMessageSanitizerTask::DoWork

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 88 · prototype

```
void FMessageSanitizerTask::DoWork()
```

[Разбор связанной реализации](symbols-0558.md#sym-557505)

Комментарий исходника

```
Performs work on thread
```

<a id="sym-557529"></a>

## FMessageSanitizerTask::GetStatId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 91 · function

```
TStatId FMessageSanitizerTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMessageSanitizerTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMessageSanitizerTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-557530"></a>

## FAsyncEventSanitizerTaskCompleted::FAsyncEventSanitizerTaskCompleted

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 115 · function

```
FAsyncEventSanitizerTaskCompleted::FAsyncEventSanitizerTaskCompleted(FOnlineSubsystemTencent * InTencentSubsystem,const FSanitizerTaskData & InData)
```

AST · строки 115–119

```
115 Инициализирует — : FOnlineAsyncEvent(InTencentSubsystem), Data(InData)
118 Пустое тело функции.
```

<a id="sym-557531"></a>

## FAsyncEventSanitizerTaskCompleted::ToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 121 · function

```
FString FAsyncEventSanitizerTaskCompleted::ToString() const
```

Возвращает результат TEXT с аргументами "Sanitize string complete". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает TEXT("Sanitize string complete")
```

<a id="sym-557532"></a>

## FAsyncEventSanitizerTaskCompleted::TriggerDelegates

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 126 · prototype

```
void FAsyncEventSanitizerTaskCompleted::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0558.md#sym-557506)

<a id="sym-557533"></a>

## FMessageSanitizerTencent::SanitizeDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 140 · prototype

```
void FMessageSanitizerTencent::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557507)

Комментарий исходника

```
IMessageSanitizer
```

<a id="sym-557534"></a>

## FMessageSanitizerTencent::SanitizeDisplayNames

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 141 · prototype

```
void FMessageSanitizerTencent::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557508)

<a id="sym-557535"></a>

## FMessageSanitizerTencent::QueryBlockedUser

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 142 · prototype

```
void FMessageSanitizerTencent::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserId,const FString & FromPlatform,const FOnQueryUserBlockedResponse & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557509)

<a id="sym-557536"></a>

## FMessageSanitizerTencent::ResetBlockedUserCache

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 143 · function

```
void FMessageSanitizerTencent::ResetBlockedUserCache()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-557537"></a>

## FMessageSanitizerTencent::FMessageSanitizerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 146 · function

```
FMessageSanitizerTencent::FMessageSanitizerTencent(FOnlineSubsystemTencent * InTencentSubsystem)
```

AST · строки 146–152

```
146 Инициализирует — : TencentSubsystem(InTencentSubsystem)
149 Вызывает check(TencentSubsystem)
150 Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FMessageSanitizerTencent::HandleTicker);
151 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, 1.0f)
```

<a id="sym-557538"></a>

## FMessageSanitizerTencent::~FMessageSanitizerTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 154 · prototype

```
FMessageSanitizerTencent::~FMessageSanitizerTencent()
```

[Разбор связанной реализации](symbols-0558.md#sym-557514)

<a id="sym-557539"></a>

## FMessageSanitizerTencent::HandleTicker

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 157 · prototype

```
bool FMessageSanitizerTencent::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0558.md#sym-557510)

<a id="sym-557540"></a>

## FMessageSanitizerTencent::CleanTaskList

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 158 · prototype

```
void FMessageSanitizerTencent::CleanTaskList()
```

[Разбор связанной реализации](symbols-0558.md#sym-557511)

<a id="sym-557541"></a>

## FMessageSanitizerTencent::HandleMessageSanitized

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 159 · prototype

```
void FMessageSanitizerTencent::HandleMessageSanitized(bool bSuccess,const FString & SanitizedMessage,FOnMessageProcessed CompletionDelegate,FString UnsanitizedMessage)
```

[Разбор связанной реализации](symbols-0558.md#sym-557512)

<a id="sym-557542"></a>

## FMessageSanitizerTencent::HandleMessageArraySanitized

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineMessageSanitizerTencent.h, строка 160 · prototype

```
void FMessageSanitizerTencent::HandleMessageArraySanitized(bool bSuccess,const TArray<FString> & SanitizedMessages,FOnMessageArrayProcessed CompletionDelegate,TSharedRef<FMultiPartMessage> MultiPartMessage)
```

[Разбор связанной реализации](symbols-0558.md#sym-557513)

<a id="sym-557543"></a>

## FOnlinePlayTimeLimitUserTencentRail::~FOnlinePlayTimeLimitUserTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 10 · function

```
FOnlinePlayTimeLimitUserTencentRail::~FOnlinePlayTimeLimitUserTencentRail()
```

AST · строки 10–20

```
12 Если (IOnlineSubsystem::IsLoaded())
14   Объявляет — FOnlineSubsystemTencent* OSS = StaticCast<FOnlineSubsystemTencent*>(IOnlineSubsystem::Get(TENCENT_SUBSYSTEM));
15   Если (OSS)
17     Вызывает OSS->ClearOnAASDialogDelegate_Handle(AASDelegateHandle)
```

<a id="sym-557544"></a>

## FOnlinePlayTimeLimitUserTencentRail::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 22 · function

```
void FOnlinePlayTimeLimitUserTencentRail::Init()
```

AST · строки 22–32

```
24 Вызывает FPlayTimeLimitUser::Init()
26 Объявляет — FOnlineSubsystemTencent* OSS = StaticCast<FOnlineSubsystemTencent*>(IOnlineSubsystem::Get(TENCENT_SUBSYSTEM));
27 Если (OSS)
29   Объявляет — const FOnAASDialogDelegate& AASDelegate = FOnAASDialogDelegate::CreateThreadSafeSP(this, &FOnlinePlayTimeLimitUserTencentRail::HandleAASDialog);
30   Записывает в AASDelegateHandle значение OSS->AddOnAASDialogDelegate_Handle(AASDelegate)
```

<a id="sym-557545"></a>

## FOnlinePlayTimeLimitUserTencentRail::HasTimeLimit

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 34 · function

```
bool FOnlinePlayTimeLimitUserTencentRail::HasTimeLimit() const
```

AST · строки 34–47

```
36 Объявляет — bool bHasTimeLimit = false;
37 Объявляет — rail::IRailPlayer* const RailPlayer = RailSdkWrapper::Get().RailPlayer();
38 Если (RailPlayer)
40   Записывает в bHasTimeLimit значение RailPlayer->IsGameRevenueLimited()
42 Иначе
44   Вызывает UE_LOG_ONLINE(Warning, TEXT("HasTimeLimit: Missing RailPlayer"))
46 Возвращает bHasTimeLimit
```

<a id="sym-557546"></a>

## FOnlinePlayTimeLimitUserTencentRail::GetPlayTimeMinutes

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 49 · function

```
int32 FOnlinePlayTimeLimitUserTencentRail::GetPlayTimeMinutes() const
```

AST · строки 49–88

```
51 Объявляет — int32 PlayTimeMinutes = 0;
53 Если (HasTimeLimit())
55   Объявляет — rail::IRailPlayer* const RailPlayer = RailSdkWrapper::Get().RailPlayer();
56   Вызывает check(RailPlayer)
59   Объявляет — float RewardRate = RailPlayer->GetRateOfGameRevenue();
60   Если (FMath::IsNearlyEqual(RewardRate, 1.0f, KINDA_SMALL_NUMBER))
63     Записывает в PlayTimeMinutes значение 0
65   Иначе
65     Если (FMath::IsNearlyEqual(RewardRate, 0.5f, KINDA_SMALL_NUMBER))
68       Записывает в PlayTimeMinutes значение 60 * 3
70     Иначе
70       Если (FMath::IsNearlyZero(RewardRate, KINDA_SMALL_NUMBER))
73         Записывает в PlayTimeMinutes значение 60 * 5
75       Иначе
77         Объявляет — static bool bWarned = false;
78         Если (!bWarned)
80           Вызывает UE_LOG_ONLINE(Warning, TEXT("GetPlayTimeMinutes: Received RewardRate=%0.4f, unexpected"), RewardRate)
81           Записывает в bWarned значение true
84         Записывает в PlayTimeMinutes значение 60 * 5
87 Возвращает PlayTimeMinutes
```

<a id="sym-557547"></a>

## FOnlinePlayTimeLimitUserTencentRail::GetRewardRate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 90 · function

```
float FOnlinePlayTimeLimitUserTencentRail::GetRewardRate() const
```

AST · строки 90–101

```
92 Объявляет — float RewardRate = 1.0f;
93 Если (HasTimeLimit())
95   Объявляет — rail::IRailPlayer* const RailPlayer = RailSdkWrapper::Get().RailPlayer();
96   Вызывает check(RailPlayer)
98   Записывает в RewardRate значение RailPlayer->GetRateOfGameRevenue()
100 Возвращает RewardRate
```

<a id="sym-557548"></a>

## FOnlinePlayTimeLimitUserTencentRail::HandleAASDialog

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.cpp, строка 103 · function

```
void FOnlinePlayTimeLimitUserTencentRail::HandleAASDialog(const FString & DialogTitle,const FString & DialogText,const FString & ButtonText)
```

AST · строки 103–114

```
109 Объявляет — double Now = FPlatformTime::Seconds();
110 Записывает в OverrideDialogTitle значение DialogTitle
111 Записывает в OverrideDialogText значение DialogText
112 Записывает в OverrideButtonText значение ButtonText
113 Записывает в NextNotificationTime значение Now
```

<a id="sym-557549"></a>

## FOnlinePlayTimeLimitUserTencentRail::FOnlinePlayTimeLimitUserTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 17 · function

```
FOnlinePlayTimeLimitUserTencentRail::FOnlinePlayTimeLimitUserTencentRail(const FUniqueNetIdRef & InUserId)
```

AST · строки 17–19

```
18 Инициализирует — : FPlayTimeLimitUser(InUserId)
19 Пустое тело функции.
```

<a id="sym-557550"></a>

## FOnlinePlayTimeLimitUserTencentRail::~FOnlinePlayTimeLimitUserTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 20 · prototype

```
FOnlinePlayTimeLimitUserTencentRail::~FOnlinePlayTimeLimitUserTencentRail()
```

[Разбор связанной реализации](symbols-0558.md#sym-557543)

<a id="sym-557551"></a>

## FOnlinePlayTimeLimitUserTencentRail::HasTimeLimit

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 23 · prototype

```
bool FOnlinePlayTimeLimitUserTencentRail::HasTimeLimit() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557545)

Комментарий исходника

```
~ Begin FPlayTimeLimitUser Interface
```

<a id="sym-557552"></a>

## FOnlinePlayTimeLimitUserTencentRail::GetPlayTimeMinutes

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 24 · prototype

```
int32 FOnlinePlayTimeLimitUserTencentRail::GetPlayTimeMinutes() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557546)

<a id="sym-557553"></a>

## FOnlinePlayTimeLimitUserTencentRail::GetRewardRate

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 25 · prototype

```
float FOnlinePlayTimeLimitUserTencentRail::GetRewardRate() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557547)

<a id="sym-557554"></a>

## FOnlinePlayTimeLimitUserTencentRail::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 26 · prototype

```
void FOnlinePlayTimeLimitUserTencentRail::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557544)

<a id="sym-557555"></a>

## FOnlinePlayTimeLimitUserTencentRail::SetNextNotificationTime

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 30 · function

```
void FOnlinePlayTimeLimitUserTencentRail::SetNextNotificationTime(const TOptional<double> & InNextNotificationTime)
```

AST · строки 30–30

```
30 Записывает в NextNotificationTime значение TOptional<double>()
```

<a id="sym-557556"></a>

## FOnlinePlayTimeLimitUserTencentRail::HandleAASDialog

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePlayTimeLimitTencent.h, строка 33 · prototype

```
void FOnlinePlayTimeLimitUserTencentRail::HandleAASDialog(const FString & DialogTitle,const FString & DialogText,const FString & ButtonText)
```

[Разбор связанной реализации](symbols-0558.md#sym-557548)

<a id="sym-557557"></a>

## FOnlinePresenceTencent::FOnlinePresenceTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 13 · function

```
FOnlinePresenceTencent::FOnlinePresenceTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 13–16

```
14 Инициализирует — : TencentSubsystem(InSubsystem)
15 Пустое тело функции.
```

<a id="sym-557558"></a>

## FOnlinePresenceTencent::~FOnlinePresenceTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 18 · function

```
FOnlinePresenceTencent::~FOnlinePresenceTencent()
```

AST · строки 18–25

```
20 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
21 Если (IdentityInt.IsValid())
23   Вызывает IdentityInt->ClearOnLoginChangedDelegate_Handle(OnLoginChangedHandle)
```

<a id="sym-557559"></a>

## FOnlinePresenceTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 27 · function

```
bool FOnlinePresenceTencent::Init()
```

AST · строки 27–75

```
29 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
30 Если (IdentityInt.IsValid())
32   Записывает в OnLoginChangedHandle значение IdentityInt->AddOnLoginChangedDelegate_Handle(FOnLoginChangedDelegate::CreateThreadSafeSP(this, &FOnlinePresenceTencent::OnLoginChanged))
34   Объявляет — FOnFriendMetadataChangedDelegate Delegate = FOnFriendMetadataChangedDelegate::CreateThreadSafeSP(this, &FOnlinePresenceTencent::OnFriendMetadataChangedEvent);
35   Записывает в OnFriendMetadataChangedDelegateHandle значение TencentSubsystem->AddOnFriendMetadataChangedDelegate_Handle(Delegate)
37   Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
40     Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
41     Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
42     Если (Result == rail::kSuccess)
44       Объявляет — TArray<FUniqueNetIdRef> FriendIds;
45       Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
47         Объявляет — const rail::RailFriendInfo& RailFriendInfo(Friends[RailIdx]);
48         Если (RailFriendInfo.friend_rail_id != rail::kInvalidRailId)
50           Объявляет — FUniqueNetIdRef FriendId(FUniqueNetIdRail::Create(RailFriendInfo.friend_rail_id));
51           Вызывает UE_LOG_ONLINE_PRESENCE(VeryVerbose, TEXT("Friend Id: %s State: %s"), *FriendId->ToDebugString(), *LexToString(RailFriendInfo.online_state.friend_online_state))
53           Вызывает SetUserOnlineState(*FriendId, RailOnlineStateToOnlinePresence(RailFriendInfo.online_state.friend_online_state))
55         Иначе
57           Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Invalid friend in friends list"))
61     Иначе
63       Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Unable to read friends friends list"))
66   Иначе
68     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Rail friends interface is null"))
71   Возвращает true
74 Возвращает false
```

<a id="sym-557560"></a>

## FOnlinePresenceTencent::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 77 · function

```
void FOnlinePresenceTencent::Shutdown()
```

Передаёт управление TencentSubsystem->ClearOnFriendMetadataChangedDelegate_Handle с аргументами OnFriendMetadataChangedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает TencentSubsystem->ClearOnFriendMetadataChangedDelegate_Handle(OnFriendMetadataChangedDelegateHandle)
```

<a id="sym-557561"></a>

## FOnlinePresenceTencent::SetUserOnlineState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 82 · function

```
void FOnlinePresenceTencent::SetUserOnlineState(const FUniqueNetId & UserId,EOnlinePresenceState::Type NewState)
```

AST · строки 82–93

```
84 Объявляет — const TSharedRef<FOnlineUserPresenceTencent>* Found = CachedPresence.Find(UserId.AsShared());
85 Если (Found != nullptr)
87   Записывает в (*Found)->bIsOnline значение (NewState != EOnlinePresenceState::Type::Offline)
88   Записывает в (*Found)->Status.State значение NewState
91 Объявляет — EOnlinePresenceState::Type& OnlineState = UserOnlineStatus.FindOrAdd(UserId.AsShared());
92 Записывает в OnlineState значение NewState
```

<a id="sym-557562"></a>

## FOnlinePresenceTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 95 · function

```
void FOnlinePresenceTencent::OnLoginChanged(int32 LocalUserNum)
```

AST · строки 95–112

```
97 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
98 Если (IdentityInt.IsValid())
100   Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(IdentityInt->GetUniquePlayerId(LocalUserNum));
101   Если (UserId.IsValid())
103     Объявляет — ELoginStatus::Type LoginStatus = IdentityInt->GetLoginStatus(LocalUserNum);
104     Если (LoginStatus == ELoginStatus::NotLoggedIn)
106       Объявляет — FOnlineAsyncTaskRailClearAllMetadata* NewTask = new FOnlineAsyncTaskRailClearAllMetadata(TencentSubsystem, *UserId);
107       Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
108       Объявляет — int32 NumRemoved = CachedPresence.Remove(UserId.ToSharedRef());
```

<a id="sym-557563"></a>

## FOnlinePresenceTencent::OnFriendMetadataChangedEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 114 · function

```
void FOnlinePresenceTencent::OnFriendMetadataChangedEvent(const FUniqueNetId & UserId,const FMetadataPropertiesRail & Metadata)
```

AST · строки 114–117

```
116 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("FOnlinePresenceTencent::OnFriendMetadataChangedEvent"))
```

<a id="sym-557564"></a>

## IsPresenceEqual

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 119 · function

```
bool IsPresenceEqual(const FOnlineUserPresenceStatus & A,const FOnlineUserPresenceStatus & B)
```

AST · строки 119–126

```
122 Объявляет — const bool bEqual = (A.StatusStr == B.StatusStr) && (A.State == B.State) && (A.Properties.OrderIndependentCompareEqual(B.Properties));
125 Возвращает bEqual
```

<a id="sym-557565"></a>

## FOnlinePresenceTencent::SetPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 128 · function

```
void FOnlinePresenceTencent::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 128–168

```
130 Объявляет — bool bNeedsUpdate = true;
131 Объявляет — FUniqueNetIdRef UserPtr = User.AsShared();
132 Объявляет — TSharedRef<FOnlineUserPresenceTencent>* Cached = CachedPresence.Find(User.AsShared());
133 Если (Cached != nullptr)
135   Записывает в bNeedsUpdate значение !IsPresenceEqual((*Cached)->Status, Status)
137 Иначе
139   Записывает в Cached значение &CachedPresence.Add(User.AsShared(), MakeShared<FOnlineUserPresenceTencent>())
141 Записывает в (*Cached)->Status значение Status
143 Если (bNeedsUpdate)
145   Объявляет — FMetadataPropertiesRail Metadata;
147   Вызывает Metadata.Add(RAIL_PRESENCE_STATUS_KEY, Status.StatusStr)
148   Вызывает Metadata.Add(RAIL_PRESENCE_APPID_KEY, TencentSubsystem->GetAppId())
149   Вызывает Metadata.Append(Status.Properties)
151   Вызывает GetGameSessionPresenceData(Metadata)
153   Объявляет — FOnlineAsyncTaskRailSetUserMetadata* NewTask = new FOnlineAsyncTaskRailSetUserPresence(TencentSubsystem, Metadata, FOnOnlineAsyncTaskRailSetUserMetadataComplete::CreateLambda([Delegate, UserPtr](const FSetUserMetadataTaskResult& Result) { Delegate.ExecuteIfBound(*UserPtr, Result.Error.WasSuccessful()); }));
158   Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
160 Иначе
162   Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("SetPresence data already set."))
163   Вызывает TencentSubsystem->ExecuteNextTick([UserPtr, Delegate]() { Delegate.ExecuteIfBound(*UserPtr, true); })
```

<a id="sym-557566"></a>

## FOnlinePresenceTencent::SetPresence::__anon8bb817840102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 154 · function

```
FOnlinePresenceTencent::SetPresence::__anon8bb817840102(const FSetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [Delegate, UserPtr]
155 Вызывает Delegate.ExecuteIfBound(*UserPtr, Result.Error.WasSuccessful())
```

<a id="sym-557567"></a>

## FOnlinePresenceTencent::SetPresence::__anon8bb817840202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 164 · function

```
FOnlinePresenceTencent::SetPresence::__anon8bb817840202()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [UserPtr, Delegate]
165 Вызывает Delegate.ExecuteIfBound(*UserPtr, true)
```

<a id="sym-557568"></a>

## FOnlinePresenceTencent::GetGameSessionPresenceData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 170 · function

```
void FOnlinePresenceTencent::GetGameSessionPresenceData(FMetadataPropertiesRail & InMetadata)
```

AST · строки 170–210

```
173 Объявляет — FString UserSessionId;
175 Объявляет — bool bIsOnline = true;
176 Объявляет — bool bIsPlaying = false;
177 Объявляет — bool bIsJoinable = false;
178 Объявляет — bool bHasVoiceSupport = false;
180 Объявляет — FOnlineSessionTencentPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencent>(TencentSubsystem->GetSessionInterface());
181 Если (SessionInt.IsValid())
183   Объявляет — bool bPublicJoinable = false;
184   Объявляет — bool bFriendJoinable = false;
185   Объявляет — bool bInviteOnly = false;
186   Объявляет — bool bAllowInvites = false;
187   Объявляет — FNamedOnlineSession* PresenceSession = SessionInt->GetPresenceSession();
188   Если (PresenceSession != nullptr && PresenceSession->GetJoinability(bPublicJoinable, bFriendJoinable, bInviteOnly, bAllowInvites))
191     Объявляет — TSharedPtr<FOnlineSessionInfo> UserSessionInfo = PresenceSession->SessionInfo;
192     Если (UserSessionInfo.IsValid())
194       Записывает в bIsPlaying значение true
195       Записывает в UserSessionId значение UserSessionInfo->GetSessionId().ToString()
196       Записывает в bIsJoinable значение (bPublicJoinable || bFriendJoinable) && (!bInviteOnly && bAllowInvites)
201 Объявляет — int32 NumBits = 0;
202 Объявляет — uint32 PresenceBits = 0;
203 Обновляет PresenceBits операцией |= с bIsOnline ? (1 << NumBits) : 0
203 Операция — NumBits++
204 Обновляет PresenceBits операцией |= с bIsPlaying ? (1 << NumBits) : 0
204 Операция — NumBits++
205 Обновляет PresenceBits операцией |= с bIsJoinable ? (1 << NumBits) : 0
205 Операция — NumBits++
206 Обновляет PresenceBits операцией |= с bHasVoiceSupport ? (1 << NumBits) : 0
206 Операция — NumBits++
208 Вызывает InMetadata.Add(RAIL_PRESENCE_PRESENCEBITS_KEY, FVariantData(PresenceBits))
209 Вызывает InMetadata.Add(RAIL_PRESENCE_SESSION_ID_KEY, FVariantData(UserSessionId))
```

<a id="sym-557569"></a>

## FOnlinePresenceTencent::UpdatePresenceFromSessionData

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 212 · function

```
void FOnlinePresenceTencent::UpdatePresenceFromSessionData()
```

AST · строки 212–223

```
214 Объявляет — FMetadataPropertiesRail Metadata;
215 Вызывает GetGameSessionPresenceData(Metadata)
217 Объявляет — FOnlineAsyncTaskRailSetUserMetadata* NewTask = new FOnlineAsyncTaskRailSetUserMetadata(TencentSubsystem, Metadata, FOnOnlineAsyncTaskRailSetUserMetadataComplete::CreateLambda([](const FSetUserMetadataTaskResult& Result) { UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("UpdatePresenceFromSessionData %s"), *Result.Error.ToLogString()); }));
222 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
```

<a id="sym-557570"></a>

## FOnlinePresenceTencent::UpdatePresenceFromSessionData::__anon8bb817840302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 218 · function

```
FOnlinePresenceTencent::UpdatePresenceFromSessionData::__anon8bb817840302(const FSetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("UpdatePresenceFromSessionData %s"), *Result.Error.ToLogString())
```

<a id="sym-557571"></a>

## FOnlinePresenceTencent::QueryPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 225 · function

```
void FOnlinePresenceTencent::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 225–323

```
227 Объявляет — FUniqueNetIdRef UserPtr = User.AsShared();
228 Объявляет — TSharedRef<FOnlinePresenceTencent, ESPMode::ThreadSafe> StrongThis = AsShared();
229 Объявляет — FOnlineAsyncTaskRailGetUserPresence* NewTask = new FOnlineAsyncTaskRailGetUserPresence(TencentSubsystem, (const FUniqueNetIdRail&)User, FOnOnlineAsyncTaskRailGetUserMetadataComplete::CreateLambda([StrongThis, Delegate, UserPtr](const FGetUserMetadataTaskResult& InResult) { if (InResult.Error.WasSuccessful() && InResult.UserId.IsValid()) { const TSharedRef<FOnlineUserPresenceTencent>* Cached = StrongThis->CachedPresence.Find(InResult.UserId.ToSharedRef()); if (Cached == nullptr) { Cached = &StrongThis->CachedPresence.Add(InResult.UserId.ToSharedRef(), MakeShared<FOnlineUserPresenceTencent>()); } const FVariantData* PresenceBitsData = InResult.Metadata.Find(RAIL_PRESENCE_PRESENCEBITS_KEY); if (PresenceBitsData && PresenceBitsData->GetType() == EOnlineKeyValuePairDataType::UInt32) { uint32 PresenceBits; PresenceBitsData->GetValue(PresenceBits); int32 NumBits = 0; (*Cached)->bIsOnline = !!(PresenceBits & (1 << NumBits)); NumBits++; (*Cached)->bIsPlaying = !!(PresenceBits & (1 << NumBits)); NumBits++; (*Cached)->bIsJoinable = !!(PresenceBits & (1 << NumBits)); NumBits++; (*Cached)->bHasVoiceSupport = !!(PresenceBits & (1 << NumBits)); NumBits++; } else { (*Cached)->bIsOnline = false; (*Cached)->bIsPlaying = false; (*Cached)->bIsJoinable = false; (*Cached)->bHasVoiceSupport = false; } const FVariantData* PresenceSessionIdData = InResult.Metadata.Find(RAIL_PRESENCE_SESSION_ID_KEY); if (PresenceSessionIdData && PresenceSessionIdData->GetType() == EOnlineKeyValuePairDataType::String) { FString SessionIdStr; PresenceSessionIdData->GetValue(SessionIdStr); if (!SessionIdStr.IsEmpty()) { FOnlineSessionTencentPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencent>(StrongThis->TencentSubsystem->GetSessionInterface()); if (SessionInt.IsValid()) { (*Cached)->SessionId = SessionInt->CreateSessionIdFromString(SessionIdStr); } } } else { (*Cached)->SessionId = FUniqueNetIdRail::EmptyId(); } const FVariantData* AppIdData = InResult.Metadata.Find(RAIL_PRESENCE_APPID_KEY); if (AppIdData && AppIdData->GetType() == EOnlineKeyValuePairDataType::String) { (*Cached)->bIsPlayingThisGame = (StrongThis->TencentSubsystem->GetAppId() == AppIdData->ToString()); } else { (*Cached)->bIsPlayingThisGame = false; } const FVariantData* StatusData = InResult.Metadata.Find(RAIL_PRESENCE_STATUS_KEY); if (StatusData && StatusData->GetType() == EOnlineKeyValuePairDataType::String) { StatusData->GetValue((*Cached)->Status.StatusStr); } else { (*Cached)->Status.StatusStr.Empty(); } EOnlinePresenceState::Type OnlineState = EOnlinePresenceState::Offline; if (const EOnlinePresenceState::Type* UserOnlineState = StrongThis->UserOnlineStatus.Find(InResult.UserId.ToSharedRef())) { // Override the presence data with latest state from Rail status OnlineState = *UserOnlineState; (*Cached)->bIsOnline = (OnlineState != EOnlinePresenceState::Offline); } else if (PresenceBitsData) { // No cached data but presence key data OnlineState = (*Cached)->bIsOnline ? EOnlinePresenceState::Online : EOnlinePresenceState::Offline; } else { // Neither pieces of information has to mean the user is offline (*Cached)->bIsOnline = false; } (*Cached)->Status.State = OnlineState; (*Cached)->Status.Properties = InResult.Metadata; } Delegate.ExecuteIfBound(*UserPtr, InResult.Error.WasSuccessful()); }));
322 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
```

<a id="sym-557572"></a>

## FOnlinePresenceTencent::QueryPresence::__anon8bb817840402

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 230 · function

```
FOnlinePresenceTencent::QueryPresence::__anon8bb817840402(const FGetUserMetadataTaskResult& InResult)
```

Лямбда AST · строки 230–320

```
229 Захват лямбды — [StrongThis, Delegate, UserPtr]
231 Если (InResult.Error.WasSuccessful() && InResult.UserId.IsValid())
233   Объявляет — const TSharedRef<FOnlineUserPresenceTencent>* Cached = StrongThis->CachedPresence.Find(InResult.UserId.ToSharedRef());
234   Если (Cached == nullptr)
236     Записывает в Cached значение &StrongThis->CachedPresence.Add(InResult.UserId.ToSharedRef(), MakeShared<FOnlineUserPresenceTencent>())
239   Объявляет — const FVariantData* PresenceBitsData = InResult.Metadata.Find(RAIL_PRESENCE_PRESENCEBITS_KEY);
240   Если (PresenceBitsData && PresenceBitsData->GetType() == EOnlineKeyValuePairDataType::UInt32)
242     Объявляет — uint32 PresenceBits;
243     Вызывает PresenceBitsData->GetValue(PresenceBits)
245     Объявляет — int32 NumBits = 0;
246     Записывает в (*Cached)->bIsOnline значение !!(PresenceBits & (1 << NumBits))
246     Операция — NumBits++
247     Записывает в (*Cached)->bIsPlaying значение !!(PresenceBits & (1 << NumBits))
247     Операция — NumBits++
248     Записывает в (*Cached)->bIsJoinable значение !!(PresenceBits & (1 << NumBits))
248     Операция — NumBits++
249     Записывает в (*Cached)->bHasVoiceSupport значение !!(PresenceBits & (1 << NumBits))
249     Операция — NumBits++
251   Иначе
253     Записывает в (*Cached)->bIsOnline значение false
254     Записывает в (*Cached)->bIsPlaying значение false
255     Записывает в (*Cached)->bIsJoinable значение false
256     Записывает в (*Cached)->bHasVoiceSupport значение false
259   Объявляет — const FVariantData* PresenceSessionIdData = InResult.Metadata.Find(RAIL_PRESENCE_SESSION_ID_KEY);
260   Если (PresenceSessionIdData && PresenceSessionIdData->GetType() == EOnlineKeyValuePairDataType::String)
262     Объявляет — FString SessionIdStr;
263     Вызывает PresenceSessionIdData->GetValue(SessionIdStr)
264     Если (!SessionIdStr.IsEmpty())
266       Объявляет — FOnlineSessionTencentPtr SessionInt = StaticCastSharedPtr<FOnlineSessionTencent>(StrongThis->TencentSubsystem->GetSessionInterface());
267       Если (SessionInt.IsValid())
269         Записывает в (*Cached)->SessionId значение SessionInt->CreateSessionIdFromString(SessionIdStr)
273   Иначе
275     Записывает в (*Cached)->SessionId значение FUniqueNetIdRail::EmptyId()
278   Объявляет — const FVariantData* AppIdData = InResult.Metadata.Find(RAIL_PRESENCE_APPID_KEY);
279   Если (AppIdData && AppIdData->GetType() == EOnlineKeyValuePairDataType::String)
281     Записывает в (*Cached)->bIsPlayingThisGame значение (StrongThis->TencentSubsystem->GetAppId() == AppIdData->ToString())
283   Иначе
285     Записывает в (*Cached)->bIsPlayingThisGame значение false
288   Объявляет — const FVariantData* StatusData = InResult.Metadata.Find(RAIL_PRESENCE_STATUS_KEY);
289   Если (StatusData && StatusData->GetType() == EOnlineKeyValuePairDataType::String)
291     Вызывает StatusData->GetValue((*Cached)->Status.StatusStr)
293   Иначе
295     Вызывает (*Cached)->Status.StatusStr.Empty()
298   Объявляет — EOnlinePresenceState::Type OnlineState = EOnlinePresenceState::Offline;
299   Если (const EOnlinePresenceState::Type* UserOnlineState = StrongThis->UserOnlineStatus.Find(InResult.UserId.ToSharedRef()))
302     Записывает в OnlineState значение *UserOnlineState
303     Записывает в (*Cached)->bIsOnline значение (OnlineState != EOnlinePresenceState::Offline)
305   Иначе
305     Если (PresenceBitsData)
308       Записывает в OnlineState значение (*Cached)->bIsOnline ? EOnlinePresenceState::Online : EOnlinePresenceState::Offline
310     Иначе
313       Записывает в (*Cached)->bIsOnline значение false
316   Записывает в (*Cached)->Status.State значение OnlineState
317   Записывает в (*Cached)->Status.Properties значение InResult.Metadata
319 Вызывает Delegate.ExecuteIfBound(*UserPtr, InResult.Error.WasSuccessful())
```

<a id="sym-557573"></a>

## FOnlinePresenceTencent::GetCachedPresence

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 325 · function

```
EOnlineCachedResult::Type FOnlinePresenceTencent::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 325–337

```
327 Объявляет — EOnlineCachedResult::Type Result = EOnlineCachedResult::NotFound;
329 Объявляет — const TSharedRef<FOnlineUserPresenceTencent>* Found = CachedPresence.Find(User.AsShared());
330 Если (Found != nullptr)
332   Записывает в Result значение EOnlineCachedResult::Success
333   Записывает в OutPresence значение *Found
336 Возвращает Result
```

<a id="sym-557574"></a>

## FOnlinePresenceTencent::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePresenceTencent.cpp, строка 339 · function

```
EOnlineCachedResult::Type FOnlinePresenceTencent::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 339–343

```
342 Возвращает EOnlineCachedResult::Type::NotFound
```

<a id="sym-557575"></a>

## FOnlinePurchaseTencent::FOnlinePurchaseTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 12 · function

```
FOnlinePurchaseTencent::FOnlinePurchaseTencent(FOnlineSubsystemTencent * const InSubsystem)
```

AST · строки 12–16

```
13 Инициализирует — : Subsystem(InSubsystem)
15 Вызывает check(Subsystem != nullptr)
```

<a id="sym-557576"></a>

## FOnlinePurchaseTencent::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 18 · function

```
bool FOnlinePurchaseTencent::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

AST · строки 18–22

```
20 Объявляет — const bool bResult = true;
21 Возвращает bResult
```

<a id="sym-557577"></a>

## FOnlinePurchaseTencent::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 24 · function

```
bool FOnlinePurchaseTencent::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 24–28

```
26 Записывает в Error значение FOnlineError(EOnlineErrorResult::Success)
27 Возвращает true
```

<a id="sym-557578"></a>

## FOnlinePurchaseTencent::Checkout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 30 · function

```
void FOnlinePurchaseTencent::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 30–91

```
32 Объявляет — FOnlineError Result(true);
36 Объявляет — const IOnlineIdentityPtr IdentityInt = Subsystem->GetIdentityInterface();
37 Если (IdentityInt.IsValid())
39   Объявляет — ELoginStatus::Type LoginStatus = IdentityInt->GetLoginStatus(UserId);
40   Если (LoginStatus != ELoginStatus::LoggedIn)
42     Вызывает Result.SetFromErrorCode(TEXT("com.epicgames.purchase.invalid_user"))
45 Иначе
47   Вызывает Result.SetFromErrorCode(TEXT("com.epicgames.purchase.missing_identity"))
49 Записывает в Result.bSucceeded значение Result.ErrorCode.IsEmpty()
53 Если (Result.WasSuccessful())
55   Если (CheckoutRequest.PurchaseOffers.Num() <= 0)
57     Вызывает Result.SetFromErrorCode(TEXT("com.epicgames.purchase.no_offers"))
59   Записывает в Result.bSucceeded значение Result.ErrorCode.IsEmpty()
63 Если (Result.WasSuccessful())
65   Если (bCheckoutPending)
67     Вызывает Result.SetFromErrorCode(TEXT("com.epicgames.purchase.already_in_checkout"))
69   Записывает в Result.bSucceeded значение Result.ErrorCode.IsEmpty()
72 Если (Result.WasSuccessful())
74   Записывает в bCheckoutPending значение true
75   Объявляет — FOnOnlineAsyncTaskRailPurchaseProductsComplete CompletionDelegate;
76   Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlinePurchaseTencent::Checkout_Complete, Delegate)
78   Объявляет — FOnlineAsyncTaskRailPurchaseProducts* AsyncTask = new FOnlineAsyncTaskRailPurchaseProducts(Subsystem, UserId.AsShared(), CheckoutRequest, CompletionDelegate);
79   Вызывает Subsystem->QueueAsyncTask(AsyncTask)
82 Если (!Result.WasSuccessful())
84   Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Checkout: Failed with Result=[%s]"), *Result.ToLogString())
85   Вызывает Subsystem->ExecuteNextTick([Result = MoveTemp(Result), Delegate]() { static const TSharedRef<FPurchaseReceipt> BlankReceipt(MakeShared<FPurchaseReceipt>()); Delegate.ExecuteIfBound(Result, BlankReceipt); })
```

<a id="sym-557579"></a>

## FOnlinePurchaseTencent::Checkout::__anone53c8e0a0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 86 · function

```
FOnlinePurchaseTencent::Checkout::__anone53c8e0a0102()
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [Result = MoveTemp(Result), Delegate]
87 Объявляет — static const TSharedRef<FPurchaseReceipt> BlankReceipt(MakeShared<FPurchaseReceipt>());
88 Вызывает Delegate.ExecuteIfBound(Result, BlankReceipt)
```

<a id="sym-557580"></a>

## FOnlinePurchaseTencent::Checkout_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 93 · function

```
void FOnlinePurchaseTencent::Checkout_Complete(const FPurchaseProductsTaskResult & Result,FOnPurchaseCheckoutComplete Delegate)
```

AST · строки 93–99

```
95 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Checkout_Complete: [%s]"), *Result.Error.ToLogString())
96 Записывает в bCheckoutPending значение false
97 Объявляет — static TSharedRef<FPurchaseReceipt> EmptyReceipt = MakeShared<FPurchaseReceipt>();
98 Вызывает Delegate.ExecuteIfBound(Result.Error, Result.Error.WasSuccessful() ? Result.PurchaseReceipt.ToSharedRef() : EmptyReceipt)
```

<a id="sym-557581"></a>

## FOnlinePurchaseTencent::Checkout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 101 · function

```
void FOnlinePurchaseTencent::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 101–109

```
104 Вызывает Subsystem->ExecuteNextTick([Delegate]() { static const FOnlineError NotImplementedResult(EOnlineErrorResult::NotImplemented); Delegate.ExecuteIfBound(NotImplementedResult); })
```

<a id="sym-557582"></a>

## FOnlinePurchaseTencent::Checkout::__anone53c8e0a0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 105 · function

```
FOnlinePurchaseTencent::Checkout::__anone53c8e0a0202()
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [Delegate]
106 Объявляет — static const FOnlineError NotImplementedResult(EOnlineErrorResult::NotImplemented);
107 Вызывает Delegate.ExecuteIfBound(NotImplementedResult)
```

<a id="sym-557583"></a>

## FOnlinePurchaseTencent::FinalizePurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 111 · function

```
void FOnlinePurchaseTencent::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-557584"></a>

## FOnlinePurchaseTencent::RedeemCode

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 116 · function

```
void FOnlinePurchaseTencent::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 116–125

```
119 Вызывает Subsystem->ExecuteNextTick([Delegate]() { static const FOnlineError NotImplementedResult(TEXT("not implemented")); static const TSharedRef<FPurchaseReceipt> BlankReceipt(MakeShared<FPurchaseReceipt>()); Delegate.ExecuteIfBound(NotImplementedResult, BlankReceipt); })
```

<a id="sym-557585"></a>

## FOnlinePurchaseTencent::RedeemCode::__anone53c8e0a0302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 120 · function

```
FOnlinePurchaseTencent::RedeemCode::__anone53c8e0a0302()
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [Delegate]
121 Объявляет — static const FOnlineError NotImplementedResult(TEXT("not implemented"));
122 Объявляет — static const TSharedRef<FPurchaseReceipt> BlankReceipt(MakeShared<FPurchaseReceipt>());
123 Вызывает Delegate.ExecuteIfBound(NotImplementedResult, BlankReceipt)
```

<a id="sym-557586"></a>

## FOnlinePurchaseTencent::QueryReceipts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 127 · function

```
void FOnlinePurchaseTencent::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 127–135

```
129 Объявляет — const FUniqueNetIdRef UserIdRef(UserId.AsShared());
130 Объявляет — FOnOnlineAsyncTaskRailRequestAllAssetsComplete CompletionDelegate;
131 Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlinePurchaseTencent::QueryReceipts_Complete, UserIdRef, Delegate)
133 Объявляет — FOnlineAsyncTaskRailRequestAllAssets* AsyncTask = new FOnlineAsyncTaskRailRequestAllAssets(Subsystem, UserIdRef, CompletionDelegate);
134 Вызывает Subsystem->QueueAsyncTask(AsyncTask)
```

<a id="sym-557587"></a>

## FOnlinePurchaseTencent::QueryReceipts_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 137 · function

```
void FOnlinePurchaseTencent::QueryReceipts_Complete(const FRequestAllAssetsTaskResult & Result,const FUniqueNetIdRef UserId,const FOnQueryReceiptsComplete Delegate)
```

AST · строки 137–146

```
139 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("QueryReceipts Complete with result=[%s]"), *Result.Error.ToLogString())
140 Вызывает PurchaseReceipts.Empty(1)
141 Если (Result.Error.WasSuccessful())
143   Вызывает PurchaseReceipts.Emplace(Result.PurchaseReceipt)
145 Вызывает Delegate.ExecuteIfBound(Result.Error)
```

<a id="sym-557588"></a>

## FOnlinePurchaseTencent::GetReceipts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 148 · function

```
void FOnlinePurchaseTencent::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

Выполняет присваивание OutReceipts из PurchaseReceipts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в OutReceipts значение PurchaseReceipts
```

<a id="sym-557589"></a>

## FOnlinePurchaseTencent::OnRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 153 · function

```
void FOnlinePurchaseTencent::OnRailAssetsChanged(const FUniqueNetId & UserId)
```

AST · строки 153–160

```
156 Если (!bCheckoutPending)
158   Вызывает TriggerOnUnexpectedPurchaseReceiptDelegates(UserId)
```

<a id="sym-557590"></a>

## FOnlinePurchaseTencent::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.cpp, строка 162 · function

```
void FOnlinePurchaseTencent::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 162–166

```
164 Объявляет — FOnlineError DefaultSuccess(true);
165 Вызывает Delegate.ExecuteIfBound(DefaultSuccess, InReceiptValidationInfo)
```

<a id="sym-557591"></a>

## FOnlinePurchaseTencent::~FOnlinePurchaseTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 23 · prototype

```
FOnlinePurchaseTencent::~FOnlinePurchaseTencent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557592"></a>

## FOnlinePurchaseTencent::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 26 · prototype

```
bool FOnlinePurchaseTencent::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557576)

Комментарий исходника

```
Begin IOnlinePurchase
```

<a id="sym-557593"></a>

## FOnlinePurchaseTencent::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 27 · prototype

```
bool FOnlinePurchaseTencent::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0558.md#sym-557577)

<a id="sym-557594"></a>

## FOnlinePurchaseTencent::Checkout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 28 · prototype

```
void FOnlinePurchaseTencent::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557578)

<a id="sym-557595"></a>

## FOnlinePurchaseTencent::Checkout

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 29 · prototype

```
void FOnlinePurchaseTencent::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557581)

<a id="sym-557596"></a>

## FOnlinePurchaseTencent::FinalizePurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 30 · prototype

```
void FOnlinePurchaseTencent::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557583)

<a id="sym-557597"></a>

## FOnlinePurchaseTencent::RedeemCode

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 31 · prototype

```
void FOnlinePurchaseTencent::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557584)

<a id="sym-557598"></a>

## FOnlinePurchaseTencent::QueryReceipts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 32 · prototype

```
void FOnlinePurchaseTencent::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557586)

<a id="sym-557599"></a>

## FOnlinePurchaseTencent::GetReceipts

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 33 · prototype

```
void FOnlinePurchaseTencent::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557588)

<a id="sym-557600"></a>

## FOnlinePurchaseTencent::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 34 · prototype

```
void FOnlinePurchaseTencent::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557590)

<a id="sym-557601"></a>

## FOnlinePurchaseTencent::OnRailAssetsChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 47 · prototype

```
void FOnlinePurchaseTencent::OnRailAssetsChanged(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557589)

Комментарий исходника

```
Called via an event emitted from the Rail SDK when a user's assets have changed
```

<a id="sym-557602"></a>

## FOnlinePurchaseTencent::QueryReceipts_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 52 · prototype

```
void FOnlinePurchaseTencent::QueryReceipts_Complete(const FRequestAllAssetsTaskResult & Result,const FUniqueNetIdRef UserId,const FOnQueryReceiptsComplete Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557587)

Комментарий исходника

```
Called when the QueryReceipts async task completes
```

<a id="sym-557603"></a>

## FOnlinePurchaseTencent::Checkout_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 55 · prototype

```
void FOnlinePurchaseTencent::Checkout_Complete(const FPurchaseProductsTaskResult & Result,FOnPurchaseCheckoutComplete Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557580)

Комментарий исходника

```
Called when the Checkout async task completes
```

<a id="sym-557604"></a>

## FOnlinePurchaseTencent::FOnlinePurchaseTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlinePurchaseTencent.h, строка 58 · prototype

```
FOnlinePurchaseTencent::FOnlinePurchaseTencent()
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557605"></a>

## FOnlineSessionInfoTencent::FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 10 · function

```
FOnlineSessionInfoTencent::FOnlineSessionInfoTencent()
```

AST · строки 10–13

```
11 Инициализирует — : SessionId(nullptr)
12 Пустое тело функции.
```

<a id="sym-557606"></a>

## FOnlineSessionInfoTencent::FOnlineSessionInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 15 · function

```
FOnlineSessionInfoTencent::FOnlineSessionInfoTencent(const FUniqueNetIdStringPtr & InSessionId)
```

AST · строки 15–18

```
16 Инициализирует — : SessionId(InSessionId)
17 Пустое тело функции.
```

<a id="sym-557607"></a>

## FOnlineSessionInfoTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 20 · function

```
void FOnlineSessionInfoTencent::Init()
```

AST · строки 20–24

```
22 Объявляет — FGuid NewGuid = FGuid::NewGuid();
23 Записывает в SessionId значение FUniqueNetIdString::Create(NewGuid.ToString(), TENCENT_SUBSYSTEM)
```

<a id="sym-557608"></a>

## FOnlineSessionTencent::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 26 · function

```
FUniqueNetIdPtr FOnlineSessionTencent::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 26–34

```
28 Объявляет — FUniqueNetIdPtr SessionId;
29 Если (!SessionIdStr.IsEmpty())
31   Записывает в SessionId значение FUniqueNetIdString::Create(SessionIdStr, TENCENT_SUBSYSTEM)
33 Возвращает SessionId
```

<a id="sym-557609"></a>

## FOnlineSessionTencent::AddNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 36 · function

```
FNamedOnlineSession * FOnlineSessionTencent::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 36–40

```
38 Объявляет — FScopeLock ScopeLock(&SessionLock);
39 Возвращает new (Sessions) FNamedOnlineSessionTencent(SessionName, SessionSettings)
```

<a id="sym-557610"></a>

## FOnlineSessionTencent::AddNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 42 · function

```
FNamedOnlineSession * FOnlineSessionTencent::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 42–46

```
44 Объявляет — FScopeLock ScopeLock(&SessionLock);
45 Возвращает new (Sessions)FNamedOnlineSessionTencent(SessionName, Session)
```

<a id="sym-557611"></a>

## FOnlineSessionTencent::GetNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 48 · function

```
FNamedOnlineSession * FOnlineSessionTencent::GetNamedSession(FName SessionName)
```

AST · строки 48–59

```
50 Объявляет — FScopeLock ScopeLock(&SessionLock);
51 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
53   Если (Sessions[SearchIndex].SessionName == SessionName)
55     Возвращает &Sessions[SearchIndex]
58 Возвращает nullptr
```

<a id="sym-557612"></a>

## FOnlineSessionTencent::RemoveNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 61 · function

```
void FOnlineSessionTencent::RemoveNamedSession(FName SessionName)
```

AST · строки 61–72

```
63 Объявляет — FScopeLock ScopeLock(&SessionLock);
64 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
66   Если (Sessions[SearchIndex].SessionName == SessionName)
68     Вызывает Sessions.RemoveAtSwap(SearchIndex)
69     Завершает вызов без значения
```

<a id="sym-557613"></a>

## FOnlineSessionTencent::GetSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 74 · function

```
EOnlineSessionState::Type FOnlineSessionTencent::GetSessionState(FName SessionName) const
```

AST · строки 74–86

```
76 Объявляет — FScopeLock ScopeLock(&SessionLock);
77 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
79   Если (Sessions[SearchIndex].SessionName == SessionName)
81     Возвращает Sessions[SearchIndex].SessionState
85 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-557614"></a>

## FOnlineSessionTencent::HasPresenceSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 88 · function

```
bool FOnlineSessionTencent::HasPresenceSession()
```

AST · строки 88–100

```
90 Объявляет — FScopeLock ScopeLock(&SessionLock);
91 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
93   Если (Sessions[SearchIndex].SessionSettings.bUsesPresence)
95     Возвращает true
99 Возвращает false
```

<a id="sym-557615"></a>

## FOnlineSessionTencent::IsPlayerInSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 102 · function

```
bool FOnlineSessionTencent::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

Возвращает результат IsPlayerInSessionImpl с аргументами this, SessionName, UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает IsPlayerInSessionImpl(this, SessionName, UniqueId)
```

<a id="sym-557616"></a>

## FOnlineSessionTencent::GetSessionSettings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 107 · function

```
FOnlineSessionSettings * FOnlineSessionTencent::GetSessionSettings(FName SessionName)
```

AST · строки 107–115

```
109 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
110 Если (Session)
112   Возвращает &Session->SessionSettings
114 Возвращает nullptr
```

<a id="sym-557617"></a>

## FOnlineSessionTencent::GetNumSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 117 · function

```
int32 FOnlineSessionTencent::GetNumSessions()
```

AST · строки 117–121

```
119 Объявляет — FScopeLock ScopeLock(&SessionLock);
120 Возвращает Sessions.Num()
```

<a id="sym-557618"></a>

## FOnlineSessionTencent::DumpSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 123 · function

```
void FOnlineSessionTencent::DumpSessionState()
```

AST · строки 123–131

```
125 Объявляет — FScopeLock ScopeLock(&SessionLock);
127 Цикл — for (int32 SessionIdx = 0; SessionIdx < Sessions.Num(); SessionIdx++)
129   Вызывает DumpNamedSession(&Sessions[SessionIdx])
```

<a id="sym-557619"></a>

## FOnlineSessionTencent::GetPresenceSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 133 · function

```
FNamedOnlineSession * FOnlineSessionTencent::GetPresenceSession()
```

AST · строки 133–145

```
135 Объявляет — FScopeLock ScopeLock(&SessionLock);
136 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
138   Объявляет — FNamedOnlineSession& Session = Sessions[SearchIndex];
139   Если (Session.SessionSettings.bUsesPresence)
141     Возвращает &Sessions[SearchIndex]
144 Возвращает nullptr
```

<a id="sym-557620"></a>

## FOnlineSessionTencent::StartMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 147 · function

```
bool FOnlineSessionTencent::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-557621"></a>

## FOnlineSessionTencent::CancelMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 148 · function

```
bool FOnlineSessionTencent::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–148

```
148 Возвращает false
```

<a id="sym-557622"></a>

## FOnlineSessionTencent::CancelMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 149 · function

```
bool FOnlineSessionTencent::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-557623"></a>

## FOnlineSessionTencent::FindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 150 · function

```
bool FOnlineSessionTencent::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-557624"></a>

## FOnlineSessionTencent::FindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 151 · function

```
bool FOnlineSessionTencent::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-557625"></a>

## FOnlineSessionTencent::FindSessionById

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 152 · function

```
bool FOnlineSessionTencent::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

AST · строки 152–158

```
154 Объявляет — FOnlineSessionSearchResult EmptyResult;
155 Объявляет — const int32 LocalUserNum = TencentSubsystem->GetIdentityInterface()->GetPlatformUserIdFromUniqueNetId(SearchingUserId);
156 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false, EmptyResult)
157 Возвращает false
```

<a id="sym-557626"></a>

## FOnlineSessionTencent::CancelFindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 159 · function

```
bool FOnlineSessionTencent::CancelFindSessions()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–159

```
159 Возвращает false
```

<a id="sym-557627"></a>

## FOnlineSessionTencent::PingSearchResults

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 160 · function

```
bool FOnlineSessionTencent::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-557628"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 161 · function

```
bool FOnlineSessionTencent::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-557629"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 162 · function

```
bool FOnlineSessionTencent::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–162

```
162 Возвращает false
```

<a id="sym-557630"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 163 · function

```
bool FOnlineSessionTencent::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-557631"></a>

## FOnlineSessionTencent::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 164 · function

```
bool FOnlineSessionTencent::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–164

```
164 Возвращает false
```

<a id="sym-557632"></a>

## FOnlineSessionTencent::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 165 · function

```
bool FOnlineSessionTencent::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-557633"></a>

## FOnlineSessionTencent::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 166 · function

```
bool FOnlineSessionTencent::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-557634"></a>

## FOnlineSessionTencent::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 167 · function

```
bool FOnlineSessionTencent::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-557635"></a>

## FOnlineSessionTencent::GetResolvedConnectString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 168 · function

```
bool FOnlineSessionTencent::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–168

```
168 Возвращает false
```

<a id="sym-557636"></a>

## FOnlineSessionTencent::GetResolvedConnectString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 169 · function

```
bool FOnlineSessionTencent::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-557637"></a>

## FOnlineSessionTencent::GetLocalUserIdx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.cpp, строка 171 · function

```
int32 FOnlineSessionTencent::GetLocalUserIdx(const FUniqueNetId & UserId) const
```

AST · строки 171–183

```
173 Объявляет — FOnlineIdentityTencentPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityTencent>(TencentSubsystem->GetIdentityInterface());
174 Если (IdentityInt)
176   Объявляет — int32 LocalUserNum = INDEX_NONE;
177   Если (IdentityInt->GetLocalUserIdx(UserId, LocalUserNum))
179     Возвращает LocalUserNum
182 Возвращает INDEX_NONE
```

<a id="sym-557638"></a>

## FNamedOnlineSessionTencent::FNamedOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 17 · prototype

```
FNamedOnlineSessionTencent::FNamedOnlineSessionTencent()
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557639"></a>

## FNamedOnlineSessionTencent::FNamedOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 21 · function

```
FNamedOnlineSessionTencent::FNamedOnlineSessionTencent(FName InSessionName,const FOnlineSessionSettings & InSessionSettings)
```

AST · строки 21–24

```
22 Инициализирует — : FNamedOnlineSession(InSessionName, InSessionSettings)
23 Пустое тело функции.
```

<a id="sym-557640"></a>

## FNamedOnlineSessionTencent::FNamedOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 27 · function

```
FNamedOnlineSessionTencent::FNamedOnlineSessionTencent(FName InSessionName,const FOnlineSession & Session)
```

AST · строки 27–30

```
28 Инициализирует — : FNamedOnlineSession(InSessionName, Session)
29 Пустое тело функции.
```

<a id="sym-557641"></a>

## FNamedOnlineSessionTencent::~FNamedOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 32 · function

```
FNamedOnlineSessionTencent::~FNamedOnlineSessionTencent()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-557642"></a>

## FOnlineSessionTencent::FOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 44 · prototype

```
FOnlineSessionTencent::FOnlineSessionTencent()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557643"></a>

## FOnlineSessionTencent::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 49 · prototype

```
FUniqueNetIdPtr FOnlineSessionTencent::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0558.md#sym-557608)

Комментарий исходника

```
~Begin IOnlineSession Interface
```

<a id="sym-557644"></a>

## FOnlineSessionTencent::AddNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 50 · prototype

```
class:FNamedOnlineSession * FOnlineSessionTencent::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557609)

<a id="sym-557645"></a>

## FOnlineSessionTencent::AddNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 51 · prototype

```
class:FNamedOnlineSession * FOnlineSessionTencent::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0558.md#sym-557610)

<a id="sym-557646"></a>

## FOnlineSessionTencent::GetNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 52 · prototype

```
FNamedOnlineSession * FOnlineSessionTencent::GetNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557611)

<a id="sym-557647"></a>

## FOnlineSessionTencent::RemoveNamedSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 53 · prototype

```
void FOnlineSessionTencent::RemoveNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557612)

<a id="sym-557648"></a>

## FOnlineSessionTencent::GetSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 54 · prototype

```
EOnlineSessionState::Type FOnlineSessionTencent::GetSessionState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557613)

<a id="sym-557649"></a>

## FOnlineSessionTencent::HasPresenceSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 55 · prototype

```
bool FOnlineSessionTencent::HasPresenceSession()
```

[Разбор связанной реализации](symbols-0558.md#sym-557614)

<a id="sym-557650"></a>

## FOnlineSessionTencent::IsPlayerInSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 56 · prototype

```
bool FOnlineSessionTencent::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557615)

<a id="sym-557651"></a>

## FOnlineSessionTencent::StartMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 57 · prototype

```
bool FOnlineSessionTencent::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557620)

<a id="sym-557652"></a>

## FOnlineSessionTencent::CancelMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 58 · prototype

```
bool FOnlineSessionTencent::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557621)

<a id="sym-557653"></a>

## FOnlineSessionTencent::CancelMatchmaking

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 59 · prototype

```
bool FOnlineSessionTencent::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557622)

<a id="sym-557654"></a>

## FOnlineSessionTencent::FindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 60 · prototype

```
bool FOnlineSessionTencent::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557623)

<a id="sym-557655"></a>

## FOnlineSessionTencent::FindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 61 · prototype

```
bool FOnlineSessionTencent::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557624)

<a id="sym-557656"></a>

## FOnlineSessionTencent::FindSessionById

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 62 · prototype

```
bool FOnlineSessionTencent::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557625)

<a id="sym-557657"></a>

## FOnlineSessionTencent::CancelFindSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 63 · prototype

```
bool FOnlineSessionTencent::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0558.md#sym-557626)

<a id="sym-557658"></a>

## FOnlineSessionTencent::PingSearchResults

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 64 · prototype

```
bool FOnlineSessionTencent::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0558.md#sym-557627)

<a id="sym-557659"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 65 · prototype

```
bool FOnlineSessionTencent::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557628)

<a id="sym-557660"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 66 · prototype

```
bool FOnlineSessionTencent::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557629)

<a id="sym-557661"></a>

## FOnlineSessionTencent::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 67 · prototype

```
bool FOnlineSessionTencent::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0558.md#sym-557630)

<a id="sym-557662"></a>

## FOnlineSessionTencent::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 68 · prototype

```
bool FOnlineSessionTencent::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557631)

<a id="sym-557663"></a>

## FOnlineSessionTencent::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 69 · prototype

```
bool FOnlineSessionTencent::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557632)

<a id="sym-557664"></a>

## FOnlineSessionTencent::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 70 · prototype

```
bool FOnlineSessionTencent::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0558.md#sym-557633)

<a id="sym-557665"></a>

## FOnlineSessionTencent::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 71 · prototype

```
bool FOnlineSessionTencent::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0558.md#sym-557634)

<a id="sym-557666"></a>

## FOnlineSessionTencent::GetResolvedConnectString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 72 · prototype

```
bool FOnlineSessionTencent::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0558.md#sym-557635)

<a id="sym-557667"></a>

## FOnlineSessionTencent::GetResolvedConnectString

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 73 · prototype

```
bool FOnlineSessionTencent::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0558.md#sym-557636)

<a id="sym-557668"></a>

## FOnlineSessionTencent::GetSessionSettings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 74 · prototype

```
FOnlineSessionSettings * FOnlineSessionTencent::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557616)

<a id="sym-557669"></a>

## FOnlineSessionTencent::GetNumSessions

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 75 · prototype

```
int32 FOnlineSessionTencent::GetNumSessions()
```

[Разбор связанной реализации](symbols-0558.md#sym-557617)

<a id="sym-557670"></a>

## FOnlineSessionTencent::DumpSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 76 · prototype

```
void FOnlineSessionTencent::DumpSessionState()
```

[Разбор связанной реализации](symbols-0558.md#sym-557618)

<a id="sym-557671"></a>

## FOnlineSessionTencent::FOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 83 · function

```
FOnlineSessionTencent::FOnlineSessionTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 83–86

```
83 Инициализирует — : TencentSubsystem(InSubsystem)
85 Пустое тело функции.
```

<a id="sym-557672"></a>

## FOnlineSessionTencent::~FOnlineSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 88 · function

```
FOnlineSessionTencent::~FOnlineSessionTencent()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-557673"></a>

## FOnlineSessionTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 93 · function

```
bool FOnlineSessionTencent::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-557674"></a>

## FOnlineSessionTencent::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 98 · function

```
void FOnlineSessionTencent::Tick(float DeltaTime)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-557675"></a>

## FOnlineSessionTencent::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 103 · function

```
void FOnlineSessionTencent::Shutdown()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-557676"></a>

## FOnlineSessionTencent::GetPresenceSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 108 · prototype

```
FNamedOnlineSession * FOnlineSessionTencent::GetPresenceSession()
```

[Разбор связанной реализации](symbols-0558.md#sym-557619)

Комментарий исходника

```
@return the one session marked as having presence about a user
```

<a id="sym-557677"></a>

## FOnlineSessionTencent::GetNamedSessionTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 112 · function

```
FNamedOnlineSessionTencent * FOnlineSessionTencent::GetNamedSessionTencent(FName SessionName)
```

AST · строки 112–115

```
114 Возвращает static_cast<FNamedOnlineSessionTencent*>(GetNamedSession(SessionName))
```

<a id="sym-557678"></a>

## FOnlineSessionTencent::GetLocalUserIdx

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencent.h, строка 117 · prototype

```
int32 FOnlineSessionTencent::GetLocalUserIdx(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557637)

<a id="sym-557679"></a>

## FOnlineSessionTencentRail::FOnlineSessionTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 19 · function

```
FOnlineSessionTencentRail::FOnlineSessionTencentRail(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 19–23

```
20 Инициализирует — : FOnlineSessionTencent(InSubsystem)
22 Вызывает CheckPendingSessionInvite()
```

<a id="sym-557680"></a>

## FOnlineSessionTencentRail::~FOnlineSessionTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 25 · function

```
FOnlineSessionTencentRail::~FOnlineSessionTencentRail()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-557681"></a>

## FOnlineSessionTencentRail::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 29 · function

```
bool FOnlineSessionTencentRail::Init()
```

AST · строки 29–40

```
31 Объявляет — bool bSuccess = false;
32 Если (FOnlineSessionTencent::Init())
34   Объявляет — FOnFriendMetadataChangedDelegate Delegate = FOnFriendMetadataChangedDelegate::CreateThreadSafeSP(this, &FOnlineSessionTencentRail::OnFriendMetadataChangedEvent);
35   Записывает в OnFriendMetadataChangedDelegateHandle значение TencentSubsystem->AddOnFriendMetadataChangedDelegate_Handle(Delegate)
36   Записывает в bSuccess значение true
39 Возвращает bSuccess
```

<a id="sym-557682"></a>

## FOnlineSessionTencentRail::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 42 · function

```
void FOnlineSessionTencentRail::Shutdown()
```

AST · строки 42–59

```
44 Объявляет — RailSdkWrapper& RailSDK = RailSdkWrapper::Get();
45 Если (RailSDK.IsInitialized())
47   Объявляет — rail::IRailFactory* RailFactory = RailSDK.RailFactory();
48   Если (RailFactory)
50     Объявляет — rail::IRailFriends* Friends = RailFactory->RailFriends();
51     Если (Friends)
53       Объявляет — rail::RailResult RailResult = Friends->AsyncSetInviteCommandLine(rail::RailString(), rail::RailString());
58 Вызывает TencentSubsystem->ClearOnFriendMetadataChangedDelegate_Handle(OnFriendMetadataChangedDelegateHandle)
```

<a id="sym-557683"></a>

## FOnlineSessionTencentRail::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 61 · function

```
void FOnlineSessionTencentRail::Tick(float DeltaTime)
```

Передаёт управление TickPendingInvites с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 61–65

```
64 Вызывает TickPendingInvites(DeltaTime)
```

<a id="sym-557684"></a>

## FOnlineSessionTencentRail::OnFriendMetadataChangedEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 67 · function

```
void FOnlineSessionTencentRail::OnFriendMetadataChangedEvent(const FUniqueNetId & UserId,const FMetadataPropertiesRail & Metadata)
```

AST · строки 67–70

```
69 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionTencentRail::OnFriendMetadataChangedEvent"))
```

<a id="sym-557685"></a>

## FOnlineSessionTencentRail::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 72 · function

```
void FOnlineSessionTencentRail::CheckPendingSessionInvite()
```

AST · строки 72–104

```
74 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
75 Объявляет — FString CmdLineStr(CmdLine);
77 Объявляет — const FString UserRailIdCmd = RAIL_INVITE_RAILID;
78 Объявляет — int32 UserIdIdx = CmdLineStr.Find(UserRailIdCmd, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
79 Если (UserIdIdx != INDEX_NONE)
82   Объявляет — const TCHAR* Str = CmdLine + UserIdIdx + UserRailIdCmd.Len();
83   Объявляет — FString UserIdIdStr = FParse::Token(Str, 0).TrimStartAndEnd();
84   Объявляет — int64 UserId = FCString::Strtoui64(*UserIdIdStr, NULL, 10);
85   Если (UserId > 0)
87     Записывает в PendingInvite.InviterUserId значение FUniqueNetIdRail::Create(UserId)
88     Записывает в PendingInvite.bValidInvite значение true
92 Объявляет — const FString UserCmdLineArgs = RAIL_INVITE_CMDLINE;
93 Объявляет — int32 CmdLineIdx = CmdLineStr.Find(UserCmdLineArgs, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
94 Если (CmdLineIdx != INDEX_NONE)
97   Объявляет — const TCHAR* Str = CmdLine + CmdLineIdx + UserCmdLineArgs.Len();
98   Объявляет — FString UserCmdLineStr = FParse::Token(Str, 0).TrimStartAndEnd();
99   Если (!UserCmdLineStr.IsEmpty())
101     Записывает в PendingInvite.CommandLineArgs значение UserCmdLineStr
```

<a id="sym-557686"></a>

## FOnlineSessionTencentRail::TickPendingInvites

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 106 · function

```
void FOnlineSessionTencentRail::TickPendingInvites(float DeltaTime)
```

AST · строки 106–125

```
108 Если (PendingInvite.bValidInvite)
110   Если (OnSessionUserInviteAcceptedDelegates.IsBound())
112     Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
115     Объявляет — FUniqueNetIdRailPtr UserId = StaticCastSharedPtr<const FUniqueNetIdRail>(GetFirstSignedInUser(IdentityInt));
116     Если (UserId.IsValid() && ensure(PendingInvite.InviterUserId.IsValid()))
118       Вызывает QueryAcceptedUserInvitation(UserId.ToSharedRef(), PendingInvite.InviterUserId.ToSharedRef())
121       Записывает в PendingInvite.bValidInvite значение false
```

<a id="sym-557687"></a>

## FOnlineSessionTencentRail::QueryAcceptedUserInvitation

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 127 · function

```
void FOnlineSessionTencentRail::QueryAcceptedUserInvitation(FUniqueNetIdRailRef InLocalUser,FUniqueNetIdRailRef InRemoteUser)
```

AST · строки 127–161

```
129 Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
130 Объявляет — FOnOnlineAsyncTaskRailGetUserInviteComplete CompletionDelegate = FOnOnlineAsyncTaskRailGetUserInviteComplete::CreateLambda([InLocalUser, LocalWeakThis](const FGetUserInviteTaskResult& Result) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { const int32 LocalUserIdx = StrongThis->GetLocalUserIdx(*InLocalUser); if (Result.Error.WasSuccessful() && Result.Metadata.Num() && !Result.Commandline.IsEmpty()) { TSharedRef<FOnlineSessionSearch> SessionSearch = MakeShared<FOnlineSessionSearch>(); StrongThis->ParseSearchResult(SessionSearch, Result); if (SessionSearch->SearchResults.Num()) { StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, SessionSearch->SearchResults[0]); } else { FOnlineSessionSearchResult EmptyResult; StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, EmptyResult); } } else { FOnlineSessionSearchResult EmptyResult; StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, EmptyResult); } } });
158 Объявляет — FOnlineAsyncTaskRailGetUserInvite* NewTask = new FOnlineAsyncTaskRailGetUserInvite(TencentSubsystem, *InRemoteUser, CompletionDelegate);
159 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *NewTask->ToString())
160 Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
```

<a id="sym-557688"></a>

## FOnlineSessionTencentRail::QueryAcceptedUserInvitation::__anon87b3c51b0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 131 · function

```
FOnlineSessionTencentRail::QueryAcceptedUserInvitation::__anon87b3c51b0102(const FGetUserInviteTaskResult& Result)
```

Лямбда AST · строки 131–156

```
130 Захват лямбды — [InLocalUser, LocalWeakThis]
132 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
133 Если (StrongThis.IsValid())
135   Объявляет — const int32 LocalUserIdx = StrongThis->GetLocalUserIdx(*InLocalUser);
136   Если (Result.Error.WasSuccessful() && Result.Metadata.Num() && !Result.Commandline.IsEmpty())
138     Объявляет — TSharedRef<FOnlineSessionSearch> SessionSearch = MakeShared<FOnlineSessionSearch>();
139     Вызывает StrongThis->ParseSearchResult(SessionSearch, Result)
140     Если (SessionSearch->SearchResults.Num())
142       Вызывает StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, SessionSearch->SearchResults[0])
144     Иначе
146       Объявляет — FOnlineSessionSearchResult EmptyResult;
147       Вызывает StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, EmptyResult)
150   Иначе
152     Объявляет — FOnlineSessionSearchResult EmptyResult;
153     Вызывает StrongThis->TriggerOnSessionUserInviteAcceptedDelegates(Result.Error.WasSuccessful(), LocalUserIdx, InLocalUser, EmptyResult)
```

<a id="sym-557689"></a>

## FOnlineSessionTencentRail::CreateSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 163 · function

```
bool FOnlineSessionTencentRail::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 163–248

```
165 Объявляет — uint32 Result = ONLINE_FAIL;
168 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
169 Если (Session == nullptr)
171   Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
172   Если (IdentityInt.IsValid() && IdentityInt->GetLoginStatus(HostingPlayerNum) >= ELoginStatus::UsingLocalProfile)
175     Записывает в Session значение AddNamedSession(SessionName, NewSessionSettings)
176     Вызывает check(Session)
177     Записывает в Session->SessionState значение EOnlineSessionState::Creating
179     Записывает в Session->OwningUserId значение IdentityInt->GetUniquePlayerId(HostingPlayerNum)
180     Записывает в Session->OwningUserName значение IdentityInt->GetPlayerNickname(HostingPlayerNum)
182     Если (Session->OwningUserId.IsValid() && Session->OwningUserId->IsValid())
185       Записывает в Session->NumOpenPrivateConnections значение NewSessionSettings.NumPrivateConnections
186       Записывает в Session->NumOpenPublicConnections значение NewSessionSettings.NumPublicConnections
188       Записывает в Session->HostingPlayerNum значение HostingPlayerNum
191       Записывает в Session->SessionSettings.BuildUniqueId значение GetBuildUniqueId()
194       Если (!NewSessionSettings.bIsLANMatch)
196         Записывает в Result значение CreateInternetSession(HostingPlayerNum, Session)
198       Иначе
203     Иначе
205       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': invalid user (%d)."), *SessionName.ToString(), HostingPlayerNum)
208     Если (Result != ONLINE_IO_PENDING)
211       Записывает в Session->SessionState значение EOnlineSessionState::Pending
213       Если (Result != ONLINE_SUCCESS)
216         Вызывает RemoveNamedSession(SessionName)
218       Иначе
220         Вызывает RegisterLocalPlayers(Session)
224   Иначе
226     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': user not logged in (%d)."), *SessionName.ToString(), HostingPlayerNum)
229 Иначе
231   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
234 Если (Result != ONLINE_IO_PENDING)
236   Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
237   Вызывает TencentSubsystem->ExecuteNextTick([LocalWeakThis, SessionName, Result]() { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { StrongThis->TriggerOnCreateSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false); } })
247 Возвращает (Result == ONLINE_IO_PENDING) || (Result == ONLINE_SUCCESS)
```

<a id="sym-557690"></a>

## FOnlineSessionTencentRail::CreateSession::__anon87b3c51b0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 238 · function

```
FOnlineSessionTencentRail::CreateSession::__anon87b3c51b0202()
```

Лямбда AST · строки 238–244

```
237 Захват лямбды — [LocalWeakThis, SessionName, Result]
239 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
240 Если (StrongThis.IsValid())
242   Вызывает StrongThis->TriggerOnCreateSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
```

<a id="sym-557691"></a>

## FOnlineSessionTencentRail::CreateSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 250 · function

```
bool FOnlineSessionTencentRail::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 250–253

```
252 Возвращает CreateSession(GetLocalUserIdx(HostingPlayerId), SessionName, NewSessionSettings)
```

<a id="sym-557692"></a>

## FOnlineSessionTencentRail::CreateInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 255 · function

```
uint32 FOnlineSessionTencentRail::CreateInternetSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

AST · строки 255–282

```
257 Вызывает check(Session && !Session->SessionInfo.IsValid())
258 Объявляет — TSharedRef<FOnlineSessionInfoTencent> SessionInfo = MakeShared<FOnlineSessionInfoTencent>();
259 Вызывает SessionInfo->Init()
260 Записывает в Session->SessionInfo значение SessionInfo
262 Если (Session->SessionSettings.bUsesPresence)
265   Объявляет — FName SessionName = Session->SessionName;
266   Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
267   Вызывает UpdateSessionMetadata(*Session, FOnUpdateSessionMetadataComplete::CreateLambda([SessionName, LocalWeakThis](const FOnlineError& Error) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { StrongThis->OnCreateInternetSessionComplete(SessionName, Error); } }))
276   Возвращает SessionInfo->IsValid() ? ONLINE_IO_PENDING : ONLINE_FAIL
278 Иначе
280   Возвращает SessionInfo->IsValid() ? ONLINE_SUCCESS : ONLINE_FAIL
```

<a id="sym-557693"></a>

## FOnlineSessionTencentRail::CreateInternetSession::__anon87b3c51b0302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 268 · function

```
FOnlineSessionTencentRail::CreateInternetSession::__anon87b3c51b0302(const FOnlineError& Error)
```

Лямбда AST · строки 268–274

```
267 Захват лямбды — [SessionName, LocalWeakThis]
269 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
270 Если (StrongThis.IsValid())
272   Вызывает StrongThis->OnCreateInternetSessionComplete(SessionName, Error)
```

<a id="sym-557694"></a>

## FOnlineSessionTencentRail::OnCreateInternetSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 284 · function

```
void FOnlineSessionTencentRail::OnCreateInternetSessionComplete(FName SessionName,const FOnlineError & Error)
```

AST · строки 284–307

```
286 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CreateSession %s: %s"), *SessionName.ToString(), *Error.ToLogString())
287 Объявляет — bool bWasSuccessful = Error.WasSuccessful();
288 Объявляет — FNamedOnlineSession* NamedSession = GetNamedSession(SessionName);
289 Если (NamedSession)
291   Если (Error.WasSuccessful())
293     Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
295   Иначе
297     Вызывает RemoveNamedSession(SessionName)
300 Иначе
302   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find session during creation = %s"), *SessionName.ToString())
303   Записывает в bWasSuccessful значение false
306 Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-557695"></a>

## FOnlineSessionTencentRail::StartSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 309 · function

```
bool FOnlineSessionTencentRail::StartSession(FName SessionName)
```

AST · строки 309–348

```
311 Объявляет — uint32 Result = ONLINE_FAIL;
313 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
314 Если (Session)
317   Если (Session->SessionState == EOnlineSessionState::Pending || Session->SessionState == EOnlineSessionState::Ended)
320     Если (!Session->SessionSettings.bIsLANMatch)
322       Записывает в Result значение StartInternetSession(Session)
324     Иначе
329   Иначе
331     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
336 Иначе
338   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online game for session (%s) that hasn't been created"), *SessionName.ToString())
341 Если (Result != ONLINE_IO_PENDING)
344   Вызывает TriggerOnStartSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
347 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-557696"></a>

## FOnlineSessionTencentRail::StartInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 350 · function

```
uint32 FOnlineSessionTencentRail::StartInternetSession(FNamedOnlineSession * Session)
```

AST · строки 350–354

```
352 Записывает в Session->SessionState значение EOnlineSessionState::InProgress
353 Возвращает ONLINE_SUCCESS
```

<a id="sym-557697"></a>

## FOnlineSessionTencentRail::UpdateSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 356 · function

```
bool FOnlineSessionTencentRail::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST · строки 356–415

```
358 Объявляет — int32 Result = ONLINE_FAIL;
361 Объявляет — FNamedOnlineSessionTencent* Session = GetNamedSessionTencent(SessionName);
362 Если (Session)
364   Если (!Session->SessionSettings.bIsLANMatch)
366     Объявляет — TSharedPtr<FOnlineSessionInfoTencent> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoTencent>(Session->SessionInfo);
368     Записывает в Session->SessionSettings значение UpdatedSessionSettings
370     Если (bShouldRefreshOnlineData)
374       Если (Session->SessionSettings.bUsesPresence)
376         Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
377         Вызывает UpdateSessionMetadata(*Session, FOnUpdateSessionMetadataComplete::CreateLambda([SessionName, LocalWeakThis](const FOnlineError& Error) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { StrongThis->OnUpdateSessionComplete(SessionName, Error); } }))
385         Записывает в Result значение ONLINE_IO_PENDING
387       Иначе
389         Записывает в Result значение ONLINE_SUCCESS
392     Иначе
394       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("UpdateInternetSession complete, skipping online refresh."))
395       Записывает в Result значение ONLINE_SUCCESS
398   Иначе
400     Записывает в Session->SessionSettings значение UpdatedSessionSettings
401     Записывает в Result значение ONLINE_SUCCESS
404 Иначе
406   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session (%s) found for update!"), *SessionName.ToString())
409 Если (Result != ONLINE_IO_PENDING)
411   Вызывает TriggerOnUpdateSessionCompleteDelegates(SessionName, Result == ONLINE_SUCCESS)
414 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-557698"></a>

## FOnlineSessionTencentRail::UpdateSession::__anon87b3c51b0402

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 378 · function

```
FOnlineSessionTencentRail::UpdateSession::__anon87b3c51b0402(const FOnlineError& Error)
```

Лямбда AST · строки 378–384

```
377 Захват лямбды — [SessionName, LocalWeakThis]
379 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
380 Если (StrongThis.IsValid())
382   Вызывает StrongThis->OnUpdateSessionComplete(SessionName, Error)
```

<a id="sym-557699"></a>

## FOnlineSessionTencentRail::OnUpdateSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 417 · function

```
void FOnlineSessionTencentRail::OnUpdateSessionComplete(FName SessionName,const FOnlineError & Error)
```

AST · строки 417–430

```
419 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("UpdateSession %s: %s"), *SessionName.ToString(), *Error.ToLogString())
421 Объявляет — bool bWasSuccessful = Error.WasSuccessful();
422 Объявляет — FNamedOnlineSession* NamedSession = GetNamedSession(SessionName);
423 Если (!NamedSession)
425   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find session during update = %s"), *SessionName.ToString())
426   Записывает в bWasSuccessful значение false
429 Вызывает TriggerOnUpdateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-557700"></a>

## FOnlineSessionTencentRail::EndSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 432 · function

```
bool FOnlineSessionTencentRail::EndSession(FName SessionName)
```

AST · строки 432–476

```
434 Объявляет — uint32 Result = ONLINE_FAIL;
437 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
438 Если (Session)
441   Если (Session->SessionState == EOnlineSessionState::InProgress)
443     Если (!Session->SessionSettings.bIsLANMatch)
445       Записывает в Result значение EndInternetSession(Session)
447     Иначе
452   Иначе
454     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
459 Иначе
461   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end an online game for session (%s) that hasn't been created"), *SessionName.ToString())
465 Если (Result != ONLINE_IO_PENDING)
467   Если (Session)
469     Записывает в Session->SessionState значение EOnlineSessionState::Ended
472   Вызывает TriggerOnEndSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
475 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-557701"></a>

## FOnlineSessionTencentRail::EndInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 478 · function

```
uint32 FOnlineSessionTencentRail::EndInternetSession(FNamedOnlineSession * Session)
```

AST · строки 478–487

```
480 Объявляет — uint32 Result = ONLINE_SUCCESS;
483 Вызывает check(Session && Session->SessionState == EOnlineSessionState::InProgress)
485 Записывает в Session->SessionState значение EOnlineSessionState::Ended
486 Возвращает Result
```

<a id="sym-557702"></a>

## FOnlineSessionTencentRail::DestroySession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 489 · function

```
bool FOnlineSessionTencentRail::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 489–536

```
491 Объявляет — uint32 Result = ONLINE_FAIL;
494 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
495 Если (Session)
497   Если (Session->SessionState != EOnlineSessionState::Destroying)
499     Если (!Session->SessionSettings.bIsLANMatch)
501       Если (Session->SessionState == EOnlineSessionState::InProgress)
504         Записывает в Result значение EndInternetSession(Session)
507       Записывает в Result значение DestroyInternetSession(Session, CompletionDelegate)
509     Иначе
514     Если (Result != ONLINE_IO_PENDING)
517       Вызывает RemoveNamedSession(Session->SessionName)
518       Вызывает CompletionDelegate.ExecuteIfBound(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
519       Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
522   Иначе
525     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Already in process of destroying session (%s)"), *SessionName.ToString())
528 Иначе
530   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't destroy a null online session (%s)"), *SessionName.ToString())
531   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
532   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, false)
535 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-557703"></a>

## FOnlineSessionTencentRail::DestroyInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 538 · function

```
uint32 FOnlineSessionTencentRail::DestroyInternetSession(FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 538–569

```
540 Объявляет — uint32 Result = ONLINE_SUCCESS;
541 Записывает в Session->SessionState значение EOnlineSessionState::Destroying
543 Если (Session->SessionSettings.bUsesPresence)
545   Объявляет — const FName SessionName = Session->SessionName;
548   Объявляет — FOnlineAsyncTaskRailSetInviteCommandline* NewCmdLineTask = new FOnlineAsyncTaskRailSetInviteCommandline(TencentSubsystem, FString(), FOnOnlineAsyncTaskRailSetInviteCommandlineComplete());
549   Вызывает TencentSubsystem->QueueAsyncTask(NewCmdLineTask)
552   Объявляет — FMetadataPropertiesRail EmptySessionMetadata;
553   Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
554   Объявляет — FOnlineAsyncTaskRailSetUserMetadata* NewMetadataTask = new FOnlineAsyncTaskRailSetSessionMetadata(TencentSubsystem, EmptySessionMetadata, FOnOnlineAsyncTaskRailSetUserMetadataComplete::CreateLambda([SessionName, LocalWeakThis, CompletionDelegate](const FSetUserMetadataTaskResult& Result) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { // The session info is no longer needed StrongThis->RemoveNamedSession(SessionName); CompletionDelegate.ExecuteIfBound(SessionName, Result.Error.WasSuccessful()); StrongThis->TriggerOnDestroySessionCompleteDelegates(SessionName, Result.Error.WasSuccessful()); } }));
565   Вызывает TencentSubsystem->QueueAsyncTask(NewMetadataTask)
566   Записывает в Result значение ONLINE_IO_PENDING
568 Возвращает Result
```

<a id="sym-557704"></a>

## FOnlineSessionTencentRail::DestroyInternetSession::__anon87b3c51b0502

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 555 · function

```
FOnlineSessionTencentRail::DestroyInternetSession::__anon87b3c51b0502(const FSetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 555–564

```
554 Захват лямбды — [SessionName, LocalWeakThis, CompletionDelegate]
556 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
557 Если (StrongThis.IsValid())
560   Вызывает StrongThis->RemoveNamedSession(SessionName)
561   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, Result.Error.WasSuccessful())
562   Вызывает StrongThis->TriggerOnDestroySessionCompleteDelegates(SessionName, Result.Error.WasSuccessful())
```

<a id="sym-557705"></a>

## FOnlineSessionTencentRail::JoinSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 571 · function

```
bool FOnlineSessionTencentRail::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 571–628

```
573 Объявляет — uint32 Return = ONLINE_FAIL;
574 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
576 Если (Session == nullptr)
579   Записывает в Session значение AddNamedSession(SessionName, DesiredSession.Session)
580   Записывает в Session->HostingPlayerNum значение PlayerNum
583   Если (!Session->SessionSettings.bIsLANMatch)
585     Если (DesiredSession.Session.SessionInfo.IsValid())
587       Объявляет — TSharedPtr<const FOnlineSessionInfoTencent> SearchSessionInfo = StaticCastSharedPtr<const FOnlineSessionInfoTencent>(DesiredSession.Session.SessionInfo);
589       Объявляет — FOnlineSessionInfoTencent* NewSessionInfo = new FOnlineSessionInfoTencent(SearchSessionInfo->SessionId);
590       Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
591       Записывает в Return значение JoinInternetSession(PlayerNum, Session, &DesiredSession.Session)
593     Иначе
595       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info on search result"), *SessionName.ToString())
598   Иначе
603   Если (Return != ONLINE_IO_PENDING)
605     Если (Return != ONLINE_SUCCESS)
608       Вызывает RemoveNamedSession(SessionName)
610     Иначе
612       Вызывает RegisterLocalPlayers(Session)
616 Иначе
618   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) already exists, can't join twice"), *SessionName.ToString())
621 Если (Return != ONLINE_IO_PENDING)
624   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, Return == ONLINE_SUCCESS ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
627 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-557706"></a>

## FOnlineSessionTencentRail::JoinSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 630 · function

```
bool FOnlineSessionTencentRail::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 630–633

```
632 Возвращает JoinSession(GetLocalUserIdx(PlayerId), SessionName, DesiredSession)
```

<a id="sym-557707"></a>

## FOnlineSessionTencentRail::JoinInternetSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 635 · function

```
uint32 FOnlineSessionTencentRail::JoinInternetSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 635–691

```
637 Объявляет — uint32 Result = ONLINE_FAIL;
638 Если (Session->SessionInfo.IsValid())
640   Объявляет — TSharedPtr<FOnlineSessionInfoTencent> TencentSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoTencent>(Session->SessionInfo);
641   Если (TencentSessionInfo->SessionId.IsValid())
643     Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
644     Если (IdentityInt.IsValid())
646       Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(PlayerNum);
647       Если (UniqueId.IsValid() && UniqueId->IsValid())
649         Если (Session->SessionSettings.bUsesPresence)
651           Объявляет — FName SessionName = Session->SessionName;
652           Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
653           Вызывает UpdateSessionMetadata(*Session, FOnUpdateSessionMetadataComplete::CreateLambda([SessionName, LocalWeakThis](const FOnlineError& Error) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { StrongThis->OnJoinInternetSessionComplete(SessionName, Error); } }))
661           Записывает в Result значение ONLINE_IO_PENDING
663         Иначе
665           Записывает в Session->SessionState значение EOnlineSessionState::Pending
666           Вызывает RegisterLocalPlayers(Session)
667           Записывает в Result значение ONLINE_SUCCESS
670       Иначе
672         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) invalid user id (%d)"), *Session->SessionName.ToString(), PlayerNum)
675     Иначе
677       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No identity interface trying to join session (%s)"), *Session->SessionName.ToString())
680   Иначе
682     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) has invalid session id"), *Session->SessionName.ToString())
685 Иначе
687   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) has invalid session info"), *Session->SessionName.ToString())
690 Возвращает Result
```

<a id="sym-557708"></a>

## FOnlineSessionTencentRail::JoinInternetSession::__anon87b3c51b0602

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 654 · function

```
FOnlineSessionTencentRail::JoinInternetSession::__anon87b3c51b0602(const FOnlineError& Error)
```

Лямбда AST · строки 654–660

```
653 Захват лямбды — [SessionName, LocalWeakThis]
655 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
656 Если (StrongThis.IsValid())
658   Вызывает StrongThis->OnJoinInternetSessionComplete(SessionName, Error)
```

<a id="sym-557709"></a>

## FOnlineSessionTencentRail::OnJoinInternetSessionComplete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 693 · function

```
void FOnlineSessionTencentRail::OnJoinInternetSessionComplete(FName SessionName,const FOnlineError & Error)
```

AST · строки 693–716

```
695 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("JoinSession %s: %s"), *SessionName.ToString(), *Error.ToLogString())
696 Объявляет — bool bWasSuccessful = Error.WasSuccessful();
697 Объявляет — FNamedOnlineSession* NamedSession = GetNamedSession(SessionName);
698 Если (NamedSession)
700   Если (Error.WasSuccessful())
702     Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
704   Иначе
706     Вызывает RemoveNamedSession(SessionName)
709 Иначе
711   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find session during join = %s"), *SessionName.ToString())
712   Записывает в bWasSuccessful значение false
715 Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-557710"></a>

## FOnlineSessionTencentRail::RegisterPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 718 · function

```
bool FOnlineSessionTencentRail::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 718–723

```
720 Объявляет — TArray< FUniqueNetIdRef > Players;
721 Вызывает Players.Add(FUniqueNetIdRail::Create(PlayerId))
722 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-557711"></a>

## FOnlineSessionTencentRail::RegisterPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 725 · function

```
bool FOnlineSessionTencentRail::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 725–782

```
727 Объявляет — bool bSuccess = false;
729 Объявляет — FNamedOnlineSessionTencent* Session = GetNamedSessionTencent(SessionName);
730 Если (Session)
732   Если (Session->SessionInfo.IsValid())
734     Объявляет — TArray<FReportPlayedWithUser> ReportedUsers;
735     Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Players.Num(); PlayerIdx++)
737       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
739       Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
740       Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
742         Вызывает Session->RegisteredPlayers.Add(PlayerId)
743         Если (GetLocalUserIdx(*PlayerId) == INDEX_NONE)
746           Вызывает ReportedUsers.Emplace(PlayerId, FApp::GetProjectName())
749       Иначе
752         Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *PlayerId->ToDebugString(), *SessionName.ToString())
756     Если (ReportedUsers.Num() > 0)
758       Объявляет — FOnlineAsyncTaskRailReportPlayedWithUsers* NewTask = new FOnlineAsyncTaskRailReportPlayedWithUsers(TencentSubsystem, ReportedUsers, FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete::CreateLambda([](const FReportPlayedWithUsersTaskResult& Result) { if (!Result.Error.WasSuccessful()) { UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to report player: %s"), *Result.Error.ToLogString()); } }));
765       Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
768     Записывает в bSuccess значение true
770   Иначе
772     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to join for session (%s)"), *SessionName.ToString())
775 Иначе
777   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
780 Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
781 Возвращает bSuccess
```

<a id="sym-557712"></a>

## FOnlineSessionTencentRail::RegisterPlayers::__anon87b3c51b0702

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 759 · function

```
FOnlineSessionTencentRail::RegisterPlayers::__anon87b3c51b0702(const FReportPlayedWithUsersTaskResult& Result)
```

Лямбда AST · строки 759–764

```
758 Захват лямбды — []
760 Если (!Result.Error.WasSuccessful())
762   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to report player: %s"), *Result.Error.ToLogString())
```

<a id="sym-557713"></a>

## FOnlineSessionTencentRail::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 784 · function

```
void FOnlineSessionTencentRail::RegisterLocalPlayers(FNamedOnlineSession * Session)
```

AST · строки 784–807

```
786 Если (!TencentSubsystem->IsDedicated())
788   Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
789   Если (IdentityInt.IsValid())
791     Объявляет — TArray<FUniqueNetIdRef > PlayersToRegister;
792     Цикл — for (int32 Index = 0; Index < MAX_LOCAL_PLAYERS; Index++)
794       Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(Index);
795       Если (UserId.IsValid())
797         Вызывает PlayersToRegister.Add(UserId.ToSharedRef())
801     Если (PlayersToRegister.Num())
803       Вызывает RegisterPlayers(Session->SessionName, PlayersToRegister, false)
```

<a id="sym-557714"></a>

## FOnlineSessionTencentRail::UnregisterPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 809 · function

```
bool FOnlineSessionTencentRail::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 809–814

```
811 Объявляет — TArray< FUniqueNetIdRef > Players;
812 Вызывает Players.Add(FUniqueNetIdRail::Create(PlayerId))
813 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-557715"></a>

## FOnlineSessionTencentRail::UnregisterPlayers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 816 · function

```
bool FOnlineSessionTencentRail::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 816–855

```
818 Объявляет — bool bSuccess = false;
820 Объявляет — FNamedOnlineSessionTencent* Session = GetNamedSessionTencent(SessionName);
821 Если (Session)
823   Если (Session->SessionInfo.IsValid())
825     Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Players.Num(); PlayerIdx++)
827       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
829       Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
830       Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
831       Если (RegistrantIndex != INDEX_NONE)
833         Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
835       Иначе
837         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Player %s is not part of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
841     Записывает в bSuccess значение true
843   Иначе
845     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to leave for session (%s)"), *SessionName.ToString())
848 Иначе
850   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
853 Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
854 Возвращает bSuccess
```

<a id="sym-557716"></a>

## FOnlineSessionTencentRail::OwnsSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 857 · function

```
bool FOnlineSessionTencentRail::OwnsSession(FNamedOnlineSession * Session) const
```

AST · строки 857–872

```
859 Объявляет — bool bOwnsSession = false;
861 Если (Session)
863   Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
864   Если (IdentityInt.IsValid())
866     Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(Session->HostingPlayerNum);
867     Записывает в bOwnsSession значение (UserId.IsValid() && (*UserId == *Session->OwningUserId)) ? true : false
871 Возвращает bOwnsSession
```

<a id="sym-557717"></a>

## FOnlineSessionTencentRail::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 874 · function

```
void FOnlineSessionTencentRail::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, EOnJoinSessionCompleteResult::Success. Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает Delegate.ExecuteIfBound(PlayerId, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-557718"></a>

## FOnlineSessionTencentRail::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 879 · function

```
void FOnlineSessionTencentRail::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, true. Сам вызов записан как отдельная инструкция.

AST · строки 879–882

```
881 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-557719"></a>

## FOnlineSessionTencentRail::DumpSessionState

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 884 · function

```
void FOnlineSessionTencentRail::DumpSessionState()
```

AST · строки 884–892

```
886 Вызывает FOnlineSessionTencent::DumpSessionState()
887 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Current Known Session Keys:"))
888 Перебор — for (const FString& CurrentKey : CurrentSessionPresenceKeys)
890   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("- %s"), *CurrentKey)
```

<a id="sym-557720"></a>

## FOnlineSessionTencentRail::UpdateSessionMetadata

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 894 · function

```
void FOnlineSessionTencentRail::UpdateSessionMetadata(const FNamedOnlineSession & InNamedSession,const FOnUpdateSessionMetadataComplete & InCompletionDelegate)
```

AST · строки 894–994

```
897 Объявляет — const bool bIsPresenceSession = InNamedSession.SessionSettings.bUsesPresence;
899 Объявляет — const bool bAllowInvites = InNamedSession.SessionSettings.bAllowInvites;
901 Объявляет — FMetadataPropertiesRail NewSessionMetadata;
902 Если (InNamedSession.SessionInfo.IsValid() && InNamedSession.SessionInfo->IsValid())
904   Объявляет — const FOnlineSessionSettings& SessionSettings = InNamedSession.SessionSettings;
905   Объявляет — TSharedPtr<const FOnlineSessionInfo> SessionInfo = InNamedSession.SessionInfo;
907   Вызывает NewSessionMetadata.Add(RAIL_SESSION_ID_KEY, FVariantData(InNamedSession.SessionInfo->GetSessionId().ToString()))
908   Вызывает NewSessionMetadata.Add(RAIL_SESSION_OWNING_USER_ID_KEY, FVariantData(InNamedSession.OwningUserId->ToString()))
910   Объявляет — int32 NumBits = 0;
911   Объявляет — uint32 SessionBits = 0;
912   Обновляет SessionBits операцией |= с SessionSettings.bShouldAdvertise ? (1 << NumBits) : 0
912   Операция — NumBits++
913   Обновляет SessionBits операцией |= с SessionSettings.bAllowJoinInProgress ? (1 << NumBits) : 0
913   Операция — NumBits++
914   Обновляет SessionBits операцией |= с SessionSettings.bAllowInvites ? (1 << NumBits) : 0
914   Операция — NumBits++
915   Обновляет SessionBits операцией |= с SessionSettings.bAllowJoinViaPresence ? (1 << NumBits) : 0
915   Операция — NumBits++
916   Обновляет SessionBits операцией |= с SessionSettings.bAllowJoinViaPresenceFriendsOnly ? (1 << NumBits) : 0
916   Операция — NumBits++
918   Вызывает NewSessionMetadata.Add(RAIL_SESSION_SESSIONBITS_KEY, FVariantData(SessionBits))
919   Вызывает NewSessionMetadata.Add(RAIL_SESSION_BUILDUNIQUEID_KEY, FVariantData(SessionSettings.BuildUniqueId))
921   Перебор — for (const TPair<FName, FOnlineSessionSetting>& Pair : SessionSettings.Settings)
923     Если ((Pair.Value.AdvertisementType == EOnlineDataAdvertisementType::Type::ViaOnlineService) || (Pair.Value.AdvertisementType == EOnlineDataAdvertisementType::Type::ViaOnlineServiceAndPing))
926       Вызывает NewSessionMetadata.Add(Pair.Key.ToString(), Pair.Value.Data)
930   Перебор — for (const TPair<FString, FVariantData>& Pair : NewSessionMetadata)
932     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Session Presence Data: [%s] %s"), *Pair.Key, *Pair.Value.ToString())
935 Иначе
937   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Clearing session presence keys, session not advertised"))
940 Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
941 Объявляет — FOnlineAsyncTaskRailSetSessionMetadata* NewPresenceTask = new FOnlineAsyncTaskRailSetSessionMetadata(TencentSubsystem, NewSessionMetadata, FOnOnlineAsyncTaskRailSetUserMetadataComplete::CreateLambda([LocalWeakThis, bIsPresenceSession, bAllowInvites, InCompletionDelegate](const FSetUserMetadataTaskResult& Result) { bool bSecondTaskTriggered = false; UE_LOG_ONLINE_SESSION(Verbose, TEXT("UpdateSessionMetadata [Presence] %s"), *Result.Error.ToLogString()); if (Result.Error.WasSuccessful()) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { // Update the invite command line with the new array of active keys FString InviteCmdLine; if (bAllowInvites) { InviteCmdLine = FString::Join(StrongThis->CurrentSessionPresenceKeys, RAIL_METADATA_KEY_SEPARATOR); } FOnlineAsyncTaskRailSetInviteCommandline* NewCmdlineTask = new FOnlineAsyncTaskRailSetInviteCommandline(StrongThis->TencentSubsystem, InviteCmdLine, FOnOnlineAsyncTaskRailSetInviteCommandlineComplete::CreateLambda([LocalWeakThis, bIsPresenceSession, InCompletionDelegate](const FSetUserMetadataTaskResult& Result) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("UpdateSessionMetadata [CmdLine] %s"), *Result.Error.ToLogString()); if (Result.Error.WasSuccessful()) { if (bIsPresenceSession) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { FOnlinePresenceTencentPtr PresenceInt = StaticCastSharedPtr<FOnlinePresenceTencent>(StrongThis->TencentSubsystem->GetPresenceInterface()); if (PresenceInt.IsValid()) { // Update presence now that session data has changed PresenceInt->UpdatePresenceFromSessionData(); } } } } // Always trigger that UpdateMetadata is complete InCompletionDelegate.ExecuteIfBound(Result.Error); })); StrongThis->TencentSubsystem->QueueAsyncTask(NewCmdlineTask); bSecondTaskTriggered = true; } } if (!bSecondTaskTriggered) { // Always trigger that UpdateMetadata is complete InCompletionDelegate.ExecuteIfBound(Result.Error); } }));
993 Вызывает TencentSubsystem->QueueAsyncTask(NewPresenceTask)
```

<a id="sym-557721"></a>

## FOnlineSessionTencentRail::UpdateSessionMetadata::__anon87b3c51b0802

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 942 · function

```
FOnlineSessionTencentRail::UpdateSessionMetadata::__anon87b3c51b0802(const FSetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 942–991

```
941 Захват лямбды — [LocalWeakThis, bIsPresenceSession, bAllowInvites, InCompletionDelegate]
943 Объявляет — bool bSecondTaskTriggered = false;
944 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("UpdateSessionMetadata [Presence] %s"), *Result.Error.ToLogString())
945 Если (Result.Error.WasSuccessful())
947   Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
948   Если (StrongThis.IsValid())
951     Объявляет — FString InviteCmdLine;
952     Если (bAllowInvites)
954       Записывает в InviteCmdLine значение FString::Join(StrongThis->CurrentSessionPresenceKeys, RAIL_METADATA_KEY_SEPARATOR)
957     Объявляет — FOnlineAsyncTaskRailSetInviteCommandline* NewCmdlineTask = new FOnlineAsyncTaskRailSetInviteCommandline(StrongThis->TencentSubsystem, InviteCmdLine, FOnOnlineAsyncTaskRailSetInviteCommandlineComplete::CreateLambda([LocalWeakThis, bIsPresenceSession, InCompletionDelegate](const FSetUserMetadataTaskResult& Result) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("UpdateSessionMetadata [CmdLine] %s"), *Result.Error.ToLogString()); if (Result.Error.WasSuccessful()) { if (bIsPresenceSession) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { FOnlinePresenceTencentPtr PresenceInt = StaticCastSharedPtr<FOnlinePresenceTencent>(StrongThis->TencentSubsystem->GetPresenceInterface()); if (PresenceInt.IsValid()) { // Update presence now that session data has changed PresenceInt->UpdatePresenceFromSessionData(); } } } } // Always trigger that UpdateMetadata is complete InCompletionDelegate.ExecuteIfBound(Result.Error); }));
981     Вызывает StrongThis->TencentSubsystem->QueueAsyncTask(NewCmdlineTask)
982     Записывает в bSecondTaskTriggered значение true
986 Если (!bSecondTaskTriggered)
989   Вызывает InCompletionDelegate.ExecuteIfBound(Result.Error)
```

<a id="sym-557722"></a>

## FOnlineSessionTencentRail::UpdateSessionMetadata::__anon87b3c51b0802::__anon87b3c51b0902

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 958 · function

```
FOnlineSessionTencentRail::UpdateSessionMetadata::__anon87b3c51b0802::__anon87b3c51b0902(const FSetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 958–979

```
957 Захват лямбды — [LocalWeakThis, bIsPresenceSession, InCompletionDelegate]
959 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("UpdateSessionMetadata [CmdLine] %s"), *Result.Error.ToLogString())
960 Если (Result.Error.WasSuccessful())
962   Если (bIsPresenceSession)
964     Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
965     Если (StrongThis.IsValid())
967       Объявляет — FOnlinePresenceTencentPtr PresenceInt = StaticCastSharedPtr<FOnlinePresenceTencent>(StrongThis->TencentSubsystem->GetPresenceInterface());
968       Если (PresenceInt.IsValid())
971         Вызывает PresenceInt->UpdatePresenceFromSessionData()
978 Вызывает InCompletionDelegate.ExecuteIfBound(Result.Error)
```

<a id="sym-557723"></a>

## FOnlineSessionTencentRail::ParseSearchResult

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 996 · function

```
void FOnlineSessionTencentRail::ParseSearchResult(TSharedPtr<FOnlineSessionSearch> InSearch,const FGetUserInviteTaskResult & InResult)
```

AST · строки 996–1094

```
998 Объявляет — FOnlineSessionSearchResult* NewSearchResult = new (InSearch->SearchResults) FOnlineSessionSearchResult();
999 Объявляет — FOnlineSessionInfoTencent* SessionInfo = new FOnlineSessionInfoTencent();
1000 Записывает в NewSearchResult->Session.SessionInfo значение MakeShareable(SessionInfo)
1003 Записывает в NewSearchResult->Session.SessionSettings значение *InSearch->GetDefaultSessionSettings()
1005 Объявляет — const FVariantData* SessionId = InResult.Metadata.Find(RAIL_SESSION_ID_KEY);
1006 Объявляет — const FVariantData* OwningUserUniqueId = InResult.Metadata.Find(RAIL_SESSION_OWNING_USER_ID_KEY);
1007 Объявляет — const FVariantData* SessionBitsData = InResult.Metadata.Find(RAIL_SESSION_SESSIONBITS_KEY);
1008 Объявляет — const FVariantData* RemoteBuildUniqueId = InResult.Metadata.Find(RAIL_SESSION_BUILDUNIQUEID_KEY);
1010 Если (SessionId && OwningUserUniqueId && SessionBitsData && RemoteBuildUniqueId)
1012   Объявляет — FOnlineSessionSettings& SessionSettings = NewSearchResult->Session.SessionSettings;
1013   Записывает в SessionSettings.bUsesPresence значение true
1015   Если (SessionId->GetType() == EOnlineKeyValuePairDataType::String)
1017     Объявляет — FString SessionIdStr;
1018     Вызывает SessionId->GetValue(SessionIdStr)
1019     Записывает в SessionInfo->SessionId значение FUniqueNetIdString::Create(SessionIdStr, TENCENT_SUBSYSTEM)
1022   Если (OwningUserUniqueId->GetType() == EOnlineKeyValuePairDataType::String)
1024     Объявляет — FString OwningUserUniqueIdStr;
1025     Вызывает OwningUserUniqueId->GetValue(OwningUserUniqueIdStr)
1026     Записывает в NewSearchResult->Session.OwningUserId значение FUniqueNetIdRail::Create(OwningUserUniqueIdStr)
1029   Если (SessionBitsData->GetType() == EOnlineKeyValuePairDataType::UInt32)
1031     Объявляет — uint32 SessionBits;
1032     Вызывает SessionBitsData->GetValue(SessionBits)
1034     Объявляет — int32 NumBits = 0;
1035     Записывает в SessionSettings.bShouldAdvertise значение !!(SessionBits & (1 << NumBits))
1035     Операция — NumBits++
1036     Записывает в SessionSettings.bAllowJoinInProgress значение !!(SessionBits & (1 << NumBits))
1036     Операция — NumBits++
1037     Записывает в SessionSettings.bAllowInvites значение !!(SessionBits & (1 << NumBits))
1037     Операция — NumBits++
1038     Записывает в SessionSettings.bAllowJoinViaPresence значение !!(SessionBits & (1 << NumBits))
1038     Операция — NumBits++
1039     Записывает в SessionSettings.bAllowJoinViaPresenceFriendsOnly значение !!(SessionBits & (1 << NumBits))
1039     Операция — NumBits++
1042   Если (RemoteBuildUniqueId->GetType() == EOnlineKeyValuePairDataType::Int32)
1044     Вызывает RemoteBuildUniqueId->GetValue(SessionSettings.BuildUniqueId)
1047   Объявляет — static FName SessionIdFName(RAIL_SESSION_ID_KEY);
1048   Объявляет — static FName OwningUserIdFName(RAIL_SESSION_OWNING_USER_ID_KEY);
1049   Объявляет — static FName SessionBitsFName(RAIL_SESSION_SESSIONBITS_KEY);
1050   Объявляет — static FName BuildUniqueIdFName(RAIL_SESSION_BUILDUNIQUEID_KEY);
1052   Перебор — for (TPair<FString, FVariantData> Pair : InResult.Metadata)
1054     Объявляет — FName SettingKey(*Pair.Key);
1055     Если (SettingKey != SessionIdFName && SettingKey != OwningUserIdFName && SettingKey != SessionBitsFName && SettingKey != BuildUniqueIdFName)
1060       Объявляет — FOnlineSessionSetting SessionSetting(Pair.Value, EOnlineDataAdvertisementType::ViaOnlineService);
1061       Вызывает SessionSettings.Set(SettingKey, SessionSetting)
1066 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1067   Вызывает DumpSession(&NewSearchResult->Session)
1070 Объявляет — int32 BuildUniqueId = GetBuildUniqueId();
1071 Если (NewSearchResult->Session.SessionSettings.BuildUniqueId == 0 || NewSearchResult->Session.SessionSettings.BuildUniqueId != BuildUniqueId || !SessionInfo->IsValid())
1075   Объявляет — const FString SessionIdStr = SessionInfo->SessionId.IsValid() ? SessionInfo->SessionId->ToString() : TEXT("InvalidSession");
1077   Если (!SessionInfo->SessionId.IsValid())
1079     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Rejecting search result [%s]: invalid session id"), *SessionIdStr)
1082   Если (NewSearchResult->Session.SessionSettings.BuildUniqueId == 0 || NewSearchResult->Session.SessionSettings.BuildUniqueId != BuildUniqueId)
1085     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Rejecting search result [%s]: invalid build id %d != %d"), *SessionIdStr, BuildUniqueId, NewSearchResult->Session.SessionSettings.BuildUniqueId)
1092   Вызывает InSearch->SearchResults.RemoveAtSwap(InSearch->SearchResults.Num() - 1)
```

<a id="sym-557724"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1096 · function

```
bool FOnlineSessionTencentRail::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 1096–1144

```
1098 Объявляет — bool bSuccess = false;
1099 Объявляет — const FUniqueNetIdRail& RailFriendId = (const FUniqueNetIdRail&)Friend;
1101 Если (RailFriendId.IsValid())
1103   Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
1104   Объявляет — FOnOnlineAsyncTaskRailGetUserInviteComplete CompletionDelegate = FOnOnlineAsyncTaskRailGetUserInviteComplete::CreateLambda([LocalUserNum, LocalWeakThis](const FGetUserInviteTaskResult& Result) { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (Result.Error.WasSuccessful() && Result.Metadata.Num() && !Result.Commandline.IsEmpty()) { TSharedRef<FOnlineSessionSearch> SessionSearch = MakeShared<FOnlineSessionSearch>(); StrongThis->ParseSearchResult(SessionSearch, Result); StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, Result.Error.WasSuccessful() && (SessionSearch->SearchResults.Num() > 0), SessionSearch->SearchResults); } else { TArray<FOnlineSessionSearchResult> EmptyResult; StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, EmptyResult); } } });
1123   Объявляет — FOnlineAsyncTaskRailGetUserInvite* NewTask = new FOnlineAsyncTaskRailGetUserInvite(TencentSubsystem, RailFriendId, CompletionDelegate);
1124   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *NewTask->ToString())
1125   Вызывает TencentSubsystem->QueueAsyncTask(NewTask)
1126   Записывает в bSuccess значение true
1129 Если (!bSuccess)
1131   Объявляет — TWeakPtr<FOnlineSessionTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
1132   Вызывает TencentSubsystem->ExecuteNextTick([LocalWeakThis, LocalUserNum, bSuccess]() { FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { TArray<FOnlineSessionSearchResult> EmptyResult; StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bSuccess, EmptyResult); } })
1143 Возвращает bSuccess
```

<a id="sym-557725"></a>

## FOnlineSessionTencentRail::FindFriendSession::__anon87b3c51b0a02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1105 · function

```
FOnlineSessionTencentRail::FindFriendSession::__anon87b3c51b0a02(const FGetUserInviteTaskResult& Result)
```

Лямбда AST · строки 1105–1121

```
1104 Захват лямбды — [LocalUserNum, LocalWeakThis]
1106 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
1107 Если (StrongThis.IsValid())
1109   Если (Result.Error.WasSuccessful() && Result.Metadata.Num() && !Result.Commandline.IsEmpty())
1111     Объявляет — TSharedRef<FOnlineSessionSearch> SessionSearch = MakeShared<FOnlineSessionSearch>();
1112     Вызывает StrongThis->ParseSearchResult(SessionSearch, Result)
1113     Вызывает StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, Result.Error.WasSuccessful() && (SessionSearch->SearchResults.Num() > 0), SessionSearch->SearchResults)
1115   Иначе
1117     Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1118     Вызывает StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, EmptyResult)
```

<a id="sym-557726"></a>

## FOnlineSessionTencentRail::FindFriendSession::__anon87b3c51b0b02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1133 · function

```
FOnlineSessionTencentRail::FindFriendSession::__anon87b3c51b0b02()
```

Лямбда AST · строки 1133–1140

```
1132 Захват лямбды — [LocalWeakThis, LocalUserNum, bSuccess]
1134 Объявляет — FOnlineSessionTencentRailPtr StrongThis = StaticCastSharedPtr<FOnlineSessionTencentRail>(LocalWeakThis.Pin());
1135 Если (StrongThis.IsValid())
1137   Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
1138   Вызывает StrongThis->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bSuccess, EmptyResult)
```

<a id="sym-557727"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1146 · function

```
bool FOnlineSessionTencentRail::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 1146–1149

```
1148 Возвращает FindFriendSession(GetLocalUserIdx(LocalUserId), Friend)
```

<a id="sym-557728"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1151 · function

```
bool FOnlineSessionTencentRail::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1151–1155

```
1154 Возвращает false
```

<a id="sym-557729"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1157 · function

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1157–1162

```
1159 Объявляет — TArray< FUniqueNetIdRef > Friends;
1160 Вызывает Friends.Add(Friend.AsShared())
1161 Возвращает SendSessionInviteToFriends(LocalUserNum, SessionName, Friends)
```

<a id="sym-557730"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1164 · function

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1164–1169

```
1166 Объявляет — TArray< FUniqueNetIdRef > Friends;
1167 Вызывает Friends.Add(Friend.AsShared())
1168 Возвращает SendSessionInviteToFriends(LocalUserId, SessionName, Friends)
```

<a id="sym-557731"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1171 · function

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1171–1184

```
1173 Объявляет — IOnlineIdentityPtr IdentityInt = TencentSubsystem->GetIdentityInterface();
1174 Если (IdentityInt.IsValid())
1176   Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(LocalUserNum);
1177   Если (UserId.IsValid())
1179     Возвращает SendSessionInviteToFriends(*UserId, SessionName, Friends)
1183 Возвращает false
```

<a id="sym-557732"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1186 · function

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1186–1231

```
1188 Если (!SessionName.IsNone() && Friends.Num() > 0)
1190   Объявляет — FUniqueNetIdRailRef UserIdRail = StaticCastSharedRef<const FUniqueNetIdRail>(LocalUserId.AsShared());
1192   Объявляет — TWeakPtr<FOnlineSubsystemTencent, ESPMode::ThreadSafe> LocalWeakSubsystem(TencentSubsystem->AsShared());
1195   Объявляет — FOnlineAsyncTaskRailGetInviteCommandline* OuterTask = new FOnlineAsyncTaskRailGetInviteCommandline(TencentSubsystem, *UserIdRail, FOnOnlineAsyncTaskRailGetInviteCommandLineComplete::CreateLambda([LocalWeakSubsystem, UserIdRail, Friends](const FGetInviteCommandLineTaskResult& OuterResult) { FOnlineSubsystemTencentPtr StrongSubsystem = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakSubsystem.Pin()); if (StrongSubsystem.IsValid()) { if (OuterResult.Error.WasSuccessful()) { FOnlineAsyncTaskRailSendInvite* InnerTask = new FOnlineAsyncTaskRailSendInvite(StrongSubsystem.Get(), OuterResult.Commandline, Friends, FOnOnlineAsyncTaskRailSendInviteComplete::CreateLambda([LocalWeakSubsystem](const FSendInviteTaskResult& InnerResult) { if (InnerResult.Error.WasSuccessful()) { UE_LOG_ONLINE_SESSION(Display, TEXT("Invite sent")); } else { UE_LOG_ONLINE_SESSION(Display, TEXT("Failed to send invite")); } })); StrongSubsystem->QueueAsyncTask(InnerTask); } else { UE_LOG_ONLINE_SESSION(Display, TEXT("Failed to get invite details to send invite")); } } }));
1222   Вызывает TencentSubsystem->QueueAsyncTask(OuterTask)
1223   Возвращает true
1225 Иначе
1227   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Invalid params sending invite Session %s FriendCount: %d"), *SessionName.ToString(), Friends.Num())
1230 Возвращает false
```

<a id="sym-557733"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends::__anon87b3c51b0c02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1196 · function

```
FOnlineSessionTencentRail::SendSessionInviteToFriends::__anon87b3c51b0c02(const FGetInviteCommandLineTaskResult& OuterResult)
```

Лямбда AST · строки 1196–1220

```
1195 Захват лямбды — [LocalWeakSubsystem, UserIdRail, Friends]
1197 Объявляет — FOnlineSubsystemTencentPtr StrongSubsystem = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakSubsystem.Pin());
1198 Если (StrongSubsystem.IsValid())
1200   Если (OuterResult.Error.WasSuccessful())
1202     Объявляет — FOnlineAsyncTaskRailSendInvite* InnerTask = new FOnlineAsyncTaskRailSendInvite(StrongSubsystem.Get(), OuterResult.Commandline, Friends, FOnOnlineAsyncTaskRailSendInviteComplete::CreateLambda([LocalWeakSubsystem](const FSendInviteTaskResult& InnerResult) { if (InnerResult.Error.WasSuccessful()) { UE_LOG_ONLINE_SESSION(Display, TEXT("Invite sent")); } else { UE_LOG_ONLINE_SESSION(Display, TEXT("Failed to send invite")); } }));
1213     Вызывает StrongSubsystem->QueueAsyncTask(InnerTask)
1215   Иначе
1217     Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Failed to get invite details to send invite"))
```

<a id="sym-557734"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriends::__anon87b3c51b0c02::__anon87b3c51b0d02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSessionTencentRail.cpp, строка 1203 · function

```
FOnlineSessionTencentRail::SendSessionInviteToFriends::__anon87b3c51b0c02::__anon87b3c51b0d02(const FSendInviteTaskResult& InnerResult)
```

Лямбда AST · строки 1203–1212

```
1202 Захват лямбды — [LocalWeakSubsystem]
1204 Если (InnerResult.Error.WasSuccessful())
1206   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Invite sent"))
1208 Иначе
1210   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Failed to send invite"))
```

<a id="sym-557735"></a>

## FOnlineStoreTencent::FOnlineStoreTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 10 · function

```
FOnlineStoreTencent::FOnlineStoreTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 10–14

```
11 Инициализирует — : Subsystem(InSubsystem)
13 Вызывает check(Subsystem != nullptr)
```

<a id="sym-557736"></a>

## FOnlineStoreTencent::QueryCategories

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 16 · function

```
void FOnlineStoreTencent::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 16–23

```
19 Вызывает Subsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(false, TEXT("QueryCategories Not Implemented")); })
```

<a id="sym-557737"></a>

## FOnlineStoreTencent::QueryCategories::__anon485d239c0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 20 · function

```
FOnlineStoreTencent::QueryCategories::__anon485d239c0102()
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [Delegate]
21 Вызывает Delegate.ExecuteIfBound(false, TEXT("QueryCategories Not Implemented"))
```

<a id="sym-557738"></a>

## FOnlineStoreTencent::QueryOffersById

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 25 · function

```
void FOnlineStoreTencent::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 25–32

```
27 Объявляет — FOnOnlineAsyncTaskRailRequestAllPurchasableProductsComplete CompletionDelegate;
28 Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineStoreTencent::QueryOffers_Complete, OfferIds, Delegate)
30 Объявляет — FOnlineAsyncTaskRailRequestAllPurchasableProducts* AsyncTask = new FOnlineAsyncTaskRailRequestAllPurchasableProducts(Subsystem, CompletionDelegate);
31 Вызывает Subsystem->QueueAsyncTask(AsyncTask)
```

<a id="sym-557739"></a>

## FOnlineStoreTencent::QueryOffers_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 34 · function

```
void FOnlineStoreTencent::QueryOffers_Complete(const FRequestAllPurchasableProductsTaskResult & Result,const TArray<FUniqueOfferId> RequestedOfferIds,FOnQueryOnlineStoreOffersComplete Delegate)
```

AST · строки 34–48

```
36 Если (Result.Error.WasSuccessful())
38   Перебор — for (const FOnlineStoreOfferRef& Offer : Result.Offers)
40     Вызывает CachedOffers.Emplace(Offer->OfferId, Offer)
43 Иначе
45   Вызывает CachedOffers.Empty()
47 Вызывает Delegate.ExecuteIfBound(Result.Error.WasSuccessful(), RequestedOfferIds, Result.Error.ErrorCode)
```

<a id="sym-557740"></a>

## FOnlineStoreTencent::QueryOffersByFilter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 50 · function

```
void FOnlineStoreTencent::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 50–57

```
53 Вызывает Subsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), TEXT("QueryOffersByFilter Not Implemented")); })
```

<a id="sym-557741"></a>

## FOnlineStoreTencent::QueryOffersByFilter::__anon485d239c0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 54 · function

```
FOnlineStoreTencent::QueryOffersByFilter::__anon485d239c0202()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [Delegate]
55 Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), TEXT("QueryOffersByFilter Not Implemented"))
```

<a id="sym-557742"></a>

## FOnlineStoreTencent::GetCategories

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 59 · function

```
void FOnlineStoreTencent::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–63

```
62 Вызывает OutCategories.Empty()
```

<a id="sym-557743"></a>

## FOnlineStoreTencent::GetOffers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 65 · function

```
void FOnlineStoreTencent::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Передаёт управление CachedOffers.GenerateValueArray с аргументами OutOffers. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает CachedOffers.GenerateValueArray(OutOffers)
```

<a id="sym-557744"></a>

## FOnlineStoreTencent::GetOffer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.cpp, строка 70 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreTencent::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 70–79

```
72 Объявляет — TSharedPtr<FOnlineStoreOffer> Result;
73 Объявляет — const FOnlineStoreOfferRef* const Offer = CachedOffers.Find(OfferId);
74 Если (Offer)
76   Записывает в Result значение *Offer
78 Возвращает Result
```

<a id="sym-557745"></a>

## FOnlineStoreTencent::~FOnlineStoreTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 22 · prototype

```
FOnlineStoreTencent::~FOnlineStoreTencent()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557746"></a>

## FOnlineStoreTencent::QueryCategories

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 25 · prototype

```
void FOnlineStoreTencent::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557736)

Комментарий исходника

```
Begin IOnlineStoreV2
```

<a id="sym-557747"></a>

## FOnlineStoreTencent::GetCategories

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 26 · prototype

```
void FOnlineStoreTencent::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557742)

<a id="sym-557748"></a>

## FOnlineStoreTencent::QueryOffersByFilter

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 27 · prototype

```
void FOnlineStoreTencent::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557740)

<a id="sym-557749"></a>

## FOnlineStoreTencent::QueryOffersById

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 28 · prototype

```
void FOnlineStoreTencent::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557738)

<a id="sym-557750"></a>

## FOnlineStoreTencent::GetOffers

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 29 · prototype

```
void FOnlineStoreTencent::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557743)

<a id="sym-557751"></a>

## FOnlineStoreTencent::GetOffer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 30 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreTencent::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557744)

<a id="sym-557752"></a>

## FOnlineStoreTencent::FOnlineStoreTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 42 · prototype

```
FOnlineStoreTencent::FOnlineStoreTencent()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557753"></a>

## FOnlineStoreTencent::QueryOffers_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineStoreTencent.h, строка 47 · prototype

```
void FOnlineStoreTencent::QueryOffers_Complete(const FRequestAllPurchasableProductsTaskResult & Result,const TArray<FUniqueOfferId> RequestedOfferIds,FOnQueryOnlineStoreOffersComplete Delegate)
```

[Разбор связанной реализации](symbols-0558.md#sym-557739)

<a id="sym-557754"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemTencentModule,OnlineSubsystemTencent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-557755"></a>

## FOnlineFactoryTencent::FOnlineFactoryTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 16 · function

```
FOnlineFactoryTencent::FOnlineFactoryTencent()
```

AST · строки 16–16

```
16 Инициализирует — : bOnlineSubCreateFailed(false)
16 Пустое тело функции.
```

<a id="sym-557756"></a>

## FOnlineFactoryTencent::~FOnlineFactoryTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 17 · function

```
FOnlineFactoryTencent::~FOnlineFactoryTencent()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-557757"></a>

## FOnlineFactoryTencent::CreateSubsystem

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 19 · function

```
IOnlineSubsystemPtr FOnlineFactoryTencent::CreateSubsystem(FName InstanceName)
```

AST · строки 19–53

```
21 Объявляет — FOnlineSubsystemTencentPtr OnlineSub;
22 Если (!bOnlineSubCreateFailed)
24   Записывает в OnlineSub значение MakeShared<FOnlineSubsystemTencent, ESPMode::ThreadSafe>(InstanceName)
25   Если (OnlineSub->IsEnabled())
27     Если (!OnlineSub->Init())
29       Вызывает UE_LOG_ONLINE(Warning, TEXT("Tencent API failed to initialize instance %s!"), *InstanceName.ToString())
30       Вызывает OnlineSub->Shutdown()
31       Вызывает OnlineSub.Reset()
34   Иначе
36     Объявляет — static bool bHasAlerted = false;
37     Если (!bHasAlerted)
40       Вызывает UE_LOG_ONLINE(Log, TEXT("Tencent API disabled."))
41       Записывает в bHasAlerted значение true
43     Вызывает OnlineSub->Shutdown()
44     Вызывает OnlineSub.Reset()
48 Если (!OnlineSub.IsValid())
50   Записывает в bOnlineSubCreateFailed значение true
52 Возвращает OnlineSub
```

<a id="sym-557758"></a>

## FOnlineSubsystemTencentModule::StartupModule

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 61 · function

```
void FOnlineSubsystemTencentModule::StartupModule()
```

AST · строки 61–72

```
63 Ветка препроцессора — #if WITH_TENCENTSDK
64   Вызывает UE_LOG_ONLINE(Log, TEXT("Tencent Startup!"))
66   Записывает в TencentFactory значение new FOnlineFactoryTencent()
69   Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
70   Вызывает OSS.RegisterPlatformService(TENCENT_SUBSYSTEM, TencentFactory)
```

<a id="sym-557759"></a>

## FOnlineSubsystemTencentModule::ShutdownModule

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemModuleTencent.cpp, строка 74 · function

```
void FOnlineSubsystemTencentModule::ShutdownModule()
```

AST · строки 74–85

```
76 Ветка препроцессора — #if WITH_TENCENTSDK
77   Вызывает UE_LOG_ONLINE(Log, TEXT("Tencent Shutdown!"))
79   Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
80   Вызывает OSS.UnregisterPlatformService(TENCENT_SUBSYSTEM)
82   Операция — delete TencentFactory
83   Записывает в TencentFactory значение NULL
```

<a id="sym-557760"></a>

## FOnlineSubsystemTencent::GetSessionInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 39 · function

```
IOnlineSessionPtr FOnlineSubsystemTencent::GetSessionInterface() const
```

AST · строки 39–42

```
41 Возвращает TencentSession
```

<a id="sym-557761"></a>

## FOnlineSubsystemTencent::GetFriendsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 44 · function

```
IOnlineFriendsPtr FOnlineSubsystemTencent::GetFriendsInterface() const
```

AST · строки 44–51

```
46 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
47   Возвращает TencentFriends
48   Ветка препроцессора — #else
49     Возвращает nullptr
```

<a id="sym-557762"></a>

## FOnlineSubsystemTencent::GetPartyInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 53 · function

```
IOnlinePartyPtr FOnlineSubsystemTencent::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–56

```
55 Возвращает nullptr
```

<a id="sym-557763"></a>

## FOnlineSubsystemTencent::GetGroupsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 58 · function

```
IOnlineGroupsPtr FOnlineSubsystemTencent::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–61

```
60 Возвращает nullptr
```

<a id="sym-557764"></a>

## FOnlineSubsystemTencent::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 63 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemTencent::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–66

```
65 Возвращает nullptr
```

<a id="sym-557765"></a>

## FOnlineSubsystemTencent::GetUserCloudInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 68 · function

```
IOnlineUserCloudPtr FOnlineSubsystemTencent::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–71

```
70 Возвращает nullptr
```

<a id="sym-557766"></a>

## FOnlineSubsystemTencent::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 73 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemTencent::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–76

```
75 Возвращает nullptr
```

<a id="sym-557767"></a>

## FOnlineSubsystemTencent::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 78 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemTencent::GetLeaderboardsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–81

```
80 Возвращает nullptr
```

<a id="sym-557768"></a>

## FOnlineSubsystemTencent::GetVoiceInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 83 · function

```
IOnlineVoicePtr FOnlineSubsystemTencent::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–86

```
85 Возвращает nullptr
```

<a id="sym-557769"></a>

## FOnlineSubsystemTencent::GetExternalUIInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 88 · function

```
IOnlineExternalUIPtr FOnlineSubsystemTencent::GetExternalUIInterface() const
```

AST · строки 88–95

```
90 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
91   Возвращает TencentExternalUI
92   Ветка препроцессора — #else
93     Возвращает nullptr
```

<a id="sym-557770"></a>

## FOnlineSubsystemTencent::GetTimeInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 97 · function

```
IOnlineTimePtr FOnlineSubsystemTencent::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–100

```
99 Возвращает nullptr
```

<a id="sym-557771"></a>

## FOnlineSubsystemTencent::GetIdentityInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 102 · function

```
IOnlineIdentityPtr FOnlineSubsystemTencent::GetIdentityInterface() const
```

AST · строки 102–105

```
104 Возвращает TencentIdentity
```

<a id="sym-557772"></a>

## FOnlineSubsystemTencent::GetTitleFileInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 107 · function

```
IOnlineTitleFilePtr FOnlineSubsystemTencent::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 107–110

```
109 Возвращает nullptr
```

<a id="sym-557773"></a>

## FOnlineSubsystemTencent::GetStoreV2Interface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 112 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemTencent::GetStoreV2Interface() const
```

AST · строки 112–119

```
114 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
115   Возвращает TencentStore
116   Ветка препроцессора — #else
117     Возвращает nullptr
```

<a id="sym-557774"></a>

## FOnlineSubsystemTencent::GetPurchaseInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 121 · function

```
IOnlinePurchasePtr FOnlineSubsystemTencent::GetPurchaseInterface() const
```

AST · строки 121–128

```
123 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
124   Возвращает TencentPurchase
125   Ветка препроцессора — #else
126     Возвращает nullptr
```

<a id="sym-557775"></a>

## FOnlineSubsystemTencent::GetEventsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 130 · function

```
IOnlineEventsPtr FOnlineSubsystemTencent::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 130–133

```
132 Возвращает nullptr
```

<a id="sym-557776"></a>

## FOnlineSubsystemTencent::GetAchievementsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 135 · function

```
IOnlineAchievementsPtr FOnlineSubsystemTencent::GetAchievementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 135–138

```
137 Возвращает nullptr
```

<a id="sym-557777"></a>

## FOnlineSubsystemTencent::GetSharingInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 140 · function

```
IOnlineSharingPtr FOnlineSubsystemTencent::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 140–143

```
142 Возвращает nullptr
```

<a id="sym-557778"></a>

## FOnlineSubsystemTencent::GetUserInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 145 · function

```
IOnlineUserPtr FOnlineSubsystemTencent::GetUserInterface() const
```

AST · строки 145–152

```
147 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
148   Возвращает TencentUser
149   Ветка препроцессора — #else
150     Возвращает nullptr
```

<a id="sym-557779"></a>

## FOnlineSubsystemTencent::GetMessageInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 154 · function

```
IOnlineMessagePtr FOnlineSubsystemTencent::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–157

```
156 Возвращает nullptr
```

<a id="sym-557780"></a>

## FOnlineSubsystemTencent::GetPresenceInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 159 · function

```
IOnlinePresencePtr FOnlineSubsystemTencent::GetPresenceInterface() const
```

AST · строки 159–166

```
161 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
162   Возвращает TencentPresence
163   Ветка препроцессора — #else
164     Возвращает nullptr
```

<a id="sym-557781"></a>

## FOnlineSubsystemTencent::GetChatInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 168 · function

```
IOnlineChatPtr FOnlineSubsystemTencent::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 168–171

```
170 Возвращает nullptr
```

<a id="sym-557782"></a>

## FOnlineSubsystemTencent::GetStatsInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 173 · function

```
IOnlineStatsPtr FOnlineSubsystemTencent::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 173–176

```
175 Возвращает nullptr
```

<a id="sym-557783"></a>

## FOnlineSubsystemTencent::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 178 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemTencent::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–181

```
180 Возвращает nullptr
```

<a id="sym-557784"></a>

## FOnlineSubsystemTencent::GetTournamentInterface

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 183 · function

```
IOnlineTournamentPtr FOnlineSubsystemTencent::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 183–186

```
185 Возвращает nullptr
```

<a id="sym-557785"></a>

## FOnlineSubsystemTencent::QueueAsyncTask

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 188 · function

```
void FOnlineSubsystemTencent::QueueAsyncTask(FOnlineAsyncTask * AsyncTask)
```

AST · строки 188–192

```
190 Вызывает check(OnlineAsyncTaskThreadRunnable)
191 Вызывает OnlineAsyncTaskThreadRunnable->AddToInQueue(AsyncTask)
```

<a id="sym-557786"></a>

## FOnlineSubsystemTencent::QueueAsyncOutgoingItem

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 194 · function

```
void FOnlineSubsystemTencent::QueueAsyncOutgoingItem(FOnlineAsyncItem * AsyncItem)
```

AST · строки 194–198

```
196 Вызывает check(OnlineAsyncTaskThreadRunnable)
197 Вызывает OnlineAsyncTaskThreadRunnable->AddToOutQueue(AsyncItem)
```

<a id="sym-557787"></a>

## FOnlineSubsystemTencent::QueueAsyncParallelTask

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 200 · function

```
void FOnlineSubsystemTencent::QueueAsyncParallelTask(FOnlineAsyncTask * AsyncTask)
```

AST · строки 200–204

```
202 Вызывает check(OnlineAsyncTaskThreadRunnable)
203 Вызывает OnlineAsyncTaskThreadRunnable->AddToParallelTasks(AsyncTask)
```

<a id="sym-557788"></a>

## FOnlineSubsystemTencent::AddToMetadataCache

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 207 · function

```
void FOnlineSubsystemTencent::AddToMetadataCache(const TMap<FString,FString> & InMetadata)
```

Передаёт управление MetadataDataCache.Append с аргументами InMetadata. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает MetadataDataCache.Append(InMetadata)
```

<a id="sym-557789"></a>

## FOnlineSubsystemTencent::GetOnlineServiceName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 213 · function

```
FText FOnlineSubsystemTencent::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "FOnlineSubsystemTencent", "OnlineServiceName", "Tencent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает NSLOCTEXT("FOnlineSubsystemTencent", "OnlineServiceName", "Tencent")
```

<a id="sym-557790"></a>

## FOnlineSubsystemTencent::GetSocialPlatformName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 218 · function

```
FText FOnlineSubsystemTencent::GetSocialPlatformName() const
```

Возвращает результат NSLOCTEXT с аргументами "FOnlineSubsystemTencent", "SocialPlatformName", "WeGame Friends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает NSLOCTEXT("FOnlineSubsystemTencent", "SocialPlatformName", "WeGame Friends")
```

<a id="sym-557791"></a>

## FOnlineSubsystemTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 223 · function

```
bool FOnlineSubsystemTencent::Init()
```

AST · строки 223–292

```
225 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemTencent::Init() Name: %s"), *InstanceName.ToString())
229 Если (!InitRailSdk())
231   Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to initialize Rail"))
232   Возвращает false
235 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
236   Если (IModularFeatures::Get().IsModularFeatureAvailable(IOnlinePlayTimeLimit::GetModularFeatureName()))
239     Вызывает FPlayTimeLimitImpl::Get().OnRequestCreateUser.BindLambda([](const FUniqueNetId& UserId)->FPlayTimeLimitUser* { return new FOnlinePlayTimeLimitUserTencentRail(UserId.AsShared()); })
246 Объявляет — bool bInitSuccess = true;
249 Записывает в OnlineAsyncTaskThreadRunnable значение new FOnlineAsyncTaskManagerTencent(this)
250 Вызывает check(OnlineAsyncTaskThreadRunnable)
251 Записывает в OnlineAsyncTaskThread значение FRunnableThread::Create(OnlineAsyncTaskThreadRunnable, *FString::Printf(TEXT("OnlineAsyncTaskThreadTencent %s"), *InstanceName.ToString()), 128 * 1024, TPri_Normal)
252 Вызывает check(OnlineAsyncTaskThread)
253 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Created thread (ID:%d)."), OnlineAsyncTaskThread->GetThreadID())
255 Записывает в TencentIdentity значение MakeShared<FOnlineIdentityTencent, ESPMode::ThreadSafe>(this)
257 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
258   Записывает в TencentSession значение MakeShared<FOnlineSessionTencentRail, ESPMode::ThreadSafe>(this)
260   Если (!TencentSession->Init())
262     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to initialize session interface"))
263     Вызывает TencentSession.Reset()
264     Записывает в bInitSuccess значение false
267   Записывает в TencentFriends значение MakeShared<FOnlineFriendsTencent, ESPMode::ThreadSafe>(this)
268   Если (!TencentFriends->Init())
270     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to initialize friends interface"))
271     Вызывает TencentFriends.Reset()
272     Записывает в bInitSuccess значение false
274   Записывает в TencentPresence значение MakeShared<FOnlinePresenceTencent, ESPMode::ThreadSafe>(this)
275   Если (!TencentPresence->Init())
277     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to initialize presence interface"))
278     Вызывает TencentPresence.Reset()
279     Записывает в bInitSuccess значение false
281   Записывает в TencentExternalUI значение MakeShared<FOnlineExternalUITencent, ESPMode::ThreadSafe>(this)
282   Записывает в TencentUser значение MakeShared<FOnlineUserTencent, ESPMode::ThreadSafe>(this)
283   Записывает в TencentMessageSanitizer значение MakeShared<FMessageSanitizerTencent, ESPMode::ThreadSafe>(this)
284   Записывает в TencentPurchase значение MakeShared<FOnlinePurchaseTencent, ESPMode::ThreadSafe>(this)
285   Записывает в TencentStore значение MakeShared<FOnlineStoreTencent, ESPMode::ThreadSafe>(this)
289 Записывает в OnLoginChangedHandle значение TencentIdentity->AddOnLoginChangedDelegate_Handle(FOnLoginChangedDelegate::CreateThreadSafeSP(this, &FOnlineSubsystemTencent::OnLoginChanged))
291 Возвращает bInitSuccess
```

<a id="sym-557792"></a>

## FOnlineSubsystemTencent::Init::__anonf669cf9e0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 240 · function

```
FPlayTimeLimitUser * FOnlineSubsystemTencent::Init::__anonf669cf9e0102(const FUniqueNetId& UserId)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — []
241 Возвращает new FOnlinePlayTimeLimitUserTencentRail(UserId.AsShared())
```

<a id="sym-557793"></a>

## RailWarningMessageCallback

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 298 · function

```
void RailWarningMessageCallback(uint32_t Level,const char * Msg)
```

AST · строки 298–301

```
300 Вызывает UE_LOG_ONLINE(Warning, TEXT("RailWarning: [%d] %s"), Level, Msg ? UTF8_TO_TCHAR(Msg) : TEXT("NoWarning"))
```

<a id="sym-557794"></a>

## FOnlineSubsystemTencent::UsesRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 303 · function

```
bool FOnlineSubsystemTencent::UsesRailSdk() const
```

AST · строки 303–307

```
305 Объявляет — const bool bUsesRailSdk = WITH_TENCENT_RAIL_SDK && !IsDedicated();
306 Возвращает bUsesRailSdk
```

<a id="sym-557795"></a>

## FOnlineSubsystemTencent::InitRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 309 · function

```
bool FOnlineSubsystemTencent::InitRailSdk()
```

AST с фрагментами · строки 309–399

```
311 Объявляет — bool bResult = false;
312 Если (UsesRailSdk())
314   Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
316     Объявляет — RailSdkWrapper& Wrapper = RailSdkWrapper::Get();
317     Если (Wrapper.Load())
320       Объявляет — FString RailGameIdStr;
321       Если (GConfig->GetString(TEXT("OnlineSubsystemTencent"), TEXT("RailGameId"), RailGameIdStr, GEngineIni) && !RailGameIdStr.IsEmpty())
324         Вызывает LexFromString(RailGameId, *RailGameIdStr)
325         Объявляет — const bool bRailNeedsRestart = Wrapper.RailNeedRestartAppForCheckingEnvironment(rail::RailGameID(RailGameId));
326         Если (!bRailNeedsRestart)
328           Если (Wrapper.RailInitialize())
330             Объявляет — rail::IRailFactory* const RailFactory = Wrapper.RailFactory();
331             Если (RailFactory)
333               Объявляет — rail::IRailUtils* const RailUtils = RailFactory->RailUtils();
334               Если (RailUtils)
336                 Вызывает RailUtils->SetWarningMessageCallback(RailWarningMessageCallback)
339               Объявляет — rail::IRailSystemHelper* const RailSystemHelper = RailFactory->RailSystemHelper();
340               Если (RailSystemHelper)
342                 Объявляет — const rail::RailSystemState SystemState = RailSystemHelper->GetPlatformSystemState();
343                 Выбор ветви — switch (SystemState)
345                   Ветка rail::RailSystemState::kSystemStatePlatformOnline
346                     Выходит из ближайшего цикла или switch — break;
347                   Ветка default
348                     Вызывает UE_LOG_ONLINE(Warning, TEXT("InitRailSdk: Rail Platform System State is %s, this will impact your ability to login"), *LexToString(SystemState))
353               Объявляет — rail::IRailFriends* Friends = RailFactory->RailFriends();
354               Если (Friends)
357                 Объявляет — rail::RailResult RailResult = Friends->AsyncClearAllMyMetadata(rail::RailString());
360             Записывает в bResult значение true
362           Иначе
364             Вызывает UE_LOG_ONLINE(Warning, TEXT("RailInitialize failed with RailGameid=%llu"), RailGameId)
367         Иначе
369           Вызывает UE_LOG_ONLINE(Warning, TEXT("RailNeedRestartAppForCheckingEnvironment failed with RailGameid=%llu"), RailGameId)
370           Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
371             Если (FCString::Strstr(FCommandLine::Get(), TEXT("rail_debug_mode")))
373               Вызывает UE_LOG_ONLINE(Warning, TEXT("When running with --rail_debug_mode, be sure you are running the game as an administrator"))
375             Иначе
377               Вызывает UE_LOG_ONLINE(Warning, TEXT("Was the game launched through WeGame?"))
382       Иначе
384         Вызывает UE_LOG_ONLINE(Warning, TEXT("Invalid RailGameId. Please set [OnlineSubsystemTencent] RailGameId=<Id> in your Engine.ini"))
387     Иначе
389       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to load the Rail SDK Wrapper"))
393 Иначе
396   Записывает в bResult значение true
398 Возвращает bResult
```

<a id="sym-557796"></a>

## FOnlineSubsystemTencent::ShutdownRailSdk

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 401 · function

```
void FOnlineSubsystemTencent::ShutdownRailSdk()
```

AST · строки 401–425

```
403 Если (UsesRailSdk())
405   Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
406     Объявляет — RailSdkWrapper& Wrapper = RailSdkWrapper::Get();
407     Если (Wrapper.IsInitialized())
409       Объявляет — rail::IRailFactory* RailFactory = Wrapper.RailFactory();
410       Если (RailFactory)
412         Объявляет — rail::IRailFriends* Friends = RailFactory->RailFriends();
413         Если (Friends)
416           Объявляет — rail::RailResult RailResult = Friends->AsyncClearAllMyMetadata(rail::RailString());
421     Вызывает Wrapper.RailFinalize()
422     Вызывает Wrapper.Shutdown()
```

<a id="sym-557797"></a>

## FOnlineSubsystemTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 427 · function

```
void FOnlineSubsystemTencent::OnLoginChanged(int32 LocalUserNum)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-557798"></a>

## FOnlineSubsystemTencent::PreUnload

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 431 · function

```
void FOnlineSubsystemTencent::PreUnload()
```

AST · строки 431–434

```
433 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemTencent::Preunload() Name: %s"), *InstanceName.ToString())
```

<a id="sym-557799"></a>

## FOnlineSubsystemTencent::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 436 · function

```
bool FOnlineSubsystemTencent::Shutdown()
```

AST · строки 436–498

```
438 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemTencent::Shutdown() Name: %s"), *InstanceName.ToString())
440 Вызывает FOnlineSubsystemImpl::Shutdown()
442 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
443   Если (TencentPresence.IsValid())
445     Вызывает TencentPresence->Shutdown()
449 Если (TencentSession.IsValid())
451   Вызывает TencentSession->Shutdown()
454 Если (TencentIdentity.IsValid())
456   Вызывает TencentIdentity->ClearOnLoginChangedDelegate_Handle(OnLoginChangedHandle)
459 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface.Reset(); \ }
467 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
468   Вызывает DESTRUCT_INTERFACE(TencentStore)
469   Вызывает DESTRUCT_INTERFACE(TencentPurchase)
470   Вызывает DESTRUCT_INTERFACE(TencentUser)
471   Вызывает DESTRUCT_INTERFACE(TencentExternalUI)
472   Вызывает DESTRUCT_INTERFACE(TencentPresence)
473   Вызывает DESTRUCT_INTERFACE(TencentFriends)
474   Вызывает DESTRUCT_INTERFACE(TencentMessageSanitizer)
476 Вызывает DESTRUCT_INTERFACE(TencentSession)
477 Вызывает DESTRUCT_INTERFACE(TencentIdentity)
479 Если (OnlineAsyncTaskThread)
482   Операция — delete OnlineAsyncTaskThread
483   Записывает в OnlineAsyncTaskThread значение nullptr
486 Если (OnlineAsyncTaskThreadRunnable)
488   Операция — delete OnlineAsyncTaskThreadRunnable
489   Записывает в OnlineAsyncTaskThreadRunnable значение nullptr
492 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
494   Вызывает ShutdownRailSdk()
497 Возвращает true
```

<a id="sym-557800"></a>

## FOnlineSubsystemTencent::Tick

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 500 · function

```
bool FOnlineSubsystemTencent::Tick(float DeltaTime)
```

AST · строки 500–520

```
502 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemTencent_Tick)
504 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
506   Возвращает false
509 Если (OnlineAsyncTaskThreadRunnable)
511   Вызывает OnlineAsyncTaskThreadRunnable->GameTick()
514 Если (TencentSession.IsValid())
516   Вызывает TencentSession->Tick(DeltaTime)
519 Возвращает true
```

<a id="sym-557801"></a>

## FOnlineSubsystemTencent::GetAppId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 522 · function

```
FString FOnlineSubsystemTencent::GetAppId() const
```

AST · строки 522–529

```
524 Объявляет — FString AppId;
525 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
526   Записывает в AppId значение LexToString(RailGameId)
528 Возвращает AppId
```

<a id="sym-557802"></a>

## FOnlineSubsystemTencent::Exec

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 531 · function

```
bool FOnlineSubsystemTencent::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 531–647

```
533 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
535   Возвращает true
538 Объявляет — bool bWasHandled = false;
539 Если (FParse::Command(&Cmd, TEXT("TEST")))
541   Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
542     Если (FParse::Command(&Cmd, TEXT("AUTH")))
544       Записывает в bWasHandled значение HandleAuthExecCommands(InWorld, Cmd, Ar)
548 Иначе
548   Если (FParse::Command(&Cmd, TEXT("SESSION")))
550     Записывает в bWasHandled значение HandleSessionExecCommands(InWorld, Cmd, Ar)
552   Иначе
552     Если (FParse::Command(&Cmd, TEXT("PRESENCE")))
554       Записывает в bWasHandled значение HandlePresenceExecCommands(InWorld, Cmd, Ar)
556     Иначе
556       Если (FParse::Command(&Cmd, TEXT("USERS")))
558         Записывает в bWasHandled значение HandleUsersExecCommands(InWorld, Cmd, Ar)
560       Иначе
560         Если (FParse::Command(&Cmd, TEXT("FRIENDS")))
562           Записывает в bWasHandled значение HandleFriendExecCommands(InWorld, Cmd, Ar)
564         Иначе
564           Если (FParse::Command(&Cmd, TEXT("RAILSDKWRAPPER")))
566             Записывает в bWasHandled значение HandleRailSdkWrapperExecCommands(InWorld, Cmd, Ar)
568           Иначе
568             Если (FParse::Command(&Cmd, TEXT("DUMPKEYS")))
570               Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
571                 Объявляет — bool bLocalUser = true;
572                 Объявляет — FUniqueNetIdPtr UserId = nullptr;
574                 Объявляет — FString UserIdStr = FParse::Token(Cmd, true);
575                 Если (!UserIdStr.IsEmpty())
577                   Записывает в UserId значение FUniqueNetIdRail::Create(UserIdStr)
578                   Записывает в bLocalUser значение false
580                 Иначе
582                   Записывает в UserId значение GetFirstSignedInUser(TencentIdentity)
585                 Если (UserId.IsValid())
587                   Объявляет — TArray<FString> OutDebugKeys;
588                   Вызывает MetadataDataCache.GenerateKeyArray(OutDebugKeys)
589                   Объявляет — FUniqueNetIdRailPtr UserIdRail = StaticCastSharedPtr<const FUniqueNetIdRail>(UserId);
590                   Объявляет — FOnlineAsyncTaskRailGetUserMetadata* InnerTask = new FOnlineAsyncTaskRailGetUserMetadata(this, *UserIdRail, OutDebugKeys, FOnOnlineAsyncTaskRailGetUserMetadataComplete::CreateLambda([this, bLocalUser, OutDebugKeys](const FGetUserMetadataTaskResult& Result) { if (Result.Error.WasSuccessful()) { UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *Result.UserId->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("- Keys")); for (const TPair<FString, FVariantData>& Pair : Result.Metadata) { UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString()); } if (bLocalUser) { for (const FString& DebugKey : OutDebugKeys) { int32 SuffixIdx = INDEX_NONE; if (DebugKey.FindLastChar(TEXT('_'), SuffixIdx)) { FString Key = DebugKey.Left(SuffixIdx); const FVariantData* Value = Result.Metadata.Find(Key); if (Value) { // Compare to cached value FString* CachedValue = MetadataDataCache.Find(DebugKey); if (CachedValue && (*CachedValue != Value->ToString())) { UE_LOG_ONLINE(Display, TEXT("Key does not match: %s [%s]:[%s]"), *DebugKey, **CachedValue, *Value->ToString()); } else if (!CachedValue) { UE_LOG_ONLINE(Display, TEXT("Cache does not contain key: %s"), *DebugKey); } } else { UE_LOG_ONLINE(Display, TEXT("Result does not contain key: %s"), *DebugKey); } } } } } else { UE_LOG_ONLINE(Display, TEXT("Failed to get metadata")); } }));
636                   Вызывает QueueAsyncTask(InnerTask)
639               Записывает в bWasHandled значение true
641             Иначе
641               Если (FParse::Command(&Cmd, TEXT("AAS")))
643                 Вызывает UE_LOG_ONLINE(Warning, TEXT("AAS is no longer in OnlineSubsystemTencent, replace everything from the beginning of the command up to AAS with 'PlayTimeLimit' for example 'PlayTimeLimit NOTIFYNOW'"))
646 Возвращает bWasHandled
```

<a id="sym-557803"></a>

## FOnlineSubsystemTencent::Exec::__anonf669cf9e0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 591 · function

```
FOnlineSubsystemTencent::Exec::__anonf669cf9e0202(const FGetUserMetadataTaskResult& Result)
```

Лямбда AST · строки 591–635

```
590 Захват лямбды — [this, bLocalUser, OutDebugKeys]
592 Если (Result.Error.WasSuccessful())
594   Вызывает UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *Result.UserId->ToDebugString())
595   Вызывает UE_LOG_ONLINE(Display, TEXT("- Keys"))
596   Перебор — for (const TPair<FString, FVariantData>& Pair : Result.Metadata)
598     Вызывает UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString())
601   Если (bLocalUser)
603     Перебор — for (const FString& DebugKey : OutDebugKeys)
605       Объявляет — int32 SuffixIdx = INDEX_NONE;
606       Если (DebugKey.FindLastChar(TEXT('_'), SuffixIdx))
608         Объявляет — FString Key = DebugKey.Left(SuffixIdx);
609         Объявляет — const FVariantData* Value = Result.Metadata.Find(Key);
610         Если (Value)
613           Объявляет — FString* CachedValue = MetadataDataCache.Find(DebugKey);
614           Если (CachedValue && (*CachedValue != Value->ToString()))
616             Вызывает UE_LOG_ONLINE(Display, TEXT("Key does not match: %s [%s]:[%s]"), *DebugKey, **CachedValue, *Value->ToString())
618           Иначе
618             Если (!CachedValue)
620               Вызывает UE_LOG_ONLINE(Display, TEXT("Cache does not contain key: %s"), *DebugKey)
623         Иначе
625           Вызывает UE_LOG_ONLINE(Display, TEXT("Result does not contain key: %s"), *DebugKey)
631 Иначе
633   Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get metadata"))
```

<a id="sym-557804"></a>

## FOnlineSubsystemTencent::HandleAuthExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 649 · function

```
bool FOnlineSubsystemTencent::HandleAuthExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 649–662

```
651 Объявляет — bool bWasHandled = false;
653 Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
654   Если (FParse::Command(&Cmd, TEXT("INFO")))
656     Объявляет — FString AuthType = FParse::Token(Cmd, false);
657     Записывает в bWasHandled значение true
661 Возвращает bWasHandled
```

<a id="sym-557805"></a>

## FOnlineSubsystemTencent::HandleSessionExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 664 · function

```
bool FOnlineSubsystemTencent::HandleSessionExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 664–763

```
666 Объявляет — bool bWasHandled = false;
668 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
669   Если (FParse::Command(&Cmd, TEXT("DUMPMETADATA")))
672     Объявляет — FUniqueNetIdPtr UserId = GetFirstSignedInUser(TencentIdentity);
673     Если (UserId.IsValid())
675       Объявляет — FUniqueNetIdRailPtr UserIdRail = StaticCastSharedPtr<const FUniqueNetIdRail>(UserId);
677       Объявляет — TWeakPtr<FOnlineSubsystemTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
678       Объявляет — FOnlineAsyncTaskRailGetInviteCommandline* OuterTask = new FOnlineAsyncTaskRailGetInviteCommandline(this, *UserIdRail, FOnOnlineAsyncTaskRailGetInviteCommandLineComplete::CreateLambda([LocalWeakThis, UserIdRail](const FGetInviteCommandLineTaskResult& OuterResult) { FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { TArray<FString> Keys; if (OuterResult.Error.WasSuccessful()) { FString CommandLineCopy = OuterResult.Commandline; CommandLineCopy.ParseIntoArray(Keys, RAIL_METADATA_KEY_SEPARATOR); FOnlineAsyncTaskRailGetUserMetadata* InnerTask = new FOnlineAsyncTaskRailGetUserMetadata(StrongThis.Get(), *UserIdRail, Keys, FOnOnlineAsyncTaskRailGetUserMetadataComplete::CreateLambda([UserIdRail, CommandLineCopy](const FGetUserMetadataTaskResult& InnerResult) { if (InnerResult.Error.WasSuccessful()) { UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *UserIdRail->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("- Commandline: %s"), *CommandLineCopy); UE_LOG_ONLINE(Display, TEXT("- Keys")); for (const TPair<FString, FVariantData>& Pair : InnerResult.Metadata) { UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString()); } } else { UE_LOG_ONLINE(Display, TEXT("Failed to get metadata")); } })); StrongThis->QueueAsyncTask(InnerTask); } else { UE_LOG_ONLINE(Display, TEXT("Failed to get command line metadata")); } } }));
714       Вызывает QueueAsyncTask(OuterTask)
717     Записывает в bWasHandled значение true
719   Иначе
719     Если (FParse::Command(&Cmd, TEXT("METAINVITE")))
722       Объявляет — FOnlineSessionTencentRailPtr TencentSessionRail = StaticCastSharedPtr<FOnlineSessionTencentRail>(TencentSession);
723       Если (TencentSessionRail.IsValid())
725         Объявляет — FUniqueNetIdPtr UserId = GetFirstSignedInUser(TencentIdentity);
726         Если (UserId.IsValid())
728           Объявляет — FUniqueNetIdRailPtr UserIdRail = StaticCastSharedPtr<const FUniqueNetIdRail>(UserId);
730           Объявляет — TWeakPtr<FOnlineSubsystemTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
731           Объявляет — FOnOnlineAsyncTaskRailGetUserInviteComplete CompletionDelegate = FOnOnlineAsyncTaskRailGetUserInviteComplete::CreateLambda([LocalWeakThis, UserIdRail](const FGetUserInviteTaskResult& Result) { FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (Result.Error.WasSuccessful()) { UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *UserIdRail->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("- Commandline: %s"), *Result.Commandline); UE_LOG_ONLINE(Display, TEXT("- Keys")); for (const TPair<FString, FVariantData>& Pair : Result.Metadata) { UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString()); } } else { UE_LOG_ONLINE(Display, TEXT("Failed to get invite")); } } });
753           Объявляет — FOnlineAsyncTaskRailGetUserInvite* NewTask = new FOnlineAsyncTaskRailGetUserInvite(this, *UserIdRail, CompletionDelegate);
754           Вызывает QueueAsyncTask(NewTask)
758       Записывает в bWasHandled значение true
762 Возвращает bWasHandled
```

<a id="sym-557806"></a>

## FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 679 · function

```
FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0302(const FGetInviteCommandLineTaskResult& OuterResult)
```

Лямбда AST · строки 679–712

```
678 Захват лямбды — [LocalWeakThis, UserIdRail]
680 Объявляет — FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin());
681 Если (StrongThis.IsValid())
683   Объявляет — TArray<FString> Keys;
684   Если (OuterResult.Error.WasSuccessful())
686     Объявляет — FString CommandLineCopy = OuterResult.Commandline;
687     Вызывает CommandLineCopy.ParseIntoArray(Keys, RAIL_METADATA_KEY_SEPARATOR)
688     Объявляет — FOnlineAsyncTaskRailGetUserMetadata* InnerTask = new FOnlineAsyncTaskRailGetUserMetadata(StrongThis.Get(), *UserIdRail, Keys, FOnOnlineAsyncTaskRailGetUserMetadataComplete::CreateLambda([UserIdRail, CommandLineCopy](const FGetUserMetadataTaskResult& InnerResult) { if (InnerResult.Error.WasSuccessful()) { UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *UserIdRail->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("- Commandline: %s"), *CommandLineCopy); UE_LOG_ONLINE(Display, TEXT("- Keys")); for (const TPair<FString, FVariantData>& Pair : InnerResult.Metadata) { UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString()); } } else { UE_LOG_ONLINE(Display, TEXT("Failed to get metadata")); } }));
705     Вызывает StrongThis->QueueAsyncTask(InnerTask)
707   Иначе
709     Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get command line metadata"))
```

<a id="sym-557807"></a>

## FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0302::__anonf669cf9e0402

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 689 · function

```
FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0302::__anonf669cf9e0402(const FGetUserMetadataTaskResult& InnerResult)
```

Лямбда AST · строки 689–704

```
688 Захват лямбды — [UserIdRail, CommandLineCopy]
690 Если (InnerResult.Error.WasSuccessful())
692   Вызывает UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *UserIdRail->ToDebugString())
693   Вызывает UE_LOG_ONLINE(Display, TEXT("- Commandline: %s"), *CommandLineCopy)
694   Вызывает UE_LOG_ONLINE(Display, TEXT("- Keys"))
695   Перебор — for (const TPair<FString, FVariantData>& Pair : InnerResult.Metadata)
697     Вызывает UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString())
700 Иначе
702   Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get metadata"))
```

<a id="sym-557808"></a>

## FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0502

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 732 · function

```
FOnlineSubsystemTencent::HandleSessionExecCommands::__anonf669cf9e0502(const FGetUserInviteTaskResult& Result)
```

Лямбда AST · строки 732–751

```
731 Захват лямбды — [LocalWeakThis, UserIdRail]
733 Объявляет — FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin());
734 Если (StrongThis.IsValid())
736   Если (Result.Error.WasSuccessful())
738     Вызывает UE_LOG_ONLINE(Display, TEXT("Metadata [%s]"), *UserIdRail->ToDebugString())
739     Вызывает UE_LOG_ONLINE(Display, TEXT("- Commandline: %s"), *Result.Commandline)
740     Вызывает UE_LOG_ONLINE(Display, TEXT("- Keys"))
741     Перебор — for (const TPair<FString, FVariantData>& Pair : Result.Metadata)
743       Вызывает UE_LOG_ONLINE(Display, TEXT(" - [%s] %s"), *Pair.Key, *Pair.Value.ToString())
746   Иначе
748     Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get invite"))
```

<a id="sym-557809"></a>

## FOnlineSubsystemTencent::HandlePresenceExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 765 · function

```
bool FOnlineSubsystemTencent::HandlePresenceExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 765–886

```
767 Объявляет — bool bWasHandled = false;
768 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
769   Если (FParse::Command(&Cmd, TEXT("REPORTPLAYERS")))
771     Объявляет — TArray<FReportPlayedWithUser> ReportedPlayers;
773     Объявляет — FString UserIdStr = FParse::Token(Cmd, true);
774     Объявляет — FString PresenceStr = FParse::Token(Cmd, true);
776     Если (!UserIdStr.IsEmpty())
778       Объявляет — FUniqueNetIdRef ReportUserId(FUniqueNetIdRail::Create(UserIdStr));
779       Если (ReportUserId->IsValid())
781         Вызывает ReportedPlayers.Emplace(ReportUserId, PresenceStr)
783       Иначе
785         Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Invalid rail user specified"))
788     Иначе
790       Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
792         Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
793         Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
794         Если (Result == rail::kSuccess)
796           Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
798             Объявляет — const rail::RailFriendInfo& RailFriendInfo(Friends[RailIdx]);
799             Если (RailFriendInfo.friend_rail_id != rail::kInvalidRailId)
801               Объявляет — FUniqueNetIdRef FriendId(FUniqueNetIdRail::Create(RailFriendInfo.friend_rail_id));
802               Вызывает ReportedPlayers.Emplace(FriendId, PresenceStr)
804             Иначе
806               Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Invalid friend in friends list"))
812     Объявляет — FOnlineAsyncTaskRailReportPlayedWithUsers* NewTask = new FOnlineAsyncTaskRailReportPlayedWithUsers(this, ReportedPlayers, FOnOnlineAsyncTaskRailReportPlayedWithUsersComplete::CreateLambda([](const FReportPlayedWithUsersTaskResult& Result) { UE_LOG_ONLINE(Display, TEXT("Reporting players complete: %s"), *Result.Error.ToLogString()); }));
816     Вызывает QueueAsyncTask(NewTask)
817     Записывает в bWasHandled значение true
819   Иначе
819     Если (FParse::Command(&Cmd, TEXT("DUMP")))
822       Если (TencentPresence.IsValid())
824         Объявляет — TWeakPtr<FOnlineSubsystemTencent, ESPMode::ThreadSafe> LocalWeakThis(AsShared());
825         Объявляет — IOnlinePresence::FOnPresenceTaskCompleteDelegate CompletionDelegate = IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateLambda([LocalWeakThis](const FUniqueNetId& UserId, const bool bWasSuccessful) { UE_LOG_ONLINE(Display, TEXT("Presence [%s]"), *UserId.ToDebugString()); FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin()); if (StrongThis.IsValid()) { if (bWasSuccessful) { IOnlinePresencePtr PresenceInt = StrongThis->GetPresenceInterface(); if (PresenceInt.IsValid()) { TSharedPtr<FOnlineUserPresence> UserPresence; if (PresenceInt->GetCachedPresence(UserId, UserPresence) == EOnlineCachedResult::Success && UserPresence.IsValid()) { UE_LOG_ONLINE(Display, TEXT("- %s"), *UserPresence->ToDebugString()); } else { UE_LOG_ONLINE(Display, TEXT("Failed to get cached presence")); } } } else { UE_LOG_ONLINE(Display, TEXT("Failed to query presence")); } } });
857         Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
859           Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
860           Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
861           Если (Result == rail::kSuccess)
863             Объявляет — TArray<FUniqueNetIdRef> FriendIds;
864             Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
866               Если (Friends[RailIdx].friend_rail_id != rail::kInvalidRailId)
868                 Объявляет — FUniqueNetIdRailRef FriendId = FUniqueNetIdRail::Create(Friends[RailIdx].friend_rail_id);
869                 Вызывает TencentPresence->QueryPresence(*FriendId, CompletionDelegate)
876         Объявляет — FUniqueNetIdPtr UserId = GetFirstSignedInUser(TencentIdentity);
877         Если (UserId.IsValid())
879           Вызывает TencentPresence->QueryPresence(*UserId, CompletionDelegate)
882       Записывает в bWasHandled значение true
885 Возвращает bWasHandled
```

<a id="sym-557810"></a>

## FOnlineSubsystemTencent::HandlePresenceExecCommands::__anonf669cf9e0602

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 813 · function

```
FOnlineSubsystemTencent::HandlePresenceExecCommands::__anonf669cf9e0602(const FReportPlayedWithUsersTaskResult& Result)
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — []
814 Вызывает UE_LOG_ONLINE(Display, TEXT("Reporting players complete: %s"), *Result.Error.ToLogString())
```

<a id="sym-557811"></a>

## FOnlineSubsystemTencent::HandlePresenceExecCommands::__anonf669cf9e0702

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 826 · function

```
FOnlineSubsystemTencent::HandlePresenceExecCommands::__anonf669cf9e0702(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 826–854

```
825 Захват лямбды — [LocalWeakThis]
827 Вызывает UE_LOG_ONLINE(Display, TEXT("Presence [%s]"), *UserId.ToDebugString())
829 Объявляет — FOnlineSubsystemTencentPtr StrongThis = StaticCastSharedPtr<FOnlineSubsystemTencent>(LocalWeakThis.Pin());
830 Если (StrongThis.IsValid())
832   Если (bWasSuccessful)
834     Объявляет — IOnlinePresencePtr PresenceInt = StrongThis->GetPresenceInterface();
835     Если (PresenceInt.IsValid())
837       Объявляет — TSharedPtr<FOnlineUserPresence> UserPresence;
838       Если (PresenceInt->GetCachedPresence(UserId, UserPresence) == EOnlineCachedResult::Success && UserPresence.IsValid())
841         Вызывает UE_LOG_ONLINE(Display, TEXT("- %s"), *UserPresence->ToDebugString())
843       Иначе
845         Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get cached presence"))
849   Иначе
851     Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to query presence"))
```

<a id="sym-557812"></a>

## FOnlineSubsystemTencent::HandleUsersExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 888 · function

```
bool FOnlineSubsystemTencent::HandleUsersExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 888–1033

```
890 Объявляет — bool bWasHandled = false;
892 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
893   Объявляет — const FUniqueNetIdPtr LocalUserId = GetFirstSignedInUser(TencentIdentity);
894   Объявляет — const int32 LocalUserNum = LocalUserId.IsValid() ? TencentIdentity->GetPlatformUserIdFromUniqueNetId(*LocalUserId) : PLATFORMUSERID_NONE;
895   Если (LocalUserNum != (int32)PLATFORMUSERID_NONE)
897     Записывает в bWasHandled значение true
898     Если (FParse::Command(&Cmd, TEXT("DUMPALL")))
900       Объявляет — TArray<TSharedRef<FOnlineUser>> Users;
901       Если (TencentUser->GetAllUserInfo(LocalUserNum, Users))
903         Вызывает UE_LOG_ONLINE(Display, TEXT("%d users:"), Users.Num())
904         Объявляет — int32 Counter = 0;
905         Перебор — for (const TSharedRef<FOnlineUser>& User : Users)
907           Вызывает UE_LOG_ONLINE(Display, TEXT("  [%d]"), Counter++)
908           Вызывает UE_LOG_ONLINE(Display, TEXT("    id: %s"), *User->GetUserId()->ToDebugString())
909           Вызывает UE_LOG_ONLINE(Display, TEXT("    display name: %s"), *User->GetDisplayName())
912       Иначе
914         Вызывает UE_LOG_ONLINE(Display, TEXT("GetAllUserInfo failed"))
917     Иначе
917       Если (FParse::Command(&Cmd, TEXT("QUERYUSER")))
919         Объявляет — FString UserIdString = Cmd;
920         Если (!UserIdString.IsEmpty())
922           Объявляет — FUniqueNetIdPtr UserId = TencentIdentity->CreateUniquePlayerId(UserIdString);
923           Если (UserId.IsValid())
925             Объявляет — TArray<FUniqueNetIdRef> UserIds;
926             Вызывает UserIds.Add(UserId.ToSharedRef())
928             Объявляет — static FDelegateHandle DelegateHandle1;
929             Объявляет — FOnQueryUserInfoCompleteDelegate OnQueryUserInfoCompleteDelegate = FOnQueryUserInfoCompleteDelegate::CreateLambda([this, LocalUserNum, UserId](int32, bool bSucceeded, const TArray< FUniqueNetIdRef >&, const FString& ErrorString) { if (bSucceeded) { TSharedPtr<FOnlineUser> OnlineUser = TencentUser->GetUserInfo(LocalUserNum, *UserId); if (OnlineUser.IsValid()) { UE_LOG_ONLINE(Display, TEXT("User %s found"), *UserId->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *OnlineUser->GetUserId()->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *OnlineUser->GetDisplayName()); } else { UE_LOG_ONLINE(Display, TEXT("User %s not found"), *UserId->ToDebugString()); } } else { UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorString); } TencentUser->ClearOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, DelegateHandle1); });
952             Записывает в DelegateHandle1 значение TencentUser->AddOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, OnQueryUserInfoCompleteDelegate)
954             Вызывает TencentUser->QueryUserInfo(LocalUserNum, UserIds)
956           Иначе
958             Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to create rail id from '%s'"), *UserIdString)
961         Иначе
963           Вызывает UE_LOG_ONLINE(Display, TEXT("Missing UserId"))
966       Иначе
966         Если (FParse::Command(&Cmd, TEXT("QUERYALLFRIENDS")))
969           Объявляет — rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends();
970           Если (RailFriends)
972             Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
973             Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
974             Если (Result == rail::kSuccess)
976               Объявляет — TArray<FUniqueNetIdRef> UserIds;
977               Цикл — for (uint32 Index = 0; Index < Friends.size(); ++Index)
979                 Вызывает UserIds.Emplace(FUniqueNetIdRail::Create(Friends[Index].friend_rail_id))
982               Объявляет — static FDelegateHandle DelegateHandle2;
983               Объявляет — FOnQueryUserInfoCompleteDelegate OnQueryUserInfoCompleteDelegate = FOnQueryUserInfoCompleteDelegate::CreateLambda([this, LocalUserNum, UserIds](int32, bool bSucceeded, const TArray< FUniqueNetIdRef >&, const FString& ErrorString) { if (bSucceeded) { for (const FUniqueNetIdRef& UserId : UserIds) { TSharedPtr<FOnlineUser> OnlineUser = TencentUser->GetUserInfo(LocalUserNum, *UserId); if (OnlineUser.IsValid()) { UE_LOG_ONLINE(Display, TEXT("User %s found"), *UserId->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *OnlineUser->GetUserId()->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *OnlineUser->GetDisplayName()); } else { UE_LOG_ONLINE(Display, TEXT("User %s not found"), *UserId->ToDebugString()); } } } else { UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorString); } TencentUser->ClearOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, DelegateHandle2); });
1009               Записывает в DelegateHandle2 значение TencentUser->AddOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, OnQueryUserInfoCompleteDelegate)
1010               Вызывает TencentUser->QueryUserInfo(LocalUserNum, UserIds)
1012             Иначе
1014               Вызывает UE_LOG_ONLINE(Display, TEXT("GetFriendsList failed %s"), *LexToString(Result))
1017           Иначе
1019             Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get RailFriends"))
1022         Иначе
1024           Записывает в bWasHandled значение false
1027   Иначе
1029     Вызывает UE_LOG_ONLINE(Display, TEXT("You must be logged in first"))
1032 Возвращает bWasHandled
```

<a id="sym-557813"></a>

## FOnlineSubsystemTencent::HandleUsersExecCommands::__anonf669cf9e0802

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 930 · function

```
FOnlineSubsystemTencent::HandleUsersExecCommands::__anonf669cf9e0802(int32, bool bSucceeded, const TArray< FUniqueNetIdRef >&, const FString& ErrorString)
```

Лямбда AST · строки 930–950

```
929 Захват лямбды — [this, LocalUserNum, UserId]
931 Если (bSucceeded)
933   Объявляет — TSharedPtr<FOnlineUser> OnlineUser = TencentUser->GetUserInfo(LocalUserNum, *UserId);
934   Если (OnlineUser.IsValid())
936     Вызывает UE_LOG_ONLINE(Display, TEXT("User %s found"), *UserId->ToDebugString())
937     Вызывает UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *OnlineUser->GetUserId()->ToDebugString())
938     Вызывает UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *OnlineUser->GetDisplayName())
940   Иначе
942     Вызывает UE_LOG_ONLINE(Display, TEXT("User %s not found"), *UserId->ToDebugString())
945 Иначе
947   Вызывает UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorString)
949 Вызывает TencentUser->ClearOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, DelegateHandle1)
```

<a id="sym-557814"></a>

## FOnlineSubsystemTencent::HandleUsersExecCommands::__anonf669cf9e0902

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 984 · function

```
FOnlineSubsystemTencent::HandleUsersExecCommands::__anonf669cf9e0902(int32, bool bSucceeded, const TArray< FUniqueNetIdRef >&, const FString& ErrorString)
```

Лямбда AST · строки 984–1007

```
983 Захват лямбды — [this, LocalUserNum, UserIds]
985 Если (bSucceeded)
987   Перебор — for (const FUniqueNetIdRef& UserId : UserIds)
989     Объявляет — TSharedPtr<FOnlineUser> OnlineUser = TencentUser->GetUserInfo(LocalUserNum, *UserId);
990     Если (OnlineUser.IsValid())
992       Вызывает UE_LOG_ONLINE(Display, TEXT("User %s found"), *UserId->ToDebugString())
993       Вызывает UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *OnlineUser->GetUserId()->ToDebugString())
994       Вызывает UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *OnlineUser->GetDisplayName())
996     Иначе
998       Вызывает UE_LOG_ONLINE(Display, TEXT("User %s not found"), *UserId->ToDebugString())
1002 Иначе
1004   Вызывает UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorString)
1006 Вызывает TencentUser->ClearOnQueryUserInfoCompleteDelegate_Handle(LocalUserNum, DelegateHandle2)
```

<a id="sym-557815"></a>

## FOnlineSubsystemTencent::HandleFriendExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1035 · function

```
bool FOnlineSubsystemTencent::HandleFriendExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1035–1113

```
1037 Объявляет — bool bWasHandled = false;
1038 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
1039   Если (FParse::Command(&Cmd, TEXT("DUMPFRIENDS")))
1041     Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1043       Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
1044       Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
1046       Объявляет — TArray<FUniqueNetIdRef> FriendIds;
1047       Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
1049         Если (Friends[RailIdx].friend_rail_id != rail::kInvalidRailId)
1051           Вызывает FriendIds.Add(FUniqueNetIdRail::Create(Friends[RailIdx].friend_rail_id))
1055       Если (FriendIds.Num() > 0)
1057         Вызывает TencentUser->AddOnQueryUserInfoCompleteDelegate_Handle(0, FOnQueryUserInfoCompleteDelegate::CreateLambda([this](int32 LocalUserNum, bool bWasSuccessful, const TArray<FUniqueNetIdRef>& UserIds, const FString& ErrorStr) { if (bWasSuccessful) { TArray<TSharedRef<FOnlineUser>> OutUsers; this->TencentUser->GetAllUserInfo(0, OutUsers); for (const TSharedRef<FOnlineUser>& User : OutUsers) { UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *User->GetUserId()->ToDebugString()); UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *User->GetDisplayName()); } } else { UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorStr); } }))
1075         Вызывает TencentUser->QueryUserInfo(0, FriendIds)
1078     Записывает в bWasHandled значение true
1080   Иначе
1080     Если (FParse::Command(&Cmd, TEXT("DUMPPLAYEDGAMES")))
1082       Если (rail::IRailFriends* RailFriends = RailSdkWrapper::Get().RailFriends())
1084         Объявляет — rail::RailArray<rail::RailFriendInfo> Friends;
1085         Объявляет — rail::RailResult Result = RailFriends->GetFriendsList(&Friends);
1087         Объявляет — FUniqueNetIdRailPtr LocalUserId = StaticCastSharedPtr<const FUniqueNetIdRail>(GetFirstSignedInUser(TencentIdentity));
1088         Если (LocalUserId.IsValid())
1090           Цикл — for (uint32 RailIdx = 0; RailIdx < Friends.size(); ++RailIdx)
1092             Если (Friends[RailIdx].friend_rail_id != rail::kInvalidRailId)
1094               Если (Friends[RailIdx].friend_rail_id != (rail::RailID)(*LocalUserId))
1096                 Вызывает UE_LOG_ONLINE(Display, TEXT("Query game played with %llu"), Friends[RailIdx].friend_rail_id.get_id())
1097                 Объявляет — FUniqueNetIdRailPtr FriendId = FUniqueNetIdRail::Create(Friends[RailIdx].friend_rail_id);
1098                 Объявляет — FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo* NewTask = new FOnlineAsyncTaskRailQueryFriendPlayedGamesInfo(this, *FriendId, FOnOnlineAsyncTaskRailQueryFriendPlayedGamesComplete::CreateLambda([](const FQueryFriendPlayedGamesTaskResult& Result) { UE_LOG_ONLINE(Display, TEXT("Query game played complete: %s"), *Result.Error.ToLogString()); }));
1102                 Вызывает QueueAsyncTask(NewTask)
1109       Записывает в bWasHandled значение true
1112 Возвращает bWasHandled
```

<a id="sym-557816"></a>

## FOnlineSubsystemTencent::HandleFriendExecCommands::__anonf669cf9e0a02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1058 · function

```
FOnlineSubsystemTencent::HandleFriendExecCommands::__anonf669cf9e0a02(int32 LocalUserNum, bool bWasSuccessful, const TArray<FUniqueNetIdRef>& UserIds, const FString& ErrorStr)
```

Лямбда AST · строки 1058–1073

```
1057 Захват лямбды — [this]
1059 Если (bWasSuccessful)
1061   Объявляет — TArray<TSharedRef<FOnlineUser>> OutUsers;
1062   Вызывает this->TencentUser->GetAllUserInfo(0, OutUsers)
1063   Перебор — for (const TSharedRef<FOnlineUser>& User : OutUsers)
1065     Вызывает UE_LOG_ONLINE(Display, TEXT("  Id: %s"), *User->GetUserId()->ToDebugString())
1066     Вызывает UE_LOG_ONLINE(Display, TEXT("  Display name: %s"), *User->GetDisplayName())
1069 Иначе
1071   Вызывает UE_LOG_ONLINE(Display, TEXT("Query failed with error %s"), *ErrorStr)
```

<a id="sym-557817"></a>

## FOnlineSubsystemTencent::HandleFriendExecCommands::__anonf669cf9e0b02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1099 · function

```
FOnlineSubsystemTencent::HandleFriendExecCommands::__anonf669cf9e0b02(const FQueryFriendPlayedGamesTaskResult& Result)
```

Лямбда AST · строки 1099–1101

```
1098 Захват лямбды — []
1100 Вызывает UE_LOG_ONLINE(Display, TEXT("Query game played complete: %s"), *Result.Error.ToLogString())
```

<a id="sym-557818"></a>

## FOnlineSubsystemTencent::HandleRailSdkWrapperExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1115 · function

```
bool FOnlineSubsystemTencent::HandleRailSdkWrapperExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1115–1184

```
1117 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
1118   Если (FParse::Command(&Cmd, TEXT("LOAD")))
1120     Объявляет — const bool bResult = RailSdkWrapper::Get().Load();
1121     Вызывает UE_LOG_ONLINE(Display, TEXT("RailSdkWrapper Load: %d"), static_cast<int32>(bResult))
1123   Иначе
1123     Если (FParse::Command(&Cmd, TEXT("SHUTDOWN")))
1125       Вызывает RailSdkWrapper::Get().Shutdown()
1126       Вызывает UE_LOG_ONLINE(Display, TEXT("RailSdkWrapper Shutdown"))
1128     Иначе
1128       Если (FParse::Command(&Cmd, TEXT("NEEDRESTART")))
1130         Объявляет — const bool bResult = RailSdkWrapper::Get().RailNeedRestartAppForCheckingEnvironment(rail::RailGameID(RailGameId));
1131         Объявляет — static const TCHAR* NeedsRestartString = TEXT("true (needs restart)");
1132         Объявляет — static const TCHAR* DoesNotNeedRestartString = TEXT("false (does not need restart)");
1133         Объявляет — const TCHAR* LogString = bResult ? NeedsRestartString : DoesNotNeedRestartString;
1134         Вызывает UE_LOG_ONLINE(Display, TEXT("RailNeedRestartAppForCheckingEnvironment: %s for game id %llu"), LogString, RailGameId)
1136       Иначе
1136         Если (FParse::Command(&Cmd, TEXT("INITIALIZE")))
1138           Объявляет — const bool bResult = RailSdkWrapper::Get().RailInitialize();
1139           Вызывает UE_LOG_ONLINE(Display, TEXT("RailInitialize: %d"), static_cast<int32>(bResult))
1141         Иначе
1141           Если (FParse::Command(&Cmd, TEXT("PLAYER")))
1143             Возвращает HandleRailSdkWrapperPlayerExecCommands(InWorld, Cmd, Ar)
1145           Иначе
1145             Если (FParse::Command(&Cmd, TEXT("VERSION")))
1147               Объявляет — rail::IRailGame* const RailGame = RailSdkWrapper::Get().RailGame();
1148               Если (LIKELY(RailGame != nullptr))
1150                 Объявляет — rail::RailString BranchBuildNumber;
1151                 Объявляет — rail::RailResult BranchBuildNumberResult = RailGame->GetBranchBuildNumber(&BranchBuildNumber);
1152                 Если (BranchBuildNumberResult == rail::RailResult::kSuccess)
1154                   Вызывает UE_LOG_ONLINE(Log, TEXT("BranchBuildNumber: %s"), *LexToString(BranchBuildNumber))
1156                 Иначе
1158                   Вызывает UE_LOG_ONLINE(Log, TEXT("BranchBuildNumber error! %s"), *LexToString(BranchBuildNumberResult))
1161                 Объявляет — rail::RailBranchInfo BranchInfo;
1162                 Объявляет — rail::RailResult BranchInfoResult = RailGame->GetCurrentBranchInfo(&BranchInfo);
1163                 Если (BranchInfoResult == rail::RailResult::kSuccess)
1165                   Вызывает UE_LOG_ONLINE(Log, TEXT("GetCurrentBranchInfo: branch_name=%s"), *LexToString(BranchInfo.branch_name))
1166                   Вызывает UE_LOG_ONLINE(Log, TEXT("GetCurrentBranchInfo: branch_type=%s"), *LexToString(BranchInfo.branch_type))
1167                   Вызывает UE_LOG_ONLINE(Log, TEXT("GetCurrentBranchInfo: branch_id=%s"), *LexToString(BranchInfo.branch_id))
1168                   Вызывает UE_LOG_ONLINE(Log, TEXT("GetCurrentBranchInfo: build_number=%s"), *LexToString(BranchInfo.build_number))
1170                 Иначе
1172                   Вызывает UE_LOG_ONLINE(Log, TEXT("GetCurrentBranchInfo error! %s"), *LexToString(BranchInfoResult))
1176             Иначе
1178               Возвращает false
1180   Возвращает true
1181   Ветка препроцессора — #else
1182     Возвращает false
```

<a id="sym-557819"></a>

## FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1186 · function

```
bool FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1186–1255

```
1188 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
1189   Объявляет — rail::IRailFactory* Factory = RailSdkWrapper::Get().RailFactory();
1190   Если (Factory)
1192     Объявляет — rail::IRailPlayer* Player = Factory->RailPlayer();
1193     Если (Player)
1195       Если (FParse::Command(&Cmd, TEXT("INFO")))
1197         Объявляет — const rail::RailID RailId = Player->GetRailID();
1199         Объявляет — rail::RailString RailPlayerName;
1200         Объявляет — rail::RailResult RailPlayerNameResult = Player->GetPlayerName(&RailPlayerName);
1201         Объявляет — const FString PlayerName = LexToString(RailPlayerName);
1203         Объявляет — const bool bAlreadyLoggedIn = Player->AlreadyLoggedIn();
1204         Объявляет — static const TCHAR* LoggedInString = TEXT("true (logged in)");
1205         Объявляет — static const TCHAR* NotLoggedInString = TEXT("false (not logged in)");
1206         Объявляет — const TCHAR* LoggedInLogString = bAlreadyLoggedIn ? LoggedInString : NotLoggedInString;
1208         Объявляет — rail::RailString RailDataPath;
1209         Объявляет — rail::RailResult RailDataPathResult = Player->GetPlayerDataPath(&RailDataPath);
1210         Объявляет — FString DataPath = LexToString(RailDataPath);
1212         Объявляет — const rail::EnumRailPlayerOwnershipType OwnershipType = Player->GetPlayerOwnershipType();
1214         Вызывает UE_LOG_ONLINE(Display, TEXT("ID: %llu (domain %u)"), RailId.get_id(), static_cast<uint32>(RailId.GetDomain()))
1215         Вызывает UE_LOG_ONLINE(Display, TEXT("Name: '%s' (result %s)"), *PlayerName, *LexToString(RailPlayerNameResult))
1216         Вызывает UE_LOG_ONLINE(Display, TEXT("Logged in: %s"), LoggedInLogString)
1217         Вызывает UE_LOG_ONLINE(Display, TEXT("DataPath: '%s' (result %s)"), *DataPath, *LexToString(RailDataPathResult))
1218         Вызывает UE_LOG_ONLINE(Display, TEXT("OwnershipType: %u"), static_cast<uint32>(OwnershipType))
1220       Иначе
1220         Если (FParse::Command(&Cmd, TEXT("ACQUIRESESSIONTICKET")))
1222           Объявляет — const rail::RailID RailId = Player->GetRailID();
1224           Объявляет — FOnlineAsyncTaskRailAcquireSessionTicket::FCompletionDelegate CompletionDelegate;
1225           Вызывает CompletionDelegate.BindLambda([](const FOnlineError& OnlineError, const FString& SessionTicket) { if (OnlineError.WasSuccessful()) { UE_LOG_ONLINE(Display, TEXT("SessionTicket: '%s'"), *SessionTicket); } else { UE_LOG_ONLINE(Display, TEXT("SessionTicket error: '%s'"), *OnlineError.ToLogString()); } })
1235           Вызывает QueueAsyncTask(new FOnlineAsyncTaskRailAcquireSessionTicket(this, RailId, CompletionDelegate))
1237         Иначе
1239           Возвращает false
1242     Иначе
1244       Вызывает UE_LOG_ONLINE(Display, TEXT("Unable to get Player"))
1247   Иначе
1249     Вызывает UE_LOG_ONLINE(Display, TEXT("Unable to get Factory"))
1251   Возвращает true
1252   Ветка препроцессора — #else
1253     Возвращает false
```

<a id="sym-557820"></a>

## FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands::__anonf669cf9e0c02

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1225 · function

```
FOnlineSubsystemTencent::HandleRailSdkWrapperPlayerExecCommands::__anonf669cf9e0c02(const FOnlineError& OnlineError, const FString& SessionTicket)
```

Лямбда AST · строки 1225–1234

```
1225 Захват лямбды — []
1226 Если (OnlineError.WasSuccessful())
1228   Вызывает UE_LOG_ONLINE(Display, TEXT("SessionTicket: '%s'"), *SessionTicket)
1230 Иначе
1232   Вызывает UE_LOG_ONLINE(Display, TEXT("SessionTicket error: '%s'"), *OnlineError.ToLogString())
```

<a id="sym-557821"></a>

## FOnlineSubsystemTencent::GetMessageSanitizer

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1257 · function

```
IMessageSanitizerPtr FOnlineSubsystemTencent::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

AST · строки 1257–1264

```
1259 Ветка препроцессора — #if WITH_TENCENT_RAIL_SDK
1260   Возвращает TencentMessageSanitizer
1261   Ветка препроцессора — #else
1262     Возвращает nullptr
```

<a id="sym-557822"></a>

## FOnlineSubsystemTencent::FOnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1266 · function

```
FOnlineSubsystemTencent::FOnlineSubsystemTencent(FName InInstanceName)
```

AST · строки 1266–1271

```
1267 Инициализирует — : FOnlineSubsystemImpl(TENCENT_SUBSYSTEM, InInstanceName) , OnlineAsyncTaskThreadRunnable(nullptr) , OnlineAsyncTaskThread(nullptr)
1270 Пустое тело функции.
```

<a id="sym-557823"></a>

## FOnlineSubsystemTencent::~FOnlineSubsystemTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineSubsystemTencent.cpp, строка 1273 · function

```
FOnlineSubsystemTencent::~FOnlineSubsystemTencent()
```

AST · строки 1273–1275

```
1274 Пустое тело функции.
```

<a id="sym-557824"></a>

## FOnlineUserTencent::FOnlineUserTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 17 · function

```
FOnlineUserTencent::FOnlineUserTencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 17–20

```
18 Инициализирует — : Subsystem(InSubsystem)
19 Пустое тело функции.
```

<a id="sym-557825"></a>

## FOnlineUserTencent::QueryUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 22 · function

```
bool FOnlineUserTencent::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

AST · строки 22–52

```
24 Объявляет — FOnlineError Error(EOnlineErrorResult::Unknown);
26 Объявляет — FUniqueNetIdPtr LocalUserId = Subsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum);
27 Если (LocalUserId.IsValid())
29   Вызывает StartNextQueryUserInfo(LocalUserNum, LocalUserId.ToSharedRef(), UserIds, 0)
30   Записывает в Error значение FOnlineError::Success()
32 Иначе
34   Вызывает Error.SetFromErrorCode(FString::Printf(TEXT("Invalid user %d"), LocalUserNum))
37 Объявляет — const bool bSucceeded = Error.WasSuccessful();
38 Если (!bSucceeded)
40   Вызывает UE_LOG_ONLINE_USER(Warning, TEXT("FOnlineUserTencent::QueryUserInfo: %s"), *Error.ToLogString())
41   Объявляет — TWeakPtr<FOnlineUserTencent, ESPMode::ThreadSafe> WeakThisPtr(AsShared());
42   Вызывает Subsystem->ExecuteNextTick([WeakThisPtr, LocalUserNum, MovedError = MoveTemp(Error), UserIds]() { const FOnlineUserTencentPtr This = WeakThisPtr.Pin(); if (This.IsValid()) { This->TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, MovedError.WasSuccessful(), UserIds, MovedError.GetErrorCode()); } })
51 Возвращает bSucceeded
```

<a id="sym-557826"></a>

## FOnlineUserTencent::QueryUserInfo::__anonf659188e0102

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 43 · function

```
FOnlineUserTencent::QueryUserInfo::__anonf659188e0102()
```

Лямбда AST · строки 43–49

```
42 Захват лямбды — [WeakThisPtr, LocalUserNum, MovedError = MoveTemp(Error), UserIds]
44 Объявляет — const FOnlineUserTencentPtr This = WeakThisPtr.Pin();
45 Если (This.IsValid())
47   Вызывает This->TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, MovedError.WasSuccessful(), UserIds, MovedError.GetErrorCode())
```

<a id="sym-557827"></a>

## FOnlineUserTencent::StartNextQueryUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 54 · function

```
void FOnlineUserTencent::StartNextQueryUserInfo(int32 LocalUserNum,FUniqueNetIdRef LocalUserId,TArray<FUniqueNetIdRef> UserIds,int32 UserIdsQueriedCount)
```

AST · строки 54–67

```
56 Объявляет — TArray<FUniqueNetIdRef> UserIdsSubset;
57 Объявляет — int32 UserIdx = 0;
58 Цикл — for (; (UserIdsQueriedCount + UserIdx) < UserIds.Num() && UserIdx < TENCENT_MAX_USERS_PER_QUERY; ++UserIdx)
60   Вызывает UserIdsSubset.Emplace(UserIds[UserIdsQueriedCount + UserIdx])
63 Объявляет — FOnOnlineAsyncTaskRailGetUsersInfoComplete CompletionDelegate;
64 Вызывает CompletionDelegate.BindThreadSafeSP(this, &FOnlineUserTencent::QueryUserInfo_Complete, LocalUserNum, LocalUserId, UserIds, UserIdsQueriedCount + UserIdx)
65 Объявляет — FOnlineAsyncTaskRailGetUsersInfo* AsyncTask = new FOnlineAsyncTaskRailGetUsersInfo(Subsystem, UserIdsSubset, CompletionDelegate);
66 Вызывает Subsystem->QueueAsyncTask(AsyncTask)
```

<a id="sym-557828"></a>

## FOnlineUserTencent::QueryUserInfo_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 69 · function

```
void FOnlineUserTencent::QueryUserInfo_Complete(const FGetUsersInfoTaskResult & TaskResult,int32 LocalUserNum,FUniqueNetIdRef LocalUserId,TArray<FUniqueNetIdRef> UserIds,int32 UserIdsQueriedCount)
```

AST · строки 69–98

```
71 Если (TaskResult.Error.WasSuccessful())
73   Объявляет — TArray<FOnlineUserInfoTencentRef>& UsersArray = Users.FindOrAdd(LocalUserId);
74   Перебор — for (const FOnlineUserInfoTencentRef& NewUser : TaskResult.UserInfos)
76     Объявляет — const int32 ExistingIndex = UsersArray.IndexOfByPredicate([&NewUser](const FOnlineUserInfoTencentRef& Element) -> bool { return *Element->GetUserId() == *NewUser->GetUserId(); });
79     Если (ExistingIndex != INDEX_NONE)
82       Записывает в UsersArray[ExistingIndex] значение NewUser
84     Иначе
86       Вызывает UsersArray.Emplace(NewUser)
90 Если (TaskResult.Error.WasSuccessful() && UserIdsQueriedCount < UserIds.Num())
92   Вызывает StartNextQueryUserInfo(LocalUserNum, LocalUserId, UserIds, UserIdsQueriedCount)
94 Иначе
96   Вызывает TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, TaskResult.Error.WasSuccessful(), UserIds, TaskResult.Error.GetErrorCode())
```

<a id="sym-557829"></a>

## FOnlineUserTencent::QueryUserInfo_Complete::__anonf659188e0202

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 76 · function

```
bool FOnlineUserTencent::QueryUserInfo_Complete::__anonf659188e0202(const FOnlineUserInfoTencentRef& Element)
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — [&NewUser]
77 Возвращает *Element->GetUserId() == *NewUser->GetUserId()
```

<a id="sym-557830"></a>

## FOnlineUserTencent::GetAllUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 100 · function

```
bool FOnlineUserTencent::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<FOnlineUser>> & OutUsers)
```

AST · строки 100–118

```
102 Объявляет — bool bValid = false;
103 Объявляет — FUniqueNetIdPtr LocalUserId = Subsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum);
104 Если (LocalUserId.IsValid())
106   Объявляет — TArray<FOnlineUserInfoTencentRef>* UsersForLocalUser = Users.Find(LocalUserId.ToSharedRef());
107   Если (UsersForLocalUser)
109     Вызывает OutUsers.Reserve(OutUsers.Num() + UsersForLocalUser->Num())
110     Перебор — for (const FOnlineUserInfoTencentRef& UserInfo : *UsersForLocalUser)
112       Вызывает OutUsers.Add(UserInfo)
115   Записывает в bValid значение true
117 Возвращает bValid
```

<a id="sym-557831"></a>

## FOnlineUserTencent::GetUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 120 · function

```
TSharedPtr<FOnlineUser> FOnlineUserTencent::GetUserInfo(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 120–139

```
122 Объявляет — TSharedPtr<FOnlineUser> Result;
123 Объявляет — FUniqueNetIdPtr LocalUserId = Subsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum);
124 Если (LocalUserId.IsValid())
126   Объявляет — TArray<FOnlineUserInfoTencentRef>* UsersForLocalUser = Users.Find(LocalUserId.ToSharedRef());
127   Если (UsersForLocalUser)
129     Объявляет — FOnlineUserInfoTencentRef* FoundUser = UsersForLocalUser->FindByPredicate([&UserId](const FOnlineUserInfoTencentRef& UserInfo) -> bool { return *UserInfo->GetUserId() == UserId; });
132     Если (FoundUser)
134       Записывает в Result значение *FoundUser
138 Возвращает Result
```

<a id="sym-557832"></a>

## FOnlineUserTencent::GetUserInfo::__anonf659188e0302

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 129 · function

```
bool FOnlineUserTencent::GetUserInfo::__anonf659188e0302(const FOnlineUserInfoTencentRef& UserInfo)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [&UserId]
130 Возвращает *UserInfo->GetUserId() == UserId
```

<a id="sym-557833"></a>

## FOnlineUserTencent::QueryUserIdMapping

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 141 · function

```
bool FOnlineUserTencent::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayName,const FOnQueryUserMappingComplete & CompletionDelegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–145

```
144 Возвращает false
```

<a id="sym-557834"></a>

## FOnlineUserTencent::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 147 · function

```
bool FOnlineUserTencent::QueryExternalIdMappings(const FUniqueNetId & LocalUserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–151

```
150 Возвращает false
```

<a id="sym-557835"></a>

## FOnlineUserTencent::GetExternalIdMappings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 153 · function

```
void FOnlineUserTencent::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

AST · строки 153–157

```
156 Вызывает OutIds.SetNum(ExternalIds.Num())
```

<a id="sym-557836"></a>

## FOnlineUserTencent::GetExternalIdMapping

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.cpp, строка 159 · function

```
FUniqueNetIdPtr FOnlineUserTencent::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

AST · строки 159–164

```
162 Объявляет — FUniqueNetIdPtr Result;
163 Возвращает Result
```

<a id="sym-557837"></a>

## FOnlineUserInfoTencent::FOnlineUserInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 18 · prototype

```
FOnlineUserInfoTencent::FOnlineUserInfoTencent()
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557838"></a>

## FOnlineUserInfoTencent::FOnlineUserInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 19 · function

```
FOnlineUserInfoTencent::FOnlineUserInfoTencent(const FUniqueNetIdRef & InUserId)
```

AST · строки 19–19

```
19 Инициализирует — : UserId(InUserId)
19 Пустое тело функции.
```

<a id="sym-557839"></a>

## FOnlineUserInfoTencent::~FOnlineUserInfoTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 20 · prototype

```
FOnlineUserInfoTencent::~FOnlineUserInfoTencent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557840"></a>

## FOnlineUserInfoTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 23 · function

```
FUniqueNetIdRef FOnlineUserInfoTencent::GetUserId() const
```

AST · строки 23–23

```
23 Возвращает UserId
```

<a id="sym-557841"></a>

## FOnlineUserInfoTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 24 · function

```
FString FOnlineUserInfoTencent::GetRealName() const
```

AST · строки 24–29

```
26 Объявляет — FString RealName;
27 Вызывает GetUserAttribute(USER_ATTR_REALNAME, RealName)
28 Возвращает RealName
```

<a id="sym-557842"></a>

## FOnlineUserInfoTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 30 · function

```
FString FOnlineUserInfoTencent::GetDisplayName(const FString & Platform=FString ()) const
```

AST · строки 30–35

```
32 Объявляет — FString DisplayName;
33 Вызывает GetUserAttribute(USER_ATTR_DISPLAYNAME, DisplayName)
34 Возвращает DisplayName
```

<a id="sym-557843"></a>

## FOnlineUserInfoTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 36 · function

```
bool FOnlineUserInfoTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 36–44

```
38 Объявляет — const FString* AttributeVal = UserAttributes.Find(AttrName);
39 Если (AttributeVal)
41   Записывает в OutAttrValue значение *AttributeVal
43 Возвращает AttributeVal != nullptr
```

<a id="sym-557844"></a>

## FOnlineUserInfoTencent::SetUserLocalAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 45 · function

```
bool FOnlineUserInfoTencent::SetUserLocalAttribute(const FString & AttrName,const FString & InAttrValue)
```

AST · строки 45–49

```
47 Вызывает UserAttributes.Emplace(AttrName, InAttrValue)
48 Возвращает true
```

<a id="sym-557845"></a>

## FOnlineUserInfoTencent::Emplace

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 61 · prototype

```
UserAttributes. FOnlineUserInfoTencent::Emplace(MoveTemp (AttrName),MoveTemp (AttrVal))
```

Реализация для этой записи пока не установлена.

<a id="sym-557846"></a>

## FOnlineUserTencent::FOnlineUserTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 85 · prototype

```
FOnlineUserTencent::FOnlineUserTencent()
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557847"></a>

## FOnlineUserTencent::FOnlineUserTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 86 · prototype

```
FOnlineUserTencent::FOnlineUserTencent(FOnlineSubsystemTencent * InSubsystem)
```

[Разбор связанной реализации](symbols-0558.md#sym-557824)

<a id="sym-557848"></a>

## FOnlineUserTencent::~FOnlineUserTencent

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 87 · prototype

```
FOnlineUserTencent::~FOnlineUserTencent()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557849"></a>

## FOnlineUserTencent::QueryUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 90 · prototype

```
bool FOnlineUserTencent::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

[Разбор связанной реализации](symbols-0558.md#sym-557825)

Комментарий исходника

```
~ Begin IOnlineUser interface
```

<a id="sym-557850"></a>

## FOnlineUserTencent::GetAllUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 91 · prototype

```
bool FOnlineUserTencent::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<FOnlineUser>> & OutUsers)
```

[Разбор связанной реализации](symbols-0558.md#sym-557830)

<a id="sym-557851"></a>

## FOnlineUserTencent::GetUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 92 · prototype

```
TSharedPtr<FOnlineUser> FOnlineUserTencent::GetUserInfo(int32 LocalUserNum,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557831)

<a id="sym-557852"></a>

## FOnlineUserTencent::QueryUserIdMapping

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 93 · prototype

```
bool FOnlineUserTencent::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate=FOnQueryUserMappingComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557833)

<a id="sym-557853"></a>

## FOnlineUserTencent::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 94 · prototype

```
bool FOnlineUserTencent::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate=FOnQueryExternalIdMappingsComplete ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557834)

<a id="sym-557854"></a>

## FOnlineUserTencent::GetExternalIdMappings

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 95 · prototype

```
void FOnlineUserTencent::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

[Разбор связанной реализации](symbols-0558.md#sym-557835)

<a id="sym-557855"></a>

## FOnlineUserTencent::GetExternalIdMapping

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 96 · prototype

```
FUniqueNetIdPtr FOnlineUserTencent::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557836)

<a id="sym-557856"></a>

## FOnlineUserTencent::StartNextQueryUserInfo

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 100 · prototype

```
void FOnlineUserTencent::StartNextQueryUserInfo(int32 LocalUserNum,FUniqueNetIdRef LocalUserId,TArray<FUniqueNetIdRef> UserIds,int32 UserIdsQueriedCount)
```

[Разбор связанной реализации](symbols-0558.md#sym-557827)

<a id="sym-557857"></a>

## FOnlineUserTencent::QueryUserInfo_Complete

Plugins/Online/OnlineSubsystemTencent/Source/Private/OnlineUserTencent.h, строка 101 · prototype

```
void FOnlineUserTencent::QueryUserInfo_Complete(const FGetUsersInfoTaskResult & TaskResult,int32 LocalUserNum,FUniqueNetIdRef LocalUserId,TArray<FUniqueNetIdRef> UserIds,int32 UserIdsQueriedCount)
```

[Разбор связанной реализации](symbols-0558.md#sym-557828)

<a id="sym-557858"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 12 · function

```
FString LexToString(const rail::RailSystemState State)
```

AST · строки 12–32

```
14 Выбор ветви — switch (State)
16   Ветка rail::RailSystemState::kSystemStateUnknown
17     Возвращает TEXT("kSystemStateUnknown")
19   Ветка rail::RailSystemState::kSystemStatePlatformOnline
20     Возвращает TEXT("kSystemStatePlatformOnline")
21   Ветка rail::RailSystemState::kSystemStatePlatformOffline
22     Возвращает TEXT("kSystemStatePlatformOffline")
23   Ветка rail::RailSystemState::kSystemStatePlatformExit
24     Возвращает TEXT("kSystemStatePlatformExit")
26   Ветка rail::RailSystemState::kSystemStatePlayerOwnershipExpired
27     Возвращает TEXT("kSystemStatePlayerOwnershipExpired")
28   Ветка rail::RailSystemState::kSystemStatePlayerOwnershipActivated
29     Возвращает TEXT("kSystemStatePlayerOwnershipActivated")
31 Возвращает FString::Printf(TEXT("Invalid: %u"), static_cast<uint32>(State))
```

<a id="sym-557859"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 34 · function

```
FString LexToString(const rail::RailResult InResult)
```

AST · строки 34–43

```
36 Объявляет — rail::RailString ErrorStr;
37 Если (rail::IRailUtils* RailUtils = RailSdkWrapper::Get().RailUtils())
39   Вызывает RailUtils->GetErrorString(InResult, &ErrorStr)
42 Возвращает LexToString(ErrorStr)
```

<a id="sym-557860"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 45 · function

```
FString LexToString(const rail::EnumRailPlayerOnLineState PlayerOnlineState)
```

AST · строки 45–63

```
47 Выбор ветви — switch (PlayerOnlineState)
49   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateUnknown
50     Возвращает TEXT("Unknown")
51   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateOffLine
52     Возвращает TEXT("Offline")
53   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateOnLine
54     Возвращает TEXT("Online")
55   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateBusy
56     Возвращает TEXT("Busy")
57   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateLeave
58     Возвращает TEXT("Leave")
59   Ветка rail::EnumRailPlayerOnLineState::kRailOnlineStateGameDefinePlayingState
60     Возвращает TEXT("GameDefinePlayingState")
62 Возвращает FString::Printf(TEXT("(Invalid:%d)"), static_cast<int32>(PlayerOnlineState))
```

<a id="sym-557861"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 65 · function

```
FString LexToString(const rail::EnumRailUsersInviteType InviteType)
```

AST · строки 65–75

```
67 Выбор ветви — switch (InviteType)
69   Ветка rail::EnumRailUsersInviteType::kRailUsersInviteTypeGame
70     Возвращает TEXT("InviteGame")
71   Ветка rail::EnumRailUsersInviteType::kRailUsersInviteTypeRoom
72     Возвращает TEXT("InviteRoom")
74 Возвращает FString::Printf(TEXT("(Invalid:%d)"), static_cast<int32>(InviteType))
```

<a id="sym-557862"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 77 · function

```
FString LexToString(const rail::EnumRailUsersInviteResponseType ResponseType)
```

AST · строки 77–93

```
79 Выбор ветви — switch (ResponseType)
81   Ветка rail::EnumRailUsersInviteResponseType::kRailInviteResponseTypeUnknown
82     Возвращает TEXT("ResponseUnknown")
83   Ветка rail::EnumRailUsersInviteResponseType::kRailInviteResponseTypeAccepted
84     Возвращает TEXT("ResponseAccepted")
85   Ветка rail::EnumRailUsersInviteResponseType::kRailInviteResponseTypeRejected
86     Возвращает TEXT("ResponseRejected")
87   Ветка rail::EnumRailUsersInviteResponseType::kRailInviteResponseTypeIgnore
88     Возвращает TEXT("ResponseIgnore")
89   Ветка rail::EnumRailUsersInviteResponseType::kRailInviteResponseTypeTimeout
90     Возвращает TEXT("ResponseTimeout")
92 Возвращает FString::Printf(TEXT("(Invalid:%d)"), static_cast<int32>(ResponseType))
```

<a id="sym-557863"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 95 · function

```
FString LexToString(const rail::RailFriendPlayedGamePlayState PlayState)
```

AST · строки 95–105

```
97 Выбор ветви — switch (PlayState)
99   Ветка rail::RailFriendPlayedGamePlayState::kRailFriendPlayedGamePlayStatePlaying
100     Возвращает TEXT("Playing")
101   Ветка rail::RailFriendPlayedGamePlayState::kRailFriendPlayedGamePlayStatePlayed
102     Возвращает TEXT("Played")
104 Возвращает FString::Printf(TEXT("(Invalid:%d)"), static_cast<int32>(PlayState))
```

<a id="sym-557864"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 107 · function

```
FString LexToString(const rail::EnumRailAssetState AssetState)
```

AST · строки 107–117

```
109 Выбор ветви — switch (AssetState)
111   Ветка rail::EnumRailAssetState::kRailAssetStateNormal
112     Возвращает TEXT("Normal")
113   Ветка rail::EnumRailAssetState::kRailAssetStateInConsume
114     Возвращает TEXT("Consumed")
116 Возвращает FString::Printf(TEXT("(Invalid:%d)"), static_cast<int32>(AssetState))
```

<a id="sym-557865"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 119 · function

```
FString LexToString(const rail::RailString & RailString)
```

AST · строки 119–123

```
121 Объявляет — FUTF8ToTCHAR Converter(RailString.c_str(), RailString.size());
122 Возвращает FString::ConstructFromPtrSize(Converter.Get(), Converter.Length())
```

<a id="sym-557866"></a>

## ToRailString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.cpp, строка 125 · function

```
void ToRailString(const FString & Str,rail::RailString & OutString)
```

AST · строки 125–129

```
127 Объявляет — FTCHARToUTF8 Converter(*Str, Str.Len());
128 Вызывает OutString.assign(Converter.Get(), Converter.Length())
```

<a id="sym-557867"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 27 · prototype

```
LexToString(const rail::RailSystemState State)
```

Реализация для этой записи пока не установлена.

<a id="sym-557868"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 28 · prototype

```
FString LexToString(const rail::RailResult Result)
```

[Разбор связанной реализации](symbols-0558.md#sym-557859)

<a id="sym-557869"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 29 · prototype

```
FString LexToString(const rail::EnumRailPlayerOnLineState PlayerOnlineState)
```

[Разбор связанной реализации](symbols-0558.md#sym-557860)

<a id="sym-557870"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 30 · prototype

```
FString LexToString(const rail::EnumRailUsersInviteType InviteType)
```

[Разбор связанной реализации](symbols-0558.md#sym-557861)

<a id="sym-557871"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 31 · prototype

```
FString LexToString(const rail::EnumRailUsersInviteResponseType ResponseType)
```

[Разбор связанной реализации](symbols-0558.md#sym-557862)

<a id="sym-557872"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 32 · prototype

```
FString LexToString(const rail::RailFriendPlayedGamePlayState PlayState)
```

[Разбор связанной реализации](symbols-0558.md#sym-557863)

<a id="sym-557873"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 33 · prototype

```
FString LexToString(const rail::EnumRailAssetState AssetState)
```

[Разбор связанной реализации](symbols-0558.md#sym-557864)

<a id="sym-557874"></a>

## LexToString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 35 · prototype

```
FString LexToString(const rail::RailString & RailString)
```

[Разбор связанной реализации](symbols-0558.md#sym-557865)

<a id="sym-557875"></a>

## ToRailString

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSDK.h, строка 37 · prototype

```
void ToRailString(const FString & Str,rail::RailString & OutString)
```

[Разбор связанной реализации](symbols-0558.md#sym-557866)

<a id="sym-557876"></a>

## RailSdkWrapper::RailSdkWrapper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 20 · function

```
RailSdkWrapper::RailSdkWrapper()
```

AST · строки 20–23

```
21 Инициализирует — : bIsInitialized(false)
22 Пустое тело функции.
```

<a id="sym-557877"></a>

## RailSdkWrapper::~RailSdkWrapper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 25 · function

```
RailSdkWrapper::~RailSdkWrapper()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Shutdown()
```

<a id="sym-557878"></a>

## RailSdkWrapper::Get

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 30 · function

```
RailSdkWrapper & RailSdkWrapper::Get()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static RailSdkWrapper Singleton;
33 Возвращает Singleton
```

<a id="sym-557879"></a>

## RailSdkWrapper::Load

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 36 · function

```
bool RailSdkWrapper::Load()
```

AST · строки 36–50

```
38 Если (!RailSdkDll.IsLoaded())
40   Вызывает RailSdkDll.Load( FPaths::Combine(*FPaths::ProjectDir(), TEXT("Binaries/ThirdParty/Tencent/")), RAIL_SDK_MODULE_NAME )
45 Иначе
47   Вызывает UE_LOG_ONLINE(Log, TEXT("Rail SDK is already loaded"))
49 Возвращает RailSdkDll.IsLoaded()
```

<a id="sym-557880"></a>

## RailSdkWrapper::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 52 · function

```
void RailSdkWrapper::Shutdown()
```

Передаёт управление RailSdkDll.Unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–56

```
55 Вызывает RailSdkDll.Unload()
```

<a id="sym-557881"></a>

## GetLaunchArgs

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 59 · function

```
bool GetLaunchArgs(int32 & argc,ANSICHAR ** & argv)
```

AST с фрагментами · строки 59–76

```
61 Ветка препроцессора — #if PLATFORM_WINDOWS
62   Объявляет — LPWSTR* szArglist = ::CommandLineToArgvW(FCommandLine::Get(), &argc);
63   Если (szArglist != nullptr)
65     Записывает в argv значение new ANSICHAR
66     Цикл — for (int i = 0; i < argc; i++)
68       Объявляет — FTCHARToUTF8 UTF8LanguageString(szArglist[i]);
69       Записывает в argv[i] значение new ANSICHAR[UTF8LanguageString.Length() + 1]
70       Вызывает FMemory::Memcpy((void*)argv[i], UTF8LanguageString.Get(), UTF8LanguageString.Length() + 1)
72     Возвращает true
75 Возвращает false
```

<a id="sym-557882"></a>

## FreeLaunchArgs

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 79 · function

```
void FreeLaunchArgs(int32 argc,ANSICHAR ** argv)
```

AST · строки 79–86

```
81 Цикл — for (int i = 0; i < argc; i++)
83   Операция — delete[] argv[i]
85 Операция — delete[] argv
```

<a id="sym-557883"></a>

## RailSdkWrapper::RailNeedRestartAppForCheckingEnvironment

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 88 · function

```
bool RailSdkWrapper::RailNeedRestartAppForCheckingEnvironment(rail::RailGameID game_id)
```

AST · строки 88–103

```
90 Объявляет — bool bResult = false;
91 Если (RailSdkDll.IsLoaded())
93   Объявляет — int32 argc = 0;
94   Объявляет — ANSICHAR** argv = nullptr;
95   Вызывает GetLaunchArgs(argc, argv)
97   Записывает в bResult значение rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailNeedRestartAppForCheckingEnvironment(game_id, argc, (const char**)argv)
100   Вызывает FreeLaunchArgs(argc, argv)
102 Возвращает bResult
```

<a id="sym-557884"></a>

## RailSdkWrapper::RailInitialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 105 · function

```
bool RailSdkWrapper::RailInitialize()
```

AST · строки 105–116

```
107 Если (!bIsInitialized)
109   Если (RailSdkDll.IsLoaded())
111     Записывает в bIsInitialized значение rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailInitialize()
115 Возвращает bIsInitialized
```

<a id="sym-557885"></a>

## RailSdkWrapper::RailFireEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 118 · function

```
void RailSdkWrapper::RailFireEvents()
```

AST · строки 118–125

```
120 Если (RailSdkDll.IsLoaded())
122   Вызывает rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailFireEvents()
```

<a id="sym-557886"></a>

## RailSdkWrapper::RailFinalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 127 · function

```
void RailSdkWrapper::RailFinalize()
```

AST · строки 127–134

```
129 Если (RailSdkDll.IsLoaded())
131   Вызывает rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailFinalize()
```

<a id="sym-557887"></a>

## RailSdkWrapper::RailFactory

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 136 · function

```
rail::IRailFactory * RailSdkWrapper::RailFactory() const
```

AST · строки 136–145

```
138 Если (RailSdkDll.IsLoaded())
140   Возвращает rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailFactory()
144 Возвращает nullptr
```

<a id="sym-557888"></a>

## RailSdkWrapper::RailUtils

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 147 · function

```
rail::IRailUtils * RailSdkWrapper::RailUtils() const
```

AST · строки 147–173

```
149 Объявляет — rail::IRailUtils* Utils = nullptr;
151 Если (IsInitialized())
153   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
155     Записывает в Utils значение RailFactory->RailUtils()
157   Иначе
159     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
162 Иначе
164   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
167 Если (!Utils)
169   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailUtils found!"))
172 Возвращает Utils
```

<a id="sym-557889"></a>

## RailSdkWrapper::RailFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 175 · function

```
rail::IRailFriends * RailSdkWrapper::RailFriends() const
```

AST · строки 175–201

```
177 Объявляет — rail::IRailFriends* Friends = nullptr;
179 Если (IsInitialized())
181   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
183     Записывает в Friends значение RailFactory->RailFriends()
185   Иначе
187     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
190 Иначе
192   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
195 Если (!Friends)
197   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFriends found!"))
200 Возвращает Friends
```

<a id="sym-557890"></a>

## RailSdkWrapper::RailPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 203 · function

```
rail::IRailPlayer * RailSdkWrapper::RailPlayer() const
```

AST · строки 203–229

```
205 Объявляет — rail::IRailPlayer* Player = nullptr;
207 Если (IsInitialized())
209   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
211     Записывает в Player значение RailFactory->RailPlayer()
213   Иначе
215     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
218 Иначе
220   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
223 Если (!Player)
225   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailPlayer found!"))
228 Возвращает Player
```

<a id="sym-557891"></a>

## RailSdkWrapper::RailUsersHelper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 231 · function

```
rail::IRailUsersHelper * RailSdkWrapper::RailUsersHelper() const
```

AST · строки 231–257

```
233 Объявляет — rail::IRailUsersHelper* Users = nullptr;
235 Если (IsInitialized())
237   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
239     Записывает в Users значение RailFactory->RailUsersHelper()
241   Иначе
243     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
246 Иначе
248   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
251 Если (!Users)
253   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailUsersHelper found!"))
256 Возвращает Users
```

<a id="sym-557892"></a>

## RailSdkWrapper::RailInGamePurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 259 · function

```
rail::IRailInGamePurchase * RailSdkWrapper::RailInGamePurchase() const
```

AST · строки 259–285

```
261 Объявляет — rail::IRailInGamePurchase* InGamePurchase = nullptr;
263 Если (IsInitialized())
265   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
267     Записывает в InGamePurchase значение RailFactory->RailInGamePurchase()
269   Иначе
271     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
274 Иначе
276   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
279 Если (!InGamePurchase)
281   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailInGamePurchase found!"))
284 Возвращает InGamePurchase
```

<a id="sym-557893"></a>

## RailSdkWrapper::RailAssets

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 287 · function

```
rail::IRailAssets * RailSdkWrapper::RailAssets() const
```

AST · строки 287–320

```
289 Объявляет — rail::IRailAssets* Assets = nullptr;
291 Если (IsInitialized())
293   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
295     Если (rail::IRailAssetsHelper* const AssetsHelper = RailFactory->RailAssetsHelper())
297       Записывает в Assets значение AssetsHelper->OpenAssets()
299     Иначе
301       Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailAssetsHelper found!"))
304   Иначе
306     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
309 Иначе
311   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
314 Если (!Assets)
316   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailAssets found!"))
319 Возвращает Assets
```

<a id="sym-557894"></a>

## RailSdkWrapper::RailGame

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 322 · function

```
rail::IRailGame * RailSdkWrapper::RailGame() const
```

AST · строки 322–348

```
324 Объявляет — rail::IRailGame* Game = nullptr;
326 Если (IsInitialized())
328   Если (rail::IRailFactory* const RailFactory = RailSdkWrapper::RailFactory())
330     Записывает в Game значение RailFactory->RailGame()
332   Иначе
334     Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailFactory found!"))
337 Иначе
339   Вызывает UE_LOG_ONLINE(Log, TEXT("RailSDK not initialized!"))
342 Если (!Game)
344   Вызывает UE_LOG_ONLINE(Log, TEXT("No IRailGame found!"))
347 Возвращает Game
```

<a id="sym-557895"></a>

## RailSdkWrapper::RailRegisterEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 350 · function

```
void RailSdkWrapper::RailRegisterEvent(rail::RAIL_EVENT_ID event_id,rail::IRailEvent * event_handler)
```

AST · строки 350–357

```
352 Если (RailSdkDll.IsLoaded())
354   Вызывает rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailRegisterEvent(event_id, event_handler)
```

<a id="sym-557896"></a>

## RailSdkWrapper::RailUnregisterEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.cpp, строка 359 · function

```
void RailSdkWrapper::RailUnregisterEvent(rail::RAIL_EVENT_ID event_id,rail::IRailEvent * event_handler)
```

AST · строки 359–366

```
361 Если (RailSdkDll.IsLoaded())
363   Вызывает rail::helper::Invoker((HMODULE)RailSdkDll.GetDllHandle()) .RailUnregisterEvent(event_id, event_handler)
```

<a id="sym-557897"></a>

## RailSdkWrapper::~RailSdkWrapper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 17 · prototype

```
RailSdkWrapper::~RailSdkWrapper()
```

[Разбор связанной реализации](symbols-0558.md#sym-557877)

<a id="sym-557898"></a>

## RailSdkWrapper::Get

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 18 · prototype

```
RailSdkWrapper & RailSdkWrapper::Get()
```

[Разбор связанной реализации](symbols-0558.md#sym-557878)

<a id="sym-557899"></a>

## RailSdkWrapper::RailNeedRestartAppForCheckingEnvironment

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 21 · prototype

```
bool RailSdkWrapper::RailNeedRestartAppForCheckingEnvironment(rail::RailGameID game_id)
```

[Разбор связанной реализации](symbols-0558.md#sym-557883)

Комментарий исходника

```
Wrappers for main entry points for Rail SDK
```

<a id="sym-557900"></a>

## RailSdkWrapper::RailInitialize

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 22 · prototype

```
bool RailSdkWrapper::RailInitialize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557884)

<a id="sym-557901"></a>

## RailSdkWrapper::RailFireEvents

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 23 · prototype

```
void RailSdkWrapper::RailFireEvents()
```

[Разбор связанной реализации](symbols-0558.md#sym-557885)

<a id="sym-557902"></a>

## RailSdkWrapper::RailFinalize

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 24 · prototype

```
void RailSdkWrapper::RailFinalize()
```

[Разбор связанной реализации](symbols-0558.md#sym-557886)

<a id="sym-557903"></a>

## RailSdkWrapper::RailRegisterEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 25 · prototype

```
void RailSdkWrapper::RailRegisterEvent(rail::RAIL_EVENT_ID event_id,rail::IRailEvent * event_handler)
```

[Разбор связанной реализации](symbols-0558.md#sym-557895)

<a id="sym-557904"></a>

## RailSdkWrapper::RailUnregisterEvent

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 26 · prototype

```
void RailSdkWrapper::RailUnregisterEvent(rail::RAIL_EVENT_ID event_id,rail::IRailEvent * event_handler)
```

[Разбор связанной реализации](symbols-0558.md#sym-557896)

<a id="sym-557905"></a>

## RailSdkWrapper::IsInitialized

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 28 · function

```
bool RailSdkWrapper::IsInitialized() const
```

AST · строки 28–28

```
28 Возвращает bIsInitialized
```

<a id="sym-557906"></a>

## RailSdkWrapper::RailFactory

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 30 · prototype

```
rail::IRailFactory * RailSdkWrapper::RailFactory() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557887)

<a id="sym-557907"></a>

## RailSdkWrapper::RailFriends

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 31 · prototype

```
rail::IRailFriends * RailSdkWrapper::RailFriends() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557889)

<a id="sym-557908"></a>

## RailSdkWrapper::RailPlayer

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 32 · prototype

```
rail::IRailPlayer * RailSdkWrapper::RailPlayer() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557890)

<a id="sym-557909"></a>

## RailSdkWrapper::RailUtils

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 33 · prototype

```
rail::IRailUtils * RailSdkWrapper::RailUtils() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557888)

<a id="sym-557910"></a>

## RailSdkWrapper::RailUsersHelper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 34 · prototype

```
rail::IRailUsersHelper * RailSdkWrapper::RailUsersHelper() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557891)

<a id="sym-557911"></a>

## RailSdkWrapper::RailInGamePurchase

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 35 · prototype

```
rail::IRailInGamePurchase * RailSdkWrapper::RailInGamePurchase() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557892)

<a id="sym-557912"></a>

## RailSdkWrapper::RailAssets

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 36 · prototype

```
rail::IRailAssets * RailSdkWrapper::RailAssets() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557893)

<a id="sym-557913"></a>

## RailSdkWrapper::RailGame

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 37 · prototype

```
rail::IRailGame * RailSdkWrapper::RailGame() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557894)

<a id="sym-557914"></a>

## RailSdkWrapper::RailSdkWrapper

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 41 · prototype

```
RailSdkWrapper::RailSdkWrapper()
```

[Разбор связанной реализации](symbols-0558.md#sym-557876)

Комментарий исходника

```
Singleton access only
```

<a id="sym-557915"></a>

## RailSdkWrapper::Load

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 44 · prototype

```
bool RailSdkWrapper::Load()
```

[Разбор связанной реализации](symbols-0558.md#sym-557879)

Комментарий исходника

```
Load the Rail SDK dlls
```

<a id="sym-557916"></a>

## RailSdkWrapper::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Private/RailSdkWrapper.h, строка 46 · prototype

```
void RailSdkWrapper::Shutdown()
```

[Разбор связанной реализации](symbols-0558.md#sym-557880)

Комментарий исходника

```
Unload the Rail SDK dlls
```

<a id="sym-557917"></a>

## FTencentDll::FTencentDll

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.cpp, строка 7 · function

```
FTencentDll::FTencentDll()
```

AST · строки 7–10

```
8 Инициализирует — : DllHandle(nullptr)
9 Пустое тело функции.
```

<a id="sym-557918"></a>

## FTencentDll::~FTencentDll

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.cpp, строка 12 · function

```
FTencentDll::~FTencentDll()
```

Передаёт управление Unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Unload()
```

<a id="sym-557919"></a>

## FTencentDll::Load

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.cpp, строка 17 · function

```
void * FTencentDll::Load(const FString & DllPath,const FString & DllFile)
```

AST · строки 17–33

```
19 Объявляет — FString TencentSdkDllPath = DllPath;
21 Ветка препроцессора — #if PLATFORM_WINDOWS
22   Записывает в TencentSdkDllPath значение FPaths::Combine(*TencentSdkDllPath, TEXT("Win64"))
23   Ветка препроцессора — #elif PLATFORM_LINUX
24     Записывает в TencentSdkDllPath значение FPaths::Combine(*TencentSdkDllPath, TEXT("linux64"))
27 Записывает в DllHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(*TencentSdkDllPath, *DllFile))
28 Если (DllHandle == nullptr)
30   Вызывает UE_LOG_ONLINE(Warning, TEXT("Could not load Tencent dll: %s in %s"), *DllFile, *TencentSdkDllPath)
32 Возвращает DllHandle
```

<a id="sym-557920"></a>

## FTencentDll::Unload

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.cpp, строка 35 · function

```
void FTencentDll::Unload()
```

AST · строки 35–42

```
37 Если (DllHandle != nullptr)
39   Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
40   Записывает в DllHandle значение nullptr
```

<a id="sym-557921"></a>

## FTencentDll::FTencentDll

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 14 · prototype

```
FTencentDll::FTencentDll()
```

[Разбор связанной реализации](symbols-0558.md#sym-557917)

<a id="sym-557922"></a>

## FTencentDll::~FTencentDll

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 15 · prototype

```
FTencentDll::~FTencentDll()
```

[Разбор связанной реализации](symbols-0558.md#sym-557918)

<a id="sym-557923"></a>

## FTencentDll::Load

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 16 · prototype

```
void * FTencentDll::Load(const FString & DllPath,const FString & DllFile)
```

[Разбор связанной реализации](symbols-0558.md#sym-557919)

<a id="sym-557924"></a>

## FTencentDll::Unload

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 17 · prototype

```
void FTencentDll::Unload()
```

[Разбор связанной реализации](symbols-0558.md#sym-557920)

<a id="sym-557925"></a>

## FTencentDll::IsLoaded

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 18 · function

```
bool FTencentDll::IsLoaded() const
```

Результат определяет оператор != для левого операнда DllHandle и правого операнда nullptr.

AST · строки 18–18

```
18 Возвращает DllHandle != nullptr
```

<a id="sym-557926"></a>

## FTencentDll::GetDllHandle

Plugins/Online/OnlineSubsystemTencent/Source/Private/TencentDllMgr.h, строка 19 · function

```
void * FTencentDll::GetDllHandle() const
```

AST · строки 19–19

```
19 Возвращает DllHandle
```

<a id="sym-557927"></a>

## FOnlineExternalUITencent::FOnlineExternalUITencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 27 · function

```
FOnlineExternalUITencent::FOnlineExternalUITencent(FOnlineSubsystemTencent * InSubsystem)
```

AST · строки 27–30

```
28 Инициализирует — : TencentSubsystem(InSubsystem)
29 Пустое тело функции.
```

<a id="sym-557928"></a>

## FOnlineExternalUITencent::~FOnlineExternalUITencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 37 · function

```
FOnlineExternalUITencent::~FOnlineExternalUITencent()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-557929"></a>

## FOnlineExternalUITencent::ShowLoginUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 42 · prototype

```
bool FOnlineExternalUITencent::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557334)

Комментарий исходника

```
~ Begin IOnlineExternalUI interface
```

<a id="sym-557930"></a>

## FOnlineExternalUITencent::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 43 · function

```
bool FOnlineExternalUITencent::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-557931"></a>

## FOnlineExternalUITencent::ShowFriendsUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 44 · prototype

```
bool FOnlineExternalUITencent::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0558.md#sym-557335)

<a id="sym-557932"></a>

## FOnlineExternalUITencent::ShowInviteUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 45 · prototype

```
bool FOnlineExternalUITencent::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0558.md#sym-557336)

<a id="sym-557933"></a>

## FOnlineExternalUITencent::ShowAchievementsUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 46 · prototype

```
bool FOnlineExternalUITencent::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0558.md#sym-557337)

<a id="sym-557934"></a>

## FOnlineExternalUITencent::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 47 · prototype

```
bool FOnlineExternalUITencent::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557338)

<a id="sym-557935"></a>

## FOnlineExternalUITencent::ShowWebURL

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 48 · prototype

```
bool FOnlineExternalUITencent::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557339)

<a id="sym-557936"></a>

## FOnlineExternalUITencent::CloseWebURL

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 49 · prototype

```
bool FOnlineExternalUITencent::CloseWebURL()
```

[Разбор связанной реализации](symbols-0558.md#sym-557340)

<a id="sym-557937"></a>

## FOnlineExternalUITencent::ShowProfileUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 50 · prototype

```
bool FOnlineExternalUITencent::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557341)

<a id="sym-557938"></a>

## FOnlineExternalUITencent::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 51 · prototype

```
bool FOnlineExternalUITencent::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0558.md#sym-557342)

<a id="sym-557939"></a>

## FOnlineExternalUITencent::ShowStoreUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 52 · prototype

```
bool FOnlineExternalUITencent::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557343)

<a id="sym-557940"></a>

## FOnlineExternalUITencent::ShowSendMessageUI

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineExternalUITencent.h, строка 53 · prototype

```
bool FOnlineExternalUITencent::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557344)

<a id="sym-557941"></a>

## FUserOnlineAccountTencent::GetUserId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 23 · prototype

```
FUniqueNetIdRef FUserOnlineAccountTencent::GetUserId() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557471)

<a id="sym-557942"></a>

## FUserOnlineAccountTencent::GetRealName

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 24 · prototype

```
FString FUserOnlineAccountTencent::GetRealName() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557472)

<a id="sym-557943"></a>

## FUserOnlineAccountTencent::GetDisplayName

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 25 · prototype

```
FString FUserOnlineAccountTencent::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557473)

<a id="sym-557944"></a>

## FUserOnlineAccountTencent::GetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 26 · prototype

```
bool FUserOnlineAccountTencent::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557474)

<a id="sym-557945"></a>

## FUserOnlineAccountTencent::SetUserAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 27 · prototype

```
bool FUserOnlineAccountTencent::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0558.md#sym-557475)

<a id="sym-557946"></a>

## FUserOnlineAccountTencent::GetAccessToken

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 31 · prototype

```
FString FUserOnlineAccountTencent::GetAccessToken() const
```

[Разбор связанной реализации](symbols-0558.md#sym-557476)

<a id="sym-557947"></a>

## FUserOnlineAccountTencent::GetAuthAttribute

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 32 · prototype

```
bool FUserOnlineAccountTencent::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0558.md#sym-557477)

<a id="sym-557948"></a>

## FUserOnlineAccountTencent::GetAccountData

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 42 · function

```
bool FUserOnlineAccountTencent::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 42–51

```
44 Объявляет — const FString* FoundVal = AccountData.Find(Key);
45 Если (FoundVal != NULL)
47   Записывает в OutVal значение *FoundVal
48   Возвращает true
50 Возвращает false
```

<a id="sym-557949"></a>

## FUserOnlineAccountTencent::SetAccountData

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 61 · function

```
bool FUserOnlineAccountTencent::SetAccountData(const FString & Key,const FString & Val)
```

AST · строки 61–70

```
63 Объявляет — const FString* FoundVal = AccountData.Find(Key);
64 Если (FoundVal == NULL || *FoundVal != Val)
66   Вызывает AccountData.Add(Key, Val)
67   Возвращает true
69 Возвращает false
```

<a id="sym-557950"></a>

## FUserOnlineAccountTencent::FUserOnlineAccountTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 77 · function

```
FUserOnlineAccountTencent::FUserOnlineAccountTencent(const FUniqueNetIdRef InUserId)
```

AST · строки 77–79

```
78 Инициализирует — : UserId(InUserId)
79 Пустое тело функции.
```

<a id="sym-557951"></a>

## FUserOnlineAccountTencent::~FUserOnlineAccountTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 84 · prototype

```
FUserOnlineAccountTencent::~FUserOnlineAccountTencent()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-557952"></a>

## FOnlineIdentityTencent::Login

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 105 · prototype

```
bool FOnlineIdentityTencent::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557453) · [вариант 2](symbols-0558.md#sym-557484)

Употребления имени в той же области · [строка 260](symbols-0558.md#sym-557487)

<a id="sym-557953"></a>

## FOnlineIdentityTencent::Logout

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 106 · prototype

```
bool FOnlineIdentityTencent::Logout(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557454) · [вариант 2](symbols-0558.md#sym-557486)

<a id="sym-557954"></a>

## FOnlineIdentityTencent::AutoLogin

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 107 · prototype

```
bool FOnlineIdentityTencent::AutoLogin(int32 LocalUserNum)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557455) · [вариант 2](symbols-0558.md#sym-557487)

<a id="sym-557955"></a>

## FOnlineIdentityTencent::GetUserAccount

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 108 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityTencent::GetUserAccount(const FUniqueNetId & UserId) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557456) · [вариант 2](symbols-0558.md#sym-557479)

<a id="sym-557956"></a>

## FOnlineIdentityTencent::GetAllUserAccounts

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 109 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityTencent::GetAllUserAccounts() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557457) · [вариант 2](symbols-0558.md#sym-557480)

<a id="sym-557957"></a>

## FOnlineIdentityTencent::GetUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 110 · prototype

```
FUniqueNetIdPtr FOnlineIdentityTencent::GetUniquePlayerId(int32 LocalUserNum) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557458) · [вариант 2](symbols-0558.md#sym-557481)

<a id="sym-557958"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 111 · prototype

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557459) · [вариант 2](symbols-0558.md#sym-557482)

<a id="sym-557959"></a>

## FOnlineIdentityTencent::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 112 · prototype

```
FUniqueNetIdPtr FOnlineIdentityTencent::CreateUniquePlayerId(const FString & Str)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557460) · [вариант 2](symbols-0558.md#sym-557483)

<a id="sym-557960"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 113 · prototype

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(int32 LocalUserNum) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557461) · [вариант 2](symbols-0558.md#sym-557488)

<a id="sym-557961"></a>

## FOnlineIdentityTencent::GetLoginStatus

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 114 · prototype

```
ELoginStatus::Type FOnlineIdentityTencent::GetLoginStatus(const FUniqueNetId & UserId) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557462) · [вариант 2](symbols-0558.md#sym-557489)

<a id="sym-557962"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 115 · prototype

```
FString FOnlineIdentityTencent::GetPlayerNickname(int32 LocalUserNum) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557463) · [вариант 2](symbols-0558.md#sym-557490)

<a id="sym-557963"></a>

## FOnlineIdentityTencent::GetPlayerNickname

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 116 · prototype

```
FString FOnlineIdentityTencent::GetPlayerNickname(const FUniqueNetId & UserId) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557464) · [вариант 2](symbols-0558.md#sym-557491)

<a id="sym-557964"></a>

## FOnlineIdentityTencent::GetAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 117 · prototype

```
FString FOnlineIdentityTencent::GetAuthToken(int32 LocalUserNum) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557465) · [вариант 2](symbols-0558.md#sym-557492)

<a id="sym-557965"></a>

## FOnlineIdentityTencent::GetUserPrivilege

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 118 · prototype

```
void FOnlineIdentityTencent::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557466) · [вариант 2](symbols-0558.md#sym-557496)

<a id="sym-557966"></a>

## FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 119 · prototype

```
FPlatformUserId FOnlineIdentityTencent::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557467) · [вариант 2](symbols-0558.md#sym-557495)

<a id="sym-557967"></a>

## FOnlineIdentityTencent::GetAuthType

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 120 · prototype

```
FString FOnlineIdentityTencent::GetAuthType() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557468) · [вариант 2](symbols-0558.md#sym-557497)

<a id="sym-557968"></a>

## FOnlineIdentityTencent::RevokeAuthToken

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 121 · prototype

```
void FOnlineIdentityTencent::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557469) · [вариант 2](symbols-0558.md#sym-557498)

<a id="sym-557969"></a>

## FOnlineIdentityTencent::~FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 137 · prototype

```
FOnlineIdentityTencent::~FOnlineIdentityTencent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557451) · [вариант 2](symbols-0558.md#sym-557494)

Комментарий исходника

```
Destructor
```

<a id="sym-557970"></a>

## FOnlineIdentityTencent::GetUserAccountTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 139 · prototype

```
TSharedPtr<FUserOnlineAccountTencent> FOnlineIdentityTencent::GetUserAccountTencent(const FUniqueNetId & UserId) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557452) · [вариант 2](symbols-0558.md#sym-557478)

Употребления имени в той же области · [строка 78](symbols-0558.md#sym-557479)

<a id="sym-557971"></a>

## FOnlineIdentityTencent::GetLocalUserIdx

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 149 · prototype

```
bool FOnlineIdentityTencent::GetLocalUserIdx(const FUniqueNetId & UserId,int32 & OutLocalIdx) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0558.md#sym-557449) · [вариант 2](symbols-0558.md#sym-557470)

Комментарий исходника

```
Get the local user index for a given user id

@param UserId id of logged in user
@param OutLocalIdx [out] index of local user

@return false if user was not found
```

<a id="sym-557972"></a>

## FOnlineIdentityTencent::OnRailAcquireSessionTicket

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 153 · prototype

```
void FOnlineIdentityTencent::OnRailAcquireSessionTicket(const FOnlineError & OnlineError,const FString & SessionTicket,int32 LocalUserNum,const bool bIsNewUser)
```

[Разбор связанной реализации](symbols-0558.md#sym-557485)

<a id="sym-557973"></a>

## FOnlineIdentityTencent::FOnlineIdentityTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineIdentityTencent.h, строка 159 · prototype

```
FOnlineIdentityTencent::FOnlineIdentityTencent()
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557974"></a>

## FOnlinePresenceTencent::SetPresence

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 36 · prototype

```
void FOnlinePresenceTencent::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557565)

Комментарий исходника

```
~ Begin FOnlinePresence Interface
```

<a id="sym-557975"></a>

## FOnlinePresenceTencent::QueryPresence

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 37 · prototype

```
void FOnlinePresenceTencent::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557571)

<a id="sym-557976"></a>

## FOnlinePresenceTencent::GetCachedPresence

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 38 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceTencent::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0558.md#sym-557573)

<a id="sym-557977"></a>

## FOnlinePresenceTencent::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 39 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceTencent::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0558.md#sym-557574)

<a id="sym-557978"></a>

## FOnlinePresenceTencent::FOnlinePresenceTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 47 · prototype

```
FOnlinePresenceTencent::FOnlinePresenceTencent(FOnlineSubsystemTencent * InSubsystem)
```

[Разбор связанной реализации](symbols-0558.md#sym-557557)

Комментарий исходника

```
Constructor

@param InSubsystem mcp subsystem being used
```

<a id="sym-557979"></a>

## FOnlinePresenceTencent::~FOnlinePresenceTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 52 · prototype

```
FOnlinePresenceTencent::~FOnlinePresenceTencent()
```

[Разбор связанной реализации](symbols-0558.md#sym-557558)

Комментарий исходника

```
Destructor
```

<a id="sym-557980"></a>

## FOnlinePresenceTencent::Init

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 59 · prototype

```
bool FOnlinePresenceTencent::Init()
```

[Разбор связанной реализации](symbols-0558.md#sym-557559)

Комментарий исходника

```
Initialize the interface

@return true if successful, false otherwise
```

<a id="sym-557981"></a>

## FOnlinePresenceTencent::Shutdown

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 64 · prototype

```
void FOnlinePresenceTencent::Shutdown()
```

[Разбор связанной реализации](symbols-0558.md#sym-557560)

Комментарий исходника

```
Shutdown the presence interface
```

<a id="sym-557982"></a>

## FOnlinePresenceTencent::UpdatePresenceFromSessionData

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 77 · prototype

```
void FOnlinePresenceTencent::UpdatePresenceFromSessionData()
```

[Разбор связанной реализации](symbols-0558.md#sym-557569)

Комментарий исходника

```
Update session related presence keys
```

<a id="sym-557983"></a>

## FOnlinePresenceTencent::FOnlinePresenceTencent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 81 · prototype

```
FOnlinePresenceTencent::FOnlinePresenceTencent()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557984"></a>

## FOnlinePresenceTencent::GetGameSessionPresenceData

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 100 · prototype

```
void FOnlinePresenceTencent::GetGameSessionPresenceData(FMetadataPropertiesRail & InPresenceStatus)
```

[Разбор связанной реализации](symbols-0558.md#sym-557568)

Комментарий исходника

```
Fill in the presence data with information 
from the active game session, if present

@param InPresenceStatus presence to fill with data about game session
```

<a id="sym-557985"></a>

## FOnlinePresenceTencent::OnLoginChanged

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 107 · prototype

```
void FOnlinePresenceTencent::OnLoginChanged(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0558.md#sym-557562)

Комментарий исходника

```
Notification that login status has changed for a user

@param LocalUserNum id of local user whose login status has changed
```

<a id="sym-557986"></a>

## FOnlinePresenceTencent::OnFriendMetadataChangedEvent

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 110 · prototype

```
void FOnlinePresenceTencent::OnFriendMetadataChangedEvent(const FUniqueNetId & UserId,const FMetadataPropertiesRail & Metadata)
```

[Разбор связанной реализации](symbols-0558.md#sym-557563)

Комментарий исходника

```
Delegate fired when platform says friend metadata has changed
```

<a id="sym-557987"></a>

## RailOnlineStateToOnlinePresence

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlinePresenceTencent.h, строка 115 · function

```
EOnlinePresenceState::Type RailOnlineStateToOnlinePresence(rail::EnumRailPlayerOnLineState RailState)
```

AST · строки 115–133

```
117 Выбор ветви — switch (RailState)
119   Ветка rail::kRailOnlineStateOffLine
120     Возвращает EOnlinePresenceState::Type::Offline
121   Ветка rail::kRailOnlineStateOnLine
122     Возвращает EOnlinePresenceState::Type::Online
123   Ветка rail::kRailOnlineStateBusy
124     Возвращает EOnlinePresenceState::Type::DoNotDisturb
125   Ветка rail::kRailOnlineStateLeave
126     Возвращает EOnlinePresenceState::Type::Away
127   Ветка rail::kRailOnlineStateGameDefinePlayingState
128     Возвращает EOnlinePresenceState::Type::Online
129   Ветка rail::kRailOnlineStateUnknown
130   Ветка default
131     Возвращает EOnlinePresenceState::Type::Offline
```

<a id="sym-557988"></a>

## FOnlineSessionTencentRail::FOnlineSessionTencentRail

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 24 · prototype

```
FOnlineSessionTencentRail::FOnlineSessionTencentRail()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-557989"></a>

## FOnlineSessionTencentRail::CreateSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 29 · prototype

```
bool FOnlineSessionTencentRail::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557689)

Комментарий исходника

```
~Begin IOnlineSession Interface
```

<a id="sym-557990"></a>

## FOnlineSessionTencentRail::CreateSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 30 · prototype

```
bool FOnlineSessionTencentRail::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0558.md#sym-557691)

<a id="sym-557991"></a>

## FOnlineSessionTencentRail::StartSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 31 · prototype

```
bool FOnlineSessionTencentRail::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557695)

<a id="sym-557992"></a>

## FOnlineSessionTencentRail::UpdateSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 32 · prototype

```
bool FOnlineSessionTencentRail::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=true)
```

[Разбор связанной реализации](symbols-0558.md#sym-557697)

<a id="sym-557993"></a>

## FOnlineSessionTencentRail::EndSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 33 · prototype

```
bool FOnlineSessionTencentRail::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0558.md#sym-557700)

<a id="sym-557994"></a>

## FOnlineSessionTencentRail::DestroySession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 34 · prototype

```
bool FOnlineSessionTencentRail::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0558.md#sym-557702)

<a id="sym-557995"></a>

## FOnlineSessionTencentRail::JoinSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 35 · prototype

```
bool FOnlineSessionTencentRail::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0558.md#sym-557705)

<a id="sym-557996"></a>

## FOnlineSessionTencentRail::JoinSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 36 · prototype

```
bool FOnlineSessionTencentRail::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0558.md#sym-557706)

<a id="sym-557997"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 37 · prototype

```
bool FOnlineSessionTencentRail::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557724)

<a id="sym-557998"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 38 · prototype

```
bool FOnlineSessionTencentRail::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557727)

<a id="sym-557999"></a>

## FOnlineSessionTencentRail::FindFriendSession

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 39 · prototype

```
bool FOnlineSessionTencentRail::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0558.md#sym-557728)

<a id="sym-558000"></a>

## FOnlineSessionTencentRail::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemTencent/Source/Public/OnlineSessionTencentRail.h, строка 40 · prototype

```
bool FOnlineSessionTencentRail::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0558.md#sym-557729)

