# Записи 540001–541000

[По модулям](README.md) · [Предыдущий том](symbols-0540.md) · [Следующий том](symbols-0542.md)

<a id="sym-540001"></a>

## FOnlinePurchaseGDK::UnregisterLivePurchaseHooks

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 80 · prototype

```
void FOnlinePurchaseGDK::UnregisterLivePurchaseHooks()
```

Реализация для этой записи пока не установлена.

<a id="sym-540002"></a>

## FOnlinePurchaseGDK::GetPurchaseValidationMethod

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 82 · prototype

```
EPurchaseValidationMethod FOnlinePurchaseGDK::GetPurchaseValidationMethod(XStoreProductKind ProductKind) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539984)

<a id="sym-540003"></a>

## FOnlinePurchaseGDK::GetGDKUserInfoOrCallDelegateOnError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 86 · prototype

```
bool FOnlinePurchaseGDK::GetGDKUserInfoOrCallDelegateOnError(FUniqueNetIdGDKRef OutGDKUserId,FGDKUserHandle & OutGDKUser,FGDKContextHandle & OutUserGDKContext,const TCallDelegateOnError & CallDelegateOnError)
```

[Разбор связанной реализации](symbols-0540.md#sym-539967)

<a id="sym-540004"></a>

## FOnlinePurchaseGDK::GetStoreGDKOfferIdOrCallDelegateOnError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 87 · prototype

```
TOptional<FUniqueOfferId> FOnlinePurchaseGDK::GetStoreGDKOfferIdOrCallDelegateOnError(const FPurchaseCheckoutRequest & CheckoutRequest,const TCallDelegateOnError & CallDelegateOnError)
```

[Разбор связанной реализации](symbols-0540.md#sym-539968)

<a id="sym-540005"></a>

## FOnlineSessionGDK::FOnlineSessionGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 23 · function

```
FOnlineSessionGDK::FOnlineSessionGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 23–31

```
24 Инициализирует — : OnlineSessionMpsdGDK(MakeShared<FOnlineSessionMpsdGDK>(InSubsystem)) , OnlineSessionMpaGDK(MakeShared<FOnlineSessionMpaGDK>(InSubsystem)) , GDKSubsystem(InSubsystem)
30 Записывает в InviteAcceptedHandler значение IGDKRuntimeModule::Get().RegisterGameInviteReceivedDelegate( FGDKOnGameInviteReceivedDelegate::CreateRaw( this, &FOnlineSessionGDK::SaveInviteFromActivation ))
```

<a id="sym-540006"></a>

## FOnlineSessionGDK::~FOnlineSessionGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 33 · function

```
FOnlineSessionGDK::~FOnlineSessionGDK()
```

AST · строки 33–39

```
35 Если (IGDKRuntimeModule* GDKRuntimeModule = IGDKRuntimeModule::TryGet())
37   Вызывает GDKRuntimeModule->UnregisterGameInviteReceivedDelegate(InviteAcceptedHandler)
```

<a id="sym-540007"></a>

## FOnlineSessionGDK::IsMpaEnabled

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 41 · function

```
bool FOnlineSessionGDK::IsMpaEnabled() const
```

Возвращает результат CVarXboxMpaEnabled.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает CVarXboxMpaEnabled.GetValueOnAnyThread()
```

<a id="sym-540008"></a>

## FOnlineSessionGDK::ClearSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 46 · function

```
void FOnlineSessionGDK::ClearSessionState(FGDKContextHandle GDKContext,FUniqueNetIdGDKRef NetID)
```

AST · строки 46–52

```
48 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
50   Вызывает OnlineSessionMpaGDK->ClearSessionState(GDKContext, NetID)
```

<a id="sym-540009"></a>

## FOnlineSessionGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 54 · function

```
void FOnlineSessionGDK::SaveInviteFromActivation(const FString & ActivationUri)
```

AST · строки 54–64

```
56 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
58   Вызывает OnlineSessionMpaGDK->SaveInviteFromActivation(ActivationUri)
60 Иначе
62   Вызывает OnlineSessionMpsdGDK->SaveInviteFromActivation(ActivationUri)
```

<a id="sym-540010"></a>

## FOnlineSessionGDK::GetMpsdImpl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 66 · function

```
const FOnlineSessionMpsdGDKPtr & FOnlineSessionGDK::GetMpsdImpl() const
```

Границы Ctags · строки 66–70

```
68 Вызывает check(!CVarXboxMpaEnabled.GetValueOnAnyThread())
69 Возвращает OnlineSessionMpsdGDK
```

<a id="sym-540011"></a>

## FOnlineSessionGDK::GetMpaImpl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 72 · function

```
const FOnlineSessionMpaGDKPtr & FOnlineSessionGDK::GetMpaImpl() const
```

Границы Ctags · строки 72–76

```
74 Вызывает check(CVarXboxMpaEnabled.GetValueOnAnyThread())
75 Возвращает OnlineSessionMpaGDK
```

<a id="sym-540012"></a>

## FOnlineSessionGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 78 · function

```
FUniqueNetIdPtr FOnlineSessionGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 78–88

```
80 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
82   Возвращает OnlineSessionMpaGDK->CreateSessionIdFromString(SessionIdStr)
84 Иначе
86   Возвращает OnlineSessionMpsdGDK->CreateSessionIdFromString(SessionIdStr)
```

<a id="sym-540013"></a>

## FOnlineSessionGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 90 · function

```
FNamedOnlineSessionPtr FOnlineSessionGDK::GetNamedSessionPtr(FName SessionName) const
```

AST · строки 90–100

```
92 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
94   Возвращает OnlineSessionMpaGDK->GetNamedSessionPtr(SessionName)
96 Иначе
98   Возвращает OnlineSessionMpsdGDK->GetNamedSessionPtr(SessionName)
```

<a id="sym-540014"></a>

## FOnlineSessionGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 102 · function

```
FNamedOnlineSession * FOnlineSessionGDK::GetNamedSession(FName SessionName)
```

AST · строки 102–112

```
104 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
106   Возвращает OnlineSessionMpaGDK->GetNamedSession(SessionName)
108 Иначе
110   Возвращает OnlineSessionMpsdGDK->GetNamedSession(SessionName)
```

<a id="sym-540015"></a>

## FOnlineSessionGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 114 · function

```
void FOnlineSessionGDK::RemoveNamedSession(FName SessionName)
```

AST · строки 114–124

```
116 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
118   Вызывает OnlineSessionMpaGDK->RemoveNamedSession(SessionName)
120 Иначе
122   Вызывает OnlineSessionMpsdGDK->RemoveNamedSession(SessionName)
```

<a id="sym-540016"></a>

## FOnlineSessionGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 126 · function

```
bool FOnlineSessionGDK::HasPresenceSession()
```

AST · строки 126–136

```
128 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
130   Возвращает OnlineSessionMpaGDK->HasPresenceSession()
132 Иначе
134   Возвращает OnlineSessionMpsdGDK->HasPresenceSession()
```

<a id="sym-540017"></a>

## FOnlineSessionGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 138 · function

```
EOnlineSessionState::Type FOnlineSessionGDK::GetSessionState(FName SessionName) const
```

AST · строки 138–148

```
140 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
142   Возвращает OnlineSessionMpaGDK->GetSessionState(SessionName)
144 Иначе
146   Возвращает OnlineSessionMpsdGDK->GetSessionState(SessionName)
```

<a id="sym-540018"></a>

## FOnlineSessionGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 150 · function

```
bool FOnlineSessionGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 150–160

```
152 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
154   Возвращает OnlineSessionMpaGDK->CreateSession(HostingPlayerControllerIndex, SessionName, NewSessionSettings)
156 Иначе
158   Возвращает OnlineSessionMpsdGDK->CreateSession(HostingPlayerControllerIndex, SessionName, NewSessionSettings)
```

<a id="sym-540019"></a>

## FOnlineSessionGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 162 · function

```
bool FOnlineSessionGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 162–172

```
164 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
166   Возвращает OnlineSessionMpaGDK->CreateSession(HostingPlayerId, SessionName, NewSessionSettings)
168 Иначе
170   Возвращает OnlineSessionMpsdGDK->CreateSession(HostingPlayerId, SessionName, NewSessionSettings)
```

<a id="sym-540020"></a>

## FOnlineSessionGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 174 · function

```
bool FOnlineSessionGDK::StartSession(FName SessionName)
```

AST · строки 174–184

```
176 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
178   Возвращает OnlineSessionMpaGDK->StartSession(SessionName)
180 Иначе
182   Возвращает OnlineSessionMpsdGDK->StartSession(SessionName)
```

<a id="sym-540021"></a>

## FOnlineSessionGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 186 · function

```
bool FOnlineSessionGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST · строки 186–196

```
188 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
190   Возвращает OnlineSessionMpaGDK->UpdateSession(SessionName, UpdatedSessionSettings, bShouldRefreshOnlineData)
192 Иначе
194   Возвращает OnlineSessionMpsdGDK->UpdateSession(SessionName, UpdatedSessionSettings, bShouldRefreshOnlineData)
```

<a id="sym-540022"></a>

## FOnlineSessionGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 198 · function

```
bool FOnlineSessionGDK::EndSession(FName SessionName)
```

AST · строки 198–208

```
200 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
202   Возвращает OnlineSessionMpaGDK->EndSession(SessionName)
204 Иначе
206   Возвращает OnlineSessionMpsdGDK->EndSession(SessionName)
```

<a id="sym-540023"></a>

## FOnlineSessionGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 210 · function

```
bool FOnlineSessionGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 210–220

```
212 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
214   Возвращает OnlineSessionMpaGDK->DestroySession(SessionName, CompletionDelegate)
216 Иначе
218   Возвращает OnlineSessionMpsdGDK->DestroySession(SessionName, CompletionDelegate)
```

<a id="sym-540024"></a>

## FOnlineSessionGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 222 · function

```
bool FOnlineSessionGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

AST · строки 222–232

```
224 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
226   Возвращает OnlineSessionMpaGDK->IsPlayerInSession(SessionName, UniqueId)
228 Иначе
230   Возвращает OnlineSessionMpsdGDK->IsPlayerInSession(SessionName, UniqueId)
```

<a id="sym-540025"></a>

## FOnlineSessionGDK::AddOnMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 234 · function

```
FDelegateHandle FOnlineSessionGDK::AddOnMatchmakingCompleteDelegate_Handle(const FOnMatchmakingCompleteDelegate & Delegate)
```

AST · строки 234–237

```
236 Возвращает GDKSubsystem->GetMatchmakingInterfaceGDK()->AddOnMatchmakingCompleteDelegate_Handle(Delegate)
```

<a id="sym-540026"></a>

## FOnlineSessionGDK::ClearOnMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 239 · function

```
void FOnlineSessionGDK::ClearOnMatchmakingCompleteDelegate_Handle(FDelegateHandle & DelegateHandle)
```

AST · строки 239–242

```
241 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->ClearOnMatchmakingCompleteDelegate_Handle(DelegateHandle)
```

<a id="sym-540027"></a>

## FOnlineSessionGDK::TriggerOnMatchmakingCompleteDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 244 · function

```
void FOnlineSessionGDK::TriggerOnMatchmakingCompleteDelegates(FName SessionName,bool bWasSuccessful)
```

AST · строки 244–248

```
246 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_OnMatchmakingComplete)
247 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540028"></a>

## FOnlineSessionGDK::AddOnCancelMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 250 · function

```
FDelegateHandle FOnlineSessionGDK::AddOnCancelMatchmakingCompleteDelegate_Handle(const FOnCancelMatchmakingCompleteDelegate & Delegate)
```

AST · строки 250–253

```
252 Возвращает GDKSubsystem->GetMatchmakingInterfaceGDK()->AddOnCancelMatchmakingCompleteDelegate_Handle(Delegate)
```

<a id="sym-540029"></a>

## FOnlineSessionGDK::ClearOnCancelMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 255 · function

```
void FOnlineSessionGDK::ClearOnCancelMatchmakingCompleteDelegate_Handle(FDelegateHandle & DelegateHandle)
```

AST · строки 255–258

```
257 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->ClearOnCancelMatchmakingCompleteDelegate_Handle(DelegateHandle)
```

<a id="sym-540030"></a>

## FOnlineSessionGDK::TriggerOnCancelMatchmakingCompleteDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 260 · function

```
void FOnlineSessionGDK::TriggerOnCancelMatchmakingCompleteDelegates(FName SessionName,bool bWasSuccessful)
```

AST · строки 260–264

```
262 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_OnCancelMatchmakingComplete)
263 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->TriggerOnCancelMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540031"></a>

## FOnlineSessionGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 266 · function

```
bool FOnlineSessionGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 266–276

```
268 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
270   Возвращает OnlineSessionMpaGDK->StartMatchmaking(LocalPlayers, SessionName, NewSessionSettings, SearchSettings)
272 Иначе
274   Возвращает OnlineSessionMpsdGDK->StartMatchmaking(LocalPlayers, SessionName, NewSessionSettings, SearchSettings)
```

<a id="sym-540032"></a>

## FOnlineSessionGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 278 · function

```
bool FOnlineSessionGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 278–288

```
280 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
282   Возвращает OnlineSessionMpaGDK->CancelMatchmaking(SearchingPlayerNum, SessionName)
284 Иначе
286   Возвращает OnlineSessionMpsdGDK->CancelMatchmaking(SearchingPlayerNum, SessionName)
```

<a id="sym-540033"></a>

## FOnlineSessionGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 290 · function

```
bool FOnlineSessionGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 290–300

```
292 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
294   Возвращает OnlineSessionMpaGDK->CancelMatchmaking(SearchingPlayerId, SessionName)
296 Иначе
298   Возвращает OnlineSessionMpsdGDK->CancelMatchmaking(SearchingPlayerId, SessionName)
```

<a id="sym-540034"></a>

## FOnlineSessionGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 302 · function

```
bool FOnlineSessionGDK::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 302–312

```
304 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
306   Возвращает OnlineSessionMpaGDK->FindSessions(SearchingPlayerNum, SearchSettings)
308 Иначе
310   Возвращает OnlineSessionMpsdGDK->FindSessions(SearchingPlayerNum, SearchSettings)
```

<a id="sym-540035"></a>

## FOnlineSessionGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 314 · function

```
bool FOnlineSessionGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 314–324

```
316 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
318   Возвращает OnlineSessionMpaGDK->FindSessions(SearchingPlayerId, SearchSettings)
320 Иначе
322   Возвращает OnlineSessionMpsdGDK->FindSessions(SearchingPlayerId, SearchSettings)
```

<a id="sym-540036"></a>

## FOnlineSessionGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 326 · function

```
bool FOnlineSessionGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

AST · строки 326–336

```
328 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
330   Возвращает OnlineSessionMpaGDK->FindSessionById(SearchingUserId, SessionId, FriendId, CompletionDelegate)
332 Иначе
334   Возвращает OnlineSessionMpsdGDK->FindSessionById(SearchingUserId, SessionId, FriendId, CompletionDelegate)
```

<a id="sym-540037"></a>

## FOnlineSessionGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 338 · function

```
bool FOnlineSessionGDK::CancelFindSessions()
```

AST · строки 338–348

```
340 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
342   Возвращает OnlineSessionMpaGDK->CancelFindSessions()
344 Иначе
346   Возвращает OnlineSessionMpsdGDK->CancelFindSessions()
```

<a id="sym-540038"></a>

## FOnlineSessionGDK::PingSearchResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 350 · function

```
bool FOnlineSessionGDK::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 350–360

```
352 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
354   Возвращает OnlineSessionMpaGDK->PingSearchResults(SearchResult)
356 Иначе
358   Возвращает OnlineSessionMpsdGDK->PingSearchResults(SearchResult)
```

<a id="sym-540039"></a>

## FOnlineSessionGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 362 · function

```
bool FOnlineSessionGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 362–372

```
364 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
366   Возвращает OnlineSessionMpaGDK->JoinSession(ControllerIndex, SessionName, DesiredSession)
368 Иначе
370   Возвращает OnlineSessionMpsdGDK->JoinSession(ControllerIndex, SessionName, DesiredSession)
```

<a id="sym-540040"></a>

## FOnlineSessionGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 374 · function

```
bool FOnlineSessionGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 374–384

```
376 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
378   Возвращает OnlineSessionMpaGDK->JoinSession(UserId, SessionName, DesiredSession)
380 Иначе
382   Возвращает OnlineSessionMpsdGDK->JoinSession(UserId, SessionName, DesiredSession)
```

<a id="sym-540041"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 386 · function

```
bool FOnlineSessionGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 386–396

```
388 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
390   Возвращает OnlineSessionMpaGDK->FindFriendSession(LocalUserNum, Friend)
392 Иначе
394   Возвращает OnlineSessionMpsdGDK->FindFriendSession(LocalUserNum, Friend)
```

<a id="sym-540042"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 398 · function

```
bool FOnlineSessionGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 398–408

```
400 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
402   Возвращает OnlineSessionMpaGDK->FindFriendSession(LocalUserId, Friend)
404 Иначе
406   Возвращает OnlineSessionMpsdGDK->FindFriendSession(LocalUserId, Friend)
```

<a id="sym-540043"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 410 · function

```
bool FOnlineSessionGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 410–420

```
412 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
414   Возвращает OnlineSessionMpaGDK->FindFriendSession(LocalUserId, FriendList)
416 Иначе
418   Возвращает OnlineSessionMpsdGDK->FindFriendSession(LocalUserId, FriendList)
```

<a id="sym-540044"></a>

## FOnlineSessionGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 422 · function

```
bool FOnlineSessionGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 422–432

```
424 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
426   Возвращает OnlineSessionMpaGDK->SendSessionInviteToFriend(LocalUserNum, SessionName, Friend)
428 Иначе
430   Возвращает OnlineSessionMpsdGDK->SendSessionInviteToFriend(LocalUserNum, SessionName, Friend)
```

<a id="sym-540045"></a>

## FOnlineSessionGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 434 · function

```
bool FOnlineSessionGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 434–444

```
436 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
438   Возвращает OnlineSessionMpaGDK->SendSessionInviteToFriend(LocalUserId, SessionName, Friend)
440 Иначе
442   Возвращает OnlineSessionMpsdGDK->SendSessionInviteToFriend(LocalUserId, SessionName, Friend)
```

<a id="sym-540046"></a>

## FOnlineSessionGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 446 · function

```
bool FOnlineSessionGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 446–456

```
448 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
450   Возвращает OnlineSessionMpaGDK->SendSessionInviteToFriends(LocalUserNum, SessionName, Friends)
452 Иначе
454   Возвращает OnlineSessionMpsdGDK->SendSessionInviteToFriends(LocalUserNum, SessionName, Friends)
```

<a id="sym-540047"></a>

## FOnlineSessionGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 458 · function

```
bool FOnlineSessionGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 458–468

```
460 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
462   Возвращает OnlineSessionMpaGDK->SendSessionInviteToFriends(LocalUserId, SessionName, Friends)
464 Иначе
466   Возвращает OnlineSessionMpsdGDK->SendSessionInviteToFriends(LocalUserId, SessionName, Friends)
```

<a id="sym-540048"></a>

## FOnlineSessionGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 470 · function

```
bool FOnlineSessionGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 470–480

```
472 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
474   Возвращает OnlineSessionMpaGDK->GetResolvedConnectString(SessionName, ConnectInfo, PortType)
476 Иначе
478   Возвращает OnlineSessionMpsdGDK->GetResolvedConnectString(SessionName, ConnectInfo, PortType)
```

<a id="sym-540049"></a>

## FOnlineSessionGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 482 · function

```
bool FOnlineSessionGDK::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

AST · строки 482–492

```
484 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
486   Возвращает OnlineSessionMpaGDK->GetResolvedConnectString(SearchResult, PortType, ConnectInfo)
488 Иначе
490   Возвращает OnlineSessionMpsdGDK->GetResolvedConnectString(SearchResult, PortType, ConnectInfo)
```

<a id="sym-540050"></a>

## FOnlineSessionGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 494 · function

```
FOnlineSessionSettings * FOnlineSessionGDK::GetSessionSettings(FName SessionName)
```

AST · строки 494–504

```
496 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
498   Возвращает OnlineSessionMpaGDK->GetSessionSettings(SessionName)
500 Иначе
502   Возвращает OnlineSessionMpsdGDK->GetSessionSettings(SessionName)
```

<a id="sym-540051"></a>

## FOnlineSessionGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 506 · function

```
bool FOnlineSessionGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 506–516

```
508 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
510   Возвращает OnlineSessionMpaGDK->RegisterPlayer(SessionName, PlayerId, bWasInvited)
512 Иначе
514   Возвращает OnlineSessionMpsdGDK->RegisterPlayer(SessionName, PlayerId, bWasInvited)
```

<a id="sym-540052"></a>

## FOnlineSessionGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 518 · function

```
bool FOnlineSessionGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 518–528

```
520 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
522   Возвращает OnlineSessionMpaGDK->RegisterPlayers(SessionName, Players, bWasInvited)
524 Иначе
526   Возвращает OnlineSessionMpsdGDK->RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-540053"></a>

## FOnlineSessionGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 530 · function

```
bool FOnlineSessionGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 530–540

```
532 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
534   Возвращает OnlineSessionMpaGDK->UnregisterPlayer(SessionName, PlayerId)
536 Иначе
538   Возвращает OnlineSessionMpsdGDK->UnregisterPlayer(SessionName, PlayerId)
```

<a id="sym-540054"></a>

## FOnlineSessionGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 542 · function

```
bool FOnlineSessionGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 542–552

```
544 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
546   Возвращает OnlineSessionMpaGDK->UnregisterPlayers(SessionName, Players)
548 Иначе
550   Возвращает OnlineSessionMpsdGDK->UnregisterPlayers(SessionName, Players)
```

<a id="sym-540055"></a>

## FOnlineSessionGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 554 · function

```
void FOnlineSessionGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 554–564

```
556 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
558   Вызывает OnlineSessionMpaGDK->RegisterLocalPlayer(PlayerId, SessionName, Delegate)
560 Иначе
562   Вызывает OnlineSessionMpsdGDK->RegisterLocalPlayer(PlayerId, SessionName, Delegate)
```

<a id="sym-540056"></a>

## FOnlineSessionGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 566 · function

```
void FOnlineSessionGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 566–576

```
568 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
570   Вызывает OnlineSessionMpaGDK->UnregisterLocalPlayer(PlayerId, SessionName, Delegate)
572 Иначе
574   Вызывает OnlineSessionMpsdGDK->UnregisterLocalPlayer(PlayerId, SessionName, Delegate)
```

<a id="sym-540057"></a>

## FOnlineSessionGDK::GetNumSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 578 · function

```
int32 FOnlineSessionGDK::GetNumSessions()
```

AST · строки 578–588

```
580 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
582   Возвращает OnlineSessionMpaGDK->GetNumSessions()
584 Иначе
586   Возвращает OnlineSessionMpsdGDK->GetNumSessions()
```

<a id="sym-540058"></a>

## FOnlineSessionGDK::DumpSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 590 · function

```
void FOnlineSessionGDK::DumpSessionState()
```

AST · строки 590–600

```
592 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
594   Вызывает OnlineSessionMpaGDK->DumpSessionState()
596 Иначе
598   Вызывает OnlineSessionMpsdGDK->DumpSessionState()
```

<a id="sym-540059"></a>

## FOnlineSessionGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 602 · function

```
void FOnlineSessionGDK::Tick(float DeltaTime)
```

AST · строки 602–612

```
604 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
606   Вызывает OnlineSessionMpaGDK->Tick(DeltaTime)
608 Иначе
610   Вызывает OnlineSessionMpsdGDK->Tick(DeltaTime)
```

<a id="sym-540060"></a>

## FOnlineSessionGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 614 · function

```
FNamedOnlineSessionRef FOnlineSessionGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 614–624

```
616 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
618   Возвращает OnlineSessionMpaGDK->AddNamedSessionRef(SessionName, SessionSettings)
620 Иначе
622   Возвращает OnlineSessionMpsdGDK->AddNamedSessionRef(SessionName, SessionSettings)
```

<a id="sym-540061"></a>

## FOnlineSessionGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 626 · function

```
FNamedOnlineSessionRef FOnlineSessionGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

AST · строки 626–636

```
628 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
630   Возвращает OnlineSessionMpaGDK->AddNamedSessionRef(SessionName, Session)
632 Иначе
634   Возвращает OnlineSessionMpsdGDK->AddNamedSessionRef(SessionName, Session)
```

<a id="sym-540062"></a>

## FOnlineSessionGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 638 · function

```
FNamedOnlineSession * FOnlineSessionGDK::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 638–648

```
640 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
642   Возвращает OnlineSessionMpaGDK->AddNamedSession(SessionName, SessionSettings)
644 Иначе
646   Возвращает OnlineSessionMpsdGDK->AddNamedSession(SessionName, SessionSettings)
```

<a id="sym-540063"></a>

## FOnlineSessionGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.cpp, строка 650 · function

```
FNamedOnlineSession * FOnlineSessionGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 650–660

```
652 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
654   Возвращает OnlineSessionMpaGDK->AddNamedSession(SessionName, Session)
656 Иначе
658   Возвращает OnlineSessionMpsdGDK->AddNamedSession(SessionName, Session)
```

<a id="sym-540064"></a>

## FOnlineSessionGDK::~FOnlineSessionGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 16 · prototype

```
FOnlineSessionGDK::~FOnlineSessionGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540006)

<a id="sym-540065"></a>

## FOnlineSessionGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 18 · prototype

```
FNamedOnlineSessionPtr FOnlineSessionGDK::GetNamedSessionPtr(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540013)

<a id="sym-540066"></a>

## FOnlineSessionGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 21 · prototype

```
FUniqueNetIdPtr FOnlineSessionGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0541.md#sym-540012)

Комментарий исходника

```
IOnlineSession interface
```

<a id="sym-540067"></a>

## FOnlineSessionGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 22 · prototype

```
FNamedOnlineSession * FOnlineSessionGDK::GetNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540014)

<a id="sym-540068"></a>

## FOnlineSessionGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 23 · prototype

```
void FOnlineSessionGDK::RemoveNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540015)

<a id="sym-540069"></a>

## FOnlineSessionGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 24 · prototype

```
bool FOnlineSessionGDK::HasPresenceSession()
```

[Разбор связанной реализации](symbols-0541.md#sym-540016)

<a id="sym-540070"></a>

## FOnlineSessionGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 25 · prototype

```
EOnlineSessionState::Type FOnlineSessionGDK::GetSessionState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540017)

<a id="sym-540071"></a>

## FOnlineSessionGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 26 · prototype

```
bool FOnlineSessionGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540018)

<a id="sym-540072"></a>

## FOnlineSessionGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 27 · prototype

```
bool FOnlineSessionGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540019)

<a id="sym-540073"></a>

## FOnlineSessionGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 28 · prototype

```
bool FOnlineSessionGDK::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540020)

<a id="sym-540074"></a>

## FOnlineSessionGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 29 · prototype

```
bool FOnlineSessionGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

[Разбор связанной реализации](symbols-0541.md#sym-540021)

<a id="sym-540075"></a>

## FOnlineSessionGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 30 · prototype

```
bool FOnlineSessionGDK::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540022)

<a id="sym-540076"></a>

## FOnlineSessionGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 31 · prototype

```
bool FOnlineSessionGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540023)

<a id="sym-540077"></a>

## FOnlineSessionGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 32 · prototype

```
bool FOnlineSessionGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540024)

<a id="sym-540078"></a>

## FOnlineSessionGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 33 · prototype

```
bool FOnlineSessionGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540031)

<a id="sym-540079"></a>

## FOnlineSessionGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 34 · prototype

```
bool FOnlineSessionGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540032)

<a id="sym-540080"></a>

## FOnlineSessionGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 35 · prototype

```
bool FOnlineSessionGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540033)

<a id="sym-540081"></a>

## FOnlineSessionGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 36 · prototype

```
bool FOnlineSessionGDK::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540034)

<a id="sym-540082"></a>

## FOnlineSessionGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 37 · prototype

```
bool FOnlineSessionGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540035)

<a id="sym-540083"></a>

## FOnlineSessionGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 38 · prototype

```
bool FOnlineSessionGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540036)

<a id="sym-540084"></a>

## FOnlineSessionGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 39 · prototype

```
bool FOnlineSessionGDK::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0541.md#sym-540037)

<a id="sym-540085"></a>

## FOnlineSessionGDK::PingSearchResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 40 · prototype

```
bool FOnlineSessionGDK::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0541.md#sym-540038)

<a id="sym-540086"></a>

## FOnlineSessionGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 41 · prototype

```
bool FOnlineSessionGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540039)

<a id="sym-540087"></a>

## FOnlineSessionGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 42 · prototype

```
bool FOnlineSessionGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540040)

<a id="sym-540088"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 43 · prototype

```
bool FOnlineSessionGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540041)

<a id="sym-540089"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 44 · prototype

```
bool FOnlineSessionGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540042)

<a id="sym-540090"></a>

## FOnlineSessionGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 45 · prototype

```
bool FOnlineSessionGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0541.md#sym-540043)

<a id="sym-540091"></a>

## FOnlineSessionGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 46 · prototype

```
bool FOnlineSessionGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540044)

<a id="sym-540092"></a>

## FOnlineSessionGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 47 · prototype

```
bool FOnlineSessionGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540045)

<a id="sym-540093"></a>

## FOnlineSessionGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 48 · prototype

```
bool FOnlineSessionGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540046)

<a id="sym-540094"></a>

## FOnlineSessionGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 49 · prototype

```
bool FOnlineSessionGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540047)

<a id="sym-540095"></a>

## FOnlineSessionGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 50 · prototype

```
bool FOnlineSessionGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0541.md#sym-540048)

<a id="sym-540096"></a>

## FOnlineSessionGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 51 · prototype

```
bool FOnlineSessionGDK::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0541.md#sym-540049)

<a id="sym-540097"></a>

## FOnlineSessionGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 52 · prototype

```
FOnlineSessionSettings * FOnlineSessionGDK::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540050)

<a id="sym-540098"></a>

## FOnlineSessionGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 53 · prototype

```
bool FOnlineSessionGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0541.md#sym-540051)

<a id="sym-540099"></a>

## FOnlineSessionGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 54 · prototype

```
bool FOnlineSessionGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-540052)

<a id="sym-540100"></a>

## FOnlineSessionGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 55 · prototype

```
bool FOnlineSessionGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540053)

<a id="sym-540101"></a>

## FOnlineSessionGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 56 · prototype

```
bool FOnlineSessionGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0541.md#sym-540054)

<a id="sym-540102"></a>

## FOnlineSessionGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 57 · prototype

```
void FOnlineSessionGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540055)

<a id="sym-540103"></a>

## FOnlineSessionGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 58 · prototype

```
void FOnlineSessionGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540056)

<a id="sym-540104"></a>

## FOnlineSessionGDK::GetNumSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 59 · prototype

```
int32 FOnlineSessionGDK::GetNumSessions()
```

[Разбор связанной реализации](symbols-0541.md#sym-540057)

<a id="sym-540105"></a>

## FOnlineSessionGDK::DumpSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 60 · prototype

```
void FOnlineSessionGDK::DumpSessionState()
```

[Разбор связанной реализации](symbols-0541.md#sym-540058)

<a id="sym-540106"></a>

## FOnlineSessionGDK::AddOnMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 62 · prototype

```
FDelegateHandle FOnlineSessionGDK::AddOnMatchmakingCompleteDelegate_Handle(const FOnMatchmakingCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540025)

<a id="sym-540107"></a>

## FOnlineSessionGDK::ClearOnMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 63 · prototype

```
void FOnlineSessionGDK::ClearOnMatchmakingCompleteDelegate_Handle(FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-0541.md#sym-540026)

<a id="sym-540108"></a>

## FOnlineSessionGDK::TriggerOnMatchmakingCompleteDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 64 · prototype

```
void FOnlineSessionGDK::TriggerOnMatchmakingCompleteDelegates(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0541.md#sym-540027)

<a id="sym-540109"></a>

## FOnlineSessionGDK::AddOnCancelMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 66 · prototype

```
FDelegateHandle FOnlineSessionGDK::AddOnCancelMatchmakingCompleteDelegate_Handle(const FOnCancelMatchmakingCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540028)

<a id="sym-540110"></a>

## FOnlineSessionGDK::ClearOnCancelMatchmakingCompleteDelegate_Handle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 67 · prototype

```
void FOnlineSessionGDK::ClearOnCancelMatchmakingCompleteDelegate_Handle(FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-0541.md#sym-540029)

<a id="sym-540111"></a>

## FOnlineSessionGDK::TriggerOnCancelMatchmakingCompleteDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 68 · prototype

```
void FOnlineSessionGDK::TriggerOnCancelMatchmakingCompleteDelegates(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0541.md#sym-540030)

<a id="sym-540112"></a>

## FOnlineSessionGDK::IsMpaEnabled

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 73 · prototype

```
bool FOnlineSessionGDK::IsMpaEnabled() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540007)

<a id="sym-540113"></a>

## FOnlineSessionGDK::GetMpsdImpl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 75 · prototype

```
const TSharedPtr<FOnlineSessionMpsdGDK> & FOnlineSessionGDK::GetMpsdImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-540114"></a>

## FOnlineSessionGDK::GetMpaImpl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 76 · prototype

```
const TSharedPtr<FOnlineSessionMpaGDK> & FOnlineSessionGDK::GetMpaImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-540115"></a>

## FOnlineSessionGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 78 · prototype

```
void FOnlineSessionGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540059)

<a id="sym-540116"></a>

## FOnlineSessionGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 80 · prototype

```
FNamedOnlineSessionRef FOnlineSessionGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540060)

<a id="sym-540117"></a>

## FOnlineSessionGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 81 · prototype

```
FNamedOnlineSessionRef FOnlineSessionGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540061)

<a id="sym-540118"></a>

## FOnlineSessionGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 82 · prototype

```
FNamedOnlineSession * FOnlineSessionGDK::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540062)

<a id="sym-540119"></a>

## FOnlineSessionGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 83 · prototype

```
FNamedOnlineSession * FOnlineSessionGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540063)

<a id="sym-540120"></a>

## FOnlineSessionGDK::ClearSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 85 · prototype

```
void FOnlineSessionGDK::ClearSessionState(FGDKContextHandle GDKContext,FUniqueNetIdGDKRef NetID)
```

[Разбор связанной реализации](symbols-0541.md#sym-540008)

<a id="sym-540121"></a>

## FOnlineSessionGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionGDK.h, строка 90 · prototype

```
void FOnlineSessionGDK::SaveInviteFromActivation(const FString & ActivationUri)
```

[Разбор связанной реализации](symbols-0541.md#sym-540009)

<a id="sym-540122"></a>

## FOnlineSessionInfoMpaGDK::FOnlineSessionInfoMpaGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 62 · function

```
FOnlineSessionInfoMpaGDK::FOnlineSessionInfoMpaGDK()
```

AST · строки 62–68

```
63 Инициализирует — : IsReady(false) , OwnerId(FUniqueNetIdGDK::EmptyId()) , SessionId(FUniqueNetIdString::Create(FString::FromInt(IDIncrement), GDK_SUBSYSTEM))
67 Операция — IDIncrement++
```

<a id="sym-540123"></a>

## FOnlineSessionInfoMpaGDK::GetBytes

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 70 · function

```
const uint8 * FOnlineSessionInfoMpaGDK::GetBytes() const
```

AST · строки 70–74

```
72 Вызывает check(false)
73 Возвращает NULL
```

<a id="sym-540124"></a>

## FOnlineSessionInfoMpaGDK::GetSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 76 · function

```
int32 FOnlineSessionInfoMpaGDK::GetSize() const
```

Возвращает результат sizeof с аргументами FOnlineSessionInfoMpaGDK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает sizeof(FOnlineSessionInfoMpaGDK)
```

<a id="sym-540125"></a>

## FOnlineSessionInfoMpaGDK::IsValid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 81 · function

```
bool FOnlineSessionInfoMpaGDK::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-540126"></a>

## FOnlineSessionInfoMpaGDK::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 86 · function

```
FString FOnlineSessionInfoMpaGDK::ToString() const
```

AST · строки 86–89

```
88 Возвращает ""
```

<a id="sym-540127"></a>

## FOnlineSessionInfoMpaGDK::ToDebugString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 91 · function

```
FString FOnlineSessionInfoMpaGDK::ToDebugString() const
```

AST · строки 91–94

```
93 Возвращает ""
```

<a id="sym-540128"></a>

## FOnlineSessionInfoMpaGDK::GetSessionId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 96 · function

```
const FUniqueNetId & FOnlineSessionInfoMpaGDK::GetSessionId() const
```

Границы Ctags · строки 96–99

```
98 Возвращает *SessionId
```

<a id="sym-540129"></a>

## FOnlineSessionInfoMpaGDK::SetOwnerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 101 · function

```
void FOnlineSessionInfoMpaGDK::SetOwnerId(FUniqueNetIdRef InOwnerId)
```

Выполняет присваивание OwnerId из InOwnerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в OwnerId значение InOwnerId
```

<a id="sym-540130"></a>

## FOnlineSessionInfoMpaGDK::GetOwnerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 106 · function

```
const FUniqueNetIdRef & FOnlineSessionInfoMpaGDK::GetOwnerId() const
```

Границы Ctags · строки 106–109

```
108 Возвращает OwnerId
```

<a id="sym-540131"></a>

## FOnlineSessionInfoMpaGDK::GetHostAddr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 111 · function

```
TSharedPtr<class FInternetAddr> FOnlineSessionInfoMpaGDK::GetHostAddr() const
```

AST · строки 111–114

```
113 Возвращает HostAddr
```

<a id="sym-540132"></a>

## FOnlineSessionInfoMpaGDK::SetHostAddr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 116 · function

```
void FOnlineSessionInfoMpaGDK::SetHostAddr(TSharedPtr<class FInternetAddr> InAddr)
```

Выполняет присваивание HostAddr из InAddr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в HostAddr значение InAddr
```

<a id="sym-540133"></a>

## FOnlineSessionInfoMpaGDK::IsSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 121 · function

```
bool FOnlineSessionInfoMpaGDK::IsSessionReady() const
```

AST · строки 121–124

```
123 Возвращает IsReady
```

<a id="sym-540134"></a>

## FOnlineSessionInfoMpaGDK::SetSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 126 · function

```
void FOnlineSessionInfoMpaGDK::SetSessionReady()
```

Выполняет присваивание IsReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в IsReady значение true
```

<a id="sym-540135"></a>

## FOnlineSessionInfoMpaGDK::ContainsLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 131 · function

```
bool FOnlineSessionInfoMpaGDK::ContainsLocalPlayer(uint64 Xuid) const
```

Возвращает результат RegisteredLocalXuids.Contains с аргументами Xuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает RegisteredLocalXuids.Contains(Xuid)
```

<a id="sym-540136"></a>

## FOnlineSessionInfoMpaGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 136 · function

```
void FOnlineSessionInfoMpaGDK::RegisterLocalPlayer(uint64 Xuid)
```

Передаёт управление RegisteredLocalXuids.Add с аргументами Xuid. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает RegisteredLocalXuids.Add(Xuid)
```

<a id="sym-540137"></a>

## FOnlineSessionInfoMpaGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 141 · function

```
void FOnlineSessionInfoMpaGDK::UnregisterLocalPlayer(uint64 Xuid)
```

Передаёт управление RegisteredLocalXuids.Remove с аргументами Xuid. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает RegisteredLocalXuids.Remove(Xuid)
```

<a id="sym-540138"></a>

## FOnlineSessionMpaGDK::FOnlineSessionMpaGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 166 · function

```
FOnlineSessionMpaGDK::FOnlineSessionMpaGDK(class FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 166–169

```
167 Инициализирует — : GDKSubsystem(InSubsystem)
168 Пустое тело функции.
```

<a id="sym-540139"></a>

## FOnlineSessionMpaGDK::ClearSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 171 · function

```
void FOnlineSessionMpaGDK::ClearSessionState(FGDKContextHandle GDKContext,FUniqueNetIdGDKRef NetID)
```

AST · строки 171–175

```
174 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKMpaDeleteActivity>(GDKSubsystem, GDKContext, NetID, FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete::CreateLambda([](bool Success) {}))
```

<a id="sym-540140"></a>

## FOnlineSessionMpaGDK::ClearSessionState::__anon95b535910102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 174 · function

```
FOnlineSessionMpaGDK::ClearSessionState::__anon95b535910102(bool Success)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Пустое тело функции.
```

<a id="sym-540141"></a>

## FOnlineSessionMpaGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 177 · function

```
FUniqueNetIdPtr FOnlineSessionMpaGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 177–185

```
179 Объявляет — FUniqueNetIdPtr SessionId;
180 Если (!SessionIdStr.IsEmpty())
182   Записывает в SessionId значение FUniqueNetIdString::Create(SessionIdStr, GDK_SUBSYSTEM)
184 Возвращает SessionId
```

<a id="sym-540142"></a>

## FOnlineSessionMpaGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 187 · function

```
FNamedOnlineSession * FOnlineSessionMpaGDK::GetNamedSession(FName SessionName)
```

AST · строки 187–198

```
189 Объявляет — FScopeLock ScopeLock(&SessionLock);
190 Перебор — for (FNamedOnlineSessionRef& Session : Sessions)
192   Если (Session->SessionName == SessionName)
194     Возвращает &Session.Get()
197 Возвращает nullptr
```

<a id="sym-540143"></a>

## FOnlineSessionMpaGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 200 · function

```
FNamedOnlineSessionPtr FOnlineSessionMpaGDK::GetNamedSessionPtr(FName SessionName) const
```

AST · строки 200–211

```
202 Объявляет — FScopeLock ScopeLock(&SessionLock);
203 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
205   Если (Session->SessionName == SessionName)
207     Возвращает Session
210 Возвращает nullptr
```

<a id="sym-540144"></a>

## FOnlineSessionMpaGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 213 · function

```
void FOnlineSessionMpaGDK::RemoveNamedSession(FName SessionName)
```

AST · строки 213–225

```
215 Объявляет — FScopeLock ScopeLock(&SessionLock);
216 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
218   Если (Sessions[SearchIndex]->SessionName == SessionName)
220     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Removing Session %s"), *SessionName.ToString())
221     Вызывает Sessions.RemoveAtSwap(SearchIndex)
222     Завершает вызов без значения
```

<a id="sym-540145"></a>

## FOnlineSessionMpaGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 227 · function

```
bool FOnlineSessionMpaGDK::HasPresenceSession() const
```

AST · строки 227–239

```
229 Объявляет — FScopeLock ScopeLock(&SessionLock);
230 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
232   Если (Session->SessionSettings.bUsesPresence)
234     Возвращает true
238 Возвращает false
```

<a id="sym-540146"></a>

## FOnlineSessionMpaGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 241 · function

```
EOnlineSessionState::Type FOnlineSessionMpaGDK::GetSessionState(FName SessionName) const
```

AST · строки 241–253

```
243 Объявляет — FScopeLock ScopeLock(&SessionLock);
244 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
246   Если (Session->SessionName == SessionName)
248     Возвращает Session->SessionState
252 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-540147"></a>

## FOnlineSessionMpaGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 255 · function

```
bool FOnlineSessionMpaGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 255–267

```
257 Объявляет — FUniqueNetIdPtr UniqueId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(HostingPlayerControllerIndex);
258 Если (!UniqueId.IsValid())
260   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Couldn't find unique id for HostingPlayerNum %d"), HostingPlayerControllerIndex)
261   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
262   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
263   Возвращает false
266 Возвращает CreateSession(*UniqueId, SessionName, NewSessionSettings)
```

<a id="sym-540148"></a>

## FOnlineSessionMpaGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 269 · function

```
bool FOnlineSessionMpaGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 269–347

```
272 Если (GetNamedSessionPtr(SessionName).IsValid())
274   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
275   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
276   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
277   Возвращает false
280 Объявляет — FUniqueNetIdGDKRef HostGDKId = FUniqueNetIdGDK::Cast(HostingPlayerId);
282 Объявляет — FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete CreateSessionCompleteDelegate = FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings) { if (!bWasSuccessful) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); return; } FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName); if (!NamedSession.IsValid()) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false); return; } NamedSession->bHosting = true; NamedSession->HostingPlayerNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(*HostGDKId); FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = MakeShared<FOnlineSessionInfoMpaGDK>(); GDKSessionInfo->SetSessionReady(); GDKSessionInfo->SetOwnerId(HostGDKId); NamedSession->SessionInfo = GDKSessionInfo; NamedSession->SessionState = EOnlineSessionState::Pending; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); }, HostGDKId, NewSessionSettings);
313 Объявляет — FNamedOnlineSessionRef Session = AddNamedSessionRef(SessionName, NewSessionSettings);
314 Записывает в Session->SessionState значение EOnlineSessionState::Creating
315 Записывает в Session->bHosting значение true
316 Записывает в Session->LocalOwnerId значение HostGDKId
318 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(HostingPlayerId);
319 Объявляет — uint64 GDKUserId;
321 Если (!GDKContext || FAILED(XblContextGetXboxUserId(GDKContext, &GDKUserId)))
323   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Failed to create async create session operation"))
324   Вызывает RemoveNamedSession(SessionName)
326   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
327   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
328   Возвращает false
331 Объявляет — FString ConnectionString;
332 Вызывает NewSessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
334 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaSetActivity>( GDKSubsystem, GDKContext, FUniqueNetIdGDK::Create(GDKUserId), SessionName, ConnectionString, "", 1, // The owner true, NewSessionSettings, CreateSessionCompleteDelegate)
346 Возвращает true
```

<a id="sym-540149"></a>

## FOnlineSessionMpaGDK::CreateSession::__anon95b535910202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 283 · function

```
FOnlineSessionMpaGDK::CreateSession::__anon95b535910202(bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings)
```

Лямбда AST · строки 283–310

```
282 Захват лямбды — [this]
284 Если (!bWasSuccessful)
286   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
287   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
288   Завершает вызов без значения
291 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
292 Если (!NamedSession.IsValid())
294   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
295   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
296   Завершает вызов без значения
299 Записывает в NamedSession->bHosting значение true
300 Записывает в NamedSession->HostingPlayerNum значение GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(*HostGDKId)
302 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = MakeShared<FOnlineSessionInfoMpaGDK>();
303 Вызывает GDKSessionInfo->SetSessionReady()
304 Вызывает GDKSessionInfo->SetOwnerId(HostGDKId)
305 Записывает в NamedSession->SessionInfo значение GDKSessionInfo
306 Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
308 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_CreateSession_Delegate)
309 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540150"></a>

## FOnlineSessionMpaGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 349 · function

```
bool FOnlineSessionMpaGDK::StartSession(FName SessionName)
```

AST · строки 349–379

```
351 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
352 Если (!Session.IsValid())
354   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online game for session (%s) that hasn't been created"), *SessionName.ToString())
356   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_StartSession_Delegate)
357   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, false)
358   Возвращает false
362 Если (Session->SessionState != EOnlineSessionState::Pending && Session->SessionState != EOnlineSessionState::Ended)
365   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
368   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_StartSession_Delegate)
369   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, false)
370   Возвращает false
374 Записывает в Session->SessionState значение EOnlineSessionState::InProgress
376 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_StartSession_Delegate)
377 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, true)
378 Возвращает true
```

<a id="sym-540151"></a>

## FOnlineSessionMpaGDK::ShareMatchmakingString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 382 · function

```
void FOnlineSessionMpaGDK::ShareMatchmakingString(FString & ConnectString)
```

AST · строки 382–421

```
384 Если (MMState.MMLocalPlayers.Num() == 0)
386   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpaGDK::ShareMatchmakingString No local players"))
387   Завершает вызов без значения
389 Объявляет — FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(MMState.MMLocalPlayers[0]);
391 Если (HaveEntityIdForXuid(FirstUserNetId->ToUint64()))
393   Объявляет — const auto ConnectStringConv = StringCast<UTF8CHAR>(*ConnectString);
394   Объявляет — const char* const ConnectStringPtr = reinterpret_cast<const char*>(ConnectStringConv.Get());
395   Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
396   Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
398   Объявляет — PFLobbyDataUpdate LobbyUpdate{nullptr,nullptr,nullptr,nullptr,0,nullptr,nullptr,1,&KeyPtr,&ConnectStringPtr};
400   Объявляет — PFEntityKey LocalUserEntity;
401   Записывает в LocalUserEntity.id значение GetEntityIdForXuid(FirstUserNetId->ToUint64())
402   Записывает в LocalUserEntity.type значение PLAYER_ENTITY
404   Объявляет — HRESULT Result = PFLobbyPostUpdate(MMState.MMLobby,&LocalUserEntity,&LobbyUpdate,nullptr,nullptr);
406   Если (FAILED(Result))
408     Вызывает CancelMatchmaking(FirstUserNetId.Get(), MMState.MMSessionName)
409     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpaGDK::ShareMatchmakingString Lobby update Failed"))
411   Иначе
413     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpaGDK::ShareMatchmakingString Success"))
416 Иначе
418   Вызывает CancelMatchmaking(FirstUserNetId.Get(), MMState.MMSessionName)
419   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpaGDK::ShareMatchmakingString No Playfab Entity found for user"))
```

<a id="sym-540152"></a>

## FOnlineSessionMpaGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 425 · function

```
bool FOnlineSessionMpaGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST с фрагментами · строки 425–553

```
427 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpaGDK::UpdateSession %s"), *SessionName.ToString())
428 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
429 Если (!NamedSession.IsValid())
431   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it does not exist"), *SessionName.ToString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
437   Возвращает false
440 Объявляет — EOnlineSessionState::Type SessionState = NamedSession->SessionState;
441 Если (SessionState <= EOnlineSessionState::Creating || SessionState >= EOnlineSessionState::Destroying)
443   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, SessionState]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it is state %s, which may not be updated"), *SessionName.ToString(), EOnlineSessionState::ToString(SessionState)); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
449   Возвращает false
452 Если (!bShouldRefreshOnlineData)
454   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, SessionState]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, true); })
459   Возвращает true
462 Записывает в NamedSession->SessionSettings значение UpdatedSessionSettings
464 Объявляет — FGDKContextHandle GDKContext;
465 Объявляет — const FUniqueNetIdPtr& HostNetId(NamedSession->OwningUserId);
466 Если (HostNetId.IsValid())
468   Записывает в GDKContext значение GDKSubsystem->GetGDKContext(*HostNetId)
471 Если (!GDKContext.IsValid())
473   Объявляет — const FUniqueNetIdPtr& LocalOwnerId(NamedSession->LocalOwnerId);
474   Если (LocalOwnerId.IsValid())
476     Записывает в GDKContext значение GDKSubsystem->GetGDKContext(*LocalOwnerId)
480 Если (!GDKContext.IsValid())
482   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
487   Возвращает false
490 Объявляет — uint64 GDKUserId;
491 Если (FAILED(XblContextGetXboxUserId(GDKContext, &GDKUserId)))
493   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
498   Возвращает false
501 Объявляет — FUniqueNetIdGDKRef HostGDKId = FUniqueNetIdGDK::Cast(*NamedSession->LocalOwnerId);
503 Объявляет — FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete UpdateSessionCompleteDelegate = FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings) { if (!bWasSuccessful) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); return; } FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName); if (!NamedSession.IsValid()) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); return; } FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo); GDKSessionInfo->SetSessionReady(); GDKSessionInfo->SetOwnerId(HostGDKId); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, true); }, HostGDKId, UpdatedSessionSettings);
528 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo);
530 Объявляет — FString ConnectionString;
531 Вызывает UpdatedSessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
533 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
534   Если (!ConnectionString.IsEmpty() && MMState.MMSessionName == SessionName)
536     Вызывает ShareMatchmakingString(ConnectionString)
540 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaSetActivity>( GDKSubsystem, GDKContext, FUniqueNetIdGDK::Create(GDKUserId), SessionName, ConnectionString, "", NamedSession->RegisteredPlayers.Num(), true, UpdatedSessionSettings, UpdateSessionCompleteDelegate)
552 Возвращает true
```

<a id="sym-540153"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 432 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910302()
```

Лямбда AST · строки 432–436

```
431 Захват лямбды — [this, SessionName]
433 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it does not exist"), *SessionName.ToString())
434 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate)
435 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540154"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 444 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910402()
```

Лямбда AST · строки 444–448

```
443 Захват лямбды — [this, SessionName, SessionState]
445 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it is state %s, which may not be updated"), *SessionName.ToString(), EOnlineSessionState::ToString(SessionState))
446 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate)
447 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540155"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 455 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910502()
```

Лямбда AST · строки 455–458

```
454 Захват лямбды — [this, SessionName, SessionState]
456 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate)
457 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, true)
```

<a id="sym-540156"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 483 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910602()
```

Лямбда AST · строки 483–486

```
482 Захват лямбды — [this, SessionName]
484 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate)
485 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540157"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 494 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910702()
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [this, SessionName]
495 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UpdateSession_Delegate)
496 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540158"></a>

## FOnlineSessionMpaGDK::UpdateSession::__anon95b535910802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 504 · function

```
FOnlineSessionMpaGDK::UpdateSession::__anon95b535910802(bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings)
```

Лямбда AST · строки 504–526

```
503 Захват лямбды — [this]
505 Если (!bWasSuccessful)
507   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate)
508   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
509   Завершает вызов без значения
512 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
513 Если (!NamedSession.IsValid())
515   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate)
516   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
517   Завершает вызов без значения
520 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo);
521 Вызывает GDKSessionInfo->SetSessionReady()
522 Вызывает GDKSessionInfo->SetOwnerId(HostGDKId)
524 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_UpdateSession_Delegate)
525 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, true)
```

<a id="sym-540159"></a>

## FOnlineSessionMpaGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 555 · function

```
bool FOnlineSessionMpaGDK::EndSession(FName SessionName)
```

AST · строки 555–581

```
557 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
558 Если (!Session.IsValid())
560   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end an online game for session (%s) that hasn't been created"), *SessionName.ToString())
562   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_EndSession_Delegate)
563   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, false)
564   Возвращает false
567 Если (Session->SessionState != EOnlineSessionState::InProgress)
569   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
572   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_EndSession_Delegate)
573   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, false)
574   Возвращает false
577 Записывает в Session->SessionState значение EOnlineSessionState::Ended
578 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_EndSession_Delegate)
579 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, true)
580 Возвращает true
```

<a id="sym-540160"></a>

## FOnlineSessionMpaGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 583 · function

```
bool FOnlineSessionMpaGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 583–700

```
585 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Attempting to destroy session %s"), *SessionName.ToString())
587 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
588 Если (!Session.IsValid())
590   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't destroy a null online session (%s)"), *SessionName.ToString())
591   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_NamedSessionInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, false); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_NamedSessionInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false); } })
602   Возвращает false
605 Если (Session->SessionState == EOnlineSessionState::Destroying)
607   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Already in process of destroying session (%s)"), *SessionName.ToString())
608   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionStateDestroying_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, false); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionStateDestroying_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false); } })
619   Возвращает false
622 Записывает в Session->SessionState значение EOnlineSessionState::Destroying
625 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(Session->SessionInfo);
626 Если (!GDKSessionInfo.IsValid())
628   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Destroying an online session (%s) will null GDK info. No writes to the MPA will occur."), *SessionName.ToString())
629   Вызывает RemoveNamedSession(SessionName)
630   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionInfoInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, true); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionInfoInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true); } })
641   Возвращает true
644 Если (!GDKSessionInfo->IsSessionReady())
646   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Destroying a session with a null GDK MultiplayerSession (%s)"), *SessionName.ToString())
647   Вызывает RemoveNamedSession(SessionName)
648   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, true); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true); } })
659   Возвращает true
662 Объявляет — FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete DestroySessionCompleteDelegate = FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FOnDestroySessionCompleteDelegate CompletionDelegate) { RemoveNamedSession(SessionName); { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_CompleteDelegate); CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_Delegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful); } }, SessionName, CompletionDelegate);
677 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*GDKSessionInfo->GetOwnerId());
679 Объявляет — uint64 GDKUserId;
680 Если (FAILED(XblContextGetXboxUserId(GDKContext, &GDKUserId)))
682   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Destroying a session with a null GDKUserId (%s)"), *SessionName.ToString())
683   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKUserIdInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, true); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKUserIdInvalid_CompletionDelegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true); } })
694   Возвращает true
697 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaDeleteActivity>(GDKSubsystem, GDKContext, FUniqueNetIdGDK::Create(GDKUserId), DestroySessionCompleteDelegate)
699 Возвращает true
```

<a id="sym-540161"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 592 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910902()
```

Лямбда AST · строки 592–601

```
591 Захват лямбды — [this, SessionName, CompletionDelegate]
594 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_NamedSessionInvalid_CompletionDelegate)
595 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
598 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_NamedSessionInvalid_TriggerDelegates)
599 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false)
```

<a id="sym-540162"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 609 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910a02()
```

Лямбда AST · строки 609–618

```
608 Захват лямбды — [this, SessionName, CompletionDelegate]
611 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionStateDestroying_CompletionDelegate)
612 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
615 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionStateDestroying_TriggerDelegates)
616 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false)
```

<a id="sym-540163"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 631 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910b02()
```

Лямбда AST · строки 631–640

```
630 Захват лямбды — [this, SessionName, CompletionDelegate]
633 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionInfoInvalid_CompletionDelegate)
634 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, true)
637 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_SessionInfoInvalid_TriggerDelegates)
638 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true)
```

<a id="sym-540164"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 649 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910c02()
```

Лямбда AST · строки 649–658

```
648 Захват лямбды — [this, SessionName, CompletionDelegate]
651 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_CompletionDelegate)
652 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, true)
655 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_TriggerDelegates)
656 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true)
```

<a id="sym-540165"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 663 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910d02(bool bWasSuccessful, FName SessionName, FOnDestroySessionCompleteDelegate CompletionDelegate)
```

Лямбда AST · строки 663–675

```
662 Захват лямбды — [this]
664 Вызывает RemoveNamedSession(SessionName)
667 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_CompleteDelegate)
668 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
672 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_Delegates)
673 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540166"></a>

## FOnlineSessionMpaGDK::DestroySession::__anon95b535910e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 684 · function

```
FOnlineSessionMpaGDK::DestroySession::__anon95b535910e02()
```

Лямбда AST · строки 684–693

```
683 Захват лямбды — [this, SessionName, CompletionDelegate]
686 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKUserIdInvalid_CompletionDelegate)
687 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, true)
690 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_DestroySession_GDKUserIdInvalid_CompletionDelegate)
691 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true)
```

<a id="sym-540167"></a>

## FOnlineSessionMpaGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 702 · function

```
bool FOnlineSessionMpaGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

AST · строки 702–705

```
704 Возвращает IsPlayerInSessionImpl(GDKSubsystem->GetSessionInterface().Get(), SessionName, UniqueId)
```

<a id="sym-540168"></a>

## FOnlineSessionMpaGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 707 · function

```
bool FOnlineSessionMpaGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 707–770

```
710 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
711   Объявляет — HRESULT Result = S_OK;
713   Если (!PlayfabHandle)
715     Объявляет — FString PlayFabAppId;
716     Если (GConfig->GetString(TEXT("PlayFab"), TEXT("AppId"), PlayFabAppId, GEngineIni))
718       Ветка препроцессора — #if _GRDK_EDITION < 251000 || WITH_LEGACY_GDK_FOLDER_STRUCTURE
719         Записывает в Result значение PFMultiplayerInitialize(TCHAR_TO_UTF8(*PlayFabAppId), &PlayfabHandle)
720         Ветка препроцессора — #else
721           Объявляет — auto ConvertedAppId = StringCast<ANSICHAR>(*PlayFabAppId);
722           Объявляет — const MultiplayerInitializationConfiguration Config = { .titleId = ConvertedAppId.Get(), };
726           Записывает в Result значение PFMultiplayerInitialize(&Config, &PlayfabHandle)
729       Если (FAILED(Result))
731         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Playfab Multiplyer failed to initialize. Matchmaking unvailable"))
732         Возвращает false
735     Иначе
737       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Playfab Multiplyer is not configured. No AppidId"))
738       Возвращает false
743   Объявляет — FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(LocalPlayers[0]);
744   Если (HaveEntityIdForXuid(FirstUserNetId->ToUint64()))
746     Объявляет — PFEntityKey LocalUserEntity;
748     Записывает в LocalUserEntity.id значение GetEntityIdForXuid(FirstUserNetId->ToUint64())
749     Записывает в LocalUserEntity.type значение PLAYER_ENTITY
750     Записывает в Result значение PFMultiplayerSetEntityToken(PlayfabHandle, &LocalUserEntity, GetEntityTokenForXuid(FirstUserNetId->ToUint64()))
751     Если (FAILED(Result))
753       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Playfab Failed to set entity token"))
754       Возвращает false
757   Иначе
759     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No Playfab entity ID for local user"))
760     Возвращает false
763   Возвращает CreateMatchmakingTicket(LocalPlayers, SessionName, NewSessionSettings)
765   Ветка препроцессора — #else // UE_PLAYFAB_MATCHMAKING
766     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("This MPA implementation is supposed be used with external matchmaking. Set EnablePlayfabMatchmaking=true in XSX.ini or use Playfab OSS plugin instead for platform matchmaking if needed: https://github.com/PlayFab/PlayFabMultiplayerUnreal"))
767     Возвращает false
```

<a id="sym-540169"></a>

## FOnlineSessionMpaGDK::CreateMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 772 · function

```
bool FOnlineSessionMpaGDK::CreateMatchmakingTicket(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 772–821

```
774 Объявляет — FString MatchHopperName;
775 Объявляет — const FOnlineSessionSetting* HopperSetting = NewSessionSettings.Settings.Find(SETTING_MATCHING_HOPPER);
776 Если (HopperSetting)
778   Вызывает HopperSetting->Data.GetValue(MatchHopperName)
780 Объявляет — const auto QueueName = StringCast<UTF8CHAR>(*MatchHopperName);
782 Объявляет — PFMatchmakingTicketConfiguration Configuration{};
783 Записывает в Configuration.queueName значение (const char*)QueueName.Get()
784 Записывает в Configuration.timeoutInSeconds значение 120
785 Объявляет — TArray<PFEntityKey> Keys;
786 Объявляет — TArray<char*> Attributes;
787 Объявляет — char Placeholder[] = "";
788 Объявляет — uint64 Xuid = 0;
789 Цикл — for (int32 i = 0; i < LocalPlayers.Num(); ++i)
791   Записывает в Xuid значение StaticCastSharedRef<const FUniqueNetIdGDK>(LocalPlayers[i])->ToUint64()
792   Если (HaveEntityIdForXuid(Xuid))
794     Вызывает Keys.Emplace(GetEntityIdForXuid(Xuid), "title_player_account")
795     Вызывает Attributes.Add(Placeholder)
798 Вызывает Attributes.SetNum(Keys.Num())
799 Вызывает MMState.Reset()
801 Объявляет — HRESULT Result = PFMultiplayerCreateMatchmakingTicket( PlayfabHandle, static_cast<uint32_t>(Keys.Num()), Keys.GetData(), Attributes.GetData(), &Configuration, nullptr, &MMState.MMticket);
810 Если (FAILED(Result))
812   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create matchmaking ticket"))
813   Возвращает false
817 Записывает в MMState.MMLocalPlayers значение LocalPlayers
818 Записывает в MMState.MMSessionSettings значение NewSessionSettings
819 Записывает в MMState.MMSessionName значение SessionName
820 Возвращает true
```

<a id="sym-540170"></a>

## FOnlineSessionMpaGDK::CleanupMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 825 · function

```
bool FOnlineSessionMpaGDK::CleanupMatchmaking()
```

AST · строки 825–840

```
827 Если (MMState.MMticket)
829   Объявляет — HRESULT Result = PFMultiplayerDestroyMatchmakingTicket(PlayfabHandle, MMState.MMticket);
830   Объявляет — bool bSuccess = SUCCEEDED(Result);
831   Вызывает UE_CLOG_ONLINE_SESSION(!bSuccess, Warning, TEXT("Failed to cleanup Playfab Matchamking ticket. Result = (0x% 0.8X)"), Result)
832   Если (bSuccess)
834     Вызывает MMState.Reset()
836   Возвращает bSuccess
838 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to cleanup Playfab Matchamking. No Matchmaking in progress."))
839 Возвращает false
```

<a id="sym-540171"></a>

## FOnlineSessionMpaGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 843 · function

```
bool FOnlineSessionMpaGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 843–853

```
845 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
846   Объявляет — bool bSuccess = CleanupMatchmaking();
847   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelMatchmakingCompleteDelegates(MMState.MMSessionName, bSuccess)
848   Возвращает bSuccess
849   Ветка препроцессора — #else
850     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("This MPA implementation is supposed be used with game customized matchmaking. Use Playfab OSS plugin instead for platform matchmaking if needed: https://github.com/PlayFab/PlayFabMultiplayerUnreal"))
851     Возвращает false
```

<a id="sym-540172"></a>

## FOnlineSessionMpaGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 855 · function

```
bool FOnlineSessionMpaGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 855–865

```
857 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
858   Объявляет — bool bSuccess = CleanupMatchmaking();
859   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelMatchmakingCompleteDelegates(MMState.MMSessionName, bSuccess)
860   Возвращает bSuccess
861   Ветка препроцессора — #else
862     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("This MPA implementation is supposed be used with game customized matchmaking. Use Playfab OSS plugin instead for platform matchmaking if needed: https://github.com/PlayFab/PlayFabMultiplayerUnreal"))
863     Возвращает false
```

<a id="sym-540173"></a>

## FOnlineSessionMpaGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 867 · function

```
bool FOnlineSessionMpaGDK::FindSessions(int32 SearchingPlayerControllerIndex,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 867–873

```
870 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring GDK Session Search request, no such feature when use MPA."))
871 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindSessionsCompleteDelegates(false)
872 Возвращает false
```

<a id="sym-540174"></a>

## FOnlineSessionMpaGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 875 · function

```
bool FOnlineSessionMpaGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 875–881

```
878 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring GDK Session Search request, no such feature when use MPA."))
879 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindSessionsCompleteDelegates(false)
880 Возвращает false
```

<a id="sym-540175"></a>

## FOnlineSessionMpaGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 883 · function

```
bool FOnlineSessionMpaGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

AST · строки 883–936

```
885 Если (!Private::CVarGdkMpaFindSessionByIdEnabled.GetValueOnAnyThread())
887   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Ignoring GDK Session find request, no such feature when use MPA"))
888   Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindSessionById_Delegate); CompletionDelegate.ExecuteIfBound(0, false, FOnlineSessionSearchResult()); })
893   Возвращает false
896 Объявляет — int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(SearchingUserId);
898 Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
900   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Failed to find LocalUserNum"))
901   Вызывает CompletionDelegate.ExecuteIfBound(0, false/*bWasSuccessful*/, FOnlineSessionSearchResult())
902   Возвращает false
905 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
906 Если (!GDKContext.IsValid())
908   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Failed to find GDKContext"))
909   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false/*bWasSuccessful*/, FOnlineSessionSearchResult())
910   Возвращает false
913 Объявляет — TArray<uint64> FriendListXuids;
914 Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(FriendId);
915 Вызывает FriendListXuids.Add(GDKFriend->ToUint64())
917 Объявляет — FOnlineAsyncTaskGDKMpaGetActivities::FOnComplete GetActivitiesCompleteDelegate = FOnlineAsyncTaskGDKMpaGetActivities::FOnComplete::CreateLambda([this, LocalUserNum, CompletionDelegate](bool bWasSuccessful, TArray<FOnlineSession>&& OnlineSessions) { if (!bWasSuccessful || OnlineSessions.IsEmpty()) { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Failed to get MPA activity")); CompletionDelegate.ExecuteIfBound(LocalUserNum, false/*bWasSuccessful*/, FOnlineSessionSearchResult()); return; } UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Retrieved latest MPA activity")); FOnlineSession OnlineSession = MoveTemp(OnlineSessions[0]); OnlineSession.SessionInfo = MakeShared<FOnlineSessionInfoMpaGDK>(); FOnlineSessionSearchResult SearchResult; SearchResult.Session = MoveTemp(OnlineSession); CompletionDelegate.ExecuteIfBound(LocalUserNum, true/*bWasSuccessful*/, SearchResult); });
934 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaGetActivities>(GDKSubsystem, GDKContext, FriendListXuids, GetActivitiesCompleteDelegate)
935 Возвращает true
```

<a id="sym-540176"></a>

## FOnlineSessionMpaGDK::FindSessionById::__anon95b535910f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 889 · function

```
FOnlineSessionMpaGDK::FindSessionById::__anon95b535910f02()
```

Лямбда AST · строки 889–892

```
888 Захват лямбды — [this, CompletionDelegate]
890 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindSessionById_Delegate)
891 Вызывает CompletionDelegate.ExecuteIfBound(0, false, FOnlineSessionSearchResult())
```

<a id="sym-540177"></a>

## FOnlineSessionMpaGDK::FindSessionById::__anon95b535911002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 917 · function

```
FOnlineSessionMpaGDK::FindSessionById::__anon95b535911002(bool bWasSuccessful, TArray<FOnlineSession>&& OnlineSessions)
```

Лямбда AST · строки 917–932

```
917 Захват лямбды — [this, LocalUserNum, CompletionDelegate]
918 Если (!bWasSuccessful || OnlineSessions.IsEmpty())
920   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Failed to get MPA activity"))
921   Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false/*bWasSuccessful*/, FOnlineSessionSearchResult())
922   Завершает вызов без значения
925 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpaGDK::FindSessionById] Retrieved latest MPA activity"))
926 Объявляет — FOnlineSession OnlineSession = MoveTemp(OnlineSessions[0]);
927 Записывает в OnlineSession.SessionInfo значение MakeShared<FOnlineSessionInfoMpaGDK>()
929 Объявляет — FOnlineSessionSearchResult SearchResult;
930 Записывает в SearchResult.Session значение MoveTemp(OnlineSession)
931 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, true/*bWasSuccessful*/, SearchResult)
```

<a id="sym-540178"></a>

## FOnlineSessionMpaGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 938 · function

```
bool FOnlineSessionMpaGDK::CancelFindSessions()
```

AST · строки 938–948

```
941 Вызывает GDKSubsystem->ExecuteNextTick([this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_CancelFindSessions_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelFindSessionsCompleteDelegates(false); })
947 Возвращает false
```

<a id="sym-540179"></a>

## FOnlineSessionMpaGDK::CancelFindSessions::__anon95b535911102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 942 · function

```
FOnlineSessionMpaGDK::CancelFindSessions::__anon95b535911102()
```

Лямбда AST · строки 942–945

```
941 Захват лямбды — [this]
943 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_CancelFindSessions_Delegate)
944 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelFindSessionsCompleteDelegates(false)
```

<a id="sym-540180"></a>

## FOnlineSessionMpaGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 950 · function

```
bool FOnlineSessionMpaGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST с фрагментами · строки 950–976

```
952 Объявляет — FUniqueNetIdPtr UniqueId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(ControllerIndex);
953 Если (!UniqueId.IsValid())
955   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, ControllerIndex, this]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("JoinSession failed; unable to find player at index %d"), ControllerIndex); #ifdef UE_PLAYFAB_MATCHMAKING if (MMState.MMticket != nullptr) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false); CleanupMatchmaking(); } else #endif// UE_PLAYFAB_MATCHMAKING { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); } })
972   Возвращает false
975 Возвращает JoinSession(*UniqueId, SessionName, DesiredSession)
```

<a id="sym-540181"></a>

## FOnlineSessionMpaGDK::JoinSession::__anon95b535911202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 956 · function

```
FOnlineSessionMpaGDK::JoinSession::__anon95b535911202()
```

Лямбда AST с фрагментами · строки 956–971

```
955 Захват лямбды — [SessionName, ControllerIndex, this]
957 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("JoinSession failed; unable to find player at index %d"), ControllerIndex)
958 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
959   Если (MMState.MMticket != nullptr)
961     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
962     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false)
963     Вызывает CleanupMatchmaking()
965   Фрагмент с неоднозначным синтаксисом — else
968 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
969 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540182"></a>

## FOnlineSessionMpaGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 978 · function

```
bool FOnlineSessionMpaGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST с фрагментами · строки 978–1103

```
980 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("User %s Attempting to join session %s"), *UserId.ToDebugString(), *SessionName.ToString())
982 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(UserId);
983 Если (!GDKContext.IsValid())
985   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session %s failed, user %s has no GDK context"), *SessionName.ToString(), *UserId.ToDebugString())
986   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); })
991   Возвращает false
995 Объявляет — FNamedOnlineSessionPtr NamedSessionCheck = GetNamedSessionPtr(SessionName);
996 Если (NamedSessionCheck.IsValid())
998   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session failed; already in session of type %s, you must leave session before joining"), *SessionName.ToString())
1000   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::AlreadyInSession); })
1005   Возвращает false
1008 Объявляет — const FOnlineSessionSettings& SessionSettings = DesiredSession.Session.SessionSettings;
1010 Объявляет — FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete JoinSessionCompleteDelegate = FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings) { if (!bWasSuccessful) { #ifdef UE_PLAYFAB_MATCHMAKING if (MMState.MMticket != nullptr) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false); CleanupMatchmaking(); } else #endif // UE_PLAYFAB_MATCHMAKING { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); } return; } FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName); if (!NamedSession.IsValid()) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::SessionDoesNotExist); return; } FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo); if (!GDKSessionInfo.IsValid() || !GDKSessionInfo->IsValid()) { GDKSessionInfo = MakeShared<FOnlineSessionInfoMpaGDK>(); } GDKSessionInfo->SetSessionReady(); GDKSessionInfo->SetOwnerId(HostGDKId); NamedSession->SessionState = EOnlineSessionState::Pending; #ifdef UE_PLAYFAB_MATCHMAKING if (MMState.MMticket != nullptr) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, true); CleanupMatchmaking(); } else #endif // UE_PLAYFAB_MATCHMAKING { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::Success); } }, FUniqueNetIdGDK::Create(UserId), SessionSettings);
1063 Объявляет — FString SessionURI;
1064 Если (SessionSettings.Get(SETTING_GAME_SESSION_URI, SessionURI))
1066   Объявляет — FNamedOnlineSessionRef NamedSession = AddNamedSessionRef(SessionName, SessionSettings);
1068   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaSetActivity>( GDKSubsystem, GDKContext, FUniqueNetIdGDK::Cast(UserId), SessionName, SessionURI, "", 1, true, SessionSettings, JoinSessionCompleteDelegate)
1079   Возвращает true
1083 Объявляет — FNamedOnlineSessionRef NamedSession = AddNamedSessionRef(SessionName, DesiredSession.Session);
1084 Записывает в NamedSession->HostingPlayerNum значение INDEX_NONE
1085 Записывает в NamedSession->LocalOwnerId значение FUniqueNetIdGDK::Cast(UserId)
1087 Объявляет — FString ConnectionString;
1088 Вызывает SessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
1090 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaSetActivity>( GDKSubsystem, GDKContext, FUniqueNetIdGDK::Cast(UserId), SessionName, ConnectionString, "", 1, true, SessionSettings, JoinSessionCompleteDelegate)
1102 Возвращает true
```

<a id="sym-540183"></a>

## FOnlineSessionMpaGDK::JoinSession::__anon95b535911302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 987 · function

```
FOnlineSessionMpaGDK::JoinSession::__anon95b535911302()
```

Лямбда AST · строки 987–990

```
986 Захват лямбды — [SessionName, this]
988 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
989 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540184"></a>

## FOnlineSessionMpaGDK::JoinSession::__anon95b535911402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1001 · function

```
FOnlineSessionMpaGDK::JoinSession::__anon95b535911402()
```

Лямбда AST · строки 1001–1004

```
1000 Захват лямбды — [SessionName, this]
1002 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
1003 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::AlreadyInSession)
```

<a id="sym-540185"></a>

## FOnlineSessionMpaGDK::JoinSession::__anon95b535911502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1011 · function

```
FOnlineSessionMpaGDK::JoinSession::__anon95b535911502(bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings)
```

Лямбда AST с фрагментами · строки 1011–1060

```
1010 Захват лямбды — [this]
1012 Если (!bWasSuccessful)
1014   Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
1015     Если (MMState.MMticket != nullptr)
1017       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
1018       Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false)
1019       Вызывает CleanupMatchmaking()
1021     Фрагмент с неоднозначным синтаксисом — else
1024   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate)
1025   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
1027   Завершает вызов без значения
1030 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
1031 Если (!NamedSession.IsValid())
1033   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate)
1034   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::SessionDoesNotExist)
1035   Завершает вызов без значения
1038 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo);
1039 Если (!GDKSessionInfo.IsValid() || !GDKSessionInfo->IsValid())
1041   Записывает в GDKSessionInfo значение MakeShared<FOnlineSessionInfoMpaGDK>()
1044 Вызывает GDKSessionInfo->SetSessionReady()
1045 Вызывает GDKSessionInfo->SetOwnerId(HostGDKId)
1046 Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
1047 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
1048   Если (MMState.MMticket != nullptr)
1050     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_JoinSession_Delegate)
1051     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, true)
1052     Вызывает CleanupMatchmaking()
1054   Фрагмент с неоднозначным синтаксисом — else
1057 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionGDK_JoinSession_Delegate)
1058 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-540186"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1105 · function

```
bool FOnlineSessionMpaGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 1105–1110

```
1107 Объявляет — TArray<FUniqueNetIdRef> FriendList;
1108 Вызывает FriendList.Add(Friend.AsShared())
1109 Возвращает FindFriendSession(LocalUserNum, FriendList)
```

<a id="sym-540187"></a>

## FOnlineSessionMpaGDK::OnGetActivitiesComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1112 · function

```
void FOnlineSessionMpaGDK::OnGetActivitiesComplete(bool bWasSuccessful,TArray<FOnlineSession> OnlineSessions,int32 LocalUserNum)
```

AST · строки 1112–1148

```
1114 Если (!bWasSuccessful)
1116   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FindFriendSession: Failed to query Friend's multiplayer activity"))
1117   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnGetActivitiesComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
1122   Завершает вызов без значения
1125 Если (OnlineSessions.IsEmpty())
1128   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FindFriendSession: Friend has no multiplayer activity"))
1129   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnGetActivitiesComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
1134   Завершает вызов без значения
1137 Объявляет — TArray<FOnlineSessionSearchResult> FriendSessions;
1138 Вызывает FriendSessions.Reserve(OnlineSessions.Num())
1139 Перебор — for (FOnlineSession& OnlineSession : OnlineSessions)
1141   Объявляет — FOnlineSessionSearchResult SearchResult;
1142   Записывает в SearchResult.Session значение MoveTemp(OnlineSession)
1143   Вызывает FriendSessions.Add(SearchResult)
1146 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnGetActivitiesComplete_Delegate)
1147 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, true, FriendSessions)
```

<a id="sym-540188"></a>

## FOnlineSessionMpaGDK::OnGetActivitiesComplete::__anon95b535911602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1118 · function

```
FOnlineSessionMpaGDK::OnGetActivitiesComplete::__anon95b535911602()
```

Лямбда AST · строки 1118–1121

```
1117 Захват лямбды — [this, LocalUserNum]
1119 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnGetActivitiesComplete_Delegate)
1120 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540189"></a>

## FOnlineSessionMpaGDK::OnGetActivitiesComplete::__anon95b535911702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1130 · function

```
FOnlineSessionMpaGDK::OnGetActivitiesComplete::__anon95b535911702()
```

Лямбда AST · строки 1130–1133

```
1129 Захват лямбды — [this, LocalUserNum]
1131 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnGetActivitiesComplete_Delegate)
1132 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540190"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1150 · function

```
bool FOnlineSessionMpaGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 1150–1166

```
1152 Объявляет — int32 ControllerId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(LocalUserId);
1153 Если (ControllerId < 0 || ControllerId >= MAX_LOCAL_PLAYERS)
1155   Вызывает GDKSubsystem->ExecuteNextTick([this, ControllerId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>()); })
1160   Возвращает false
1163 Объявляет — TArray<FUniqueNetIdRef> FriendList;
1164 Вызывает FriendList.Add(Friend.AsShared())
1165 Возвращает FindFriendSession(ControllerId, FriendList)
```

<a id="sym-540191"></a>

## FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1156 · function

```
FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911802()
```

Лямбда AST · строки 1156–1159

```
1155 Захват лямбды — [this, ControllerId]
1157 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate)
1158 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540192"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1168 · function

```
bool FOnlineSessionMpaGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 1168–1182

```
1170 Объявляет — int32 ControllerId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(LocalUserId);
1171 Если (ControllerId < 0 || ControllerId >= MAX_LOCAL_PLAYERS)
1173   Вызывает GDKSubsystem->ExecuteNextTick([this, ControllerId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>()); })
1178   Возвращает false
1181 Возвращает FindFriendSession(ControllerId, FriendList)
```

<a id="sym-540193"></a>

## FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1174 · function

```
FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911902()
```

Лямбда AST · строки 1174–1177

```
1173 Захват лямбды — [this, ControllerId]
1175 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate)
1176 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540194"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1184 · function

```
bool FOnlineSessionMpaGDK::FindFriendSession(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 1184–1208

```
1186 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
1187 Если (!GDKContext.IsValid())
1189   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FindFriendSession: Failed to retrieve Friend's multiplayer, no available GDKContext for user %d"), LocalUserNum)
1190   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
1195   Возвращает false
1198 Объявляет — TArray<uint64> FriendListXuids;
1199 Вызывает FriendListXuids.Reserve(FriendList.Num())
1200 Перебор — for (FUniqueNetIdRef Friend : FriendList)
1202   Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(*Friend);
1203   Вызывает FriendListXuids.Add(GDKFriend->ToUint64())
1206 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaGetActivities>(GDKSubsystem, GDKContext, FriendListXuids, FOnlineAsyncTaskGDKMpaGetActivities::FOnComplete::CreateThreadSafeSP(this, &FOnlineSessionMpaGDK::OnGetActivitiesComplete, LocalUserNum))
1207 Возвращает true
```

<a id="sym-540195"></a>

## FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1191 · function

```
FOnlineSessionMpaGDK::FindFriendSession::__anon95b535911a02()
```

Лямбда AST · строки 1191–1194

```
1190 Захват лямбды — [this, LocalUserNum]
1192 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_FindFriendSession_Delegate)
1193 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540196"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1210 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1210–1214

```
1212 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
1213 Возвращает SendSessionInviteToFriend_Internal(GDKContext, SessionName, Friend)
```

<a id="sym-540197"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1216 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1216–1226

```
1218 Если (!LocalUserId.IsValid())
1220   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite friend to session %s, LocalUserId is invalid"), *SessionName.ToString())
1221   Возвращает false
1224 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserId);
1225 Возвращает SendSessionInviteToFriend_Internal(GDKContext, SessionName, Friend)
```

<a id="sym-540198"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1228 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend_Internal(FGDKContextHandle GDKContext,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 1228–1248

```
1230 Если (!Friend.IsValid())
1232   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
1233   Возвращает false
1236 Если (!GDKContext)
1238   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friend %s to session %s, GDKContext of local user is invalid"), *Friend.ToString(), *SessionName.ToString())
1239   Возвращает false
1242 Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(Friend);
1244 Объявляет — TArray<uint64> FriendsToInvite;
1245 Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
1247 Возвращает SendSessionInviteToFriendsByXuids(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540199"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1250 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1250–1253

```
1252 Возвращает SendSessionInviteToFriendsByNetIds(GDKSubsystem->GetGDKContext(LocalUserNum), SessionName, Friends)
```

<a id="sym-540200"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1255 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1255–1265

```
1257 Если (!LocalUserId.IsValid())
1259   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite friend to session %s, LocalUserId is invalid"), *SessionName.ToString())
1260   Возвращает false
1263 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserId);
1264 Возвращает SendSessionInviteToFriendsByNetIds(GDKContext, SessionName, Friends)
```

<a id="sym-540201"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriendsByNetIds

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1267 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriendsByNetIds(FGDKContextHandle GDKContext,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 1267–1290

```
1269 Если (Friends.IsEmpty())
1272   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Attempted to invite any empty array of friends to session %s"), *SessionName.ToString())
1273   Возвращает true
1276 Объявляет — TArray<uint64> FriendsToInvite;
1277 Перебор — for (const FUniqueNetIdRef& Friend : Friends)
1279   Если (!Friend->IsValid())
1281     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
1282     Возвращает false
1285   Объявляет — const FUniqueNetIdGDKRef GDKFriend = StaticCastSharedRef<const FUniqueNetIdGDK>(Friend);
1286   Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
1289 Возвращает SendSessionInviteToFriendsByXuids(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540202"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriendsByXuids

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1292 · function

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriendsByXuids(FGDKContextHandle GDKContext,FName SessionName,const TArray<uint64> & FriendXuids)
```

AST · строки 1292–1325

```
1294 Если (!GDKContext)
1296   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, GDKContext of local user is invalid"), *SessionName.ToString())
1297   Возвращает false
1300 Объявляет — FNamedOnlineSessionPtr SessionPtr = GetNamedSessionPtr(SessionName);
1301 Если (!SessionPtr.IsValid())
1303   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session does not exist"), *SessionName.ToString())
1304   Возвращает false
1307 Если (SessionPtr->SessionState < EOnlineSessionState::Pending || SessionPtr->SessionState > EOnlineSessionState::InProgress)
1309   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session is in state %d"), *SessionName.ToString(), SessionPtr->SessionState)
1310   Возвращает false
1313 Объявляет — FOnlineSessionInfoMpaGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(SessionPtr->SessionInfo);
1314 Если (!SessionInfo.IsValid())
1316   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session has invalid info"), *SessionName.ToString())
1317   Возвращает false
1320 Объявляет — FString ConnectionString;
1321 Вызывает SessionPtr->SessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
1323 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKMpaSendInvites>(GDKSubsystem, GDKContext, FriendXuids, true/*AllowCrossPlatformJoin*/, ConnectionString)
1324 Возвращает true
```

<a id="sym-540203"></a>

## UE::Online::Private::GetConnectStringFromSessionInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1334 · function

```
bool UE::Online::Private::GetConnectStringFromSessionInfo(const FOnlineSessionInfoMpaGDKPtr & SessionInfo,FString & ConnectInfo,int32 PortOverride=0)
```

AST · строки 1334–1357

```
1336 Объявляет — bool bSuccess = false;
1338 Если (SessionInfo.IsValid())
1340   Объявляет — const TSharedPtr<FInternetAddr> IpAddr = SessionInfo->GetHostAddr();
1341   Если (IpAddr.IsValid() && IpAddr->IsValid())
1343     Если (PortOverride != 0)
1345       Записывает в ConnectInfo значение FString::Printf(TEXT("%s:%d"), *IpAddr->ToString(false), PortOverride)
1347     Иначе
1349       Записывает в ConnectInfo значение FString::Printf(TEXT("%s"), *IpAddr->ToString(true))
1352     Записывает в bSuccess значение true
1356 Возвращает bSuccess
```

<a id="sym-540204"></a>

## FOnlineSessionMpaGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1363 · function

```
bool FOnlineSessionMpaGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 1363–1410

```
1365 Объявляет — bool bSuccess = false;
1366 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1367 Если (Session.IsValid())
1369   Объявляет — FOnlineSessionInfoMpaGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(Session->SessionInfo);
1371   Если (SessionInfo.IsValid() && PortType == NAME_BeaconPort)
1373     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(Session->SessionSettings);
1374     Записывает в bSuccess значение UE::Online::Private::GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1376   Иначе
1376     Если (PortType == NAME_GamePort)
1378       Если (SessionInfo.IsValid() && Session->SessionSettings.bIsLANMatch)
1380         Записывает в bSuccess значение UE::Online::Private::GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1382       Иначе
1384         Объявляет — FOnlineSessionSetting* ConnectSetting = Session->SessionSettings.Settings.Find(SETTING_CUSTOM_JOIN_INFO);
1385         Если (ConnectSetting != nullptr)
1387           Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
1388           Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
1389           Записывает в ConnectInfo значение ConnectSetting->Data.ToString()
1390           Объявляет — int Pos = ConnectInfo.Find(KeyPtr);
1391           Записывает в ConnectInfo значение ConnectInfo.Left(Pos)
1392           Записывает в bSuccess значение !ConnectInfo.IsEmpty()
1397   Если (!bSuccess)
1399     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for session %s in GetResolvedConnectString()"), *SessionName.ToString())
1402 Иначе
1404   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown session name (%s) specified to GetResolvedConnectString()"), *SessionName.ToString())
1409 Возвращает bSuccess
```

<a id="sym-540205"></a>

## FOnlineSessionMpaGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1413 · function

```
bool FOnlineSessionMpaGDK::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

AST · строки 1413–1453

```
1415 Объявляет — bool bSuccess = false;
1416 Если (SearchResult.Session.SessionInfo.IsValid())
1418   Объявляет — FOnlineSessionInfoMpaGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(SearchResult.Session.SessionInfo);
1420   Если (PortType == NAME_BeaconPort)
1422     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(SearchResult.Session.SessionSettings);
1423     Записывает в bSuccess значение UE::Online::Private::GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1425   Иначе
1425     Если (PortType == NAME_GamePort)
1427       Если (SearchResult.Session.SessionSettings.bIsLANMatch)
1429         Записывает в bSuccess значение UE::Online::Private::GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1431       Иначе
1433         Объявляет — const FOnlineSessionSetting* ConnectSetting = SearchResult.Session.SessionSettings.Settings.Find(SETTING_CUSTOM_JOIN_INFO);
1434         Если (ConnectSetting != nullptr)
1436           Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
1437           Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
1438           Записывает в ConnectInfo значение ConnectSetting->Data.ToString()
1439           Объявляет — int Pos = ConnectInfo.Find(KeyPtr);
1440           Записывает в ConnectInfo значение ConnectInfo.Left(Pos)
1441           Записывает в bSuccess значение !ConnectInfo.IsEmpty()
1447 Если (!bSuccess || ConnectInfo.IsEmpty())
1449   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info in search result to GetResolvedConnectString()"))
1452 Возвращает bSuccess
```

<a id="sym-540206"></a>

## FOnlineSessionMpaGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1455 · function

```
FOnlineSessionSettings * FOnlineSessionMpaGDK::GetSessionSettings(FName SessionName)
```

AST · строки 1455–1464

```
1457 Объявляет — FNamedOnlineSessionPtr MySession = GetNamedSessionPtr(SessionName);
1458 Если (!MySession.IsValid())
1460   Возвращает nullptr
1463 Возвращает &MySession->SessionSettings
```

<a id="sym-540207"></a>

## FOnlineSessionMpaGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1466 · function

```
bool FOnlineSessionMpaGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 1466–1471

```
1468 Объявляет — TArray<FUniqueNetIdRef> Players;
1469 Вызывает Players.Add(FUniqueNetIdGDK::Cast(PlayerId))
1470 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-540208"></a>

## FOnlineSessionMpaGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1473 · function

```
bool FOnlineSessionMpaGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 1473–1533

```
1475 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1476 Если (!Session.IsValid())
1478   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
1479   Возвращает false
1482 Если (!Session->SessionInfo.IsValid())
1484   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to join for session (%s)"), *SessionName.ToString())
1485   Возвращает false
1488 Перебор — for (const FUniqueNetIdRef& PlayerId : Players)
1490   Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
1491   Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
1493     Вызывает Session->RegisteredPlayers.Add(PlayerId)
1495   Иначе
1497     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *PlayerId->ToDebugString(), *SessionName.ToString())
1499   Если (GDKSubsystem->IsLocalPlayer(*PlayerId))
1501     Объявляет — FSessionSettings* MemberSettings = Session->SessionSettings.MemberSettings.Find(PlayerId);
1502     Если (MemberSettings)
1504       Если (!MemberSettings->Find(FName("Registered")))
1506         Вызывает MemberSettings->Add(FName("Registered"), FOnlineSessionSetting(true, EOnlineDataAdvertisementType::ViaOnlineService))
1507         Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Marking Player %s as registered in session %s"), *PlayerId->ToDebugString(), *SessionName.ToString())
1512   Вызывает RegisterVoice(*PlayerId)
1515 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(Session->SessionInfo);
1516 Вызывает check(GDKSessionInfo)
1517 Если (Players.Num() == 1 && *Players[0] == *GDKSessionInfo->GetOwnerId())
1520   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterPlayers_Delegate)
1521   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, true)
1522   Возвращает true
1524 Иначе
1526   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterPlayers_Delegate)
1527   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, true)
1531   Возвращает true
```

<a id="sym-540209"></a>

## FOnlineSessionMpaGDK::RegisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1535 · function

```
void FOnlineSessionMpaGDK::RegisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 1535–1551

```
1537 Объявляет — IOnlineVoicePtr VoiceInt = GDKSubsystem->GetVoiceInterface();
1539 Если (VoiceInt.IsValid())
1541   Если (!GDKSubsystem->IsLocalPlayer(PlayerId))
1543     Вызывает VoiceInt->RegisterRemoteTalker(PlayerId)
1545   Иначе
1547     Объявляет — int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(PlayerId);
1548     Вызывает VoiceInt->RegisterLocalTalker(LocalUserNum)
```

<a id="sym-540210"></a>

## FOnlineSessionMpaGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1553 · function

```
bool FOnlineSessionMpaGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 1553–1558

```
1555 Объявляет — TArray<FUniqueNetIdRef> Players;
1556 Вызывает Players.Add(FUniqueNetIdGDK::Cast(PlayerId))
1557 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-540211"></a>

## FOnlineSessionMpaGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1560 · function

```
bool FOnlineSessionMpaGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 1560–1596

```
1562 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1563 Если (!Session.IsValid())
1565   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
1566   Возвращает false
1569 Если (!Session->SessionInfo.IsValid())
1571   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to leave for session (%s)"), *SessionName.ToString())
1572   Возвращает false
1575 Перебор — for (const FUniqueNetIdRef& PlayerId : Players)
1577   Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
1578   Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
1579   Если (RegistrantIndex != INDEX_NONE)
1581     Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
1582     Вызывает UnregisterVoice(*PlayerId)
1584   Иначе
1586     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Player %s is not part of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
1590 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterPlayers_Delegate)
1591 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, true)
1595 Возвращает true
```

<a id="sym-540212"></a>

## FOnlineSessionMpaGDK::UnregisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1598 · function

```
void FOnlineSessionMpaGDK::UnregisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 1598–1614

```
1600 Объявляет — IOnlineVoicePtr VoiceInt = GDKSubsystem->GetVoiceInterface();
1602 Если (VoiceInt.IsValid())
1604   Если (!GDKSubsystem->IsLocalPlayer(PlayerId))
1606     Вызывает VoiceInt->UnregisterRemoteTalker(PlayerId)
1608   Иначе
1610     Объявляет — const int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(PlayerId);
1611     Вызывает VoiceInt->UnregisterLocalTalker(LocalUserNum)
```

<a id="sym-540213"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1616 · function

```
void FOnlineSessionMpaGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 1616–1684

```
1618 Объявляет — FUniqueNetIdGDKRef GDKPlayerId = FUniqueNetIdGDK::Cast(PlayerId);
1620 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*GDKPlayerId);
1621 Если (!GDKContext.IsValid())
1623   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError); })
1628   Завершает вызов без значения
1631 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
1632 Если (!NamedSession.IsValid())
1634   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::SessionDoesNotExist); })
1639   Завершает вызов без значения
1642 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo);
1643 Если (!GDKSessionInfo.IsValid())
1645   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError); })
1650   Завершает вызов без значения
1653 Если (GDKSessionInfo->ContainsLocalPlayer(GDKPlayerId->ToUint64()))
1655   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::AlreadyInSession); })
1660   Завершает вызов без значения
1663 Вызывает GDKSessionInfo->RegisterLocalPlayer(GDKPlayerId->ToUint64())
1665 Объявляет — FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete RegisterLocalPlayerCompleteDelegate = FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef GDKPlayerId, FOnRegisterLocalPlayerCompleteDelegate Delegate) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError); }, GDKPlayerId, Delegate);
1671 Объявляет — FString ConnectionString;
1672 Вызывает NamedSession->SessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
1673 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaSetActivity>( GDKSubsystem, GDKContext, GDKPlayerId, SessionName, ConnectionString, "", NamedSession->RegisteredPlayers.Num(), true, NamedSession->SessionSettings, RegisterLocalPlayerCompleteDelegate)
```

<a id="sym-540214"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1624 · function

```
FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911b02()
```

Лямбда AST · строки 1624–1627

```
1623 Захват лямбды — [GDKPlayerId, Delegate]
1625 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1626 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540215"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1635 · function

```
FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911c02()
```

Лямбда AST · строки 1635–1638

```
1634 Захват лямбды — [GDKPlayerId, Delegate]
1636 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1637 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::SessionDoesNotExist)
```

<a id="sym-540216"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1646 · function

```
FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911d02()
```

Лямбда AST · строки 1646–1649

```
1645 Захват лямбды — [GDKPlayerId, Delegate]
1647 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1648 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540217"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1656 · function

```
FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911e02()
```

Лямбда AST · строки 1656–1659

```
1655 Захват лямбды — [GDKPlayerId, Delegate]
1657 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1658 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::AlreadyInSession)
```

<a id="sym-540218"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1666 · function

```
FOnlineSessionMpaGDK::RegisterLocalPlayer::__anon95b535911f02(bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef GDKPlayerId, FOnRegisterLocalPlayerCompleteDelegate Delegate)
```

Лямбда AST · строки 1666–1669

```
1665 Захват лямбды — [this]
1667 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1668 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540219"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1686 · function

```
void FOnlineSessionMpaGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 1686–1741

```
1688 Объявляет — FUniqueNetIdGDKRef GDKPlayerId = FUniqueNetIdGDK::Cast(PlayerId);
1689 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*GDKPlayerId);
1690 Если (!GDKContext.IsValid())
1692   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
1697   Завершает вызов без значения
1700 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
1701 Если (!NamedSession.IsValid())
1703   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
1708   Завершает вызов без значения
1711 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpaGDK>(NamedSession->SessionInfo);
1712 Если (!GDKSessionInfo.IsValid())
1714   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
1719   Завершает вызов без значения
1722 Если (!GDKSessionInfo->ContainsLocalPlayer(GDKPlayerId->ToUint64()))
1724   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
1729   Завершает вызов без значения
1732 Вызывает GDKSessionInfo->UnregisterLocalPlayer(GDKPlayerId->ToUint64())
1734 Объявляет — FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete UnregisterLocalPlayerCompleteDelegate = FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete::CreateLambda([this](bool bWasSuccessful, FUniqueNetIdGDKRef GDKPlayerId, FOnUnregisterLocalPlayerCompleteDelegate Delegate) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, bWasSuccessful); }, GDKPlayerId, Delegate);
1740 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMpaDeleteActivity>(GDKSubsystem, GDKContext, GDKPlayerId, UnregisterLocalPlayerCompleteDelegate)
```

<a id="sym-540220"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1693 · function

```
FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912002()
```

Лямбда AST · строки 1693–1696

```
1692 Захват лямбды — [GDKPlayerId, Delegate]
1694 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate)
1695 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540221"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1704 · function

```
FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912102()
```

Лямбда AST · строки 1704–1707

```
1703 Захват лямбды — [GDKPlayerId, Delegate]
1705 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate)
1706 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540222"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1715 · function

```
FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912202()
```

Лямбда AST · строки 1715–1718

```
1714 Захват лямбды — [GDKPlayerId, Delegate]
1716 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate)
1717 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540223"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1725 · function

```
FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912302()
```

Лямбда AST · строки 1725–1728

```
1724 Захват лямбды — [GDKPlayerId, Delegate]
1726 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_UnregisterLocalPlayer_Delegate)
1727 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540224"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1735 · function

```
FOnlineSessionMpaGDK::UnregisterLocalPlayer::__anon95b535912402(bool bWasSuccessful, FUniqueNetIdGDKRef GDKPlayerId, FOnUnregisterLocalPlayerCompleteDelegate Delegate)
```

Лямбда AST · строки 1735–1738

```
1734 Захват лямбды — [this]
1736 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_RegisterLocalPlayer_Delegate)
1737 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, bWasSuccessful)
```

<a id="sym-540225"></a>

## UE::Online::Private::FindUrlParameter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1750 · function

```
FString UE::Online::Private::FindUrlParameter(const FString & Uri,const TCHAR * Name)
```

AST · строки 1750–1770

```
1752 Объявляет — FString StartToken = FString::Printf(TEXT("%s="), Name);
1753 Объявляет — int32 Start = Uri.Find(StartToken);
1754 Если (Start == INDEX_NONE)
1756   Возвращает FString()
1759 Обновляет Start операцией += с StartToken.Len()
1760 Объявляет — int32 End = Uri.Find(TEXT("&"), ESearchCase::IgnoreCase, ESearchDir::FromStart, Start);
1763 Объявляет — int32 CharCount = MAX_int32;
1764 Если (End != INDEX_NONE)
1766   Записывает в CharCount значение End - Start
1769 Возвращает (Uri.Mid(Start, CharCount))
```

<a id="sym-540226"></a>

## FOnlineSessionMpaGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1776 · function

```
void FOnlineSessionMpaGDK::SaveInviteFromActivation(const FString & InActivationUri)
```

AST · строки 1776–1843

```
1778 Вызывает UE_LOG_ONLINE(Log, TEXT("[FOnlineSessionMpaGDK::SaveInviteFromActivation] "))
1780 Объявляет — FString ActivationUri = FGenericPlatformHttp::UrlDecode(InActivationUri);
1782 Объявляет — FString ConnectionString = UE::Online::Private::FindUrlParameter(ActivationUri, TEXT("connectionString"));
1783 Если (ConnectionString.IsEmpty())
1785   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpaGDK::SaveInviteFromActivation] Can't find connectionString in the uri: %s"), *ActivationUri)
1786   Завершает вызов без значения
1789 Объявляет — FString SenderXuidString = UE::Online::Private::FindUrlParameter(ActivationUri, TEXT("sender"));
1790 Если (SenderXuidString.IsEmpty())
1792   Записывает в SenderXuidString значение UE::Online::Private::FindUrlParameter(ActivationUri, TEXT("joineeXuid"))
1794 Объявляет — FString InvitedXuidString = UE::Online::Private::FindUrlParameter(ActivationUri, TEXT("invitedUser"));
1795 Если (InvitedXuidString.IsEmpty())
1797   Записывает в InvitedXuidString значение UE::Online::Private::FindUrlParameter(ActivationUri, TEXT("joinerXuid"))
1800 Объявляет — uint64_t SenderXuid = FCString::Atoi64(*SenderXuidString);
1801 Объявляет — uint64_t InvitedXuid = FCString::Atoi64(*InvitedXuidString);
1804 Вызывает GDKSubsystem->ExecuteNextTick([this, SenderXuid, InvitedXuid, ConnectionString] { GDK_SCOPE_NOT_TIME_SENSITIVE(); // XUserFindUserById is not safe to call on time-sensitive threads FGDKUserHandle GDKUser; XUserFindUserById(InvitedXuid, GDKUser.GetInitReference()); if (GDKUser.IsValid()) { // If the user already exists (GDKUserHandle non null), we process it immediately SaveSessionInvite(SenderXuid, GDKUser, ConnectionString); } else { // If the user doesn't exist, (a signed in but inactive user), we'll need to add it first FGDKLocalTaskBlock Block; HRESULT Result = XUserAddByIdWithUiAsync(InvitedXuid, Block); if (SUCCEEDED(Result)) { Result = Block.BlockUntilComplete(); if (SUCCEEDED(Result)) { XUserFindUserById(InvitedXuid, GDKUser.GetInitReference()); if (GDKUser.IsValid()) { // With this we make sure the User Manager knows and tracks this new user IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(GDKUser); SaveSessionInvite(SenderXuid, GDKUser, ConnectionString); } } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpaGDK::SaveInviteFromActivation] XUserAddByIdWithUiAsync failed with code 0x%0.8X."), Result); } } })
```

<a id="sym-540227"></a>

## FOnlineSessionMpaGDK::SaveInviteFromActivation::__anon95b535912502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1805 · function

```
FOnlineSessionMpaGDK::SaveInviteFromActivation::__anon95b535912502
```

Лямбда AST · строки 1805–1842

```
1804 Захват лямбды — [this, SenderXuid, InvitedXuid, ConnectionString]
1806 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1808 Объявляет — FGDKUserHandle GDKUser;
1809 Вызывает XUserFindUserById(InvitedXuid, GDKUser.GetInitReference())
1811 Если (GDKUser.IsValid())
1814   Вызывает SaveSessionInvite(SenderXuid, GDKUser, ConnectionString)
1816 Иначе
1819   Объявляет — FGDKLocalTaskBlock Block;
1820   Объявляет — HRESULT Result = XUserAddByIdWithUiAsync(InvitedXuid, Block);
1821   Если (SUCCEEDED(Result))
1823     Записывает в Result значение Block.BlockUntilComplete()
1824     Если (SUCCEEDED(Result))
1826       Вызывает XUserFindUserById(InvitedXuid, GDKUser.GetInitReference())
1828       Если (GDKUser.IsValid())
1831         Вызывает IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(GDKUser)
1833         Вызывает SaveSessionInvite(SenderXuid, GDKUser, ConnectionString)
1837   Иначе
1839     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpaGDK::SaveInviteFromActivation] XUserAddByIdWithUiAsync failed with code 0x%0.8X."), Result)
```

<a id="sym-540228"></a>

## FOnlineSessionMpaGDK::SaveSessionInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1845 · function

```
void FOnlineSessionMpaGDK::SaveSessionInvite(uint64 SenderXuid,FGDKUserHandle AcceptingUser,const FString & ConnectionString)
```

AST · строки 1845–1864

```
1847 Если (!AcceptingUser.IsValid())
1849   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::SaveSessionInvite] AcceptingUser invalid, session invite was not saved"))
1850   Завершает вызов без значения
1853 Объявляет — uint64 UserId;
1854 Вызывает ensure(SUCCEEDED(XUserGetId(AcceptingUser, &UserId)))
1856 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpaGDK::SaveSessionInvite] AcceptingUser=[%lld] ConnectionString=[%s]"), UserId, *ConnectionString)
1858 Записывает в PendingInvite значение FPendingInviteData()
1859 Записывает в PendingInvite.Sender значение SenderXuid
1860 Записывает в PendingInvite.AcceptingUser значение AcceptingUser
1861 Записывает в PendingInvite.ConnectionString значение ConnectionString
1862 Записывает в PendingInvite.LoggedNotProcessedYetTime значение FPlatformTime::Seconds() + SESSION_INVITE_PROCESSING_LOG_TIMEOUT_SECONDS
1863 Записывает в PendingInvite.bHaveInvite значение true
```

<a id="sym-540229"></a>

## FOnlineSessionMpaGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1866 · function

```
void FOnlineSessionMpaGDK::Tick(float DeltaTime)
```

AST · строки 1866–1874

```
1868 Вызывает TickPendingInvites(DeltaTime)
1869 Вызывает TickPendingSessionUserInvites(DeltaTime)
1870 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
1871   Вызывает TickMatchmaking()
1872   Вызывает TickLobby()
```

<a id="sym-540230"></a>

## FOnlineSessionMpaGDK::TickLobby

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1877 · function

```
void FOnlineSessionMpaGDK::TickLobby()
```

AST · строки 1877–2001

```
1879 Если (!PlayfabHandle)
1881   Завершает вызов без значения
1883 Объявляет — HRESULT ProcessingResult = S_OK;
1884 Объявляет — uint32_t StateChangeCount;
1885 Объявляет — const PFLobbyStateChange* const* StateChanges;
1886 Записывает в ProcessingResult значение PFMultiplayerStartProcessingLobbyStateChanges(PlayfabHandle, &StateChangeCount, &StateChanges)
1887 Если (FAILED(ProcessingResult))
1889   Завершает вызов без значения
1892 Цикл — for (uint32 i = 0; i < StateChangeCount; ++i)
1894   Объявляет — const PFLobbyStateChange& StateChange = *StateChanges[i];
1896   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] state changed to %d"), StateChange.stateChangeType)
1898   Выбор ветви — switch (StateChange.stateChangeType)
1900     Ветка PFLobbyStateChangeType::JoinArrangedLobbyCompleted
1902       Объявляет — const PFLobbyJoinArrangedLobbyCompletedStateChange& JoinStateChange = static_cast<const PFLobbyJoinArrangedLobbyCompletedStateChange&>(StateChange);
1903       Объявляет — const PFLobby* Lobby = JoinStateChange.lobby;
1906       Вызывает GDKSubsystem->ExecuteNextTick([this, Lobby]() { const PFEntityKey* Owner; HRESULT Result = PFLobbyGetOwner(Lobby, &Owner); if (FAILED(Result)) { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickLobby] Failed to determine owner Result  0x%08x. Matchmaking will abort "), Result); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false); CleanupMatchmaking(); return; } FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(MMState.MMLocalPlayers[0]); if (HaveEntityIdForXuid(FirstUserNetId->ToUint64())) { //if owner = us then create session if (Owner && strcmp(Owner->id,GetEntityIdForXuid(FirstUserNetId->ToUint64())) == 0) { MMState.bHost = true; UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] We are the lobby owner. Creating session.")); CreateSession(MMState.MMLocalPlayers[0].Get(), MMState.MMSessionName, MMState.MMSessionSettings); FNamedOnlineSessionPtr NamedSession = GDKSubsystem->GetSessionInterfaceGDK()->GetNamedSessionPtr(MMState.MMSessionName); NamedSession->OwningUserId = MMState.MMLocalPlayers[0]; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_TickLobby_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, true); CleanupMatchmaking(); } else { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] We are not the lobby owner. Awaiting session info.")); } } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickLobby] Error identifying lobby owner. Matchmaking will abort ")); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false); CleanupMatchmaking(); return; } })
1947       Выходит из ближайшего цикла или switch — break;
1949     Ветка PFLobbyStateChangeType::Updated
1951       Объявляет — const PFLobbyUpdatedStateChange& UpdatedStateChange = static_cast<const PFLobbyUpdatedStateChange&>(StateChange);
1952       Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
1953       Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
1955       Цикл — for(uint32 Key=0; Key < UpdatedStateChange.updatedLobbyPropertyCount;++Key)
1957         Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] Lobby Property update"))
1959         Если (MMState.bHost)
1961           Выходит из ближайшего цикла или switch — break;
1964         Если (strcmp(UpdatedStateChange.updatedLobbyPropertyKeys[Key], KeyPtr)==0)
1966           Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] Lobby property updated with session info"))
1968           Объявляет — const char* Property = nullptr;
1969           Объявляет — HRESULT Result = PFLobbyGetLobbyProperty( UpdatedStateChange.lobby, UpdatedStateChange.updatedLobbyPropertyKeys[Key], &Property);
1974           Если (FAILED(Result))
1976             Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickLobby] Lobby property updated failed to get session info. Matchmaking will abort"))
1977             Вызывает CancelMatchmaking(0, MMState.MMSessionName)
1979           Иначе
1981             Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] Lobby property aquired session info"))
1982             Объявляет — FOnlineSession OnlineSession;
1983             Записывает в OnlineSession.OwningUserId значение FUniqueNetIdGDK::Create(0)
1984             Вызывает OnlineSession.SessionSettings.Set(SETTING_CUSTOM_JOIN_INFO, FString(Property))
1986             Объявляет — FOnlineSessionSearchResult SearchResult;
1987             Записывает в SearchResult.Session значение OnlineSession
1990             Вызывает JoinSession(MMState.MMLocalPlayers[0].Get(), MMState.MMSessionName, SearchResult)
1995       Выходит из ближайшего цикла или switch — break;
2000 Записывает в ProcessingResult значение PFMultiplayerFinishProcessingLobbyStateChanges(PlayfabHandle, StateChangeCount, StateChanges)
```

<a id="sym-540231"></a>

## FOnlineSessionMpaGDK::TickLobby::__anon95b535912602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 1907 · function

```
FOnlineSessionMpaGDK::TickLobby::__anon95b535912602()
```

Лямбда AST · строки 1907–1946

```
1906 Захват лямбды — [this, Lobby]
1908 Объявляет — const PFEntityKey* Owner;
1909 Объявляет — HRESULT Result = PFLobbyGetOwner(Lobby, &Owner);
1910 Если (FAILED(Result))
1912   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickLobby] Failed to determine owner Result  0x%08x. Matchmaking will abort "), Result)
1913   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false)
1914   Вызывает CleanupMatchmaking()
1915   Завершает вызов без значения
1917 Объявляет — FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(MMState.MMLocalPlayers[0]);
1919 Если (HaveEntityIdForXuid(FirstUserNetId->ToUint64()))
1922   Если (Owner && strcmp(Owner->id,GetEntityIdForXuid(FirstUserNetId->ToUint64())) == 0)
1924     Записывает в MMState.bHost значение true
1925     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] We are the lobby owner. Creating session."))
1927     Вызывает CreateSession(MMState.MMLocalPlayers[0].Get(), MMState.MMSessionName, MMState.MMSessionSettings)
1928     Объявляет — FNamedOnlineSessionPtr NamedSession = GDKSubsystem->GetSessionInterfaceGDK()->GetNamedSessionPtr(MMState.MMSessionName);
1929     Записывает в NamedSession->OwningUserId значение MMState.MMLocalPlayers[0]
1930     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_TickLobby_Delegate)
1931     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, true)
1932     Вызывает CleanupMatchmaking()
1934   Иначе
1936     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickLobby] We are not the lobby owner. Awaiting session info."))
1939 Иначе
1941   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickLobby] Error identifying lobby owner. Matchmaking will abort "))
1942   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false)
1943   Вызывает CleanupMatchmaking()
1944   Завершает вызов без значения
```

<a id="sym-540232"></a>

## FOnlineSessionMpaGDK::TickMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2003 · function

```
void FOnlineSessionMpaGDK::TickMatchmaking()
```

AST · строки 2003–2123

```
2005 Если (!PlayfabHandle)
2007   Завершает вызов без значения
2009 Объявляет — HRESULT ProcessingResult = S_OK;
2010 Объявляет — HRESULT TicketResult = E_FAIL;
2012 Объявляет — uint32_t StateChangeCount = 0;
2013 Объявляет — const PFMatchmakingStateChange* const* StateChanges;
2014 Записывает в ProcessingResult значение PFMultiplayerStartProcessingMatchmakingStateChanges(PlayfabHandle, &StateChangeCount, &StateChanges)
2015 Если (FAILED(ProcessingResult))
2017   Завершает вызов без значения
2020 Цикл — for (uint32 i = 0; i < StateChangeCount; ++i)
2022   Объявляет — const PFMatchmakingStateChange& StateChange = *StateChanges[i];
2024   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickMatchmaking] Matchmaking ticket state changed: %d"), StateChange.stateChangeType)
2026   Выбор ветви — switch (StateChange.stateChangeType)
2028     Ветка PFMatchmakingStateChangeType::TicketStatusChanged
2030       Объявляет — const PFMatchmakingTicketStatusChangedStateChange& TicketStatusChanged = static_cast<const PFMatchmakingTicketStatusChangedStateChange&>(StateChange);
2032       Объявляет — PFMatchmakingTicketStatus Status;
2033       Если (SUCCEEDED(PFMatchmakingTicketGetStatus(TicketStatusChanged.ticket, &Status)))
2035         Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickMatchmaking] Matchmaking ticket status changed: %d"), Status)
2037       Выходит из ближайшего цикла или switch — break;
2039     Ветка PFMatchmakingStateChangeType::TicketCompleted
2041       Объявляет — const PFMatchmakingTicketCompletedStateChange& TicketCompleted = static_cast<const PFMatchmakingTicketCompletedStateChange&>(StateChange);
2043       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionMpaGDK::TickMatchmaking] Matchmaking complete. Result: 0x%08x"), TicketCompleted.result)
2044       Записывает в TicketResult значение TicketCompleted.result
2045       Если (FAILED(TicketCompleted.result))
2047         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_TickMatchmaking_Delegate)
2048         Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(MMState.MMSessionName, false)
2049         Вызывает CleanupMatchmaking()
2051       Выходит из ближайшего цикла или switch — break;
2056 Записывает в ProcessingResult значение PFMultiplayerFinishProcessingMatchmakingStateChanges(PlayfabHandle, StateChangeCount, StateChanges)
2058 Если (FAILED(ProcessingResult))
2060   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpaGDK::TickMatchmaking] Matchmaking failed to process state change Error: 0x%08x"), ProcessingResult)
2061   Завершает вызов без значения
2064 Если (FAILED(TicketResult))
2066   Завершает вызов без значения
2069 Объявляет — const PFMatchmakingMatchDetails* Match;
2070 Объявляет — HRESULT Result = PFMatchmakingTicketGetMatch(MMState.MMticket, &Match);
2071 Если (FAILED(Result))
2073   Вызывает PFMultiplayerDestroyMatchmakingTicket(PlayfabHandle, MMState.MMticket)
2074   Завершает вызов без значения
2077 Объявляет — FString MatchId = Match->matchId;
2078 Объявляет — FString LobbyArrangementString = Match->lobbyArrangementString;
2080 Объявляет — PFLobbyArrangedJoinConfiguration JoinConfig( Match->memberCount, PFLobbyOwnerMigrationPolicy::Automatic, PFLobbyAccessPolicy::Private, 0,// memberPropertyCount nullptr,// memberPropertyKeys; nullptr// memberPropertyValues; );
2089 Объявляет — PFEntityKey LocalUserEntity;
2090 Объявляет — FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(MMState.MMLocalPlayers[0]);
2091 Если (HaveEntityIdForXuid(FirstUserNetId->ToUint64()))
2093   Записывает в LocalUserEntity.id значение GetEntityIdForXuid(FirstUserNetId->ToUint64())
2094   Записывает в LocalUserEntity.type значение "title_player_account"
2095   Записывает в Result значение PFMultiplayerSetEntityToken(PlayfabHandle, &LocalUserEntity, GetEntityTokenForXuid(FirstUserNetId->ToUint64()))
2096   Если (FAILED(Result))
2098     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Playfab Failed to set entity token"))
2099     Завершает вызов без значения
2102 Иначе
2104   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Playfab Failed to set entity token"))
2105   Завершает вызов без значения
2108 Записывает в Result значение PFMultiplayerJoinArrangedLobby( PlayfabHandle, &LocalUserEntity, Match->lobbyArrangementString, &JoinConfig, nullptr, // optional asyncContext &MMState.MMLobby)
2116 Вызывает PFMultiplayerDestroyMatchmakingTicket(PlayfabHandle, MMState.MMticket)
2118 Если (FAILED(Result))
2120   Завершает вызов без значения
```

<a id="sym-540233"></a>

## FOnlineSessionMpaGDK::TickPendingInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2126 · function

```
void FOnlineSessionMpaGDK::TickPendingInvites(float DeltaTime)
```

AST с фрагментами · строки 2126–2209

```
2128 Если (!PendingInvite.bHaveInvite)
2130   Завершает вызов без значения
2134 Если (!PendingInvite.bLoggedNotProcessedYet && PendingInvite.LoggedNotProcessedYetTime < FPlatformTime::Seconds())
2136   Записывает в PendingInvite.bLoggedNotProcessedYet значение true
2137   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: Haven't processed the invite in %d seconds. ConvertedNetworkConnectivityLevel=[%s]"), SESSION_INVITE_PROCESSING_LOG_TIMEOUT_SECONDS, EOnlineServerConnectionStatus::ToString(GDKSubsystem->ConvertedNetworkConnectivityLevel))
2141 Если (GDKSubsystem->ConvertedNetworkConnectivityLevel != EOnlineServerConnectionStatus::Connected)
2144   Завершает вызов без значения
2147 Если (!PendingInvite.AcceptingUser.IsValid())
2149   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: bHaveInvite is true but AcceptingUser is null."))
2150   Записывает в PendingInvite.bHaveInvite значение false
2151   Завершает вызов без значения
2154 Объявляет — uint64 UserId;
2155 Если (FAILED(XUserGetId(PendingInvite.AcceptingUser, &UserId)))
2157   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: bHaveInvite is true but AcceptingUser has no xuid."))
2158   Записывает в PendingInvite.bHaveInvite значение false
2159   Завершает вызов без значения
2162 Объявляет — const FPlatformUserId AcceptingUserId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromGDKUser(PendingInvite.AcceptingUser);
2163 Если (AcceptingUserId == PLATFORMUSERID_NONE)
2165   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: bHaveInvite is true but unknown player %" UINT64_FMT), UserId)
2166   Записывает в PendingInvite.bHaveInvite значение false
2167   Завершает вызов без значения
2170 Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(PendingInvite.AcceptingUser);
2171 Если (!Context)
2173   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: couldn't create an GDKContext for the AcceptingUser."))
2174   Завершает вызов без значения
2176 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
2177   Если (!HaveEntityIdForXuid(UserId))
2179     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpaGDK::TickPendingInvites: No PlayfabID for AcceptingUser"))
2180     Завершает вызов без значения
2183 Объявляет — FOnlineSession OnlineSession;
2184 Записывает в OnlineSession.OwningUserId значение FUniqueNetIdGDK::Create(PendingInvite.Sender)
2185 Вызывает OnlineSession.SessionSettings.Set(SETTING_CUSTOM_JOIN_INFO, PendingInvite.ConnectionString)
2187 Объявляет — FOnlineSessionSearchResult SearchResult;
2188 Записывает в SearchResult.Session значение OnlineSession
2189 Объявляет — FOnlineSessionInfoMpaGDKPtr GDKSessionInfo = MakeShared<FOnlineSessionInfoMpaGDK>();
2191 Записывает в SearchResult.Session.SessionInfo значение GDKSessionInfo
2192 Записывает в SearchResult.Session.SessionSettings.NumPublicConnections значение 1
2194 Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Create(UserId);
2195 Объявляет — FPlatformUserId PlatformUserId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(*UniqueNetId);
2196 Объявляет — const int32 LocalUserIndex = GDKSubsystem->GetIdentityGDK()->GetLocalUserNumFromPlatformUserId(PlatformUserId);
2198 Если (GDKSubsystem->GetSessionInterfaceGDK()->OnSessionUserInviteAcceptedDelegates.IsBound())
2200   Вызывает ProcessPendingSessionUserInvite(PendingInvite.AcceptingUser, LocalUserIndex, SearchResult)
2202 Иначе
2204   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpaGDK::TickPendingInvites] OnSessionUserInviteAcceptedDelegate not bound yet, saving info for a later attempt."))
2205   Записывает в PendingSessionUserInvite значение FPendingSessionUserInvite(LocalUserIndex, MakeShared<FOnlineSessionSearchResult>(SearchResult))
2208 Записывает в PendingInvite значение FPendingInviteData()
```

<a id="sym-540234"></a>

## FOnlineSessionMpaGDK::TickPendingSessionUserInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2211 · function

```
void FOnlineSessionMpaGDK::TickPendingSessionUserInvites(float DeltaTime)
```

AST · строки 2211–2219

```
2213 Если (GDKSubsystem->GetSessionInterfaceGDK()->OnSessionUserInviteAcceptedDelegates.IsBound() && PendingSessionUserInvite.IsSet())
2215   Объявляет — FGDKUserHandle AcceptingUser = GDKSubsystem->GetIdentityGDK()->GetUserForPlatformUserId(PendingSessionUserInvite->AcceptingUserIndex);
2216   Вызывает ProcessPendingSessionUserInvite(AcceptingUser, PendingSessionUserInvite->AcceptingUserIndex, *PendingSessionUserInvite->SearchResult)
2217   Вызывает PendingSessionUserInvite.Reset()
```

<a id="sym-540235"></a>

## FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2221 · function

```
void FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite(FGDKUserHandle AcceptingUser,int32 LocalUserIndex,FOnlineSessionSearchResult const & SearchResult)
```

AST · строки 2221–2254

```
2223 Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Create(AcceptingUser);
2225 Объявляет — bool bSkipPrivilegeCheckOnSessionJoin = false;
2226 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bSkipPrivilegeCheckOnSessionJoin"), bSkipPrivilegeCheckOnSessionJoin, GEngineIni)
2228 Если (bSkipPrivilegeCheckOnSessionJoin)
2230   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnSessionUserInviteAccepted_Delegate)
2231   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(true, LocalUserIndex, UniqueNetId, SearchResult)
2233 Иначе
2235   Объявляет — IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate Delegate = IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateLambda([this, LocalUserIndex, SearchResult](const FUniqueNetId& LocalUserId, EUserPrivileges::Type Privilege, uint32 PrivilegeResult) { FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Cast(LocalUserId); if (PrivilegeResult == static_cast<uint32>(IOnlineIdentity::EPrivilegeResults::NoFailures)) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnSessionUserInviteAccepted_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(true, LocalUserIndex, UniqueNetId, SearchResult); } else { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnSessionUserInviteAccepted_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, LocalUserIndex, UniqueNetId, FOnlineSessionSearchResult()); } });
2251   Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(AcceptingUser);
2252   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGetUserPrivilege>(GDKSubsystem, Context, UniqueNetId, EUserPrivileges::CanPlayOnline, Delegate, EShowPrivilegeResolveUI::Show)
```

<a id="sym-540236"></a>

## FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite::__anon95b535912702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2236 · function

```
FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite::__anon95b535912702(const FUniqueNetId& LocalUserId, EUserPrivileges::Type Privilege, uint32 PrivilegeResult)
```

Лямбда AST · строки 2236–2249

```
2235 Захват лямбды — [this, LocalUserIndex, SearchResult]
2237 Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Cast(LocalUserId);
2239 Если (PrivilegeResult == static_cast<uint32>(IOnlineIdentity::EPrivilegeResults::NoFailures))
2241   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnSessionUserInviteAccepted_Delegate)
2242   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(true, LocalUserIndex, UniqueNetId, SearchResult)
2244 Иначе
2246   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpaGDK_OnSessionUserInviteAccepted_Delegate)
2247   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, LocalUserIndex, UniqueNetId, FOnlineSessionSearchResult())
```

<a id="sym-540237"></a>

## FOnlineSessionMpaGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2256 · function

```
FNamedOnlineSession * FOnlineSessionMpaGDK::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 2256–2262

```
2258 Объявляет — FScopeLock ScopeLock(&SessionLock);
2259 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, SessionSettings);
2260 Вызывает Sessions.Emplace(NewSession)
2261 Возвращает &NewSession.Get()
```

<a id="sym-540238"></a>

## FOnlineSessionMpaGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2264 · function

```
FNamedOnlineSessionRef FOnlineSessionMpaGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 2264–2270

```
2266 Объявляет — FScopeLock ScopeLock(&SessionLock);
2267 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, SessionSettings);
2268 Вызывает Sessions.Emplace(NewSession)
2269 Возвращает NewSession
```

<a id="sym-540239"></a>

## FOnlineSessionMpaGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2272 · function

```
FNamedOnlineSession * FOnlineSessionMpaGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 2272–2278

```
2274 Объявляет — FScopeLock ScopeLock(&SessionLock);
2275 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, Session);
2276 Вызывает Sessions.Emplace(NewSession)
2277 Возвращает &NewSession.Get()
```

<a id="sym-540240"></a>

## FOnlineSessionMpaGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2280 · function

```
FNamedOnlineSessionRef FOnlineSessionMpaGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

AST · строки 2280–2286

```
2282 Объявляет — FScopeLock ScopeLock(&SessionLock);
2283 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, Session);
2284 Вызывает Sessions.Emplace(NewSession)
2285 Возвращает NewSession
```

<a id="sym-540241"></a>

## FOnlineSessionMpaGDK::GetMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2288 · function

```
const FMpaActivity * FOnlineSessionMpaGDK::GetMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID) const
```

AST · строки 2288–2292

```
2290 Объявляет — uint64 Id = LocalPlayerID->ToUint64();
2291 Возвращает MpaActivitySetByLocalPlayer.Find(Id)
```

<a id="sym-540242"></a>

## FOnlineSessionMpaGDK::SetMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2294 · function

```
void FOnlineSessionMpaGDK::SetMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID,const FMpaActivity & InMpaActivity)
```

AST · строки 2294–2299

```
2296 Объявляет — uint64 Id = LocalPlayerID->ToUint64();
2297 Объявляет — FMpaActivity& MpaActivity = MpaActivitySetByLocalPlayer.FindOrAdd(Id);
2298 Записывает в MpaActivity значение InMpaActivity
```

<a id="sym-540243"></a>

## FOnlineSessionMpaGDK::ClearMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.cpp, строка 2301 · function

```
void FOnlineSessionMpaGDK::ClearMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID)
```

AST · строки 2301–2305

```
2303 Объявляет — uint64 Id = LocalPlayerID->ToUint64();
2304 Вызывает MpaActivitySetByLocalPlayer.Remove(Id)
```

<a id="sym-540244"></a>

## FMpaActivity::operator ==

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 30 · function

```
bool FMpaActivity::operator ==(const FMpaActivity & Other) const
```

AST · строки 30–38

```
32 Возвращает ConnectionString == Other.ConnectionString && GroupId == Other.GroupId && CurrentPlayers == Other.CurrentPlayers && MaxPlayers == Other.MaxPlayers && JoinRestriction == Other.JoinRestriction && AllowCrossPlatformJoin == Other.AllowCrossPlatformJoin
```

<a id="sym-540245"></a>

## FOnlineSessionMpaGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 46 · prototype

```
FUniqueNetIdPtr FOnlineSessionMpaGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0541.md#sym-540141)

Комментарий исходника

```
IOnlineSession interface
```

<a id="sym-540246"></a>

## FOnlineSessionMpaGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 47 · prototype

```
FNamedOnlineSession * FOnlineSessionMpaGDK::GetNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540142)

<a id="sym-540247"></a>

## FOnlineSessionMpaGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 48 · prototype

```
FNamedOnlineSessionPtr FOnlineSessionMpaGDK::GetNamedSessionPtr(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540143)

<a id="sym-540248"></a>

## FOnlineSessionMpaGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 50 · prototype

```
void FOnlineSessionMpaGDK::RemoveNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540144)

<a id="sym-540249"></a>

## FOnlineSessionMpaGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 52 · prototype

```
bool FOnlineSessionMpaGDK::HasPresenceSession() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540145)

<a id="sym-540250"></a>

## FOnlineSessionMpaGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 54 · prototype

```
EOnlineSessionState::Type FOnlineSessionMpaGDK::GetSessionState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540146)

<a id="sym-540251"></a>

## FOnlineSessionMpaGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 56 · prototype

```
bool FOnlineSessionMpaGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540147)

<a id="sym-540252"></a>

## FOnlineSessionMpaGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 57 · prototype

```
bool FOnlineSessionMpaGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540148)

<a id="sym-540253"></a>

## FOnlineSessionMpaGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 58 · prototype

```
bool FOnlineSessionMpaGDK::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540150)

<a id="sym-540254"></a>

## FOnlineSessionMpaGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 59 · prototype

```
bool FOnlineSessionMpaGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

[Разбор связанной реализации](symbols-0541.md#sym-540152)

<a id="sym-540255"></a>

## FOnlineSessionMpaGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 60 · prototype

```
bool FOnlineSessionMpaGDK::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540159)

<a id="sym-540256"></a>

## FOnlineSessionMpaGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 61 · prototype

```
bool FOnlineSessionMpaGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540160)

<a id="sym-540257"></a>

## FOnlineSessionMpaGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 62 · prototype

```
bool FOnlineSessionMpaGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540167)

<a id="sym-540258"></a>

## FOnlineSessionMpaGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 63 · prototype

```
bool FOnlineSessionMpaGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540168)

<a id="sym-540259"></a>

## FOnlineSessionMpaGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 64 · prototype

```
bool FOnlineSessionMpaGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540171)

<a id="sym-540260"></a>

## FOnlineSessionMpaGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 65 · prototype

```
bool FOnlineSessionMpaGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540172)

<a id="sym-540261"></a>

## FOnlineSessionMpaGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 66 · prototype

```
bool FOnlineSessionMpaGDK::FindSessions(int32 SearchingPlayerControllerIndex,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540173)

<a id="sym-540262"></a>

## FOnlineSessionMpaGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 67 · prototype

```
bool FOnlineSessionMpaGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540174)

<a id="sym-540263"></a>

## FOnlineSessionMpaGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 68 · prototype

```
bool FOnlineSessionMpaGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540175)

<a id="sym-540264"></a>

## FOnlineSessionMpaGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 69 · prototype

```
bool FOnlineSessionMpaGDK::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0541.md#sym-540178)

<a id="sym-540265"></a>

## FOnlineSessionMpaGDK::PingSearchResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 70 · function

```
bool FOnlineSessionMpaGDK::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-540266"></a>

## FOnlineSessionMpaGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 71 · prototype

```
bool FOnlineSessionMpaGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540180)

<a id="sym-540267"></a>

## FOnlineSessionMpaGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 72 · prototype

```
bool FOnlineSessionMpaGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540182)

<a id="sym-540268"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 73 · prototype

```
bool FOnlineSessionMpaGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540186)

<a id="sym-540269"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 74 · prototype

```
bool FOnlineSessionMpaGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540190)

<a id="sym-540270"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 75 · prototype

```
bool FOnlineSessionMpaGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0541.md#sym-540192)

<a id="sym-540271"></a>

## FOnlineSessionMpaGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 76 · prototype

```
bool FOnlineSessionMpaGDK::FindFriendSession(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0541.md#sym-540194)

<a id="sym-540272"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 77 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540196)

<a id="sym-540273"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 78 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540197)

<a id="sym-540274"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriend_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 79 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriend_Internal(FGDKContextHandle GDKContext,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540198)

<a id="sym-540275"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 80 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540199)

<a id="sym-540276"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 81 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540200)

<a id="sym-540277"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriendsByNetIds

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 82 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriendsByNetIds(FGDKContextHandle GDKContext,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540201)

<a id="sym-540278"></a>

## FOnlineSessionMpaGDK::SendSessionInviteToFriendsByXuids

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 83 · prototype

```
bool FOnlineSessionMpaGDK::SendSessionInviteToFriendsByXuids(FGDKContextHandle GDKContext,FName SessionName,const TArray<uint64> & FriendXuids)
```

[Разбор связанной реализации](symbols-0541.md#sym-540202)

<a id="sym-540279"></a>

## FOnlineSessionMpaGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 84 · prototype

```
bool FOnlineSessionMpaGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0541.md#sym-540204)

<a id="sym-540280"></a>

## FOnlineSessionMpaGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 85 · prototype

```
bool FOnlineSessionMpaGDK::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0541.md#sym-540205)

<a id="sym-540281"></a>

## FOnlineSessionMpaGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 86 · prototype

```
FOnlineSessionSettings * FOnlineSessionMpaGDK::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540206)

<a id="sym-540282"></a>

## FOnlineSessionMpaGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 87 · prototype

```
bool FOnlineSessionMpaGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0541.md#sym-540207)

<a id="sym-540283"></a>

## FOnlineSessionMpaGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 88 · prototype

```
bool FOnlineSessionMpaGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0541.md#sym-540208)

<a id="sym-540284"></a>

## FOnlineSessionMpaGDK::RegisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 89 · prototype

```
void FOnlineSessionMpaGDK::RegisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540209)

<a id="sym-540285"></a>

## FOnlineSessionMpaGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 90 · prototype

```
bool FOnlineSessionMpaGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540210)

<a id="sym-540286"></a>

## FOnlineSessionMpaGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 91 · prototype

```
bool FOnlineSessionMpaGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0541.md#sym-540211)

<a id="sym-540287"></a>

## FOnlineSessionMpaGDK::UnregisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 92 · prototype

```
void FOnlineSessionMpaGDK::UnregisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540212)

<a id="sym-540288"></a>

## FOnlineSessionMpaGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 93 · prototype

```
void FOnlineSessionMpaGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540213)

<a id="sym-540289"></a>

## FOnlineSessionMpaGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 94 · prototype

```
void FOnlineSessionMpaGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540219)

<a id="sym-540290"></a>

## FOnlineSessionMpaGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 95 · prototype

```
void FOnlineSessionMpaGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540229)

<a id="sym-540291"></a>

## FOnlineSessionMpaGDK::TickPendingSessionUserInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 96 · prototype

```
void FOnlineSessionMpaGDK::TickPendingSessionUserInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540234)

<a id="sym-540292"></a>

## FOnlineSessionMpaGDK::TickPendingInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 97 · prototype

```
void FOnlineSessionMpaGDK::TickPendingInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540233)

<a id="sym-540293"></a>

## FOnlineSessionMpaGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 98 · prototype

```
FNamedOnlineSession * FOnlineSessionMpaGDK::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540237)

<a id="sym-540294"></a>

## FOnlineSessionMpaGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 99 · prototype

```
FNamedOnlineSessionRef FOnlineSessionMpaGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540238)

<a id="sym-540295"></a>

## FOnlineSessionMpaGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 100 · prototype

```
FNamedOnlineSession * FOnlineSessionMpaGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540239)

<a id="sym-540296"></a>

## FOnlineSessionMpaGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 101 · prototype

```
FNamedOnlineSessionRef FOnlineSessionMpaGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540240)

<a id="sym-540297"></a>

## FOnlineSessionMpaGDK::GetNumSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 102 · function

```
int32 FOnlineSessionMpaGDK::GetNumSessions()
```

Возвращает результат Sessions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Sessions.Num()
```

<a id="sym-540298"></a>

## FOnlineSessionMpaGDK::DumpSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 103 · function

```
void FOnlineSessionMpaGDK::DumpSessionState()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-540299"></a>

## FOnlineSessionMpaGDK::GetMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 105 · prototype

```
const FMpaActivity * FOnlineSessionMpaGDK::GetMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540241)

<a id="sym-540300"></a>

## FOnlineSessionMpaGDK::SetMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 106 · prototype

```
void FOnlineSessionMpaGDK::SetMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID,const FMpaActivity & MpaActivity)
```

[Разбор связанной реализации](symbols-0541.md#sym-540242)

<a id="sym-540301"></a>

## FOnlineSessionMpaGDK::ClearMpaActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 107 · prototype

```
void FOnlineSessionMpaGDK::ClearMpaActivity(FUniqueNetIdGDKPtr LocalPlayerID)
```

[Разбор связанной реализации](symbols-0541.md#sym-540243)

<a id="sym-540302"></a>

## FOnlineSessionMpaGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 112 · prototype

```
void FOnlineSessionMpaGDK::SaveInviteFromActivation(const FString & ActivationUri)
```

[Разбор связанной реализации](symbols-0541.md#sym-540226)

<a id="sym-540303"></a>

## FOnlineSessionMpaGDK::ClearSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 114 · prototype

```
void FOnlineSessionMpaGDK::ClearSessionState(FGDKContextHandle GDKContext,FUniqueNetIdGDKRef NetID)
```

[Разбор связанной реализации](symbols-0541.md#sym-540139)

<a id="sym-540304"></a>

## FOnlineSessionMpaGDK::SaveSessionInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 118 · prototype

```
void FOnlineSessionMpaGDK::SaveSessionInvite(uint64 SenderXuid,FGDKUserHandle AcceptingUser,const FString & ConnectionString)
```

[Разбор связанной реализации](symbols-0541.md#sym-540228)

<a id="sym-540305"></a>

## FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 119 · prototype

```
void FOnlineSessionMpaGDK::ProcessPendingSessionUserInvite(FGDKUserHandle AcceptingUser,int32 LocalUserIndex,FOnlineSessionSearchResult const & SearchResult)
```

[Разбор связанной реализации](symbols-0541.md#sym-540235)

<a id="sym-540306"></a>

## FOnlineSessionMpaGDK::OnGetActivitiesComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 121 · prototype

```
void FOnlineSessionMpaGDK::OnGetActivitiesComplete(bool bWasSuccessful,TArray<FOnlineSession> OnlineSessions,int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540187)

<a id="sym-540307"></a>

## FOnlineSessionMpaGDK::CreateMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 124 · prototype

```
bool FOnlineSessionMpaGDK::CreateMatchmakingTicket(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540169)

<a id="sym-540308"></a>

## FOnlineSessionMpaGDK::ShareMatchmakingString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 125 · prototype

```
void FOnlineSessionMpaGDK::ShareMatchmakingString(FString & ConnectString)
```

[Разбор связанной реализации](symbols-0541.md#sym-540151)

<a id="sym-540309"></a>

## FOnlineSessionMpaGDK::TickMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 126 · prototype

```
void FOnlineSessionMpaGDK::TickMatchmaking()
```

[Разбор связанной реализации](symbols-0541.md#sym-540232)

<a id="sym-540310"></a>

## FOnlineSessionMpaGDK::TickLobby

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 127 · prototype

```
void FOnlineSessionMpaGDK::TickLobby()
```

[Разбор связанной реализации](symbols-0541.md#sym-540230)

<a id="sym-540311"></a>

## FOnlineSessionMpaGDK::CleanupMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 128 · prototype

```
bool FOnlineSessionMpaGDK::CleanupMatchmaking()
```

[Разбор связанной реализации](symbols-0541.md#sym-540170)

<a id="sym-540312"></a>

## FOnlineSessionMpaGDK::FPendingSessionUserInvite::FPendingSessionUserInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 156 · function

```
FOnlineSessionMpaGDK::FPendingSessionUserInvite::FPendingSessionUserInvite(int32 InAcceptingUserIndex,TSharedRef<FOnlineSessionSearchResult> InSearchResult)
```

AST · строки 156–162

```
159 Инициализирует — : AcceptingUserIndex(InAcceptingUserIndex) , SearchResult(InSearchResult)
161 Пустое тело функции.
```

<a id="sym-540313"></a>

## FOnlineSessionMpaGDK::MatchmakingState::Reset

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpaGDK.h, строка 193 · function

```
void FOnlineSessionMpaGDK::MatchmakingState::Reset()
```

AST · строки 193–199

```
195 Записывает в MMticket значение nullptr
196 Вызывает MMLocalPlayers.Empty()
197 Записывает в MMLobby значение nullptr
198 Записывает в bHost значение false
```

<a id="sym-540314"></a>

## __anon191b10c70111::GetSessionMemberStatusString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 73 · function

```
const TCHAR * __anon191b10c70111::GetSessionMemberStatusString(XblMultiplayerSessionMemberStatus Status)
```

AST · строки 73–89

```
76 Выбор ветви — switch (Status)
78   Ветка XblMultiplayerSessionMemberStatus::Active
79     Возвращает TEXT("Active")
80   Ветка XblMultiplayerSessionMemberStatus::Inactive
81     Возвращает TEXT("Inactive")
82   Ветка XblMultiplayerSessionMemberStatus::Ready
83     Возвращает TEXT("Ready")
84   Ветка XblMultiplayerSessionMemberStatus::Reserved
85     Возвращает TEXT("Reserved")
88 Возвращает TEXT("Unknown")
```

<a id="sym-540315"></a>

## __anon191b10c70111::GenerateSessionDebugInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 92 · function

```
void __anon191b10c70111::GenerateSessionDebugInfo(FGDKMultiplayerSessionHandle GDKSession,const OutputterType & DebugOut)
```

AST · строки 92–161

```
94 Если (!GDKSession.IsValid())
96   Вызывает DebugOut(TEXT("  No Valid GDK Session"))
97   Завершает вызов без значения
100 Объявляет — const XblMultiplayerSessionReference* SessionReference = XblMultiplayerSessionSessionReference(GDKSession);
101 Объявляет — const XblMultiplayerSessionInfo* SessionInfo = XblMultiplayerSessionGetInfo(GDKSession);
102 Объявляет — const XblMultiplayerSessionConstants* SessionConstants = XblMultiplayerSessionSessionConstants(GDKSession);
103 Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
105 Вызывает DebugOut(*FString::Printf(TEXT("  SessionId=[%ls], HandleId=[%ls]"), *FOnlineSessionMpsdGDK::SessionReferenceToUri(*SessionReference), UTF8_TO_TCHAR(SessionInfo->SearchHandleId)))
109 Вызывает DebugOut(*FString::Printf(TEXT("  Branch=[%ls], Revision[%llu]"), UTF8_TO_TCHAR(SessionInfo->Branch), SessionInfo->ChangeNumber))
113 Объявляет — const XblMultiplayerSessionMember* SessionMembers = nullptr;
114 Объявляет — uint64 NumSessionMembers = 0;
115 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &SessionMembers, &NumSessionMembers);
117 Вызывает DebugOut(*FString::Printf(TEXT("  Members->Size=[%llu/%u]. Members:"), NumSessionMembers, SessionConstants->MaxMembersInSession))
121 Если (SUCCEEDED(Result))
123   Цикл — for (int i=0; i< NumSessionMembers; ++i)
125     Объявляет — const XblMultiplayerSessionMember& SessionMember = SessionMembers[i];
126     Вызывает DebugOut(*FString::Printf(TEXT("    Gamertag=[%ls], GDK ID=[%llu], Status=[%s]"), UTF8_TO_TCHAR(SessionMember.Gamertag), SessionMember.Xuid, GetSessionMemberStatusString(SessionMember.Status)))
133 Объявляет — FString PropertiesJson = UTF8_TO_TCHAR(SessionProperties->SessionCustomPropertiesJson);
134 Объявляет — TSharedPtr< FJsonObject > JsonObject;
135 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(MoveTemp(PropertiesJson));
138 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
140   Вызывает DebugOut(*FString::Printf(TEXT("  Custom Properties Size=[%d] Fields:"), JsonObject->Values.Num()))
141   Перебор — for (const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::ElementType& Pair : JsonObject->Values)
143     Объявляет — FString OutString;
144     Если (Pair.Value->TryGetString(OutString))
146       Вызывает DebugOut(*FString::Printf(TEXT("    %s=[%s]"), *Pair.Key, *OutString))
150     Иначе
152       Вызывает DebugOut(*FString::Printf(TEXT("    %s=[Non-String Value]"), *Pair.Key))
157 Иначе
159   Вызывает DebugOut(TEXT("  Custom Properties Size=[Empty]"))
```

<a id="sym-540316"></a>

## __anon191b10c70111::GenerateSessionDebugInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 164 · function

```
void __anon191b10c70111::GenerateSessionDebugInfo(const FNamedOnlineSession & Session,const OutputterType & DebugOut)
```

AST · строки 164–184

```
166 Объявляет — FGDKMultiplayerSessionHandle GDKSession;
168 Объявляет — TSharedPtr<FOnlineSessionInfoMpsdGDK> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session.SessionInfo);
169 Если (SessionInfo.IsValid() && SessionInfo->IsValid())
171   Записывает в GDKSession значение SessionInfo->GetGDKMultiplayerSession()
174 Объявляет — const XblMultiplayerSessionMember* Host = FOnlineSessionMpsdGDK::GetGDKSessionHost(GDKSession);
176 Вызывает DebugOut(*FString::Printf(TEXT("Session=[%s], Host=[%ls]"), *Session.SessionName.ToString(), Host ? UTF8_TO_TCHAR(Host->Gamertag) : L"No Host"))
180 Вызывает DebugOut(*FString::Printf(TEXT("State: %s"), EOnlineSessionState::ToString(Session.SessionState)))
183 Вызывает GenerateSessionDebugInfo(GDKSession, DebugOut)
```

<a id="sym-540317"></a>

## FOnlineSessionMpsdGDK::FPendingSessionUserInvite::FPendingSessionUserInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 187 · function

```
FOnlineSessionMpsdGDK::FPendingSessionUserInvite::FPendingSessionUserInvite(int32 InAcceptingUserIndex,bool InWasSuccessful,TSharedRef<FOnlineSessionSearchResult> InSearchResult,XblMultiplayerInviteHandle InInviteHandle)
```

Границы Ctags · строки 187–198

```
196 Пустое тело функции.
```

<a id="sym-540318"></a>

## FOnlineSessionMpsdGDK::FOnlineSessionMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 200 · function

```
FOnlineSessionMpsdGDK::FOnlineSessionMpsdGDK(class FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 200–208

```
201 Инициализирует — : GDKSubsystem(InSubsystem) , bIsDestroyingSessions(false) , bOnlyHostUpdateSession(true) , bHandleXblSubscriptionLost(true) , bHasSessionActivityInProgress(false)
207 Вызывает Initialize()
```

<a id="sym-540319"></a>

## FOnlineSessionMpsdGDK::WriteDTLSCertificatesToService

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 211 · function

```
void FOnlineSessionMpsdGDK::WriteDTLSCertificatesToService(const TMap<FGuid,TArray<uint8>> & DTLSCertificateDictionary)
```

AST · строки 211–237

```
213 Объявляет — FScopeLock ScopeLock(&SessionLock);
214 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
216   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session->SessionInfo);
217   Если (GDKInfo.IsValid())
219     Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession();
220     Если (GDKSession.IsValid())
222       Объявляет — uint64 MemberCount = 0;
223       Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
224       Вызывает XblMultiplayerSessionMembers(GDKSession, &Members, &MemberCount)
225       Цикл — for (unsigned int i = 0; i < MemberCount; ++i)
227         Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(Members[i].Xuid);
228         Если (GDKContext.IsValid())
230           Объявляет — constexpr const int32 RetryCount = 10;
231           Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKUpdateSessionMember>(GDKSubsystem, GDKContext, Session->SessionName, GDKSession, RetryCount)
```

<a id="sym-540320"></a>

## FOnlineSessionMpsdGDK::SessionReferenceToUri

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 239 · function

```
FString FOnlineSessionMpsdGDK::SessionReferenceToUri(const XblMultiplayerSessionReference & SessionReference)
```

AST · строки 239–251

```
242 Объявляет — FString UriPath;
243 Обновляет UriPath операцией += с TEXT("/serviceconfigs/")
244 Обновляет UriPath операцией += с SessionReference.Scid
245 Обновляет UriPath операцией += с TEXT("/sessiontemplates/")
246 Обновляет UriPath операцией += с SessionReference.SessionTemplateName
247 Обновляет UriPath операцией += с TEXT("/sessions/")
248 Обновляет UriPath операцией += с SessionReference.SessionName
250 Возвращает UriPath
```

<a id="sym-540321"></a>

## FOnlineSessionMpsdGDK::~FOnlineSessionMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 253 · function

```
FOnlineSessionMpsdGDK::~FOnlineSessionMpsdGDK()
```

AST · строки 253–274

```
255 Вызывает check(IsInGameThread())
258 Объявляет — FScopeLock Lock(&SessionLock);
259 Если (Sessions.Num() > 0)
261   Объявляет — TArray<FNamedOnlineSessionRef> SessionsCopy = Sessions;
262   Перебор — for (const FNamedOnlineSessionRef& CurrentSession : SessionsCopy)
264     Вызывает DestroySession(CurrentSession->SessionName)
267 Объявляет — FSessionMessageRouterPtr SessionRouter = GDKSubsystem->GetSessionMessageRouter();
268 Если (SessionRouter.IsValid())
270   Вызывает SessionRouter->ClearOnConnectionIdChangedDelegate_Handle(OnConnectionIdChangedHandle)
271   Вызывает SessionRouter->ClearOnSubscriptionsLostDelegate_Handle(OnSubscriptionsLostHandle)
```

<a id="sym-540322"></a>

## FOnlineSessionMpsdGDK::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 276 · function

```
void FOnlineSessionMpsdGDK::Initialize()
```

AST · строки 276–328

```
278 Объявляет — FString TemplateName;
281 Вызывает GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("SessionUpdateEventName"), SessionUpdateEventName, GEngineIni)
284 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bOnlyHostUpdateSession"), bOnlyHostUpdateSession, GEngineIni)
287 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bHandleXblSubscriptionLost"), bHandleXblSubscriptionLost, GEngineIni)
292 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
293 Вызывает check(Identity.IsValid())
295 Записывает в OnSubscriptionLostDestroyCompleteDelegate значение FOnEndSessionCompleteDelegate::CreateRaw(this, &FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete)
298 Записывает в OnSessionNeedsInitialStateDelegate значение FOnSessionNeedsInitialStateDelegate::CreateRaw(this, &FOnlineSessionMpsdGDK::OnSessionNeedsInitialState)
299 Вызывает GDKSubsystem->GetSessionMessageRouter()->AddOnSessionNeedsInitialStateDelegate_Handle(OnSessionNeedsInitialStateDelegate)
301 Записывает в OnSessionChangedDelegate значение FOnSessionChangedDelegate::CreateRaw(this, &FOnlineSessionMpsdGDK::OnSessionChanged)
303 Объявляет — FOnConnectionIdChangedDelegate OnConnectionIdChangedDelegate = FOnConnectionIdChangedDelegate::CreateRaw(this, &FOnlineSessionMpsdGDK::OnMultiplayerConnectionIdChanged);
304 Записывает в OnConnectionIdChangedHandle значение GDKSubsystem->GetSessionMessageRouter()->AddOnConnectionIdChangedDelegate_Handle(OnConnectionIdChangedDelegate)
306 Объявляет — FOnSubscriptionsLostDelegate OnSubscriptionsLostDelegate = FOnSubscriptionsLostDelegate::CreateRaw(this, &FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost);
307 Записывает в OnSubscriptionsLostHandle значение GDKSubsystem->GetSessionMessageRouter()->AddOnSubscriptionsLostDelegate_Handle(OnSubscriptionsLostDelegate)
309 Ветка препроцессора — #if !UE_BUILD_SHIPPING
310   Объявляет — const bool bDebugSessions = FParse::Param(FCommandLine::Get(), TEXT("DebugGDKSessions"));
311   Если (bDebugSessions)
313     Вызывает FCoreDelegates::OnGetOnScreenMessages.AddLambda([this](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText>& OutMessages) { const auto PrintToScreen = [&](const TCHAR* const Output) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Output)); }; FScopeLock ScopeLock(&SessionLock); for (const FNamedOnlineSessionRef& Session : Sessions) { GenerateSessionDebugInfo(*Session, PrintToScreen); } })
```

<a id="sym-540323"></a>

## FOnlineSessionMpsdGDK::Initialize::__anon191b10c70202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 314 · function

```
FOnlineSessionMpsdGDK::Initialize::__anon191b10c70202(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText>& OutMessages)
```

Лямбда AST · строки 314–325

```
313 Захват лямбды — [this]
315 Объявляет — const auto PrintToScreen = [&](const TCHAR* const Output) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Output)); };
320 Объявляет — FScopeLock ScopeLock(&SessionLock);
321 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
323   Вызывает GenerateSessionDebugInfo(*Session, PrintToScreen)
```

<a id="sym-540324"></a>

## FOnlineSessionMpsdGDK::Initialize::__anon191b10c70202::__anon191b10c70302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 316 · function

```
FOnlineSessionMpsdGDK::Initialize::__anon191b10c70202::__anon191b10c70302(const TCHAR* const Output)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [&]
317 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Output))
```

<a id="sym-540325"></a>

## FOnlineSessionMpsdGDK::AreInvitesAndJoinViaPresenceAllowed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 330 · function

```
bool FOnlineSessionMpsdGDK::AreInvitesAndJoinViaPresenceAllowed(const FOnlineSessionSettings & OnlineSessionSettings)
```

AST · строки 330–333

```
332 Возвращает OnlineSessionSettings.bAllowInvites || OnlineSessionSettings.bAllowJoinViaPresence || OnlineSessionSettings.bAllowJoinViaPresenceFriendsOnly
```

<a id="sym-540326"></a>

## FOnlineSessionMpsdGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 335 · function

```
bool FOnlineSessionMpsdGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 335–347

```
337 Объявляет — auto UniqueId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(HostingPlayerControllerIndex);
338 Если (!UniqueId.IsValid())
340   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Couldn't find unique id for HostingPlayerNum %d"), HostingPlayerControllerIndex)
341   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
342   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
343   Возвращает false
346 Возвращает CreateSession(*UniqueId, SessionName, NewSessionSettings)
```

<a id="sym-540327"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 352 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStartCreateSessionCompleteDelegate,bool)
```

Явное объявление · строки 352–352

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStartCreateSessionCompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-540328"></a>

## FOnlineSessionMpsdGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 355 · function

```
bool FOnlineSessionMpsdGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 355–427

```
358 Если (GetNamedSessionPtr(SessionName).IsValid())
360   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
361   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
362   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
363   Возвращает false
366 Объявляет — FUniqueNetIdGDKRef HostGDKId = FUniqueNetIdGDK::Cast(HostingPlayerId);
368 Объявляет — FString TemplateNameString;
369 Объявляет — const FOnlineSessionSetting* TemplateNameSetting = NewSessionSettings.Settings.Find(SETTING_SESSION_TEMPLATE_NAME);
370 Если (TemplateNameSetting)
372   Вызывает TemplateNameSetting->Data.GetValue(TemplateNameString)
375 Объявляет — FGDKUserHandle CreatingUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(*HostGDKId);
377 Объявляет — FString Keyword;
378 Вызывает NewSessionSettings.Get(SEARCH_KEYWORDS, Keyword)
380 Объявляет — auto CreateSessionCompleteDelegate = FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete::CreateLambda([this](bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings) { if (!bWasSuccessful) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); return; } auto CreateSearchHandleCompleteDelegate = FOnCreateSearchHandleCompleteDelegate::CreateLambda([this, SessionName](bool bWasSuccessful) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); }); FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName); if (NamedSession.IsValid()) { FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo); FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession(); FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*HostGDKId); // check and see if we should create a handle. const XblMultiplayerSessionConstants* SesessionConstants = XblMultiplayerSessionSessionConstants(GDKSession); if (SesessionConstants != nullptr && SesessionConstants->SessionCapabilities.Searchable) { CreateSearchHandle(NewSessionSettings, GDKSession, GDKContext, CreateSearchHandleCompleteDelegate); } else { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); } } }, HostGDKId, NewSessionSettings);
417 Если (!StartCreateSession(HostingPlayerId, NewSessionSettings, Keyword, TemplateNameString, SessionName, CreateSessionCompleteDelegate))
419   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Failed to create async create session operation"))
420   Вызывает RemoveNamedSession(SessionName)
422   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
423   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, false)
424   Возвращает false
426 Возвращает true
```

<a id="sym-540329"></a>

## FOnlineSessionMpsdGDK::CreateSession::__anon191b10c70402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 381 · function

```
FOnlineSessionMpsdGDK::CreateSession::__anon191b10c70402(bool bWasSuccessful, FName SessionName, FUniqueNetIdGDKRef HostGDKId, FOnlineSessionSettings NewSessionSettings)
```

Лямбда AST · строки 381–415

```
380 Захват лямбды — [this]
382 Если (!bWasSuccessful)
384   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
385   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
386   Завершает вызов без значения
389 Объявляет — auto CreateSearchHandleCompleteDelegate = FOnCreateSearchHandleCompleteDelegate::CreateLambda([this, SessionName](bool bWasSuccessful) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); });
395 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
396 Если (NamedSession.IsValid())
398   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
399   Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession();
400   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*HostGDKId);
403   Объявляет — const XblMultiplayerSessionConstants* SesessionConstants = XblMultiplayerSessionSessionConstants(GDKSession);
404   Если (SesessionConstants != nullptr && SesessionConstants->SessionCapabilities.Searchable)
406     Вызывает CreateSearchHandle(NewSessionSettings, GDKSession, GDKContext, CreateSearchHandleCompleteDelegate)
408   Иначе
410     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
411     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540330"></a>

## FOnlineSessionMpsdGDK::CreateSession::__anon191b10c70402::__anon191b10c70502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 390 · function

```
FOnlineSessionMpsdGDK::CreateSession::__anon191b10c70402::__anon191b10c70502(bool bWasSuccessful)
```

Лямбда AST · строки 390–393

```
389 Захват лямбды — [this, SessionName]
391 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CreateSession_Delegate)
392 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-540331"></a>

## FOnlineSessionMpsdGDK::SetHostOnCreatedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 429 · function

```
bool FOnlineSessionMpsdGDK::SetHostOnCreatedSession(FGDKMultiplayerSessionHandle GDKSession,uint64 CreatingUserId)
```

AST · строки 429–462

```
431 Объявляет — const XblMultiplayerSessionReference* SessionReference = XblMultiplayerSessionSessionReference(GDKSession);
432 Вызывает check(SessionReference)
434 Вызывает GDKSubsystem->GetSessionMessageRouter()->AddOnSessionChangedDelegate(OnSessionChangedDelegate, SessionReference)
436 Объявляет — const XblMultiplayerSessionMember* HostMember = nullptr;
437 Объявляет — auto MemberArray = GetMemberArray(GDKSession);
439 Перебор — for (const XblMultiplayerSessionMember& Member : *MemberArray)
441   Если (Member.Xuid == CreatingUserId)
443     Записывает в HostMember значение &Member
444     Выходит из ближайшего цикла или switch — break;
448 Объявляет — FUniqueNetIdRef CreatingUserUniqueId(FUniqueNetIdGDK::Create(CreatingUserId));
450 Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(CreatingUserId);
451 Вызывает check(Context.IsValid())
453 Если (HostMember == nullptr)
455   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Could not find creator in session members. Not setting host."))
456   Возвращает false
460 Вызывает XblMultiplayerSessionSetHostDeviceToken(GDKSession, HostMember->DeviceToken)
461 Возвращает true
```

<a id="sym-540332"></a>

## FOnlineSessionMpsdGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 464 · function

```
bool FOnlineSessionMpsdGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

AST · строки 464–467

```
466 Возвращает IsPlayerInSessionImpl(GDKSubsystem->GetSessionInterface().Get(), SessionName, UniqueId)
```

<a id="sym-540333"></a>

## FOnlineSessionMpsdGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 469 · function

```
bool FOnlineSessionMpsdGDK::FindSessions(int32 SearchingPlayerControllerIndex,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 469–481

```
471 Объявляет — auto UniqueId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(SearchingPlayerControllerIndex);
472 Если (!UniqueId.IsValid())
474   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Failed
475   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindSessions_Delegate)
476   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindSessionsCompleteDelegates(false)
477   Возвращает false
480 Возвращает FindSessions(*UniqueId, SearchSettings)
```

<a id="sym-540334"></a>

## FOnlineSessionMpsdGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 483 · function

```
bool FOnlineSessionMpsdGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 483–505

```
486 Если (!CurrentSessionSearch.IsValid() && SearchSettings->SearchState != EOnlineAsyncTaskState::InProgress)
489   Записывает в CurrentSessionSearch значение SearchSettings
490   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::InProgress
492   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(SearchingPlayerId);
494   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKFindSessionsBySearchHandle>( GDKSubsystem, GDKSubsystem->GetSessionInterfaceGDK().Get(), GDKContext, SearchSettings)
500 Иначе
502   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring GDK Session Search request while one is pending."))
504 Возвращает true
```

<a id="sym-540335"></a>

## FOnlineSessionMpsdGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 507 · function

```
bool FOnlineSessionMpsdGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

AST · строки 507–560

```
509 Вызывает UNREFERENCED_PARAMETER(FriendId)
511 Объявляет — auto TriggerErrorDelegateNextTick = [this, CompletionDelegate](const int32 LambdaUserNum) { GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, LambdaUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindSessionById_Delegate); CompletionDelegate.ExecuteIfBound(LambdaUserNum, false, FOnlineSessionSearchResult()); }); };
520 Если (!SearchingUserId.IsValid())
522   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid local-user: %s"), *SearchingUserId.ToString())
523   Вызывает TriggerErrorDelegateNextTick(0)
524   Возвращает false
527 Объявляет — FOnlineIdentityGDKPtr IdentityPtr = GDKSubsystem->GetIdentityGDK();
528 Если (!IdentityPtr.IsValid())
530   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Identity Interface invalid"))
531   Вызывает TriggerErrorDelegateNextTick(0)
532   Возвращает false
535 Объявляет — const int32 LocalUserNum = IdentityPtr->GetPlatformUserIdFromUniqueNetId(SearchingUserId);
536 Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
538   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid local-user: %s"), *SearchingUserId.ToString())
539   Вызывает TriggerErrorDelegateNextTick(0)
540   Возвращает false
543 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
544 Если (!GDKContext)
546   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown local-user: %s"), *SearchingUserId.ToString())
547   Вызывает TriggerErrorDelegateNextTick(LocalUserNum)
548   Возвращает false
551 Если (!SessionId.IsValid())
553   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session id: %s"), *SessionId.ToString())
554   Вызывает TriggerErrorDelegateNextTick(LocalUserNum)
555   Возвращает false
558 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKFindSessionById>(GDKSubsystem, GDKContext, LocalUserNum, SessionId.ToString(), CompletionDelegate)
559 Возвращает true
```

<a id="sym-540336"></a>

## FOnlineSessionMpsdGDK::FindSessionById::__anon191b10c70602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 512 · function

```
FOnlineSessionMpsdGDK::FindSessionById::__anon191b10c70602(const int32 LambdaUserNum)
```

Лямбда AST · строки 512–518

```
511 Захват лямбды — [this, CompletionDelegate]
513 Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, LambdaUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindSessionById_Delegate); CompletionDelegate.ExecuteIfBound(LambdaUserNum, false, FOnlineSessionSearchResult()); })
```

<a id="sym-540337"></a>

## FOnlineSessionMpsdGDK::FindSessionById::__anon191b10c70602::__anon191b10c70702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 514 · function

```
FOnlineSessionMpsdGDK::FindSessionById::__anon191b10c70602::__anon191b10c70702()
```

Лямбда AST · строки 514–517

```
513 Захват лямбды — [this, CompletionDelegate, LambdaUserNum]
515 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindSessionById_Delegate)
516 Вызывает CompletionDelegate.ExecuteIfBound(LambdaUserNum, false, FOnlineSessionSearchResult())
```

<a id="sym-540338"></a>

## FOnlineSessionMpsdGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 562 · function

```
bool FOnlineSessionMpsdGDK::CancelFindSessions()
```

AST · строки 562–572

```
565 Вызывает GDKSubsystem->ExecuteNextTick([this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CancelFindSessions_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelFindSessionsCompleteDelegates(false); })
571 Возвращает false
```

<a id="sym-540339"></a>

## FOnlineSessionMpsdGDK::CancelFindSessions::__anon191b10c70802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 566 · function

```
FOnlineSessionMpsdGDK::CancelFindSessions::__anon191b10c70802()
```

Лямбда AST · строки 566–569

```
565 Захват лямбды — [this]
567 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_CancelFindSessions_Delegate)
568 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnCancelFindSessionsCompleteDelegates(false)
```

<a id="sym-540340"></a>

## FOnlineSessionMpsdGDK::GetHostingPlayerNum

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 574 · function

```
int32 FOnlineSessionMpsdGDK::GetHostingPlayerNum(const FUniqueNetId & HostNetId) const
```

AST · строки 574–583

```
576 Объявляет — FOnlineIdentityGDKPtr IdentityPtr = GDKSubsystem->GetIdentityGDK();
577 Если (!IdentityPtr.IsValid())
579   Возвращает INDEX_NONE
582 Возвращает IdentityPtr->GetPlatformUserIdFromUniqueNetId(HostNetId)
```

<a id="sym-540341"></a>

## FOnlineSessionMpsdGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 585 · function

```
bool FOnlineSessionMpsdGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 585–588

```
587 Возвращает GDKSubsystem->GetMatchmakingInterfaceGDK()->StartMatchmaking(LocalPlayers, SessionName, NewSessionSettings, SearchSettings)
```

<a id="sym-540342"></a>

## FOnlineSessionMpsdGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 590 · function

```
bool FOnlineSessionMpsdGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 590–593

```
592 Возвращает GDKSubsystem->GetMatchmakingInterfaceGDK()->CancelMatchmaking(SearchingPlayerNum, SessionName)
```

<a id="sym-540343"></a>

## FOnlineSessionMpsdGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 595 · function

```
bool FOnlineSessionMpsdGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 595–598

```
597 Возвращает GDKSubsystem->GetMatchmakingInterfaceGDK()->CancelMatchmaking(SearchingPlayerId, SessionName)
```

<a id="sym-540344"></a>

## FOnlineSessionMpsdGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 600 · function

```
bool FOnlineSessionMpsdGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 600–615

```
602 Объявляет — FUniqueNetIdPtr UniqueId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(ControllerIndex);
603 Если (!UniqueId.IsValid())
605   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, ControllerIndex, this]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("JoinSession failed; unable to find player at index %d"), ControllerIndex); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); })
611   Возвращает false
614 Возвращает JoinSession(*UniqueId, SessionName, DesiredSession)
```

<a id="sym-540345"></a>

## FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 606 · function

```
FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70902()
```

Лямбда AST · строки 606–610

```
605 Захват лямбды — [SessionName, ControllerIndex, this]
607 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("JoinSession failed; unable to find player at index %d"), ControllerIndex)
608 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate)
609 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540346"></a>

## FOnlineSessionMpsdGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 617 · function

```
bool FOnlineSessionMpsdGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 617–713

```
619 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("User %s Attempting to join session %s"), *UserId.ToString(), *SessionName.ToString())
621 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(UserId);
622 Если (!GDKContext.IsValid())
624   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session %s failed, user %s has no GDK context"), *SessionName.ToString(), *UserId.ToString())
625   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); })
630   Возвращает false
633 Вызывает GDKSubsystem->EnableSessionEventHandlers(GDKContext)
636 Объявляет — FNamedOnlineSessionPtr NamedSessionCheck = GetNamedSessionPtr(SessionName);
637 Если (NamedSessionCheck.IsValid())
640   Объявляет — const FString ExistingSessionId(NamedSessionCheck->GetSessionIdStr());
641   Объявляет — const FString NewSessionId(DesiredSession.GetSessionIdStr());
643   Если (ExistingSessionId == NewSessionId)
645     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session failed; session (%s) already exists, can't join twice"), *SessionName.ToString())
647   Иначе
649     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session failed; already in session of type %s, you must leave session %s before joining %s"), *SessionName.ToString(), *ExistingSessionId, *NewSessionId)
652   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::AlreadyInSession); })
657   Возвращает false
661 Объявляет — FString SessionURI;
662 Если (DesiredSession.Session.SessionSettings.Get(SETTING_GAME_SESSION_URI, SessionURI))
664   Объявляет — FNamedOnlineSessionRef NamedSession = AddNamedSessionRef(SessionName, DesiredSession.Session.SessionSettings);
665   Объявляет — FString SessionTemplateName;
666   Вызывает DesiredSession.Session.SessionSettings.Get(SETTING_SESSION_TEMPLATE_NAME, SessionTemplateName)
668   Объявляет — XblMultiplayerSessionReference SessionReference;
669   Вызывает XblMultiplayerSessionReferenceParseFromUriPath(TCHAR_TO_UTF8(*SessionURI), &SessionReference)
671   Объявляет — const bool bIsMatchmakingSession = true;
672   Объявляет — const bool bSetActivity = DesiredSession.Session.SessionSettings.bUsesPresence;
673   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKJoinSession>(GDKSubsystem, GDKContext, &SessionReference, NamedSession, MAX_RETRIES, bIsMatchmakingSession, bSetActivity, TOptional<FString>())
674   Возвращает true
678 Объявляет — FNamedOnlineSessionRef NamedSession = AddNamedSessionRef(SessionName, DesiredSession.Session);
679 Записывает в NamedSession->HostingPlayerNum значение INDEX_NONE
680 Записывает в NamedSession->LocalOwnerId значение FUniqueNetIdGDK::Cast(UserId)
682 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(DesiredSession.Session.SessionInfo);
683 Если (!GDKInfo.IsValid() || !GDKInfo->IsValid())
685   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Join session %s failed, invalid session info on search result"), *SessionName.ToString())
686   Вызывает RemoveNamedSession(SessionName)
688   Вызывает GDKSubsystem->ExecuteNextTick([SessionName, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError); })
693   Возвращает false
696 Объявляет — const bool bIsMatchmakingSession = false;
697 Объявляет — const bool bSetActivity = DesiredSession.Session.SessionSettings.bUsesPresence;
699 Если (FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession())
701   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKJoinSession>(GDKSubsystem, GDKContext, GDKSession, NamedSession, MAX_RETRIES, bIsMatchmakingSession, bSetActivity, GDKInfo->GetSessionInviteHandleString())
702   Возвращает true
704 Иначе
704   Если (const XblMultiplayerSessionReference* GDKSessionRef = GDKInfo->GetGDKMultiplayerSessionRef())
706     Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKJoinSession>(GDKSubsystem, GDKContext, GDKSessionRef, NamedSession, MAX_RETRIES, bIsMatchmakingSession, bSetActivity, GDKInfo->GetSessionInviteHandleString())
707     Возвращает true
711 Вызывает checkNoEntry()
712 Возвращает false
```

<a id="sym-540347"></a>

## FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 626 · function

```
FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70a02()
```

Лямбда AST · строки 626–629

```
625 Захват лямбды — [SessionName, this]
627 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate)
628 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540348"></a>

## FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 653 · function

```
FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70b02()
```

Лямбда AST · строки 653–656

```
652 Захват лямбды — [SessionName, this]
654 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate)
655 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::AlreadyInSession)
```

<a id="sym-540349"></a>

## FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 689 · function

```
FOnlineSessionMpsdGDK::JoinSession::__anon191b10c70c02()
```

Лямбда AST · строки 689–692

```
688 Захват лямбды — [SessionName, this]
690 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_JoinSession_Delegate)
691 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540350"></a>

## FOnlineSessionMpsdGDK::GetCurrentUserFromSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 715 · function

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetCurrentUserFromSession(FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 715–732

```
717 Объявляет — const XblMultiplayerSessionMember* SessionMembers = nullptr;
718 Объявляет — uint64 NumMembers = 0;
719 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &SessionMembers, &NumMembers);
720 Если (SUCCEEDED(Result))
722   Цикл — for (int i = 0; i < NumMembers; ++i)
724     Объявляет — const XblMultiplayerSessionMember& Member = SessionMembers[i];
725     Если (Member.IsCurrentUser)
727       Возвращает &Member
731 Возвращает nullptr
```

<a id="sym-540351"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 738 · function

```
bool FOnlineSessionMpsdGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 738–758

```
740 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
741 Если (!GDKContext.IsValid())
743   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FindFriendSession: Failed to retrieve Friend's multiplayer, no available GDKContext for user %d"), LocalUserNum)
744   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindFriendSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
749   Возвращает false
752 Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(Friend);
754 Объявляет — TArray<uint64> FriendIds;
755 Вызывает FriendIds.Add(GDKFriend->ToUint64())
756 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKQueryActivitiesForUsers>(GDKSubsystem, GDKContext, FriendIds, FOnGDKQueryActivitiesForUsersComplete::CreateThreadSafeSP(this, &FOnlineSessionMpsdGDK::OnQueryActivitiesComplete, LocalUserNum, GDKContext))
757 Возвращает true
```

<a id="sym-540352"></a>

## FOnlineSessionMpsdGDK::FindFriendSession::__anon191b10c70d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 745 · function

```
FOnlineSessionMpsdGDK::FindFriendSession::__anon191b10c70d02()
```

Лямбда AST · строки 745–748

```
744 Захват лямбды — [this, LocalUserNum]
746 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindFriendSession_Delegate)
747 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540353"></a>

## FOnlineSessionMpsdGDK::OnQueryActivitiesComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 760 · function

```
void FOnlineSessionMpsdGDK::OnQueryActivitiesComplete(const FOnlineError & ErrorResult,const FOnlineGDKActivitiesResultMap & Results,int32 LocalUserNum,FGDKContextHandle GDKContext)
```

AST · строки 760–794

```
762 Если (ErrorResult.bSucceeded)
764   Если (Results.Num() < 1)
767     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FindFriendSession: Friend has no multiplayer activity"))
768     Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryActivitiesComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
774   Иначе
777     Объявляет — XblMultiplayerSessionReference SessionReference;
778     Объявляет — auto It = Results.begin();
779     Объявляет — FString SessionIdStr = It->Value->ToString();
780     Вызывает XblMultiplayerSessionReferenceParseFromUriPath(TCHAR_TO_UTF8(*SessionIdStr), &SessionReference)
781     Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKFindSessionById>(GDKSubsystem, GDKContext, LocalUserNum, &SessionReference, FOnSingleSessionResultCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete, GDKContext))
784 Иначе
786   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FindFriendSession: Failed to query Friend's multiplayer activity"))
787   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryActivitiesComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
792   Завершает вызов без значения
```

<a id="sym-540354"></a>

## FOnlineSessionMpsdGDK::OnQueryActivitiesComplete::__anon191b10c70e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 769 · function

```
FOnlineSessionMpsdGDK::OnQueryActivitiesComplete::__anon191b10c70e02()
```

Лямбда AST · строки 769–772

```
768 Захват лямбды — [this, LocalUserNum]
770 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryActivitiesComplete_Delegate)
771 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540355"></a>

## FOnlineSessionMpsdGDK::OnQueryActivitiesComplete::__anon191b10c70f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 788 · function

```
FOnlineSessionMpsdGDK::OnQueryActivitiesComplete::__anon191b10c70f02()
```

Лямбда AST · строки 788–791

```
787 Захват лямбды — [this, LocalUserNum]
789 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryActivitiesComplete_Delegate)
790 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540356"></a>

## FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 796 · function

```
void FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete(int32 LocalUserNum,bool bSucceeded,const FOnlineSessionSearchResult & SearchResult,FGDKContextHandle GDKContext)
```

AST · строки 796–832

```
798 Если (bSucceeded)
800   Объявляет — TSharedPtr<FOnlineSessionInfoMpsdGDK> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo);
801   Объявляет — FGDKMultiplayerSessionHandle FriendSession = SessionInfo->GetGDKMultiplayerSession();
802   Объявляет — const XblMultiplayerSessionMember* SessionHost = GetGDKSessionHost(FriendSession);
804   Объявляет — FString HostDisplayName = (SessionHost != nullptr) ? UTF8_TO_TCHAR(SessionHost->Gamertag) : TEXT("");
806   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum, FriendSession, HostDisplayName]() { FOnlineSessionSearchResult SearchResult = CreateSearchResultFromSession(FriendSession, HostDisplayName); // Trigger success delegate { TArray<FOnlineSessionSearchResult> FriendSessions; FriendSessions.Add(SearchResult); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryFriendSessionDetailsComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, true, FriendSessions); } })
820 Иначе
824   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FindFriendSession: Failed to retrieve MultiplayerSession"))
826   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryFriendSessionDetailsComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>()); })
```

<a id="sym-540357"></a>

## FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete::__anon191b10c71002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 807 · function

```
FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete::__anon191b10c71002()
```

Лямбда AST · строки 807–818

```
806 Захват лямбды — [this, LocalUserNum, FriendSession, HostDisplayName]
808 Объявляет — FOnlineSessionSearchResult SearchResult = CreateSearchResultFromSession(FriendSession, HostDisplayName);
812 Объявляет — TArray<FOnlineSessionSearchResult> FriendSessions;
813 Вызывает FriendSessions.Add(SearchResult)
815 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryFriendSessionDetailsComplete_Delegate)
816 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, true, FriendSessions)
```

<a id="sym-540358"></a>

## FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete::__anon191b10c71102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 827 · function

```
FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete::__anon191b10c71102()
```

Лямбда AST · строки 827–830

```
826 Захват лямбды — [this, LocalUserNum]
828 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnQueryFriendSessionDetailsComplete_Delegate)
829 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540359"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 834 · function

```
bool FOnlineSessionMpsdGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 834–848

```
836 Объявляет — int32 ControllerId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(LocalUserId);
837 Если (ControllerId < 0 || ControllerId >= MAX_LOCAL_PLAYERS)
839   Вызывает GDKSubsystem->ExecuteNextTick([this, ControllerId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindFriendSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>()); })
844   Возвращает false
847 Возвращает FindFriendSession(ControllerId, Friend)
```

<a id="sym-540360"></a>

## FOnlineSessionMpsdGDK::FindFriendSession::__anon191b10c71202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 840 · function

```
FOnlineSessionMpsdGDK::FindFriendSession::__anon191b10c71202()
```

Лямбда AST · строки 840–843

```
839 Захват лямбды — [this, ControllerId]
841 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindFriendSession_Delegate)
842 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(ControllerId, false, TArray<FOnlineSessionSearchResult>())
```

<a id="sym-540361"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 850 · function

```
bool FOnlineSessionMpsdGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 850–862

```
852 Объявляет — bool bSuccessfullyJoinedFriendSession = false;
854 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionMpsdGDK::FindFriendSession(const FUniqueNetId& LocalUserId, const TArray<FUniqueNetIdRef>& FriendList) - not implemented"))
856 Объявляет — int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(LocalUserId);
858 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_FindFriendSession_Delegate)
859 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bSuccessfullyJoinedFriendSession, TArray<FOnlineSessionSearchResult>())
861 Возвращает bSuccessfullyJoinedFriendSession
```

<a id="sym-540362"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 864 · function

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 864–885

```
866 Если (!Friend.IsValid())
868   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
869   Возвращает false
872 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
873 Если (!GDKContext)
875   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friend %s to session %s, LocalUserNum %d is invalid"), *Friend.ToString(), *SessionName.ToString(), LocalUserNum)
876   Возвращает false
879 Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(Friend);
881 Объявляет — TArray<uint64> FriendsToInvite;
882 Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
884 Возвращает SendSessionInviteToFriends_Internal(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540363"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 887 · function

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 887–914

```
889 Если (!LocalUserId.IsValid())
891   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite friend to session %s, LocalUserId is invalid"), *SessionName.ToString())
892   Возвращает false
895 Если (!Friend.IsValid())
897   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
898   Возвращает false
901 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserId);
902 Если (!GDKContext)
904   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friend %s to session %s, LocalUserId %s is invalid"), *Friend.ToString(), *SessionName.ToString(), *LocalUserId.ToString())
905   Возвращает false
908 Объявляет — FUniqueNetIdGDKRef GDKFriend = FUniqueNetIdGDK::Cast(Friend);
910 Объявляет — TArray<uint64> FriendsToInvite;
911 Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
913 Возвращает SendSessionInviteToFriends_Internal(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540364"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 916 · function

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 916–949

```
918 Если (Friends.Num() < 1)
921   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Attempted to invite any empty array of friends to session %s"), *SessionName.ToString())
922   Возвращает true
925 Перебор — for (const FUniqueNetIdRef& Friend : Friends)
927   Если (!Friend->IsValid())
929     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
930     Возвращает false
934 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
935 Если (!GDKContext)
937   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, LocalUserNum %d is invalid"), *SessionName.ToString(), LocalUserNum)
938   Возвращает false
941 Объявляет — TArray<uint64> FriendsToInvite;
942 Перебор — for (const FUniqueNetIdRef& Friend : Friends)
944   Объявляет — const FUniqueNetIdGDKRef GDKFriend = StaticCastSharedRef<const FUniqueNetIdGDK>(Friend);
945   Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
948 Возвращает SendSessionInviteToFriends_Internal(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540365"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 951 · function

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 951–989

```
953 Если (!LocalUserId.IsValid())
955   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite friend to session %s, LocalUserId is invalid"), *SessionName.ToString())
956   Возвращает false
959 Если (Friends.Num() < 1)
962   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Attempted to invite any empty array of friends to session %s"), *SessionName.ToString())
963   Возвращает true
966 Перебор — for (const FUniqueNetIdRef& Friend : Friends)
968   Если (!Friend->IsValid())
970     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite invalid friend to session %s"), *SessionName.ToString())
971     Возвращает false
975 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserId);
976 Если (!GDKContext)
978   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, LocalUserId %s is invalid"), *SessionName.ToString(), *LocalUserId.ToString())
979   Возвращает false
982 Объявляет — TArray<uint64> FriendsToInvite;
983 Перебор — for (const FUniqueNetIdRef& Friend : Friends)
985   Объявляет — const FUniqueNetIdGDKRef GDKFriend = StaticCastSharedRef<const FUniqueNetIdGDK>(Friend);
986   Вызывает FriendsToInvite.Add(GDKFriend->ToUint64())
989 Возвращает SendSessionInviteToFriends_Internal(GDKContext, SessionName, FriendsToInvite)
```

<a id="sym-540366"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 991 · function

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends_Internal(FGDKContextHandle GDKContext,FName SessionName,const TArray<uint64> & FriendXuids)
```

AST · строки 991–1022

```
993 Объявляет — FNamedOnlineSessionPtr SessionPtr = GetNamedSessionPtr(SessionName);
994 Если (!SessionPtr.IsValid())
996   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session does not exist"), *SessionName.ToString())
997   Возвращает false
1000 Если (SessionPtr->SessionState < EOnlineSessionState::Pending || SessionPtr->SessionState > EOnlineSessionState::InProgress)
1002   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session is in state %d"), *SessionName.ToString(), SessionPtr->SessionState)
1003   Возвращает false
1006 Объявляет — FOnlineSessionInfoMpsdGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SessionPtr->SessionInfo);
1007 Если (!SessionInfo.IsValid())
1009   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session has invalid info"), *SessionName.ToString())
1010   Возвращает false
1013 Объявляет — FGDKMultiplayerSessionHandle GDKSession = SessionInfo->GetGDKMultiplayerSession();
1014 Если (!GDKSession.IsValid())
1016   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot Invite Friends to session %s, that session has an invalid reference"), *SessionName.ToString())
1017   Возвращает false
1020 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKSendSessionInviteToFriends>(GDKSubsystem, GDKContext, GDKSession, FriendXuids)
1021 Возвращает true
```

<a id="sym-540367"></a>

## FOnlineSessionMpsdGDK::SetUserActiveSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1024 · function

```
void FOnlineSessionMpsdGDK::SetUserActiveSessionActivity(const FUniqueNetIdGDK & PlayerId,FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 1024–1045

```
1026 Вызывает check(IsInGameThread())
1028 Если (bHasSessionActivityInProgress)
1030   Если (GDKSession.IsValid())
1032     Вызывает QueuedActiveSessionActivities.Add(PlayerId.AsShared(), TOptional<const FGDKMultiplayerSessionHandle>(GDKSession))
1034   Иначе
1036     Вызывает QueuedActiveSessionActivities.Add(PlayerId.AsShared(), TOptional<const FGDKMultiplayerSessionHandle>())
1039 Иначе
1041   Объявляет — const bool bWantsToBeInActiveSession = GDKSession.IsValid();
1043   Вызывает SetUserActiveSessionActivity_Impl(PlayerId, bWantsToBeInActiveSession, GDKSession)
```

<a id="sym-540368"></a>

## FOnlineSessionMpsdGDK::OnSetUserActiveSessionActivityComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1047 · function

```
void FOnlineSessionMpsdGDK::OnSetUserActiveSessionActivityComplete(const FUniqueNetIdGDK & PlayerId,const bool bUserInActiveSession)
```

AST · строки 1047–1075

```
1049 Вызывает check(IsInGameThread())
1051 Вызывает ClearSessionActivityInProgress()
1053 Если (bUserInActiveSession)
1055   Вызывает UsersWithActiveSessionActivities.Add(PlayerId.AsShared())
1057 Иначе
1059   Вызывает UsersWithActiveSessionActivities.Remove(PlayerId.AsShared())
1063 Объявляет — TOptional<const FGDKMultiplayerSessionHandle> QueuedState;
1064 Если (QueuedActiveSessionActivities.RemoveAndCopyValue(PlayerId.AsShared(), QueuedState))
1066   Объявляет — const FGDKMultiplayerSessionHandle SessionHandle = QueuedState.Get(FGDKMultiplayerSessionHandle());
1067   Объявляет — const bool bUserWantsToBeInActiveSession = SessionHandle.IsValid();
1070   Если (bUserInActiveSession || bUserWantsToBeInActiveSession)
1072     Вызывает SetUserActiveSessionActivity_Impl(PlayerId, bUserWantsToBeInActiveSession, SessionHandle)
```

<a id="sym-540369"></a>

## FOnlineSessionMpsdGDK::SetUserActiveSessionActivity_Impl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1077 · function

```
void FOnlineSessionMpsdGDK::SetUserActiveSessionActivity_Impl(const FUniqueNetIdGDK & PlayerId,const bool bWantsToBeInActiveSession,FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 1077–1097

```
1079 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(PlayerId);
1080 Если (!GDKContext)
1082   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update user activity for %s, they have no GDK context"), *PlayerId.ToString())
1083   Завершает вызов без значения
1086 Объявляет — const bool bIsInActiveSession = UsersWithActiveSessionActivities.Contains(PlayerId.AsShared());
1087 Если (bIsInActiveSession && !bWantsToBeInActiveSession)
1089   Записывает в bHasSessionActivityInProgress значение true
1090   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKClearSessionActivity>(GDKSubsystem, GDKContext, nullptr)
1092 Иначе
1092   Если (bWantsToBeInActiveSession)
1094     Записывает в bHasSessionActivityInProgress значение true
1095     Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKSetSessionActivity>(GDKSubsystem, GDKContext, GDKSession)
```

<a id="sym-540370"></a>

## FOnlineSessionMpsdGDK::GetSubscriptionType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1099 · function

```
XblMultiplayerSessionChangeTypes FOnlineSessionMpsdGDK::GetSubscriptionType(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 1099–1170

```
1101 Объявляет — FString SessionChangeTypeString;
1102 Если (!SessionSettings.Get(SETTING_SESSION_SUBSCRIPTION_TYPES, SessionChangeTypeString))
1105   Возвращает XblMultiplayerSessionChangeTypes::Everything
1108 Если (SessionChangeTypeString == TEXT("None"))
1111   Возвращает XblMultiplayerSessionChangeTypes::None
1113 Иначе
1113   Если (SessionChangeTypeString == TEXT("Everything"))
1116     Возвращает XblMultiplayerSessionChangeTypes::Everything
1119 Объявляет — XblMultiplayerSessionChangeTypes ReturnValue = XblMultiplayerSessionChangeTypes::None;
1121 Объявляет — TArray<FString> SessionChangeTypeArray;
1122 Если (SessionChangeTypeString.ParseIntoArray(SessionChangeTypeArray, TEXT(","), true) > 0)
1124   Перебор — for (const FString& SessionChangeType : SessionChangeTypeArray)
1126     Если (SessionChangeType == TEXT("ArbitrationPropertyChange"))
1128       Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::ArbitrationPropertyChange
1130     Иначе
1130       Если (SessionChangeType == TEXT("CustomPropertyChange"))
1132         Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::CustomPropertyChange
1134       Иначе
1134         Если (SessionChangeType == TEXT("HostDeviceTokenChange"))
1136           Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::HostDeviceTokenChange
1138         Иначе
1138           Если (SessionChangeType == TEXT("InitializationStateChange"))
1140             Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::InitializationStateChange
1142           Иначе
1142             Если (SessionChangeType == TEXT("MatchmakingStatusChange"))
1144               Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::MatchmakingStatusChange
1146             Иначе
1146               Если (SessionChangeType == TEXT("MemberCustomPropertyChange"))
1148                 Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::MemberCustomPropertyChange
1150               Иначе
1150                 Если (SessionChangeType == TEXT("MemberListChange"))
1152                   Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::MemberListChange
1154                 Иначе
1154                   Если (SessionChangeType == TEXT("MemberStatusChange"))
1156                     Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::MemberStatusChange
1158                   Иначе
1158                     Если (SessionChangeType == TEXT("SessionJoinabilityChange"))
1160                       Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::SessionJoinabilityChange
1162                     Иначе
1162                       Если (SessionChangeType == TEXT("TournamentPropertyChange"))
1164                         Записывает в ReturnValue значение ReturnValue | XblMultiplayerSessionChangeTypes::TournamentPropertyChange
1169 Возвращает ReturnValue
```

<a id="sym-540371"></a>

## FOnlineSessionMpsdGDK::SetCurrentUserActive

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1172 · function

```
void FOnlineSessionMpsdGDK::SetCurrentUserActive(FGDKMultiplayerSessionHandle GDKSession,bool bIsActive)
```

AST · строки 1172–1180

```
1174 Если (GDKSession)
1177   Объявляет — XblMultiplayerSessionMemberStatus Status = bIsActive ? XblMultiplayerSessionMemberStatus::Active : XblMultiplayerSessionMemberStatus::Inactive;
1178   Вызывает XblMultiplayerSessionCurrentUserSetStatus(GDKSession, Status)
```

<a id="sym-540372"></a>

## GetConnectStringFromSessionInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1183 · function

```
bool GetConnectStringFromSessionInfo(const FOnlineSessionInfoMpsdGDKPtr & SessionInfo,FString & ConnectInfo,int32 PortOverride=0)
```

AST · строки 1183–1206

```
1185 Объявляет — bool bSuccess = false;
1187 Если (SessionInfo.IsValid())
1189   Объявляет — const TSharedPtr<FInternetAddr> IpAddr = SessionInfo->GetHostAddr();
1190   Если (IpAddr.IsValid() && IpAddr->IsValid())
1192     Если (PortOverride != 0)
1194       Записывает в ConnectInfo значение FString::Printf(TEXT("%s:%d"), *IpAddr->ToString(false), PortOverride)
1196     Иначе
1198       Записывает в ConnectInfo значение FString::Printf(TEXT("%s"), *IpAddr->ToString(true))
1201     Записывает в bSuccess значение true
1205 Возвращает bSuccess
```

<a id="sym-540373"></a>

## FOnlineSessionMpsdGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1208 · function

```
bool FOnlineSessionMpsdGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 1208–1257

```
1210 Объявляет — bool bSuccess = false;
1212 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1213 Если (Session.IsValid())
1215   Если (FOnlineSessionInfoMpsdGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session->SessionInfo))
1217     Если (PortType == NAME_BeaconPort)
1219       Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(Session->SessionSettings);
1220       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1222     Иначе
1222       Если (PortType == NAME_GamePort)
1224         Если (Session->SessionSettings.bIsLANMatch)
1226           Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1228         Иначе
1230           Объявляет — FOnlineSessionSetting* ConnectSetting = Session->SessionSettings.Settings.Find(SETTING_CUSTOM_JOIN_INFO);
1231           Если (ConnectSetting != nullptr)
1233             Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
1234             Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
1235             Записывает в ConnectInfo значение ConnectSetting->Data.ToString()
1236             Объявляет — int Pos = ConnectInfo.Find(KeyPtr);
1237             Записывает в ConnectInfo значение ConnectInfo.Left(Pos)
1238             Записывает в bSuccess значение !ConnectInfo.IsEmpty()
1244   Если (!bSuccess)
1246     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for session %s in GetResolvedConnectString()"), *SessionName.ToString())
1249 Иначе
1251   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown session name (%s) specified to GetResolvedConnectString()"), *SessionName.ToString())
1256 Возвращает bSuccess
```

<a id="sym-540374"></a>

## FOnlineSessionMpsdGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1259 · function

```
bool FOnlineSessionMpsdGDK::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

AST · строки 1259–1299

```
1261 Объявляет — bool bSuccess = false;
1262 Если (SearchResult.Session.SessionInfo.IsValid())
1264   Объявляет — FOnlineSessionInfoMpsdGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo);
1266   Если (PortType == NAME_BeaconPort)
1268     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(SearchResult.Session.SessionSettings);
1269     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
1271   Иначе
1271     Если (PortType == NAME_GamePort)
1273       Если (SearchResult.Session.SessionSettings.bIsLANMatch)
1275         Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
1277       Иначе
1279         Объявляет — const FOnlineSessionSetting* ConnectSetting = SearchResult.Session.SessionSettings.Settings.Find(SETTING_CUSTOM_JOIN_INFO);
1280         Если (ConnectSetting != nullptr)
1282           Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
1283           Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
1284           Записывает в ConnectInfo значение ConnectSetting->Data.ToString()
1285           Объявляет — int Pos = ConnectInfo.Find(KeyPtr);
1286           Записывает в ConnectInfo значение ConnectInfo.Left(Pos)
1287           Записывает в bSuccess значение !ConnectInfo.IsEmpty()
1293 Если (!bSuccess || ConnectInfo.IsEmpty())
1295   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info in search result to GetResolvedConnectString()"))
1298 Возвращает bSuccess
```

<a id="sym-540375"></a>

## FOnlineSessionMpsdGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1301 · function

```
FOnlineSessionSettings * FOnlineSessionMpsdGDK::GetSessionSettings(FName SessionName)
```

AST · строки 1301–1310

```
1303 Объявляет — FNamedOnlineSessionPtr MySession = GetNamedSessionPtr(SessionName);
1304 Если (!MySession.IsValid())
1306   Возвращает nullptr
1309 Возвращает &MySession->SessionSettings
```

<a id="sym-540376"></a>

## FOnlineSessionMpsdGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1312 · function

```
bool FOnlineSessionMpsdGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 1312–1317

```
1314 Объявляет — TArray<FUniqueNetIdRef> Players;
1315 Вызывает Players.Add(FUniqueNetIdGDK::Cast(PlayerId))
1316 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-540377"></a>

## FOnlineSessionMpsdGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1319 · function

```
bool FOnlineSessionMpsdGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 1319–1371

```
1321 Объявляет — bool bSuccess = false;
1322 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1323 Если (Session.IsValid())
1325   Если (Session->SessionInfo.IsValid())
1327     Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
1329       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
1331       Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
1332       Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
1334         Вызывает Session->RegisteredPlayers.Add(PlayerId)
1336       Иначе
1338         Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *Players[PlayerIdx]->ToDebugString(), *SessionName.ToString())
1340       Если (GDKSubsystem->IsLocalPlayer(*PlayerId))
1342         Объявляет — FSessionSettings* MemberSettings = Session->SessionSettings.MemberSettings.Find(PlayerId);
1343         Если (MemberSettings)
1345           Если (!MemberSettings->Find(FName("Registered")))
1347             Вызывает MemberSettings->Add(FName("Registered"), FOnlineSessionSetting(true, EOnlineDataAdvertisementType::ViaOnlineService))
1348             Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Marking Player %s as registered in session %s"), *Players[PlayerIdx]->ToDebugString(), *SessionName.ToString())
1353       Вызывает RegisterVoice(*PlayerId)
1356     Записывает в bSuccess значение true
1358   Иначе
1360     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to join for session (%s)"), *SessionName.ToString())
1363 Иначе
1365   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
1368 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterPlayers_Delegate)
1369 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
1370 Возвращает bSuccess
```

<a id="sym-540378"></a>

## FOnlineSessionMpsdGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1373 · function

```
bool FOnlineSessionMpsdGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 1373–1378

```
1375 Объявляет — TArray<FUniqueNetIdRef> Players;
1376 Вызывает Players.Add(FUniqueNetIdGDK::Cast(PlayerId))
1377 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-540379"></a>

## FOnlineSessionMpsdGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1380 · function

```
bool FOnlineSessionMpsdGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 1380–1425

```
1382 Объявляет — bool bSuccess = false;
1384 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1385 Если (Session.IsValid())
1387   Если (Session->SessionInfo.IsValid())
1389     Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
1391       Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
1393       Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
1394       Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
1395       Если (RegistrantIndex != INDEX_NONE)
1397         Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
1398         Вызывает UnregisterVoice(*PlayerId)
1401         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterPlayers_Delegate)
1402         Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionParticipantLeftDelegates(SessionName, *PlayerId, EOnSessionParticipantLeftReason::Left)
1404       Иначе
1406         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Player %s is not part of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
1410     Записывает в bSuccess значение true
1412   Иначе
1414     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No session info to leave for session (%s)"), *SessionName.ToString())
1417 Иначе
1419   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
1422 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterPlayers_Delegate)
1423 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
1424 Возвращает bSuccess
```

<a id="sym-540380"></a>

## FOnlineSessionMpsdGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1427 · function

```
bool FOnlineSessionMpsdGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST с фрагментами · строки 1427–1529

```
1429 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("UFOnlineSessionMpsdGDK::UpdateSession %s"), *SessionName.ToString())
1430 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
1431 Если (!NamedSession.IsValid())
1433   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it does not exist"), *SessionName.ToString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
1439   Возвращает false
1442 Объявляет — EOnlineSessionState::Type SessionState = NamedSession->SessionState;
1443 Если (SessionState <= EOnlineSessionState::Creating || SessionState >= EOnlineSessionState::Destroying)
1445   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, SessionState]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it is state %s, which may not be updated"), *SessionName.ToString(), EOnlineSessionState::ToString(SessionState)); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
1451   Возвращает false
1454 Записывает в NamedSession->SessionSettings значение UpdatedSessionSettings
1456 Если (bShouldRefreshOnlineData)
1458   Объявляет — FGDKContextHandle GDKContext;
1459   Объявляет — const FUniqueNetIdPtr& HostNetId(NamedSession->OwningUserId);
1460   Если (HostNetId.IsValid())
1462     Записывает в GDKContext значение GDKSubsystem->GetGDKContext(*HostNetId)
1465   Если (!GDKContext.IsValid())
1467     Если (!bOnlyHostUpdateSession)
1469       Объявляет — const FUniqueNetIdPtr& LocalOwnerId(NamedSession->LocalOwnerId);
1470       Если (LocalOwnerId.IsValid())
1472         Записывает в GDKContext значение GDKSubsystem->GetGDKContext(*LocalOwnerId)
1477   Если (!GDKContext.IsValid())
1479     Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
1484     Возвращает false
1487   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKUpdateSession>(GDKSubsystem, GDKContext, SessionName, UpdatedSessionSettings, MAX_RETRIES)
1488   Возвращает true
1490 Иначе
1492   Объявляет — int32 NumPendingUpdates = 0;
1493   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
1494   Если (GDKInfo.IsValid())
1496     Если (FGDKMultiplayerSessionHandle Session = GDKInfo->GetGDKMultiplayerSession())
1498       Объявляет — const XblMultiplayerSessionMember* SessionMembers = nullptr;
1499       Объявляет — uint64 NumSessionMembers = 0;
1500       Объявляет — HRESULT Result = XblMultiplayerSessionMembers(Session, &SessionMembers, &NumSessionMembers);
1501       Если (SUCCEEDED(Result))
1503         Цикл — for (uint32 i=0;i< NumSessionMembers;++i)
1505           Объявляет — const XblMultiplayerSessionMember& Member = SessionMembers[i];
1506           Если (FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*FUniqueNetIdGDK::Create(Member.Xuid)))
1508             Объявляет — constexpr const int32 MaxRetryCount = 10;
1509             Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKUpdateSessionMember>(GDKSubsystem, GDKContext, SessionName, Session, MaxRetryCount)
1510             Операция — ++NumPendingUpdates
1517   Если (NumPendingUpdates == 0)
1519     Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false); })
1524     Возвращает false
1527   Возвращает true
```

<a id="sym-540381"></a>

## FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1434 · function

```
FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71302()
```

Лямбда AST · строки 1434–1438

```
1433 Захват лямбды — [this, SessionName]
1435 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it does not exist"), *SessionName.ToString())
1436 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate)
1437 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540382"></a>

## FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1446 · function

```
FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71402()
```

Лямбда AST · строки 1446–1450

```
1445 Захват лямбды — [this, SessionName, SessionState]
1447 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to update session %s, it is state %s, which may not be updated"), *SessionName.ToString(), EOnlineSessionState::ToString(SessionState))
1448 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate)
1449 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540383"></a>

## FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1480 · function

```
FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71502()
```

Лямбда AST · строки 1480–1483

```
1479 Захват лямбды — [this, SessionName]
1481 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate)
1482 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540384"></a>

## FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1520 · function

```
FOnlineSessionMpsdGDK::UpdateSession::__anon191b10c71602()
```

Лямбда AST · строки 1520–1523

```
1519 Захват лямбды — [this, SessionName]
1521 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UpdateSession_Delegate)
1522 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnUpdateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-540385"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromGDKSessionJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1531 · function

```
void FOnlineSessionMpsdGDK::ReadSettingsFromGDKSessionJson(FGDKMultiplayerSessionHandle GDKSession,FOnlineSession & Session,FGDKContextHandle GDKContext)
```

AST · строки 1531–1554

```
1533 Объявляет — FSessionSettings NewSettings;
1534 Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
1535 Если (ensure(SessionProperties))
1537   Объявляет — FString PropertiesJson = UTF8_TO_TCHAR(SessionProperties->SessionCustomPropertiesJson);
1538   Вызывает ReadSettingsFromJson(PropertiesJson, Session, NewSettings, GDKContext)
1540   Вызывает UpdateMatchMembersJson(NewSettings, GDKSession)
1543   Записывает в Session.SessionSettings.Settings значение MoveTemp(NewSettings)
1545   Вызывает UpdateMatchMembers(Session.SessionSettings, GDKSession)
1547   Объявляет — TOptional<FName> SessionName = GetNamedSessionNameForGDKSessionHandle(GDKSession);
1548   Если (SessionName.IsSet())
1550     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_ReadSettingsFromGDKSessionJson_Delegate)
1551     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionSettingsUpdatedDelegates(SessionName.GetValue(), Session.SessionSettings)
```

<a id="sym-540386"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromGDKSearchHandleJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1556 · function

```
void FOnlineSessionMpsdGDK::ReadSettingsFromGDKSearchHandleJson(FGDKMultiplayerSearchHandle SearchHandle,FOnlineSession & Session,FGDKContextHandle GDKContext)
```

AST · строки 1556–1570

```
1558 Объявляет — FSessionSettings NewSettings;
1559 Объявляет — const char* SessionCustomPropertiesJson = nullptr;
1560 Объявляет — HRESULT Result = XblMultiplayerSearchHandleGetCustomSessionPropertiesJson(SearchHandle, &SessionCustomPropertiesJson);
1561 Если (SUCCEEDED(Result))
1563   Объявляет — FString PropertiesJson = UTF8_TO_TCHAR(SessionCustomPropertiesJson);
1564   Вызывает ReadSettingsFromJson(PropertiesJson, Session, NewSettings, GDKContext)
1566   Записывает в Session.SessionSettings.Settings значение MoveTemp(NewSettings)
1568 Вызывает UE_CLOG_ONLINE_SESSION(FAILED(Result), Warning, TEXT("Failed to get session Properties from search handle. result = (0x%0.8X)"), Result)
```

<a id="sym-540387"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1572 · function

```
void FOnlineSessionMpsdGDK::ReadSettingsFromJson(FString & Json,FOnlineSession & Session,FSessionSettings & NewSettings,FGDKContextHandle GDKContext)
```

AST с фрагментами · строки 1572–1649

```
1576 Перебор — for (const FOnlineKeyValuePairs<FName, FOnlineSessionSetting>::ElementType& Pair : Session.SessionSettings.Settings)
1578   Объявляет — const FName SettingName = Pair.Key;
1579   Объявляет — const FOnlineSessionSetting& SettingValue = Pair.Value;
1581   Если (SettingValue.AdvertisementType < EOnlineDataAdvertisementType::ViaOnlineService)
1583     Вызывает NewSettings.Add(SettingName, SettingValue)
1587 Объявляет — TSharedPtr< FJsonObject > JObj;
1588 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(Json);
1590 Если (FJsonSerializer::Deserialize(Reader, JObj) && JObj.IsValid())
1592   Перебор — for (const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::ElementType& Pair : JObj->Values)
1594     Объявляет — const FJsonObject::FStringType& JSettingName(Pair.Key);
1595     Объявляет — const TSharedPtr<FJsonValue>& JSettingValue = Pair.Value;
1597     Объявляет — FOnlineSessionSetting NewSetting;
1600     Выбор ветви — switch (JSettingValue->Type)
1602       Ветка EJson::Array
1603       Ветка EJson::Object
1604       Ветка EJson::String
1605         Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsString(), EOnlineDataAdvertisementType::ViaOnlineService)
1606         Выходит из ближайшего цикла или switch — break;
1608       Ветка EJson::Number
1609         Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsNumber(), EOnlineDataAdvertisementType::ViaOnlineService)
1610         Выходит из ближайшего цикла или switch — break;
1612       Ветка EJson::Boolean
1613         Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsBool(), EOnlineDataAdvertisementType::ViaOnlineService)
1614         Выходит из ближайшего цикла или switch — break;
1616       Ветка default
1616         Переходит к следующей итерации — continue;
1619     Если (JSettingName == TEXT("HostGDKUserName"))
1621       Записывает в Session.OwningUserName значение JSettingValue->AsString()
1623     Иначе
1623       Если (JSettingName == TEXT("_flags") && NewSetting.Data.GetType() == EOnlineKeyValuePairDataType::String)
1625         Объявляет — FString SessionSettingsFlagsValue;
1626         Вызывает NewSetting.Data.GetValue(SessionSettingsFlagsValue)
1628         Объявляет — int16 SessionSettingsFlags = 0;
1629         Вызывает LexFromString(SessionSettingsFlags, *SessionSettingsFlagsValue)
1631         Объявляет — int32 BitShift = 0;
1632         Записывает в Session.SessionSettings.bShouldAdvertise значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1633         Записывает в Session.SessionSettings.bAllowJoinInProgress значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1634         Записывает в Session.SessionSettings.bIsLANMatch значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1635         Записывает в Session.SessionSettings.bIsDedicated значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1636         Записывает в Session.SessionSettings.bUsesStats значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1637         Записывает в Session.SessionSettings.bAllowInvites значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1638         Записывает в Session.SessionSettings.bUsesPresence значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1639         Записывает в Session.SessionSettings.bAllowJoinViaPresence значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1640         Записывает в Session.SessionSettings.bAllowJoinViaPresenceFriendsOnly значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1641         Записывает в Session.SessionSettings.bAntiCheatProtected значение (SessionSettingsFlags & (1 << BitShift++)) ? true : false
1643       Иначе
1645         Вызывает NewSettings.Add(FName(JSettingName), NewSetting)
```

<a id="sym-540388"></a>

## FOnlineSessionMpsdGDK::ExtractJsonMemberSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1651 · function

```
void FOnlineSessionMpsdGDK::ExtractJsonMemberSettings(FGDKMultiplayerSessionHandle GDKSession,FString & OutJsonString)
```

AST · строки 1651–1679

```
1653 Объявляет — bool NeedComma = false;
1658 Записывает в OutJsonString значение FString(TEXT("{\"Members\":["))
1660 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
1661 Объявляет — uint64 NumMembers = 0;
1662 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers);
1663 Если (SUCCEEDED(Result))
1665   Цикл — for (uint32 i = 0; i<NumMembers; ++i)
1667     Объявляет — const XblMultiplayerSessionMember& Member = Members[i];
1668     Обновляет OutJsonString операцией += с FString::Printf(TEXT("%s{\"xuid\":\"%lld\", \"constants\":%s, \"properties\":%s}"), NeedComma ? TEXT(",") : TEXT(""), Member.Xuid, UTF8_TO_TCHAR(Member.CustomConstantsJson), UTF8_TO_TCHAR(Member.CustomPropertiesJson))
1674     Записывает в NeedComma значение true
1678 Обновляет OutJsonString операцией += с FString(TEXT("]}"))
```

<a id="sym-540389"></a>

## FOnlineSessionMpsdGDK::UpdateMatchMembersJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1681 · function

```
void FOnlineSessionMpsdGDK::UpdateMatchMembersJson(FSessionSettings & UpdatedSettings,FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 1681–1688

```
1683 Объявляет — FString MemberSessionJson;
1685 Вызывает ExtractJsonMemberSettings(GDKSession, MemberSessionJson)
1686 Вызывает UpdatedSettings.Remove(SETTING_MATCH_MEMBERS_JSON)
1687 Вызывает UpdatedSettings.Add(SETTING_MATCH_MEMBERS_JSON, FOnlineSessionSetting(MemberSessionJson, EOnlineDataAdvertisementType::DontAdvertise))
```

<a id="sym-540390"></a>

## FOnlineSessionMpsdGDK::UpdateMatchMembers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1690 · function

```
void FOnlineSessionMpsdGDK::UpdateMatchMembers(FOnlineSessionSettings & UpdatedSettings,FGDKMultiplayerSessionHandle GDKSession)
```

AST с фрагментами · строки 1690–1755

```
1692 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
1693 Объявляет — uint64 NumMembers = 0;
1694 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers);
1696 Если (SUCCEEDED(Result))
1698   Цикл — for (uint32 i = 0; i < NumMembers; ++i)
1700     Объявляет — const XblMultiplayerSessionMember& Member = Members[i];
1701     Объявляет — TSharedPtr< FJsonObject > JsonObject;
1702     Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(Member.CustomPropertiesJson);
1703     Объявляет — FString Registered = FString(TEXT("Registered"));
1704     Если (FJsonSerializer::Deserialize(Reader, JsonObject))
1706       Объявляет — FSessionSettings * MemberSettings = UpdatedSettings.MemberSettings.Find(FUniqueNetIdGDK::Create(Member.Xuid));
1707       Если (!MemberSettings)
1709         Записывает в MemberSettings значение &UpdatedSettings.MemberSettings.Add(FUniqueNetIdGDK::Create(Member.Xuid), FSessionSettings())
1712       Цикл — for (FSessionSettings::TIterator It = MemberSettings->CreateIterator(); It; ++It)
1715         Если (It.Value().AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1717           Если (It.Key().ToString() != Registered)
1719             Вызывает It.RemoveCurrent()
1724       Перебор — for (const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::ElementType& Pair : JsonObject->Values)
1726         Объявляет — const FJsonObject::FStringType& JSettingName(Pair.Key);
1727         Объявляет — const TSharedPtr<FJsonValue>& JSettingValue = Pair.Value;
1729         Объявляет — FOnlineSessionSetting NewSetting;
1732         Выбор ветви — switch (JSettingValue->Type)
1734           Ветка EJson::Array
1735           Ветка EJson::Object
1736           Ветка EJson::String
1737             Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsString(), EOnlineDataAdvertisementType::ViaOnlineService)
1738             Выходит из ближайшего цикла или switch — break;
1740           Ветка EJson::Number
1741             Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsNumber(), EOnlineDataAdvertisementType::ViaOnlineService)
1742             Выходит из ближайшего цикла или switch — break;
1744           Ветка EJson::Boolean
1745             Записывает в NewSetting значение FOnlineSessionSetting(JSettingValue->AsBool(), EOnlineDataAdvertisementType::ViaOnlineService)
1746             Выходит из ближайшего цикла или switch — break;
1748           Ветка default
1748             Переходит к следующей итерации — continue;
1750         Вызывает MemberSettings->Add(FName(JSettingName), NewSetting)
```

<a id="sym-540391"></a>

## IsSessionSettingsValueDifferent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1758 · function

```
bool IsSessionSettingsValueDifferent(const FString & SettingName,const FString & NewSettingValue,TSharedPtr<FJsonObject> CurrentSessionSettingsJson)
```

AST · строки 1758–1794

```
1760 Объявляет — FString OldSettingValue;
1761 Если (CurrentSessionSettingsJson.IsValid() && CurrentSessionSettingsJson->TryGetStringField(SettingName, OldSettingValue))
1763   Если (OldSettingValue != NewSettingValue)
1765     Если (NewSettingValue.IsEmpty())
1767       Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("  Removing existing setting.  Name=[%s] OldValue=[%s]"), *SettingName, *OldSettingValue)
1769     Иначе
1771       Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("  Updating setting value.  Name=[%s] OldValue=[%s] NewValue=[%s]"), *SettingName, *OldSettingValue, *NewSettingValue)
1773     Возвращает true
1775   Иначе
1777     Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("  Ignoring same setting value.  Name=[%s] Value=[%s]"), *SettingName, *OldSettingValue)
1778     Возвращает false
1781 Иначе
1783   Если (!NewSettingValue.IsEmpty())
1785     Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("  Adding new setting.  Name=[%s] Value=[%s]"), *SettingName, *NewSettingValue)
1786     Возвращает true
1788   Иначе
1790     Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("  Ignoring empty non-existent setting.  Name=[%s]"), *SettingName)
1791     Возвращает false
```

<a id="sym-540392"></a>

## FOnlineSessionMpsdGDK::WriteSettingsToGDKJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1796 · function

```
bool FOnlineSessionMpsdGDK::WriteSettingsToGDKJson(const FOnlineSessionSettings & SessionSettings,FGDKMultiplayerSessionHandle GDKSession,FGDKUserHandle HostUser,FOnlineSubsystemGDK * GDKSubsystem)
```

AST · строки 1796–1951

```
1798 Объявляет — bool bHasChanged = false;
1800 Объявляет — TSharedPtr<FJsonObject> CurrentSessionSettingsJson;
1803 Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
1804 Если (!SessionProperties)
1806   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("WriteSettingsToGDKJson: Cannot get session properties."))
1807   Возвращает false
1810 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(FString(UTF8_TO_TCHAR(SessionProperties->SessionCustomPropertiesJson)));
1811 Вызывает FJsonSerializer::Deserialize(JsonReader, CurrentSessionSettingsJson)
1813 Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("Applying session settings onto GDK Session object"))
1817 Объявляет — int32 BitShift = 0;
1818 Объявляет — int32 SessionSettingsFlags = 0;
1819 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bShouldAdvertise) << BitShift++
1820 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bAllowJoinInProgress) << BitShift++
1821 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bIsLANMatch) << BitShift++
1822 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bIsDedicated) << BitShift++
1823 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bUsesStats) << BitShift++
1824 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bAllowInvites) << BitShift++
1825 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bUsesPresence) << BitShift++
1826 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bAllowJoinViaPresence) << BitShift++
1827 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bAllowJoinViaPresenceFriendsOnly) << BitShift++
1828 Обновляет SessionSettingsFlags операцией |= с ((int32)SessionSettings.bAntiCheatProtected) << BitShift++
1830 Объявляет — const FString NewFlagsValue(FString::FromInt(SessionSettingsFlags));
1831 Если (IsSessionSettingsValueDifferent(TEXT("_flags"), NewFlagsValue, CurrentSessionSettingsJson))
1833   Объявляет — FString SessionSettingsFlagsName(TEXT("_flags"));
1835   Объявляет — FString SessionSettingsFlagsValue = FString::Printf(TEXT("\"%d\""), SessionSettingsFlags);
1837   Вызывает XblMultiplayerSessionSetCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*SessionSettingsFlagsName), TCHAR_TO_UTF8(*SessionSettingsFlagsValue))
1838   Записывает в bHasChanged значение true
1843 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings.Settings); It; ++It)
1845   Объявляет — const FName& SettingName = It.Key();
1846   Объявляет — const FOnlineSessionSetting& SettingValue = It.Value();
1849   Если (SettingValue.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1851     Объявляет — const FString SettingNameString = SettingName.ToString();
1852     Объявляет — const FString SettingValueString = SettingValue.Data.ToString();
1854     Если (IsSessionSettingsValueDifferent(SettingNameString, SettingValueString, CurrentSessionSettingsJson))
1856       Если (SettingValueString.IsEmpty())
1858         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("WriteSettingsToGDKJson: %s: <Empty>."), *SettingNameString)
1859         Вызывает XblMultiplayerSessionDeleteCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*SettingNameString))
1861       Иначе
1863         Объявляет — FString SettingValueStringJson = (SettingValue.Data.GetType() == EOnlineKeyValuePairDataType::String) ? FString::Printf(TEXT("\"%s\""), *SettingValueString) : *SettingValueString;
1865         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("WriteSettingsToGDKJson: %s: %s."), *SettingNameString, *SettingValueStringJson)
1866         Вызывает XblMultiplayerSessionSetCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*SettingNameString), TCHAR_TO_UTF8(*SettingValueStringJson))
1869       Записывает в bHasChanged значение true
1875 Объявляет — const XblMultiplayerSessionMember* Member = XblMultiplayerSessionCurrentUser(GDKSession);
1876 Если (Member!=nullptr)
1878   Объявляет — TSharedPtr< FJsonObject > JsonObject;
1879   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(Member->CustomPropertiesJson);
1880   Вызывает FJsonSerializer::Deserialize(Reader, JsonObject)
1881   Объявляет — const FSessionSettings * MemberSettings = SessionSettings.MemberSettings.Find(FUniqueNetIdGDK::Create(Member->Xuid));
1882   Если (MemberSettings)
1884     Цикл — for (FSessionSettings::TConstIterator It(*MemberSettings); It; ++It)
1886       Объявляет — const FName& SettingName = It.Key();
1887       Объявляет — const FOnlineSessionSetting& SettingValue = It.Value();
1890       Если (SettingValue.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1892         Объявляет — const FString SettingNameString = SettingName.ToString();
1893         Объявляет — const FString SettingValueString = SettingValue.Data.ToString();
1896         Если (SettingValueString.IsEmpty())
1898           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("WriteSettingsToGDKJson: %s: <Empty>."), *SettingNameString)
1899           Вызывает XblMultiplayerSessionCurrentUserDeleteCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*SettingNameString))
1901         Иначе
1903           Объявляет — FString SettingValueStringJson = (SettingValue.Data.GetType() == EOnlineKeyValuePairDataType::String) ? FString::Printf(TEXT("\"%s\""), *SettingValueString) : *SettingValueString;
1904           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("WriteSettingsToGDKJson: %s: %s."), *SettingNameString, *SettingValueStringJson)
1905           Вызывает XblMultiplayerSessionCurrentUserSetCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*SettingNameString), TCHAR_TO_UTF8(*SettingValueStringJson))
1908         Записывает в bHasChanged значение true
1917 Если (HostUser.IsValid())
1919   Объявляет — uint64 GDKUserId = 0;
1920   Объявляет — HRESULT Res = XUserGetId(HostUser, &GDKUserId);
1921   Вызывает UE_CLOG_ONLINE_SESSION(FAILED(Res), Warning, TEXT("Failed to get host user ID when hosting session. result = (0x%0.8X)"),Res)
1923   Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("Finished applying session stats. %d"), Res)
1924   Объявляет — const FString HostStatName(TEXT("HostGDKUserId"));
1925   Объявляет — const FString GDKUserIdString(FString::Printf(TEXT("\"%llu\""), GDKUserId));
1926   Если (IsSessionSettingsValueDifferent(HostStatName, GDKUserIdString, CurrentSessionSettingsJson))
1928     Вызывает XblMultiplayerSessionSetCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*HostStatName), TCHAR_TO_UTF8(*GDKUserIdString))
1929     Записывает в bHasChanged значение true
1932   Объявляет — const FString HostUserName(TEXT("HostGDKUserName"));
1933   Объявляет — const FOnlineIdentityGDKPtr GDKIdentity = GDKSubsystem->GetIdentityGDK();
1934   Объявляет — const FString Gamertag = GDKIdentity->GetPlayerNickname(HostUser);
1935   Объявляет — const FString GDKUserNameString(FString::Printf(TEXT("\"%s\""), *Gamertag));
1936   Если (IsSessionSettingsValueDifferent(HostUserName, Gamertag, CurrentSessionSettingsJson))
1938     Вызывает XblMultiplayerSessionSetCustomPropertyJson(GDKSession, TCHAR_TO_UTF8(*HostUserName), TCHAR_TO_UTF8(*GDKUserNameString))
1939     Записывает в bHasChanged значение true
1945 Объявляет — const XblMultiplayerSessionRestriction SessionRestriction = GetGDKSessionRestrictionFromSettings(SessionSettings);
1946 Вызывает XblMultiplayerSessionPropertiesSetJoinRestriction(GDKSession, SessionRestriction)
1947 Вызывает XblMultiplayerSessionPropertiesSetReadRestriction(GDKSession, SessionRestriction)
1949 Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("Finished applying session stats.  bHasChanged=[%d]"), bHasChanged)
1950 Возвращает bHasChanged
```

<a id="sym-540393"></a>

## FOnlineSessionMpsdGDK::CreateSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1953 · function

```
void FOnlineSessionMpsdGDK::CreateSearchHandle(const FOnlineSessionSettings & SessionSettings,FGDKMultiplayerSessionHandle GDKSession,FGDKContextHandle GDKContext,const FOnCreateSearchHandleCompleteDelegate & Delegate)
```

AST · строки 1953–1962

```
1955 Объявляет — const XblMultiplayerSessionReference* SessionReference = XblMultiplayerSessionSessionReference(GDKSession);
1956 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKCreateSearchHandle>( GDKSubsystem, GDKContext, *SessionReference, SessionSettings, Delegate)
```

<a id="sym-540394"></a>

## FOnlineSessionMpsdGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 1964 · function

```
bool FOnlineSessionMpsdGDK::StartSession(FName SessionName)
```

AST · строки 1964–2001

```
1966 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
1967 Если (!Session.IsValid())
1969   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online game for session (%s) that hasn't been created"), *SessionName.ToString())
1971   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_StartSession_Delegate)
1972   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, false)
1973   Возвращает false
1977 Если (Session->SessionState != EOnlineSessionState::Pending && Session->SessionState != EOnlineSessionState::Ended)
1980   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
1983   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_StartSession_Delegate)
1984   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, false)
1985   Возвращает false
1989 Объявляет — FOnlineSessionInfoMpsdGDKPtr SessionInfoGDK = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session->SessionInfo);
1990 Если (SessionInfoGDK.IsValid())
1992   Вызывает SessionInfoGDK->SetRoundId(FGuid::NewGuid())
1996 Записывает в Session->SessionState значение EOnlineSessionState::InProgress
1998 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_StartSession_Delegate)
1999 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnStartSessionCompleteDelegates(SessionName, true)
2000 Возвращает true
```

<a id="sym-540395"></a>

## FOnlineSessionMpsdGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2003 · function

```
bool FOnlineSessionMpsdGDK::EndSession(FName SessionName)
```

AST · строки 2003–2029

```
2005 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
2006 Если (!Session.IsValid())
2008   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end an online game for session (%s) that hasn't been created"), *SessionName.ToString())
2010   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_EndSession_Delegate)
2011   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, false)
2012   Возвращает false
2015 Если (Session->SessionState != EOnlineSessionState::InProgress)
2017   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
2020   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_EndSession_Delegate)
2021   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, false)
2022   Возвращает false
2025 Записывает в Session->SessionState значение EOnlineSessionState::Ended
2026 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_EndSession_Delegate)
2027 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnEndSessionCompleteDelegates(SessionName, true)
2028 Возвращает true
```

<a id="sym-540396"></a>

## FOnlineSessionMpsdGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2031 · function

```
bool FOnlineSessionMpsdGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 2031–2132

```
2033 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Attempting to destroy session %s"), *SessionName.ToString())
2038 Объявляет — FNamedOnlineSessionPtr Session = GetNamedSessionPtr(SessionName);
2039 Если (!Session.IsValid())
2041   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't destroy a null online session (%s)"), *SessionName.ToString())
2042   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_NamedSessionInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, false); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_NamedSessionInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false); } })
2053   Возвращает false
2056 Если (Session->SessionState == EOnlineSessionState::Destroying)
2059   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Already in process of destroying session (%s)"), *SessionName.ToString())
2060   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionStateDestroying_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, false); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionStateDestroying_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false); } })
2071   Возвращает false
2074 Записывает в Session->SessionState значение EOnlineSessionState::Destroying
2076 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session->SessionInfo);
2077 Если (!GDKSessionInfo.IsValid())
2079   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Destroying an online session (%s) will null GDK info. No writes to the MPSD will occur."), *SessionName.ToString())
2080   Вызывает RemoveNamedSession(SessionName)
2081   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionInfoInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, true); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionInfoInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true); } })
2092   Возвращает false
2095 Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKSessionInfo->GetGDKMultiplayerSession();
2096 Если (!GDKSession)
2098   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Destroying a session with a null GDK MultiplayerSession (%s)"), *SessionName.ToString())
2099   Вызывает RemoveNamedSession(SessionName)
2100   Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, CompletionDelegate]() { { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_CompletionDelegate); CompletionDelegate.ExecuteIfBound(SessionName, true); } { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_TriggerDelegates); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true); } })
2111   Возвращает true
2114 Объявляет — FSessionMessageRouterPtr SessionRouter = GDKSubsystem->GetSessionMessageRouter();
2115 Если (SessionRouter.IsValid())
2117   Вызывает SessionRouter->ClearOnSessionChangedDelegate(OnSessionChangedDelegate, XblMultiplayerSessionSessionReference(GDKSession))
2120 Если (IsConsoleHost(GDKSession))
2122   Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->RemoveMatchmakingTicket(Session->SessionName)
2125 Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, GDKSession, CompletionDelegate] { // Start a task to Leave() the first local user found in the session. // The tasks will chain until every local user is removed. CreateDestroyTask(SessionName, GDKSession, GDKSubsystem, true, CompletionDelegate); })
2131 Возвращает true
```

<a id="sym-540397"></a>

## FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2043 · function

```
FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71702()
```

Лямбда AST · строки 2043–2052

```
2042 Захват лямбды — [this, SessionName, CompletionDelegate]
2045 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_NamedSessionInvalid_CompletionDelegate)
2046 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
2049 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_NamedSessionInvalid_TriggerDelegates)
2050 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false)
```

<a id="sym-540398"></a>

## FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2061 · function

```
FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71802()
```

Лямбда AST · строки 2061–2070

```
2060 Захват лямбды — [this, SessionName, CompletionDelegate]
2063 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionStateDestroying_CompletionDelegate)
2064 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
2067 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionStateDestroying_TriggerDelegates)
2068 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, false)
```

<a id="sym-540399"></a>

## FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2082 · function

```
FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71902()
```

Лямбда AST · строки 2082–2091

```
2081 Захват лямбды — [this, SessionName, CompletionDelegate]
2084 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionInfoInvalid_CompletionDelegate)
2085 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, true)
2088 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_SessionInfoInvalid_TriggerDelegates)
2089 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true)
```

<a id="sym-540400"></a>

## FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2101 · function

```
FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71a02()
```

Лямбда AST · строки 2101–2110

```
2100 Захват лямбды — [this, SessionName, CompletionDelegate]
2103 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_CompletionDelegate)
2104 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, true)
2107 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_DestroySession_GDKMultiplayerSessionHandleInvalid_TriggerDelegates)
2108 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnDestroySessionCompleteDelegates(SessionName, true)
```

<a id="sym-540401"></a>

## FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2126 · function

```
FOnlineSessionMpsdGDK::DestroySession::__anon191b10c71b02
```

Лямбда AST · строки 2126–2130

```
2125 Захват лямбды — [this, SessionName, GDKSession, CompletionDelegate]
2129 Вызывает CreateDestroyTask(SessionName, GDKSession, GDKSubsystem, true, CompletionDelegate)
```

<a id="sym-540402"></a>

## FOnlineSessionMpsdGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2134 · function

```
FUniqueNetIdPtr FOnlineSessionMpsdGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 2134–2142

```
2136 Объявляет — FUniqueNetIdPtr SessionId;
2137 Если (!SessionIdStr.IsEmpty())
2139   Записывает в SessionId значение FUniqueNetIdString::Create(SessionIdStr, GDK_SUBSYSTEM)
2141 Возвращает SessionId
```

<a id="sym-540403"></a>

## FOnlineSessionMpsdGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2144 · function

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::GetNamedSession(FName SessionName)
```

AST · строки 2144–2155

```
2146 Объявляет — FScopeLock ScopeLock(&SessionLock);
2147 Перебор — for (FNamedOnlineSessionRef& Session : Sessions)
2149   Если (Session->SessionName == SessionName)
2151     Возвращает &Session.Get()
2154 Возвращает nullptr
```

<a id="sym-540404"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2157 · function

```
FNamedOnlineSessionPtr FOnlineSessionMpsdGDK::GetNamedSessionPtr(FName SessionName) const
```

AST · строки 2157–2168

```
2159 Объявляет — FScopeLock ScopeLock(&SessionLock);
2160 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
2162   Если (Session->SessionName == SessionName)
2164     Возвращает Session
2167 Возвращает nullptr
```

<a id="sym-540405"></a>

## FOnlineSessionMpsdGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2170 · function

```
void FOnlineSessionMpsdGDK::RemoveNamedSession(FName SessionName)
```

AST · строки 2170–2182

```
2172 Объявляет — FScopeLock ScopeLock(&SessionLock);
2173 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
2175   Если (Sessions[SearchIndex]->SessionName == SessionName)
2177     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Removing Session %s"), *SessionName.ToString())
2178     Вызывает Sessions.RemoveAtSwap(SearchIndex)
2179     Завершает вызов без значения
```

<a id="sym-540406"></a>

## FOnlineSessionMpsdGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2184 · function

```
bool FOnlineSessionMpsdGDK::HasPresenceSession() const
```

AST · строки 2184–2196

```
2186 Объявляет — FScopeLock ScopeLock(&SessionLock);
2187 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
2189   Если (Session->SessionSettings.bUsesPresence)
2191     Возвращает true
2195 Возвращает false
```

<a id="sym-540407"></a>

## FOnlineSessionMpsdGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2198 · function

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 2198–2204

```
2200 Объявляет — FScopeLock ScopeLock(&SessionLock);
2201 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, SessionSettings);
2202 Вызывает Sessions.Emplace(NewSession)
2203 Возвращает &NewSession.Get()
```

<a id="sym-540408"></a>

## FOnlineSessionMpsdGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2206 · function

```
FNamedOnlineSessionRef FOnlineSessionMpsdGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 2206–2212

```
2208 Объявляет — FScopeLock ScopeLock(&SessionLock);
2209 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, SessionSettings);
2210 Вызывает Sessions.Emplace(NewSession)
2211 Возвращает NewSession
```

<a id="sym-540409"></a>

## FOnlineSessionMpsdGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2214 · function

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 2214–2220

```
2216 Объявляет — FScopeLock ScopeLock(&SessionLock);
2217 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, Session);
2218 Вызывает Sessions.Emplace(NewSession)
2219 Возвращает &NewSession.Get()
```

<a id="sym-540410"></a>

## FOnlineSessionMpsdGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2222 · function

```
FNamedOnlineSessionRef FOnlineSessionMpsdGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

AST · строки 2222–2228

```
2224 Объявляет — FScopeLock ScopeLock(&SessionLock);
2225 Объявляет — FNamedOnlineSessionRef NewSession = MakeShared<FNamedOnlineSession, ESPMode::ThreadSafe>(SessionName, Session);
2226 Вызывает Sessions.Emplace(NewSession)
2227 Возвращает NewSession
```

<a id="sym-540411"></a>

## FOnlineSessionMpsdGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2230 · function

```
EOnlineSessionState::Type FOnlineSessionMpsdGDK::GetSessionState(FName SessionName) const
```

AST · строки 2230–2242

```
2232 Объявляет — FScopeLock ScopeLock(&SessionLock);
2233 Перебор — for (const FNamedOnlineSessionRef& Session : Sessions)
2235   Если (Session->SessionName == SessionName)
2237     Возвращает Session->SessionState
2241 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-540412"></a>

## FOnlineSessionMpsdGDK::StartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2244 · function

```
bool FOnlineSessionMpsdGDK::StartCreateSession(const int32 UserIndex,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

AST · строки 2244–2258

```
2250 Объявляет — FNamedOnlineSessionRef Session = AddNamedSessionRef(SessionName, SessionSettings);
2251 Записывает в Session->SessionState значение EOnlineSessionState::Creating
2252 Записывает в Session->bHosting значение true
2253 Записывает в Session->LocalOwnerId значение FUniqueNetIdGDK::Create(0)
2255 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(UserIndex);
2257 Возвращает InternalStartCreateSession(GDKContext, SessionSettings, Keyword, SessionTemplateName, SessionName, Delegate)
```

<a id="sym-540413"></a>

## FOnlineSessionMpsdGDK::StartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2260 · function

```
bool FOnlineSessionMpsdGDK::StartCreateSession(const FUniqueNetId & UserId,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

AST · строки 2260–2276

```
2265 Объявляет — FUniqueNetIdGDKRef HostGDKId = FUniqueNetIdGDK::Cast(UserId);
2268 Объявляет — FNamedOnlineSessionRef Session = AddNamedSessionRef(SessionName, SessionSettings);
2269 Записывает в Session->SessionState значение EOnlineSessionState::Creating
2270 Записывает в Session->bHosting значение true
2271 Записывает в Session->LocalOwnerId значение HostGDKId
2273 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(UserId);
2275 Возвращает InternalStartCreateSession(GDKContext, SessionSettings, Keyword, SessionTemplateName, SessionName, Delegate)
```

<a id="sym-540414"></a>

## FOnlineSessionMpsdGDK::InternalStartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2278 · function

```
bool FOnlineSessionMpsdGDK::InternalStartCreateSession(FGDKContextHandle GDKContext,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

AST · строки 2278–2434

```
2283 Если (!GDKContext)
2285   Возвращает false
2288 Вызывает GDKSubsystem->EnableSessionEventHandlers(GDKContext)
2290 Объявляет — uint64 GDKUserId;
2291 Если (FAILED(XblContextGetXboxUserId(GDKContext, &GDKUserId)))
2293   Возвращает false
2296 Объявляет — FString SessionId = FGuid::NewGuid().ToString();
2299 Объявляет — FString TemplateNameString;
2300 Объявляет — const FOnlineSessionSetting* TemplateNameSetting = SessionSettings.Settings.Find(SETTING_SESSION_TEMPLATE_NAME);
2301 Если (TemplateNameSetting)
2303   Вызывает TemplateNameSetting->Data.GetValue(TemplateNameString)
2306 Объявляет — const ANSICHAR* Scid = nullptr;
2306 Операция — ;
2307 Вызывает XblGetScid(&Scid)
2309 Объявляет — XblMultiplayerSessionReference SessionRef = XblMultiplayerSessionReferenceCreate(Scid, TCHAR_TO_UTF8(*SessionTemplateName), TCHAR_TO_UTF8(*SessionId));
2311 Объявляет — TArray<uint64> InitiatorGDKUserIds;
2312 Вызывает InitiatorGDKUserIds.Add(GDKUserId)
2315 Объявляет — FString CustomConstantsJson(TEXT("{}"));
2316 Объявляет — const FOnlineSessionSetting* CustomJsonSetting = SessionSettings.Settings.Find(SETTING_CUSTOM);
2317 Если (CustomJsonSetting)
2319   Объявляет — FString CustomJsonStr;
2320   Вызывает CustomJsonSetting->Data.GetValue(CustomJsonStr)
2322   Объявляет — FString ReaderJsonStr(CustomJsonStr);
2323   Объявляет — TSharedPtr< FJsonObject > JsonObject;
2324   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(MoveTemp(ReaderJsonStr));
2325   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
2327     Записывает в CustomConstantsJson значение CustomJsonStr
2329   Иначе
2331     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpsdGDK::InternalStartCreateSession] Custom Json FString set as SETTING_CUSTOM was not valid Json [%s]"), *CustomJsonStr)
2335 Объявляет — XblMultiplayerSessionInitArgs InitArgs;
2336 Вызывает FMemory::Memzero(&InitArgs, sizeof(InitArgs))
2337 Записывает в InitArgs.MaxMembersInSession значение 0
2338 Записывает в InitArgs.Visibility значение XblMultiplayerSessionVisibility::Open
2339 Записывает в InitArgs.InitiatorXuids значение InitiatorGDKUserIds.GetData()
2340 Записывает в InitArgs.InitiatorXuidsCount значение InitiatorGDKUserIds.Num()
2341 Объявляет — const FTCHARToUTF8 CustomConstsJsonStr(*CustomConstantsJson);
2342 Записывает в InitArgs.CustomJson значение CustomConstsJsonStr.Get()
2344 Объявляет — FGDKMultiplayerSessionHandle GDKSession = FGDKMultiplayerSessionHandle(XblMultiplayerSessionCreateHandle(GDKUserId, &SessionRef, &InitArgs));
2347 Объявляет — TArray<const ANSICHAR*> Keywords;
2348 Объявляет — TArray<TArray<ANSICHAR>> KeywordBuff;
2349 Если (!Keyword.IsEmpty())
2351   Объявляет — TArray<ANSICHAR>& AnsicharBuff = KeywordBuff.AddDefaulted_GetRef();
2352   Объявляет — const FTCHARToUTF8 TempAnsiKeyword(*Keyword);
2353   Вызывает AnsicharBuff.Append(TempAnsiKeyword.Get(), FCStringAnsi::Strlen(TempAnsiKeyword.Get()) + 1)
2354   Вызывает Keywords.Add(AnsicharBuff.GetData())
2357 Вызывает XblMultiplayerSessionPropertiesSetKeywords(GDKSession, Keywords.GetData(), Keywords.Num())
2359 Объявляет — FString PlayerCustomConstantBlob;
2360 Объявляет — FString Key = FString::Printf(TEXT("%s%llu"), SETTING_SESSION_MEMBER_CONSTANT_CUSTOM_JSON_XUID_PREFIX, GDKUserId);
2362 Объявляет — const FOnlineSessionSetting* CurrentPlayerConstantCustomJsonSetting = SessionSettings.Settings.Find(FName(*Key));
2363 Если (CurrentPlayerConstantCustomJsonSetting)
2365   Вызывает CurrentPlayerConstantCustomJsonSetting->Data.GetValue(PlayerCustomConstantBlob)
2369 Если (PlayerCustomConstantBlob.IsEmpty())
2371   Вызывает XblMultiplayerSessionJoin(GDKSession, nullptr, true, true)
2373 Иначе
2375   Вызывает XblMultiplayerSessionJoin(GDKSession, TCHAR_TO_UTF8(*PlayerCustomConstantBlob), true, true)
2379 Объявляет — HRESULT Result = XblMultiplayerSessionSetSessionChangeSubscription(GDKSession, GetSubscriptionType(SessionSettings));
2380 Если (Result != S_OK)
2382   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Could not Subscribe to session (0x%0.8X)."), Result)
2390 Вызывает GDKSubsystem->RefreshNetworkConnectivityLevel()
2392 Объявляет — bool BindAll = false;
2393 Объявляет — TSharedRef<FInternetAddr> LocalIp = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, BindAll);
2394 Ветка препроцессора — #if WITH_ENGINE
2395   Вызывает LocalIp->SetPort(FURL::UrlConfig.DefaultPort)
2396   Ветка препроцессора — #else
2397     Объявляет — FString Port;
2399     Если (FParse::Value(FCommandLine::Get(),TEXT("Port="),Port) == false)
2401       Записывает в Port значение GConfig->GetStr( TEXT("URL"), TEXT("Port"), GEngineIni )
2404     Вызывает LocalIp->SetPort(FCString::Atoi( *Port ))
2406 Если (LocalIp->IsValid())
2408   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Attempting to set secure device address for current user: address: %s."), *LocalIp->ToString(true))
2409   Записывает в Result значение XblMultiplayerSessionCurrentUserSetSecureDeviceAddressBase64(GDKSession, TCHAR_TO_UTF8(*FBase64::Encode(LocalIp->ToString(true))))
2410   Если (Result != S_OK)
2412     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Could not set secure device address for current user: address: %s (0x%0.8X)."), *LocalIp->ToString(true), Result)
2417 Объявляет — FGDKUserHandle GDKUser;
2418 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
2420 Вызывает WriteSettingsToGDKJson(SessionSettings, GDKSession, GDKUser, GDKSubsystem)
2422 Объявляет — bool bCreateActivity = AreInvitesAndJoinViaPresenceAllowed(SessionSettings);
2423 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKCreateSession>( GDKSubsystem, GDKContext, FUniqueNetIdGDK::Create(GDKUserId), SessionName, GDKSession, true, bCreateActivity, Delegate)
2433 Возвращает true
```

<a id="sym-540415"></a>

## FOnlineSessionMpsdGDK::DetermineSessionHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2436 · function

```
void FOnlineSessionMpsdGDK::DetermineSessionHost(FName SessionName,FGDKMultiplayerSessionHandle GDKSession)
```

AST с фрагментами · строки 2436–2466

```
2438 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
2439 Если (!NamedSession.IsValid())
2441   Завершает вызов без значения
2444 Объявляет — bool bHosting = NamedSession->bHosting;
2445 Объявляет — int32 HostingPlayerNum = NamedSession->HostingPlayerNum;
2447 Объявляет — const XblMultiplayerSessionMember* SessionMember = GetGDKSessionHost(GDKSession);
2448 Если (!SessionMember)
2450   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Host not currently set, unable to update host/owner session information"))
2451   Завершает вызов без значения
2454 Объявляет — const FUniqueNetIdRef HostNetId = FUniqueNetIdGDK::Create(SessionMember->Xuid);
2455 Если (SessionMember->IsCurrentUser)
2457   Записывает в bHosting значение true
2458   Записывает в HostingPlayerNum значение GetHostingPlayerNum(*HostNetId)
2461 Записывает в NamedSession->OwningUserId значение HostNetId
2462 Записывает в NamedSession->bHosting значение bHosting
2463 Записывает в NamedSession->HostingPlayerNum значение HostingPlayerNum
2465 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Picking %" UINT64_FMT " as host for session"), SessionMember->Xuid)
```

<a id="sym-540416"></a>

## FOnlineSessionMpsdGDK::GetMemberFromDeviceToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2468 · function

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetMemberFromDeviceToken(FGDKMultiplayerSessionHandle GDKSession,const FString & DeviceToken)
```

AST · строки 2468–2486

```
2470 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
2471 Объявляет — uint64 NumMembers = 0;
2472 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers);
2473 Если (SUCCEEDED(Result))
2475   Цикл — for (uint64 i = 0; i< NumMembers; ++i)
2477     Объявляет — const XblMultiplayerSessionMember& Member = Members[i];
2478     Если (FCString::Stricmp(UTF8_TO_TCHAR(Member.DeviceToken.Value), *DeviceToken) == 0)
2480       Возвращает &Member
2485 Возвращает nullptr
```

<a id="sym-540417"></a>

## FOnlineSessionMpsdGDK::RegisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2488 · function

```
void FOnlineSessionMpsdGDK::RegisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 2488–2507

```
2490 Ветка препроцессора — #if WITH_ENGINE
2491   Объявляет — IOnlineVoicePtr VoiceInt = GDKSubsystem->GetVoiceInterface();
2493   Если (VoiceInt.IsValid())
2495     Если (!GDKSubsystem->IsLocalPlayer(PlayerId))
2497       Вызывает VoiceInt->RegisterRemoteTalker(PlayerId)
2499     Иначе
2501       Объявляет — int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(PlayerId);
2503       Вызывает VoiceInt->RegisterLocalTalker(LocalUserNum)
```

<a id="sym-540418"></a>

## FOnlineSessionMpsdGDK::UnregisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2509 · function

```
void FOnlineSessionMpsdGDK::UnregisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 2509–2527

```
2511 Ветка препроцессора — #if WITH_ENGINE
2512   Объявляет — IOnlineVoicePtr VoiceInt = GDKSubsystem->GetVoiceInterface();
2514   Если (VoiceInt.IsValid())
2516     Если (!GDKSubsystem->IsLocalPlayer(PlayerId))
2518       Вызывает VoiceInt->UnregisterRemoteTalker(PlayerId)
2520     Иначе
2522       Объявляет — const int32 LocalUserNum = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(PlayerId);
2523       Вызывает VoiceInt->UnregisterLocalTalker(LocalUserNum)
```

<a id="sym-540419"></a>

## FOnlineSessionMpsdGDK::GetLocalBase64Addr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2529 · function

```
FString FOnlineSessionMpsdGDK::GetLocalBase64Addr()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2529–2532

```
2531 Возвращает FString()
```

<a id="sym-540420"></a>

## FOnlineSessionMpsdGDK::GetMemberArray

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2534 · function

```
const TSharedRef<TArray<XblMultiplayerSessionMember>> FOnlineSessionMpsdGDK::GetMemberArray(FGDKMultiplayerSessionHandle Session)
```

AST · строки 2534–2545

```
2536 Объявляет — TSharedRef<TArray<XblMultiplayerSessionMember>> MemberArray = MakeShared<TArray<XblMultiplayerSessionMember>>();
2537 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
2538 Объявляет — uint64 NumMembers = 0;
2539 Вызывает XblMultiplayerSessionMembers(Session, &Members, &NumMembers)
2540 Если (NumMembers > 0)
2542   Вызывает MemberArray->Append(Members, NumMembers)
2544 Возвращает MemberArray
```

<a id="sym-540421"></a>

## FOnlineSessionMpsdGDK::GetGDKSessionHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2547 · function

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetGDKSessionHost(FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 2547–2579

```
2549 Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
2550 Если (!SessionProperties)
2552   Возвращает nullptr
2556 Объявляет — FString HostToken = UTF8_TO_TCHAR(SessionProperties->HostDeviceToken.Value);
2562 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
2563 Объявляет — uint64 NumMembers = 0;
2564 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers);
2566 Если (SUCCEEDED(Result))
2568   Цикл — for (uint64 i = 0; i < NumMembers; ++i)
2570     Объявляет — const XblMultiplayerSessionMember& Member = Members[i];
2571     Если (FString(UTF8_TO_TCHAR(Member.DeviceToken.Value)) == HostToken)
2573       Возвращает &Member
2578 Возвращает nullptr
```

<a id="sym-540422"></a>

## FOnlineSessionMpsdGDK::CreateSearchResultFromSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2581 · function

```
FOnlineSessionSearchResult FOnlineSessionMpsdGDK::CreateSearchResultFromSearchHandle(FGDKMultiplayerSearchHandle SearchHandle,const FString & HostDisplayName,FGDKContextHandle GDKContext)
```

AST · строки 2581–2603

```
2583 Объявляет — FOnlineSessionSearchResult NewSearchResult;
2585 Записывает в NewSearchResult.Session.SessionInfo значение MakeShared<FOnlineSessionInfoMpsdGDK>(SearchHandle)
2587 Записывает в NewSearchResult.Session.OwningUserName значение UTF8_TO_TCHAR(StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NewSearchResult.Session.SessionInfo)->GetGDKMultiplayerSessionRef()->SessionName)
2589 Вызывает ReadSettingsFromGDKSearchHandleJson(SearchHandle, NewSearchResult.Session, GDKContext)
2591 Объявляет — size_t MaxSlots = 0;
2592 Объявляет — size_t FilledSlots = 0;
2593 Вызывает XblMultiplayerSearchHandleGetMemberCounts(SearchHandle, &MaxSlots, &FilledSlots)
2594 Объявляет — size_t OpenSlots = MaxSlots - FilledSlots;
2596 Записывает в NewSearchResult.Session.NumOpenPrivateConnections значение 0
2597 Записывает в NewSearchResult.Session.NumOpenPublicConnections значение OpenSlots
2598 Записывает в NewSearchResult.Session.SessionSettings.NumPublicConnections значение MaxSlots
2601 Вызывает XblMultiplayerSearchHandleGetSessionClosed(SearchHandle, &NewSearchResult.Session.SessionSettings.bAllowJoinInProgress)
2602 Возвращает NewSearchResult
```

<a id="sym-540423"></a>

## FOnlineSessionMpsdGDK::CreateSearchResultFromSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2606 · function

```
FOnlineSessionSearchResult FOnlineSessionMpsdGDK::CreateSearchResultFromSession(FGDKMultiplayerSessionHandle GDKSession,const FString & HostDisplayName,FGDKContextHandle GDKContext)
```

AST · строки 2606–2682

```
2608 Объявляет — FOnlineSessionSearchResult NewSearchResult;
2609 Записывает в NewSearchResult.Session.SessionInfo значение MakeShared<FOnlineSessionInfoMpsdGDK>(GDKSession)
2612 Объявляет — const XblMultiplayerSessionMember* Host = GetGDKSessionHost(GDKSession);
2614 Если (!HostDisplayName.IsEmpty())
2616   Записывает в NewSearchResult.Session.OwningUserName значение HostDisplayName
2618 Иначе
2618   Если (Host)
2620     Записывает в NewSearchResult.Session.OwningUserName значение UTF8_TO_TCHAR(Host->Gamertag)
2624 Если (Host)
2626   Записывает в NewSearchResult.Session.OwningUserId значение FUniqueNetIdGDK::Create(Host->Xuid)
2628 Иначе
2630   Объявляет — const XblMultiplayerSessionReference* SessionReference = XblMultiplayerSessionSessionReference(GDKSession);
2631   Если (ensure(SessionReference))
2633     Записывает в NewSearchResult.Session.OwningUserName значение UTF8_TO_TCHAR(SessionReference->SessionName)
2635   Иначе
2637     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::CreateSearchResultFromSession: Bad session handle, failed to get owning user name"))
2641 Вызывает ReadSettingsFromGDKSessionJson(GDKSession, NewSearchResult.Session, GDKContext)
2643 Вызывает GenerateSessionDebugInfo(GDKSession, [](const TCHAR* const Output) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), Output); })
2649 Объявляет — int32 MaxSlots = 0;
2650 Объявляет — const XblMultiplayerSessionConstants* SessionConstants = XblMultiplayerSessionSessionConstants(GDKSession);
2651 Если (ensure(SessionConstants))
2653   Записывает в MaxSlots значение SessionConstants->MaxMembersInSession
2655 Иначе
2657   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::CreateSearchResultFromSession: SessionConstants=nullptr, failed to get MaxSlots"))
2660 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
2661 Объявляет — uint64 NumMembers = 0;
2662 Вызывает XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers)
2663 Объявляет — int32 FilledSlots = NumMembers;
2664 Объявляет — int32 OpenSlots = MaxSlots - FilledSlots;
2666 Записывает в NewSearchResult.Session.NumOpenPrivateConnections значение 0
2667 Записывает в NewSearchResult.Session.NumOpenPublicConnections значение OpenSlots
2668 Записывает в NewSearchResult.Session.SessionSettings.NumPublicConnections значение MaxSlots
2670 Записывает в NewSearchResult.Session.SessionSettings.bAllowJoinInProgress значение false
2671 Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
2672 Если (ensure(SessionProperties))
2674   Записывает в NewSearchResult.Session.SessionSettings.bAllowJoinInProgress значение !SessionProperties->Closed
2676 Иначе
2678   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::CreateSearchResultFromSession: SessionProperties=nullptr, failed to get bAllowJoinInProgress"))
2681 Возвращает NewSearchResult
```

<a id="sym-540424"></a>

## FOnlineSessionMpsdGDK::CreateSearchResultFromSession::__anon191b10c71c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2644 · function

```
FOnlineSessionMpsdGDK::CreateSearchResultFromSession::__anon191b10c71c02(const TCHAR* const Output)
```

Лямбда AST · строки 2644–2646

```
2643 Захват лямбды — []
2645 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), Output)
```

<a id="sym-540425"></a>

## FOnlineSessionMpsdGDK::SaveSessionInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2684 · function

```
void FOnlineSessionMpsdGDK::SaveSessionInvite(FGDKUserHandle AcceptingUser,const XblMultiplayerInviteHandle & SessionHandle)
```

AST · строки 2684–2709

```
2686 Объявляет — FString SessionHandleDataString = UTF8_TO_TCHAR(SessionHandle.Data);
2688 Если (AcceptingUser.IsValid())
2690   Объявляет — uint64 UserId;
2691   Вызывает ensure(SUCCEEDED(XUserGetId(AcceptingUser, &UserId)))
2693   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpsdGDK::SaveSessionInvite] AcceptingUser=[%lld] SessionHandle=[%s]"), UserId, *SessionHandleDataString)
2696   Вызывает GDKSubsystem->ExecuteNextTick([this, AcceptingUser, SessionHandle] { PendingInvite = FPendingInviteData(); PendingInvite.AcceptingUser = AcceptingUser; PendingInvite.SessionHandle = SessionHandle; PendingInvite.LoggedNotProcessedYetTime = FPlatformTime::Seconds() + SESSION_INVITE_PROCESSING_LOG_TIMEOUT_SECONDS; PendingInvite.bHaveInvite = true; })
2705 Иначе
2707   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpsdGDK::SaveSessionInvite] AcceptingUser invalid, session invite was not saved"))
```

<a id="sym-540426"></a>

## FOnlineSessionMpsdGDK::SaveSessionInvite::__anon191b10c71d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2697 · function

```
FOnlineSessionMpsdGDK::SaveSessionInvite::__anon191b10c71d02
```

Лямбда AST · строки 2697–2703

```
2696 Захват лямбды — [this, AcceptingUser, SessionHandle]
2698 Записывает в PendingInvite значение FPendingInviteData()
2699 Записывает в PendingInvite.AcceptingUser значение AcceptingUser
2700 Записывает в PendingInvite.SessionHandle значение SessionHandle
2701 Записывает в PendingInvite.LoggedNotProcessedYetTime значение FPlatformTime::Seconds() + SESSION_INVITE_PROCESSING_LOG_TIMEOUT_SECONDS
2702 Записывает в PendingInvite.bHaveInvite значение true
```

<a id="sym-540427"></a>

## FindUrlParameter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2711 · function

```
FString FindUrlParameter(FString Uri,const TCHAR * Name)
```

AST · строки 2711–2731

```
2713 Объявляет — FString StartToken = FString::Printf(TEXT("%s="), Name);
2714 Объявляет — int32 Start = Uri.Find(StartToken);
2715 Если (Start == INDEX_NONE)
2717   Возвращает FString()
2720 Обновляет Start операцией += с StartToken.Len()
2721 Объявляет — int32 End = Uri.Find(TEXT("&"), ESearchCase::IgnoreCase, ESearchDir::FromStart, Start);
2724 Объявляет — int32 CharCount = MAX_int32;
2725 Если (End != INDEX_NONE)
2727   Записывает в CharCount значение End - Start
2730 Возвращает (Uri.Mid(Start, CharCount))
```

<a id="sym-540428"></a>

## FOnlineSessionMpsdGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2733 · function

```
void FOnlineSessionMpsdGDK::SaveInviteFromActivation(const FString & ActivationUri)
```

AST · строки 2733–2801

```
2736 Объявляет — FString Handle = FindUrlParameter(ActivationUri, TEXT("handle"));
2737 Если (Handle.IsEmpty())
2739   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpsdGDK::SaveInviteFromActivation] Can't find handle in the uri: %s"), *ActivationUri)
2740   Завершает вызов без значения
2743 Если (Handle.Len() >= XBL_GUID_LENGTH)
2745   Завершает вызов без значения
2747 Объявляет — XblMultiplayerInviteHandle InviteHandle;
2748 Вызывает FMemory::Memzero(&InviteHandle, sizeof(InviteHandle))
2749 Вызывает FCStringAnsi::Strncpy(InviteHandle.Data, TCHAR_TO_UTF8(*Handle), XBL_GUID_LENGTH)
2751 Объявляет — FString Invited = TEXT("invitedXuid");
2752 Объявляет — FString Joiner = TEXT("joinerXuid");
2754 Объявляет — FString XuidString = FindUrlParameter(ActivationUri, *Invited);
2755 Если (XuidString.IsEmpty())
2757   Записывает в XuidString значение FindUrlParameter(ActivationUri, *Joiner)
2759 Объявляет — uint64_t Xuid = FCString::Atoi64(*XuidString);
2762 Вызывает GDKSubsystem->ExecuteNextTick([this, Xuid, InviteHandle] { GDK_SCOPE_NOT_TIME_SENSITIVE(); // XUserFindUserById is not safe to call on time-sensitive threads FGDKUserHandle GDKUser; XUserFindUserById(Xuid, GDKUser.GetInitReference()); if (GDKUser.IsValid()) { // If the user already exists (GDKUserHandle non null), we process it immediately SaveSessionInvite(GDKUser, InviteHandle); } else { // If the user doesn't exist, (a signed in but inactive user), we'll need to add it first FGDKLocalTaskBlock Block; HRESULT Result = XUserAddByIdWithUiAsync(Xuid, Block); if (SUCCEEDED(Result)) { Result = Block.BlockUntilComplete(); if (SUCCEEDED(Result)) { XUserFindUserById(Xuid, GDKUser.GetInitReference()); if (GDKUser.IsValid()) { // With this we make sure the User Manager knows and tracks this new user IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(GDKUser); SaveSessionInvite(GDKUser, InviteHandle); } } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpsdGDK::SaveInviteFromActivation] XUserAddByIdWithUiAsync failed with code 0x%0.8X."), Result); } } })
```

<a id="sym-540429"></a>

## FOnlineSessionMpsdGDK::SaveInviteFromActivation::__anon191b10c71e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2763 · function

```
FOnlineSessionMpsdGDK::SaveInviteFromActivation::__anon191b10c71e02
```

Лямбда AST · строки 2763–2800

```
2762 Захват лямбды — [this, Xuid, InviteHandle]
2764 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
2766 Объявляет — FGDKUserHandle GDKUser;
2767 Вызывает XUserFindUserById(Xuid, GDKUser.GetInitReference())
2769 Если (GDKUser.IsValid())
2772   Вызывает SaveSessionInvite(GDKUser, InviteHandle)
2774 Иначе
2777   Объявляет — FGDKLocalTaskBlock Block;
2778   Объявляет — HRESULT Result = XUserAddByIdWithUiAsync(Xuid, Block);
2779   Если (SUCCEEDED(Result))
2781     Записывает в Result значение Block.BlockUntilComplete()
2782     Если (SUCCEEDED(Result))
2784       Вызывает XUserFindUserById(Xuid, GDKUser.GetInitReference())
2786       Если (GDKUser.IsValid())
2789         Вызывает IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(GDKUser)
2791         Вызывает SaveSessionInvite(GDKUser, InviteHandle)
2795   Иначе
2797     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSessionMpsdGDK::SaveInviteFromActivation] XUserAddByIdWithUiAsync failed with code 0x%0.8X."), Result)
```

<a id="sym-540430"></a>

## FOnlineSessionMpsdGDK::IsConsoleHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2803 · function

```
bool FOnlineSessionMpsdGDK::IsConsoleHost(FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 2803–2827

```
2805 Если (!GDKSession.IsValid())
2807   Возвращает false
2810 Объявляет — const XblMultiplayerSessionMember* HostMember = GetGDKSessionHost(GDKSession);
2811 Если (!HostMember)
2813   Возвращает false
2816 Объявляет — const TSharedRef<TArray<XblMultiplayerSessionMember>> Members = GetMemberArray(GDKSession);
2818 Перебор — for (const XblMultiplayerSessionMember& Member : *Members)
2820   Если (Member.IsCurrentUser && (FCStringAnsi::Strcmp(Member.DeviceToken.Value, HostMember->DeviceToken.Value) == 0))
2822     Возвращает true
2826 Возвращает false
```

<a id="sym-540431"></a>

## FOnlineSessionMpsdGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2829 · function

```
void FOnlineSessionMpsdGDK::Tick(float DeltaTime)
```

AST · строки 2829–2833

```
2831 Вызывает TickPendingInvites(DeltaTime)
2832 Вызывает TickPendingSessionUserInvites(DeltaTime)
```

<a id="sym-540432"></a>

## FOnlineSessionMpsdGDK::TickPendingSessionUserInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2835 · function

```
void FOnlineSessionMpsdGDK::TickPendingSessionUserInvites(float DeltaTime)
```

AST · строки 2835–2847

```
2837 Если (GDKSubsystem->GetSessionInterfaceGDK()->OnSessionUserInviteAcceptedDelegates.IsBound() && PendingSessionUserInvite.IsSet())
2839   Объявляет — FGDKUserHandle AcceptingUser = GDKSubsystem->GetIdentityGDK()->GetUserForPlatformUserId(PendingSessionUserInvite->AcceptingUserIndex);
2841   Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Create(AcceptingUser);
2843   Вызывает OnGetSessionForInviteComplete(PendingSessionUserInvite->AcceptingUserIndex, PendingSessionUserInvite->bWasSuccessful, *PendingSessionUserInvite->SearchResult, PendingSessionUserInvite->InviteHandle, UniqueNetId)
2845   Вызывает PendingSessionUserInvite.Reset()
```

<a id="sym-540433"></a>

## FOnlineSessionMpsdGDK::TickPendingInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2849 · function

```
void FOnlineSessionMpsdGDK::TickPendingInvites(float DeltaTime)
```

AST с фрагментами · строки 2849–2955

```
2851 Если (!PendingInvite.bHaveInvite)
2853   Завершает вызов без значения
2857 Если (!PendingInvite.bLoggedNotProcessedYet && PendingInvite.LoggedNotProcessedYetTime < FPlatformTime::Seconds())
2859   Записывает в PendingInvite.bLoggedNotProcessedYet значение true
2860   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::TickPendingInvites: Haven't processed the invite in %d seconds. bIsDestroyingSessions=%s ConvertedNetworkConnectivityLevel=[%s]"), SESSION_INVITE_PROCESSING_LOG_TIMEOUT_SECONDS, *LexToString(bIsDestroyingSessions), EOnlineServerConnectionStatus::ToString(GDKSubsystem->ConvertedNetworkConnectivityLevel))
2864 Если (bIsDestroyingSessions)
2867   Завершает вызов без значения
2870 Если (GDKSubsystem->ConvertedNetworkConnectivityLevel != EOnlineServerConnectionStatus::Connected)
2873   Завершает вызов без значения
2876 Если (!PendingInvite.AcceptingUser.IsValid())
2878   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::TickPendingInvites: bHaveInvite is true but AcceptingUser is null."))
2879   Записывает в PendingInvite.bHaveInvite значение false
2880   Завершает вызов без значения
2883 Объявляет — uint64 UserId;
2884 Если (FAILED(XUserGetId(PendingInvite.AcceptingUser, &UserId)))
2886   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::TickPendingInvites: bHaveInvite is true but AcceptingUser has no xuid."))
2887   Записывает в PendingInvite.bHaveInvite значение false
2888   Завершает вызов без значения
2891 Объявляет — const FPlatformUserId AcceptingUserId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromGDKUser(PendingInvite.AcceptingUser);
2892 Если (AcceptingUserId == PLATFORMUSERID_NONE)
2894   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::TickPendingInvites: bHaveInvite is true but unknown player %" UINT64_FMT), UserId)
2895   Записывает в PendingInvite.bHaveInvite значение false
2896   Завершает вызов без значения
2899 Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(PendingInvite.AcceptingUser);
2900 Если (!Context)
2902   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::TickPendingInvites: couldn't create an GDKContext for the AcceptingUser."))
2903   Завершает вызов без значения
2907 Объявляет — XblMultiplayerInviteHandle SessionHandle = PendingInvite.SessionHandle;
2908 Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Create(UserId);
2910 Объявляет — FPlatformUserId PlatformUserId = GDKSubsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(*UniqueNetId);
2911 Объявляет — const int32 LocalUserIndex = GDKSubsystem->GetIdentityGDK()->GetLocalUserNumFromPlatformUserId(PlatformUserId);
2913 Объявляет — bool bSkipPrivilegeCheckOnSessionJoin = false;
2914 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bSkipPrivilegeCheckOnSessionJoin"), bSkipPrivilegeCheckOnSessionJoin, GEngineIni)
2916 Если (bSkipPrivilegeCheckOnSessionJoin)
2919   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKFindSessionById>( GDKSubsystem, Context, LocalUserIndex, SessionHandle, FOnSingleSessionResultCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete, SessionHandle, UniqueNetId))
2926 Иначе
2928   Объявляет — IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate Delegate = IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateLambda([this, Context, SessionHandle, LocalUserIndex](const FUniqueNetId& LocalUserId, EUserPrivileges::Type Privilege, uint32 PrivilegeResult) { FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(LocalUserId); if (PrivilegeResult != static_cast<uint32>(IOnlineIdentity::EPrivilegeResults::NoFailures)) { GDKSubsystem->ExecuteNextTick([this, LocalUserIndex, GDKUserId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, LocalUserIndex, GDKUserId, FOnlineSessionSearchResult()); }); } else { GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKFindSessionById>( GDKSubsystem, Context, LocalUserIndex, SessionHandle, FOnSingleSessionResultCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete, SessionHandle, GDKUserId)); } });
2951   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGetUserPrivilege>(GDKSubsystem, Context, UniqueNetId, EUserPrivileges::CanPlayOnline, Delegate, EShowPrivilegeResolveUI::Show)
2954 Записывает в PendingInvite значение FPendingInviteData()
```

<a id="sym-540434"></a>

## FOnlineSessionMpsdGDK::TickPendingInvites::__anon191b10c71f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2929 · function

```
FOnlineSessionMpsdGDK::TickPendingInvites::__anon191b10c71f02(const FUniqueNetId& LocalUserId, EUserPrivileges::Type Privilege, uint32 PrivilegeResult)
```

Лямбда AST · строки 2929–2949

```
2928 Захват лямбды — [this, Context, SessionHandle, LocalUserIndex]
2930 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(LocalUserId);
2932 Если (PrivilegeResult != static_cast<uint32>(IOnlineIdentity::EPrivilegeResults::NoFailures))
2934   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserIndex, GDKUserId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, LocalUserIndex, GDKUserId, FOnlineSessionSearchResult()); })
2940 Иначе
2942   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKFindSessionById>( GDKSubsystem, Context, LocalUserIndex, SessionHandle, FOnSingleSessionResultCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete, SessionHandle, GDKUserId))
```

<a id="sym-540435"></a>

## FOnlineSessionMpsdGDK::TickPendingInvites::__anon191b10c71f02::__anon191b10c72002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2935 · function

```
FOnlineSessionMpsdGDK::TickPendingInvites::__anon191b10c71f02::__anon191b10c72002()
```

Лямбда AST · строки 2935–2938

```
2934 Захват лямбды — [this, LocalUserIndex, GDKUserId]
2936 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate)
2937 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, LocalUserIndex, GDKUserId, FOnlineSessionSearchResult())
```

<a id="sym-540436"></a>

## FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2957 · function

```
void FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete(int32 AcceptingUserIndex,bool bWasSuccessful,const FOnlineSessionSearchResult & SearchResult,XblMultiplayerInviteHandle InviteHandle,FUniqueNetIdGDKRef UniqueNetIdRef)
```

AST · строки 2957–2992

```
2960 Если (GDKSubsystem->GetSessionInterfaceGDK()->OnSessionUserInviteAcceptedDelegates.IsBound())
2962   Если (!bWasSuccessful)
2964     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete] Task unsuccessful. Triggering delegates."))
2966     Вызывает GDKSubsystem->ExecuteNextTick([this, AcceptingUserIndex, UniqueNetIdRef]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, AcceptingUserIndex, UniqueNetIdRef, FOnlineSessionSearchResult()); })
2971     Завершает вызов без значения
2974   Вызывает GDKSubsystem->ExecuteNextTick([this, AcceptingUserIndex, UniqueNetIdRef, InviteHandle, SearchResult]() { TSharedPtr<FOnlineSessionInfoMpsdGDK> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo); if (SessionInfo.IsValid()) { SessionInfo->SetSessionInviteHandle(InviteHandle); } QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate); GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(true, AcceptingUserIndex, UniqueNetIdRef, SearchResult); })
2986 Иначе
2988   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete] OnSessionUserInviteAcceptedDelegate not bound yet, saving info for a later attempt."))
2990   Записывает в PendingSessionUserInvite значение FPendingSessionUserInvite(AcceptingUserIndex, bWasSuccessful, MakeShared<FOnlineSessionSearchResult>(SearchResult), InviteHandle)
```

<a id="sym-540437"></a>

## FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete::__anon191b10c72102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2967 · function

```
FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete::__anon191b10c72102()
```

Лямбда AST · строки 2967–2970

```
2966 Захват лямбды — [this, AcceptingUserIndex, UniqueNetIdRef]
2968 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate)
2969 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(false, AcceptingUserIndex, UniqueNetIdRef, FOnlineSessionSearchResult())
```

<a id="sym-540438"></a>

## FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete::__anon191b10c72202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2975 · function

```
FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete::__anon191b10c72202()
```

Лямбда AST · строки 2975–2984

```
2974 Захват лямбды — [this, AcceptingUserIndex, UniqueNetIdRef, InviteHandle, SearchResult]
2976 Объявляет — TSharedPtr<FOnlineSessionInfoMpsdGDK> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo);
2977 Если (SessionInfo.IsValid())
2979   Вызывает SessionInfo->SetSessionInviteHandle(InviteHandle)
2982 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnGetSessionForInviteComplete_Delegate)
2983 Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionUserInviteAcceptedDelegates(true, AcceptingUserIndex, UniqueNetIdRef, SearchResult)
```

<a id="sym-540439"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 2994 · function

```
void FOnlineSessionMpsdGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 2994–3060

```
2996 Объявляет — FUniqueNetIdGDKRef GDKPlayerId = FUniqueNetIdGDK::Cast(PlayerId);
2998 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*GDKPlayerId);
2999 Если (!GDKContext.IsValid())
3001   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError); })
3006   Завершает вызов без значения
3009 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3010 Если (!NamedSession.IsValid())
3012   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::SessionDoesNotExist); })
3017   Завершает вызов без значения
3020 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3021 Если (!GDKSessionInfo.IsValid())
3023   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError); })
3028   Завершает вызов без значения
3031 Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKSessionInfo->GetGDKMultiplayerSession();
3032 Если (!GDKSession)
3034   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError); })
3039   Завершает вызов без значения
3043 Объявляет — const XblMultiplayerSessionMember* Members;
3044 Объявляет — uint64 MembersCount = 0;
3045 Вызывает XblMultiplayerSessionMembers(GDKSession, &Members, &MembersCount)
3046 Цикл — for (uint64 i = 0; i < MembersCount; i++)
3048   Если (*GDKPlayerId == Members[i].Xuid)
3050     Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::AlreadyInSession); })
3055     Завершает вызов без значения
3059 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKRegisterLocalUser>(GDKSubsystem, GDKContext, SessionName, GDKPlayerId, GDKSession, GetSubscriptionType(NamedSession->SessionSettings), Delegate, TArray<const XblMultiplayerSessionMember*>())
```

<a id="sym-540440"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3002 · function

```
FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72302()
```

Лямбда AST · строки 3002–3005

```
3001 Захват лямбды — [GDKPlayerId, Delegate]
3003 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate)
3004 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540441"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3013 · function

```
FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72402()
```

Лямбда AST · строки 3013–3016

```
3012 Захват лямбды — [GDKPlayerId, Delegate]
3014 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate)
3015 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::SessionDoesNotExist)
```

<a id="sym-540442"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3024 · function

```
FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72502()
```

Лямбда AST · строки 3024–3027

```
3023 Захват лямбды — [GDKPlayerId, Delegate]
3025 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate)
3026 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540443"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3035 · function

```
FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72602()
```

Лямбда AST · строки 3035–3038

```
3034 Захват лямбды — [GDKPlayerId, Delegate]
3036 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate)
3037 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-540444"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3051 · function

```
FOnlineSessionMpsdGDK::RegisterLocalPlayer::__anon191b10c72702()
```

Лямбда AST · строки 3051–3054

```
3050 Захват лямбды — [GDKPlayerId, Delegate]
3052 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_RegisterLocalPlayer_Delegate)
3053 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, EOnJoinSessionCompleteResult::AlreadyInSession)
```

<a id="sym-540445"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3062 · function

```
void FOnlineSessionMpsdGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

AST · строки 3062–3110

```
3064 Объявляет — FUniqueNetIdGDKRef GDKPlayerId = FUniqueNetIdGDK::Cast(PlayerId);
3065 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*GDKPlayerId);
3066 Если (!GDKContext.IsValid())
3068   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
3073   Завершает вызов без значения
3076 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3077 Если (!NamedSession.IsValid())
3079   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
3084   Завершает вызов без значения
3087 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3088 Если (!GDKSessionInfo.IsValid())
3090   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
3095   Завершает вызов без значения
3098 Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKSessionInfo->GetGDKMultiplayerSession();
3099 Если (!GDKSession)
3101   Вызывает GDKSubsystem->ExecuteNextTick([GDKPlayerId, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate); Delegate.ExecuteIfBound(*GDKPlayerId, false); })
3106   Завершает вызов без значения
3109 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKUnregisterLocalUser>(GDKSubsystem, GDKContext, SessionName, GDKSession, GDKPlayerId, Delegate)
```

<a id="sym-540446"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3069 · function

```
FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72802()
```

Лямбда AST · строки 3069–3072

```
3068 Захват лямбды — [GDKPlayerId, Delegate]
3070 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate)
3071 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540447"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3080 · function

```
FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72902()
```

Лямбда AST · строки 3080–3083

```
3079 Захват лямбды — [GDKPlayerId, Delegate]
3081 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate)
3082 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540448"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3091 · function

```
FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72a02()
```

Лямбда AST · строки 3091–3094

```
3090 Захват лямбды — [GDKPlayerId, Delegate]
3092 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate)
3093 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540449"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3102 · function

```
FOnlineSessionMpsdGDK::UnregisterLocalPlayer::__anon191b10c72b02()
```

Лямбда AST · строки 3102–3105

```
3101 Захват лямбды — [GDKPlayerId, Delegate]
3103 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_UnregisterLocalPlayer_Delegate)
3104 Вызывает Delegate.ExecuteIfBound(*GDKPlayerId, false)
```

<a id="sym-540450"></a>

## FOnlineSessionMpsdGDK::CanUserJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3112 · function

```
bool FOnlineSessionMpsdGDK::CanUserJoinSession(FGDKUserHandle JoiningUser,FGDKMultiplayerSessionHandle GDKSession)
```

AST · строки 3112–3144

```
3114 Если (!JoiningUser.IsValid() || !GDKSession.IsValid())
3116   Возвращает false
3119 Объявляет — const TSharedRef<TArray<XblMultiplayerSessionMember>> Members = FOnlineSessionMpsdGDK::GetMemberArray(GDKSession);
3121 Объявляет — const XblMultiplayerSessionConstants* SessionConstants = XblMultiplayerSessionSessionConstants(GDKSession);
3122 Вызывает check(SessionConstants)
3124 Если (static_cast<uint32>(Members->Num()) < SessionConstants->MaxMembersInSession)
3126   Возвращает true
3130 Объявляет — uint64 JoiningUserId;
3131 Если (SUCCEEDED(XUserGetId(JoiningUser, &JoiningUserId)))
3133   Перебор — for (const XblMultiplayerSessionMember& CurrentMember : *Members)
3136     Если (CurrentMember.Xuid == JoiningUserId)
3138       Возвращает true
3143 Возвращает false
```

<a id="sym-540451"></a>

## FOnlineSessionMpsdGDK::GetGDKSessionRestrictionFromSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3146 · function

```
XblMultiplayerSessionRestriction FOnlineSessionMpsdGDK::GetGDKSessionRestrictionFromSettings(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 3146–3165

```
3148 Если (SessionSettings.bShouldAdvertise)
3153   Возвращает XblMultiplayerSessionRestriction::Followed
3156 Если (SessionSettings.bAllowJoinViaPresence)
3159   Возвращает XblMultiplayerSessionRestriction::Followed
3164 Возвращает XblMultiplayerSessionRestriction::Local
```

<a id="sym-540452"></a>

## FOnlineSessionMpsdGDK::OnSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3167 · function

```
void FOnlineSessionMpsdGDK::OnSessionChanged(FName SessionName,XblMultiplayerSessionChangeTypes Diff)
```

AST · строки 3167–3294

```
3171 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpsdGDK::OnSessionChanged"))
3173 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3174 Если (!NamedSession.IsValid() || !NamedSession->SessionInfo.IsValid())
3176   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Can't find platform session when received session changed event"))
3177   Завершает вызов без значения
3180 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3181 Вызывает check(GDKInfo.IsValid())
3183 Объявляет — FGDKMultiplayerSessionHandle UpdatedGDKSession = GDKInfo->GetGDKMultiplayerSession();
3184 Вызывает GenerateSessionDebugInfo(*NamedSession, [](const TCHAR* const Output) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), Output); })
3189 Если ((Diff & XblMultiplayerSessionChangeTypes::InitializationStateChange) == XblMultiplayerSessionChangeTypes::InitializationStateChange)
3191   Вызывает OnInitializationStateChanged(SessionName)
3194 Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
3195 Объявляет — uint64 NumMembers = 0;
3196 Объявляет — HRESULT Result = XblMultiplayerSessionMembers(UpdatedGDKSession, &Members, &NumMembers);
3198 Если ((Diff & XblMultiplayerSessionChangeTypes::MemberListChange) == XblMultiplayerSessionChangeTypes::MemberListChange || (Diff & XblMultiplayerSessionChangeTypes::MemberStatusChange) == XblMultiplayerSessionChangeTypes::MemberStatusChange || (Diff == XblMultiplayerSessionChangeTypes::None && NamedSession->RegisteredPlayers.Num() != NumMembers))
3202   Вызывает OnMemberListChanged(UpdatedGDKSession, SessionName)
3204   Объявляет — TArray< FUniqueNetIdRef > RemovedMembers;
3205   Объявляет — TArray< FUniqueNetIdRef > AddedMembers;
3206   Перебор — for (FUniqueNetIdRef Member : NamedSession->RegisteredPlayers)
3208     Объявляет — bool bFound = false;
3209     Если (ensure(Member->GetType() == GDK_SUBSYSTEM))
3211       Если (SUCCEEDED(Result))
3213         Цикл — for (int i = 0; i < NumMembers; ++i)
3215           Если (Members[i].Status == XblMultiplayerSessionMemberStatus::Active && StaticCastSharedRef<const FUniqueNetIdGDK>(Member)->ToUint64() == Members[i].Xuid)
3217             Записывает в bFound значение true
3218             Выходит из ближайшего цикла или switch — break;
3222       Если (!bFound)
3224         Вызывает RemovedMembers.Add(Member)
3229   Если (SUCCEEDED(Result))
3231     Цикл — for (int i = 0; i < NumMembers; ++i)
3233       Если (Members[i].Status != XblMultiplayerSessionMemberStatus::Active)
3235         Переходит к следующей итерации — continue;
3237       Объявляет — bool bFound = false;
3238       Перебор — for (FUniqueNetIdRef Member : NamedSession->RegisteredPlayers)
3240         Если (ensure(Member->GetType() == GDK_SUBSYSTEM))
3242           Если (StaticCastSharedRef<const FUniqueNetIdGDK>(Member)->ToUint64() == Members[i].Xuid)
3244             Записывает в bFound значение true
3245             Выходит из ближайшего цикла или switch — break;
3251       Если (!bFound)
3253         Вызывает AddedMembers.Add(FUniqueNetIdGDK::Create(Members[i].Xuid))
3258   Перебор — for (FUniqueNetIdRef Member : RemovedMembers)
3261     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("TriggerOnSessionParticipantLeftDelegates Player removed"))
3262     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnSessionChanged_Delegate)
3263     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionParticipantLeftDelegates(SessionName, *Member, EOnSessionParticipantLeftReason::Left)
3265   Перебор — for (FUniqueNetIdRef Member : AddedMembers)
3267     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("TriggerOnSessionParticipantJoinedDelegates Player added"))
3268     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnSessionChanged_Delegate)
3269     Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionParticipantJoinedDelegates(SessionName, *Member)
3273 Если ((Diff & XblMultiplayerSessionChangeTypes::HostDeviceTokenChange) == XblMultiplayerSessionChangeTypes::HostDeviceTokenChange)
3275   Вызывает DetermineSessionHost(SessionName, UpdatedGDKSession)
3278 Если ((Diff & XblMultiplayerSessionChangeTypes::CustomPropertyChange) == XblMultiplayerSessionChangeTypes::CustomPropertyChange)
3280   Вызывает ReadSettingsFromGDKSessionJson(UpdatedGDKSession, *NamedSession, FGDKContextHandle())
3283 Если (((Diff & XblMultiplayerSessionChangeTypes::MemberCustomPropertyChange) == XblMultiplayerSessionChangeTypes::MemberCustomPropertyChange) || ((Diff & XblMultiplayerSessionChangeTypes::MemberStatusChange) == XblMultiplayerSessionChangeTypes::MemberStatusChange))
3286   Вызывает UpdateMatchMembersJson(NamedSession->SessionSettings.Settings, UpdatedGDKSession)
3287   Вызывает UpdateMatchMembers(NamedSession->SessionSettings, UpdatedGDKSession)
3290 Объявляет — const XblMultiplayerSessionInfo* UpdatedSessionInfo = XblMultiplayerSessionGetInfo(UpdatedGDKSession);
3291 Вызывает check(UpdatedSessionInfo)
3293 Вызывает NamedSession->SessionSettings.Set(SETTING_CHANGE_NUMBER, static_cast<uint64>(UpdatedSessionInfo->ChangeNumber), EOnlineDataAdvertisementType::DontAdvertise)
```

<a id="sym-540453"></a>

## FOnlineSessionMpsdGDK::OnSessionChanged::__anon191b10c72c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3185 · function

```
FOnlineSessionMpsdGDK::OnSessionChanged::__anon191b10c72c02(const TCHAR* const Output)
```

Лямбда AST · строки 3185–3187

```
3184 Захват лямбды — []
3186 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), Output)
```

<a id="sym-540454"></a>

## FOnlineSessionMpsdGDK::OnInitializationStateChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3296 · function

```
void FOnlineSessionMpsdGDK::OnInitializationStateChanged(const FName & SessionName)
```

AST · строки 3296–3414

```
3298 Вызывает check(IsInGameThread())
3300 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineSessionMpsdGDK::OnInitializationStateChanged - game thread"))
3302 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3303 Если (!NamedSession.IsValid())
3305   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::OnInitializationStateChanged - session doesn't exist or was destroyed before task ran"))
3306   Завершает вызов без значения
3309 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3310 Если (!GDKInfo.IsValid())
3312   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::OnInitializationStateChanged - session info failed to initialize"))
3313   Завершает вызов без значения
3316 Если (GDKInfo->IsSessionReady())
3318   Завершает вызов без значения
3327 Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession();
3328 Объявляет — const XblMultiplayerSessionMember* SessionMember = XblMultiplayerSessionCurrentUser(GDKSession);
3330 Если (!SessionMember || !SessionMember->InitializeRequested)
3332   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  QoS not requested for this member, skipping"))
3333   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKInfo->GetGDKMultiplayerSession());
3334   Вызывает check(GDKContext)
3335   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGameSessionReady>(GDKSubsystem, GDKContext, NamedSession->SessionName, GDKInfo->GetGDKMultiplayerSessionRef())
3336   Завершает вызов без значения
3339 Если (SessionMember->InitializationFailureCause != XblMultiplayerMeasurementFailure::None)
3341   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  Qos failed for this member, failure case: %u"), static_cast<uint32>(SessionMember->InitializationFailureCause))
3342   Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = GDKSubsystem->GetMatchmakingInterfaceGDK();
3343   Вызывает MatchmakingInterface->SetTicketState(SessionName, EOnlineGDKMatchmakingState::None)
3344   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnInitializationStateChanged_Delegate)
3345   Вызывает MatchmakingInterface->TriggerOnMatchmakingCompleteDelegates(NamedSession->SessionName, false)
3346   Завершает вызов без значения
3349 Если (SessionMember->InitializationEpisode == 0)
3351   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  QoS succeeded"))
3353   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKInfo->GetGDKMultiplayerSession());
3354   Вызывает check(GDKContext)
3355   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGameSessionReady>(GDKSubsystem, GDKContext, NamedSession->SessionName, GDKInfo->GetGDKMultiplayerSessionRef())
3356   Завершает вызов без значения
3359 Объявляет — const XblMultiplayerSessionInitializationInfo* InitializationInfo = XblMultiplayerSessionGetInitializationInfo(GDKInfo->GetGDKMultiplayerSession());
3361 Если (InitializationInfo && SessionMember->InitializationEpisode == InitializationInfo->Episode)
3364   Объявляет — XblMultiplayerInitializationStage Stage = InitializationInfo->Stage;
3366   Выбор ветви — switch (Stage)
3368     Ветка XblMultiplayerInitializationStage::None
3369       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = None"))
3370       Выходит из ближайшего цикла или switch — break;
3372     Ветка XblMultiplayerInitializationStage::Unknown
3373       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = Unknown"))
3374       Выходит из ближайшего цикла или switch — break;
3376     Ветка XblMultiplayerInitializationStage::Joining
3378       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = Joining"))
3379       Выходит из ближайшего цикла или switch — break;
3381     Ветка XblMultiplayerInitializationStage::Measuring
3384       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = Measuring"))
3386       Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKInfo->GetGDKMultiplayerSession());
3387       Вызывает check(GDKContext)
3389       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKMeasureAndUploadQos>(GDKSubsystem, GDKContext, NamedSession.ToSharedRef(), GDKInfo->GetGDKMultiplayerSession(), MAX_RETRIES, QOS_TIMEOUT_MILLISECONDS, QOS_PROBE_COUNT)
3390       Выходит из ближайшего цикла или switch — break;
3393     Ветка XblMultiplayerInitializationStage::Evaluating
3394       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = Evaluating"))
3397       Выходит из ближайшего цикла или switch — break;
3399     Ветка XblMultiplayerInitializationStage::Failed
3402       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  InitializationStage = Failed"))
3403       Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = GDKSubsystem->GetMatchmakingInterfaceGDK();
3404       Вызывает MatchmakingInterface->SetTicketState(SessionName, EOnlineGDKMatchmakingState::None)
3405       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnInitializationStateChanged_Delegate)
3406       Вызывает MatchmakingInterface->TriggerOnMatchmakingCompleteDelegates(NamedSession->SessionName, false)
3407       Выходит из ближайшего цикла или switch — break;
3409     Ветка default
3410       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::OnInitializationStateChanged - Got unexpected InitializationStage: %u"), static_cast<uint32>(Stage))
3411       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-540455"></a>

## FOnlineSessionMpsdGDK::OnMemberListChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3416 · function

```
void FOnlineSessionMpsdGDK::OnMemberListChanged(FGDKMultiplayerSessionHandle GDKSession,const FName & SessionName)
```

AST · строки 3416–3489

```
3418 Вызывает check(IsInGameThread())
3420 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineSessionMpsdGDK::OnMemberListChanged - game thread"))
3422 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3423 Если (!NamedSession.IsValid())
3425   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::OnMatchmakingStatusChanged - session doesn't exist or was destroyed before task ran"))
3426   Завершает вызов без значения
3429 Вызывает UpdateMatchMembersJson(NamedSession->SessionSettings.Settings, GDKSession)
3430 Вызывает UpdateMatchMembers(NamedSession->SessionSettings, GDKSession)
3432 Объявляет — bool AllowMigration = false;
3433 Если (NamedSession->SessionSettings.Get(SETTING_ALLOW_ARBITER_MIGRATION, AllowMigration) && AllowMigration)
3435   Объявляет — bool ShouldMigrate = true;
3437   Объявляет — const TSharedRef<TArray<XblMultiplayerSessionMember>> Members = FOnlineSessionMpsdGDK::GetMemberArray(GDKSession);
3438   Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
3439   Вызывает check(SessionProperties)
3441   Перебор — for (const XblMultiplayerSessionMember& Member : *Members)
3443     Объявляет — FString HostToken = UTF8_TO_TCHAR(SessionProperties->HostDeviceToken.Value);
3444     Объявляет — FString MemberToken = UTF8_TO_TCHAR(Member.DeviceToken.Value);
3445     Если (HostToken == MemberToken)
3447       Записывает в ShouldMigrate значение false
3448       Выходит из ближайшего цикла или switch — break;
3452   Если (ShouldMigrate)
3454     Вызывает OnHostInvalid(SessionName)
3458 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3459 Вызывает check(GDKInfo.IsValid())
3462 Если (!NamedSession->OwningUserId.IsValid())
3464   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpsdGDK::OnMemberListChanged: NamedSession->OwningUserId is not set, but the host should be handling this event."))
3465   Завершает вызов без значения
3468 Если (!GDKSubsystem->IsLocalPlayer(*NamedSession->OwningUserId))
3470   Завершает вызов без значения
3480 Если (!NamedSession->SessionSettings.bAllowJoinInProgress)
3482   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineSessionMpsdGDK::OnMemberListChanged: Game is not join in progress, not resubmitting match ticket."))
3483   Завершает вызов без значения
3488 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->SubmitMatchingTicket(GDKInfo->GetGDKMultiplayerSession(), SessionName, true)
```

<a id="sym-540456"></a>

## FOnlineSessionMpsdGDK::OnHostInvalid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3491 · function

```
void FOnlineSessionMpsdGDK::OnHostInvalid(const FName & SessionName)
```

AST · строки 3491–3510

```
3493 Объявляет — FNamedOnlineSessionPtr NamedSession = GetNamedSessionPtr(SessionName);
3494 Если (NamedSession.IsValid())
3496   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
3497   Если (GDKInfo.IsValid())
3499     Объявляет — FGDKMultiplayerSessionHandle GDKSession = GDKInfo->GetGDKMultiplayerSession();
3500     Если (FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKSession))
3502       Объявляет — const XblMultiplayerSessionMember* CurrentUser = XblMultiplayerSessionCurrentUser(GDKSession);
3504       Вызывает XblMultiplayerSessionSetHostDeviceToken(GDKSession, CurrentUser->DeviceToken)
3506       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKSafeWriteSession>(GDKSubsystem, TEXT("FOnlineAsyncTaskGDKSafeWriteSession"), GDKContext, NamedSession->SessionName, GDKSession)
```

<a id="sym-540457"></a>

## FOnlineSessionMpsdGDK::OnSessionNeedsInitialState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3512 · function

```
void FOnlineSessionMpsdGDK::OnSessionNeedsInitialState(FName SessionName)
```

AST · строки 3512–3519

```
3514 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineSessionMpsdGDK::OnSessionNeedsInitialState"))
3518 Вызывает OnInitializationStateChanged(SessionName)
```

<a id="sym-540458"></a>

## __anon191b10c72d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3527 · function

```
__anon191b10c72d02(const TArray<FString>& Args)
```

Лямбда AST · строки 3527–3537

```
3526 Захват лямбды — []
3528 Объявляет — const IOnlineSubsystem* const Subsystem = IOnlineSubsystem::Get(GDK_SUBSYSTEM);
3529 Если (Subsystem == nullptr)
3531   Вызывает UE_LOGF(LogConsoleResponse, Display, "Couldn't get GDK subsystem")
3532   Завершает вызов без значения
3535 Объявляет — FOnlineSessionGDKPtr OnlineSessionGDK = StaticCastSharedPtr<FOnlineSessionGDK>(Subsystem->GetSessionInterface());
3536 Вызывает OnlineSessionGDK->GetMpsdImpl()->OnMultiplayerConnectionIdChanged()
```

<a id="sym-540459"></a>

## __anon191b10c72e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3545 · function

```
__anon191b10c72e02(const TArray<FString>& Args)
```

Лямбда AST · строки 3545–3555

```
3544 Захват лямбды — []
3546 Объявляет — const IOnlineSubsystem* const Subsystem = IOnlineSubsystem::Get(GDK_SUBSYSTEM);
3547 Если (Subsystem == nullptr)
3549   Вызывает UE_LOGF(LogConsoleResponse, Display, "Couldn't get GDK subsystem")
3550   Завершает вызов без значения
3553 Объявляет — FOnlineSessionGDKPtr OnlineSessionGDK = StaticCastSharedPtr<FOnlineSessionGDK>(Subsystem->GetSessionInterface());
3554 Вызывает OnlineSessionGDK->GetMpsdImpl()->OnMultiplayerSubscriptionsLost()
```

<a id="sym-540460"></a>

## FOnlineSessionMpsdGDK::OnMultiplayerConnectionIdChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3559 · function

```
void FOnlineSessionMpsdGDK::OnMultiplayerConnectionIdChanged()
```

AST · строки 3559–3578

```
3561 Объявляет — FScopeLock Lock(&SessionLock);
3562 Перебор — for (const FNamedOnlineSessionRef& CurrentSession : Sessions)
3564   Если (FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(CurrentSession->SessionInfo))
3566     Объявляет — FGDKMultiplayerSessionHandle GDKMultiplayerSessionHandle = GDKInfo->GetLastDiffedMultiplayerSession();
3569     Объявляет — bool bIsActive = true;
3570     Вызывает SetCurrentUserActive(GDKMultiplayerSessionHandle, bIsActive)
3572     Если (FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKMultiplayerSessionHandle))
3574       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKSafeWriteSession>(GDKSubsystem, TEXT("FOnlineAsyncTaskGDKSafeWriteSession"), GDKContext, CurrentSession->SessionName, GDKMultiplayerSessionHandle)
```

<a id="sym-540461"></a>

## FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3581 · function

```
void FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost()
```

AST · строки 3581–3615

```
3583 Если (!bHandleXblSubscriptionLost)
3585   Завершает вызов без значения
3588 Вызывает check(IsInGameThread())
3590 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost - game thread"))
3591 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("  Connection to multiplayer service lost. Destroying session objects."))
3594 Если (!bIsDestroyingSessions)
3596   Объявляет — FScopeLock Lock(&SessionLock);
3597   Если (Sessions.Num() > 0)
3599     Записывает в bIsDestroyingSessions значение true
3601     Записывает в OnSubscriptionLostDestroyCompleteDelegateHandle значение GDKSubsystem->GetSessionInterfaceGDK()->AddOnDestroySessionCompleteDelegate_Handle(OnSubscriptionLostDestroyCompleteDelegate)
3603     Объявляет — TArray<FNamedOnlineSessionRef> SessionsCopy = Sessions;
3604     Перебор — for (const FNamedOnlineSessionRef& CurrentSession : SessionsCopy)
3606       Вызывает DestroySession(CurrentSession->SessionName)
3611 Если (!bIsDestroyingSessions)
3613   Вызывает GDKSubsystem->RecreateGDKContextOnSubscriptionLost()
```

<a id="sym-540462"></a>

## FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3617 · function

```
void FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 3617–3640

```
3619 Объявляет — FScopeLock Lock(&SessionLock);
3620 Если (Sessions.Num() == 0 || !bWasSuccessful)
3622   Если (Sessions.Num() == 0)
3624     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete - all sessions destroyed."))
3626   Иначе
3626     Если (!bWasSuccessful)
3629       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete - couldn't destroy session %s."), *SessionName.ToString())
3632   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->ClearOnDestroySessionCompleteDelegate_Handle(OnSubscriptionLostDestroyCompleteDelegateHandle)
3633   Записывает в bIsDestroyingSessions значение false
3637   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSessionMpsdGDK_OnSubscriptionLostDestroyComplete_Delegate)
3638   Вызывает GDKSubsystem->GetSessionInterfaceGDK()->TriggerOnSessionFailureDelegates(*FUniqueNetIdGDK::EmptyId(), ESessionFailure::ServiceConnectionLost)
```

<a id="sym-540463"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3642 · function

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

AST · строки 3642–3664

```
3644 Вызывает check(IsInGameThread())
3646 Объявляет — FScopeLock Lock(&SessionLock);
3648 Перебор — for (FNamedOnlineSessionRef& CurrentSession : Sessions)
3650   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(CurrentSession->SessionInfo);
3651   Если (!GDKInfo.IsValid())
3653     Переходит к следующей итерации — continue;
3656   Если (GDKInfo->GetGDKMultiplayerSessionRef() && FOnlineSubsystemGDK::AreSessionReferencesEqual(GDKInfo->GetGDKMultiplayerSessionRef(), GDKSessionRef))
3659     Возвращает &CurrentSession.Get()
3663 Возвращает nullptr
```

<a id="sym-540464"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3666 · function

```
TOptional<FName> FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

AST · строки 3666–3686

```
3668 Объявляет — FScopeLock Lock(&SessionLock);
3670 Перебор — for (const FNamedOnlineSessionRef& CurrentSession : Sessions)
3672   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(CurrentSession->SessionInfo);
3673   Если (!GDKInfo.IsValid())
3675     Переходит к следующей итерации — continue;
3678   Если (XblMultiplayerSessionReferenceIsValid(GDKInfo->GetGDKMultiplayerSessionRef()) && FOnlineSubsystemGDK::AreSessionReferencesEqual(GDKInfo->GetGDKMultiplayerSessionRef(), GDKSessionRef))
3681     Возвращает CurrentSession->SessionName
3685 Возвращает TOptional<FName>()
```

<a id="sym-540465"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3688 · function

```
TOptional<FName> FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionHandle(const FGDKMultiplayerSessionHandle & GDKSession)
```

AST · строки 3688–3707

```
3690 Объявляет — FScopeLock Lock(&SessionLock);
3692 Перебор — for (const FNamedOnlineSessionRef& CurrentSession : Sessions)
3694   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(CurrentSession->SessionInfo);
3695   Если (!GDKInfo.IsValid())
3697     Переходит к следующей итерации — continue;
3700   Если (GDKInfo->GetGDKMultiplayerSession() == GDKSession)
3702     Возвращает CurrentSession->SessionName
3706 Возвращает TOptional<FName>()
```

<a id="sym-540466"></a>

## FOnlineSessionMpsdGDK::GetSessionInfoForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3709 · function

```
FOnlineSessionInfoMpsdGDKPtr FOnlineSessionMpsdGDK::GetSessionInfoForGDKSessionRef(const XblMultiplayerSessionReference & GDKSessionRef)
```

AST · строки 3709–3729

```
3711 Объявляет — FScopeLock Lock(&SessionLock);
3713 Перебор — for (auto& CurrentSession : Sessions)
3715   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(CurrentSession->SessionInfo);
3716   Если (!GDKInfo.IsValid())
3718     Переходит к следующей итерации — continue;
3721   Если (XblMultiplayerSessionReferenceIsValid(GDKInfo->GetGDKMultiplayerSessionRef()) && FOnlineSubsystemGDK::AreSessionReferencesEqual(GDKInfo->GetGDKMultiplayerSessionRef(), &GDKSessionRef))
3724     Возвращает GDKInfo
3728 Возвращает nullptr
```

<a id="sym-540467"></a>

## FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.cpp, строка 3731 · function

```
TSharedPtr<FInternetAddr> FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64(const FString & DeviceAddressBase64)
```

AST · строки 3731–3759

```
3733 Объявляет — FString IPAddr;
3734 Объявляет — bool bDecoded = FBase64::Decode(DeviceAddressBase64, IPAddr);
3736 Вызывает UE_CLOG_ONLINE_SESSION(!bDecoded, Warning, TEXT("FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64 Decode failed"))
3737 Если (bDecoded)
3739   Объявляет — FString Addr, Port;
3740   Объявляет — bool bSplit = IPAddr.Split(TEXT(":"), &Addr, &Port, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
3742   Вызывает UE_CLOG_ONLINE_SESSION(!bSplit, Warning, TEXT("FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64 Split failed"))
3743   Если (bSplit)
3745     Объявляет — bool Valid = true;
3747     Объявляет — TSharedRef<FInternetAddr> HostAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
3748     Вызывает HostAddr->SetIp(*Addr, Valid)
3749     Вызывает HostAddr->SetPort(FCString::Atoi(*Port))
3751     Вызывает check(Valid)
3752     Если (Valid)
3754       Возвращает HostAddr
3758 Возвращает TSharedPtr<FInternetAddr>()
```

<a id="sym-540468"></a>

## OnlineSessionGDK::Errors::HResultError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 33 · function

```
FOnlineError OnlineSessionGDK::Errors::HResultError(int32 InCode)
```

AST · строки 33–33

```
33 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), InCode))
```

<a id="sym-540469"></a>

## FOnlineSessionMpsdGDK::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 50 · prototype

```
void FOnlineSessionMpsdGDK::Initialize()
```

[Разбор связанной реализации](symbols-0541.md#sym-540322)

Комментарий исходника

```
Performs common constructor operations.
```

<a id="sym-540470"></a>

## FOnlineSessionMpsdGDK::TickPendingInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 56 · prototype

```
void FOnlineSessionMpsdGDK::TickPendingInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540433)

Комментарий исходника

```
Tick invites captured from launch URI
Waits for a delegate to be listening before triggering
```

<a id="sym-540471"></a>

## FOnlineSessionMpsdGDK::TickPendingSessionUserInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 61 · prototype

```
void FOnlineSessionMpsdGDK::TickPendingSessionUserInvites(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540432)

Комментарий исходника

```
Waits for OnSessionUserInviteAcceptedDelegate to be bound before triggering, if there is data saved
```

<a id="sym-540472"></a>

## FOnlineSessionMpsdGDK::OnInitializationStateChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 64 · prototype

```
void FOnlineSessionMpsdGDK::OnInitializationStateChanged(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540454)

Комментарий исходника

```
Handle initialization flow during matchmaking
```

<a id="sym-540473"></a>

## FOnlineSessionMpsdGDK::OnMemberListChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 67 · prototype

```
void FOnlineSessionMpsdGDK::OnMemberListChanged(FGDKMultiplayerSessionHandle LiveSession,const FName & SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540455)

Комментарий исходника

```
Handle players being added or removed during matchmaking
```

<a id="sym-540474"></a>

## FOnlineSessionMpsdGDK::OnSessionNeedsInitialState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 70 · prototype

```
void FOnlineSessionMpsdGDK::OnSessionNeedsInitialState(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540457)

Комментарий исходника

```
Read and react to any initial state from the MultiplayerSession after creating/joining
```

<a id="sym-540475"></a>

## FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 72 · prototype

```
void FOnlineSessionMpsdGDK::OnSubscriptionLostDestroyComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0541.md#sym-540462)

<a id="sym-540476"></a>

## FOnlineSessionMpsdGDK::SaveSessionInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 85 · prototype

```
void FOnlineSessionMpsdGDK::SaveSessionInvite(FGDKUserHandle AcceptingUser,const XblMultiplayerInviteHandle & SessionHandle)
```

[Разбор связанной реализации](symbols-0541.md#sym-540425)

Комментарий исходника

```
Turns a session handle into a Session, then into an FOnlineSessionSearchResult, then triggers
the OnSessionInviteAccepted delegates.
```

<a id="sym-540477"></a>

## FOnlineSessionMpsdGDK::RegisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 97 · prototype

```
void FOnlineSessionMpsdGDK::RegisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540417)

Комментарий исходника

```
Registers and updates voice data for the given player id

@param PlayerId player to register with the voice subsystem
```

<a id="sym-540478"></a>

## FOnlineSessionMpsdGDK::UnregisterVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 104 · prototype

```
void FOnlineSessionMpsdGDK::UnregisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540418)

Комментарий исходника

```
Unregisters a given player id from the voice subsystem

@param PlayerId player to unregister with the voice subsystem
```

<a id="sym-540479"></a>

## FOnlineSessionMpsdGDK::CleanUpOrphanedSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 107 · prototype

```
void FOnlineSessionMpsdGDK::CleanUpOrphanedSessions(FGDKUserHandle User) const
```

Комментарий исходника

```
Called when signin is complete
```

<a id="sym-540480"></a>

## FOnlineSessionMpsdGDK::FPendingSessionUserInvite::FPendingSessionUserInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 140 · prototype

```
FOnlineSessionMpsdGDK::FPendingSessionUserInvite::FPendingSessionUserInvite(int32 InAcceptingUserIndex,bool InWasSuccessful,TSharedRef<FOnlineSessionSearchResult> InSearchResult,XblMultiplayerInviteHandle InInviteHandle)
```

[Разбор связанной реализации](symbols-0541.md#sym-540317)

<a id="sym-540481"></a>

## FOnlineSessionMpsdGDK::GetHostingPlayerNum

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 158 · prototype

```
int32 FOnlineSessionMpsdGDK::GetHostingPlayerNum(const FUniqueNetId & HostNetId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540340)

Комментарий исходника

```
Get LocalPlayerNum/ControllerId for a Host's netid and -1 on failure
```

<a id="sym-540482"></a>

## FOnlineSessionMpsdGDK::FOnlineSessionMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 170 · prototype

```
FOnlineSessionMpsdGDK::FOnlineSessionMpsdGDK(class FOnlineSubsystemGDK * InSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540318)

Комментарий исходника

```
Constructor.

@param InSubsystem Pointer to the subsystem that created this object.
```

<a id="sym-540483"></a>

## FOnlineSessionMpsdGDK::SaveInviteFromActivation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 176 · prototype

```
void FOnlineSessionMpsdGDK::SaveInviteFromActivation(const FString & ActivationUri)
```

[Разбор связанной реализации](symbols-0541.md#sym-540428)

Комментарий исходника

```
Parses a protocol activation URI. If it was from an accepted invite, begins the invite accepted flow.
@param ActivationUri the protocol activation URI
```

<a id="sym-540484"></a>

## FOnlineSessionMpsdGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 181 · prototype

```
void FOnlineSessionMpsdGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540431)

Комментарий исходника

```
Session tick for various background tasks
```

<a id="sym-540485"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromGDKSessionJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 189 · prototype

```
void FOnlineSessionMpsdGDK::ReadSettingsFromGDKSessionJson(FGDKMultiplayerSessionHandle GDKSession,FOnlineSession & Session,FGDKContextHandle GDKContext=FGDKContextHandle ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540385)

Комментарий исходника

```
Read from GDK session document into UE settings

@param GDKSession the session object to read settings from
@param SessionSettings the settings object to write to
```

<a id="sym-540486"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromGDKSearchHandleJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 197 · prototype

```
void FOnlineSessionMpsdGDK::ReadSettingsFromGDKSearchHandleJson(FGDKMultiplayerSearchHandle SearcHandle,FOnlineSession & Session,FGDKContextHandle GDKContext=FGDKContextHandle ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540386)

Комментарий исходника

```
Read from GDK session search handle into UE settings

@param GDKSession the session object to read settings from
@param SessionSettings the settings object to write to
```

<a id="sym-540487"></a>

## FOnlineSessionMpsdGDK::ReadSettingsFromJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 198 · prototype

```
void FOnlineSessionMpsdGDK::ReadSettingsFromJson(FString & Json,FOnlineSession & Session,FSessionSettings & NewSettings,FGDKContextHandle GDKContext=FGDKContextHandle ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540387)

<a id="sym-540488"></a>

## FOnlineSessionMpsdGDK::WriteSettingsToGDKJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 208 · prototype

```
bool FOnlineSessionMpsdGDK::WriteSettingsToGDKJson(const FOnlineSessionSettings & UpdatedSessionSettings,FGDKMultiplayerSessionHandle LiveSession,FGDKUserHandle HostUser,FOnlineSubsystemGDK * GDKSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540392)

Комментарий исходника

```
Write from UE settings into Live document (note that this does not write the session back to Live; caller should)

@param UpdatedSessionSettings the settings object to read from
@param LiveSession the session object to write to
@param HostUser the user to mark as the intended host (optional)
@param GDKSubsystem the subsystem to use for any necessary operations
@return True if the session settings/host were different than the current LiveSession object
```

<a id="sym-540489"></a>

## FOnlineSessionMpsdGDK::ExtractJsonMemberSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 216 · prototype

```
void FOnlineSessionMpsdGDK::ExtractJsonMemberSettings(FGDKMultiplayerSessionHandle GDKSession,FString & OutJsonString)
```

[Разбор связанной реализации](symbols-0541.md#sym-540388)

Комментарий исходника

```
Extract one FString that contains all the members settings

@param LiveSession the session object to read from
@param OutJsonString the string to write to
```

<a id="sym-540490"></a>

## FOnlineSessionMpsdGDK::UpdateMatchMembersJson

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 219 · prototype

```
void FOnlineSessionMpsdGDK::UpdateMatchMembersJson(FSessionSettings & UpdatedSettings,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540389)

Комментарий исходника

```
Replaces the JSON member list in UpdatedSettings with the latest from MPSDSession
```

<a id="sym-540491"></a>

## FOnlineSessionMpsdGDK::UpdateMatchMembers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 222 · prototype

```
void FOnlineSessionMpsdGDK::UpdateMatchMembers(FOnlineSessionSettings & UpdatedSettings,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540390)

Комментарий исходника

```
Replaces the member list in UpdatedSettings with the latest from MPSDSession
```

<a id="sym-540492"></a>

## FOnlineSessionMpsdGDK::SetCurrentUserActive

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 225 · prototype

```
void FOnlineSessionMpsdGDK::SetCurrentUserActive(FGDKMultiplayerSessionHandle GDKSession,bool bIsActive)
```

[Разбор связанной реализации](symbols-0541.md#sym-540371)

Комментарий исходника

```
Mark the user as active within the session
```

<a id="sym-540493"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 228 · prototype

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

[Разбор связанной реализации](symbols-0541.md#sym-540463)

Комментарий исходника

```
Look up the NamedSession corresponding to a GDK session reference
```

<a id="sym-540494"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 231 · prototype

```
TOptional<FName> FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

[Разбор связанной реализации](symbols-0541.md#sym-540464)

Комментарий исходника

```
Look up the Name of a session corresponding to a GDK session reference
```

<a id="sym-540495"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 234 · prototype

```
TOptional<FName> FOnlineSessionMpsdGDK::GetNamedSessionNameForGDKSessionHandle(const FGDKMultiplayerSessionHandle & GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540465)

Комментарий исходника

```
Look up the Name of a session corresponding to a GDK session handle
```

<a id="sym-540496"></a>

## FOnlineSessionMpsdGDK::GetSessionInfoForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 237 · prototype

```
FOnlineSessionInfoMpsdGDKPtr FOnlineSessionMpsdGDK::GetSessionInfoForGDKSessionRef(const XblMultiplayerSessionReference & GDKSessionRef)
```

[Разбор связанной реализации](symbols-0541.md#sym-540466)

Комментарий исходника

```
Look up the SessionInfo corresponding to a GDK session reference
```

<a id="sym-540497"></a>

## FOnlineSessionMpsdGDK::SetHostDeviceTokenSynchronous

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 240 · prototype

```
FGDKMultiplayerSessionHandle FOnlineSessionMpsdGDK::SetHostDeviceTokenSynchronous(int32 UserNum,FName SessionName,FGDKMultiplayerSessionHandle GDKSession,FGDKContextHandle Context)
```

Комментарий исходника

```
Set me as the host using a host device token, does nothing if token already set. Synchronous, so only use from lambda
```

<a id="sym-540498"></a>

## FOnlineSessionMpsdGDK::GetCurrentUserFromSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 244 · prototype

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetCurrentUserFromSession(FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540350)

Комментарий исходника

```
Get my info from a session
```

<a id="sym-540499"></a>

## FOnlineSessionMpsdGDK::DetermineSessionHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 247 · prototype

```
void FOnlineSessionMpsdGDK::DetermineSessionHost(FName Session,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540415)

Комментарий исходника

```
work out who we want as host and set it in the named session
```

<a id="sym-540500"></a>

## FOnlineSessionMpsdGDK::GetMemberFromDeviceToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 250 · prototype

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetMemberFromDeviceToken(FGDKMultiplayerSessionHandle GDKSession,const FString & DeviceToken)
```

[Разбор связанной реализации](symbols-0541.md#sym-540416)

Комментарий исходника

```
Get member from device token
```

<a id="sym-540501"></a>

## FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 253 · prototype

```
TSharedPtr<FInternetAddr> FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64(const FString & DeviceAddressBase64)
```

[Разбор связанной реализации](symbols-0541.md#sym-540467)

Комментарий исходника

```
Turns a base64 secure device address into an FInternetAddr
```

<a id="sym-540502"></a>

## FOnlineSessionMpsdGDK::GetLocalBase64Addr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 256 · prototype

```
FString FOnlineSessionMpsdGDK::GetLocalBase64Addr()
```

[Разбор связанной реализации](symbols-0541.md#sym-540419)

Комментарий исходника

```
Gets the local ip address and returns as a base64 encoded string.
```

<a id="sym-540503"></a>

## FOnlineSessionMpsdGDK::CreateSearchResultFromSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 259 · prototype

```
FOnlineSessionSearchResult FOnlineSessionMpsdGDK::CreateSearchResultFromSession(FGDKMultiplayerSessionHandle GDKSession,const FString & HostDisplayName,FGDKContextHandle GDKContext=FGDKContextHandle ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540423)

Комментарий исходника

```
Uses data from a MultiplayerSession to initialize an FOnlineSessionSearchResult.
```

<a id="sym-540504"></a>

## FOnlineSessionMpsdGDK::CreateSearchResultFromSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 265 · prototype

```
FOnlineSessionSearchResult FOnlineSessionMpsdGDK::CreateSearchResultFromSearchHandle(FGDKMultiplayerSearchHandle SearchHandle,const FString & HostDisplayName,FGDKContextHandle GDKContext=FGDKContextHandle ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540422)

Комментарий исходника

```
Uses data from a MultiplayerSession Search handle to initialize an FOnlineSessionSearchResult.
```

<a id="sym-540505"></a>

## FOnlineSessionMpsdGDK::GetGDKSessionHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 271 · prototype

```
const XblMultiplayerSessionMember * FOnlineSessionMpsdGDK::GetGDKSessionHost(FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540421)

Комментарий исходника

```
Returns the host of a session, or null if there is no host.
```

<a id="sym-540506"></a>

## FOnlineSessionMpsdGDK::IsConsoleHost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 275 · prototype

```
bool FOnlineSessionMpsdGDK::IsConsoleHost(FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540430)

Комментарий исходника

```
Returns true if the local console is the host of the session
```

<a id="sym-540507"></a>

## FOnlineSessionMpsdGDK::SessionReferenceToUri

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 277 · prototype

```
FString FOnlineSessionMpsdGDK::SessionReferenceToUri(const XblMultiplayerSessionReference & MultiplayerReference)
```

[Разбор связанной реализации](symbols-0541.md#sym-540320)

<a id="sym-540508"></a>

## FOnlineSessionMpsdGDK::CanUserJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 281 · prototype

```
bool FOnlineSessionMpsdGDK::CanUserJoinSession(FGDKUserHandle JoiningUser,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540450)

Комментарий исходника

```
Returns true if the session has either an open slot or a slot reserved for the user.
```

<a id="sym-540509"></a>

## FOnlineSessionMpsdGDK::GetLiveSessionRestrictionFromSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 286 · prototype

```
XblMultiplayerSessionRestriction FOnlineSessionMpsdGDK::GetLiveSessionRestrictionFromSettings(const FOnlineSessionSettings & SessionSettings)
```

Комментарий исходника

```
Returns what the Multiplayer Session restriction should be based on session settings
```

<a id="sym-540510"></a>

## FOnlineSessionMpsdGDK::AreInvitesAndJoinViaPresenceAllowed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 289 · prototype

```
bool FOnlineSessionMpsdGDK::AreInvitesAndJoinViaPresenceAllowed(const FOnlineSessionSettings & OnlineSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540325)

Комментарий исходника

```
Returns true if this session allows invites and join in presence
```

<a id="sym-540511"></a>

## FOnlineSessionMpsdGDK::GetSubscriptionType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 292 · prototype

```
XblMultiplayerSessionChangeTypes FOnlineSessionMpsdGDK::GetSubscriptionType(const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540370)

Комментарий исходника

```
Determine the SessionChangeType for the specified settings
```

<a id="sym-540512"></a>

## FOnlineSessionMpsdGDK::OnMultiplayerConnectionIdChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 295 · prototype

```
void FOnlineSessionMpsdGDK::OnMultiplayerConnectionIdChanged()
```

[Разбор связанной реализации](symbols-0541.md#sym-540460)

Комментарий исходника

```
Update to new connection id for sessions
```

<a id="sym-540513"></a>

## FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 298 · prototype

```
void FOnlineSessionMpsdGDK::OnMultiplayerSubscriptionsLost()
```

[Разбор связанной реализации](symbols-0541.md#sym-540461)

Комментарий исходника

```
On subscription loss, fire appropriate delegate after cleaning up the sessions.
```

<a id="sym-540514"></a>

## FOnlineSessionMpsdGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 319 · prototype

```
FNamedOnlineSessionRef FOnlineSessionMpsdGDK::AddNamedSessionRef(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540408)

<a id="sym-540515"></a>

## FOnlineSessionMpsdGDK::AddNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 320 · prototype

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540409)

<a id="sym-540516"></a>

## FOnlineSessionMpsdGDK::AddNamedSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 321 · prototype

```
FNamedOnlineSessionRef FOnlineSessionMpsdGDK::AddNamedSessionRef(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540410)

<a id="sym-540517"></a>

## FOnlineSessionMpsdGDK::~FOnlineSessionMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 327 · prototype

```
FOnlineSessionMpsdGDK::~FOnlineSessionMpsdGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540321)

<a id="sym-540518"></a>

## FOnlineSessionMpsdGDK::CreateSessionIdFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 330 · prototype

```
FUniqueNetIdPtr FOnlineSessionMpsdGDK::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0541.md#sym-540402)

Комментарий исходника

```
IOnlineSession interface
```

<a id="sym-540519"></a>

## FOnlineSessionMpsdGDK::GetNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 331 · prototype

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::GetNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540403)

<a id="sym-540520"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionPtr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 332 · prototype

```
FNamedOnlineSessionPtr FOnlineSessionMpsdGDK::GetNamedSessionPtr(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540404)

<a id="sym-540521"></a>

## FOnlineSessionMpsdGDK::RemoveNamedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 333 · prototype

```
void FOnlineSessionMpsdGDK::RemoveNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540405)

<a id="sym-540522"></a>

## FOnlineSessionMpsdGDK::HasPresenceSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 334 · prototype

```
bool FOnlineSessionMpsdGDK::HasPresenceSession() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540406)

<a id="sym-540523"></a>

## FOnlineSessionMpsdGDK::GetSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 335 · prototype

```
EOnlineSessionState::Type FOnlineSessionMpsdGDK::GetSessionState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540411)

<a id="sym-540524"></a>

## FOnlineSessionMpsdGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 336 · prototype

```
bool FOnlineSessionMpsdGDK::CreateSession(int32 HostingPlayerControllerIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540326)

<a id="sym-540525"></a>

## FOnlineSessionMpsdGDK::CreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 337 · prototype

```
bool FOnlineSessionMpsdGDK::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540328)

<a id="sym-540526"></a>

## FOnlineSessionMpsdGDK::StartSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 338 · prototype

```
bool FOnlineSessionMpsdGDK::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540394)

<a id="sym-540527"></a>

## FOnlineSessionMpsdGDK::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 339 · prototype

```
bool FOnlineSessionMpsdGDK::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-540380)

<a id="sym-540528"></a>

## FOnlineSessionMpsdGDK::EndSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 340 · prototype

```
bool FOnlineSessionMpsdGDK::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540395)

<a id="sym-540529"></a>

## FOnlineSessionMpsdGDK::DestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 341 · prototype

```
bool FOnlineSessionMpsdGDK::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540396)

<a id="sym-540530"></a>

## FOnlineSessionMpsdGDK::IsPlayerInSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 342 · prototype

```
bool FOnlineSessionMpsdGDK::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540332)

<a id="sym-540531"></a>

## FOnlineSessionMpsdGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 343 · prototype

```
bool FOnlineSessionMpsdGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540341)

<a id="sym-540532"></a>

## FOnlineSessionMpsdGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 344 · prototype

```
bool FOnlineSessionMpsdGDK::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540342)

<a id="sym-540533"></a>

## FOnlineSessionMpsdGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 345 · prototype

```
bool FOnlineSessionMpsdGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540343)

<a id="sym-540534"></a>

## FOnlineSessionMpsdGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 346 · prototype

```
bool FOnlineSessionMpsdGDK::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540333)

<a id="sym-540535"></a>

## FOnlineSessionMpsdGDK::FindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 347 · prototype

```
bool FOnlineSessionMpsdGDK::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540334)

<a id="sym-540536"></a>

## FOnlineSessionMpsdGDK::FindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 348 · prototype

```
bool FOnlineSessionMpsdGDK::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540335)

<a id="sym-540537"></a>

## FOnlineSessionMpsdGDK::CancelFindSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 349 · prototype

```
bool FOnlineSessionMpsdGDK::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0541.md#sym-540338)

<a id="sym-540538"></a>

## FOnlineSessionMpsdGDK::PingSearchResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 350 · function

```
bool FOnlineSessionMpsdGDK::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–350

```
350 Возвращает false
```

<a id="sym-540539"></a>

## FOnlineSessionMpsdGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 351 · prototype

```
bool FOnlineSessionMpsdGDK::JoinSession(int32 ControllerIndex,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540344)

<a id="sym-540540"></a>

## FOnlineSessionMpsdGDK::JoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 352 · prototype

```
bool FOnlineSessionMpsdGDK::JoinSession(const FUniqueNetId & UserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540346)

<a id="sym-540541"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 353 · prototype

```
bool FOnlineSessionMpsdGDK::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540351)

<a id="sym-540542"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 354 · prototype

```
bool FOnlineSessionMpsdGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540359)

<a id="sym-540543"></a>

## FOnlineSessionMpsdGDK::FindFriendSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 355 · prototype

```
bool FOnlineSessionMpsdGDK::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0541.md#sym-540361)

<a id="sym-540544"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 356 · prototype

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540362)

<a id="sym-540545"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 357 · prototype

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0541.md#sym-540363)

<a id="sym-540546"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 358 · prototype

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540364)

<a id="sym-540547"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 359 · prototype

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0541.md#sym-540365)

<a id="sym-540548"></a>

## FOnlineSessionMpsdGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 360 · prototype

```
bool FOnlineSessionMpsdGDK::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0541.md#sym-540373)

<a id="sym-540549"></a>

## FOnlineSessionMpsdGDK::GetResolvedConnectString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 361 · prototype

```
bool FOnlineSessionMpsdGDK::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0541.md#sym-540374)

<a id="sym-540550"></a>

## FOnlineSessionMpsdGDK::GetSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 362 · prototype

```
FOnlineSessionSettings * FOnlineSessionMpsdGDK::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540375)

<a id="sym-540551"></a>

## FOnlineSessionMpsdGDK::RegisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 363 · prototype

```
bool FOnlineSessionMpsdGDK::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0541.md#sym-540376)

<a id="sym-540552"></a>

## FOnlineSessionMpsdGDK::RegisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 364 · prototype

```
bool FOnlineSessionMpsdGDK::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-540377)

<a id="sym-540553"></a>

## FOnlineSessionMpsdGDK::UnregisterPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 365 · prototype

```
bool FOnlineSessionMpsdGDK::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540378)

<a id="sym-540554"></a>

## FOnlineSessionMpsdGDK::UnregisterPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 366 · prototype

```
bool FOnlineSessionMpsdGDK::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0541.md#sym-540379)

<a id="sym-540555"></a>

## FOnlineSessionMpsdGDK::RegisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 367 · prototype

```
void FOnlineSessionMpsdGDK::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540439)

<a id="sym-540556"></a>

## FOnlineSessionMpsdGDK::UnregisterLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 368 · prototype

```
void FOnlineSessionMpsdGDK::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540445)

<a id="sym-540557"></a>

## FOnlineSessionMpsdGDK::GetNumSessions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 369 · function

```
int32 FOnlineSessionMpsdGDK::GetNumSessions()
```

Возвращает результат Sessions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает Sessions.Num()
```

<a id="sym-540558"></a>

## FOnlineSessionMpsdGDK::DumpSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 370 · function

```
void FOnlineSessionMpsdGDK::DumpSessionState()
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-540559"></a>

## FOnlineSessionMpsdGDK::CreateSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 372 · prototype

```
void FOnlineSessionMpsdGDK::CreateSearchHandle(const FOnlineSessionSettings & SessionSettings,FGDKMultiplayerSessionHandle GDKSession,FGDKContextHandle GDKContext,const FOnCreateSearchHandleCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540393)

<a id="sym-540560"></a>

## FOnlineSessionMpsdGDK::OnSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 375 · prototype

```
void FOnlineSessionMpsdGDK::OnSessionChanged(FName SessionName,XblMultiplayerSessionChangeTypes Diff)
```

[Разбор связанной реализации](symbols-0541.md#sym-540452)

Комментарий исходника

```
Use task to get session in response to notification
```

<a id="sym-540561"></a>

## FOnlineSessionMpsdGDK::OnHostInvalid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 377 · prototype

```
void FOnlineSessionMpsdGDK::OnHostInvalid(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540456)

<a id="sym-540562"></a>

## FOnlineSessionMpsdGDK::SendSessionInviteToFriends_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 380 · prototype

```
bool FOnlineSessionMpsdGDK::SendSessionInviteToFriends_Internal(FGDKContextHandle GDKContext,FName SessionName,const TArray<uint64> & FriendXuids)
```

[Разбор связанной реализации](symbols-0541.md#sym-540366)

Комментарий исходника

```
Handle sending a session invite to friends
```

<a id="sym-540563"></a>

## FOnlineSessionMpsdGDK::SetUserActiveSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 385 · prototype

```
void FOnlineSessionMpsdGDK::SetUserActiveSessionActivity(const FUniqueNetIdGDK & PlayerId,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540367)

Комментарий исходника

```
Set if this user should have an active multiplayer session or not (nullptr for SessionReference)
```

<a id="sym-540564"></a>

## FOnlineSessionMpsdGDK::StartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 387 · prototype

```
bool FOnlineSessionMpsdGDK::StartCreateSession(const int32 UserIndex,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540412)

<a id="sym-540565"></a>

## FOnlineSessionMpsdGDK::StartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 393 · prototype

```
bool FOnlineSessionMpsdGDK::StartCreateSession(const FUniqueNetId & UserId,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540413)

<a id="sym-540566"></a>

## FOnlineSessionMpsdGDK::InternalStartCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 399 · prototype

```
bool FOnlineSessionMpsdGDK::InternalStartCreateSession(FGDKContextHandle GDKContext,const FOnlineSessionSettings & SessionSettings,const FString & Keyword,const FString & SessionTemplateName,FName SessionName,FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540414)

<a id="sym-540567"></a>

## FOnlineSessionMpsdGDK::GetMemberArray

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 405 · prototype

```
const TSharedRef<TArray<XblMultiplayerSessionMember>> FOnlineSessionMpsdGDK::GetMemberArray(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540420)

<a id="sym-540568"></a>

## FOnlineSessionMpsdGDK::SetHostOnCreatedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 408 · prototype

```
bool FOnlineSessionMpsdGDK::SetHostOnCreatedSession(FGDKMultiplayerSessionHandle GDKSession,uint64 CreatingUserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540331)

Комментарий исходника

```
Sets host on a newly created session
```

<a id="sym-540569"></a>

## FOnlineSessionMpsdGDK::WriteDTLSCertificatesToService

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 410 · prototype

```
void FOnlineSessionMpsdGDK::WriteDTLSCertificatesToService(const TMap<FGuid,TArray<uint8>> & DTLSCertificateDictionary)
```

[Разбор связанной реализации](symbols-0541.md#sym-540319)

<a id="sym-540570"></a>

## FOnlineSessionMpsdGDK::OnQueryActivitiesComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 412 · prototype

```
void FOnlineSessionMpsdGDK::OnQueryActivitiesComplete(const FOnlineError & ErrorResult,const FOnlineGDKActivitiesResultMap & Results,int32 LocalUserNum,FGDKContextHandle GDKContext)
```

[Разбор связанной реализации](symbols-0541.md#sym-540353)

<a id="sym-540571"></a>

## FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 413 · prototype

```
void FOnlineSessionMpsdGDK::OnQueryFriendSessionDetailsComplete(int32 LocalUserNum,bool bSucceeded,const FOnlineSessionSearchResult & SearchResult,FGDKContextHandle GDKContext)
```

[Разбор связанной реализации](symbols-0541.md#sym-540356)

<a id="sym-540572"></a>

## FOnlineSessionMpsdGDK::GetGDKSessionRestrictionFromSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 414 · prototype

```
XblMultiplayerSessionRestriction FOnlineSessionMpsdGDK::GetGDKSessionRestrictionFromSettings(const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0541.md#sym-540451)

<a id="sym-540573"></a>

## FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 415 · prototype

```
void FOnlineSessionMpsdGDK::OnGetSessionForInviteComplete(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & SearchResult,XblMultiplayerInviteHandle InviteHandle,FUniqueNetIdGDKRef UniqueNetId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540436)

<a id="sym-540574"></a>

## FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 416 · prototype

```
FNamedOnlineSession * FOnlineSessionMpsdGDK::GetNamedSessionForGDKSessionRef(XblMultiplayerSessionReference * GDKSessionRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-540575"></a>

## FOnlineSessionMpsdGDK::ClearSessionActivityInProgress

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 421 · function

```
void FOnlineSessionMpsdGDK::ClearSessionActivityInProgress()
```

Выполняет присваивание bHasSessionActivityInProgress из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–421

```
421 Записывает в bHasSessionActivityInProgress значение false
```

<a id="sym-540576"></a>

## FOnlineSessionMpsdGDK::SetUserActiveSessionActivity_Impl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSessionInterfaceMpsdGDK.h, строка 425 · prototype

```
void FOnlineSessionMpsdGDK::SetUserActiveSessionActivity_Impl(const FUniqueNetIdGDK & PlayerId,const bool bWantsToBeInActiveSession,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540369)

Комментарий исходника

```
Actually starts a set/clear multiplayer activity async task
```

<a id="sym-540577"></a>

## OnlineStatsGDKHelpers::GetStatUpdateValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 24 · prototype

```
T OnlineStatsGDKHelpers::GetStatUpdateValue(const FOnlineStatUpdate & StatUpdate)
```

Комментарий исходника

```
template helpers for getting the value of an online stat update
```

<a id="sym-540578"></a>

## OnlineStatsGDKHelpers::GetStatUpdateValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 27 · function

```
double OnlineStatsGDKHelpers::GetStatUpdateValue(const FOnlineStatUpdate & StatUpdate)
```

AST · строки 27–47

```
29 Выбор ветви — switch (StatUpdate.GetType())
31   Ветка EOnlineKeyValuePairDataType::Float
33     Объявляет — float Result;
34     Вызывает StatUpdate.GetValue().GetValue(Result)
35     Возвращает Result
38   Ветка EOnlineKeyValuePairDataType::Double
40     Объявляет — double Result;
41     Вызывает StatUpdate.GetValue().GetValue(Result)
42     Возвращает Result
46 Возвращает 0.0
```

<a id="sym-540579"></a>

## OnlineStatsGDKHelpers::GetStatUpdateValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 50 · function

```
int64 OnlineStatsGDKHelpers::GetStatUpdateValue(const FOnlineStatUpdate & StatUpdate)
```

AST · строки 50–70

```
52 Выбор ветви — switch (StatUpdate.GetType())
54   Ветка EOnlineKeyValuePairDataType::Int32
56     Объявляет — int32 Result;
57     Вызывает StatUpdate.GetValue().GetValue(Result)
58     Возвращает Result
61   Ветка EOnlineKeyValuePairDataType::Int64
63     Объявляет — int64 Result;
64     Вызывает StatUpdate.GetValue().GetValue(Result)
65     Возвращает Result
69 Возвращает 0
```

<a id="sym-540580"></a>

## OnlineStatsGDKHelpers::GetStatUpdateValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 73 · function

```
uint64 OnlineStatsGDKHelpers::GetStatUpdateValue(const FOnlineStatUpdate & StatUpdate)
```

AST · строки 73–93

```
75 Выбор ветви — switch (StatUpdate.GetType())
77   Ветка EOnlineKeyValuePairDataType::UInt32
79     Объявляет — uint32 Result;
80     Вызывает StatUpdate.GetValue().GetValue(Result)
81     Возвращает Result
84   Ветка EOnlineKeyValuePairDataType::UInt64
86     Объявляет — uint64 Result;
87     Вызывает StatUpdate.GetValue().GetValue(Result)
88     Возвращает Result
92 Возвращает 0
```

<a id="sym-540581"></a>

## OnlineStatsGDKHelpers::GetStatUpdateValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 96 · function

```
FString OnlineStatsGDKHelpers::GetStatUpdateValue(const FOnlineStatUpdate & StatUpdate)
```

AST · строки 96–104

```
98 Объявляет — FString Result;
99 Если (StatUpdate.GetType() == EOnlineKeyValuePairDataType::String)
101   Вызывает StatUpdate.GetValue().GetValue(Result)
103 Возвращает Result
```

<a id="sym-540582"></a>

## FOnlineGDKStatsCache::GetUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 109 · function

```
TArray<FUniqueNetIdRef> FOnlineGDKStatsCache::GetUsers()
```

AST · строки 109–116

```
111 Объявляет — TArray<FUniqueNetIdRef> Result;
113 Вызывает CachedUserStats.GetKeys(Result)
115 Возвращает Result
```

<a id="sym-540583"></a>

## FOnlineGDKStatsCache::GetStatsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 118 · function

```
const FOnlineStatsUserStats * FOnlineGDKStatsCache::GetStatsForUser(const FUniqueNetIdRef UserId) const
```

AST · строки 118–123

```
120 Объявляет — const FOnlineStatsUserStats* Result = CachedUserStats.Find(UserId);
122 Возвращает Result
```

<a id="sym-540584"></a>

## FOnlineGDKStatsCache::AddUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 125 · function

```
void FOnlineGDKStatsCache::AddUser(const FUniqueNetIdRef UserId)
```

AST · строки 125–132

```
127 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
128 Если (!UserStats)
130   Вызывает CachedUserStats.Add(UserId, FOnlineStatsUserStats(UserId))
```

<a id="sym-540585"></a>

## FOnlineGDKStatsCache::AddStatForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 134 · function

```
void FOnlineGDKStatsCache::AddStatForUser(const FUniqueNetIdRef UserId,const FString & StatName,const FOnlineStatValue & StatValue)
```

AST · строки 134–145

```
136 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
137 Если (UserStats)
139   Объявляет — FOnlineStatValue* UserStatValue = UserStats->Stats.Find(StatName);
140   Если (!UserStatValue)
142     Вызывает UserStats->Stats.Add(StatName, StatValue)
```

<a id="sym-540586"></a>

## FOnlineGDKStatsCache::DeleteUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 147 · function

```
void FOnlineGDKStatsCache::DeleteUser(const FUniqueNetIdRef UserId)
```

Передаёт управление CachedUserStats.Remove с аргументами UserId. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает CachedUserStats.Remove(UserId)
```

<a id="sym-540587"></a>

## FOnlineGDKStatsCache::DeleteStatForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 152 · function

```
void FOnlineGDKStatsCache::DeleteStatForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr)
```

AST · строки 152–159

```
154 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
155 Если (UserStats)
157   Вызывает UserStats->Stats.Remove(StatNameStr)
```

<a id="sym-540588"></a>

## FOnlineGDKStatsCache::DeleteStatsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 161 · function

```
void FOnlineGDKStatsCache::DeleteStatsForUser(const FUniqueNetIdRef UserId)
```

AST · строки 161–168

```
163 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
164 Если (UserStats)
166   Вызывает UserStats->Stats.Empty()
```

<a id="sym-540589"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 171 · function

```
double FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

Границы Ctags · строки 171–179

```
173 Объявляет — double ReturnValue = 0.0f;
174 Если (StatValue)
176   Вызывает StatValue->GetValue(ReturnValue)
178 Возвращает ReturnValue
```

<a id="sym-540590"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 182 · function

```
int64 FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

Границы Ctags · строки 182–190

```
184 Объявляет — int64 ReturnValue = 0;
185 Если (StatValue)
187   Вызывает StatValue->GetValue(ReturnValue)
189 Возвращает ReturnValue
```

<a id="sym-540591"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 193 · function

```
uint64 FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

Границы Ctags · строки 193–201

```
195 Объявляет — uint64 ReturnValue = 0;
196 Если (StatValue)
198   Вызывает StatValue->GetValue(ReturnValue)
200 Возвращает ReturnValue
```

<a id="sym-540592"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 204 · function

```
FString FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

Границы Ctags · строки 204–212

```
206 Объявляет — FString ReturnValue;
207 Если (StatValue)
209   Вызывает StatValue->GetValue(ReturnValue)
211 Возвращает ReturnValue
```

<a id="sym-540593"></a>

## FOnlineGDKStatsCache::GetStatValueForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 215 · function

```
T FOnlineGDKStatsCache::GetStatValueForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr)
```

AST · строки 215–225

```
217 Объявляет — FOnlineStatValue* StatValue = nullptr;
218 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
219 Если (UserStats)
221   Записывает в StatValue значение UserStats->Stats.Find(StatNameStr)
224 Возвращает GetStatValue<T>(StatValue)
```

<a id="sym-540594"></a>

## FOnlineGDKStatsCache::SetStatValueForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 228 · function

```
void FOnlineGDKStatsCache::SetStatValueForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr,T Value)
```

AST · строки 228–239

```
230 Объявляет — FOnlineStatsUserStats* UserStats = CachedUserStats.Find(UserId);
231 Если (UserStats)
233   Вызывает UserStats->Stats.Add(StatNameStr, FOnlineStatValue(Value))
235 Иначе
237   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("User %s not found when trying to set stat %s"), *UserId->ToDebugString(), *StatNameStr)
```

<a id="sym-540595"></a>

## FOnlineGDKStatsCache::ApplyStatModification

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 242 · function

```
bool FOnlineGDKStatsCache::ApplyStatModification(const FUniqueNetIdRef UserId,const FString & StatName,const FOnlineStatUpdate & StatUpdate,bool & bOutHasUpdatedStat)
```

AST · строки 242–307

```
244 Объявляет — bool bNeedsUpdate = false;
245 Объявляет — bool bSuccess = false;
247 Объявляет — T UpdateValue = OnlineStatsGDKHelpers::GetStatUpdateValue<T>(StatUpdate);
249 Выбор ветви — switch (StatUpdate.GetModificationType())
251   Ветка FOnlineStatUpdate::EOnlineStatModificationType::Sum
253     Если (StatUpdate.GetValue().IsNumeric())
255       Объявляет — T CurrentValue = GetStatValueForUser<T>(UserId, StatName);
257       Обновляет UpdateValue операцией += с CurrentValue
258       Записывает в bNeedsUpdate значение true
259       Записывает в bSuccess значение true
262     Выходит из ближайшего цикла или switch — break;
264   Ветка FOnlineStatUpdate::EOnlineStatModificationType::Set
266     Записывает в bNeedsUpdate значение true
267     Записывает в bSuccess значение true
269     Выходит из ближайшего цикла или switch — break;
271   Ветка FOnlineStatUpdate::EOnlineStatModificationType::Largest
273     Если (StatUpdate.GetValue().IsNumeric())
275       Объявляет — T CurrentValue = GetStatValueForUser<T>(UserId, StatName);
276       Записывает в bNeedsUpdate значение (UpdateValue > CurrentValue)
277       Записывает в bSuccess значение true
280     Выходит из ближайшего цикла или switch — break;
282   Ветка FOnlineStatUpdate::EOnlineStatModificationType::Smallest
284     Если (StatUpdate.GetValue().IsNumeric())
286       Объявляет — T CurrentValue = GetStatValueForUser<T>(UserId, StatName);
287       Записывает в bNeedsUpdate значение (UpdateValue < CurrentValue)
288       Записывает в bSuccess значение true
291     Выходит из ближайшего цикла или switch — break;
293   Ветка default
295     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Unsupported stat modification type: %d for stat %s"), (int)StatUpdate.GetModificationType(), *StatName)
297     Выходит из ближайшего цикла или switch — break;
300 Записывает в bOutHasUpdatedStat значение bNeedsUpdate
301 Если (bNeedsUpdate)
303   Вызывает SetStatValueForUser<T>(UserId, StatName, UpdateValue)
306 Возвращает bSuccess
```

<a id="sym-540596"></a>

## FOnlineStatsGDK::FOnlineStatsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 309 · function

```
FOnlineStatsGDK::FOnlineStatsGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 309–323

```
310 Инициализирует — : GDKSubsystem(InSubsystem) , StatsMode(EGDKStatsMode::Default)
313 Вызывает InitFromConfig()
315 Записывает в AppInitComplete значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FOnlineStatsGDK::OnEngineInitComplete)
317 Ветка препроцессора — #if WITH_EDITOR
318   Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
319   Вызывает check(Identity.IsValid())
320   Записывает в IdentityPIEUsersRefreshedHandle значение Identity->AddOnPIEUsersRefreshedDelegate_Handle( FOnPIEUsersRefreshedDelegate::CreateRaw(this, &FOnlineStatsGDK::OnEngineInitComplete))
```

<a id="sym-540597"></a>

## FOnlineStatsGDK::~FOnlineStatsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 325 · function

```
FOnlineStatsGDK::~FOnlineStatsGDK()
```

Передаёт управление UnhookEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает UnhookEvents()
```

<a id="sym-540598"></a>

## FOnlineStatsGDK::InitFromConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 330 · function

```
bool FOnlineStatsGDK::InitFromConfig()
```

AST · строки 330–356

```
332 Объявляет — FString StatsModeString;
333 Если (GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("StatsMode"), StatsModeString, GEngineIni))
335   Если (StatsModeString.Contains(TEXT("2013")))
337     Записывает в StatsMode значение EGDKStatsMode::Mode2013
339   Иначе
339     Если (StatsModeString.Contains(TEXT("2017")))
341       Записывает в StatsMode значение EGDKStatsMode::Mode2017
343     Иначе
345       Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("FOnlineStatsLive: invalid configuration value \"%s\" for StatsMode."), *StatsModeString)
348   Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("FOnlineStatsLive: StatsMode set to \"%d\""), static_cast<int32>(StatsMode))
350 Иначе
352   Вызывает UE_LOG_ONLINE_STATS(Log, TEXT("FOnlineStatsLive: No StatsMode set; defaulting StatsMode to \"%d\""), static_cast<int32>(StatsMode))
355 Возвращает true
```

<a id="sym-540599"></a>

## FOnlineStatsGDK::OnEngineInitComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 358 · function

```
void FOnlineStatsGDK::OnEngineInitComplete()
```

AST · строки 358–379

```
361 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
362 Объявляет — TArray<TSharedPtr<FUserOnlineAccount>> UserAccounts = Identity->GetAllUserAccounts();
363 Если (UserAccounts.Num() > 0)
365   Объявляет — TArray<FUniqueNetIdRef> UserIds;
366   Перебор — for (TSharedPtr<FUserOnlineAccount> UserAccount : UserAccounts)
368     Вызывает UserIds.Add(UserAccount->GetUserId())
371   Объявляет — TArray<FString> StatNames;
373   Вызывает QueryStats(UserIds[0], UserIds, StatNames, FOnlineStatsQueryUsersStatsComplete::CreateThreadSafeSP(this, &FOnlineStatsGDK::OnQueryStatsComplete))
378 Вызывает HookEvents()
```

<a id="sym-540600"></a>

## FOnlineStatsGDK::HookEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 381 · function

```
void FOnlineStatsGDK::HookEvents()
```

AST · строки 381–391

```
383 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
384 Вызывает check(Identity.IsValid())
386 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
389   Вызывает UserChanged.Add(Identity->AddOnLoginStatusChangedDelegate_Handle(i, FOnLoginStatusChangedDelegate::CreateThreadSafeSP(this, &FOnlineStatsGDK::OnUserChanged)))
```

<a id="sym-540601"></a>

## FOnlineStatsGDK::UnhookEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 393 · function

```
void FOnlineStatsGDK::UnhookEvents()
```

AST · строки 393–410

```
395 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
396 Вызывает check(Identity.IsValid())
398 Ветка препроцессора — #if WITH_EDITOR
399   Вызывает Identity->ClearOnPIEUsersRefreshedDelegate_Handle(IdentityPIEUsersRefreshedHandle)
402 Объявляет — uint8 CurrIdx = 0;
403 Перебор — for (FDelegateHandle DelegateHandle : UserChanged)
405   Вызывает Identity->ClearOnLoginStatusChangedDelegate_Handle(CurrIdx++, DelegateHandle)
407 Вызывает UserChanged.Empty()
409 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(AppInitComplete)
```

<a id="sym-540602"></a>

## FOnlineStatsGDK::OnUserChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 412 · function

```
void FOnlineStatsGDK::OnUserChanged(int32 GameUserIndex,ELoginStatus::Type PreviousLoginStatus,ELoginStatus::Type LoginStatus,const FUniqueNetId & UserId)
```

AST · строки 412–428

```
414 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
415 Если (Identity.IsValid())
417   Если (LoginStatus == ELoginStatus::LoggedIn)
419     Объявляет — FUniqueNetIdPtr LocalUserId = Identity->GetUniquePlayerId(GameUserIndex);
420     Вызывает QueryStats(LocalUserId.ToSharedRef(), LocalUserId.ToSharedRef(), FOnlineStatsQueryUserStatsComplete::CreateThreadSafeSP(this, &FOnlineStatsGDK::OnQueryStatsComplete))
422   Иначе
424     Объявляет — FUniqueNetIdPtr LocalUserId = Identity->GetUniquePlayerId(GameUserIndex);
425     Вызывает StatsCache.DeleteUser(LocalUserId.ToSharedRef())
```

<a id="sym-540603"></a>

## FOnlineStatsGDK::OnQueryStatsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 430 · function

```
void FOnlineStatsGDK::OnQueryStatsComplete(const FOnlineError & ResultState,const TSharedPtr<const FOnlineStatsUserStats> & QueriedStats)
```

AST · строки 430–439

```
432 Если (QueriedStats.IsValid())
434   Объявляет — TArray<TSharedRef<const FOnlineStatsUserStats>> QueriedStatsArray;
435   Вызывает QueriedStatsArray.Add(QueriedStats.ToSharedRef())
437   Вызывает OnQueryStatsComplete(ResultState, QueriedStatsArray)
```

<a id="sym-540604"></a>

## FOnlineStatsGDK::OnQueryStatsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 441 · function

```
void FOnlineStatsGDK::OnQueryStatsComplete(const FOnlineError & ResultState,const TArray<TSharedRef<const FOnlineStatsUserStats>> & QueriedStats)
```

AST · строки 441–471

```
443 Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("Query finished with Result: %s"), *ResultState.ToLogString())
445 Перебор — for (TSharedRef<const FOnlineStatsUserStats> Entry : QueriedStats)
447   Объявляет — FUniqueNetIdRef EntryAccount = Entry->Account;
449   Вызывает StatsCache.AddUser(EntryAccount)
451   Объявляет — const FOnlineStatsUserStats* UserStats = StatsCache.GetStatsForUser(EntryAccount);
452   Если (UserStats)
454     Объявляет — TArray<FString> StatNames;
455     Вызывает Entry->Stats.GetKeys(StatNames)
456     Перебор — for (const FString& StatName : StatNames)
458       Объявляет — const FOnlineStatValue* StatValue = UserStats->Stats.Find(StatName);
459       Если (StatValue)
461         Объявляет — FOnlineStatUpdate StatUpdate = FOnlineStatUpdate(Entry->Stats[StatName], FOnlineStatUpdate::EOnlineStatModificationType::Set);
462         Вызывает ApplyStatUpdate(EntryAccount, StatName, StatUpdate)
464       Иначе
466         Вызывает StatsCache.AddStatForUser(EntryAccount, StatName, Entry->Stats[StatName])
```

<a id="sym-540605"></a>

## FOnlineStatsGDK::QueryStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 473 · function

```
void FOnlineStatsGDK::QueryStats(const FUniqueNetIdRef LocalUserId,const FUniqueNetIdRef StatsUserId,const FOnlineStatsQueryUserStatsComplete & Delegate)
```

AST · строки 473–504

```
476 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*LocalUserId);
478 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
479 Вызывает check(Identity.IsValid())
480 Объявляет — int32 UserIndex = Identity->GetPlatformUserIdFromUniqueNetId(*LocalUserId);
482 Объявляет — TUniqueNetIdMap<uint64> UserMapping;
483 Объявляет — FGDKUserHandle User = GetUser(*StatsUserId);
484 Объявляет — uint64 GDKUserId;
485 Если (User.IsValid() && SUCCEEDED(XUserGetId(User, &GDKUserId)))
487   Вызывает UserMapping.Add(StatsUserId, GDKUserId)
489 Иначе
491   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s."), *StatsUserId->ToDebugString())
493   Вызывает GDKSubsystem->ExecuteNextTick([Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_QueryStats_Delegate); Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), nullptr); })
499   Завершает вызов без значения
502 Объявляет — auto NewTask = new FOnlineAsyncTaskGDKStatsQuery(GDKSubsystem, GDKContext, UserIndex, UserMapping, Delegate);
503 Вызывает GDKSubsystem->QueueAsyncTask(NewTask, false)
```

<a id="sym-540606"></a>

## FOnlineStatsGDK::QueryStats::__anon3224697e0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 494 · function

```
FOnlineStatsGDK::QueryStats::__anon3224697e0102()
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [Delegate]
495 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_QueryStats_Delegate)
496 Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), nullptr)
```

<a id="sym-540607"></a>

## FOnlineStatsGDK::QueryStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 506 · function

```
void FOnlineStatsGDK::QueryStats(const FUniqueNetIdRef LocalUserId,const TArray<FUniqueNetIdRef> & StatUsers,const TArray<FString> & StatNames,const FOnlineStatsQueryUsersStatsComplete & Delegate)
```

AST · строки 506–540

```
509 Объявляет — FGDKContextHandle GDKContextHandle = GDKSubsystem->GetGDKContext(*LocalUserId);
511 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
512 Вызывает check(Identity.IsValid())
513 Объявляет — int32 UserIndex = Identity->GetPlatformUserIdFromUniqueNetId(*LocalUserId);
515 Объявляет — TUniqueNetIdMap<uint64> UserMapping;
516 Перебор — for (const FUniqueNetIdRef& StatsUserId : StatUsers)
518   Объявляет — FGDKUserHandle StatUser = GetUser(*StatsUserId);
519   Объявляет — uint64 GDKUserId;
520   Если (StatUser.IsValid() && SUCCEEDED(XUserGetId(StatUser, &GDKUserId)))
522     Вызывает UserMapping.Add(StatsUserId, GDKUserId)
524   Иначе
526     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s."), *StatsUserId->ToDebugString())
528     Вызывает GDKSubsystem->ExecuteNextTick([Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_QueryStats_Delegate); Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), TArray<TSharedRef<const FOnlineStatsUserStats>>()); })
534     Переходит к следующей итерации — continue;
538 Объявляет — auto NewTask = new FOnlineAsyncTaskGDKStatsQuery(GDKSubsystem, GDKContextHandle, UserIndex, UserMapping, StatNames, Delegate);
539 Вызывает GDKSubsystem->QueueAsyncTask(NewTask, false)
```

<a id="sym-540608"></a>

## FOnlineStatsGDK::QueryStats::__anon3224697e0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 529 · function

```
FOnlineStatsGDK::QueryStats::__anon3224697e0202()
```

Лямбда AST · строки 529–532

```
528 Захват лямбды — [Delegate]
530 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_QueryStats_Delegate)
531 Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), TArray<TSharedRef<const FOnlineStatsUserStats>>())
```

<a id="sym-540609"></a>

## FOnlineStatsGDK::GetStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 542 · function

```
TSharedPtr<const FOnlineStatsUserStats> FOnlineStatsGDK::GetStats(const FUniqueNetIdRef StatsUserId) const
```

AST · строки 542–572

```
544 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GDKStats_GetStats)
546 Объявляет — FGDKUserHandle User = GetUser(*StatsUserId);
547 Если (!User.IsValid())
549   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s when getting stats."), *StatsUserId->ToDebugString())
550   Возвращает nullptr
554 Объявляет — TSharedRef<FOnlineStatsUserStats> Result = MakeShared<FOnlineStatsUserStats>(StatsUserId);
557 Объявляет — const FOnlineStatsUserStats* UserStats = StatsCache.GetStatsForUser(StatsUserId);
558 Если (UserStats)
560   Перебор — for (TPair<FString, FOnlineStatValue> StatPair : UserStats->Stats)
562     Объявляет — FOnlineStatValue& StatToUpdate = Result->Stats.Add(StatPair.Key);
563     Записывает в StatToUpdate значение StatPair.Value
566 Иначе
568   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("GetStats failed. No cached stats for user %s."), *StatsUserId->ToDebugString())
571 Возвращает Result
```

<a id="sym-540610"></a>

## FOnlineStatsGDK::UpdateStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 574 · function

```
void FOnlineStatsGDK::UpdateStats(const FUniqueNetIdRef LocalUserId,const TArray<FOnlineStatsUserUpdatedStats> & UpdatedUserStats,const FOnlineStatsUpdateStatsComplete & Delegate)
```

AST · строки 574–610

```
576 Объявляет — const auto CompleteNextTick = [this,Delegate]( EOnlineErrorResult Error ) { GDKSubsystem->ExecuteNextTick([Delegate,Error]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_UpdateStats_Delegate); Delegate.ExecuteIfBound(ONLINE_ERROR(Error)); }); };
585 Если (StatsMode != EGDKStatsMode::Mode2017)
587   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("UpdateStats not supported outside Title Statistics (2017) mode."))
588   Вызывает CompleteNextTick(EOnlineErrorResult::NotImplemented)
589   Завершает вызов без значения
593 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
594 Вызывает check(Identity.IsValid())
596 Объявляет — TMap<FUniqueNetIdGDKRef, uint64> GDKUserMapping;
597 Перебор — for (const FOnlineStatsUserUpdatedStats& UpdatedUserStat : UpdatedUserStats)
599   Объявляет — FUniqueNetIdGDKRef GDKId = FUniqueNetIdGDK::Cast(*UpdatedUserStat.Account);
600   Если (!GDKUserMapping.Contains(GDKId))
602     Объявляет — FGDKUserHandle User = Identity->GetUserForUniqueNetId(*GDKId);
603     Вызывает GDKUserMapping.Add(GDKId, GDKId->ToUint64())
608 Объявляет — auto NewTask = new FOnlineAsyncTaskGDKStatsUpdate(GDKSubsystem, GDKSubsystem->GetGDKContext(*LocalUserId), UpdatedUserStats, Delegate, GDKUserMapping);
609 Вызывает GDKSubsystem->QueueAsyncTask(NewTask, false)
```

<a id="sym-540611"></a>

## FOnlineStatsGDK::UpdateStats::__anon3224697e0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 577 · function

```
FOnlineStatsGDK::UpdateStats::__anon3224697e0302( EOnlineErrorResult Error )
```

Лямбда AST · строки 577–583

```
576 Захват лямбды — [this,Delegate]
578 Вызывает GDKSubsystem->ExecuteNextTick([Delegate,Error]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_UpdateStats_Delegate); Delegate.ExecuteIfBound(ONLINE_ERROR(Error)); })
```

<a id="sym-540612"></a>

## FOnlineStatsGDK::UpdateStats::__anon3224697e0302::__anon3224697e0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 579 · function

```
FOnlineStatsGDK::UpdateStats::__anon3224697e0302::__anon3224697e0402()
```

Лямбда AST · строки 579–582

```
578 Захват лямбды — [Delegate,Error]
580 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStatsGDK_UpdateStats_Delegate)
581 Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(Error))
```

<a id="sym-540613"></a>

## FOnlineStatsGDK::ResetStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 613 · function

```
void FOnlineStatsGDK::ResetStats(const FUniqueNetIdRef StatsUserId)
```

AST · строки 613–635

```
615 Если (StatsMode != EGDKStatsMode::Mode2017)
617   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("ResetStats not supported outside Title Statistics (2017) mode."))
618   Завершает вызов без значения
621 Объявляет — FGDKUserHandle User = GetUser(*StatsUserId);
622 Если (!User.IsValid())
624   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s when resetting stats."), *StatsUserId->ToDebugString())
625   Завершает вызов без значения
628 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
629 Если (Identity.IsValid())
631   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\tResetting stats for user %s"), *Identity->GetPlayerNickname(User))
634 Вызывает StatsCache.DeleteStatsForUser(StatsUserId)
```

<a id="sym-540614"></a>

## FOnlineStatsGDK::GetUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 638 · function

```
FGDKUserHandle FOnlineStatsGDK::GetUser(const FUniqueNetId & LocalUserId) const
```

AST · строки 638–654

```
640 Объявляет — FGDKUserHandle User;
642 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
643 Если (Identity.IsValid())
645   Объявляет — FUniqueNetIdGDKRef GDKId = FUniqueNetIdGDK::Cast(LocalUserId);
646   Записывает в User значение Identity->GetUserForUniqueNetId(*GDKId)
647   Если (!User.IsValid())
649     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("%s is not a local user"), *LocalUserId.ToDebugString())
653 Возвращает User
```

<a id="sym-540615"></a>

## FOnlineStatsGDK::ApplyStatUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 656 · function

```
bool FOnlineStatsGDK::ApplyStatUpdate(const FUniqueNetIdRef & User,const FString & StatName,const FOnlineStatUpdate & StatUpdate)
```

AST · строки 656–715

```
658 Объявляет — bool bHasUpdatedStat = false;
659 Объявляет — bool bSuccess = false;
662 Выбор ветви — switch (StatUpdate.GetType())
664   Ветка EOnlineKeyValuePairDataType::Int32
665   Ветка EOnlineKeyValuePairDataType::Int64
667     Записывает в bSuccess значение StatsCache.ApplyStatModification<int64>(User, StatName, StatUpdate, bHasUpdatedStat)
669     Выходит из ближайшего цикла или switch — break;
670   Ветка EOnlineKeyValuePairDataType::UInt32
671   Ветка EOnlineKeyValuePairDataType::UInt64
673     Записывает в bSuccess значение StatsCache.ApplyStatModification<uint64>(User, StatName, StatUpdate, bHasUpdatedStat)
675     Выходит из ближайшего цикла или switch — break;
677   Ветка EOnlineKeyValuePairDataType::Float
678   Ветка EOnlineKeyValuePairDataType::Double
680     Записывает в bSuccess значение StatsCache.ApplyStatModification<double>(User, StatName, StatUpdate, bHasUpdatedStat)
682     Выходит из ближайшего цикла или switch — break;
684   Ветка EOnlineKeyValuePairDataType::String
686     Записывает в bSuccess значение StatsCache.ApplyStatModification<FString>(User, StatName, StatUpdate, bHasUpdatedStat)
688     Выходит из ближайшего цикла или switch — break;
690   Ветка EOnlineKeyValuePairDataType::Bool
692     Если (StatUpdate.GetModificationType() == FOnlineStatUpdate::EOnlineStatModificationType::Set)
694       Объявляет — bool bValue = false;
695       Вызывает StatUpdate.GetValue().GetValue(bValue)
697       Объявляет — FOnlineStatUpdate StatUpdateInteger(bValue ? 1 : 0, StatUpdate.GetModificationType());
698       Записывает в bSuccess значение StatsCache.ApplyStatModification<int64>(User, StatName, StatUpdateInteger, bHasUpdatedStat)
700     Иначе
702       Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Unsupported boolean stat modification type: %d for stat %s"), (int)StatUpdate.GetModificationType(), *StatName)
705     Выходит из ближайшего цикла или switch — break;
707   Ветка default
709     Записывает в bSuccess значение false
710     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Unsupported stat update type: %s"), EOnlineKeyValuePairDataType::ToString(StatUpdate.GetType()))
712     Выходит из ближайшего цикла или switch — break;
714 Возвращает bSuccess
```

<a id="sym-540616"></a>

## FOnlineStatsGDK::CopyStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 717 · function

```
bool FOnlineStatsGDK::CopyStatValue(FOnlineStatValue & OutOnlineStatValue,const char * InStatisticValue,const char * InStatisticType) const
```

AST · строки 717–768

```
721 Объявляет — const FString StatisticType = UTF8_TO_TCHAR(InStatisticType);
722 Объявляет — const FString StatisticValue = UTF8_TO_TCHAR(InStatisticValue);
724 Если (FCString::Strcmp(*StatisticType, TEXT("Int32")) == 0)
726   Вызывает OutOnlineStatValue.SetValue(FCString::Atoi(*StatisticValue))
727   Возвращает true
729 Если (FCString::Strcmp(*StatisticType, TEXT("UInt32")) == 0)
731   Вызывает OutOnlineStatValue.SetValue(FCString::Strtoi(*StatisticValue, nullptr, 10))
732   Возвращает true
734 Если (FCString::Strcmp(*StatisticType, TEXT("Int64")) == 0 || FCString::Strcmp(*StatisticType, TEXT("Integer")) == 0)
737   Вызывает OutOnlineStatValue.SetValue(FCString::Atoi64(*StatisticValue))
738   Возвращает true
740 Если (FCString::Strcmp(*StatisticType, TEXT("UInt64")) == 0)
742   Вызывает OutOnlineStatValue.SetValue(FCString::Strtoui64(*StatisticValue, nullptr, 10))
743   Возвращает true
745 Если (FCString::Strcmp(*StatisticType, TEXT("Float")) == 0)
747   Вызывает OutOnlineStatValue.SetValue(FCString::Atof(*StatisticValue))
748   Возвращает true
750 Если (FCString::Strcmp(*StatisticType, TEXT("Double")) == 0)
752   Вызывает OutOnlineStatValue.SetValue(FCString::Atod(*StatisticValue))
753   Возвращает true
755 Если (FCString::Strcmp(*StatisticType, TEXT("Bool")) == 0)
757   Вызывает OutOnlineStatValue.SetValue(FCString::Strcmp(*StatisticValue, TEXT("False")) != 0)
758   Возвращает true
760 Если (FCString::Strcmp(*StatisticType, TEXT("UnicodeString")) == 0)
762   Вызывает OutOnlineStatValue.SetValue(*StatisticValue)
763   Возвращает true
766 Вызывает OutOnlineStatValue.Empty()
767 Возвращает false
```

<a id="sym-540617"></a>

## FOnlineStatsGDK::HandleExec

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 770 · function

```
bool FOnlineStatsGDK::HandleExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 770–854

```
772 Ветка препроцессора — #if !UE_BUILD_SHIPPING
775   Объявляет — auto ParseLocalUserId = [&](const TCHAR*& Cmd) { FUniqueNetIdPtr LocalUserId; int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false)); TArray<FUniqueNetIdRef> CachedUsers = StatsCache.GetUsers(); if (CachedUsers.IsValidIndex(UserIndex)) { LocalUserId = CachedUsers[UserIndex]; } if (LocalUserId.IsValid()) { FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK(); check(Identity.IsValid()); UE_LOG_ONLINE_STATS(Display, TEXT("--- using user %s ---"), *Identity->GetPlayerNickname(*LocalUserId)); } else { UE_LOG_ONLINE_STATS(Display, TEXT("--- invalid user ---")); } return LocalUserId; };
803   Объявляет — bool bWasHandled = true;
804   Если (FParse::Command(&Cmd, TEXT("USERS")))
806     Вызывает HandleUsersExecCommand()
808   Иначе
808     Если (FParse::Command(&Cmd, TEXT("DUMP")))
810       Объявляет — FUniqueNetIdPtr LocalUserId = ParseLocalUserId(Cmd);
811       Если (LocalUserId.IsValid())
813         Вызывает HandleDumpStatsExecCommand(LocalUserId.ToSharedRef())
816     Иначе
816       Если (FParse::Command(&Cmd, TEXT("SET")))
818         Объявляет — FString StatName = FParse::Token(Cmd,true);
819         Объявляет — FString Value = FParse::Token(Cmd,true);
820         Объявляет — FUniqueNetIdPtr LocalUserId = ParseLocalUserId(Cmd);
821         Если (LocalUserId.IsValid() && !StatName.IsEmpty())
823           Вызывает HandleSetStatExecCommand( LocalUserId.ToSharedRef(), StatName, Value )
826       Иначе
826         Если (FParse::Command(&Cmd, TEXT("DEL")))
828           Объявляет — FString StatName = FParse::Token(Cmd,true);
829           Объявляет — FUniqueNetIdPtr LocalUserId = ParseLocalUserId(Cmd);
830           Если (LocalUserId.IsValid() && !StatName.IsEmpty())
832             Вызывает HandleDeleteStatExecCommand( LocalUserId.ToSharedRef(), StatName )
835         Иначе
835           Если (FParse::Command(&Cmd, TEXT("RESET")))
837             Объявляет — FUniqueNetIdPtr LocalUserId = ParseLocalUserId(Cmd);
838             Если (LocalUserId.IsValid())
840               Вызывает ResetStats(LocalUserId.ToSharedRef())
843           Иначе
845             Вызывает UE_LOG_ONLINE_STATS( Warning, TEXT("Unknown ONLINE STATS command: %s"), *FParse::Token(Cmd,true) )
846             Записывает в bWasHandled значение false
849   Возвращает bWasHandled
850   Ветка препроцессора — #else
851     Возвращает false
```

<a id="sym-540618"></a>

## FOnlineStatsGDK::HandleExec::__anon3224697e0502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 776 · function

```
FOnlineStatsGDK::HandleExec::__anon3224697e0502(const TCHAR*& Cmd)
```

Лямбда AST · строки 776–801

```
775 Захват лямбды — [&]
777 Объявляет — FUniqueNetIdPtr LocalUserId;
779 Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
781 Объявляет — TArray<FUniqueNetIdRef> CachedUsers = StatsCache.GetUsers();
783 Если (CachedUsers.IsValidIndex(UserIndex))
785   Записывает в LocalUserId значение CachedUsers[UserIndex]
788 Если (LocalUserId.IsValid())
790   Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
791   Вызывает check(Identity.IsValid())
793   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("--- using user %s ---"), *Identity->GetPlayerNickname(*LocalUserId))
795 Иначе
797   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("--- invalid user ---"))
800 Возвращает LocalUserId
```

<a id="sym-540619"></a>

## FOnlineStatsGDK::HandleDumpStatsExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 859 · function

```
void FOnlineStatsGDK::HandleDumpStatsExecCommand(const FUniqueNetIdRef LocalUserId)
```

AST · строки 859–877

```
861 Объявляет — FGDKUserHandle User = GetUser(*LocalUserId);
862 Если (!User.IsValid())
864   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s when dumping stats."), *LocalUserId->ToDebugString())
865   Завершает вызов без значения
868 Объявляет — TSharedPtr<const FOnlineStatsUserStats> UserStats = GetStats(LocalUserId);
869 Если (UserStats.IsValid())
871   Перебор — for( auto Stat : UserStats->Stats )
873     Вызывает UE_LOG_ONLINE_STATS( Display, TEXT("\t%-32s %s"), *Stat.Key, *Stat.Value.ToString() )
876 Вызывает UE_LOG_ONLINE_STATS( Display, TEXT("--- done --- ") )
```

<a id="sym-540620"></a>

## FOnlineStatsGDK::HandleSetStatExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 883 · function

```
void FOnlineStatsGDK::HandleSetStatExecCommand(FUniqueNetIdRef LocalUserId,const FString & StatName,const FString & StringValue)
```

AST · строки 883–920

```
885 Если (StatsMode != EGDKStatsMode::Mode2017)
887   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("DeleteStat not supported outside Title Statistics (2017) mode."))
888   Завершает вызов без значения
891 Объявляет — FGDKUserHandle User = GetUser(*LocalUserId);
892 Если (!User.IsValid())
894   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s when setting stat %s."), *LocalUserId->ToDebugString(), *StatName)
895   Завершает вызов без значения
899 Объявляет — FOnlineStatsUserUpdatedStats UpdatedStats(LocalUserId);
900 Если (StringValue.IsNumeric())
902   Объявляет — const double NumericValue = FCString::Atod(*StringValue);
903   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\tSetting \"%s\" to numeric %f   (Current value: %f)"), *StatName, NumericValue, StatsCache.GetStatValueForUser<double>(LocalUserId, StatName))
904   Вызывает UpdatedStats.Stats.Add(StatName, FOnlineStatUpdate(NumericValue, FOnlineStatUpdate::EOnlineStatModificationType::Set))
906 Иначе
908   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\tSetting \"%s\" to string \"%s\"   (Current value=\"%s\")"), *StatName, *StringValue, *StatsCache.GetStatValueForUser<FString>(LocalUserId, StatName))
909   Вызывает UpdatedStats.Stats.Add(StatName, FOnlineStatUpdate(StringValue, FOnlineStatUpdate::EOnlineStatModificationType::Set))
912 Объявляет — TArray<FOnlineStatsUserUpdatedStats> UpdatedUserStats;
913 Вызывает UpdatedUserStats.Add( UpdatedStats )
916 Вызывает UpdateStats( LocalUserId, UpdatedUserStats, FOnlineStatsUpdateStatsComplete::CreateLambda( [this,LocalUserId]( const FOnlineError& ResultState ) { UE_LOG_ONLINE_STATS(Display, TEXT("\tResult state %s"), *ResultState.ToLogString()); }))
```

<a id="sym-540621"></a>

## FOnlineStatsGDK::HandleSetStatExecCommand::__anon3224697e0602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 917 · function

```
FOnlineStatsGDK::HandleSetStatExecCommand::__anon3224697e0602( const FOnlineError& ResultState )
```

Лямбда AST · строки 917–919

```
916 Захват лямбды — [this,LocalUserId]
918 Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\tResult state %s"), *ResultState.ToLogString())
```

<a id="sym-540622"></a>

## FOnlineStatsGDK::HandleDeleteStatExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 924 · function

```
void FOnlineStatsGDK::HandleDeleteStatExecCommand(FUniqueNetIdRef LocalUserId,const FString & StatName)
```

AST · строки 924–946

```
926 Если (StatsMode != EGDKStatsMode::Mode2017)
928   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("DeleteStat not supported outside Title Statistics (2017) mode."))
929   Завершает вызов без значения
932 Объявляет — FGDKUserHandle User = GetUser(*LocalUserId);
933 Если (!User.IsValid())
935   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Invalid user %s when deleting stat %s."), *LocalUserId->ToDebugString(), *StatName)
936   Завершает вызов без значения
939 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
940 Если (Identity.IsValid())
942   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\tDeleting stat %s for user %s"), *StatName, *Identity->GetPlayerNickname(User))
945 Вызывает StatsCache.DeleteStatForUser(LocalUserId, StatName)
```

<a id="sym-540623"></a>

## FOnlineStatsGDK::HandleUsersExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.cpp, строка 950 · function

```
void FOnlineStatsGDK::HandleUsersExecCommand()
```

AST · строки 950–963

```
952 Объявляет — TArray<FUniqueNetIdRef> CachedUsers = StatsCache.GetUsers();
954 Цикл — for (int Index = 0; Index < CachedUsers.Num(); Index++)
956   Объявляет — FGDKUserHandle UserHandle = GetUser(*CachedUsers[Index]);
958   Объявляет — FString Gamertag = GDKSubsystem->GetIdentityGDK()->GetPlayerNickname(UserHandle);
960   Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("\t%-4d %ls"), Index, *Gamertag)
962 Вызывает UE_LOG_ONLINE_STATS(Display, TEXT("--- done ---"))
```

<a id="sym-540624"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 30 · prototype

```
T FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

Комментарий исходника

```
Template helpers to savely get a stat value
```

<a id="sym-540625"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 33 · prototype

```
double FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

[Разбор связанной реализации](symbols-0541.md#sym-540589)

<a id="sym-540626"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 36 · prototype

```
int64 FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

[Разбор связанной реализации](symbols-0541.md#sym-540590)

<a id="sym-540627"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 39 · prototype

```
uint64 FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

[Разбор связанной реализации](symbols-0541.md#sym-540591)

<a id="sym-540628"></a>

## FOnlineGDKStatsCache::GetStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 42 · prototype

```
FString FOnlineGDKStatsCache::GetStatValue(FOnlineStatValue * StatValue)
```

[Разбор связанной реализации](symbols-0541.md#sym-540592)

<a id="sym-540629"></a>

## FOnlineGDKStatsCache::SetStatValueForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 47 · prototype

```
void FOnlineGDKStatsCache::SetStatValueForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr,T Value)
```

[Разбор связанной реализации](symbols-0541.md#sym-540594)

Комментарий исходника

```
Template to safely set a stat value for a given user
```

<a id="sym-540630"></a>

## FOnlineGDKStatsCache::GetStatValueForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 51 · prototype

```
T FOnlineGDKStatsCache::GetStatValueForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr)
```

[Разбор связанной реализации](symbols-0541.md#sym-540593)

Комментарий исходника

```
Template to safely get a stat value for a given user
```

<a id="sym-540631"></a>

## FOnlineGDKStatsCache::ApplyStatModification

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 55 · prototype

```
bool FOnlineGDKStatsCache::ApplyStatModification(const FUniqueNetIdRef UserId,const FString & StatName,const FOnlineStatUpdate & StatUpdate,bool & bOutHasUpdatedStat)
```

[Разбор связанной реализации](symbols-0541.md#sym-540595)

Комментарий исходника

```
Template to safely apply a stat modification
```

<a id="sym-540632"></a>

## FOnlineGDKStatsCache::GetUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 57 · prototype

```
TArray<FUniqueNetIdRef> FOnlineGDKStatsCache::GetUsers()
```

[Разбор связанной реализации](symbols-0541.md#sym-540582)

<a id="sym-540633"></a>

## FOnlineGDKStatsCache::GetStatsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 58 · prototype

```
const FOnlineStatsUserStats * FOnlineGDKStatsCache::GetStatsForUser(const FUniqueNetIdRef UserId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540583)

<a id="sym-540634"></a>

## FOnlineGDKStatsCache::AddUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 59 · prototype

```
void FOnlineGDKStatsCache::AddUser(const FUniqueNetIdRef UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540584)

<a id="sym-540635"></a>

## FOnlineGDKStatsCache::AddStatForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 60 · prototype

```
void FOnlineGDKStatsCache::AddStatForUser(const FUniqueNetIdRef UserId,const FString & StatName,const FOnlineStatValue & StatValue)
```

[Разбор связанной реализации](symbols-0541.md#sym-540585)

<a id="sym-540636"></a>

## FOnlineGDKStatsCache::DeleteUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 62 · prototype

```
void FOnlineGDKStatsCache::DeleteUser(const FUniqueNetIdRef UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540586)

<a id="sym-540637"></a>

## FOnlineGDKStatsCache::DeleteStatForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 63 · prototype

```
void FOnlineGDKStatsCache::DeleteStatForUser(const FUniqueNetIdRef UserId,const FString & StatNameStr)
```

[Разбор связанной реализации](symbols-0541.md#sym-540587)

<a id="sym-540638"></a>

## FOnlineGDKStatsCache::DeleteStatsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 64 · prototype

```
void FOnlineGDKStatsCache::DeleteStatsForUser(const FUniqueNetIdRef UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540588)

<a id="sym-540639"></a>

## FOnlineStatsGDK::InitFromConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 81 · prototype

```
bool FOnlineStatsGDK::InitFromConfig()
```

[Разбор связанной реализации](symbols-0541.md#sym-540598)

<a id="sym-540640"></a>

## FOnlineStatsGDK::QueryStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 103 · prototype

```
void FOnlineStatsGDK::QueryStats(const FUniqueNetIdRef LocalUserId,const FUniqueNetIdRef StatsUser,const FOnlineStatsQueryUserStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540605)

Комментарий исходника

```
~ Begin IOnlineStats Interface
```

<a id="sym-540641"></a>

## FOnlineStatsGDK::QueryStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 104 · prototype

```
void FOnlineStatsGDK::QueryStats(const FUniqueNetIdRef LocalUserId,const TArray<FUniqueNetIdRef> & StatUsers,const TArray<FString> & StatNames,const FOnlineStatsQueryUsersStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540607)

<a id="sym-540642"></a>

## FOnlineStatsGDK::GetStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 105 · prototype

```
TSharedPtr<const FOnlineStatsUserStats> FOnlineStatsGDK::GetStats(const FUniqueNetIdRef StatsUserId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540609)

<a id="sym-540643"></a>

## FOnlineStatsGDK::UpdateStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 106 · prototype

```
void FOnlineStatsGDK::UpdateStats(const FUniqueNetIdRef LocalUserId,const TArray<FOnlineStatsUserUpdatedStats> & UpdatedUserStats,const FOnlineStatsUpdateStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540610)

<a id="sym-540644"></a>

## FOnlineStatsGDK::ResetStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 109 · prototype

```
void FOnlineStatsGDK::ResetStats(const FUniqueNetIdRef StatsUserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540613)

<a id="sym-540645"></a>

## FOnlineStatsGDK::FOnlineStatsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 118 · prototype

```
FOnlineStatsGDK::FOnlineStatsGDK(class FOnlineSubsystemGDK * InSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540596)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-540646"></a>

## FOnlineStatsGDK::~FOnlineStatsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 123 · prototype

```
FOnlineStatsGDK::~FOnlineStatsGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540597)

Комментарий исходника

```
Default destructor
```

<a id="sym-540647"></a>

## FOnlineStatsGDK::HandleExec

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 125 · prototype

```
bool FOnlineStatsGDK::HandleExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0541.md#sym-540617)

<a id="sym-540648"></a>

## FOnlineStatsGDK::CopyStatValue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 128 · prototype

```
bool FOnlineStatsGDK::CopyStatValue(FOnlineStatValue & OutOnlineStatValue,const char * InStatisticValue,const char * InStatisticType) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540616)

<a id="sym-540649"></a>

## FOnlineStatsGDK::ApplyStatUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 129 · prototype

```
bool FOnlineStatsGDK::ApplyStatUpdate(const FUniqueNetIdRef & User,const FString & StatName,const FOnlineStatUpdate & StatUpdate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540615)

<a id="sym-540650"></a>

## FOnlineStatsGDK::GetUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 131 · prototype

```
FGDKUserHandle FOnlineStatsGDK::GetUser(const FUniqueNetId & LocalUserId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540614)

<a id="sym-540651"></a>

## FOnlineStatsGDK::HookEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 133 · prototype

```
void FOnlineStatsGDK::HookEvents()
```

[Разбор связанной реализации](symbols-0541.md#sym-540600)

<a id="sym-540652"></a>

## FOnlineStatsGDK::UnhookEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 134 · prototype

```
void FOnlineStatsGDK::UnhookEvents()
```

[Разбор связанной реализации](symbols-0541.md#sym-540601)

<a id="sym-540653"></a>

## FOnlineStatsGDK::OnEngineInitComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 136 · prototype

```
void FOnlineStatsGDK::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0541.md#sym-540599)

<a id="sym-540654"></a>

## FOnlineStatsGDK::OnUserChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 137 · prototype

```
void FOnlineStatsGDK::OnUserChanged(int32 GameUserIndex,ELoginStatus::Type PreviousLoginStatus,ELoginStatus::Type LoginStatus,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540602)

<a id="sym-540655"></a>

## FOnlineStatsGDK::OnQueryStatsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 138 · prototype

```
void FOnlineStatsGDK::OnQueryStatsComplete(const FOnlineError & ResultState,const TSharedPtr<const FOnlineStatsUserStats> & QueriedStats)
```

[Разбор связанной реализации](symbols-0541.md#sym-540603)

<a id="sym-540656"></a>

## FOnlineStatsGDK::OnQueryStatsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 139 · prototype

```
void FOnlineStatsGDK::OnQueryStatsComplete(const FOnlineError & ResultState,const TArray<TSharedRef<const FOnlineStatsUserStats>> & QueriedStats)
```

[Разбор связанной реализации](symbols-0541.md#sym-540604)

<a id="sym-540657"></a>

## FOnlineStatsGDK::HandleDumpStatsExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 142 · prototype

```
void FOnlineStatsGDK::HandleDumpStatsExecCommand(FUniqueNetIdRef LocalUserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540619)

<a id="sym-540658"></a>

## FOnlineStatsGDK::HandleSetStatExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 143 · prototype

```
void FOnlineStatsGDK::HandleSetStatExecCommand(FUniqueNetIdRef LocalUserId,const FString & StatName,const FString & Value)
```

[Разбор связанной реализации](symbols-0541.md#sym-540620)

<a id="sym-540659"></a>

## FOnlineStatsGDK::HandleDeleteStatExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 144 · prototype

```
void FOnlineStatsGDK::HandleDeleteStatExecCommand(FUniqueNetIdRef LocalUserId,const FString & StatName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540622)

<a id="sym-540660"></a>

## FOnlineStatsGDK::HandleUsersExecCommand

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStatsInterfaceGDK.h, строка 145 · prototype

```
void FOnlineStatsGDK::HandleUsersExecCommand()
```

[Разбор связанной реализации](symbols-0541.md#sym-540623)

<a id="sym-540661"></a>

## FOnlineStoreGDK::FOnlineStoreGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 21 · function

```
FOnlineStoreGDK::FOnlineStoreGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

AST · строки 21–37

```
22 Инициализирует — : GDKSubsystem(InGDKSubsystem)
24 Вызывает check(GDKSubsystem)
25 Записывает в bBlockOnStoreIDMismatch значение false
26 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bBlockOnStoreIDMismatch"), bBlockOnStoreIDMismatch, GEngineIni)
27 Вызывает GDKSubsystem->ExecuteNextTick([this]() { FOnlineIdentityGDKPtr IdentityGDK = GDKSubsystem->GetIdentityGDK(); for (int32 LocalUserNum = 0; LocalUserNum < MAX_LOCAL_PLAYERS; LocalUserNum++) { IdentityGDK->AddOnLoginStatusChangedDelegate_Handle(LocalUserNum, FOnLoginStatusChangedDelegate::CreateThreadSafeSP(this, &FOnlineStoreGDK::OnConsoleLoginStatusChanged)); } })
35 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FOnlineStoreGDK::HandleAppSuspend)
36 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FOnlineStoreGDK::HandleAppResume)
```

<a id="sym-540662"></a>

## FOnlineStoreGDK::FOnlineStoreGDK::__anonf9ff60bc0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 27 · function

```
FOnlineStoreGDK::FOnlineStoreGDK::__anonf9ff60bc0102()
```

Лямбда AST · строки 27–33

```
27 Захват лямбды — [this]
28 Объявляет — FOnlineIdentityGDKPtr IdentityGDK = GDKSubsystem->GetIdentityGDK();
29 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < MAX_LOCAL_PLAYERS; LocalUserNum++)
31   Вызывает IdentityGDK->AddOnLoginStatusChangedDelegate_Handle(LocalUserNum, FOnLoginStatusChangedDelegate::CreateThreadSafeSP(this, &FOnlineStoreGDK::OnConsoleLoginStatusChanged))
```

<a id="sym-540663"></a>

## FOnlineStoreGDK::BlockMismatchedStoreUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 39 · function

```
bool FOnlineStoreGDK::BlockMismatchedStoreUser(const FGDKUserHandle GDKUser)
```

AST · строки 39–42

```
41 Возвращает bBlockOnStoreIDMismatch && !XUserIsStoreUser(GDKUser)
```

<a id="sym-540664"></a>

## FOnlineStoreGDK::~FOnlineStoreGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 44 · function

```
FOnlineStoreGDK::~FOnlineStoreGDK()
```

AST · строки 44–56

```
46 Вызывает Cleanup()
48 Объявляет — FOnlineIdentityGDKPtr IdentityGDK = GDKSubsystem->GetIdentityGDK();
49 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < MAX_LOCAL_PLAYERS; LocalUserNum++)
51   Вызывает IdentityGDK->ClearOnLoginStatusChangedDelegates(LocalUserNum, this)
54 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
55 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
```

<a id="sym-540665"></a>

## FOnlineStoreGDK::QueryCategories

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 58 · function

```
void FOnlineStoreGDK::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 58–65

```
60 Вызывает GDKSubsystem->ExecuteNextTick([Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryCategories_Delegate); Delegate.ExecuteIfBound(false, TEXT("FOnlineStoreLive::QueryCategories Not Implemented")); })
```

<a id="sym-540666"></a>

## FOnlineStoreGDK::QueryCategories::__anonf9ff60bc0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 61 · function

```
FOnlineStoreGDK::QueryCategories::__anonf9ff60bc0202()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [Delegate]
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryCategories_Delegate)
63 Вызывает Delegate.ExecuteIfBound(false, TEXT("FOnlineStoreLive::QueryCategories Not Implemented"))
```

<a id="sym-540667"></a>

## FOnlineStoreGDK::GetCategories

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 67 · function

```
void FOnlineStoreGDK::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает OutCategories.Empty()
```

<a id="sym-540668"></a>

## FOnlineStoreGDK::QueryOffersByFilter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 72 · function

```
void FOnlineStoreGDK::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 72–99

```
74 Объявляет — FString ErrorStr;
75 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(UserId);
76 Если (!UserGDKContext.IsValid())
78   Записывает в ErrorStr значение TEXT("Could not map requested user to a GDKContext")
81 Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(UserId));
82 Если (BlockMismatchedStoreUser(GDKUser))
84   Записывает в ErrorStr значение ONLINE_ERROR(EOnlineErrorResult::MismatchedUser).GetErrorMessage().ToString()
87 Если (ErrorStr.IsEmpty())
89   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryAllOffers>(GDKSubsystem, UserGDKContext, Delegate)
91 Иначе
93   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, ErrorStr]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryOffersByFilter_Delegate); Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), ErrorStr); })
```

<a id="sym-540669"></a>

## FOnlineStoreGDK::QueryOffersByFilter::__anonf9ff60bc0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 94 · function

```
FOnlineStoreGDK::QueryOffersByFilter::__anonf9ff60bc0302()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [Delegate, ErrorStr]
95 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryOffersByFilter_Delegate)
96 Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), ErrorStr)
```

<a id="sym-540670"></a>

## FOnlineStoreGDK::QueryOffersById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 101 · function

```
void FOnlineStoreGDK::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 101–132

```
103 Объявляет — FString ErrorStr;
104 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(UserId);
105 Если (!UserGDKContext.IsValid())
107   Записывает в ErrorStr значение TEXT("Could not map requested user to a GDKContext")
109 Иначе
109   Если (OfferIds.Num() < 1)
111     Записывает в ErrorStr значение TEXT("No OfferIds requested")
113 Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(UserId));
115 Если (BlockMismatchedStoreUser(GDKUser))
117   Записывает в ErrorStr значение ONLINE_ERROR(EOnlineErrorResult::MismatchedUser).GetErrorMessage().ToString()
120 Если (ErrorStr.IsEmpty())
122   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryOffers>(GDKSubsystem, UserGDKContext, OfferIds, Delegate)
124 Иначе
126   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, OfferIds, ErrorStr]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryOffersById_Delegate); Delegate.ExecuteIfBound(false, OfferIds, ErrorStr); })
```

<a id="sym-540671"></a>

## FOnlineStoreGDK::QueryOffersById::__anonf9ff60bc0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 127 · function

```
FOnlineStoreGDK::QueryOffersById::__anonf9ff60bc0402()
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [Delegate, OfferIds, ErrorStr]
128 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineStoreGDK_QueryOffersById_Delegate)
129 Вызывает Delegate.ExecuteIfBound(false, OfferIds, ErrorStr)
```

<a id="sym-540672"></a>

## FOnlineStoreGDK::GetOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 134 · function

```
void FOnlineStoreGDK::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Передаёт управление CachedOffers.GenerateValueArray с аргументами OutOffers. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает CachedOffers.GenerateValueArray(OutOffers)
```

<a id="sym-540673"></a>

## FOnlineStoreGDK::GetOffer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 139 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreGDK::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 139–148

```
141 Объявляет — const FOnlineStoreOfferRef* FoundOfferPtr = CachedOffers.Find(OfferId);
142 Если (FoundOfferPtr == nullptr)
144   Возвращает nullptr
147 Возвращает *FoundOfferPtr
```

<a id="sym-540674"></a>

## FOnlineStoreGDK::GetStoreContextHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 150 · function

```
XStoreContextHandle FOnlineStoreGDK::GetStoreContextHandle(FGDKUserHandle GDKUser)
```

AST · строки 150–178

```
152 Если (bStoreContextHandlesInvalidated)
154   Вызывает Cleanup()
155   Записывает в bStoreContextHandlesInvalidated значение false
158 Объявляет — FScopeLock ScopeLock(&StoreContextsLock);
161 Вызывает check(!IsInGameThread())
163 Объявляет — XStoreContextHandle Result = nullptr;
165 Если (StoreContexts.Contains(GDKUser))
167   Записывает в Result значение StoreContexts[GDKUser]
169 Иначе
171   Если (XStoreCreateContext(GDKUser, &Result) == S_OK && Result != nullptr)
173     Вызывает StoreContexts.Add(GDKUser, Result)
177 Возвращает Result
```

<a id="sym-540675"></a>

## FOnlineStoreGDK::Cleanup

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 180 · function

```
void FOnlineStoreGDK::Cleanup()
```

AST · строки 180–196

```
182 Объявляет — FScopeLock ScopeLock(&StoreContextsLock);
184 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FOnlineStoreGDK::Cleanup] Closing all context handles"))
185 Перебор — for (TPair<FGDKUserHandle, XStoreContextHandle>& Entry : StoreContexts)
187   Если (Entry.Value != nullptr)
190     Вызывает XStoreCloseContextHandle(Entry.Value)
191     Записывает в Entry.Value значение nullptr
195 Вызывает StoreContexts.Reset()
```

<a id="sym-540676"></a>

## FOnlineStoreGDK::HandleAppSuspend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 198 · function

```
void FOnlineStoreGDK::HandleAppSuspend()
```

AST · строки 198–210

```
200 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_FOnlineStoreGDK_HandleAppSuspend)
202 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FOnlineStoreGDK::HandleAppSuspend]"))
209 Записывает в bStoreContextHandlesInvalidated значение true
```

<a id="sym-540677"></a>

## FOnlineStoreGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 212 · function

```
void FOnlineStoreGDK::HandleAppResume()
```

AST · строки 212–215

```
214 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FOnlineStoreGDK::HandleAppResume]"))
```

<a id="sym-540678"></a>

## FOnlineStoreGDK::OnConsoleLoginStatusChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.cpp, строка 217 · function

```
void FOnlineStoreGDK::OnConsoleLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & NewId)
```

AST · строки 217–235

```
220 Объявляет — const FPlatformUserId PlatformId = FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum);
221 Объявляет — const FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformId);
222 Если (UserHandle.IsValid())
224   Если (NewStatus == ELoginStatus::NotLoggedIn)
226     Объявляет — FScopeLock ScopeLock(&StoreContextsLock);
227     Если (StoreContexts.Contains(UserHandle))
230       Вызывает XStoreCloseContextHandle(StoreContexts[UserHandle])
231       Вызывает StoreContexts.Remove(UserHandle)
```

<a id="sym-540679"></a>

## FOnlineStoreGDK::FOnlineStoreGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 33 · prototype

```
FOnlineStoreGDK::FOnlineStoreGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540661)

<a id="sym-540680"></a>

## FOnlineStoreGDK::~FOnlineStoreGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 34 · prototype

```
FOnlineStoreGDK::~FOnlineStoreGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540664)

<a id="sym-540681"></a>

## FOnlineStoreGDK::QueryCategories

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 38 · prototype

```
void FOnlineStoreGDK::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate=FOnQueryOnlineStoreCategoriesComplete ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540665)

Комментарий исходника

```
~ Begin IOnlineStoreV2 Interface
```

<a id="sym-540682"></a>

## FOnlineStoreGDK::GetCategories

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 39 · prototype

```
void FOnlineStoreGDK::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540667)

<a id="sym-540683"></a>

## FOnlineStoreGDK::QueryOffersByFilter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 40 · prototype

```
void FOnlineStoreGDK::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate=FOnQueryOnlineStoreOffersComplete ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540668)

<a id="sym-540684"></a>

## FOnlineStoreGDK::QueryOffersById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 41 · prototype

```
void FOnlineStoreGDK::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate=FOnQueryOnlineStoreOffersComplete ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540670)

<a id="sym-540685"></a>

## FOnlineStoreGDK::GetOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 42 · prototype

```
void FOnlineStoreGDK::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540672)

<a id="sym-540686"></a>

## FOnlineStoreGDK::GetOffer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 43 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreGDK::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540673)

<a id="sym-540687"></a>

## FOnlineStoreGDK::GetStoreContextHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 46 · prototype

```
XStoreContextHandle FOnlineStoreGDK::GetStoreContextHandle(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540674)

<a id="sym-540688"></a>

## FOnlineStoreGDK::BlockMismatchedStoreUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 47 · prototype

```
bool FOnlineStoreGDK::BlockMismatchedStoreUser(const FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540663)

<a id="sym-540689"></a>

## FOnlineStoreGDK::HandleAppSuspend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 52 · prototype

```
void FOnlineStoreGDK::HandleAppSuspend()
```

[Разбор связанной реализации](symbols-0541.md#sym-540676)

<a id="sym-540690"></a>

## FOnlineStoreGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 53 · prototype

```
void FOnlineStoreGDK::HandleAppResume()
```

[Разбор связанной реализации](symbols-0541.md#sym-540677)

<a id="sym-540691"></a>

## FOnlineStoreGDK::OnConsoleLoginStatusChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineStoreInterfaceGDK.h, строка 55 · prototype

```
void FOnlineStoreGDK::OnConsoleLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & NewId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540678)

<a id="sym-540692"></a>

## FOnlineSubsystemGDK::IsEnabled

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 67 · function

```
bool FOnlineSubsystemGDK::IsEnabled() const
```

AST · строки 67–70

```
69 Возвращает FOnlineSubsystemImpl::IsEnabled() && IGDKRuntimeModule::Get().IsAvailable()
```

<a id="sym-540693"></a>

## FOnlineSubsystemGDK::GetSessionInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 72 · function

```
IOnlineSessionPtr FOnlineSubsystemGDK::GetSessionInterface() const
```

AST · строки 72–75

```
74 Возвращает SessionInterface
```

<a id="sym-540694"></a>

## FOnlineSubsystemGDK::GetFriendsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 77 · function

```
IOnlineFriendsPtr FOnlineSubsystemGDK::GetFriendsInterface() const
```

AST · строки 77–80

```
79 Возвращает FriendInterface
```

<a id="sym-540695"></a>

## FOnlineSubsystemGDK::GetMessageSanitizer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 82 · function

```
IMessageSanitizerPtr FOnlineSubsystemGDK::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

AST · строки 82–92

```
84 Объявляет — bool bUseMessageSanitizer = true;
85 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bUseMessageSanitizer"), bUseMessageSanitizer, GEngineIni)
86 Если (bUseMessageSanitizer)
88   Записывает в OutAuthTypeToExclude значение IdentityInterface->GetAuthType()
89   Возвращает MessageSanitizer
91 Возвращает nullptr
```

<a id="sym-540696"></a>

## FOnlineSubsystemGDK::GetPartyInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 94 · function

```
IOnlinePartyPtr FOnlineSubsystemGDK::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–98

```
97 Возвращает nullptr
```

<a id="sym-540697"></a>

## FOnlineSubsystemGDK::GetGroupsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 100 · function

```
IOnlineGroupsPtr FOnlineSubsystemGDK::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–103

```
102 Возвращает nullptr
```

<a id="sym-540698"></a>

## FOnlineSubsystemGDK::GetSharedCloudInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 105 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemGDK::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–108

```
107 Возвращает nullptr
```

<a id="sym-540699"></a>

## FOnlineSubsystemGDK::GetUserCloudInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 110 · function

```
IOnlineUserCloudPtr FOnlineSubsystemGDK::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–113

```
112 Возвращает nullptr
```

<a id="sym-540700"></a>

## FOnlineSubsystemGDK::GetEntitlementsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 115 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemGDK::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–118

```
117 Возвращает nullptr
```

<a id="sym-540701"></a>

## FOnlineSubsystemGDK::GetLeaderboardsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 120 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemGDK::GetLeaderboardsInterface() const
```

AST · строки 120–123

```
122 Возвращает LeaderboardsInterface
```

<a id="sym-540702"></a>

## FOnlineSubsystemGDK::GetVoiceInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 125 · function

```
IOnlineVoicePtr FOnlineSubsystemGDK::GetVoiceInterface() const
```

AST · строки 125–132

```
127 Ветка препроцессора — #if WITH_ENGINE
128   Возвращает VoiceInterface
129   Ветка препроцессора — #else //WITH_ENGINE
130     Возвращает nullptr
```

<a id="sym-540703"></a>

## FOnlineSubsystemGDK::GetExternalUIInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 134 · function

```
IOnlineExternalUIPtr FOnlineSubsystemGDK::GetExternalUIInterface() const
```

AST · строки 134–137

```
136 Возвращает ExternalUIInterface
```

<a id="sym-540704"></a>

## FOnlineSubsystemGDK::GetTimeInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 139 · function

```
IOnlineTimePtr FOnlineSubsystemGDK::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 139–142

```
141 Возвращает nullptr
```

<a id="sym-540705"></a>

## FOnlineSubsystemGDK::GetIdentityInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 144 · function

```
IOnlineIdentityPtr FOnlineSubsystemGDK::GetIdentityInterface() const
```

AST · строки 144–147

```
146 Возвращает IdentityInterface
```

<a id="sym-540706"></a>

## FOnlineSubsystemGDK::GetTitleFileInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 149 · function

```
IOnlineTitleFilePtr FOnlineSubsystemGDK::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–152

```
151 Возвращает nullptr
```

<a id="sym-540707"></a>

## FOnlineSubsystemGDK::GetStoreV2Interface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 154 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemGDK::GetStoreV2Interface() const
```

AST · строки 154–157

```
156 Возвращает StoreInterface
```

<a id="sym-540708"></a>

## FOnlineSubsystemGDK::GetPurchaseInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 159 · function

```
IOnlinePurchasePtr FOnlineSubsystemGDK::GetPurchaseInterface() const
```

AST · строки 159–162

```
161 Возвращает PurchaseInterface
```

<a id="sym-540709"></a>

## FOnlineSubsystemGDK::GetEventsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 164 · function

```
IOnlineEventsPtr FOnlineSubsystemGDK::GetEventsInterface() const
```

AST · строки 164–167

```
166 Возвращает EventsInterface
```

<a id="sym-540710"></a>

## FOnlineSubsystemGDK::GetAchievementsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 169 · function

```
IOnlineAchievementsPtr FOnlineSubsystemGDK::GetAchievementsInterface() const
```

AST · строки 169–172

```
171 Возвращает AchievementInterface
```

<a id="sym-540711"></a>

## FOnlineSubsystemGDK::GetSharingInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 174 · function

```
IOnlineSharingPtr FOnlineSubsystemGDK::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–177

```
176 Возвращает nullptr
```

<a id="sym-540712"></a>

## FOnlineSubsystemGDK::GetUserInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 179 · function

```
IOnlineUserPtr FOnlineSubsystemGDK::GetUserInterface() const
```

AST · строки 179–182

```
181 Возвращает UserInterface
```

<a id="sym-540713"></a>

## FOnlineSubsystemGDK::GetMessageInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 184 · function

```
IOnlineMessagePtr FOnlineSubsystemGDK::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 184–187

```
186 Возвращает nullptr
```

<a id="sym-540714"></a>

## FOnlineSubsystemGDK::GetPresenceInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 189 · function

```
IOnlinePresencePtr FOnlineSubsystemGDK::GetPresenceInterface() const
```

AST · строки 189–192

```
191 Возвращает PresenceInterface
```

<a id="sym-540715"></a>

## FOnlineSubsystemGDK::GetChatInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 194 · function

```
IOnlineChatPtr FOnlineSubsystemGDK::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–197

```
196 Возвращает nullptr
```

<a id="sym-540716"></a>

## FOnlineSubsystemGDK::GetStatsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 199 · function

```
IOnlineStatsPtr FOnlineSubsystemGDK::GetStatsInterface() const
```

AST · строки 199–202

```
201 Возвращает StatsInterface
```

<a id="sym-540717"></a>

## FOnlineSubsystemGDK::GetTurnBasedInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 204 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemGDK::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–207

```
206 Возвращает nullptr
```

<a id="sym-540718"></a>

## FOnlineSubsystemGDK::GetMatchmakingInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 209 · function

```
FOnlineMatchmakingInterfaceGDKPtr FOnlineSubsystemGDK::GetMatchmakingInterface() const
```

AST · строки 209–212

```
211 Возвращает MatchmakingInterfaceGDK
```

<a id="sym-540719"></a>

## FOnlineSubsystemGDK::GetTournamentInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 214 · function

```
IOnlineTournamentPtr FOnlineSubsystemGDK::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–217

```
216 Возвращает nullptr
```

<a id="sym-540720"></a>

## FOnlineSubsystemGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 222 · function

```
bool FOnlineSubsystemGDK::Tick(float DeltaTime)
```

AST · строки 222–264

```
224 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGDK_Tick)
226 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
228   Возвращает false
231 Если (OnlineAsyncTaskThreadRunnable)
233   Вызывает OnlineAsyncTaskThreadRunnable->GameTick()
236 Если (SessionInterface.IsValid())
238   Вызывает SessionInterface->Tick(DeltaTime)
241 Ветка препроцессора — #if WITH_ENGINE
242   Если (VoiceInterface.IsValid())
244     Вызывает VoiceInterface->Tick(DeltaTime)
248 Если (ExternalUIInterface.IsValid())
250   Вызывает ExternalUIInterface->Tick(DeltaTime)
253 Если (PresenceInterface.IsValid())
255   Вызывает PresenceInterface->Tick(DeltaTime)
258 Если (IdentityInterface.IsValid())
260   Вызывает IdentityInterface->Tick(DeltaTime)
263 Возвращает true
```

<a id="sym-540721"></a>

## FOnlineSubsystemGDK::IsXBLGoldRequired

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 266 · function

```
bool FOnlineSubsystemGDK::IsXBLGoldRequired()
```

AST · строки 266–273

```
268 Объявляет — bool bXBLGoldRequired = true;
269 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bXBLGoldRequired"), bXBLGoldRequired, GEngineIni)
270 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemGDK::IsXBLGoldRequired() - bXBLGoldRequired=%s"), *LexToString(bXBLGoldRequired))
272 Возвращает bXBLGoldRequired
```

<a id="sym-540722"></a>

## FOnlineSubsystemGDK::Init

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 275 · function

```
bool FOnlineSubsystemGDK::Init()
```

AST · строки 275–457

```
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (bIsInitialized && GIsEditor)
280     Возвращает true
284 Объявляет — const bool bGDKInit = true;
286 Если (bGDKInit)
288   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
291   Записывает в OnlineAsyncTaskThreadRunnable значение MakeUnique<FOnlineAsyncTaskManagerGDK>(this)
295   Записывает в TitleId значение IGDKRuntimeModule::Get().GetTitleId()
296   Вызывает UE_CLOGF(TitleId==0,LogOnline, Warning, "Failed to get TitleID : XBOX LIVE SERVICES WILL NOT BE AVAILABLE. Please check your configuration.")
298   Вызывает ZeroMemory(SandboxId, XSystemXboxLiveSandboxIdMaxBytes)
299   Вызывает FPlatformString::Convert(SandboxId, XSystemXboxLiveSandboxIdMaxBytes, *IGDKRuntimeModule::Get().GetXboxSandboxId())
301   Объявляет — auto Alloc = [](size_t Size, HCMemoryType MemoryType) { return FMemory::Malloc(Size); };
306   Объявляет — auto Free = [](void* Pointer, HCMemoryType MemoryType) { FMemory::Free(Pointer); };
313   Вызывает XblTaskQueue.Reset( new FGDKAsyncTaskQueue() )
315   Объявляет — XalInitArgs xalInit = {};
316   Ветка препроцессора — #ifndef HC_PLATFORM_GSDK //WMM TODO what does this define do?
317     Записывает в xalInit.titleId значение TitleId
318     Записывает в xalInit.sandbox значение Sandbox
320   Объявляет — HRESULT Result = XalInitialize(&xalInit, XblTaskQueue->GetQueue());
321   Вызывает check(SUCCEEDED(Result))
323   Вызывает InitializeXblByConfig()
325   Вызывает OnlineAsyncTaskThread.Reset(FRunnableThread::Create(OnlineAsyncTaskThreadRunnable.Get(), *FString::Printf(TEXT("OnlineAsyncTaskThread %s"), *InstanceName.ToString())))
326   Вызывает check(OnlineAsyncTaskThread.IsValid())
328   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Created thread (ID:%d)."), OnlineAsyncTaskThread->GetThreadID())
330   Записывает в SessionMessageRouterInterface значение MakeShared<FSessionMessageRouter, ESPMode::ThreadSafe>(this)
331   Записывает в MatchmakingInterfaceGDK значение MakeShared<FOnlineMatchmakingInterfaceGDK, ESPMode::ThreadSafe>(this)
332   Записывает в IdentityInterface значение MakeShared<FOnlineIdentityGDK, ESPMode::ThreadSafe>(this)
334   Записывает в StoreInterface значение MakeShared<FOnlineStoreGDK, ESPMode::ThreadSafe>(this)
335   Записывает в PurchaseInterface значение MakeShared<FOnlinePurchaseGDK, ESPMode::ThreadSafe>(this)
337   Записывает в SessionInterface значение MakeShared<FOnlineSessionGDK, ESPMode::ThreadSafe>(this)
338   Записывает в FriendInterface значение MakeShared<FOnlineFriendsGDK, ESPMode::ThreadSafe>(this)
339   Записывает в MessageSanitizer значение MakeShared<FMessageSanitizerGDK, ESPMode::ThreadSafe>(this)
341   Записывает в LeaderboardsInterface значение MakeShared<FOnlineLeaderboardsGDK, ESPMode::ThreadSafe>(this)
342   Ветка препроцессора — #if WITH_ENGINE
343     Записывает в VoiceInterface значение MakeShared<FOnlineVoiceGDK, ESPMode::ThreadSafe>(this)
344     Если (!VoiceInterface->Init())
347       Вызывает VoiceInterface.Reset()
350   Записывает в ExternalUIInterface значение MakeShared<FOnlineExternalUIGDK, ESPMode::ThreadSafe>(this)
351   Записывает в EventsInterface значение MakeShared<FOnlineEventsGDK, ESPMode::ThreadSafe>(this)
352   Записывает в AchievementInterface значение MakeShared<FOnlineAchievementsGDK, ESPMode::ThreadSafe>(this)
353   Записывает в StatsInterface значение MakeShared<FOnlineStatsGDK, ESPMode::ThreadSafe>(this)
354   Записывает в PresenceInterface значение MakeShared<FOnlinePresenceGDK, ESPMode::ThreadSafe>(this)
355   Записывает в UserInterface значение MakeShared<FOnlineUserGDK, ESPMode::ThreadSafe>(this)
357   Записывает в bHasCalledNetworkStatusChangedAtLeastOnce значение false
359   Объявляет — TWeakPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> LambdaWeakThis = AsShared();
363   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FOnlineSubsystemGDK::HandleAppResume)
366   Записывает в UserLoginChanged значение FCoreDelegates::OnUserLoginChangedEvent.AddRaw(this, &FOnlineSubsystemGDK::OnUserLoginChange)
370   Записывает в AppInitComplete значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FOnlineSubsystemGDK::RefreshNetworkConnectivityLevel)
372   Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
374     Объявляет — auto NetworkConnectivityHintChangedCallback = [](void* Context, const XNetworkingConnectivityHint* ConnectivityHint) { check(ConnectivityHint != nullptr); FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); pThis->OnNetworkConnectivityHintChanged(*ConnectivityHint); };
382     Объявляет — HRESULT RegisterNetworkConnectivityChangeResult = XNetworkingRegisterConnectivityHintChanged(FGDKAsyncTaskQueue::GetGenericQueue(), this, NetworkConnectivityHintChangedCallback, &NetworkConnectivityHandle.Emplace());
383     Если (FAILED(RegisterNetworkConnectivityChangeResult))
386       Вызывает NetworkConnectivityHandle.Reset()
390   Вызывает OnNetworkRequestDTLSCertificate.BindLambda( [LambdaWeakThis](FGuid ConnectionId, const FOnDTLSCertificateReceived Delegate) { TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> StrongThis = LambdaWeakThis.Pin(); if (StrongThis.IsValid()) { StrongThis->HandleNetworkRequestDTLSCertificate(ConnectionId, Delegate); } })
400   Вызывает OnNetworkGeneratedDTLSCertificate.BindLambda( [LambdaWeakThis](FGuid ConnectionId, const TArray<uint8> Thumbprint) { TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> StrongThis = LambdaWeakThis.Pin(); if (StrongThis.IsValid()) { StrongThis->HandleNetworkGeneratedDTLSCertificate(ConnectionId, Thumbprint, true); } })
410   Записывает в ServiceCallRoutedHandlerContext значение XblAddServiceCallRoutedHandler( [](XblServiceCallRoutedArgs args, void* context) { const char* HttpMethod = nullptr; const char* HttpUrl = nullptr; HCHttpCallRequestGetUrl(args.call, &HttpMethod, &HttpUrl); const char* HttpRequestBody = nullptr; HCHttpCallRequestGetRequestBodyString(args.call, &HttpRequestBody); UE_LOG_ONLINE(Verbose, TEXT("[URL]: %s %s"), UTF8_TO_TCHAR(HttpMethod), UTF8_TO_TCHAR(HttpUrl)); if (HttpRequestBody) { UE_LOG_ONLINE(Verbose, TEXT("[RequestBody]: %s"), UTF8_TO_TCHAR(HttpRequestBody)); } UE_LOG_ONLINE(Verbose, TEXT("")); UE_LOG_ONLINE(Verbose, TEXT("[Response]: %s"), UTF8_TO_TCHAR(args.fullResponseFormatted)); UE_LOG_ONLINE(Verbose, TEXT("")); } , nullptr)
432   Перебор — for (FGDKUserHandle& User : IGDKRuntimeModule::Get().GetAllUserHandles())
434     Вызывает CreateGDKContext(User)
437   Ветка препроцессора — #if WITH_EDITOR
438     Записывает в bIsInitialized значение true
441   Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
443     Записывает в OnOnlineSubsystemCreated значение FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.AddLambda([this](IOnlineSubsystem* NewSubsystem) { if (NewSubsystem == this) { FModuleManager::Get().LoadModule(TEXT("PlayFabParty")); } })
452 Иначе
454   Вызывает Shutdown()
456 Возвращает bGDKInit
```

<a id="sym-540723"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 302 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0102(size_t Size, HCMemoryType MemoryType)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Возвращает FMemory::Malloc(Size)
```

<a id="sym-540724"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 307 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0202(void* Pointer, HCMemoryType MemoryType)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — []
308 Вызывает FMemory::Free(Pointer)
```

<a id="sym-540725"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 376 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0302(void* Context, const XNetworkingConnectivityHint* ConnectivityHint)
```

Лямбда AST · строки 376–380

```
375 Захват лямбды — []
377 Вызывает check(ConnectivityHint != nullptr)
378 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
379 Вызывает pThis->OnNetworkConnectivityHintChanged(*ConnectivityHint)
```

<a id="sym-540726"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 392 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0402(FGuid ConnectionId, const FOnDTLSCertificateReceived Delegate)
```

Лямбда AST · строки 392–398

```
391 Захват лямбды — [LambdaWeakThis]
393 Объявляет — TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> StrongThis = LambdaWeakThis.Pin();
394 Если (StrongThis.IsValid())
396   Вызывает StrongThis->HandleNetworkRequestDTLSCertificate(ConnectionId, Delegate)
```

<a id="sym-540727"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 402 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0502(FGuid ConnectionId, const TArray<uint8> Thumbprint)
```

Лямбда AST · строки 402–408

```
401 Захват лямбды — [LambdaWeakThis]
403 Объявляет — TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> StrongThis = LambdaWeakThis.Pin();
404 Если (StrongThis.IsValid())
406   Вызывает StrongThis->HandleNetworkGeneratedDTLSCertificate(ConnectionId, Thumbprint, true)
```

<a id="sym-540728"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 412 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0602(XblServiceCallRoutedArgs args, void* context)
```

Лямбда AST · строки 412–428

```
411 Захват лямбды — []
413 Объявляет — const char* HttpMethod = nullptr;
414 Объявляет — const char* HttpUrl = nullptr;
415 Вызывает HCHttpCallRequestGetUrl(args.call, &HttpMethod, &HttpUrl)
417 Объявляет — const char* HttpRequestBody = nullptr;
418 Вызывает HCHttpCallRequestGetRequestBodyString(args.call, &HttpRequestBody)
420 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[URL]: %s %s"), UTF8_TO_TCHAR(HttpMethod), UTF8_TO_TCHAR(HttpUrl))
421 Если (HttpRequestBody)
423   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[RequestBody]: %s"), UTF8_TO_TCHAR(HttpRequestBody))
425 Вызывает UE_LOG_ONLINE(Verbose, TEXT(""))
426 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[Response]: %s"), UTF8_TO_TCHAR(args.fullResponseFormatted))
427 Вызывает UE_LOG_ONLINE(Verbose, TEXT(""))
```

<a id="sym-540729"></a>

## FOnlineSubsystemGDK::Init::__anon66b30e8d0702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 444 · function

```
FOnlineSubsystemGDK::Init::__anon66b30e8d0702(IOnlineSubsystem* NewSubsystem)
```

Лямбда AST · строки 444–449

```
443 Захват лямбды — [this]
445 Если (NewSubsystem == this)
447   Вызывает FModuleManager::Get().LoadModule(TEXT("PlayFabParty"))
```

<a id="sym-540730"></a>

## FOnlineSubsystemGDK::OnNetworkConnectivityHintChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 459 · function

```
void FOnlineSubsystemGDK::OnNetworkConnectivityHintChanged(const XNetworkingConnectivityHint & ConnectivityHint)
```

AST · строки 459–493

```
461 Вызывает UE_LOG_ONLINE(Log, TEXT("ConnectivityHintChanged: %s"), LexToString(ConnectivityHint.connectivityLevel))
463 Если (!UE::OnlineSubsystemGDK::bTreatConnectivityUnknownAsDisconnected && ConnectivityHint.connectivityLevel == XNetworkingConnectivityLevelHint::Unknown)
465   Завершает вызов без значения
467 Если (_GRDK_EDITION <= 220300)
469   Если (!bShouldRestoreConnectivity && ConnectivityHint.connectivityLevel != XNetworkingConnectivityLevelHint::InternetAccess)
471     Вызывает CleanupGDKContextForNetworkConnectivityLoss()
472     Записывает в bShouldRestoreConnectivity значение true
474   Иначе
474     Если (bShouldRestoreConnectivity && ConnectivityHint.connectivityLevel == XNetworkingConnectivityLevelHint::InternetAccess)
476       Вызывает ReinitializeGDKContextForNetworkConnectivityRestored()
477       Записывает в bShouldRestoreConnectivity значение false
481 Объявляет — XNetworkingConnectivityHint ModifiedConnectivityHint = ConnectivityHint;
482 Если (ModifiedConnectivityHint.connectivityLevel == XNetworkingConnectivityLevelHint::Unknown)
488   Записывает в ModifiedConnectivityHint.connectivityLevel значение XNetworkingConnectivityLevelHint::None
489   Вызывает UE_LOG_ONLINE(Log, TEXT("Modified ConnectivityHint from: %s to: %s"), LexToString(ConnectivityHint.connectivityLevel), LexToString(ModifiedConnectivityHint.connectivityLevel))
492 Вызывает ApplyNetworkConnectivityLevel(ModifiedConnectivityHint)
```

<a id="sym-540731"></a>

## FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 495 · function

```
void FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss()
```

AST · строки 495–505

```
497 Вызывает UE_LOG_ONLINE(Log, TEXT("CleanupGDKContextForNetworkConnectivityLoss"))
499 Перебор — for (FGDKUserHandle User : IdentityInterface->GetCachedUsers())
501   Вызывает DeleteGDKContext(User)
504 Вызывает AsyncGDKTask([](XAsyncBlock* AsyncBlock) { return XblCleanupAsync(AsyncBlock); })
```

<a id="sym-540732"></a>

## FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss::__anon66b30e8d0802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 504 · function

```
FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss::__anon66b30e8d0802(XAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — []
504 Возвращает XblCleanupAsync(AsyncBlock)
```

<a id="sym-540733"></a>

## FOnlineSubsystemGDK::ReinitializeGDKContextForNetworkConnectivityRestored

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 507 · function

```
void FOnlineSubsystemGDK::ReinitializeGDKContextForNetworkConnectivityRestored()
```

AST · строки 507–517

```
509 Вызывает UE_LOG_ONLINE(Log, TEXT("ReinitializeGDKContextForNetworkConnectivityRestored"))
511 Вызывает InitializeXblByConfig()
513 Перебор — for (FGDKUserHandle User : IdentityInterface->GetCachedUsers())
515   Вызывает CreateGDKContext(User)
```

<a id="sym-540734"></a>

## FOnlineSubsystemGDK::InitializeXblByConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 519 · function

```
void FOnlineSubsystemGDK::InitializeXblByConfig()
```

AST · строки 519–528

```
521 Объявляет — UTF8CHAR ServiceConfigurationID[XBL_SCID_LENGTH];
522 Вызывает ZeroMemory(ServiceConfigurationID, XBL_SCID_LENGTH)
523 Вызывает FPlatformString::Convert(ServiceConfigurationID, XBL_SCID_LENGTH, *IGDKRuntimeModule::Get().GetPrimaryServiceConfigId())
525 Объявляет — XblInitArgs xblInit = { XblTaskQueue->GetQueue(), (const char*)ServiceConfigurationID };
526 Объявляет — HRESULT Result = XblInitialize(&xblInit);
527 Вызывает check(SUCCEEDED(Result))
```

<a id="sym-540735"></a>

## FOnlineSubsystemGDK::HandleNetworkRequestDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 530 · function

```
void FOnlineSubsystemGDK::HandleNetworkRequestDTLSCertificate(FGuid ConnectionId,FOnDTLSCertificateReceived Delegate)
```

AST · строки 530–542

```
532 Объявляет — FScopeLock Lock(&DTLSDictionariesLock);
533 Если (auto ThumbprintInfo = DTLSCertificateDictionary.Find(ConnectionId))
535   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGDK_HandleNetworkRequestDTLSCertificate_Delegate)
536   Вызывает Delegate.ExecuteIfBound(ConnectionId, *ThumbprintInfo)
538 Иначе
540   Вызывает PendingDTLSCertificateRequests.Add(ConnectionId, Delegate)
```

<a id="sym-540736"></a>

## FOnlineSubsystemGDK::HandleNetworkRecievedDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 544 · function

```
void FOnlineSubsystemGDK::HandleNetworkRecievedDTLSCertificate(FGuid ConnectionId,const TArray<uint8> Thumbprint)
```

AST · строки 544–555

```
546 Объявляет — FScopeLock Lock(&DTLSDictionariesLock);
547 Вызывает DTLSCertificateDictionary.Add(ConnectionId, Thumbprint)
549 Объявляет — FOnDTLSCertificateReceived Delegate;
550 Если (PendingDTLSCertificateRequests.RemoveAndCopyValue(ConnectionId, Delegate))
552   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGDK_HandleNetworkRecievedDTLSCertificate_Delegate)
553   Вызывает Delegate.ExecuteIfBound(ConnectionId, Thumbprint)
```

<a id="sym-540737"></a>

## FOnlineSubsystemGDK::HandleNetworkGeneratedDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 557 · function

```
void FOnlineSubsystemGDK::HandleNetworkGeneratedDTLSCertificate(FGuid ConnectionId,const TArray<uint8> Thumbprint,bool WriteToService)
```

AST · строки 557–576

```
559 Объявляет — FScopeLock Lock(&DTLSDictionariesLock);
561 Объявляет — FOnDTLSCertificateReceived Delegate;
562 Если (PendingDTLSCertificateRequests.RemoveAndCopyValue(ConnectionId, Delegate))
564   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGDK_HandleNetworkGeneratedDTLSCertificate_Delegate)
565   Вызывает Delegate.ExecuteIfBound(ConnectionId, Thumbprint)
568 Вызывает DTLSCertificateDictionary.Add(ConnectionId, Thumbprint)
572 Если (WriteToService)
574   Вызывает SessionInterface->GetMpsdImpl()->WriteDTLSCertificatesToService(DTLSCertificateDictionary)
```

<a id="sym-540738"></a>

## FOnlineSubsystemGDK::RecreateGDKContextOnSubscriptionLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 578 · function

```
void FOnlineSubsystemGDK::RecreateGDKContextOnSubscriptionLost()
```

AST · строки 578–608

```
580 Если (bShouldRestoreConnectivity)
583   Завершает вызов без значения
586 Объявляет — XNetworkingConnectivityHint ConnectivityHint;
587 Записывает в ConnectivityHint.connectivityLevel значение XNetworkingConnectivityLevelHint::None
588 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
590   Вызывает XNetworkingGetConnectivityHint(&ConnectivityHint)
593 Если (ConnectivityHint.connectivityLevel != XNetworkingConnectivityLevelHint::InternetAccess)
596   Завершает вызов без значения
599 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineSubsystemGDK::RecreateGDKContextOnSubscriptionLost - Recreating GDKContext..."))
603 Перебор — for (const FGDKUserHandle& User : IdentityInterface->GetCachedUsers())
605   Вызывает DeleteGDKContext(User)
606   Вызывает CreateGDKContext(User)
```

<a id="sym-540739"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 610 · function

```
void FOnlineSubsystemGDK::EnableSessionEventHandlers(FGDKContextHandle & GDKContext)
```

AST · строки 610–622

```
612 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
614 Перебор — for (TPair<uint64,FGDKContextInfo>& GDKContextInfoPair : CachedGDKContexts)
616   Если (GDKContextInfoPair.Value.Handle == GDKContext)
618     Вызывает EnableSessionEventHandlers(GDKContextInfoPair.Value)
619     Завершает вызов без значения
```

<a id="sym-540740"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 624 · function

```
void FOnlineSubsystemGDK::EnableSessionEventHandlers(FGDKContextInfo & ContextInfo)
```

AST · строки 624–672

```
626 Объявляет — FGDKContextHandle& GDKContext = ContextInfo.Handle;
628 Если (!XblMultiplayerSubscriptionsEnabled(GDKContext))
630   Вызывает XblMultiplayerSetSubscriptionsEnabled(GDKContext, true)
633 Если (ContextInfo.SessionChangedContext == INVALID_XBL_FUNCTION_CONTEXT)
635   Объявляет — auto SessionChanged = [](void* Context, XblMultiplayerSessionChangeEventArgs EventArgs) { FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); pThis->SessionMessageRouterInterface->OnMultiplayerSessionChanged((const XblMultiplayerSessionChangeEventArgs&)EventArgs); };
641   Записывает в ContextInfo.SessionChangedContext значение XblMultiplayerAddSessionChangedHandler(GDKContext, SessionChanged, this)
644 Если (ContextInfo.ConnectionIdChangedContext == INVALID_XBL_FUNCTION_CONTEXT)
646   Объявляет — auto ConnectionIdChanged = [](void* Context) { FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); pThis->ExecuteNextTick([pThis]() { pThis->SessionMessageRouterInterface->OnMultiplayerConnectionIdChanged(); }); };
656   Записывает в ContextInfo.ConnectionIdChangedContext значение XblMultiplayerAddConnectionIdChangedHandler(GDKContext, ConnectionIdChanged, this)
659 Если (ContextInfo.SubscriptionLostContext == INVALID_XBL_FUNCTION_CONTEXT)
661   Объявляет — auto SubscriptionLost = [](void* Context) { FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); pThis->ExecuteNextTick([pThis]() { pThis->SessionMessageRouterInterface->OnMultiplayerSubscriptionLost(); }); };
670   Записывает в ContextInfo.SubscriptionLostContext значение XblMultiplayerAddSubscriptionLostHandler(GDKContext, SubscriptionLost, this)
```

<a id="sym-540741"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 636 · function

```
FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0902(void* Context, XblMultiplayerSessionChangeEventArgs EventArgs)
```

Лямбда AST · строки 636–639

```
635 Захват лямбды — []
637 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
638 Вызывает pThis->SessionMessageRouterInterface->OnMultiplayerSessionChanged((const XblMultiplayerSessionChangeEventArgs&)EventArgs)
```

<a id="sym-540742"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 647 · function

```
FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0a02(void* Context)
```

Лямбда AST · строки 647–654

```
646 Захват лямбды — []
648 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
650 Вызывает pThis->ExecuteNextTick([pThis]() { pThis->SessionMessageRouterInterface->OnMultiplayerConnectionIdChanged(); })
```

<a id="sym-540743"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0a02::__anon66b30e8d0b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 651 · function

```
FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0a02::__anon66b30e8d0b02()
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — [pThis]
652 Вызывает pThis->SessionMessageRouterInterface->OnMultiplayerConnectionIdChanged()
```

<a id="sym-540744"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 662 · function

```
FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0c02(void* Context)
```

Лямбда AST · строки 662–668

```
661 Захват лямбды — []
663 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
664 Вызывает pThis->ExecuteNextTick([pThis]() { pThis->SessionMessageRouterInterface->OnMultiplayerSubscriptionLost(); })
```

<a id="sym-540745"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0c02::__anon66b30e8d0d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 665 · function

```
FOnlineSubsystemGDK::EnableSessionEventHandlers::__anon66b30e8d0c02::__anon66b30e8d0d02()
```

Лямбда AST · строки 665–667

```
664 Захват лямбды — [pThis]
666 Вызывает pThis->SessionMessageRouterInterface->OnMultiplayerSubscriptionLost()
```

<a id="sym-540746"></a>

## FOnlineSubsystemGDK::DisableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 674 · function

```
void FOnlineSubsystemGDK::DisableSessionEventHandlers(FGDKContextInfo & ContextInfo) const
```

AST · строки 674–695

```
676 Если (ContextInfo.SessionChangedContext != INVALID_XBL_FUNCTION_CONTEXT)
678   Вызывает XblMultiplayerRemoveSessionChangedHandler(ContextInfo.Handle, ContextInfo.SessionChangedContext)
681 Если (ContextInfo.ConnectionIdChangedContext != INVALID_XBL_FUNCTION_CONTEXT)
683   Вызывает XblMultiplayerRemoveConnectionIdChangedHandler(ContextInfo.Handle, ContextInfo.ConnectionIdChangedContext)
686 Если (ContextInfo.SubscriptionLostContext != INVALID_XBL_FUNCTION_CONTEXT)
688   Вызывает XblMultiplayerRemoveSubscriptionLostHandler(ContextInfo.Handle, ContextInfo.SubscriptionLostContext)
691 Если (XblMultiplayerSubscriptionsEnabled(ContextInfo.Handle))
693   Вызывает XblMultiplayerSetSubscriptionsEnabled(ContextInfo.Handle, false)
```

<a id="sym-540747"></a>

## FOnlineSubsystemGDK::GetCertificateDictionary

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 697 · function

```
TMap<FGuid,TArray<uint8>> FOnlineSubsystemGDK::GetCertificateDictionary() const
```

AST · строки 697–701

```
699 Объявляет — FScopeLock Lock(&DTLSDictionariesLock);
700 Возвращает DTLSCertificateDictionary
```

<a id="sym-540748"></a>

## FOnlineSubsystemGDK::DeleteGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 703 · function

```
void FOnlineSubsystemGDK::DeleteGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 703–729

```
705 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
707 Объявляет — uint64_t Xuid;
708 Если ( FAILED(XalUserGetId(GDKUser, &Xuid)) )
710   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemGDK::DeleteGDKContext - can't get xal for user"))
711   Завершает вызов без значения
714 Перебор — for (UserContextWrapperPtr UserContextWrapper : UserContextWrappers)
716   Если (UserContextWrapper->UserId == Xuid)
718     Вызывает UserContextWrappers.Remove(UserContextWrapper)
719     Выходит из ближайшего цикла или switch — break;
723 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(Xuid);
724 Если (ensure(GDKContextInfoPtr))
726   Вызывает DeleteGDKContextInternal(Xuid, *GDKContextInfoPtr)
727   Вызывает CachedGDKContexts.Remove(Xuid)
```

<a id="sym-540749"></a>

## FOnlineSubsystemGDK::DeleteGDKContextInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 731 · function

```
void FOnlineSubsystemGDK::DeleteGDKContextInternal(uint64 Xuid,FGDKContextInfo & ContextInfo) const
```

AST · строки 731–748

```
734 Объявляет — const FOnlinePresenceGDKPtr PresencePtr = GetPresenceGDK();
735 Если (PresencePtr.IsValid())
737   Вызывает PresencePtr->UnsubscribeFromAllPresenceUpdatesForUser(ContextInfo.Handle)
738   Вызывает PresencePtr->ClearAllStatUpdateSubscriptionsForUser(FUniqueNetIdGDK::Create(Xuid))
740 Вызывает XblUserStatisticsRemoveStatisticChangedHandler(ContextInfo.Handle, ContextInfo.StatisticChangedContext)
741 Вызывает XblPresenceRemoveTitlePresenceChangedHandler(ContextInfo.Handle, ContextInfo.TitlePresenceChangedContext)
742 Вызывает XblPresenceRemoveDevicePresenceChangedHandler(ContextInfo.Handle, ContextInfo.DevicePresenceChangedContext)
743 Вызывает XblSocialRemoveSocialRelationshipChangedHandler(ContextInfo.Handle, ContextInfo.RelationshipChangedContext)
745 Вызывает DisableSessionEventHandlers(ContextInfo)
747 Вызывает ContextInfo.Handle.Clear()
```

<a id="sym-540750"></a>

## FOnlineSubsystemGDK::OnUserLoginChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 750 · function

```
void FOnlineSubsystemGDK::OnUserLoginChange(bool bIsSignIn,int32 PlatformUserId,int32 UserIndex)
```

AST · строки 750–769

```
752 Если (ensure(IdentityInterface.IsValid()))
754   Объявляет — const FGDKUserHandle UserHandle = IdentityInterface->GetUserForPlatformUserId(PlatformUserId);
755   Если (ensure(UserHandle.IsValid()))
757     Если (bIsSignIn)
759       Вызывает CreateGDKContext(UserHandle)
761     Иначе
763       Вызывает DeleteGDKContext(UserHandle)
767   Вызывает IdentityInterface->OnUserLoginChange(bIsSignIn, PlatformUserId, UserIndex)
```

<a id="sym-540751"></a>

## FOnlineSubsystemGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 772 · function

```
void FOnlineSubsystemGDK::HandleAppResume()
```

Передаёт управление RefreshNetworkConnectivityLevel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 772–778

```
777 Вызывает RefreshNetworkConnectivityLevel()
```

<a id="sym-540752"></a>

## FOnlineSubsystemGDK::Shutdown

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 780 · function

```
bool FOnlineSubsystemGDK::Shutdown()
```

AST · строки 780–894

```
782 Ветка препроцессора — #if WITH_EDITOR
783   Если (!bIsInitialized && GIsEditor)
785     Возвращает true
787   Записывает в bIsInitialized значение false
789 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
791 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemGDK::Shutdown()"))
793 Вызывает XblRemoveServiceCallRoutedHandler(ServiceCallRoutedHandlerContext)
794 Записывает в ServiceCallRoutedHandlerContext значение INVALID_XBL_FUNCTION_CONTEXT
797 Объявляет — IGDKRuntimeModule* GDKRuntimeModule = IGDKRuntimeModule::TryGet();
798 Объявляет — bool bGRDKAvailable = GDKRuntimeModule && GDKRuntimeModule->IsAvailable();
800 Если (bGRDKAvailable && XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
802   Если (NetworkConnectivityHandle.IsSet())
804     Объявляет — bool bWait = true;
805     Вызывает XNetworkingUnregisterConnectivityHintChanged(NetworkConnectivityHandle.GetValue(), bWait)
806     Вызывает NetworkConnectivityHandle.Reset()
810 Вызывает OnNetworkRequestDTLSCertificate.Unbind()
811 Вызывает OnNetworkGeneratedDTLSCertificate.Unbind()
813 Вызывает FCoreDelegates::OnUserLoginChangedEvent.Remove(UserLoginChanged)
814 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(AppInitComplete)
816 Если (bGRDKAvailable && XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
822 Если (bGRDKAvailable && XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XUser))
824   Вызывает XalUserUnregisterChangeEventHandler(OnUserStateChanged)
827 Вызывает FOnlineSubsystemImpl::Shutdown()
829 Если (OnlineAsyncTaskThread.IsValid())
832   Вызывает OnlineAsyncTaskThread->Kill(true)
833   Вызывает OnlineAsyncTaskThread.Reset()
836 Если (OnlineAsyncTaskThreadRunnable.IsValid())
838   Вызывает OnlineAsyncTaskThreadRunnable.Reset()
841 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
849 Вызывает DESTRUCT_INTERFACE(UserInterface)
850 Вызывает DESTRUCT_INTERFACE(PresenceInterface)
851 Вызывает DESTRUCT_INTERFACE(AchievementInterface)
852 Вызывает DESTRUCT_INTERFACE(StatsInterface)
853 Вызывает DESTRUCT_INTERFACE(EventsInterface)
854 Вызывает DESTRUCT_INTERFACE(ExternalUIInterface)
855 Вызывает DESTRUCT_INTERFACE(VoiceInterface)
856 Вызывает DESTRUCT_INTERFACE(LeaderboardsInterface)
857 Вызывает DESTRUCT_INTERFACE(FriendInterface)
858 Вызывает DESTRUCT_INTERFACE(MessageSanitizer)
859 Вызывает DESTRUCT_INTERFACE(SessionInterface)
860 Вызывает DESTRUCT_INTERFACE(PurchaseInterface)
861 Вызывает DESTRUCT_INTERFACE(StoreInterface)
862 Вызывает DESTRUCT_INTERFACE(IdentityInterface)
863 Вызывает DESTRUCT_INTERFACE(MatchmakingInterfaceGDK)
864 Вызывает DESTRUCT_INTERFACE(SessionMessageRouterInterface)
866 Операция — #undef DESTRUCT_INTERFACE
868 Перебор — for (TPair<uint64,FGDKContextInfo>& GDKContextInfo : CachedGDKContexts)
870   Вызывает DeleteGDKContextInternal(GDKContextInfo.Key, GDKContextInfo.Value)
872 Вызывает CachedGDKContexts.Reset()
874 Если (bGRDKAvailable && XblTaskQueue.IsValid() && XblTaskQueue->GetQueue() != nullptr)
876   Объявляет — XAsyncBlock AsyncBlockXbl = {0};
877   Записывает в AsyncBlockXbl.queue значение XblTaskQueue->GetQueue()
878   Вызывает XblCleanupAsync(&AsyncBlockXbl)
879   Вызывает XblTaskQueue->BlockUntilComplete(AsyncBlockXbl)
881   Объявляет — XAsyncBlock AsyncBlockXal = {0};
882   Записывает в AsyncBlockXal.queue значение XblTaskQueue->GetQueue()
883   Вызывает XalCleanupAsync(&AsyncBlockXal)
884   Вызывает XblTaskQueue->BlockUntilComplete(AsyncBlockXal)
886   Вызывает XblTaskQueue->CancelPendingTasksAndDestroyQueue()
889 Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
890   Вызывает FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.Remove(OnOnlineSubsystemCreated)
893 Возвращает true
```

<a id="sym-540753"></a>

## FOnlineSubsystemGDK::GetAppId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 896 · function

```
FString FOnlineSubsystemGDK::GetAppId() const
```

AST · строки 896–900

```
898 Объявляет — static const FString TitleIdStr(FString::Printf(TEXT("%d"), TitleId));
899 Возвращает TitleIdStr
```

<a id="sym-540754"></a>

## FOnlineSubsystemGDK::Exec

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 902 · function

```
bool FOnlineSubsystemGDK::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 902–927

```
904 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
906   Возвращает true
909 Объявляет — bool bWasHandled = false;
910 Если (FParse::Command(&Cmd, TEXT("STATS")))
912   Если (StatsInterface.IsValid())
914     Записывает в bWasHandled значение StatsInterface->HandleExec(InWorld, Cmd, Ar)
917 Иначе
917   Если (FParse::Command(&Cmd, TEXT("SANITIZESTRING")))
919     Записывает в bWasHandled значение HandleSanitizeStringExecCommands(InWorld, Cmd, Ar)
921   Иначе
921     Если (FParse::Command(&Cmd, TEXT("SANITIZESTRINGS")))
923       Записывает в bWasHandled значение HandleSanitizeStringsExecCommands(InWorld, Cmd, Ar)
926 Возвращает bWasHandled
```

<a id="sym-540755"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringExecCommands

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 929 · function

```
bool FOnlineSubsystemGDK::HandleSanitizeStringExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 929–942

```
931 Объявляет — bool bWasHandled = false;
932 Объявляет — FString StringToSanitize(Cmd);
933 Если (!StringToSanitize.IsEmpty())
935   Вызывает MessageSanitizer->SanitizeDisplayName(StringToSanitize, FOnMessageProcessed::CreateLambda([this, StringToSanitize](bool Success, const FString& SanitizedMessage) { UE_LOG_ONLINE(Verbose, TEXT(" Sanitized String: %s ---> %s"), *StringToSanitize, *SanitizedMessage); }))
939   Записывает в bWasHandled значение true
941 Возвращает bWasHandled
```

<a id="sym-540756"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringExecCommands::__anon66b30e8d0e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 936 · function

```
FOnlineSubsystemGDK::HandleSanitizeStringExecCommands::__anon66b30e8d0e02(bool Success, const FString& SanitizedMessage)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [this, StringToSanitize]
937 Вызывает UE_LOG_ONLINE(Verbose, TEXT(" Sanitized String: %s ---> %s"), *StringToSanitize, *SanitizedMessage)
```

<a id="sym-540757"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 944 · function

```
bool FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 944–964

```
946 Объявляет — bool bWasHandled = false;
947 Объявляет — TArray<FString> ArrayToSanitize;
948 Цикл — for (FString StringToSanitize = FParse::Token(Cmd, false); !StringToSanitize.IsEmpty(); StringToSanitize = FParse::Token(Cmd, false))
950   Вызывает ArrayToSanitize.Add(StringToSanitize)
952 Если (ArrayToSanitize.Num() > 0)
954   Вызывает MessageSanitizer->SanitizeDisplayNames(ArrayToSanitize, FOnMessageArrayProcessed::CreateLambda([this, ArrayToSanitize](bool Success, const TArray<FString>& SanitizedArrayMessage) { for (int i=0; i < SanitizedArrayMessage.Num(); i++) { UE_LOG_ONLINE(Verbose, TEXT(" Sanitized String: %s ----> %s"), *ArrayToSanitize[i] , *SanitizedArrayMessage[i]); } }))
961   Записывает в bWasHandled значение true
963 Возвращает bWasHandled
```

<a id="sym-540758"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands::__anon66b30e8d0f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 955 · function

```
FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands::__anon66b30e8d0f02(bool Success, const TArray<FString>& SanitizedArrayMessage)
```

Лямбда AST · строки 955–960

```
954 Захват лямбды — [this, ArrayToSanitize]
956 Цикл — for (int i=0; i < SanitizedArrayMessage.Num(); i++)
958   Вызывает UE_LOG_ONLINE(Verbose, TEXT(" Sanitized String: %s ----> %s"), *ArrayToSanitize[i] , *SanitizedArrayMessage[i])
```

<a id="sym-540759"></a>

## FOnlineSubsystemGDK::GetOnlineServiceName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 966 · function

```
FText FOnlineSubsystemGDK::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemGDK", "OnlineServiceName", "Xbox network". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–969

```
968 Возвращает NSLOCTEXT("OnlineSubsystemGDK", "OnlineServiceName", "Xbox network")
```

<a id="sym-540760"></a>

## FOnlineSubsystemGDK::GetSocialPlatformName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 971 · function

```
FText FOnlineSubsystemGDK::GetSocialPlatformName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemGDK", "SocialPlatformName", "Xbox network". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает NSLOCTEXT("OnlineSubsystemGDK", "SocialPlatformName", "Xbox network")
```

<a id="sym-540761"></a>

## FOnlineSubsystemGDK::GetTitleProductId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 976 · function

```
const FString & FOnlineSubsystemGDK::GetTitleProductId() const
```

Границы Ctags · строки 976–985

```
978 Объявляет — static FString TitleProductId;
979 Если (TitleProductId.IsEmpty())
981   Вызывает GConfig->GetString(TEXT("/Script/GDKPlatformEditor.GDKTargetSettings"), TEXT("ProductId"), TitleProductId, GEngineIni)
984 Возвращает TitleProductId
```

<a id="sym-540762"></a>

## FOnlineSubsystemGDK::GetAsyncTaskManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 987 · function

```
FOnlineAsyncTaskManagerGDK * FOnlineSubsystemGDK::GetAsyncTaskManager()
```

AST · строки 987–992

```
989 Вызывает check(OnlineAsyncTaskThreadRunnable != nullptr)
991 Возвращает OnlineAsyncTaskThreadRunnable.Get()
```

<a id="sym-540763"></a>

## FOnlineSubsystemGDK::QueueAsyncTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 994 · function

```
void FOnlineSubsystemGDK::QueueAsyncTask(FOnlineAsyncTask * const AsyncTask,const bool bCanRunInParallel)
```

AST · строки 994–1006

```
996 Вызывает check(OnlineAsyncTaskThreadRunnable)
998 Если (bCanRunInParallel)
1000   Вызывает OnlineAsyncTaskThreadRunnable->AddToParallelTasks(AsyncTask)
1002 Иначе
1004   Вызывает OnlineAsyncTaskThreadRunnable->AddToInQueue(AsyncTask)
```

<a id="sym-540764"></a>

## FOnlineSubsystemGDK::QueueAsyncEvent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1008 · function

```
void FOnlineSubsystemGDK::QueueAsyncEvent(FOnlineAsyncEvent<FOnlineSubsystemGDK> * const AsyncEvent)
```

AST · строки 1008–1013

```
1010 Вызывает check(OnlineAsyncTaskThreadRunnable)
1012 Вызывает OnlineAsyncTaskThreadRunnable->AddToOutQueue(AsyncEvent)
```

<a id="sym-540765"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1035 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(int32 LocalUserNum)
```

AST · строки 1035–1049

```
1037 Если (!IdentityInterface.IsValid())
1039   Возвращает FGDKContextHandle()
1042 Объявляет — auto GDKUser = IdentityInterface->GetUserForPlatformUserId(LocalUserNum);
1043 Если (!GDKUser)
1045   Возвращает FGDKContextHandle()
1048 Возвращает GetGDKContext(GDKUser)
```

<a id="sym-540766"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1051 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(uint64 GDKUserId)
```

AST · строки 1051–1064

```
1053 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
1055 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(GDKUserId);
1056 Если (GDKContextInfoPtr)
1058   Вызывает check(GDKContextInfoPtr->Handle.IsValid())
1059   Возвращает GDKContextInfoPtr->Handle
1062 Вызывает UE_LOG_ONLINE(Warning, TEXT("There is no GDKContext for user xuid passed into FOnlineSubsystemGDK::GetGDKContext - maybe user has already signed out"))
1063 Возвращает FGDKContextHandle()
```

<a id="sym-540767"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1066 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(const FUniqueNetId & UserId)
```

AST · строки 1066–1070

```
1068 Объявляет — uint64 XUserId = static_cast<const FUniqueNetIdGDK&>(UserId).ToUint64();
1069 Возвращает GetGDKContext(XUserId)
```

<a id="sym-540768"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1072 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(FGDKMultiplayerSessionHandle Session)
```

AST · строки 1072–1081

```
1074 Объявляет — const XblMultiplayerSessionMember* CurrentUser = XblMultiplayerSessionCurrentUser(Session);
1075 Если (!CurrentUser)
1077   Возвращает FGDKContextHandle()
1080 Возвращает GetGDKContext(CurrentUser->Xuid)
```

<a id="sym-540769"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1083 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 1083–1100

```
1085 Если (!GDKUser.IsValid())
1087   Вызывает UE_LOG_ONLINE(Error, TEXT("Invalid GDKUser passed into FOnlineSubsystemGDK::GetGDKContext"))
1088   Возвращает FGDKContextHandle()
1091 Объявляет — uint64 UserId = 0;
1092 Объявляет — HRESULT Result = XUserGetId(GDKUser, &UserId);
1093 Если (Result != S_OK)
1095   Вызывает UE_LOG_ONLINE(Error, TEXT("Cannot get xuid for GDKUser passed into FOnlineSubsystemGDK::GetGDKContext"))
1096   Возвращает FGDKContextHandle()
1099 Возвращает GetGDKContext(UserId)
```

<a id="sym-540770"></a>

## FOnlineSubsystemGDK::CreateGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1102 · function

```
FGDKContextHandle FOnlineSubsystemGDK::CreateGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 1102–1273

```
1104 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1106 Вызывает checkf(XblTaskQueue->GetQueue() != nullptr, TEXT("attempting to create GDK context after shutdown"))
1108 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
1110 Объявляет — uint64 Xuid = 0;
1111 Объявляет — HRESULT Result = XUserGetId(GDKUser, &Xuid);
1112 Если (Result != S_OK)
1114   Вызывает UE_LOG_ONLINE(Error, TEXT("Invalid GDKUser passed into FOnlineSubsystemGDK::CreateGDKContext"))
1115   Возвращает FGDKContextHandle()
1118 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(Xuid);
1119 Если (ensure(GDKContextInfoPtr == nullptr))
1121   Объявляет — FGDKContextHandle GDKContext;
1122   Объявляет — TWeakPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> LambdaWeakThis = AsShared();
1124   Записывает в Result значение XblContextCreateHandle(GDKUser, GDKContext.GetInitReference())
1125   Если (GDKContext)
1127     Объявляет — FGDKContextInfo& ContextInfo = CachedGDKContexts.Emplace(Xuid, GDKContext);
1130     Объявляет — auto SocialRelationshipsChanged = [](const XblSocialRelationshipChangeEventArgs* EventArgs, void* Context) { FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(EventArgs->callerXboxUserId); UE_LOG_ONLINE(Verbose, TEXT("Received SocialRelationshipChange event for player %s"), *GDKNetId->ToString()); FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); // Call on the game thread pThis->ExecuteNextTick([pThis, GDKNetId]() { const FOnlineIdentityGDKPtr IdentityPtr = pThis->GetIdentityGDK(); if (!IdentityPtr.IsValid()) { UE_LOG_ONLINE(Warning, TEXT("Received unhandleable SocialRelationshipChange event for player %s"), *GDKNetId->ToString()); return; } const int32 LocalUserNum = IdentityPtr->GetPlatformUserIdFromUniqueNetId(*GDKNetId); if (LocalUserNum == -1) { UE_LOG_ONLINE(Warning, TEXT("Received SocialRelationshipChange event for unknown player %s"), *GDKNetId->ToString()); return; } // Requery our friends list const FOnlineFriendsGDKPtr FriendsPtr = pThis->GetFriendsGDK(); if (FriendsPtr.IsValid()) { if (!FriendsPtr->ReadFriendsList(LocalUserNum, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete())) { UE_LOG_ONLINE(Warning, TEXT("Failed to requery friends list for player %s after SocialRelationshipChange"), *GDKNetId->ToString()); } } }); };
1167     Записывает в ContextInfo.RelationshipChangedContext значение XblSocialAddSocialRelationshipChangedHandler(GDKContext, SocialRelationshipsChanged, this)
1171     Объявляет — auto DevicePresenceChangedHandler = [](void* Context, uint64_t xuid, XblPresenceDeviceType deviceType, bool isUserLoggedOnDevice) { FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(xuid); UE_LOG_ONLINE(Verbose, TEXT("Received DevicePresenceChanged Event Player:%s DeviceType:%d IsUserLoggedIn:%d"), *GDKNetId->ToString(), EnumToUnderlyingType(deviceType), isUserLoggedOnDevice); FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context); pThis->ExecuteNextTick([pThis, xuid, deviceType, isUserLoggedOnDevice, GDKNetId]() { const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK(); if (PresencePtr.IsValid()) { PresencePtr->OnPresenceDeviceChanged(*GDKNetId, deviceType, isUserLoggedOnDevice); } }); };
1187     Записывает в ContextInfo.DevicePresenceChangedContext значение XblPresenceAddDevicePresenceChangedHandler(GDKContext, DevicePresenceChangedHandler, this)
1189     Объявляет — auto TitlePresenceChangedHandler = [](void* InContext, uint64 InXuid, uint32 InTitleId, XblPresenceTitleState InTitleState) { FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(InXuid); UE_LOG_ONLINE(Verbose, TEXT("Received TitlePresenceChanged Event Player: %s TitleId: %u TitleState:%d"), *GDKNetId->ToString(), InTitleId, EnumToUnderlyingType(InTitleState)); FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(InContext); pThis->ExecuteNextTick([pThis, InXuid, InTitleId, InTitleState, GDKNetId]() { const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK(); if (PresencePtr.IsValid()) { PresencePtr->OnPresenceTitleChanged(*GDKNetId, InTitleId, InTitleState); } }); };
1205     Записывает в ContextInfo.TitlePresenceChangedContext значение XblPresenceAddTitlePresenceChangedHandler(GDKContext, TitlePresenceChangedHandler, this)
1208     Объявляет — TWeakPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> WeakThisLocal = AsShared();
1210     Объявляет — int32 Idx = UserContextWrappers.Add(MakeShared<UserContextWrapper, ESPMode::ThreadSafe>(WeakThisLocal, Xuid));
1212     Записывает в ContextInfo.StatisticChangedContext значение XblUserStatisticsAddStatisticChangedHandler( GDKContext, [](XblStatisticChangeEventArgs statisticChangeEventArgs, void* Context) { FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(statisticChangeEventArgs.xboxUserId); const FString StatName(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.statisticName)); const FString StatValue(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.value)); const FString StatType(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.statisticType)); UE_LOG_ONLINE(VeryVerbose, TEXT("Received StatisticChanged Event Player:%s StatName: %ls NewValue: %ls"), *GDKNetId->ToString(), *StatName, *StatValue); // This delegate will be unbound in DeleteGDKContext before the corresponding entry for UserContextWrappers is deleted, so pThis should always be valid UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context); TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared(); TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid() || !StrongThis->Sys.IsValid()) { UE_LOG_ONLINE(Verbose, TEXT("Ignoring StatisticChanged as we went away")); return; } TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> Subsystem = StrongThis->Sys.Pin(); Subsystem->ExecuteNextTick([WeakThis, GDKNetId, StatName, StatValue, StatType]() { TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid() || !StrongThis->Sys.IsValid()) { UE_LOG_ONLINE(Verbose, TEXT("Ignoring StatisticChanged as we went away")); return; } TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> Subsystem = StrongThis->Sys.Pin(); if (FOnlinePresenceGDKPtr PresencePtr = Subsystem->GetPresenceGDK()) { // Sending the source net ID as a string and creating here (instead of creating the shared ref up top and capturing that down) // as ID shared refs aren't thread safe and this callback in particular is prone to issues with a null SourceNetId if captured by shared ref. FUniqueNetIdGDKRef SourceNetId = FUniqueNetIdGDK::Create(StrongThis->UserId); PresencePtr->ProcessStatUpdate(SourceNetId, GDKNetId, StatName, StatValue, StatType); } // If we were to trigger functionality on the Stats Interface, this would be a good place }); }, UserContextWrappers[Idx].Get())
1260     Возвращает GDKContext
1262   Иначе
1264     Вызывает UE_LOG_ONLINE(Warning, TEXT("GDKContext creation failed. Error: %d."), Result)
1265     Возвращает FGDKContextHandle()
1268 Иначе
1270   Вызывает check(GDKContextInfoPtr->Handle.IsValid())
1271   Возвращает GDKContextInfoPtr->Handle
```

<a id="sym-540771"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1131 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1002(const XblSocialRelationshipChangeEventArgs* EventArgs, void* Context)
```

Лямбда AST · строки 1131–1164

```
1130 Захват лямбды — []
1132 Объявляет — FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(EventArgs->callerXboxUserId);
1133 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Received SocialRelationshipChange event for player %s"), *GDKNetId->ToString())
1135 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
1138 Вызывает pThis->ExecuteNextTick([pThis, GDKNetId]() { const FOnlineIdentityGDKPtr IdentityPtr = pThis->GetIdentityGDK(); if (!IdentityPtr.IsValid()) { UE_LOG_ONLINE(Warning, TEXT("Received unhandleable SocialRelationshipChange event for player %s"), *GDKNetId->ToString()); return; } const int32 LocalUserNum = IdentityPtr->GetPlatformUserIdFromUniqueNetId(*GDKNetId); if (LocalUserNum == -1) { UE_LOG_ONLINE(Warning, TEXT("Received SocialRelationshipChange event for unknown player %s"), *GDKNetId->ToString()); return; } // Requery our friends list const FOnlineFriendsGDKPtr FriendsPtr = pThis->GetFriendsGDK(); if (FriendsPtr.IsValid()) { if (!FriendsPtr->ReadFriendsList(LocalUserNum, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete())) { UE_LOG_ONLINE(Warning, TEXT("Failed to requery friends list for player %s after SocialRelationshipChange"), *GDKNetId->ToString()); } } })
```

<a id="sym-540772"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1002::__anon66b30e8d1102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1139 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1002::__anon66b30e8d1102()
```

Лямбда AST · строки 1139–1163

```
1138 Захват лямбды — [pThis, GDKNetId]
1140 Объявляет — const FOnlineIdentityGDKPtr IdentityPtr = pThis->GetIdentityGDK();
1141 Если (!IdentityPtr.IsValid())
1143   Вызывает UE_LOG_ONLINE(Warning, TEXT("Received unhandleable SocialRelationshipChange event for player %s"), *GDKNetId->ToString())
1144   Завершает вызов без значения
1147 Объявляет — const int32 LocalUserNum = IdentityPtr->GetPlatformUserIdFromUniqueNetId(*GDKNetId);
1148 Если (LocalUserNum == -1)
1150   Вызывает UE_LOG_ONLINE(Warning, TEXT("Received SocialRelationshipChange event for unknown player %s"), *GDKNetId->ToString())
1151   Завершает вызов без значения
1155 Объявляет — const FOnlineFriendsGDKPtr FriendsPtr = pThis->GetFriendsGDK();
1156 Если (FriendsPtr.IsValid())
1158   Если (!FriendsPtr->ReadFriendsList(LocalUserNum, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete()))
1160     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to requery friends list for player %s after SocialRelationshipChange"), *GDKNetId->ToString())
```

<a id="sym-540773"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1172 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1202(void* Context, uint64_t xuid, XblPresenceDeviceType deviceType, bool isUserLoggedOnDevice)
```

Лямбда AST · строки 1172–1185

```
1171 Захват лямбды — []
1173 Объявляет — FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(xuid);
1174 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Received DevicePresenceChanged Event Player:%s DeviceType:%d IsUserLoggedIn:%d"), *GDKNetId->ToString(), EnumToUnderlyingType(deviceType), isUserLoggedOnDevice)
1176 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(Context);
1177 Вызывает pThis->ExecuteNextTick([pThis, xuid, deviceType, isUserLoggedOnDevice, GDKNetId]() { const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK(); if (PresencePtr.IsValid()) { PresencePtr->OnPresenceDeviceChanged(*GDKNetId, deviceType, isUserLoggedOnDevice); } })
```

<a id="sym-540774"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1202::__anon66b30e8d1302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1178 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1202::__anon66b30e8d1302()
```

Лямбда AST · строки 1178–1184

```
1177 Захват лямбды — [pThis, xuid, deviceType, isUserLoggedOnDevice, GDKNetId]
1179 Объявляет — const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK();
1180 Если (PresencePtr.IsValid())
1182   Вызывает PresencePtr->OnPresenceDeviceChanged(*GDKNetId, deviceType, isUserLoggedOnDevice)
```

<a id="sym-540775"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1190 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1402(void* InContext, uint64 InXuid, uint32 InTitleId, XblPresenceTitleState InTitleState)
```

Лямбда AST · строки 1190–1203

```
1189 Захват лямбды — []
1191 Объявляет — FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(InXuid);
1192 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Received TitlePresenceChanged Event Player: %s TitleId: %u TitleState:%d"), *GDKNetId->ToString(), InTitleId, EnumToUnderlyingType(InTitleState))
1194 Объявляет — FOnlineSubsystemGDK* pThis = reinterpret_cast<FOnlineSubsystemGDK*>(InContext);
1195 Вызывает pThis->ExecuteNextTick([pThis, InXuid, InTitleId, InTitleState, GDKNetId]() { const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK(); if (PresencePtr.IsValid()) { PresencePtr->OnPresenceTitleChanged(*GDKNetId, InTitleId, InTitleState); } })
```

<a id="sym-540776"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1402::__anon66b30e8d1502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1196 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1402::__anon66b30e8d1502()
```

Лямбда AST · строки 1196–1202

```
1195 Захват лямбды — [pThis, InXuid, InTitleId, InTitleState, GDKNetId]
1197 Объявляет — const FOnlinePresenceGDKPtr PresencePtr = pThis->GetPresenceGDK();
1198 Если (PresencePtr.IsValid())
1200   Вызывает PresencePtr->OnPresenceTitleChanged(*GDKNetId, InTitleId, InTitleState)
```

<a id="sym-540777"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1215 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1602(XblStatisticChangeEventArgs statisticChangeEventArgs, void* Context)
```

Лямбда AST · строки 1215–1257

```
1214 Захват лямбды — []
1216 Объявляет — FUniqueNetIdGDKRef GDKNetId = FUniqueNetIdGDK::Create(statisticChangeEventArgs.xboxUserId);
1217 Объявляет — const FString StatName(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.statisticName));
1218 Объявляет — const FString StatValue(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.value));
1219 Объявляет — const FString StatType(UTF8_TO_TCHAR(statisticChangeEventArgs.latestStatistic.statisticType));
1220 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Received StatisticChanged Event Player:%s StatName: %ls NewValue: %ls"), *GDKNetId->ToString(), *StatName, *StatValue)
1222 Объявляет — UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context);
1224 Объявляет — TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared();
1226 Объявляет — TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin();
1228 Если (!StrongThis.IsValid() || !StrongThis->Sys.IsValid())
1230   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Ignoring StatisticChanged as we went away"))
1231   Завершает вызов без значения
1234 Объявляет — TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> Subsystem = StrongThis->Sys.Pin();
1236 Вызывает Subsystem->ExecuteNextTick([WeakThis, GDKNetId, StatName, StatValue, StatType]() { TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin(); if (!StrongThis.IsValid() || !StrongThis->Sys.IsValid()) { UE_LOG_ONLINE(Verbose, TEXT("Ignoring StatisticChanged as we went away")); return; } TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> Subsystem = StrongThis->Sys.Pin(); if (FOnlinePresenceGDKPtr PresencePtr = Subsystem->GetPresenceGDK()) { // Sending the source net ID as a string and creating here (instead of creating the shared ref up top and capturing that down) // as ID shared refs aren't thread safe and this callback in particular is prone to issues with a null SourceNetId if captured by shared ref. FUniqueNetIdGDKRef SourceNetId = FUniqueNetIdGDK::Create(StrongThis->UserId); PresencePtr->ProcessStatUpdate(SourceNetId, GDKNetId, StatName, StatValue, StatType); } // If we were to trigger functionality on the Stats Interface, this would be a good place })
```

<a id="sym-540778"></a>

## FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1602::__anon66b30e8d1702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1237 · function

```
FOnlineSubsystemGDK::CreateGDKContext::__anon66b30e8d1602::__anon66b30e8d1702()
```

Лямбда AST · строки 1237–1255

```
1236 Захват лямбды — [WeakThis, GDKNetId, StatName, StatValue, StatType]
1238 Объявляет — TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin();
1239 Если (!StrongThis.IsValid() || !StrongThis->Sys.IsValid())
1241   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Ignoring StatisticChanged as we went away"))
1242   Завершает вызов без значения
1245 Объявляет — TSharedPtr<FOnlineSubsystemGDK, ESPMode::ThreadSafe> Subsystem = StrongThis->Sys.Pin();
1246 Если (FOnlinePresenceGDKPtr PresencePtr = Subsystem->GetPresenceGDK())
1250   Объявляет — FUniqueNetIdGDKRef SourceNetId = FUniqueNetIdGDK::Create(StrongThis->UserId);
1251   Вызывает PresencePtr->ProcessStatUpdate(SourceNetId, GDKNetId, StatName, StatValue, StatType)
```

<a id="sym-540779"></a>

## FOnlineSubsystemGDK::GetFirstValidContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1275 · function

```
FGDKContextHandle FOnlineSubsystemGDK::GetFirstValidContext()
```

AST · строки 1275–1287

```
1277 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
1278 Перебор — for (auto Pair : CachedGDKContexts)
1280   Если (Pair.Value.Handle.IsValid())
1282     Возвращает Pair.Value.Handle
1286 Возвращает FGDKContextHandle()
```

<a id="sym-540780"></a>

## FOnlineSubsystemGDK::CacheGDKSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1289 · function

```
void FOnlineSubsystemGDK::CacheGDKSession(const FName & SessionName,FGDKMultiplayerSessionHandle LatestSession)
```

AST · строки 1289–1320

```
1291 Вызывает check(IsInGameThread())
1293 Объявляет — bool bFoundSession = false;
1295 Объявляет — FNamedOnlineSessionPtr NamedSession = SessionInterface->GetNamedSessionPtr(SessionName);
1296 Если (NamedSession.IsValid())
1298   Вызывает UE_LOG_ONLINE(Log, TEXT("CacheGDKSession() Named Session is valid."))
1299   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
1300   Если (GDKInfo.IsValid())
1302     Вызывает GDKInfo->RefreshGDKInfo(LatestSession)
1303     Вызывает UE_LOG_ONLINE(Log, TEXT("CacheGDKSession() GDK Info is valid."))
1304     Записывает в bFoundSession значение true
1308 Если (MatchmakingInterfaceGDK.IsValid())
1310   Объявляет — FOnlineMatchTicketInfoPtr MatchTicket;
1311   Вызывает MatchmakingInterfaceGDK->GetMatchmakingTicket(SessionName, MatchTicket)
1312   Если (MatchTicket.IsValid())
1314     Вызывает MatchTicket->RefreshGDKInfo(LatestSession)
1315     Записывает в bFoundSession значение true
1319 Вызывает UE_CLOGF(!bFoundSession, LogOnline, Log, "Attempted to update GDK Session for session %ls, but found none.", *SessionName.ToString())
```

<a id="sym-540781"></a>

## FOnlineSubsystemGDK::SetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1322 · function

```
void FOnlineSubsystemGDK::SetLastDiffedSession(const FName & SessionName,FGDKMultiplayerSessionHandle LatestSession)
```

AST · строки 1322–1347

```
1325 Если (SessionInterface.IsValid())
1327   Объявляет — FNamedOnlineSessionPtr NamedSession = SessionInterface->GetNamedSessionPtr(SessionName);
1328   Если (NamedSession.IsValid())
1330     Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
1331     Если (GDKInfo.IsValid())
1333       Вызывает GDKInfo->SetLastDiffedMultiplayerSession(LatestSession)
1338 Если (MatchmakingInterfaceGDK.IsValid())
1340   Объявляет — FOnlineMatchTicketInfoPtr MatchTicket;
1341   Вызывает MatchmakingInterfaceGDK->GetMatchmakingTicket(SessionName, MatchTicket)
1342   Если (MatchTicket.IsValid())
1344     Вызывает MatchTicket->SetLastDiffedSession(LatestSession)
```

<a id="sym-540782"></a>

## FOnlineSubsystemGDK::GetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1349 · function

```
FGDKMultiplayerSessionHandle FOnlineSubsystemGDK::GetLastDiffedSession(const FName & SessionName)
```

AST · строки 1349–1374

```
1351 Если (SessionInterface.IsValid())
1353   Если (FNamedOnlineSession* NamedSession = SessionInterface->GetNamedSession(SessionName))
1355     Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
1356     Если (GDKInfo.IsValid())
1358       Возвращает GDKInfo->GetLastDiffedMultiplayerSession()
1363 Если (MatchmakingInterfaceGDK.IsValid())
1365   Объявляет — FOnlineMatchTicketInfoPtr MatchTicket;
1366   Вызывает MatchmakingInterfaceGDK->GetMatchmakingTicket(SessionName, MatchTicket)
1367   Если (MatchTicket.IsValid())
1369     Возвращает MatchTicket->GetLastDiffedSession()
1373 Возвращает FGDKMultiplayerSessionHandle()
```

<a id="sym-540783"></a>

## FOnlineSubsystemGDK::AreSessionReferencesEqual

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1376 · function

```
bool FOnlineSubsystemGDK::AreSessionReferencesEqual(const XblMultiplayerSessionReference * First,const XblMultiplayerSessionReference * Second)
```

AST · строки 1376–1381

```
1378 Возвращает (FCStringAnsi::Stricmp(First->Scid, Second->Scid) == 0 && FCStringAnsi::Stricmp(First->SessionTemplateName, Second->SessionTemplateName) == 0 && FCStringAnsi::Stricmp(First->SessionName, Second->SessionName) == 0)
```

<a id="sym-540784"></a>

## FAsyncEventConnectionStatusChanged::FAsyncEventConnectionStatusChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1389 · function

```
FAsyncEventConnectionStatusChanged::FAsyncEventConnectionStatusChanged(FOnlineSubsystemGDK * InGDKSubsystem,XNetworkingConnectivityLevelHint InConnectivityLevel)
```

AST · строки 1389–1393

```
1389 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem), ConnectivityLevel(InConnectivityLevel)
1392 Пустое тело функции.
```

<a id="sym-540785"></a>

## FAsyncEventConnectionStatusChanged::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1395 · function

```
void FAsyncEventConnectionStatusChanged::Finalize()
```

AST · строки 1395–1398

```
1396 Пустое тело функции.
```

<a id="sym-540786"></a>

## FAsyncEventConnectionStatusChanged::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1400 · function

```
FString FAsyncEventConnectionStatusChanged::ToString() const
```

Возвращает результат FString с аргументами "FAsyncEventConnectionStatusChanged". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1403

```
1402 Возвращает FString("FAsyncEventConnectionStatusChanged")
```

<a id="sym-540787"></a>

## FAsyncEventConnectionStatusChanged::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1405 · function

```
void FAsyncEventConnectionStatusChanged::TriggerDelegates()
```

AST · строки 1405–1452

```
1407 Объявляет — EOnlineServerConnectionStatus::Type ConvertedNetworkConnectivityLevelOnStack = EOnlineServerConnectionStatus::ServiceUnavailable;
1408 Если (ConnectivityLevel == XNetworkingConnectivityLevelHint::InternetAccess)
1410   Записывает в ConvertedNetworkConnectivityLevelOnStack значение EOnlineServerConnectionStatus::Connected
1414 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
1416   Объявляет — FName SubsysemInstanceName = Subsystem->GetInstanceName();
1417   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort>(Subsystem, FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate::CreateLambda([SubsysemInstanceName](bool bSuccess, uint16_t GDKPort) { if (!bSuccess) { UE_LOG_ONLINE_SESSION(Warning, TEXT("A CreateAndDispatchAsyncTaskParallel call failed.")); } else { #if WITH_ENGINE FURL::UrlConfig.DefaultPort = GDKPort; if (UWorld* World = GetWorldForOnline(SubsysemInstanceName)) { FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World); WorldContext.LastURL.Port = GDKPort; } UE_LOG_ONLINE(Log, TEXT("Preferred Local Udp Multiplayer Port set to %d. WorldContext LastURL Port updated"), GDKPort); #endif //WITH_ENGINE } }))
1440 Объявляет — const EOnlineServerConnectionStatus::Type OldStatus = Subsystem->ConvertedNetworkConnectivityLevel;
1442 Вызывает UE_LOG_ONLINE(Log, TEXT("NetworkStatusChangedEvent: OldConverted: %s, Converted: %s"), EOnlineServerConnectionStatus::ToString(OldStatus), EOnlineServerConnectionStatus::ToString(ConvertedNetworkConnectivityLevelOnStack))
1444 Если (!Subsystem->bHasCalledNetworkStatusChangedAtLeastOnce || ConvertedNetworkConnectivityLevelOnStack != Subsystem->ConvertedNetworkConnectivityLevel)
1446   Записывает в Subsystem->bHasCalledNetworkStatusChangedAtLeastOnce значение true
1447   Записывает в Subsystem->ConvertedNetworkConnectivityLevel значение ConvertedNetworkConnectivityLevelOnStack
1449   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGDK_FAsyncEventConnectionStatusChanged_TriggerDelegates)
1450   Вызывает Subsystem->TriggerOnConnectionStatusChangedDelegates(Subsystem->GetSubsystemName().ToString(), OldStatus, ConvertedNetworkConnectivityLevelOnStack)
```

<a id="sym-540788"></a>

## FAsyncEventConnectionStatusChanged::TriggerDelegates::__anon66b30e8d1802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1419 · function

```
FAsyncEventConnectionStatusChanged::TriggerDelegates::__anon66b30e8d1802(bool bSuccess, uint16_t GDKPort)
```

Лямбда AST · строки 1419–1437

```
1418 Захват лямбды — [SubsysemInstanceName]
1420 Если (!bSuccess)
1422   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("A CreateAndDispatchAsyncTaskParallel call failed."))
1424 Иначе
1426   Ветка препроцессора — #if WITH_ENGINE
1427     Записывает в FURL::UrlConfig.DefaultPort значение GDKPort
1429     Если (UWorld* World = GetWorldForOnline(SubsysemInstanceName))
1431       Объявляет — FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World);
1432       Записывает в WorldContext.LastURL.Port значение GDKPort
1434     Вызывает UE_LOG_ONLINE(Log, TEXT("Preferred Local Udp Multiplayer Port set to %d. WorldContext LastURL Port updated"), GDKPort)
```

<a id="sym-540789"></a>

## FOnlineSubsystemGDK::RefreshNetworkConnectivityLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1456 · function

```
void FOnlineSubsystemGDK::RefreshNetworkConnectivityLevel()
```

AST · строки 1456–1466

```
1458 Объявляет — XNetworkingConnectivityHint ConnectivityHint;
1459 Записывает в ConnectivityHint.connectivityLevel значение XNetworkingConnectivityLevelHint::None
1460 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
1462   Вызывает XNetworkingGetConnectivityHint(&ConnectivityHint)
1465 Вызывает ApplyNetworkConnectivityLevel(ConnectivityHint)
```

<a id="sym-540790"></a>

## FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1469 · function

```
void FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel(const XNetworkingConnectivityHint & ConnectivityHint)
```

AST · строки 1469–1503

```
1471 Вызывает UE_LOG_ONLINE(Log, TEXT("ApplyNetworkConnectivityLevel"))
1473 Если (ConnectivityHint.connectivityLevel != XNetworkingConnectivityLevelHint::Unknown)
1475   Вызывает CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort>(this, FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate::CreateLambda([&](bool bSuccess, uint16_t GDKPort) { if (!bSuccess) { UE_LOG_ONLINE_SESSION(Warning, TEXT("A CreateAndDispatchAsyncTaskParallel call failed.")); } else { #if WITH_ENGINE FURL::UrlConfig.DefaultPort = GDKPort; if (UWorld* World = GetWorldForOnline(GetInstanceName())) { FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World); WorldContext.LastURL.Port = GDKPort; } UE_LOG_ONLINE(Log, TEXT("Preferred Local Udp Multiplayer Port set to %d. WorldContext LastURL Port updated"), GDKPort); #endif //WITH_ENGINE } }))
1497   Вызывает CreateAndDispatchAsyncEvent<FAsyncEventConnectionStatusChanged>(this, ConnectivityHint.connectivityLevel)
1499 Иначе
1501   Записывает в ConvertedNetworkConnectivityLevel значение EOnlineServerConnectionStatus::ServiceUnavailable
```

<a id="sym-540791"></a>

## FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel::__anon66b30e8d1902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1477 · function

```
FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel::__anon66b30e8d1902(bool bSuccess, uint16_t GDKPort)
```

Лямбда AST · строки 1477–1495

```
1476 Захват лямбды — [&]
1478 Если (!bSuccess)
1480   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("A CreateAndDispatchAsyncTaskParallel call failed."))
1482 Иначе
1484   Ветка препроцессора — #if WITH_ENGINE
1485     Записывает в FURL::UrlConfig.DefaultPort значение GDKPort
1487     Если (UWorld* World = GetWorldForOnline(GetInstanceName()))
1489       Объявляет — FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World);
1490       Записывает в WorldContext.LastURL.Port значение GDKPort
1492     Вызывает UE_LOG_ONLINE(Log, TEXT("Preferred Local Udp Multiplayer Port set to %d. WorldContext LastURL Port updated"), GDKPort)
```

<a id="sym-540792"></a>

## FOnlineSubsystemGDK::GetOnlineEnvironment

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDK.cpp, строка 1506 · function

```
EOnlineEnvironment::Type FOnlineSubsystemGDK::GetOnlineEnvironment() const
```

AST · строки 1506–1524

```
1508 Объявляет — FString SandboxIdString(UTF8_TO_TCHAR(SandboxId));
1509 Объявляет — TArray<FString> RetailSandboxes;
1510 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGDK"), TEXT("RetailSandboxes"), RetailSandboxes, GEngineIni)
1511 Если (SandboxIdString.Equals(TEXT("RETAIL")) || RetailSandboxes.Contains(SandboxIdString))
1513   Возвращает EOnlineEnvironment::Production
1516 Объявляет — TArray<FString> CertSandboxes;
1517 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGDK"), TEXT("CertSandboxes"), CertSandboxes, GEngineIni)
1518 Если (SandboxIdString.StartsWith(TEXT("CERT")) || SandboxIdString.EndsWith(TEXT(".99")) || SandboxIdString.EndsWith(TEXT(".98")) || CertSandboxes.Contains(SandboxIdString))
1520   Возвращает EOnlineEnvironment::Certification
1523 Возвращает EOnlineEnvironment::Development
```

<a id="sym-540793"></a>

## FOnlineSubsystemGDKModule::FOnlineSubsystemGDKModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 27 · prototype

```
FOnlineSubsystemGDKModule::FOnlineSubsystemGDKModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-540794"></a>

## FOnlineSubsystemGDKModule::~FOnlineSubsystemGDKModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 28 · prototype

```
FOnlineSubsystemGDKModule::~FOnlineSubsystemGDKModule()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-540795"></a>

## FOnlineSubsystemGDKModule::FOnlineSubsystemGDKModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 29 · prototype

```
FOnlineSubsystemGDKModule::FOnlineSubsystemGDKModule(const FOnlineSubsystemGDKModule & Other)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-540796"></a>

## FOnlineSubsystemGDKModule::StartupModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 33 · prototype

```
void FOnlineSubsystemGDKModule::StartupModule()
```

[Разбор связанной реализации](symbols-0541.md#sym-540818)

<a id="sym-540797"></a>

## FOnlineSubsystemGDKModule::ShutdownModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 34 · prototype

```
void FOnlineSubsystemGDKModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0541.md#sym-540819)

<a id="sym-540798"></a>

## FOnlineSubsystemGDKModule::SupportsDynamicReloading

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 35 · function

```
bool FOnlineSubsystemGDKModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-540799"></a>

## FOnlineSubsystemGDKModule::SupportsAutomaticShutdown

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 40 · function

```
bool FOnlineSubsystemGDKModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-540800"></a>

## FOnlineFactoryGDK::GetSingleton

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 54 · prototype

```
FOnlineSubsystemGDKPtr & FOnlineFactoryGDK::GetSingleton() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540820)

Комментарий исходника

```
Single instantiation of the GDK interface
```

<a id="sym-540801"></a>

## FOnlineFactoryGDK::DestroySubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 56 · prototype

```
void FOnlineFactoryGDK::DestroySubsystem()
```

[Разбор связанной реализации](symbols-0541.md#sym-540821)

<a id="sym-540802"></a>

## FOnlineFactoryGDK::FOnlineFactoryGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 59 · function

```
FOnlineFactoryGDK::FOnlineFactoryGDK()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-540803"></a>

## FOnlineFactoryGDK::~FOnlineFactoryGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 60 · prototype

```
FOnlineFactoryGDK::~FOnlineFactoryGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540822)

<a id="sym-540804"></a>

## FOnlineFactoryGDK::CreateSubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 62 · prototype

```
IOnlineSubsystemPtr FOnlineFactoryGDK::CreateSubsystem(FName InstanceName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540823)

<a id="sym-540805"></a>

## FMockOnlineSubsystemGDK::FMockOnlineSubsystemGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 80 · function

```
FMockOnlineSubsystemGDK::FMockOnlineSubsystemGDK(FName InstanceName)
```

AST · строки 80–82

```
80 Инициализирует — : FOnlineSubsystemImpl(GDK_SUBSYSTEM, InstanceName)
81 Пустое тело функции.
```

<a id="sym-540806"></a>

## FMockOnlineSubsystemGDK::GetOnlineServiceName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 84 · function

```
FText FMockOnlineSubsystemGDK::GetOnlineServiceName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FText::GetEmpty()
```

<a id="sym-540807"></a>

## FMockOnlineSubsystemGDK::GetAppId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 89 · function

```
FString FMockOnlineSubsystemGDK::GetAppId() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("")
```

<a id="sym-540808"></a>

## FMockOnlineSubsystemGDK::GetSessionInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 94 · function

```
IOnlineSessionPtr FMockOnlineSubsystemGDK::GetSessionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–97

```
96 Возвращает nullptr
```

<a id="sym-540809"></a>

## FMockOnlineSubsystemGDK::GetFriendsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 99 · function

```
IOnlineFriendsPtr FMockOnlineSubsystemGDK::GetFriendsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–102

```
101 Возвращает nullptr
```

<a id="sym-540810"></a>

## FMockOnlineSubsystemGDK::Init

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 103 · function

```
bool FMockOnlineSubsystemGDK::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-540811"></a>

## FOnlineFactoryGDK_ForPIE::GetWeakSingleton

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 114 · prototype

```
FOnlineSubsystemGDKWeakPtr & FOnlineFactoryGDK_ForPIE::GetWeakSingleton() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540824)

Комментарий исходника

```
Single instantiation of the GDK interface. Using a weak pointer because it can be destroyed by the online subsystem module when launching & stopping PIE and we don't want to hold an instance to keep it alive
```

<a id="sym-540812"></a>

## FOnlineFactoryGDK_ForPIE::DestroySubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 116 · prototype

```
void FOnlineFactoryGDK_ForPIE::DestroySubsystem()
```

[Разбор связанной реализации](symbols-0541.md#sym-540825)

<a id="sym-540813"></a>

## FOnlineFactoryGDK_ForPIE::OnInitForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 118 · prototype

```
void FOnlineFactoryGDK_ForPIE::OnInitForPIE()
```

[Разбор связанной реализации](symbols-0541.md#sym-540829)

<a id="sym-540814"></a>

## FOnlineFactoryGDK_ForPIE::OnTeardownForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 119 · prototype

```
void FOnlineFactoryGDK_ForPIE::OnTeardownForPIE()
```

[Разбор связанной реализации](symbols-0541.md#sym-540830)

<a id="sym-540815"></a>

## FOnlineFactoryGDK_ForPIE::FOnlineFactoryGDK_ForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 122 · prototype

```
FOnlineFactoryGDK_ForPIE::FOnlineFactoryGDK_ForPIE()
```

[Разбор связанной реализации](symbols-0541.md#sym-540826)

<a id="sym-540816"></a>

## FOnlineFactoryGDK_ForPIE::~FOnlineFactoryGDK_ForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 123 · prototype

```
FOnlineFactoryGDK_ForPIE::~FOnlineFactoryGDK_ForPIE()
```

[Разбор связанной реализации](symbols-0541.md#sym-540827)

<a id="sym-540817"></a>

## FOnlineFactoryGDK_ForPIE::CreateSubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 125 · prototype

```
IOnlineSubsystemPtr FOnlineFactoryGDK_ForPIE::CreateSubsystem(FName InstanceName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540828)

<a id="sym-540818"></a>

## FOnlineSubsystemGDKModule::StartupModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 142 · function

```
void FOnlineSubsystemGDKModule::StartupModule()
```

AST с фрагментами · строки 142–160

```
144 Ветка препроцессора — #if WITH_GRDK
145   Ветка препроцессора — #if WITH_EDITOR
146     Если (GIsEditor)
148       Записывает в GDKFactory значение MakeUnique<FOnlineFactoryGDK_ForPIE>()
150     Фрагмент с неоднозначным синтаксисом — else
153   Записывает в GDKFactory значение MakeUnique<FOnlineFactoryGDK>()
157   Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
158   Вызывает OSS.RegisterPlatformService(GDK_SUBSYSTEM, GDKFactory.Get())
```

<a id="sym-540819"></a>

## FOnlineSubsystemGDKModule::ShutdownModule

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 166 · function

```
void FOnlineSubsystemGDKModule::ShutdownModule()
```

AST · строки 166–177

```
168 Ветка препроцессора — #if WITH_GRDK
169   Если (GDKFactory.IsValid())
171     Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
172     Вызывает OSS.UnregisterPlatformService(GDK_SUBSYSTEM)
174     Вызывает GDKFactory.Reset()
```

<a id="sym-540820"></a>

## FOnlineFactoryGDK::GetSingleton

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 180 · function

```
FOnlineSubsystemGDKPtr & FOnlineFactoryGDK::GetSingleton() const
```

Границы Ctags · строки 180–184

```
182 Объявляет — static FOnlineSubsystemGDKPtr GDKSingleton;
183 Возвращает GDKSingleton
```

<a id="sym-540821"></a>

## FOnlineFactoryGDK::DestroySubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 186 · function

```
void FOnlineFactoryGDK::DestroySubsystem()
```

AST · строки 186–194

```
188 Объявляет — FOnlineSubsystemGDKPtr& GDKSingleton = GetSingleton();
189 Если (GDKSingleton.IsValid())
191   Вызывает GDKSingleton->Shutdown()
192   Вызывает GDKSingleton.Reset()
```

<a id="sym-540822"></a>

## FOnlineFactoryGDK::~FOnlineFactoryGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 196 · function

```
FOnlineFactoryGDK::~FOnlineFactoryGDK()
```

Передаёт управление DestroySubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает DestroySubsystem()
```

<a id="sym-540823"></a>

## FOnlineFactoryGDK::CreateSubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 201 · function

```
IOnlineSubsystemPtr FOnlineFactoryGDK::CreateSubsystem(FName InstanceName)
```

AST · строки 201–228

```
203 Объявляет — FOnlineSubsystemGDKPtr& GDKSingleton = GetSingleton();
204 Если (GDKSingleton.IsValid())
206   Вызывает UE_LOG_ONLINE(Warning, TEXT("Can't create more than one instance of GDK online subsystem!"))
207   Возвращает nullptr
210 Записывает в GDKSingleton значение MakeShared<FOnlineSubsystemGDK, ESPMode::ThreadSafe>(InstanceName)
211 Если (GDKSingleton->IsEnabled())
213   Если (!GDKSingleton->Init())
215     Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK API failed to initialize!"))
216     Вызывает DestroySubsystem()
217     Возвращает nullptr
220 Иначе
222   Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK API disabled!"))
223   Вызывает DestroySubsystem()
224   Возвращает nullptr
227 Возвращает GDKSingleton
```

<a id="sym-540824"></a>

## FOnlineFactoryGDK_ForPIE::GetWeakSingleton

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 235 · function

```
FOnlineSubsystemGDKWeakPtr & FOnlineFactoryGDK_ForPIE::GetWeakSingleton() const
```

Границы Ctags · строки 235–239

```
237 Объявляет — static FOnlineSubsystemGDKWeakPtr GDKSingleton;
238 Возвращает GDKSingleton
```

<a id="sym-540825"></a>

## FOnlineFactoryGDK_ForPIE::DestroySubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 241 · function

```
void FOnlineFactoryGDK_ForPIE::DestroySubsystem()
```

AST · строки 241–249

```
243 Объявляет — FOnlineSubsystemGDKWeakPtr& GDKSingleton = GetWeakSingleton();
244 Если (GDKSingleton.IsValid())
246   Вызывает GDKSingleton.Pin()->Shutdown()
247   Вызывает GDKSingleton.Reset()
```

<a id="sym-540826"></a>

## FOnlineFactoryGDK_ForPIE::FOnlineFactoryGDK_ForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 251 · function

```
FOnlineFactoryGDK_ForPIE::FOnlineFactoryGDK_ForPIE()
```

AST · строки 251–258

```
253 Ветка препроцессора — #if WITH_GRDK
255   Вызывает IGDKRuntimeModule::Get().GetOnInitForPIE().AddRaw( this, &FOnlineFactoryGDK_ForPIE::OnInitForPIE )
256   Вызывает IGDKRuntimeModule::Get().GetOnTeardownForPIE().AddRaw( this, &FOnlineFactoryGDK_ForPIE::OnTeardownForPIE )
```

<a id="sym-540827"></a>

## FOnlineFactoryGDK_ForPIE::~FOnlineFactoryGDK_ForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 260 · function

```
FOnlineFactoryGDK_ForPIE::~FOnlineFactoryGDK_ForPIE()
```

AST · строки 260–271

```
262 Вызывает DestroySubsystem()
264 Ветка препроцессора — #if WITH_GRDK
265   Если (IGDKRuntimeModule* GDKRuntime = IGDKRuntimeModule::TryGet())
267     Вызывает GDKRuntime->GetOnInitForPIE().RemoveAll(this)
268     Вызывает GDKRuntime->GetOnTeardownForPIE().RemoveAll(this)
```

<a id="sym-540828"></a>

## FOnlineFactoryGDK_ForPIE::CreateSubsystem

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 273 · function

```
IOnlineSubsystemPtr FOnlineFactoryGDK_ForPIE::CreateSubsystem(FName InstanceName)
```

AST · строки 273–316

```
275 Ветка препроцессора — #if WITH_GRDK
276   Если (!IGDKRuntimeModule::Get().IsAvailable())
278     Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK runtime module is not available - returning mock OSS instead"))
279     Возвращает MakeShared<FMockOnlineSubsystemGDK, ESPMode::ThreadSafe>(InstanceName)
283 Если (InstanceName == FOnlineSubsystemImpl::DefaultInstanceName)
285   Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK OSS only available during PIE when running in the editor - returning mock OSS instead"))
286   Возвращает MakeShared<FMockOnlineSubsystemGDK, ESPMode::ThreadSafe>(InstanceName)
289 Объявляет — FOnlineSubsystemGDKWeakPtr& GDKSingleton = GetWeakSingleton();
290 Если (GDKSingleton.IsValid())
292   Вызывает UE_LOG_ONLINE(Warning, TEXT("Can't create more than one instance of GDK online subsystem!"))
293   Возвращает nullptr
296 Объявляет — FOnlineSubsystemGDKPtr NewInstance = MakeShared<FOnlineSubsystemGDK, ESPMode::ThreadSafe>(InstanceName);
297 Записывает в GDKSingleton значение NewInstance
299 Если (NewInstance->IsEnabled())
301   Если (!NewInstance->Init())
303     Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK API failed to initialize!"))
304     Вызывает DestroySubsystem()
305     Возвращает nullptr
308 Иначе
310   Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK API disabled!"))
311   Вызывает DestroySubsystem()
312   Возвращает nullptr
315 Возвращает NewInstance
```

<a id="sym-540829"></a>

## FOnlineFactoryGDK_ForPIE::OnInitForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 318 · function

```
void FOnlineFactoryGDK_ForPIE::OnInitForPIE()
```

AST · строки 318–329

```
320 Объявляет — FOnlineSubsystemGDKWeakPtr& GDKSingleton = GetWeakSingleton();
321 Если (GDKSingleton.IsValid() && GDKSingleton.Pin()->IsEnabled())
323   Если (!GDKSingleton.Pin()->Init())
325     Вызывает UE_LOG_ONLINE(Warning, TEXT("GDK API failed to initialize for PIE!"))
326     Вызывает DestroySubsystem()
```

<a id="sym-540830"></a>

## FOnlineFactoryGDK_ForPIE::OnTeardownForPIE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 331 · function

```
void FOnlineFactoryGDK_ForPIE::OnTeardownForPIE()
```

AST · строки 331–338

```
333 Объявляет — FOnlineSubsystemGDKWeakPtr& GDKSingleton = GetWeakSingleton();
334 Если (GDKSingleton.IsValid())
336   Вызывает GDKSingleton.Pin()->Shutdown()
```

<a id="sym-540831"></a>

## IMPLEMENT_MODULE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineSubsystemGDKModule.cpp, строка 347 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemGDKModule,OnlineSubsystemGDK)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-540832"></a>

## FOnlineUserGDK::QueryUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 12 · function

```
bool FOnlineUserGDK::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

AST · строки 12–40

```
14 Объявляет — FString Error;
15 Объявляет — FGDKContextHandle UserContext = GDKSubsystem->GetGDKContext(LocalUserNum);
16 Если (!UserContext.IsValid())
18   Записывает в Error значение TEXT("Could not find user context for user")
20 Если (UserIds.Num() < 1)
22   Записывает в Error значение TEXT("No users provided to QueryUserInfo")
24 Если (!Error.IsEmpty())
26   Вызывает GDKSubsystem->ExecuteNextTick([this, LocalUserNum, UserIds, Error = MoveTemp(Error)]() { const constexpr bool bWasSuccessful = false; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserInfo_Delegate); TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, bWasSuccessful, UserIds, Error); })
32   Возвращает false
36 Вызывает check(LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
38 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryUsers>(GDKSubsystem, UserContext, UserIds, LocalUserNum, OnQueryUserInfoCompleteDelegates[LocalUserNum])
39 Возвращает true
```

<a id="sym-540833"></a>

## FOnlineUserGDK::QueryUserInfo::__anonec9fafae0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 27 · function

```
FOnlineUserGDK::QueryUserInfo::__anonec9fafae0102()
```

Лямбда AST · строки 27–31

```
26 Захват лямбды — [this, LocalUserNum, UserIds, Error = MoveTemp(Error)]
28 Объявляет — const constexpr bool bWasSuccessful = false;
29 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserInfo_Delegate)
30 Вызывает TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, bWasSuccessful, UserIds, Error)
```

<a id="sym-540834"></a>

## FOnlineUserGDK::GetAllUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 42 · function

```
bool FOnlineUserGDK::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<FOnlineUser>> & OutUsers)
```

AST · строки 42–53

```
44 Вызывает UNREFERENCED_PARAMETER(LocalUserNum)
46 Вызывает OutUsers.Empty(UsersMap.Num())
47 Перебор — for (const FOnlineUserListGDKMap::ElementType& Pair : UsersMap)
49   Вызывает OutUsers.Emplace(Pair.Value)
52 Возвращает true
```

<a id="sym-540835"></a>

## FOnlineUserGDK::GetUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 55 · function

```
TSharedPtr<FOnlineUser> FOnlineUserGDK::GetUserInfo(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 55–61

```
57 Вызывает UNREFERENCED_PARAMETER(LocalUserNum)
59 Объявляет — TSharedRef<FOnlineUserInfoGDK>* FoundUserPtr = UsersMap.Find(UserId.AsShared());
60 Возвращает FoundUserPtr ? *FoundUserPtr : TSharedPtr<FOnlineUserInfoGDK>()
```

<a id="sym-540836"></a>

## FOnlineUserGDK::QueryUserIdMapping

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 63 · function

```
bool FOnlineUserGDK::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate)
```

AST · строки 63–74

```
65 Объявляет — FUniqueNetIdGDKRef UserIdGDK = FUniqueNetIdGDK::Cast(UserId);
66 Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserIdGDK, DisplayNameOrEmail]() { const constexpr bool bWasSuccessful = false; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserIdMapping_Delegate); Delegate.ExecuteIfBound(bWasSuccessful, *UserIdGDK, DisplayNameOrEmail, *FUniqueNetIdGDK::EmptyId(), TEXT("Querying user id mapping is not supported")); })
73 Возвращает false
```

<a id="sym-540837"></a>

## FOnlineUserGDK::QueryUserIdMapping::__anonec9fafae0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 67 · function

```
FOnlineUserGDK::QueryUserIdMapping::__anonec9fafae0202()
```

Лямбда AST · строки 67–71

```
66 Захват лямбды — [Delegate, UserIdGDK, DisplayNameOrEmail]
68 Объявляет — const constexpr bool bWasSuccessful = false;
69 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserIdMapping_Delegate)
70 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, *UserIdGDK, DisplayNameOrEmail, *FUniqueNetIdGDK::EmptyId(), TEXT("Querying user id mapping is not supported"))
```

<a id="sym-540838"></a>

## FOnlineUserGDK::QueryExternalIdMappings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 76 · function

```
bool FOnlineUserGDK::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate)
```

AST · строки 76–87

```
78 Объявляет — FUniqueNetIdGDKRef UserIdGDK = FUniqueNetIdGDK::Cast(UserId);
79 Вызывает GDKSubsystem->ExecuteNextTick([Delegate, QueryOptions, UserIdGDK]() { const constexpr bool bWasSuccessful = false; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryExternalIdMappings_Delegate); Delegate.ExecuteIfBound(bWasSuccessful, *UserIdGDK, QueryOptions, TArray<FString>(), TEXT("Querying external user id mapping is not supported")); })
86 Возвращает false
```

<a id="sym-540839"></a>

## FOnlineUserGDK::QueryExternalIdMappings::__anonec9fafae0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 80 · function

```
FOnlineUserGDK::QueryExternalIdMappings::__anonec9fafae0302()
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [Delegate, QueryOptions, UserIdGDK]
81 Объявляет — const constexpr bool bWasSuccessful = false;
82 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryExternalIdMappings_Delegate)
83 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, *UserIdGDK, QueryOptions, TArray<FString>(), TEXT("Querying external user id mapping is not supported"))
```

<a id="sym-540840"></a>

## FOnlineUserGDK::GetExternalIdMappings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 89 · function

```
void FOnlineUserGDK::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

AST · строки 89–93

```
91 Вызывает OutIds.Empty(ExternalIds.Num())
92 Вызывает OutIds.AddDefaulted(ExternalIds.Num())
```

<a id="sym-540841"></a>

## FOnlineUserGDK::GetExternalIdMapping

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 95 · function

```
FUniqueNetIdPtr FOnlineUserGDK::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–98

```
97 Возвращает nullptr
```

<a id="sym-540842"></a>

## FOnlineUserGDK::QueryUserCommunicationPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 100 · function

```
void FOnlineUserGDK::QueryUserCommunicationPermissions(const FUniqueNetId & UserId,const TArray<FUniqueNetIdRef> & InUsersToQuery,const TArray<XblPermission> & PermissionsToQuery,const FOnGDKCommunicationPermissionsQueryComplete & CompletionDelegate)
```

AST · строки 100–125

```
102 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
105 Объявляет — FGDKContextHandle UserContext = GDKSubsystem->GetGDKContext(*GDKUserId);
106 Если (UserContext.IsValid())
109   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryUserPrivacyPermissions>( GDKSubsystem, UserContext, InUsersToQuery, PermissionsToQuery, FOnGDKUserPrivacyPermissionsQueryComplete::CreateThreadSafeSP(this, &FOnlineUserGDK::OnQueryUserCommunicationPermissionsComplete, CompletionDelegate, PermissionsToQuery) )
117 Иначе
119   Вызывает GDKSubsystem->ExecuteNextTick([CompletionDelegate, GDKUserId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserCommunicationPermissions_Delegate); CompletionDelegate.ExecuteIfBound(OnlineUserGDK::Errors::NoGDKContext(), GDKUserId, FCommunicationPermissionResultsMap()); })
```

<a id="sym-540843"></a>

## FOnlineUserGDK::QueryUserCommunicationPermissions::__anonec9fafae0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 120 · function

```
FOnlineUserGDK::QueryUserCommunicationPermissions::__anonec9fafae0402()
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [CompletionDelegate, GDKUserId]
121 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryUserCommunicationPermissions_Delegate)
122 Вызывает CompletionDelegate.ExecuteIfBound(OnlineUserGDK::Errors::NoGDKContext(), GDKUserId, FCommunicationPermissionResultsMap())
```

<a id="sym-540844"></a>

## FOnlineUserGDK::OnQueryUserCommunicationPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 127 · function

```
void FOnlineUserGDK::OnQueryUserCommunicationPermissionsComplete(const FOnlineError & RequestStatus,const FUniqueNetIdRef & RequestingUser,const FPrivacyPermissionsResultsMap & Results,const FOnGDKCommunicationPermissionsQueryComplete CompletionDelegate,const TArray<XblPermission> PermissionsToQuery)
```

AST · строки 127–152

```
130 Объявляет — FCommunicationPermissionResultsMap OutResults;
131 Вызывает OutResults.Empty(Results.Num())
132 Перебор — for (const TPair<FUniqueNetIdRef, TMap<XblPermission, bool> >& UserPermissionsMapPair : Results)
134   Объявляет — bool bAllPermissionsAllowed = true;
135   Перебор — for (const XblPermission Permission : PermissionsToQuery)
137     Объявляет — const bool* CommunicationAllowedPtr = UserPermissionsMapPair.Value.Find(Permission);
138     Объявляет — bool bCommunicationAllowed = CommunicationAllowedPtr && *CommunicationAllowedPtr;
139     Если (!bCommunicationAllowed)
141       Записывает в bAllPermissionsAllowed значение false
142       Выходит из ближайшего цикла или switch — break;
146   Вызывает OutResults.Add(UserPermissionsMapPair.Key, bAllPermissionsAllowed)
150 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_OnQueryUserCommunicationPermissionsComplete_Delegate)
151 Вызывает CompletionDelegate.ExecuteIfBound(RequestStatus, RequestingUser, OutResults)
```

<a id="sym-540845"></a>

## FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 154 · function

```
void FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions(const FUniqueNetId & UserId,const TArray<XblAnonymousUserType> & UserTypesToQuery,const TArray<XblPermission> & PermissionsToQuery,const FOnGDKAnonymousUserCommunicationPermissionsQueryComplete & CompletionDelegate)
```

AST · строки 154–179

```
156 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
159 Объявляет — FGDKContextHandle UserContext = GDKSubsystem->GetGDKContext(*GDKUserId);
160 Если (UserContext.IsValid())
163   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions>( GDKSubsystem, UserContext, UserTypesToQuery, PermissionsToQuery, FOnGDKAnonymousUserPrivacyPermissionsQueryComplete::CreateThreadSafeSP(this, &FOnlineUserGDK::OnQueryAnonymousUserCommunicationPermissionsComplete, CompletionDelegate, PermissionsToQuery) )
171 Иначе
173   Вызывает GDKSubsystem->ExecuteNextTick([CompletionDelegate, GDKUserId]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryAnonymousUserCommunicationPermissions_Delegate); CompletionDelegate.ExecuteIfBound(OnlineUserGDK::Errors::NoGDKContext(), FAnonymousUserCommunicationPermissionResultsMap()); })
```

<a id="sym-540846"></a>

## FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions::__anonec9fafae0502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 174 · function

```
FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions::__anonec9fafae0502()
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [CompletionDelegate, GDKUserId]
175 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_QueryAnonymousUserCommunicationPermissions_Delegate)
176 Вызывает CompletionDelegate.ExecuteIfBound(OnlineUserGDK::Errors::NoGDKContext(), FAnonymousUserCommunicationPermissionResultsMap())
```

<a id="sym-540847"></a>

## FOnlineUserGDK::OnQueryAnonymousUserCommunicationPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineUserInterfaceGDK.cpp, строка 181 · function

```
void FOnlineUserGDK::OnQueryAnonymousUserCommunicationPermissionsComplete(const FOnlineError & RequestStatus,const FAnonymousUserPrivacyPermissionsResultsMap & Results,const FOnGDKAnonymousUserCommunicationPermissionsQueryComplete CompletionDelegate,const TArray<XblPermission> PermissionsToQuery)
```

AST · строки 181–206

```
184 Объявляет — FAnonymousUserCommunicationPermissionResultsMap OutResults;
185 Вызывает OutResults.Empty(Results.Num())
186 Перебор — for (const TPair<XblAnonymousUserType, TMap<XblPermission, bool> >& UserPermissionsMapPair : Results)
188   Объявляет — bool bAllPermissionsAllowed = true;
189   Перебор — for (const XblPermission Permission : PermissionsToQuery)
191     Объявляет — const bool* CommunicationAllowedPtr = UserPermissionsMapPair.Value.Find(Permission);
192     Объявляет — bool bCommunicationAllowed = CommunicationAllowedPtr && *CommunicationAllowedPtr;
193     Если (!bCommunicationAllowed)
195       Записывает в bAllPermissionsAllowed значение false
196       Выходит из ближайшего цикла или switch — break;
200   Вызывает OutResults.Add(UserPermissionsMapPair.Key, bAllPermissionsAllowed)
204 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineUserGDK_OnAnonymousUserCommunicationPermissionsQueryComplete_Delegate)
205 Вызывает CompletionDelegate.ExecuteIfBound(RequestStatus, OutResults)
```

<a id="sym-540848"></a>

## __anond7f802e50111::GDKChatManagerAlloc

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 44 · function

```
void * __anond7f802e50111::GDKChatManagerAlloc(size_t Size,uint32_t MemoryTypeId)
```

Возвращает результат FMemory::Malloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FMemory::Malloc(Size)
```

<a id="sym-540849"></a>

## __anond7f802e50111::GDKChatManagerFree

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 49 · function

```
void __anond7f802e50111::GDKChatManagerFree(void * PointerToMemory,uint32_t MemoryTypeId)
```

Передаёт управление FMemory::Free с аргументами PointerToMemory. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FMemory::Free(PointerToMemory)
```

<a id="sym-540850"></a>

## FOnlineVoiceGDK::FOnlineVoiceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 58 · function

```
FOnlineVoiceGDK::FOnlineVoiceGDK(class FOnlineSubsystemGDK * const InGDKSubsystem)
```

AST · строки 58–70

```
59 Инициализирует — : GDKSubsystem(InGDKSubsystem) , ChatManager(chat_manager::singleton_instance()) , MaxLocalTalkers(0) , MaxRemoteTalkers(0) , VoiceNotificationDelta(0.0f) #if !UE_BUILD_SHIPPING , DebugDisplayEnabled(false) #endif // !UE_BUILD_SHIPPING , LocalPacketIndex(0) , bChatManagerInitialized(false)
69 Пустое тело функции.
```

<a id="sym-540851"></a>

## FOnlineVoiceGDK::~FOnlineVoiceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 72 · function

```
FOnlineVoiceGDK::~FOnlineVoiceGDK()
```

AST · строки 72–79

```
74 Вызывает CleanupChatManager()
77 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
78 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
```

<a id="sym-540852"></a>

## FOnlineVoiceGDK::Init

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 81 · function

```
bool FOnlineVoiceGDK::Init()
```

AST · строки 81–164

```
83 Объявляет — bool bHasVoiceEnabled = true;
84 Если (GConfig->GetBool(TEXT("OnlineSubsystem"),TEXT("bHasVoiceEnabled"), bHasVoiceEnabled, GEngineIni) && !bHasVoiceEnabled)
86   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Voice Chat is Disabled"))
87   Возвращает false
92 Если (!GConfig->GetInt(TEXT("OnlineSubsystem"),TEXT("MaxLocalTalkers"), MaxLocalTalkers, GEngineIni))
94   Записывает в MaxLocalTalkers значение MAX_SPLITSCREEN_TALKERS
95   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxLocalTalkers key in OnlineSubsystem of DefaultEngine.ini"))
98 Если (MaxLocalTalkers < 0)
100   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid MaxLocalTalkers value of %d, setting to 0"), MaxLocalTalkers)
101   Записывает в MaxLocalTalkers значение 0
103 Иначе
103   Если (MaxLocalTalkers > MAX_SPLITSCREEN_TALKERS)
105     Записывает в MaxLocalTalkers значение MAX_SPLITSCREEN_TALKERS
107 Вызывает LocalTalkers.Empty(MaxLocalTalkers)
112 Если (!GConfig->GetInt(TEXT("OnlineSubsystem"),TEXT("MaxRemoteTalkers"), MaxRemoteTalkers, GEngineIni))
114   Записывает в MaxRemoteTalkers значение MAX_REMOTE_TALKERS
115   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxRemoteTalkers key in OnlineSubsystem of DefaultEngine.ini"))
118 Если (MaxRemoteTalkers < 0)
120   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid MaxRemoteTalkers value of %d, setting to 0"), MaxRemoteTalkers)
121   Записывает в MaxRemoteTalkers значение 0
123 Иначе
123   Если (MaxRemoteTalkers > MAX_REMOTE_TALKERS)
125     Записывает в MaxRemoteTalkers значение MAX_REMOTE_TALKERS
128 Вызывает RemoteTalkers.Empty(MaxRemoteTalkers)
131 Если (!GConfig->GetFloat(TEXT("OnlineSubsystem"),TEXT("VoiceNotificationDelta"), VoiceNotificationDelta, GEngineIni))
133   Записывает в VoiceNotificationDelta значение 0.2f
134   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing VoiceNotificationDelta key in OnlineSubsystem of DefaultEngine.ini"))
137 Ветка препроцессора — #if !UE_BUILD_SHIPPING
139   Вызывает GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("VoiceDebugDisplay"), DebugDisplayEnabled, GEngineIni)
140   Обновляет DebugDisplayEnabled операцией |= с FParse::Param(FCommandLine::Get(), TEXT("VoiceDebugDisplay"))
142   Если (DebugDisplayEnabled)
144     Объявляет — TWeakPtr<FOnlineVoiceGDK, ESPMode::ThreadSafe> LambdaWeakThis = AsShared();
145     Вызывает FCoreDelegates::OnGetOnScreenMessages.AddLambda([LambdaWeakThis](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText>& OutMessages) { FOnlineVoiceGDKPtr StrongThis = LambdaWeakThis.Pin(); if (StrongThis.IsValid()) { StrongThis->DisplayDebugText(OutMessages); } })
157 Вызывает InitializeChatManager()
160 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FOnlineVoiceGDK::OnApplicationWillEnterBackground)
161 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FOnlineVoiceGDK::OnApplicationHasEnteredForeground)
163 Возвращает bChatManagerInitialized
```

<a id="sym-540853"></a>

## FOnlineVoiceGDK::Init::__anond7f802e50202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 146 · function

```
FOnlineVoiceGDK::Init::__anond7f802e50202(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText>& OutMessages)
```

Лямбда AST · строки 146–152

```
145 Захват лямбды — [LambdaWeakThis]
147 Объявляет — FOnlineVoiceGDKPtr StrongThis = LambdaWeakThis.Pin();
148 Если (StrongThis.IsValid())
150   Вызывает StrongThis->DisplayDebugText(OutMessages)
```

<a id="sym-540854"></a>

## FOnlineVoiceGDK::OnApplicationWillEnterBackground

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 166 · function

```
void FOnlineVoiceGDK::OnApplicationWillEnterBackground()
```

AST · строки 166–172

```
168 Если (bChatManagerInitialized)
170   Вызывает CleanupChatManager()
```

<a id="sym-540855"></a>

## FOnlineVoiceGDK::OnApplicationHasEnteredForeground

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 174 · function

```
void FOnlineVoiceGDK::OnApplicationHasEnteredForeground()
```

AST · строки 174–180

```
176 Если (!bChatManagerInitialized)
178   Вызывает InitializeChatManager()
```

<a id="sym-540856"></a>

## FOnlineVoiceGDK::GetLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 183 · function

```
TSharedPtr<FLocalTalkerGDK> FOnlineVoiceGDK::GetLocalTalker(const int32 LocalUserNum) const
```

AST · строки 183–195

```
185 Объявляет — FOnlineIdentityGDKPtr IdentityInt = GDKSubsystem->GetIdentityGDK();
186 Вызывает check(IdentityInt.IsValid())
188 Объявляет — FUniqueNetIdPtr LocalUserId = IdentityInt->GetUniquePlayerId(LocalUserNum);
189 Если (LocalUserId.IsValid())
191   Возвращает GetLocalTalker(*LocalUserId)
194 Возвращает nullptr
```

<a id="sym-540857"></a>

## FOnlineVoiceGDK::GetLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 197 · function

```
TSharedPtr<FLocalTalkerGDK> FOnlineVoiceGDK::GetLocalTalker(const FUniqueNetId & NetId) const
```

AST · строки 197–208

```
199 Перебор — for (TSharedPtr<FLocalTalkerGDK> LocalTalker : LocalTalkers)
201   Если (LocalTalker.IsValid() && *LocalTalker->LocalTalkerId == NetId)
203     Возвращает LocalTalker
207 Возвращает nullptr
```

<a id="sym-540858"></a>

## FOnlineVoiceGDK::GetRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 210 · function

```
TSharedPtr<FRemoteTalkerGDK> FOnlineVoiceGDK::GetRemoteTalker(const FUniqueNetId & NetId) const
```

AST · строки 210–221

```
212 Перебор — for (TSharedPtr<FRemoteTalkerGDK> RemoteTalker : RemoteTalkers)
214   Если (RemoteTalker.IsValid() && *RemoteTalker->TalkerId == NetId)
216     Возвращает RemoteTalker
220 Возвращает nullptr
```

<a id="sym-540859"></a>

## FOnlineVoiceGDK::ClearVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 223 · function

```
void FOnlineVoiceGDK::ClearVoicePackets()
```

AST · строки 223–239

```
227 Объявляет — const FScopeLock PacketLock(&LocalPacketsCS);
229 Цикл — for (int32 i = (LocalPackets.Num() - 1); i >= 0; --i)
231   Если (!LocalPackets[i]->IsReliable())
233     Вызывает LocalPackets.RemoveAt(i, EAllowShrinking::No)
237 Вызывает LocalPackets.Append(PendingLocalPackets)
238 Вызывает PendingLocalPackets.Reset()
```

<a id="sym-540860"></a>

## FOnlineVoiceGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 241 · function

```
void FOnlineVoiceGDK::Tick(float DeltaTime)
```

AST · строки 241–249

```
244 Вызывает ProcessLocalVoicePackets()
246 Вызывает ProcessRemoteVoicePackets()
248 Вызывает ProcessTalkingDelegates(DeltaTime)
```

<a id="sym-540861"></a>

## FOnlineVoiceGDK::StartNetworkedVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 251 · function

```
void FOnlineVoiceGDK::StartNetworkedVoice(uint8 LocalUserNum)
```

AST · строки 251–262

```
253 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
254 Если (LocalTalker.IsValid() && LocalTalker->ChatUser)
256   Вызывает LocalTalker->ChatUser->local()->set_microphone_muted(false)
258 Иначе
260   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid user specified in StartNetworkedVoice(%d)"), static_cast<uint32>(LocalUserNum))
```

<a id="sym-540862"></a>

## FOnlineVoiceGDK::StopNetworkedVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 264 · function

```
void FOnlineVoiceGDK::StopNetworkedVoice(uint8 LocalUserNum)
```

AST · строки 264–275

```
266 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
267 Если (LocalTalker.IsValid() && LocalTalker->ChatUser)
269   Вызывает LocalTalker->ChatUser->local()->set_microphone_muted(true)
271 Иначе
273   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid user specified in StopNetworkedVoice(%d)"), static_cast<uint32>(LocalUserNum))
```

<a id="sym-540863"></a>

## FOnlineVoiceGDK::RegisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 277 · function

```
bool FOnlineVoiceGDK::RegisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 277–290

```
279 Объявляет — FOnlineIdentityGDKPtr IdentityInt = GDKSubsystem->GetIdentityGDK();
280 Вызывает check(IdentityInt.IsValid())
282 Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
283 Если (!UniqueId.IsValid())
285   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("RegisterLocalTalker: Unable to register local talker %u, unable to get unique player id"), LocalUserNum)
286   Возвращает false
289 Возвращает RegisterLocalTalker(*UniqueId)
```

<a id="sym-540864"></a>

## FOnlineVoiceGDK::RegisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 292 · function

```
bool FOnlineVoiceGDK::RegisterLocalTalker(const FUniqueNetId & LocalPlayer)
```

AST · строки 292–333

```
296 Объявляет — TSharedPtr<FLocalTalkerGDK> ExistingTalker = GetLocalTalker(LocalPlayer);
297 Если (ExistingTalker.IsValid())
300   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Ignoring already registered local talker %s"), *LocalPlayer.ToDebugString())
301   Возвращает true
306 Если (LocalTalkers.Num() >= MaxLocalTalkers)
308   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("RegisterLocalTalker: Adding local talker %s would exceed MaxLocalTalkers of %d, it may not be configured correctly."), *LocalPlayer.ToDebugString(), MaxLocalTalkers)
309   Возвращает false
312 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
315 Объявляет — FUniqueNetIdGDKRef GDKUniqueNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(LocalPlayer.AsShared());
316 Объявляет — chat_user* const ChatUser = ChatManager.add_local_user(*GDKUniqueNetId->ToString());
317 Если (!ChatUser)
319   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("RegisterLocalTalker: Failed to register local talker object with ChatManager"))
320   Возвращает false
326 Вызывает ChatUser->local()->set_microphone_muted(false)
329 Вызывает LocalTalkers.Emplace(MakeShared<FLocalTalkerGDK>(GDKUniqueNetId, ChatUser))
331 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Registered Local talker %s"), *GDKUniqueNetId->ToDebugString())
332 Возвращает true
```

<a id="sym-540865"></a>

## FOnlineVoiceGDK::RegisterLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 335 · function

```
void FOnlineVoiceGDK::RegisterLocalTalkers()
```

AST · строки 335–353

```
337 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Registering all local talkers"))
339 Объявляет — const IOnlineIdentityPtr IdentityInt = GDKSubsystem->GetIdentityInterface();
340 Если (IdentityInt.IsValid())
343   Объявляет — const TArray<TSharedPtr<FUserOnlineAccount> > OnlineUsers = IdentityInt->GetAllUserAccounts();
344   Перебор — for (const TSharedPtr<FUserOnlineAccount>& User : OnlineUsers)
346     Если (User.IsValid())
349       Вызывает RegisterLocalTalker(*User->GetUserId())
```

<a id="sym-540866"></a>

## FOnlineVoiceGDK::UnregisterLocalTalkerByUniqueId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 355 · function

```
bool FOnlineVoiceGDK::UnregisterLocalTalkerByUniqueId(const FUniqueNetId & UniqueId)
```

AST · строки 355–377

```
357 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(UniqueId);
358 Если (!LocalTalker.IsValid())
360   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Invalid user specified in UnregisterLocalTalkerByUniqueId(%s)"), *UniqueId.ToDebugString())
361   Возвращает false
364 Если (OnPlayerTalkingStateChangedDelegates.IsBound() && (LocalTalker->bIsTalking || LocalTalker->bWasTalking))
366   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineVoiceGDK_UnregisterLocalTalkerByUniqueId_Delegate)
367   Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(LocalTalker->LocalTalkerId, false)
370 Вызывает TryRemoveChatUserFromChatManager(LocalTalker->ChatUser)
372 Вызывает ensure(LocalTalkers.Remove(LocalTalker.ToSharedRef()) > 0)
374 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Local talker %s unregistered"), *UniqueId.ToDebugString())
376 Возвращает true
```

<a id="sym-540867"></a>

## FOnlineVoiceGDK::UnregisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 379 · function

```
bool FOnlineVoiceGDK::UnregisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 379–392

```
381 Объявляет — FOnlineIdentityGDKPtr IdentityInt = GDKSubsystem->GetIdentityGDK();
382 Вызывает check(IdentityInt.IsValid())
384 Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
385 Если (!UniqueId.IsValid())
387   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("UnregisterLocalTalker: Unable to unregister local talker %u, unable to get unique player id."), LocalUserNum)
388   Возвращает false
391 Возвращает UnregisterLocalTalkerByUniqueId(*UniqueId)
```

<a id="sym-540868"></a>

## FOnlineVoiceGDK::UnregisterLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 394 · function

```
void FOnlineVoiceGDK::UnregisterLocalTalkers()
```

AST · строки 394–404

```
396 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Unregistering all local talkers"))
398 Объявляет — TArray<TSharedRef<FLocalTalkerGDK> > LocalTalkersCopy = LocalTalkers;
399 Перебор — for (const TSharedRef<FLocalTalkerGDK>& Talker : LocalTalkersCopy)
402   Вызывает UnregisterLocalTalkerByUniqueId(*Talker->LocalTalkerId)
```

<a id="sym-540869"></a>

## FOnlineVoiceGDK::RegisterRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 406 · function

```
bool FOnlineVoiceGDK::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 406–434

```
409 Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(UniqueId);
410 Если (RemoteTalker.IsValid())
412   Вызывает UE_LOG_ONLINE_VOICE(VeryVerbose, TEXT("Remote talker %s is already registered"), *UniqueId.ToDebugString())
413   Возвращает true
417 Если (RemoteTalkers.Num() >= MaxRemoteTalkers)
419   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("RegisterLocalTalker: Adding remote talker %s would exceed MaxRemoteTalkers of %d, it may not be configured correctly."), *UniqueId.ToDebugString(), MaxRemoteTalkers)
420   Возвращает false
423 Объявляет — const FUniqueNetIdGDK& GDKNetId = static_cast<const FUniqueNetIdGDK&>(UniqueId);
424 Объявляет — const uint64 ConsoleId = GDKNetId.ToUint64();
425 Объявляет — chat_user* const ChatUser = ChatManager.add_remote_user(*GDKNetId.ToString(), ConsoleId);
427 Записывает в RemoteTalker значение MakeShared<FRemoteTalkerGDK>(GDKNetId.AsShared(), ChatUser, ConsoleId)
429 Вызывает RemoteTalkers.Add(RemoteTalker.ToSharedRef())
431 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Registered Remote talker %s"), *UniqueId.ToDebugString())
433 Возвращает true
```

<a id="sym-540870"></a>

## FOnlineVoiceGDK::UnregisterRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 436 · function

```
bool FOnlineVoiceGDK::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 436–456

```
438 Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(UniqueId);
439 Если (RemoteTalker.IsValid())
441   Если (OnPlayerTalkingStateChangedDelegates.IsBound() && (RemoteTalker->bIsTalking || RemoteTalker->bWasTalking))
443     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineVoiceGDK_UnregisterRemoteTalker_Delegate)
444     Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(RemoteTalker->TalkerId.ToSharedRef(), false)
447   Вызывает TryRemoveChatUserFromChatManager(RemoteTalker->ChatUser)
449   Вызывает ensure(RemoteTalkers.Remove(RemoteTalker.ToSharedRef()) > 0)
451   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Remote talker %s unregistered"), *UniqueId.ToDebugString())
452   Возвращает true
455 Возвращает false
```

<a id="sym-540871"></a>

## FOnlineVoiceGDK::RemoveAllRemoteTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 458 · function

```
void FOnlineVoiceGDK::RemoveAllRemoteTalkers()
```

AST · строки 458–470

```
460 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Removing all remote talkers"))
462 Объявляет — TArray<TSharedRef<FRemoteTalkerGDK> > RemoteTalkersCopy = RemoteTalkers;
463 Перебор — for (const TSharedRef<FRemoteTalkerGDK>& Talker : RemoteTalkersCopy)
466   Вызывает UnregisterRemoteTalker(*Talker->TalkerId)
469 Вызывает RemoteTalkers.Reset()
```

<a id="sym-540872"></a>

## FOnlineVoiceGDK::IsHeadsetPresent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 472 · function

```
bool FOnlineVoiceGDK::IsHeadsetPresent(uint32 ControllerIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–495

```
494 Возвращает false
```

<a id="sym-540873"></a>

## FOnlineVoiceGDK::IsLocalPlayerTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 497 · function

```
bool FOnlineVoiceGDK::IsLocalPlayerTalking(uint32 LocalUserNum)
```

AST · строки 497–506

```
499 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
500 Если (LocalTalker.IsValid())
502   Возвращает LocalTalker->bIsTalking
505 Возвращает false
```

<a id="sym-540874"></a>

## FOnlineVoiceGDK::IsRemotePlayerTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 508 · function

```
bool FOnlineVoiceGDK::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

AST · строки 508–517

```
510 Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(UniqueId);
511 Если (RemoteTalker.IsValid())
513   Возвращает RemoteTalker->bIsTalking
516 Возвращает false
```

<a id="sym-540875"></a>

## FOnlineVoiceGDK::IsMuted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 519 · function

```
bool FOnlineVoiceGDK::IsMuted(uint32 LocalUserNum,const FUniqueNetId & UniqueId) const
```

AST · строки 519–532

```
521 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
522 Если (LocalTalker.IsValid() && LocalTalker->ChatUser)
524   Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(UniqueId);
525   Если (RemoteTalker.IsValid() && RemoteTalker->ChatUser)
527     Возвращает LocalTalker->ChatUser->local()->remote_user_muted(RemoteTalker->ChatUser)
531 Возвращает false
```

<a id="sym-540876"></a>

## FOnlineVoiceGDK::MuteRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 534 · function

```
bool FOnlineVoiceGDK::MuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

AST · строки 534–544

```
536 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
537 Если (LocalTalker.IsValid())
539   Объявляет — const bool bShouldBeMuted = true;
540   Возвращает MuteRemoteTalkerGDK(*LocalTalker->LocalTalkerId, PlayerId, bShouldBeMuted)
543 Возвращает false
```

<a id="sym-540877"></a>

## FOnlineVoiceGDK::UnmuteRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 546 · function

```
bool FOnlineVoiceGDK::UnmuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

AST · строки 546–556

```
548 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalUserNum);
549 Если (LocalTalker.IsValid())
551   Объявляет — const bool bShouldBeMuted = false;
552   Возвращает MuteRemoteTalkerGDK(*LocalTalker->LocalTalkerId, PlayerId, bShouldBeMuted)
555 Возвращает false
```

<a id="sym-540878"></a>

## FOnlineVoiceGDK::ProcessMuteChangeNotification

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 558 · function

```
void FOnlineVoiceGDK::ProcessMuteChangeNotification()
```

AST · строки 558–561

```
559 Пустое тело функции.
```

<a id="sym-540879"></a>

## FOnlineVoiceGDK::SerializeRemotePacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 563 · function

```
TSharedPtr<FVoicePacket> FOnlineVoiceGDK::SerializeRemotePacket(FArchive & Ar)
```

AST · строки 563–578

```
565 Объявляет — TSharedRef<FVoicePacketGDK> NewPacket = MakeShared<FVoicePacketGDK>();
566 Вызывает NewPacket->Serialize(Ar)
568 Объявляет — const FScopeLock PacketLock(&RemotePacketsCS);
570 Если (Ar.IsError() == false && NewPacket->GetBufferSize() > 0)
572   Вызывает RemotePackets.Add(NewPacket)
574   Возвращает NewPacket
577 Возвращает nullptr
```

<a id="sym-540880"></a>

## FOnlineVoiceGDK::GetLocalPacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 580 · function

```
TSharedPtr<FVoicePacket> FOnlineVoiceGDK::GetLocalPacket(uint32 LocalUserNum)
```

AST · строки 580–599

```
582 Объявляет — TSharedPtr<FVoicePacket> ReturnVoicePacket;
583 Объявляет — const FScopeLock PacketLock(&LocalPacketsCS);
586 Если (LocalPackets.Num() > 0)
589   Объявляет — TSharedPtr<FVoicePacket> VoicePacket = LocalPackets[0];
590   Если (VoicePacket->GetBufferSize() > 0)
592     Записывает в ReturnVoicePacket значение VoicePacket
595   Вызывает LocalPackets.RemoveAt(0, EAllowShrinking::No)
598 Возвращает ReturnVoicePacket
```

<a id="sym-540881"></a>

## FOnlineVoiceGDK::ProcessTalkingDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 601 · function

```
void FOnlineVoiceGDK::ProcessTalkingDelegates(float DeltaTime)
```

AST · строки 601–670

```
604 Перебор — for (TSharedRef<FLocalTalkerGDK>& Talker : LocalTalkers)
607   Если (Talker->bIsRegistered)
610     Объявляет — bool bShouldNotify = !Talker->bWasTalking && Talker->bIsTalking;
612     Если (!bShouldNotify && Talker->bWasTalking)
614       Обновляет Talker->LastNotificationTime операцией -= с DeltaTime
615       Если (Talker->LastNotificationTime <= 0.f)
618         Записывает в Talker->bIsTalking значение false
619         Записывает в Talker->LastNotificationTime значение VoiceNotificationDelta
620         Записывает в bShouldNotify значение true
624     Если (bShouldNotify)
627       Если (OnPlayerTalkingStateChangedDelegates.IsBound())
629         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineVoiceGDK_ProcessTalkingDelegates_Delegate)
630         Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(Talker->LocalTalkerId, Talker->bIsTalking)
633       Записывает в Talker->bWasTalking значение Talker->bIsTalking
634       Вызывает UE_LOG_ONLINE_VOICE(VeryVerbose, TEXT("Trigger is %sTALKING"), Talker->bIsTalking ? TEXT("") : TEXT("NOT"))
640 Перебор — for (TSharedRef<FRemoteTalkerGDK>& RemoteTalker : RemoteTalkers)
643   Объявляет — bool bShouldNotify = !RemoteTalker->bWasTalking && RemoteTalker->bIsTalking;
645   Если (!bShouldNotify && RemoteTalker->bWasTalking && !RemoteTalker->bIsTalking)
647     Обновляет RemoteTalker->LastNotificationTime операцией -= с DeltaTime
648     Если (RemoteTalker->LastNotificationTime <= 0.f)
650       Записывает в bShouldNotify значение true
654   Если (bShouldNotify)
657     Если (OnPlayerTalkingStateChangedDelegates.IsBound())
659       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineVoiceGDK_ProcessTalkingDelegates_Delegate)
660       Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(RemoteTalker->TalkerId.ToSharedRef(), RemoteTalker->bIsTalking)
663     Вызывает UE_LOG_ONLINE_VOICE(VeryVerbose, TEXT("Trigger %sTALKING"), RemoteTalker->bIsTalking ? TEXT("") : TEXT("NOT"))
666     Записывает в RemoteTalker->bWasTalking значение RemoteTalker->bIsTalking
667     Записывает в RemoteTalker->LastNotificationTime значение VoiceNotificationDelta
```

<a id="sym-540882"></a>

## FOnlineVoiceGDK::ProcessRemoteVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 672 · function

```
void FOnlineVoiceGDK::ProcessRemoteVoicePackets()
```

AST · строки 672–757

```
674 Объявляет — const FScopeLock PacketLock(&RemotePacketsCS);
677 Перебор — for (TSharedRef<FRemoteTalkerGDK>& RemoteTalker : RemoteTalkers)
679   Записывает в RemoteTalker->bIsTalking значение false
683 Цикл — for (int32 Index = 0; Index < RemotePackets.Num(); Index++)
685   Объявляет — TSharedRef<FVoicePacketGDK> VoicePacket = StaticCastSharedRef<FVoicePacketGDK>(RemotePackets[Index]);
686   Если (!ensure(VoicePacket->Sender.IsValid()))
688     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Dropped message with bogus sender"))
689     Переходит к следующей итерации — continue;
692   Вызывает ensureMsgf(!GDKSubsystem->IsLocalPlayer(*VoicePacket->Sender), TEXT("Receieved remote message from local player %s"), *VoicePacket->Sender->ToDebugString())
695   Объявляет — bool bIsPacketForUs = false;
696   Перебор — for (FUniqueNetIdRef Target : VoicePacket->TargetList)
698     Если (GDKSubsystem->IsLocalPlayer(*Target))
700       Записывает в bIsPacketForUs значение true
701       Выходит из ближайшего цикла или switch — break;
705   Если (bIsPacketForUs)
707     Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(*VoicePacket->Sender);
708     Если (!RemoteTalker.IsValid())
711       Вызывает ensure(RegisterRemoteTalker(*VoicePacket->Sender))
712       Записывает в RemoteTalker значение GetRemoteTalker(*VoicePacket->Sender)
715     Если (RemoteTalker.IsValid())
718       Если (RemoteTalker->LastPacketIndex != 0 && VoicePacket->PacketIndex != 0)
720         Если (VoicePacket->PacketIndex != RemoteTalker->LastPacketIndex + 1)
723           Если (RemoteTalker->LastPacketIndex < VoicePacket->PacketIndex)
725             Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Missed %d packets, expected %d got %d"), VoicePacket->PacketIndex - RemoteTalker->LastPacketIndex - 1, RemoteTalker->LastPacketIndex + 1, VoicePacket->PacketIndex)
727           Иначе
729             Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Received out of order packet, expected %d got %d"), RemoteTalker->LastPacketIndex + 1, VoicePacket->PacketIndex)
733       Записывает в RemoteTalker->LastPacketIndex значение VoicePacket->PacketIndex
736       Объявляет — const uint64 ConsoleId = RemoteTalker->ConsoleId;
737       Объявляет — const uint32 VoiceBufferSize = VoicePacket->GetBufferSize();
738       Объявляет — const void* const VoiceBuffer = VoicePacket->Buffer.GetData();
739       Вызывает ChatManager.process_incoming_data(ConsoleId, VoiceBufferSize, VoiceBuffer)
741       Записывает в RemoteTalker->bIsTalking значение true
742       Записывает в RemoteTalker->LastNotificationTime значение VoiceNotificationDelta
743       Записывает в RemoteTalker->bReceivedData значение true
745     Иначе
747       Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Dropped message as we can't find sender %s"), *VoicePacket->Sender->ToDebugString())
750   Иначе
752     Вызывает UE_LOG_ONLINE_VOICE(VeryVerbose, TEXT("Rejecting message not meant for us"))
756 Вызывает RemotePackets.Reset()
```

<a id="sym-540883"></a>

## FOnlineVoiceGDK::GetVoiceDebugState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 759 · function

```
FString FOnlineVoiceGDK::GetVoiceDebugState() const
```

AST · строки 759–784

```
761 Объявляет — FString Output;
763 Обновляет Output операцией += с TEXT("Local Talkers:\n")
764 Перебор — for (const TSharedRef<FLocalTalkerGDK>& LocalTalker : LocalTalkers)
766   Обновляет Output операцией += с FString::Printf(TEXT("ID: %s\n Registered: %d\n Networked: %d\n Talking: %d\n "), *LocalTalker->LocalTalkerId->ToDebugString(), LocalTalker->bIsRegistered, LocalTalker->bHasNetworkedVoice, LocalTalker->bIsTalking)
773 Обновляет Output операцией += с TEXT("Remote Talkers:\n")
774 Перебор — for (const TSharedRef<FRemoteTalkerGDK>& RemoteTalker : RemoteTalkers)
776   Обновляет Output операцией += с FString::Printf(TEXT("ID: %s\n IsTalking: %d\n Muted: %s\n"), RemoteTalker->TalkerId.IsValid() ? *RemoteTalker->TalkerId->ToDebugString() : TEXT("NULL"), RemoteTalker->bIsTalking, (RemoteTalker->TalkerId.IsValid() && IsMuted(0, *RemoteTalker->TalkerId)) ? TEXT("1") : TEXT("0"))
783 Возвращает Output
```

<a id="sym-540884"></a>

## FOnlineVoiceGDK::CreateVoiceEngine

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 786 · function

```
IVoiceEnginePtr FOnlineVoiceGDK::CreateVoiceEngine()
```

Возвращает результат IVoiceEnginePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает IVoiceEnginePtr()
```

<a id="sym-540885"></a>

## FOnlineVoiceGDK::ProcessLocalVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 791 · function

```
void FOnlineVoiceGDK::ProcessLocalVoicePackets()
```

AST · строки 791–807

```
793 Объявляет — uint32 NumberOfFrames = 0;
794 Объявляет — game_chat_data_frame_array DataArray = nullptr;
797 Вызывает ChatManager.start_processing_data_frames(&NumberOfFrames, &DataArray)
798 Цикл — for (uint32 Index = 0; Index < NumberOfFrames; ++Index)
800   Объявляет — const game_chat_data_frame* const Frame = DataArray[Index];
801   Если (Frame)
803     Вызывает ProcessLocalVoicePacket(*Frame)
806 Вызывает ChatManager.finish_processing_data_frames(DataArray)
```

<a id="sym-540886"></a>

## FOnlineVoiceGDK::ProcessLocalVoicePacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 809 · function

```
void FOnlineVoiceGDK::ProcessLocalVoicePacket(const game_chat_data_frame & VoiceFrame)
```

AST · строки 809–880

```
811 Вызывает UE_LOG_ONLINE_VOICE(VeryVerbose, TEXT("ProcessLocalVoicePacket: Packet ready to send"))
813 Объявляет — const FUniqueNetIdPtr RegisteredTalkerId = GetFirstRegisteredLocalPlayer();
814 Если (!RegisteredTalkerId.IsValid())
817   Завершает вызов без значения
820 Объявляет — const TSharedRef<FVoicePacketGDK> NewPacket = MakeShared<FVoicePacketGDK>();
822 Объявляет — const uint32 PacketLength = VoiceFrame.packet_byte_count;
823 Вызывает check(PacketLength <= MAX_VOICE_DATA_SIZE)
825 Вызывает NewPacket->Buffer.AddUninitialized(PacketLength)
826 Вызывает FMemory::Memcpy(NewPacket->Buffer.GetData(), VoiceFrame.packet_buffer, PacketLength)
827 Записывает в NewPacket->Length значение PacketLength
834 Записывает в NewPacket->Sender значение RegisteredTalkerId
836 Вызывает SetLocalPlayerIsTalking(NewPacket->Sender)
838 Объявляет — TArray<FUniqueNetIdRef > UsersToSendDataTo;
839 Цикл — for (uint32 Index = 0; Index < VoiceFrame.target_endpoint_identifier_count; ++Index)
841   Объявляет — const uint64_t XuidInt = VoiceFrame.target_endpoint_identifiers[Index];
842   Вызывает UsersToSendDataTo.Emplace(FUniqueNetIdGDK::Create(FString::Printf(TEXT("%llu"), XuidInt)))
845 Записывает в NewPacket->TargetList значение MoveTemp(UsersToSendDataTo)
846 Записывает в NewPacket->bIsReliable значение (VoiceFrame.transport_requirement == game_chat_data_transport_requirement::guaranteed)
848 Записывает в NewPacket->PacketIndex значение 0
850 Объявляет — const FScopeLock PacketLock(&LocalPacketsCS);
855 Если (PendingLocalPackets.Num() >= MaxBufferedVoicePackets)
858   Объявляет — const int32 IndexToRemove = PendingLocalPackets.IndexOfByPredicate([](const TSharedPtr<FVoicePacketGDK>& Packet) { return !Packet.IsValid() || !Packet->IsReliable(); });
863   Если (IndexToRemove != INDEX_NONE)
865     Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("FOnlineVoiceGDK: PendingLocalPackets buffer overflow - dropping the oldest packet"))
866     Вызывает PendingLocalPackets.RemoveAt(IndexToRemove, EAllowShrinking::No)
868   Иначе
871     Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("FOnlineVoiceGDK: PendingLocalPackets buffer reliable overflow - has MaxBufferedVoicePackets (%d) reliable packets queued. Reliable packet will be dropped!"), MaxBufferedVoicePackets)
873     Вызывает PendingLocalPackets.RemoveAt(0, EAllowShrinking::No)
877 Вызывает ensure(PendingLocalPackets.Num() < MaxBufferedVoicePackets)
878 Вызывает PendingLocalPackets.Add(NewPacket)
```

<a id="sym-540887"></a>

## FOnlineVoiceGDK::ProcessLocalVoicePacket::__anond7f802e50302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 859 · function

```
FOnlineVoiceGDK::ProcessLocalVoicePacket::__anond7f802e50302(const TSharedPtr<FVoicePacketGDK>& Packet)
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — []
860 Возвращает !Packet.IsValid() || !Packet->IsReliable()
```

<a id="sym-540888"></a>

## FOnlineVoiceGDK::InitializeChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 882 · function

```
void FOnlineVoiceGDK::InitializeChatManager()
```

AST · строки 882–920

```
884 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Attempting ChatManager2 initialization..."))
888 Объявляет — const uint32 AudioThreadId = FMath::CountTrailingZeros64(FPlatformAffinity::GetAudioRenderThreadMask());
889 Вызывает ChatManager.set_thread_processor(game_chat_thread_id::audio, AudioThreadId)
893 Объявляет — const int32 MaxTalkers = MaxLocalTalkers + MaxRemoteTalkers;
894 Объявляет — const float DefaultAudioRenderVolume = 1.00f;
895 Объявляет — const game_chat_communication_relationship_flags DefaultCommunicationRelation = game_chat_communication_relationship_flags::receive_audio | game_chat_communication_relationship_flags::send_microphone_audio;
896 Объявляет — const game_chat_shared_device_communication_relationship_resolution_mode DefaultSharedDeviceCommunicationRelationResolutionMode = game_chat_shared_device_communication_relationship_resolution_mode::restrictive;
897 Объявляет — const game_chat_speech_to_text_conversion_mode DefaultSpeechToTextMode = game_chat_speech_to_text_conversion_mode::automatic;
898 Вызывает ChatManager.initialize(MaxTalkers, DefaultAudioRenderVolume, DefaultCommunicationRelation, DefaultSharedDeviceCommunicationRelationResolutionMode, DefaultSpeechToTextMode)
900 Вызывает ChatManager.set_audio_encoding_bitrate(game_chat_audio_encoding_bitrate::kilobits_per_second_24)
903 Перебор — for (TSharedRef<FLocalTalkerGDK>& LocalTalker : LocalTalkers)
905   Объявляет — chat_user* ChatUser = ChatManager.add_local_user(*LocalTalker->LocalTalkerId->ToString());
906   Вызывает check(ChatUser)
907   Записывает в LocalTalker->ChatUser значение ChatUser
910 Перебор — for (TSharedRef<FRemoteTalkerGDK>& RemoteTalker : RemoteTalkers)
912   Объявляет — chat_user* ChatUser = ChatManager.add_remote_user(*RemoteTalker->TalkerId->ToString(), RemoteTalker->ConsoleId);
913   Вызывает check(ChatUser)
914   Записывает в RemoteTalker->ChatUser значение ChatUser
917 Записывает в bChatManagerInitialized значение true
919 Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("ChatManager2 Initialized successfully"))
```

<a id="sym-540889"></a>

## FOnlineVoiceGDK::CleanupChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 922 · function

```
void FOnlineVoiceGDK::CleanupChatManager()
```

AST · строки 922–940

```
924 Если (bChatManagerInitialized)
926   Записывает в bChatManagerInitialized значение false
928   Перебор — for (TSharedRef<FLocalTalkerGDK>& LocalTalker : LocalTalkers)
930     Записывает в LocalTalker->ChatUser значение nullptr
933   Перебор — for (TSharedRef<FRemoteTalkerGDK>& RemoteTalker : RemoteTalkers)
935     Записывает в RemoteTalker->ChatUser значение nullptr
938   Вызывает ChatManager.cleanup()
```

<a id="sym-540890"></a>

## FOnlineVoiceGDK::TryRemoveChatUserFromChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 942 · function

```
void FOnlineVoiceGDK::TryRemoveChatUserFromChatManager(xbox::services::game_chat_2::chat_user * ChatUser)
```

AST · строки 942–976

```
944 Если (!ChatUser)
946   Завершает вызов без значения
949 Объявляет — uint32_t RetrievedChatUserCount;
950 Объявляет — chat_user_array RetrievedChatUsers;
951 Вызывает ChatManager.get_chat_users(&RetrievedChatUserCount, &RetrievedChatUsers)
953 Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("[FOnlineVoiceGDK::TryRemoveChatUserFromChatManager] Checking if chat user is part of the chat manager's %d retrieved users."), RetrievedChatUserCount)
955 Объявляет — bool bRemoveChatUser = false;
956 Цикл — for (uint32_t ChatUserIndex = 0; ChatUserIndex < RetrievedChatUserCount; ++ChatUserIndex)
958   Объявляет — chat_user* RetrievedChatUser = RetrievedChatUsers[ChatUserIndex];
959   Если (RetrievedChatUser == ChatUser)
961     Записывает в bRemoveChatUser значение true
962     Выходит из ближайшего цикла или switch — break;
966 Если (bRemoveChatUser)
968   Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("[FOnlineVoiceGDK::TryRemoveChatUserFromChatManager] Trying to remove chat user from chat manager."))
970   Вызывает ChatManager.remove_user(ChatUser)
972 Иначе
974   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("[FOnlineVoiceGDK::TryRemoveChatUserFromChatManager] Chat user was not part of the chat manager and we didn't try to remove it."))
```

<a id="sym-540891"></a>

## FOnlineVoiceGDK::MuteRemoteTalkerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 978 · function

```
bool FOnlineVoiceGDK::MuteRemoteTalkerGDK(const FUniqueNetId & LocalPlayerId,const FUniqueNetId & RemotePlayerId,const bool bNewMutedState)
```

AST · строки 978–992

```
980 Объявляет — TSharedPtr<FLocalTalkerGDK> LocalTalker = GetLocalTalker(LocalPlayerId);
981 Если (LocalTalker.IsValid() && LocalTalker->ChatUser)
983   Объявляет — TSharedPtr<FRemoteTalkerGDK> RemoteTalker = GetRemoteTalker(RemotePlayerId);
984   Если (RemoteTalker.IsValid() && RemoteTalker->ChatUser)
986     Вызывает LocalTalker->ChatUser->local()->set_remote_user_muted(RemoteTalker->ChatUser, bNewMutedState)
987     Возвращает true
991 Возвращает false
```

<a id="sym-540892"></a>

## FOnlineVoiceGDK::SetLocalPlayerIsTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 994 · function

```
void FOnlineVoiceGDK::SetLocalPlayerIsTalking(FUniqueNetIdPtr NewTalkerId)
```

AST · строки 994–1011

```
997 Если (NewTalkerId.IsValid())
999   Перебор — for (TSharedRef<FLocalTalkerGDK>& Talker : LocalTalkers)
1002     Если (*NewTalkerId == *Talker->LocalTalkerId)
1004       Записывает в Talker->bIsTalking значение true
1005       Записывает в Talker->LastNotificationTime значение VoiceNotificationDelta
1007       Завершает вызов без значения
```

<a id="sym-540893"></a>

## FOnlineVoiceGDK::GetFirstRegisteredLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 1013 · function

```
FUniqueNetIdPtr FOnlineVoiceGDK::GetFirstRegisteredLocalPlayer()
```

AST · строки 1013–1026

```
1015 Перебор — for (const TSharedRef<FLocalTalkerGDK>& Talker : LocalTalkers)
1017   Если (Talker->bIsRegistered)
1019     Возвращает Talker->LocalTalkerId
1023 Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Found no local talkers"))
1025 Возвращает nullptr
```

<a id="sym-540894"></a>

## FOnlineVoiceGDK::GetNumLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 1028 · function

```
int32 FOnlineVoiceGDK::GetNumLocalTalkers()
```

Возвращает результат LocalTalkers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает LocalTalkers.Num()
```

<a id="sym-540895"></a>

## FOnlineVoiceGDK::DisplayDebugText

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 1034 · function

```
void FOnlineVoiceGDK::DisplayDebugText(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

AST · строки 1034–1064

```
1036 Объявляет — uint32 PendingLocalPacketsNum = 0u;
1037 Объявляет — uint32 LocalPacketsNum = 0u;
1039 Объявляет — const FScopeLock PacketLock(&LocalPacketsCS);
1040 Записывает в PendingLocalPacketsNum значение PendingLocalPackets.Num()
1041 Записывает в LocalPacketsNum значение LocalPackets.Num()
1044 Объявляет — uint32 RemotePacketsNum = 0u;
1046 Объявляет — const FScopeLock PacketLock(&RemotePacketsCS);
1047 Записывает в RemotePacketsNum значение RemotePackets.Num()
1050 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("PendingLocalPackets: %u, LocalPackets: %u, RemotePackets: %u"), PendingLocalPacketsNum, LocalPacketsNum, RemotePacketsNum)))
1051 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("")))
1052 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("Local GDK Talkers:")))
1053 Перебор — for (const TSharedRef<FLocalTalkerGDK>& Talker : LocalTalkers)
1055   Вызывает DisplayUserStatus(Talker->ChatUser, OutMessages)
1058 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("")))
1059 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("Remote GDK Talkers:")))
1060 Перебор — for (const TSharedRef<FRemoteTalkerGDK>& Talker : RemoteTalkers)
1062   Вызывает DisplayUserStatus(Talker->ChatUser, OutMessages)
```

<a id="sym-540896"></a>

## FOnlineVoiceGDK::DisplayUserStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.cpp, строка 1066 · function

```
void FOnlineVoiceGDK::DisplayUserStatus(const chat_user * ChatUser,TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

AST · строки 1066–1104

```
1068 Объявляет — const TCHAR* ChatStatus = TEXT("Unknown");
1069 Если (ChatUser)
1071   Выбор ветви — switch (ChatUser->chat_indicator())
1073     Ветка game_chat_user_chat_indicator::incoming_communications_muted
1074       Записывает в ChatStatus значение TEXT("Muted")
1075       Выходит из ближайшего цикла или switch — break;
1076     Ветка game_chat_user_chat_indicator::local_microphone_muted
1077       Записывает в ChatStatus значение TEXT("Microphone Muted")
1078       Выходит из ближайшего цикла или switch — break;
1079     Ветка game_chat_user_chat_indicator::no_chat_focus
1080       Записывает в ChatStatus значение TEXT("Away")
1081       Выходит из ближайшего цикла или switch — break;
1082     Ветка game_chat_user_chat_indicator::no_microphone
1083       Записывает в ChatStatus значение TEXT("No Microphone")
1084       Выходит из ближайшего цикла или switch — break;
1085     Ветка game_chat_user_chat_indicator::platform_restricted
1086       Записывает в ChatStatus значение TEXT("Platform Muted")
1087       Выходит из ближайшего цикла или switch — break;
1088     Ветка game_chat_user_chat_indicator::reputation_restricted
1089       Записывает в ChatStatus значение TEXT("Reputation Muted")
1090       Выходит из ближайшего цикла или switch — break;
1091     Ветка game_chat_user_chat_indicator::silent
1092       Записывает в ChatStatus значение TEXT("Silent")
1093       Выходит из ближайшего цикла или switch — break;
1094     Ветка game_chat_user_chat_indicator::talking
1095       Записывает в ChatStatus значение TEXT("Talking")
1096       Выходит из ближайшего цикла или switch — break;
1098   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("  User: %ls - %s"), ChatUser->xbox_user_id(), ChatStatus)))
1100 Иначе
1102   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("  User: Unknown - %s"), ChatStatus)))
```

<a id="sym-540897"></a>

## FRemoteTalkerGDK::FRemoteTalkerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 41 · function

```
FRemoteTalkerGDK::FRemoteTalkerGDK(const FUniqueNetIdRef InGDKId,xbox::services::game_chat_2::chat_user * InRemoteChatUser,const uint64 InConsoleId)
```

AST · строки 41–48

```
42 Инициализирует — : ChatUser(InRemoteChatUser) , ConsoleId(InConsoleId) , bReceivedData(false) , LastPacketIndex(0u)
47 Записывает в TalkerId значение InGDKId
```

<a id="sym-540898"></a>

## FRemoteTalkerGDK::FRemoteTalkerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 51 · prototype

```
FRemoteTalkerGDK::FRemoteTalkerGDK()
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-540899"></a>

## FLocalTalkerGDK::FLocalTalkerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 64 · function

```
FLocalTalkerGDK::FLocalTalkerGDK(const FUniqueNetIdRef & InTalkerId,xbox::services::game_chat_2::chat_user * InChatUser)
```

AST · строки 64–70

```
65 Инициализирует — : LocalTalkerId(InTalkerId) , ChatUser(InChatUser)
69 Записывает в bIsRegistered значение true
```

<a id="sym-540900"></a>

## FOnlineVoiceGDK::InitializeChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 123 · prototype

```
void FOnlineVoiceGDK::InitializeChatManager()
```

[Разбор связанной реализации](symbols-0541.md#sym-540888)

Комментарий исходника

```
Hook up the XBL callbacks
```

<a id="sym-540901"></a>

## FOnlineVoiceGDK::CleanupChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 129 · prototype

```
void FOnlineVoiceGDK::CleanupChatManager()
```

[Разбор связанной реализации](symbols-0541.md#sym-540889)

Комментарий исходника

```
Clean up the XBL Callbacks
```

<a id="sym-540902"></a>

## FOnlineVoiceGDK::TryRemoveChatUserFromChatManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 134 · prototype

```
void FOnlineVoiceGDK::TryRemoveChatUserFromChatManager(xbox::services::game_chat_2::chat_user * ChatUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540890)

Комментарий исходника

```
Check if the ChatUser is part of the ChatManager, then remove it
```

<a id="sym-540903"></a>

## FOnlineVoiceGDK::MuteRemoteTalkerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 143 · prototype

```
bool FOnlineVoiceGDK::MuteRemoteTalkerGDK(const FUniqueNetId & LocalPlayerId,const FUniqueNetId & RemotePlayerId,const bool bNewMutedState)
```

[Разбор связанной реализации](symbols-0541.md#sym-540891)

Комментарий исходника

```
Tell GDK to mute/unmute a remote player

@param LocalPlayerId Local player to mute for
@param RemotePlayerId Remote player to mute
@param bNewMutedState true to mute, false to unmute
```

<a id="sym-540904"></a>

## FOnlineVoiceGDK::SetLocalPlayerIsTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 150 · prototype

```
void FOnlineVoiceGDK::SetLocalPlayerIsTalking(FUniqueNetIdPtr talker)
```

[Разбор связанной реализации](symbols-0541.md#sym-540892)

Комментарий исходника

```
Mark a local player as being talking

@param NewTalkerId player who is talking
```

<a id="sym-540905"></a>

## FOnlineVoiceGDK::GetFirstRegisteredLocalPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 157 · prototype

```
FUniqueNetIdPtr FOnlineVoiceGDK::GetFirstRegisteredLocalPlayer()
```

[Разбор связанной реализации](symbols-0541.md#sym-540893)

Комментарий исходника

```
Get the first registered local player

@return First registered local player
```

<a id="sym-540906"></a>

## FOnlineVoiceGDK::UnregisterLocalTalkerByUniqueId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 166 · prototype

```
bool FOnlineVoiceGDK::UnregisterLocalTalkerByUniqueId(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540866)

Комментарий исходника

```
Unregister a local talker using their unique net id

@param UniqueId player to unregister

@return True if the player was unregistered
```

<a id="sym-540907"></a>

## FOnlineVoiceGDK::DisplayDebugText

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 172 · prototype

```
void FOnlineVoiceGDK::DisplayDebugText(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

[Разбор связанной реализации](symbols-0541.md#sym-540895)

Комментарий исходника

```
Display all talkers and their status
```

<a id="sym-540908"></a>

## FOnlineVoiceGDK::DisplayUserStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 177 · prototype

```
void FOnlineVoiceGDK::DisplayUserStatus(const xbox::services::game_chat_2::chat_user * ChatUser,TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

Комментарий исходника

```
Display an individual user
```

<a id="sym-540909"></a>

## FOnlineVoiceGDK::ProcessLocalVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 189 · prototype

```
void FOnlineVoiceGDK::ProcessLocalVoicePackets()
```

[Разбор связанной реализации](symbols-0541.md#sym-540885)

Комментарий исходника

```
Submits voice packets from the local users to the network
```

<a id="sym-540910"></a>

## FOnlineVoiceGDK::ProcessLocalVoicePacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 192 · prototype

```
void FOnlineVoiceGDK::ProcessLocalVoicePacket(const xbox::services::game_chat_2::game_chat_data_frame & VoiceFrame)
```

Комментарий исходника

```
Process a specific voice packet
```

<a id="sym-540911"></a>

## FOnlineVoiceGDK::ProcessRemoteVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 197 · prototype

```
void FOnlineVoiceGDK::ProcessRemoteVoicePackets()
```

[Разбор связанной реализации](symbols-0541.md#sym-540882)

Комментарий исходника

```
Submits network packets to audio system for playback
```

<a id="sym-540912"></a>

## FOnlineVoiceGDK::ProcessMuteChangeNotification

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 202 · prototype

```
void FOnlineVoiceGDK::ProcessMuteChangeNotification()
```

[Разбор связанной реализации](symbols-0541.md#sym-540878)

Комментарий исходника

```
Re-evaluates the muting list for all local talkers
```

<a id="sym-540913"></a>

## FOnlineVoiceGDK::Init

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 207 · prototype

```
bool FOnlineVoiceGDK::Init()
```

[Разбор связанной реализации](symbols-0541.md#sym-540852)

Комментарий исходника

```
Initialize the voice interface
```

<a id="sym-540914"></a>

## FOnlineVoiceGDK::GetLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 210 · prototype

```
TSharedPtr<FLocalTalkerGDK> FOnlineVoiceGDK::GetLocalTalker(const int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540856)

Комментарий исходника

```
Get our cached local talker if there is one for this user
```

<a id="sym-540915"></a>

## FOnlineVoiceGDK::GetLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 211 · prototype

```
TSharedPtr<FLocalTalkerGDK> FOnlineVoiceGDK::GetLocalTalker(const FUniqueNetId & NetId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540857)

<a id="sym-540916"></a>

## FOnlineVoiceGDK::GetRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 214 · prototype

```
TSharedPtr<FRemoteTalkerGDK> FOnlineVoiceGDK::GetRemoteTalker(const FUniqueNetId & NetId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540858)

Комментарий исходника

```
Get our cached remote talker if this is one for this user
```

<a id="sym-540917"></a>

## FOnlineVoiceGDK::FOnlineVoiceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 218 · prototype

```
FOnlineVoiceGDK::FOnlineVoiceGDK()
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-540918"></a>

## FOnlineVoiceGDK::FOnlineVoiceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 219 · prototype

```
FOnlineVoiceGDK::FOnlineVoiceGDK(class FOnlineSubsystemGDK * const InGDKSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540850)

<a id="sym-540919"></a>

## FOnlineVoiceGDK::~FOnlineVoiceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 222 · prototype

```
FOnlineVoiceGDK::~FOnlineVoiceGDK()
```

[Разбор связанной реализации](symbols-0541.md#sym-540851)

Комментарий исходника

```
Virtual destructor to force proper child cleanup
```

<a id="sym-540920"></a>

## FOnlineVoiceGDK::StartNetworkedVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 224 · prototype

```
void FOnlineVoiceGDK::StartNetworkedVoice(uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540861)

<a id="sym-540921"></a>

## FOnlineVoiceGDK::StopNetworkedVoice

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 225 · prototype

```
void FOnlineVoiceGDK::StopNetworkedVoice(uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540862)

<a id="sym-540922"></a>

## FOnlineVoiceGDK::RegisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 226 · prototype

```
bool FOnlineVoiceGDK::RegisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540863)

<a id="sym-540923"></a>

## FOnlineVoiceGDK::RegisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 227 · prototype

```
bool FOnlineVoiceGDK::RegisterLocalTalker(const FUniqueNetId & LocalPlayer)
```

[Разбор связанной реализации](symbols-0541.md#sym-540864)

<a id="sym-540924"></a>

## FOnlineVoiceGDK::RegisterLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 228 · prototype

```
void FOnlineVoiceGDK::RegisterLocalTalkers()
```

[Разбор связанной реализации](symbols-0541.md#sym-540865)

<a id="sym-540925"></a>

## FOnlineVoiceGDK::UnregisterLocalTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 229 · prototype

```
bool FOnlineVoiceGDK::UnregisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540867)

<a id="sym-540926"></a>

## FOnlineVoiceGDK::UnregisterLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 230 · prototype

```
void FOnlineVoiceGDK::UnregisterLocalTalkers()
```

[Разбор связанной реализации](symbols-0541.md#sym-540868)

<a id="sym-540927"></a>

## FOnlineVoiceGDK::RegisterRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 231 · prototype

```
bool FOnlineVoiceGDK::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540869)

<a id="sym-540928"></a>

## FOnlineVoiceGDK::UnregisterRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 232 · prototype

```
bool FOnlineVoiceGDK::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540870)

<a id="sym-540929"></a>

## FOnlineVoiceGDK::RemoveAllRemoteTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 233 · prototype

```
void FOnlineVoiceGDK::RemoveAllRemoteTalkers()
```

[Разбор связанной реализации](symbols-0541.md#sym-540871)

<a id="sym-540930"></a>

## FOnlineVoiceGDK::IsHeadsetPresent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 234 · prototype

```
bool FOnlineVoiceGDK::IsHeadsetPresent(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540872)

<a id="sym-540931"></a>

## FOnlineVoiceGDK::IsLocalPlayerTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 235 · prototype

```
bool FOnlineVoiceGDK::IsLocalPlayerTalking(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540873)

<a id="sym-540932"></a>

## FOnlineVoiceGDK::IsRemotePlayerTalking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 236 · prototype

```
bool FOnlineVoiceGDK::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540874)

<a id="sym-540933"></a>

## FOnlineVoiceGDK::IsMuted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 237 · prototype

```
bool FOnlineVoiceGDK::IsMuted(uint32 LocalUserNum,const FUniqueNetId & UniqueId) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540875)

<a id="sym-540934"></a>

## FOnlineVoiceGDK::MuteRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 238 · prototype

```
bool FOnlineVoiceGDK::MuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0541.md#sym-540876)

<a id="sym-540935"></a>

## FOnlineVoiceGDK::UnmuteRemoteTalker

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 239 · prototype

```
bool FOnlineVoiceGDK::UnmuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0541.md#sym-540877)

<a id="sym-540936"></a>

## FOnlineVoiceGDK::SerializeRemotePacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 240 · prototype

```
TSharedPtr<class FVoicePacket> FOnlineVoiceGDK::SerializeRemotePacket(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0541.md#sym-540879)

<a id="sym-540937"></a>

## FOnlineVoiceGDK::GetLocalPacket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 241 · prototype

```
TSharedPtr<class FVoicePacket> FOnlineVoiceGDK::GetLocalPacket(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540880)

<a id="sym-540938"></a>

## FOnlineVoiceGDK::GetNumLocalTalkers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 242 · prototype

```
int32 FOnlineVoiceGDK::GetNumLocalTalkers()
```

[Разбор связанной реализации](symbols-0541.md#sym-540894)

<a id="sym-540939"></a>

## FOnlineVoiceGDK::ClearVoicePackets

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 243 · prototype

```
void FOnlineVoiceGDK::ClearVoicePackets()
```

[Разбор связанной реализации](symbols-0541.md#sym-540859)

<a id="sym-540940"></a>

## FOnlineVoiceGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 244 · prototype

```
void FOnlineVoiceGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540860)

<a id="sym-540941"></a>

## FOnlineVoiceGDK::GetVoiceDebugState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 245 · prototype

```
FString FOnlineVoiceGDK::GetVoiceDebugState() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540883)

<a id="sym-540942"></a>

## FOnlineVoiceGDK::OnApplicationWillEnterBackground

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 247 · prototype

```
void FOnlineVoiceGDK::OnApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0541.md#sym-540854)

<a id="sym-540943"></a>

## FOnlineVoiceGDK::OnApplicationHasEnteredForeground

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 248 · prototype

```
void FOnlineVoiceGDK::OnApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0541.md#sym-540855)

<a id="sym-540944"></a>

## FOnlineVoiceGDK::CreateVoiceEngine

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineVoiceInterfaceGDK.h, строка 250 · prototype

```
IVoiceEnginePtr FOnlineVoiceGDK::CreateVoiceEngine()
```

[Разбор связанной реализации](symbols-0541.md#sym-540884)

<a id="sym-540945"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::Equals

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 15 · function

```
bool FSessionMessageRouter::FSessionChangedDelegatePair::Equals(const FSessionMessageRouter::FSessionChangedDelegatePair & Other) const
```

Границы Ctags · строки 15–29

```
17 Если (FOnlineSubsystemGDK::AreSessionReferencesEqual(&SessionReference, &Other.SessionReference) == false)
19   Возвращает false
23 Если (Delegate.GetUObject() != Other.Delegate.GetUObject())
25   Возвращает false
28 Возвращает &Delegate == &Other.Delegate || (!Delegate.IsBound() && !Other.Delegate.IsBound())
```

<a id="sym-540946"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::BoundTo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 31 · function

```
bool FSessionMessageRouter::FSessionChangedDelegatePair::BoundTo(const XblMultiplayerSessionReference & InSessionReference) const
```

Возвращает результат FOnlineSubsystemGDK::AreSessionReferencesEqual с аргументами &InSessionReference, &SessionReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает FOnlineSubsystemGDK::AreSessionReferencesEqual(&InSessionReference, &SessionReference)
```

<a id="sym-540947"></a>

## FSessionMessageRouter::TriggerOnSessionChangedDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 36 · function

```
void FSessionMessageRouter::TriggerOnSessionChangedDelegates(const XblMultiplayerSessionReference * SessionReference,FName SessionName,XblMultiplayerSessionChangeTypes Diff) const
```

AST · строки 36–63

```
41 Если (!SessionReference)
43   Завершает вызов без значения
46 Объявляет — FScopeLock Lock(&DelegateLock);
47 Объявляет — TArray<FOnSessionChangedDelegate> DelegatesToRun;
49 Перебор — for (auto Pair : RegisteredDelegates)
51   Если (Pair.BoundTo(*SessionReference))
53     Вызывает DelegatesToRun.Add(Pair.Delegate)
58 Перебор — for (auto DelegateToRun : DelegatesToRun)
60   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionMessageRouter_OnSessionChanged_Delegate)
61   Вызывает DelegateToRun.ExecuteIfBound(SessionName, Diff)
```

<a id="sym-540948"></a>

## FSessionMessageRouter::AddOnSessionChangedDelegate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 65 · function

```
void FSessionMessageRouter::AddOnSessionChangedDelegate(const FOnSessionChangedDelegate & Delegate,const XblMultiplayerSessionReference * SessionReference)
```

AST · строки 65–76

```
67 Если (SessionReference)
69   Объявляет — FScopeLock Lock(&DelegateLock);
70   Объявляет — FSessionChangedDelegatePair DelegatePair(Delegate, *SessionReference);
71   Если (RegisteredDelegates.FindNode(DelegatePair) == nullptr)
73     Вызывает RegisteredDelegates.AddTail(DelegatePair)
```

<a id="sym-540949"></a>

## FSessionMessageRouter::ClearOnSessionChangedDelegate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 78 · function

```
void FSessionMessageRouter::ClearOnSessionChangedDelegate(const FOnSessionChangedDelegate & Delegate,const XblMultiplayerSessionReference * SessionReference)
```

AST · строки 78–88

```
80 Если (SessionReference)
82   Объявляет — FScopeLock Lock(&DelegateLock);
83   Если (auto Node = RegisteredDelegates.FindNode(FSessionChangedDelegatePair(Delegate, *SessionReference)))
85     Вызывает RegisteredDelegates.RemoveNode(Node)
```

<a id="sym-540950"></a>

## FSessionMessageRouter::FSessionMessageRouter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 90 · function

```
FSessionMessageRouter::FSessionMessageRouter(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 90–94

```
91 Инициализирует — : GDKSubsystem(InSubsystem)
92 Пустое тело функции.
```

<a id="sym-540951"></a>

## FSessionMessageRouter::GetGDKSessionRefForSessionName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 96 · function

```
const XblMultiplayerSessionReference * FSessionMessageRouter::GetGDKSessionRefForSessionName(const FName & SessionName) const
```

AST · строки 96–116

```
98 Объявляет — FNamedOnlineSession* NamedSession = GDKSubsystem->GetSessionInterfaceGDK()->GetNamedSession(SessionName);
99 Если (NamedSession)
101   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
102   Если (GDKInfo.IsValid())
104     Возвращает GDKInfo->GetGDKMultiplayerSessionRef()
108 Объявляет — FOnlineMatchTicketInfoPtr MatchTicket;
109 Вызывает GDKSubsystem->GetMatchmakingInterfaceGDK()->GetMatchmakingTicket(SessionName, MatchTicket)
110 Если (MatchTicket.IsValid())
112   Возвращает MatchTicket->GetGDKSessionRef()
115 Возвращает nullptr
```

<a id="sym-540952"></a>

## FSessionMessageRouter::GetSessionNameForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 118 · function

```
FName FSessionMessageRouter::GetSessionNameForGDKSessionRef(const XblMultiplayerSessionReference & GDKSessionRef)
```

AST · строки 118–133

```
120 Объявляет — TOptional<FName> Name = GDKSubsystem->GetSessionInterfaceGDK()->GetMpsdImpl()->GetNamedSessionNameForGDKSessionRef(&GDKSessionRef);
121 Если (Name.IsSet())
123   Возвращает Name.GetValue()
126 Объявляет — FOnlineMatchTicketInfoPtr MatchTicket = GDKSubsystem->GetMatchmakingInterfaceGDK()->GetMatchTicketForGDKSessionRef(&GDKSessionRef);
127 Если (MatchTicket.IsValid())
129   Возвращает MatchTicket->SessionName
132 Возвращает NAME_None
```

<a id="sym-540953"></a>

## FSessionMessageRouter::GetUpdatedSessionAndCompare

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 135 · function

```
void FSessionMessageRouter::GetUpdatedSessionAndCompare(const XblMultiplayerSessionChangeEventArgs & EventArgs)
```

AST · строки 135–150

```
137 Объявляет — FName SessionName = GetSessionNameForGDKSessionRef(EventArgs.SessionReference);
139 Объявляет — FGDKContextHandle Context = GDKSubsystem->GetFirstValidContext();
141 Если (Context.IsValid())
143   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKFindSessionById>( GDKSubsystem, Context, 0, &EventArgs.SessionReference, FOnSingleSessionResultCompleteDelegate::CreateThreadSafeSP(this, &FSessionMessageRouter::OnGetSessionForCompareComplete, EventArgs, SessionName))
```

<a id="sym-540954"></a>

## FSessionMessageRouter::OnGetSessionForCompareComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 152 · function

```
void FSessionMessageRouter::OnGetSessionForCompareComplete(int32 UserIndex,bool bSuccessful,const FOnlineSessionSearchResult & SearchResult,const XblMultiplayerSessionChangeEventArgs EventArgs,FName SessionName)
```

AST · строки 152–203

```
154 Если (!bSuccessful || !SearchResult.Session.SessionInfo.IsValid())
156   Завершает вызов без значения
159 Объявляет — FOnlineSessionInfoMpsdGDKPtr SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo);
160 Если (!SessionInfo.IsValid())
162   Завершает вызов без значения
165 Объявляет — FGDKMultiplayerSessionHandle UpdatedSession = SessionInfo->GetGDKMultiplayerSession();
167 Если (auto GDKSessionInfo = XblMultiplayerSessionGetInfo(UpdatedSession))
169   Объявляет — FString Branch(GDKSessionInfo->Branch);
170   Вызывает SetLastProcessedChangeNumber(Branch, GDKSessionInfo->ChangeNumber)
172   Объявляет — auto GDKSessionReference = GetGDKSessionRefForSessionName(SessionName);
174   Если (XblMultiplayerSessionReferenceIsValid(GDKSessionReference))
176     Объявляет — auto UpdatedSessionReference = XblMultiplayerSessionSessionReference(UpdatedSession);
177     Если (FOnlineSubsystemGDK::AreSessionReferencesEqual(GDKSessionReference, UpdatedSessionReference))
179       Объявляет — auto OldSession = GDKSubsystem->GetLastDiffedSession(SessionName);
181       Объявляет — auto Diff = XblMultiplayerSessionCompare(UpdatedSession, OldSession);
183       Вызывает GDKSubsystem->CacheGDKSession(SessionName, UpdatedSession)
184       Вызывает GDKSubsystem->SetLastDiffedSession(SessionName, UpdatedSession)
186       Вызывает GDKSubsystem->ExecuteNextTick([this, SessionName, Diff] { // Session Reference went out of scope when captured, retrieving it here is safer const XblMultiplayerSessionReference* GDKSessionReference = GetGDKSessionRefForSessionName(SessionName); if (GDKSessionReference != nullptr) { TriggerOnSessionChangedDelegates(GDKSessionReference, SessionName, Diff); } else { UE_LOG_ONLINE(Warning, TEXT("FSessionMessageRouter::OnGetSessionForCompareComplete - Session Reference could not be found for session with name: %s"), *SessionName.ToString()); } })
```

<a id="sym-540955"></a>

## FSessionMessageRouter::OnGetSessionForCompareComplete::__anonf906b32d0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 187 · function

```
FSessionMessageRouter::OnGetSessionForCompareComplete::__anonf906b32d0102
```

Лямбда AST · строки 187–199

```
186 Захват лямбды — [this, SessionName, Diff]
189 Объявляет — const XblMultiplayerSessionReference* GDKSessionReference = GetGDKSessionRefForSessionName(SessionName);
191 Если (GDKSessionReference != nullptr)
193   Вызывает TriggerOnSessionChangedDelegates(GDKSessionReference, SessionName, Diff)
195 Иначе
197   Вызывает UE_LOG_ONLINE(Warning, TEXT("FSessionMessageRouter::OnGetSessionForCompareComplete - Session Reference could not be found for session with name: %s"), *SessionName.ToString())
```

<a id="sym-540956"></a>

## FSessionMessageRouter::OnMultiplayerConnectionIdChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 205 · function

```
void FSessionMessageRouter::OnMultiplayerConnectionIdChanged()
```

AST · строки 205–211

```
207 Вызывает UE_LOG_ONLINE(Log, TEXT("FSessionMessageRouter::OnMultiplayerConnectionIdChanged"))
209 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionMessageRouter_OnConnectionIdChanged_Delegate)
210 Вызывает TriggerOnConnectionIdChangedDelegates()
```

<a id="sym-540957"></a>

## FSessionMessageRouter::OnMultiplayerSubscriptionLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 213 · function

```
void FSessionMessageRouter::OnMultiplayerSubscriptionLost()
```

AST · строки 213–219

```
215 Вызывает UE_LOG_ONLINE(Log, TEXT("FSessionMessageRouter::OnMultiplayerSubscriptionLost"))
217 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionMessageRouter_OnSubscriptionLost_Delegate)
218 Вызывает TriggerOnSubscriptionsLostDelegates()
```

<a id="sym-540958"></a>

## FSessionMessageRouter::OnMultiplayerSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 221 · function

```
void FSessionMessageRouter::OnMultiplayerSessionChanged(const XblMultiplayerSessionChangeEventArgs & EventArgs)
```

AST · строки 221–240

```
223 Вызывает UE_LOG_ONLINE(Log, TEXT("FSessionMessageRouter::OnMultiplayerSessionChanged - Session: %hs, Branch: %hs, ChangeNumber: %llu"), EventArgs.SessionReference.SessionName, EventArgs.Branch, EventArgs.ChangeNumber)
227 Объявляет — FScopeLock Lock(&LastSeenChangeNumberMapLock);
229 Если (GetLastProcessedChangeNumber(EventArgs.Branch) < EventArgs.ChangeNumber)
231   Вызывает LastSeenChangeNumberMap.Add(FString(EventArgs.Branch), EventArgs.ChangeNumber)
232   Вызывает UE_LOG_ONLINE(Log, TEXT("FSessionMessageRouter::OnMultiplayerSessionChanged - adding async task"))
234   Вызывает GetUpdatedSessionAndCompare(EventArgs)
236 Иначе
238   Вызывает UE_LOG_ONLINE(Log, TEXT("FSessionMessageRouter: MultiplayerSessionChanged - duplicate event, ignoring"))
```

<a id="sym-540959"></a>

## FSessionMessageRouter::SyncInitialSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 242 · function

```
void FSessionMessageRouter::SyncInitialSessionState(FName SessionName,FGDKMultiplayerSessionHandle Session)
```

AST · строки 242–257

```
244 Вызывает check(IsInGameThread())
247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionMessageRouter_SyncInitialSessionState_Delegate)
248 Вызывает TriggerOnSessionNeedsInitialStateDelegates(SessionName)
253 Вызывает GDKSubsystem->SetLastDiffedSession(SessionName, Session)
254 Объявляет — auto SessionInfo = XblMultiplayerSessionGetInfo(Session);
256 Вызывает SetLastProcessedChangeNumber(SessionInfo->Branch, SessionInfo->ChangeNumber)
```

<a id="sym-540960"></a>

## FSessionMessageRouter::GetLastProcessedChangeNumber

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 259 · function

```
uint64 FSessionMessageRouter::GetLastProcessedChangeNumber(const FString & Branch)
```

AST · строки 259–265

```
261 Объявляет — FScopeLock Lock(&LastProcessedChangeNumberMapLock);
262 Объявляет — uint64* lastProcessedChangeNumber = LastProcessedChangeNumberMap.Find(Branch);
264 Возвращает (lastProcessedChangeNumber == nullptr) ? 0 : *lastProcessedChangeNumber
```

<a id="sym-540961"></a>

## FSessionMessageRouter::SetLastProcessedChangeNumber

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.cpp, строка 267 · function

```
void FSessionMessageRouter::SetLastProcessedChangeNumber(const FString & Branch,uint64 ChangeNumber)
```

AST · строки 267–275

```
269 Объявляет — FScopeLock Lock(&LastProcessedChangeNumberMapLock);
271 Если (GetLastProcessedChangeNumber(Branch) < ChangeNumber)
273   Вызывает LastProcessedChangeNumberMap.Add(Branch, ChangeNumber)
```

<a id="sym-540962"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 19 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionNeedsInitialState,FName)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionNeedsInitialState,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-540963"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSessionChanged,FName,XblMultiplayerSessionChangeTypes)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionChanged,FName,XblMultiplayerSessionChangeTypes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-540964"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnConnectionIdChanged)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConnectionIdChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-540965"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSubscriptionsLost)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubscriptionsLost). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-540966"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::FSessionChangedDelegatePair

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 38 · function

```
FSessionMessageRouter::FSessionChangedDelegatePair::FSessionChangedDelegatePair(const FOnSessionChangedDelegate & InDelegate,const XblMultiplayerSessionReference & InSessionReference)
```

AST · строки 38–43

```
40 Инициализирует — : SessionReference(InSessionReference) , Delegate(InDelegate)
42 Пустое тело функции.
```

<a id="sym-540967"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::BoundTo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 45 · prototype

```
bool FSessionMessageRouter::FSessionChangedDelegatePair::BoundTo(const XblMultiplayerSessionReference & SessionReference) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540946)

<a id="sym-540968"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::Equals

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 47 · prototype

```
bool FSessionMessageRouter::FSessionChangedDelegatePair::Equals(const FSessionChangedDelegatePair & Other) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-0541.md#sym-540969)

<a id="sym-540969"></a>

## FSessionMessageRouter::FSessionChangedDelegatePair::operator ==

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 49 · function

```
bool FSessionMessageRouter::FSessionChangedDelegatePair::operator ==(const FSessionChangedDelegatePair & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Equals(Other)
```

<a id="sym-540970"></a>

## FSessionMessageRouter::FSessionMessageRouter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 60 · prototype

```
FSessionMessageRouter::FSessionMessageRouter(class FOnlineSubsystemGDK * InSubsystem)
```

[Разбор связанной реализации](symbols-0541.md#sym-540950)

<a id="sym-540971"></a>

## FSessionMessageRouter::~FSessionMessageRouter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 61 · prototype

```
FSessionMessageRouter::~FSessionMessageRouter()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-540972"></a>

## FSessionMessageRouter::TriggerOnSessionChangedDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 63 · prototype

```
void FSessionMessageRouter::TriggerOnSessionChangedDelegates(const XblMultiplayerSessionReference * SessionReference,FName SessionName,XblMultiplayerSessionChangeTypes Diff) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540947)

<a id="sym-540973"></a>

## FSessionMessageRouter::AddOnSessionChangedDelegate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 68 · prototype

```
void FSessionMessageRouter::AddOnSessionChangedDelegate(const FOnSessionChangedDelegate & Delegate,const XblMultiplayerSessionReference * SessionReference)
```

[Разбор связанной реализации](symbols-0541.md#sym-540948)

<a id="sym-540974"></a>

## FSessionMessageRouter::ClearOnSessionChangedDelegate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 69 · prototype

```
void FSessionMessageRouter::ClearOnSessionChangedDelegate(const FOnSessionChangedDelegate & Delegate,const XblMultiplayerSessionReference * SessionReference)
```

[Разбор связанной реализации](symbols-0541.md#sym-540949)

<a id="sym-540975"></a>

## FSessionMessageRouter::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 73 · prototype

```
FSessionMessageRouter::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnSessionNeedsInitialState,FName)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegates
```

<a id="sym-540976"></a>

## FSessionMessageRouter::DEFINE_ONLINE_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 74 · prototype

```
FSessionMessageRouter::DEFINE_ONLINE_DELEGATE(OnConnectionIdChanged)
```

[Одноимённые определения макроса](macros.md#macro-432)

<a id="sym-540977"></a>

## FSessionMessageRouter::DEFINE_ONLINE_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 75 · prototype

```
FSessionMessageRouter::DEFINE_ONLINE_DELEGATE(OnSubscriptionsLost)
```

[Одноимённые определения макроса](macros.md#macro-432)

<a id="sym-540978"></a>

## FSessionMessageRouter::SyncInitialSessionState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 77 · prototype

```
void FSessionMessageRouter::SyncInitialSessionState(FName SessionName,FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540959)

<a id="sym-540979"></a>

## FSessionMessageRouter::SetLastProcessedChangeNumber

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 81 · prototype

```
void FSessionMessageRouter::SetLastProcessedChangeNumber(const FString & Branch,uint64 ChangeNumber)
```

[Разбор связанной реализации](symbols-0541.md#sym-540961)

<a id="sym-540980"></a>

## FSessionMessageRouter::OnMultiplayerSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 84 · prototype

```
void FSessionMessageRouter::OnMultiplayerSessionChanged(const XblMultiplayerSessionChangeEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0541.md#sym-540958)

Комментарий исходника

```
Handle changes to the game session
```

<a id="sym-540981"></a>

## FSessionMessageRouter::GetUpdatedSessionAndCompare

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 85 · prototype

```
void FSessionMessageRouter::GetUpdatedSessionAndCompare(const XblMultiplayerSessionChangeEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0541.md#sym-540953)

<a id="sym-540982"></a>

## FSessionMessageRouter::OnGetSessionForCompareComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 86 · prototype

```
void FSessionMessageRouter::OnGetSessionForCompareComplete(int32 UserIndex,bool bSuccessful,const FOnlineSessionSearchResult & SearchResult,const XblMultiplayerSessionChangeEventArgs EventArgs,FName SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540954)

<a id="sym-540983"></a>

## FSessionMessageRouter::OnMultiplayerConnectionIdChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 88 · prototype

```
void FSessionMessageRouter::OnMultiplayerConnectionIdChanged()
```

[Разбор связанной реализации](symbols-0541.md#sym-540956)

<a id="sym-540984"></a>

## FSessionMessageRouter::OnMultiplayerSubscriptionLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 89 · prototype

```
void FSessionMessageRouter::OnMultiplayerSubscriptionLost()
```

[Разбор связанной реализации](symbols-0541.md#sym-540957)

<a id="sym-540985"></a>

## FSessionMessageRouter::GetGDKSessionRefForSessionName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 92 · prototype

```
const XblMultiplayerSessionReference * FSessionMessageRouter::GetGDKSessionRefForSessionName(const FName & SessionName) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540951)

<a id="sym-540986"></a>

## FSessionMessageRouter::GetSessionNameForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 93 · prototype

```
FName FSessionMessageRouter::GetSessionNameForGDKSessionRef(const XblMultiplayerSessionReference & LiveSessionRef)
```

[Разбор связанной реализации](symbols-0541.md#sym-540952)

<a id="sym-540987"></a>

## FSessionMessageRouter::FSessionMessageRouter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 96 · prototype

```
FSessionMessageRouter::FSessionMessageRouter(const FSessionMessageRouter &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-540988"></a>

## FSessionMessageRouter::operator =

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 97 · prototype

```
FSessionMessageRouter & FSessionMessageRouter::operator =(const FSessionMessageRouter &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-540989"></a>

## FSessionMessageRouter::OnMultiplayerSubscriptionsLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 100 · prototype

```
void FSessionMessageRouter::OnMultiplayerSubscriptionsLost(FGDKUserHandle User)
```

Комментарий исходника

```
Detect a loss of connection to the subscription service and exit multiplayer.
```

<a id="sym-540990"></a>

## FSessionMessageRouter::OnMultiplayerSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SessionMessageRouter.h, строка 103 · prototype

```
void FSessionMessageRouter::OnMultiplayerSessionChanged(XblMultiplayerSessionChangeEventArgs & EventArgs)
```

Комментарий исходника

```
Handle changes to the game session
```

<a id="sym-540991"></a>

## FSimpleTokenParser::FSimpleTokenParser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 8 · function

```
FSimpleTokenParser::FSimpleTokenParser()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-540992"></a>

## FSimpleTokenParser::ResetParser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 12 · function

```
void FSimpleTokenParser::ResetParser(const TCHAR * SourceBuffer,int32 StartingLineNumber)
```

AST · строки 12–20

```
14 Записывает в Input значение SourceBuffer
15 Записывает в InputLen значение FCString::Strlen( Input )
16 Записывает в InputPos значение 0
17 Записывает в PrevPos значение 0
18 Записывает в PrevLine значение 1
19 Записывает в InputLine значение StartingLineNumber
```

<a id="sym-540993"></a>

## FSimpleTokenParser::ClearComment

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 23 · function

```
void FSimpleTokenParser::ClearComment()
```

AST · строки 23–27

```
26 Вызывает PrevComment.Empty( PrevComment.Len() )
```

<a id="sym-540994"></a>

## FSimpleTokenParser::PeekChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 33 · function

```
TCHAR FSimpleTokenParser::PeekChar()
```

AST · строки 33–36

```
35 Возвращает ( InputPos < InputLen ) ? Input[InputPos] : 0
```

<a id="sym-540995"></a>

## FSimpleTokenParser::UngetChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 41 · function

```
void FSimpleTokenParser::UngetChar()
```

AST · строки 41–45

```
43 Записывает в InputPos значение PrevPos
44 Записывает в InputLine значение PrevLine
```

<a id="sym-540996"></a>

## FSimpleTokenParser::IsEOL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 47 · function

```
bool FSimpleTokenParser::IsEOL(TCHAR c)
```

AST · строки 47–50

```
49 Возвращает c==TEXT('\n') || c==TEXT('\r') || c==0
```

<a id="sym-540997"></a>

## FSimpleTokenParser::IsWhitespace

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 52 · function

```
bool FSimpleTokenParser::IsWhitespace(TCHAR c)
```

AST · строки 52–55

```
54 Возвращает c==TEXT(' ') || c==TEXT('\t') || c==TEXT('\r') || c==TEXT('\n')
```

<a id="sym-540998"></a>

## FSimpleTokenParser::GetChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 60 · function

```
TCHAR FSimpleTokenParser::GetChar(bool bLiteral)
```

AST · строки 60–120

```
62 Объявляет — int32 CommentCount = 0;
64 Записывает в PrevPos значение InputPos
65 Записывает в PrevLine значение InputLine
67 Операция — Loop: const TCHAR c = Input[InputPos++];
69 Если ( CommentCount > 0 )
72   Обновляет PrevComment операцией += с c
75 Если (c == TEXT('\n'))
77   Операция — InputLine++
79 Иначе
79   Если (!bLiteral)
81     Объявляет — const TCHAR NextChar = PeekChar();
82     Если ( c==TEXT('/') && NextChar==TEXT('*') )
84       Если ( CommentCount == 0 )
86         Вызывает ClearComment()
88         Обновляет PrevComment операцией += с c
89         Обновляет PrevComment операцией += с NextChar
91       Операция — CommentCount++
92       Операция — InputPos++
93       Переходит к метке — goto Loop;
95     Иначе
95       Если ( c==TEXT('*') && NextChar==TEXT('/') )
97         Если (--CommentCount < 0)
99           Вызывает ClearComment()
100           Вызывает UE_LOG_ONLINE(Error, TEXT("Unexpected '*/' outside of comment"))
103         Обновляет PrevComment операцией += с Input[InputPos]
105         Операция — InputPos++
106         Переходит к метке — goto Loop;
110 Если (CommentCount > 0)
112   Если (c == 0)
114     Вызывает ClearComment()
115     Вызывает UE_LOG_ONLINE(Error, TEXT("End of class header encountered inside comment"))
117   Переходит к метке — goto Loop;
119 Возвращает c
```

<a id="sym-540999"></a>

## FSimpleTokenParser::GetLeadingChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 125 · function

```
TCHAR FSimpleTokenParser::GetLeadingChar()
```

AST · строки 125–173

```
127 Объявляет — TCHAR TrailingCommentNewline = 0;
129 Цикл — for (;;)
131   Объявляет — bool MultipleNewlines = false;
133   Объявляет — TCHAR c;
136   Тело цикла — do
138     Записывает в c значение GetChar()
141     Если (c == TrailingCommentNewline)
143       Записывает в MultipleNewlines значение true
136   Условие продолжения — (IsWhitespace(c))
147   Если (c != TEXT('/') || PeekChar() != TEXT('/'))
149     Возвращает c
153   Если (MultipleNewlines)
155     Вызывает ClearComment()
159   Обновляет PrevComment операцией += с c
161   Тело цикла — do
163     Записывает в c значение GetChar(true)
164     Если (c == 0)
166       Возвращает c
168     Обновляет PrevComment операцией += с c
161   Условие продолжения — (!IsEOL(c))
171   Записывает в TrailingCommentNewline значение c
```

<a id="sym-541000"></a>

## FSimpleTokenParser::GetToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 176 · function

```
bool FSimpleTokenParser::GetToken(FSimpleToken & Token,bool bNoConsts)
```

AST · строки 176–365

```
178 Объявляет — TCHAR c = GetLeadingChar();
179 Объявляет — TCHAR p = PeekChar();
180 Если ( c == 0 )
182   Вызывает UngetChar()
183   Возвращает 0
185 Записывает в Token.StartPos значение PrevPos
186 Записывает в Token.StartLine значение PrevLine
187 Если ( (c>='A' && c<='Z') || (c>='a' && c<='z') || (c=='_') )
190   Объявляет — int32 Length=0;
191   Тело цикла — do
193     Записывает в Token.Identifier[Length++] значение c
194     Если ( Length >= NAME_SIZE )
196       Вызывает UE_LOG_ONLINE(Error, TEXT("Identifer length exceeds maximum of %i"), (int32)NAME_SIZE)
197       Записывает в Length значение ((int32)NAME_SIZE) - 1
198       Выходит из ближайшего цикла или switch — break;
200     Записывает в c значение GetChar()
191   Условие продолжения — ( ((c>='A')&&(c<='Z')) || ((c>='a')&&(c<='z')) || ((c>='0')&&(c<='9')) || (c=='_') )
202   Вызывает UngetChar()
203   Записывает в Token.Identifier[Length] значение 0
206   Записывает в Token.TokenType значение TOKEN_Identifier
209   Если ( !bNoConsts )
213     Если ( Token.Matches(TEXT("true")) )
215       Вызывает Token.SetConstBool(true)
216       Возвращает true
218     Иначе
218       Если ( Token.Matches(TEXT("false")) )
220         Вызывает Token.SetConstBool(false)
221         Возвращает true
224   Возвращает true
228 Иначе
228   Если ( !bNoConsts && ((c>='0' && c<='9') || ((c=='+' || c=='-') && (p>='0' && p<='9'))) )
231     Объявляет — bool bIsFloat = 0;
232     Объявляет — int32 Length = 0;
233     Объявляет — bool bIsHex = 0;
234     Тело цикла — do
236       Если ( c==TEXT('.') )
238         Записывает в bIsFloat значение true
240       Если ( c==TEXT('X') || c == TEXT('x') )
242         Записывает в bIsHex значение true
245       Записывает в Token.Identifier[Length++] значение c
246       Если ( Length >= NAME_SIZE )
248         Вызывает UE_LOG_ONLINE(Error, TEXT("Number length exceeds maximum of %i "), (int32)NAME_SIZE )
249         Записывает в Length значение ((int32)NAME_SIZE) - 1
250         Выходит из ближайшего цикла или switch — break;
252       Записывает в c значение FChar::ToUpper(GetChar())
234     Условие продолжения — ((c >= TEXT('0') && c <= TEXT('9')) || (!bIsFloat && c == TEXT('.')) || (!bIsHex && c == TEXT('X')) || (bIsHex && c >= TEXT('A') && c <= TEXT('F')))
255     Записывает в Token.Identifier[Length] значение 0
256     Если (!bIsFloat || c != 'F')
258       Вызывает UngetChar()
261     Если (bIsFloat)
263       Вызывает Token.SetConstFloat( FCString::Atof(Token.Identifier) )
265     Иначе
265       Если (bIsHex)
267         Объявляет — TCHAR* End = Token.Identifier + FCString::Strlen(Token.Identifier);
268         Вызывает Token.SetConstInt( FCString::Strtoi(Token.Identifier,&End,0) )
270       Иначе
272         Вызывает Token.SetConstInt( FCString::Atoi(Token.Identifier) )
274     Возвращает true
276   Иначе
276     Если ( c=='"' )
279       Объявляет — TCHAR Temp[MAX_STRING_CONST_SIZE];
280       Объявляет — int32 Length=0;
281       Записывает в c значение GetChar(1)
282       Цикл с условием — while( (c!='"') && !IsEOL(c) )
284         Если ( c=='\\' )
286           Записывает в c значение GetChar(1)
287           Если ( IsEOL(c) )
289             Выходит из ближайшего цикла или switch — break;
291           Иначе
291             Если (c == 'n')
294               Записывает в c значение '\n'
297         Записывает в Temp[Length++] значение c
298         Если ( Length >= MAX_STRING_CONST_SIZE )
300           Вызывает UE_LOG_ONLINE(Error, TEXT("String constant exceeds maximum of %i characters"), (int32)MAX_STRING_CONST_SIZE )
301           Записывает в c значение TEXT('\"')
302           Записывает в Length значение ((int32)MAX_STRING_CONST_SIZE) - 1
303           Выходит из ближайшего цикла или switch — break;
305         Записывает в c значение GetChar(1)
307       Записывает в Temp[Length] значение 0
309       Если ( c != '"' )
311         Вызывает UE_LOG_ONLINE(Error, TEXT("Unterminated string constant: %s"), Temp)
312         Вызывает UngetChar()
315       Вызывает Token.SetConstString(Temp)
316       Возвращает true
318     Иначе
321       Объявляет — int32 Length=0;
322       Записывает в Token.Identifier[Length++] значение c
325       Операция — #define PAIR(cc,dd) ((c==cc)&&(d==dd)) /* Comparison macro for convenience */
326       Объявляет — TCHAR d = GetChar();
327       Если ( PAIR('<','<') || PAIR('>','>') || PAIR('!','=') || PAIR('<','=') || PAIR('>','=') || PAIR('+','+') || PAIR('-','-') || PAIR('+','=') || PAIR('-','=') || PAIR('*','=') || PAIR('/','=') || PAIR('&','&') || PAIR('|','|') || PAIR('^','^') || PAIR('=','=') || PAIR('*','*') || PAIR('~','=') || PAIR(':',':') )
348         Записывает в Token.Identifier[Length++] значение d
349         Если ( c=='>' && d=='>' )
351           Если ( GetChar()=='>' )
352             Записывает в Token.Identifier[Length++] значение '>'
353           Иначе
354             Вызывает UngetChar()
357       Иначе
357         Вызывает UngetChar()
358       Операция — #undef PAIR
360       Записывает в Token.Identifier[Length] значение 0
361       Записывает в Token.TokenType значение TOKEN_Symbol
363       Возвращает true
```

