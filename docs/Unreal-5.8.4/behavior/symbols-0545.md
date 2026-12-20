# Записи 544001–545000

[По модулям](README.md) · [Предыдущий том](symbols-0544.md) · [Следующий том](symbols-0546.md)

<a id="sym-544001"></a>

## USocialDebugTools::GetContextNames

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 68 · function

```
void USocialDebugTools::GetContextNames(TArray<FString> & OutContextNames) const
```

Передаёт управление Contexts.GenerateKeyArray с аргументами OutContextNames. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает Contexts.GenerateKeyArray(OutContextNames)
```

<a id="sym-544002"></a>

## USocialDebugTools::FInstanceContext::FInstanceContext

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 72 · function

```
USocialDebugTools::FInstanceContext::FInstanceContext(const FString & InstanceName,USocialDebugTools & SocialDebugTools)
```

AST · строки 72–76

```
73 Инициализирует — : Name(InstanceName) , OnlineSub(nullptr) , Owner(SocialDebugTools)
76 Пустое тело функции.
```

<a id="sym-544003"></a>

## USocialDebugTools::FInstanceContext::Init

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 78 · prototype

```
void USocialDebugTools::FInstanceContext::Init()
```

[Разбор связанной реализации](symbols-0543.md#sym-542949)

<a id="sym-544004"></a>

## USocialDebugTools::FInstanceContext::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 79 · prototype

```
void USocialDebugTools::FInstanceContext::Shutdown()
```

[Разбор связанной реализации](symbols-0543.md#sym-542950)

<a id="sym-544005"></a>

## USocialDebugTools::FInstanceContext::GetOSS

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 80 · function

```
IOnlineSubsystem * USocialDebugTools::FInstanceContext::GetOSS() const
```

AST · строки 80–80

```
80 Возвращает OnlineSub
```

<a id="sym-544006"></a>

## USocialDebugTools::FInstanceContext::GetPartyMemberData

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 81 · function

```
FOnlinePartyDataPtr USocialDebugTools::FInstanceContext::GetPartyMemberData() const
```

AST · строки 81–81

```
81 Возвращает PartyMemberData
```

<a id="sym-544007"></a>

## USocialDebugTools::FInstanceContext::GetLocalUserId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 82 · prototype

```
FUniqueNetIdPtr USocialDebugTools::FInstanceContext::GetLocalUserId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542951)

<a id="sym-544008"></a>

## USocialDebugTools::FInstanceContext::ModifyPartyField

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 83 · prototype

```
void USocialDebugTools::FInstanceContext::ModifyPartyField(const FString & FieldName,const class FVariantData & FieldValue)
```

[Разбор связанной реализации](symbols-0543.md#sym-542952)

<a id="sym-544009"></a>

## USocialDebugTools::FInstanceContext::SetJIPRequest

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 85 · prototype

```
bool USocialDebugTools::FInstanceContext::SetJIPRequest(const FPartyMemberJoinInProgressRequest & InRequest)
```

[Разбор связанной реализации](symbols-0543.md#sym-542953)

<a id="sym-544010"></a>

## USocialDebugTools::GetContext

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 102 · prototype

```
UE_API FInstanceContext & USocialDebugTools::GetContext(const FString & Instance)
```

[Разбор связанной реализации](symbols-0543.md#sym-542938)

<a id="sym-544011"></a>

## USocialDebugTools::GetContextForUser

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 103 · prototype

```
UE_API FInstanceContext * USocialDebugTools::GetContextForUser(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542939)

<a id="sym-544012"></a>

## USocialDebugTools::PrintExecCommands

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 106 · prototype

```
UE_API void USocialDebugTools::PrintExecCommands() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542914)

<a id="sym-544013"></a>

## USocialDebugTools::RunCommand

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 107 · prototype

```
UE_API bool USocialDebugTools::RunCommand(const TCHAR * Cmd,const TArray<FString> & TargetInstances)
```

[Разбор связанной реализации](symbols-0543.md#sym-542940)

<a id="sym-544014"></a>

## USocialDebugTools::NotifyContextInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 108 · function

```
void USocialDebugTools::NotifyContextInitialized(const FInstanceContext & Context)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-544015"></a>

## USocialDebugTools::GetDefaultPartyJoinInfo

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 116 · prototype

```
UE_API IOnlinePartyJoinInfoConstPtr USocialDebugTools::GetDefaultPartyJoinInfo() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542937)

<a id="sym-544016"></a>

## USocialDebugTools::GetDefaultOSS

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 117 · prototype

```
UE_API IOnlineSubsystem * USocialDebugTools::GetDefaultOSS() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542935)

<a id="sym-544017"></a>

## USocialDebugTools::PrintExecUsage

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 118 · prototype

```
UE_API void USocialDebugTools::PrintExecUsage() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542913)

<a id="sym-544018"></a>

## USocialDebugTools::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 121 · prototype

```
UE_API void USocialDebugTools::HandleFriendInviteReceived(const FUniqueNetId & LocalUserId,const FUniqueNetId & FriendId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542954)

Комментарий исходника

```
OSS callback handlers
```

<a id="sym-544019"></a>

## USocialDebugTools::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 122 · prototype

```
UE_API void USocialDebugTools::HandlePartyInviteReceived(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invitation)
```

[Разбор связанной реализации](symbols-0543.md#sym-542955)

<a id="sym-544020"></a>

## USocialDebugTools::HandlePartyJoinRequestReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialDebugTools.h, строка 123 · prototype

```
UE_API void USocialDebugTools::HandlePartyJoinRequestReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

[Разбор связанной реализации](symbols-0543.md#sym-542957)

<a id="sym-544021"></a>

## USocialManager::Exec

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 44 · prototype

```
UE_API bool USocialManager::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-0544.md#sym-543034)

<a id="sym-544022"></a>

## USocialManager::IsSocialSubsystemEnabled

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 47 · prototype

```
UE_API bool USocialManager::IsSocialSubsystemEnabled(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542960)

<a id="sym-544023"></a>

## USocialManager::GetSocialOssName

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 48 · prototype

```
UE_API FName USocialManager::GetSocialOssName(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542961)

<a id="sym-544024"></a>

## USocialManager::GetSocialOssPlatformName

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 49 · prototype

```
UE_API FText USocialManager::GetSocialOssPlatformName(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542962)

<a id="sym-544025"></a>

## USocialManager::GetSocialOss

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 50 · prototype

```
UE_API IOnlineSubsystem * USocialManager::GetSocialOss(UWorld * World,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542963)

<a id="sym-544026"></a>

## USocialManager::GetLocalUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 51 · prototype

```
UE_API FUserPlatform USocialManager::GetLocalUserPlatform()
```

[Разбор связанной реализации](symbols-0543.md#sym-542964)

<a id="sym-544027"></a>

## USocialManager::GetDefaultSubsystems

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 52 · function

```
const TArray<ESocialSubsystem> & USocialManager::GetDefaultSubsystems()
```

Границы Ctags · строки 52–52

```
52 Возвращает DefaultSubsystems
```

<a id="sym-544028"></a>

## USocialManager::GetRegisteredInteractions

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 53 · function

```
const TArray<FSocialInteractionHandle> & USocialManager::GetRegisteredInteractions()
```

Границы Ctags · строки 53–53

```
53 Возвращает RegisteredInteractions
```

<a id="sym-544029"></a>

## USocialManager::USocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 55 · prototype

```
UE_API USocialManager::USocialManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542965)

<a id="sym-544030"></a>

## USocialManager::AddReferencedObjects

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 56 · prototype

```
UE_API void USocialManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0543.md#sym-542966)

<a id="sym-544031"></a>

## USocialManager::ShouldReadPresenceFromOnlineServices

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 58 · prototype

```
UE_API bool USocialManager::ShouldReadPresenceFromOnlineServices()
```

[Разбор связанной реализации](symbols-0543.md#sym-542984)

<a id="sym-544032"></a>

## USocialManager::GetPresenceFrameworkInstance

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 59 · prototype

```
UE_API FName USocialManager::GetPresenceFrameworkInstance()
```

[Разбор связанной реализации](symbols-0543.md#sym-542985)

<a id="sym-544033"></a>

## USocialManager::GetPresenceFrameworkAdapterInstance

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 60 · prototype

```
UE_API FName USocialManager::GetPresenceFrameworkAdapterInstance()
```

[Разбор связанной реализации](symbols-0543.md#sym-542986)

<a id="sym-544034"></a>

## USocialManager::InitSocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 63 · prototype

```
UE_API void USocialManager::InitSocialManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542967)

Комментарий исходника

```
Initializes the manager - call this right after creating the manager object during GameInstance initialization.
```

<a id="sym-544035"></a>

## USocialManager::ShutdownSocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 64 · prototype

```
UE_API void USocialManager::ShutdownSocialManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542968)

<a id="sym-544036"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 66 · prototype

```
UE_API USocialToolkit & USocialManager::GetSocialToolkit(const ULocalPlayer & LocalPlayer) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542970)

<a id="sym-544037"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 67 · prototype

```
UE_API USocialToolkit * USocialManager::GetSocialToolkit(int32 LocalPlayerNum) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542971)

<a id="sym-544038"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 68 · prototype

```
UE_API USocialToolkit * USocialManager::GetSocialToolkit(FUniqueNetIdRepl LocalUserId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542972)

<a id="sym-544039"></a>

## USocialManager::GetFirstLocalUserToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 69 · prototype

```
UE_API USocialToolkit * USocialManager::GetFirstLocalUserToolkit() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542974)

<a id="sym-544040"></a>

## USocialManager::GetFirstLocalUserId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 70 · prototype

```
UE_API FUniqueNetIdRepl USocialManager::GetFirstLocalUserId(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542975)

<a id="sym-544041"></a>

## USocialManager::IsLocalUser

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 71 · prototype

```
UE_API bool USocialManager::IsLocalUser(const FUniqueNetIdRepl & LocalUserId,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542976)

<a id="sym-544042"></a>

## USocialManager::GetFirstLocalUserNum

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 72 · prototype

```
UE_API int32 USocialManager::GetFirstLocalUserNum() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542977)

<a id="sym-544043"></a>

## USocialManager::GetDebugTools

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 73 · prototype

```
UE_API USocialDebugTools * USocialManager::GetDebugTools() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543035)

<a id="sym-544044"></a>

## USocialManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 75 · function

```
USocialManager::DECLARE_EVENT_OneParam(USocialManager,FOnSocialToolkitCreated,USocialToolkit &)
```

Границы Ctags · строки 75–76

```
76 Возвращает OnSocialToolkitCreatedEvent
```

<a id="sym-544045"></a>

## USocialManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 77 · function

```
USocialManager::DECLARE_EVENT_OneParam(USocialManager,FOnSocialToolkitDestroyed,USocialToolkit &)
```

Границы Ctags · строки 77–79

```
79 Возвращает OnSocialToolkitDestroyedEvent
```

<a id="sym-544046"></a>

## USocialManager::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 81 · prototype

```
USocialManager::DECLARE_EVENT_OneParam(USocialManager,FOnPartyMembershipChanged,USocialParty &)
```

Явное объявление · строки 81–81

```
Объявляет событие. Аргументы объявления — (USocialManager,FOnPartyMembershipChanged,USocialParty &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544047"></a>

## USocialManager::OnPartyJoined

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 82 · function

```
FOnPartyMembershipChanged & USocialManager::OnPartyJoined() const
```

Границы Ctags · строки 82–82

```
82 Возвращает OnPartyJoinedEvent
```

<a id="sym-544048"></a>

## USocialManager::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 84 · prototype

```
USocialManager::DECLARE_DELEGATE_OneParam(FOnCreatePartyAttemptComplete,ECreatePartyCompletionResult)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreatePartyAttemptComplete,ECreatePartyCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544049"></a>

## USocialManager::CreateParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 85 · prototype

```
UE_API void USocialManager::CreateParty(const FOnlinePartyTypeId & PartyTypeId,const FPartyConfiguration & PartyConfig,const FOnCreatePartyAttemptComplete & OnCreatePartyComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542978)

<a id="sym-544050"></a>

## USocialManager::CreatePersistentParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 86 · prototype

```
UE_API void USocialManager::CreatePersistentParty(const FOnCreatePartyAttemptComplete & OnCreatePartyComplete=FOnCreatePartyAttemptComplete ())
```

[Разбор связанной реализации](symbols-0543.md#sym-542979)

<a id="sym-544051"></a>

## USocialManager::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 89 · prototype

```
USocialManager::DECLARE_DELEGATE_OneParam(FOnRestorePartyStateFromPartySystemComplete,bool)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRestorePartyStateFromPartySystemComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544052"></a>

## USocialManager::IsPartyJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 92 · prototype

```
UE_API bool USocialManager::IsPartyJoinInProgress(const FOnlinePartyTypeId & TypeId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542992)

<a id="sym-544053"></a>

## USocialManager::IsPersistentPartyJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 93 · prototype

```
UE_API bool USocialManager::IsPersistentPartyJoinInProgress() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542993)

<a id="sym-544054"></a>

## USocialManager::GetPersistentParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 96 · function

```
PartyT * USocialManager::GetPersistentParty() const
```

AST · строки 96–99

```
98 Возвращает Cast<PartyT>(GetPersistentPartyInternal())
```

<a id="sym-544055"></a>

## USocialManager::GetParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 102 · function

```
PartyT * USocialManager::GetParty(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 102–105

```
104 Возвращает Cast<PartyT>(GetPartyInternal(PartyTypeId))
```

<a id="sym-544056"></a>

## USocialManager::GetParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 108 · function

```
PartyT * USocialManager::GetParty(const FOnlinePartyId & PartyId) const
```

AST · строки 108–111

```
110 Возвращает Cast<PartyT>(GetPartyInternal(PartyId))
```

<a id="sym-544057"></a>

## USocialManager::IsConnectedToPartyService

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 113 · prototype

```
UE_API bool USocialManager::IsConnectedToPartyService() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543027)

<a id="sym-544058"></a>

## USocialManager::HandlePartyDisconnected

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 115 · prototype

```
UE_API void USocialManager::HandlePartyDisconnected(USocialParty * LeavingParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543028)

<a id="sym-544059"></a>

## USocialManager::RegisterSecondaryPlayer

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 122 · prototype

```
UE_API void USocialManager::RegisterSecondaryPlayer(int32 LocalPlayerNum,const FOnJoinPartyComplete & Delegate=FOnJoinPartyComplete ())
```

[Разбор связанной реализации](symbols-0544.md#sym-543003)

Комментарий исходника

```
Makes an attempt for the target local player to join the primary local player's party
@param LocalPlayerNum - ControllerId of the Secondary player that wants to join the party
@param Delegate - Delegate run when the join process is finished
```

<a id="sym-544060"></a>

## USocialManager::NotifyPartyInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 124 · prototype

```
UE_API void USocialManager::NotifyPartyInitialized(USocialParty & Party)
```

[Разбор связанной реализации](symbols-0543.md#sym-542991)

<a id="sym-544061"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 127 · prototype

```
UE_API FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542983)

<a id="sym-544062"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 129 · prototype

```
UE_API FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,bool bCheckPlatformSession) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542987)

<a id="sym-544063"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 139 · prototype

```
UE_API FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,const FValidateJoinTargetOptions & ValidateOptions) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542988)

Комментарий исходника

```
Validates that the target user has valid join info for us to use and that we can join any party of the given type
```

<a id="sym-544064"></a>

## USocialManager::CanAcceptInvitationsFromAwayUsers

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 141 · prototype

```
UE_API bool USocialManager::CanAcceptInvitationsFromAwayUsers() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542989)

Комментарий исходника

```
@return true if we can join an away user that has sent us an invitation
```

<a id="sym-544065"></a>

## USocialManager::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 144 · prototype

```
USocialManager::DECLARE_DELEGATE_OneParam(FOnJoinPartyAttemptComplete,const FJoinPartyResult &)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnJoinPartyAttemptComplete,const FJoinPartyResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544066"></a>

## USocialManager::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 145 · prototype

```
UE_API void USocialManager::JoinParty(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,const FOnJoinPartyAttemptComplete & OnJoinPartyComplete,const FName & JoinMethod)
```

[Разбор связанной реализации](symbols-0543.md#sym-542990)

<a id="sym-544067"></a>

## USocialManager::FJoinPartyAttempt::FJoinPartyAttempt

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 150 · prototype

```
UE_API USocialManager::FJoinPartyAttempt::FJoinPartyAttempt(const USocialUser * InTargetUser,const FOnlinePartyTypeId & InPartyTypeId,const FName & InJoinMethod,const FOnJoinPartyAttemptComplete & InOnJoinComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542958)

<a id="sym-544068"></a>

## USocialManager::FJoinPartyAttempt::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 152 · prototype

```
UE_API FString USocialManager::FJoinPartyAttempt::ToDebugString() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542959)

<a id="sym-544069"></a>

## USocialManager::RegisterSocialInteractions

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 176 · prototype

```
UE_API void USocialManager::RegisterSocialInteractions()
```

[Разбор связанной реализации](symbols-0543.md#sym-542981)

<a id="sym-544070"></a>

## USocialManager::ValidateJoinAttempt

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 179 · prototype

```
UE_API FJoinPartyResult USocialManager::ValidateJoinAttempt(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542982)

Комментарий исходника

```
Validate that we are clear to try joining a party of the given type. If not, gives the reason why.
```

<a id="sym-544071"></a>

## USocialManager::FillOutJoinRequestData

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 185 · prototype

```
UE_API void USocialManager::FillOutJoinRequestData(const FOnlinePartyId & TargetParty,FOnlinePartyData & OutJoinRequestData) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542994)

Комментарий исходника

```
Gives child classes a chance to append any additional data to a join request that's about to be sent to another party.
This is where you'll add game-specific information that can affect whether you are eligible for the target party.
```

<a id="sym-544072"></a>

## USocialManager::GetPartyClassForType

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 187 · prototype

```
UE_API TSubclassOf<USocialParty> USocialManager::GetPartyClassForType(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542995)

<a id="sym-544073"></a>

## USocialManager::OnJoinPartyAttemptCompleteInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 192 · prototype

```
UE_API void USocialManager::OnJoinPartyAttemptCompleteInternal(const FJoinPartyAttempt & JoinAttemptInfo,const FJoinPartyResult & Result)
```

[Разбор связанной реализации](symbols-0543.md#sym-542996)

<a id="sym-544074"></a>

## USocialManager::OnPartyLeftInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 193 · function

```
void USocialManager::OnPartyLeftInternal(USocialParty & LeftParty,EMemberExitedReason Reason)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-544075"></a>

## USocialManager::OnToolkitCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 194 · prototype

```
UE_API void USocialManager::OnToolkitCreatedInternal(USocialToolkit & NewToolkit)
```

[Разбор связанной реализации](symbols-0543.md#sym-542997)

<a id="sym-544076"></a>

## USocialManager::CanCreateNewPartyObjects

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 196 · prototype

```
UE_API bool USocialManager::CanCreateNewPartyObjects() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542998)

<a id="sym-544077"></a>

## USocialManager::GetCrossplayPreference

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 199 · prototype

```
UE_API ECrossplayPreference USocialManager::GetCrossplayPreference() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542999)

Комментарий исходника

```
Up to the game to decide whether it wants to allow crossplay (generally based on a user setting of some kind)
```

<a id="sym-544078"></a>

## USocialManager::RegisterInteraction

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 202 · function

```
void USocialManager::RegisterInteraction()
```

AST · строки 202–205

```
204 Вызывает RegisteredInteractions.Add(InteractionT::GetHandle())
```

<a id="sym-544079"></a>

## USocialManager::RefreshCanCreatePartyObjects

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 207 · prototype

```
UE_API void USocialManager::RefreshCanCreatePartyObjects()
```

[Разбор связанной реализации](symbols-0543.md#sym-543000)

<a id="sym-544080"></a>

## USocialManager::GetPersistentPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 209 · prototype

```
UE_API USocialParty * USocialManager::GetPersistentPartyInternal(bool bEvenIfLeaving=false) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543008)

<a id="sym-544081"></a>

## USocialManager::GetJoinAttemptInProgress

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 212 · prototype

```
UE_API const FJoinPartyAttempt * USocialManager::GetJoinAttemptInProgress(const FOnlinePartyTypeId & PartyTypeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-544082"></a>

## USocialManager::GetJoinInfoFromSession

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 215 · prototype

```
UE_API TSharedPtr<const IOnlinePartyJoinInfo> USocialManager::GetJoinInfoFromSession(const FOnlineSessionSearchResult & PlatformSession)
```

[Разбор связанной реализации](symbols-0544.md#sym-543013)

<a id="sym-544083"></a>

## USocialManager::FinishJoinPartyAttempt

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 216 · prototype

```
UE_API void USocialManager::FinishJoinPartyAttempt(FJoinPartyAttempt & JoinAttemptToDestroy,const FJoinPartyResult & JoinResult)
```

[Разбор связанной реализации](symbols-0544.md#sym-543007)

<a id="sym-544084"></a>

## USocialManager::GetSocialDebugToolsClass

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 218 · prototype

```
UE_API TSubclassOf<USocialDebugTools> USocialManager::GetSocialDebugToolsClass() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542973)

<a id="sym-544085"></a>

## USocialManager::QueryPartyJoinabilityInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 228 · prototype

```
UE_API void USocialManager::QueryPartyJoinabilityInternal(FJoinPartyAttempt & JoinAttempt)
```

[Разбор связанной реализации](symbols-0544.md#sym-543005)

<a id="sym-544086"></a>

## USocialManager::GetPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 230 · prototype

```
UE_API USocialParty * USocialManager::GetPartyInternal(const FOnlinePartyTypeId & PartyTypeId,bool bIncludeLeavingParties=false) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543011)

<a id="sym-544087"></a>

## USocialManager::HandleWorldEstablished

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 232 · prototype

```
UE_API void USocialManager::HandleWorldEstablished(UWorld * World)
```

[Разбор связанной реализации](symbols-0544.md#sym-543016)

<a id="sym-544088"></a>

## USocialManager::GetGameInstance

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 234 · prototype

```
UE_API UGameInstance & USocialManager::GetGameInstance() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543001)

<a id="sym-544089"></a>

## USocialManager::CreateSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 235 · prototype

```
UE_API USocialToolkit & USocialManager::CreateSocialToolkit(ULocalPlayer & OwningLocalPlayer,int32 LocalPlayerIndex)
```

[Разбор связанной реализации](symbols-0544.md#sym-543002)

<a id="sym-544090"></a>

## USocialManager::JoinPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 237 · prototype

```
UE_API void USocialManager::JoinPartyInternal(FJoinPartyAttempt & JoinAttempt)
```

[Разбор связанной реализации](symbols-0544.md#sym-543006)

<a id="sym-544091"></a>

## USocialManager::EstablishNewParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 239 · prototype

```
UE_API USocialParty * USocialManager::EstablishNewParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FOnlinePartyTypeId & PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543010)

<a id="sym-544092"></a>

## USocialManager::GetPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 241 · prototype

```
UE_API USocialParty * USocialManager::GetPartyInternal(const FOnlinePartyId & PartyId,bool bIncludeLeavingParties=false) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543012)

<a id="sym-544093"></a>

## USocialManager::OnCreatePersistentPartyCompleteInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 243 · prototype

```
UE_API void USocialManager::OnCreatePersistentPartyCompleteInternal(ECreatePartyCompletionResult Result,FOnCreatePartyAttemptComplete OnCreatePartyComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542980)

<a id="sym-544094"></a>

## USocialManager::HandleGameViewportInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 247 · prototype

```
UE_API void USocialManager::HandleGameViewportInitialized()
```

[Разбор связанной реализации](symbols-0544.md#sym-543014)

<a id="sym-544095"></a>

## USocialManager::HandlePreClientTravel

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 248 · prototype

```
UE_API void USocialManager::HandlePreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

[Разбор связанной реализации](symbols-0544.md#sym-543015)

<a id="sym-544096"></a>

## USocialManager::HandleLocalPlayerAdded

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 249 · prototype

```
UE_API void USocialManager::HandleLocalPlayerAdded(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0544.md#sym-543017)

<a id="sym-544097"></a>

## USocialManager::HandleLocalPlayerRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 250 · prototype

```
UE_API void USocialManager::HandleLocalPlayerRemoved(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0544.md#sym-543018)

<a id="sym-544098"></a>

## USocialManager::HandleToolkitReset

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 251 · prototype

```
UE_API void USocialManager::HandleToolkitReset(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0544.md#sym-543019)

<a id="sym-544099"></a>

## USocialManager::OnRestorePartiesComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 253 · prototype

```
UE_API void USocialManager::OnRestorePartiesComplete(const FUniqueNetId & LocalUserId,const FOnlineError & Result,const FOnRestorePartyStateFromPartySystemComplete OnRestoreComplete)
```

[Разбор связанной реализации](symbols-0544.md#sym-543021)

<a id="sym-544100"></a>

## USocialManager::HandleCreatePartyComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 254 · prototype

```
UE_API void USocialManager::HandleCreatePartyComplete(const FUniqueNetId & LocalUserId,const TSharedPtr<const FOnlinePartyId> & PartyId,ECreatePartyCompletionResult Result,FOnlinePartyTypeId PartyTypeId,FOnCreatePartyAttemptComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0544.md#sym-543023)

<a id="sym-544101"></a>

## USocialManager::HandleJoinPartyComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 255 · prototype

```
UE_API void USocialManager::HandleJoinPartyComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EJoinPartyCompletionResult Result,int32 NotApprovedReasonCode,FOnlinePartyTypeId PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543024)

<a id="sym-544102"></a>

## USocialManager::HandlePersistentPartyStateChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 257 · prototype

```
UE_API void USocialManager::HandlePersistentPartyStateChanged(EPartyState NewState,EPartyState PreviousState,USocialParty * PersistentParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543025)

<a id="sym-544103"></a>

## USocialManager::HandleLeavePartyForJoinComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 258 · prototype

```
UE_API void USocialManager::HandleLeavePartyForJoinComplete(ELeavePartyCompletionResult LeaveResult,USocialParty * LeftParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543026)

<a id="sym-544104"></a>

## USocialManager::HandlePartyLeaveBegin

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 259 · prototype

```
UE_API void USocialManager::HandlePartyLeaveBegin(EMemberExitedReason Reason,USocialParty * LeavingParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543029)

<a id="sym-544105"></a>

## USocialManager::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 260 · prototype

```
UE_API void USocialManager::HandlePartyLeft(EMemberExitedReason Reason,USocialParty * LeftParty)
```

[Разбор связанной реализации](symbols-0544.md#sym-543030)

<a id="sym-544106"></a>

## USocialManager::HandleLeavePartyForMissingJoinAttempt

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 262 · prototype

```
UE_API void USocialManager::HandleLeavePartyForMissingJoinAttempt(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnlinePartyTypeId PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543031)

<a id="sym-544107"></a>

## USocialManager::HandleFillPartyJoinRequestData

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 264 · prototype

```
UE_API void USocialManager::HandleFillPartyJoinRequestData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,FOnlinePartyData & PartyData)
```

[Разбор связанной реализации](symbols-0544.md#sym-543032)

<a id="sym-544108"></a>

## USocialManager::HandleFindSessionForJoinComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 265 · prototype

```
UE_API void USocialManager::HandleFindSessionForJoinComplete(bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,FOnlinePartyTypeId PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543033)

<a id="sym-544109"></a>

## USocialManager::HandleQueryJoinabilityComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialManager.h, строка 268 · prototype

```
UE_API void USocialManager::HandleQueryJoinabilityComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FQueryPartyJoinabilityResult & Result,FOnlinePartyTypeId PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543022)

<a id="sym-544110"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 7 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnQueryCompleted,FName,const TSharedRef<class FSocialQueryBase> &)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryCompleted,FName,const TSharedRef<class FSocialQueryBase> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-544111"></a>

## FSocialQueryBase::~FSocialQueryBase

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 12 · prototype

```
FSocialQueryBase::~FSocialQueryBase()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544112"></a>

## FSocialQueryBase::ExecuteQuery

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 13 · prototype

```
void FSocialQueryBase::ExecuteQuery()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544113"></a>

## FSocialQueryBase::HasExecuted

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 15 · function

```
bool FSocialQueryBase::HasExecuted() const
```

AST · строки 15–15

```
15 Возвращает bHasExecuted
```

<a id="sym-544114"></a>

## FSocialQueryBase::GetSubsystemType

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 16 · function

```
ESocialSubsystem FSocialQueryBase::GetSubsystemType() const
```

AST · строки 16–16

```
16 Возвращает SubsystemType
```

<a id="sym-544115"></a>

## FSocialQueryBase::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 17 · function

```
const USocialToolkit * FSocialQueryBase::GetOwningToolkit() const
```

Возвращает результат Toolkit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает Toolkit.Get()
```

<a id="sym-544116"></a>

## TSocialQuery::GetQueryId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 35 · prototype

```
FName TSocialQuery::GetQueryId()
```

Комментарий исходника

```
All subclasses of TSocialQuery must implement this static method
Intentionally not implemented here to catch errors at compile time
```

<a id="sym-544117"></a>

## TSocialQuery::AddUserId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 37 · function

```
void TSocialQuery::AddUserId(const QueryUserIdT & UserId,const FOnQueryComplete & QueryCompleteHandler)
```

Передаёт управление CompletionCallbacksByUserId.Add с аргументами UserId, QueryCompleteHandler. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает CompletionCallbacksByUserId.Add(UserId, QueryCompleteHandler)
```

<a id="sym-544118"></a>

## TSocialQuery::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 43 · function

```
bool TSocialQuery::operator ==(const TSharedRef<OtherQueryT> & OtherQuery) const
```

AST · строки 43–48

```
45 Возвращает TIsDerivedFrom<OtherQueryT, TSocialQuery>::IsDerived && OtherQuery->Subsystem == SubsystemType && OtherQuery->Toolkit == Toolkit
```

<a id="sym-544119"></a>

## TSocialQuery::TSocialQuery

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 52 · function

```
TSocialQuery::TSocialQuery()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-544120"></a>

## TSocialQuery::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 53 · function

```
void TSocialQuery::Initialize(const USocialToolkit & InToolkit,ESocialSubsystem InSubsystemType,const FOnQueryCompleted & InOnQueryCompleted)
```

AST · строки 53–58

```
55 Записывает в Toolkit значение &InToolkit
56 Записывает в SubsystemType значение InSubsystemType
57 Записывает в OnQueryCompleted значение InOnQueryCompleted
```

<a id="sym-544121"></a>

## TSocialQuery::GetOSS

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 60 · function

```
IOnlineSubsystem * TSocialQuery::GetOSS() const
```

AST · строки 60–63

```
62 Возвращает Toolkit.IsValid() ? Toolkit->GetSocialOss(SubsystemType) : nullptr
```

<a id="sym-544122"></a>

## FSocialQueryManager::GetQuery

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 73 · function

```
TSharedRef<SocialQueryT> FSocialQueryManager::GetQuery(const USocialToolkit & Toolkit,ESocialSubsystem SubsystemType)
```

AST · строки 73–76

```
75 Возвращает Get().GetQueryInternal<SocialQueryT>(Toolkit, SubsystemType)
```

<a id="sym-544123"></a>

## FSocialQueryManager::AddUserId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 79 · function

```
void FSocialQueryManager::AddUserId(const USocialToolkit & Toolkit,ESocialSubsystem InSubsystem,const typename SocialQueryT::FQueryId & InQueryId,const typename SocialQueryT::FOnQueryComplete & OnQueryCompleteHandler)
```

AST · строки 79–85

```
84 Вызывает Get().GetQueryInternal<SocialQueryT>(Toolkit, InSubsystem)->AddUserId(InQueryId, OnQueryCompleteHandler)
```

<a id="sym-544124"></a>

## FSocialQueryManager::HandleExecuteQueries

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 87 · function

```
bool FSocialQueryManager::HandleExecuteQueries(float)
```

AST · строки 87–109

```
89 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSocialQueryManager_HandleExecuteQueries)
91 Объявляет — TArray<TArray<TSharedRef<FSocialQueryBase>>> AllQueries;
92 Вызывает CurrentQueriesById.GenerateValueArray(AllQueries)
94 Перебор — for (const TArray<TSharedRef<FSocialQueryBase>>& Queries : AllQueries)
96   Перебор — for (const TSharedRef<FSocialQueryBase>& Query : Queries)
98     Если (!Query->HasExecuted())
100       Вызывает Query->ExecuteQuery()
105 Вызывает TickExecuteHandle.Reset()
108 Возвращает false
```

<a id="sym-544125"></a>

## FSocialQueryManager::FSocialQueryManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 112 · function

```
FSocialQueryManager::FSocialQueryManager()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-544126"></a>

## FSocialQueryManager::Get

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 114 · function

```
FSocialQueryManager & FSocialQueryManager::Get()
```

Границы Ctags · строки 114–118

```
116 Объявляет — static FSocialQueryManager SingletonInstance;
117 Возвращает SingletonInstance
```

<a id="sym-544127"></a>

## FSocialQueryManager::GetQueryInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 121 · function

```
TSharedRef<SocialQueryT> FSocialQueryManager::GetQueryInternal(const USocialToolkit & Toolkit,ESocialSubsystem SubsystemType)
```

AST · строки 121–150

```
123 Объявляет — const FName QueryId = SocialQueryT::GetQueryId();
125 Объявляет — TArray<TSharedRef<FSocialQueryBase>>& Queries = CurrentQueriesById.FindOrAdd(QueryId);
126 Перебор — for (const TSharedRef<FSocialQueryBase>& Query : Queries)
128   Если (Query->GetSubsystemType() == SubsystemType && Query->GetOwningToolkit() == &Toolkit && !Query->HasExecuted())
130     Возвращает StaticCastSharedRef<SocialQueryT>(Query)
135 Объявляет — TSharedRef<SocialQueryT> NewQuery = MakeShareable(new SocialQueryT);
136 Вызывает NewQuery->Initialize(Toolkit, SubsystemType, FOnQueryCompleted::CreateRaw(this, &FSocialQueryManager::HandleQueryComplete))
137 Вызывает Queries.Add(NewQuery)
139 Объявляет — float UserInfoQueryAggregationTime = 0.0f;
141 Вызывает GConfig->GetFloat(TEXT("Social"), TEXT("UserInfoQueryAggregationTime"), UserInfoQueryAggregationTime, GGameIni)
144 Если (!TickExecuteHandle.IsValid())
146   Записывает в TickExecuteHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FSocialQueryManager::HandleExecuteQueries), UserInfoQueryAggregationTime)
149 Возвращает NewQuery
```

<a id="sym-544128"></a>

## FSocialQueryManager::HandleQueryComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialQuery.h, строка 152 · function

```
void FSocialQueryManager::HandleQueryComplete(FName QueryId,const TSharedRef<FSocialQueryBase> & Query)
```

AST · строки 152–158

```
154 Если (TArray<TSharedRef<FSocialQueryBase>>* Queries = CurrentQueriesById.Find(QueryId))
156   Вызывает Queries->Remove(Query)
```

<a id="sym-544129"></a>

## FSocialPlatformDescription::FSocialPlatformDescription

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 17 · function

```
FSocialPlatformDescription::FSocialPlatformDescription()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-544130"></a>

## USocialSettings::USocialSettings

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 57 · prototype

```
UE_API USocialSettings::USocialSettings()
```

[Разбор связанной реализации](symbols-0544.md#sym-543036)

<a id="sym-544131"></a>

## USocialSettings::GetUniqueIdEnvironmentPrefix

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 59 · prototype

```
UE_API FString USocialSettings::GetUniqueIdEnvironmentPrefix(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543037)

<a id="sym-544132"></a>

## USocialSettings::GetDefaultMaxPartySize

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 60 · prototype

```
UE_API int32 USocialSettings::GetDefaultMaxPartySize()
```

[Разбор связанной реализации](symbols-0544.md#sym-543043)

<a id="sym-544133"></a>

## USocialSettings::ShouldPreferPlatformInvites

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 61 · prototype

```
UE_API bool USocialSettings::ShouldPreferPlatformInvites()
```

[Разбор связанной реализации](symbols-0544.md#sym-543038)

<a id="sym-544134"></a>

## USocialSettings::MustSendPrimaryInvites

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 62 · prototype

```
UE_API bool USocialSettings::MustSendPrimaryInvites()
```

[Разбор связанной реализации](symbols-0544.md#sym-543039)

<a id="sym-544135"></a>

## USocialSettings::MustAlwaysSendPlatformSessionInvites

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 63 · prototype

```
UE_API bool USocialSettings::MustAlwaysSendPlatformSessionInvites()
```

[Разбор связанной реализации](symbols-0544.md#sym-543040)

<a id="sym-544136"></a>

## USocialSettings::ShouldLeavePartyOnDisconnect

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 64 · prototype

```
UE_API bool USocialSettings::ShouldLeavePartyOnDisconnect()
```

[Разбор связанной реализации](symbols-0544.md#sym-543041)

<a id="sym-544137"></a>

## USocialSettings::ShouldSetDesiredPrivacyOnLocalPlayerBecomesLeader

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 65 · prototype

```
UE_API bool USocialSettings::ShouldSetDesiredPrivacyOnLocalPlayerBecomesLeader()
```

[Разбор связанной реализации](symbols-0544.md#sym-543042)

<a id="sym-544138"></a>

## USocialSettings::GetUserListAutoUpdateRate

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 66 · prototype

```
UE_API float USocialSettings::GetUserListAutoUpdateRate()
```

[Разбор связанной реализации](symbols-0544.md#sym-543044)

<a id="sym-544139"></a>

## USocialSettings::GetMinNicknameLength

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 67 · prototype

```
UE_API int32 USocialSettings::GetMinNicknameLength()
```

[Разбор связанной реализации](symbols-0544.md#sym-543045)

<a id="sym-544140"></a>

## USocialSettings::GetMaxNicknameLength

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 68 · prototype

```
UE_API int32 USocialSettings::GetMaxNicknameLength()
```

[Разбор связанной реализации](symbols-0544.md#sym-543046)

<a id="sym-544141"></a>

## USocialSettings::GetSocialPlatformDescriptions

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 69 · prototype

```
UE_API const TArray<FSocialPlatformDescription> & USocialSettings::GetSocialPlatformDescriptions()
```

[Разбор связанной реализации](symbols-0544.md#sym-543047)

<a id="sym-544142"></a>

## USocialSettings::IsSonyOSS

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 72 · prototype

```
UE_API bool USocialSettings::IsSonyOSS(const FName & OSSName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543050)

Комментарий исходника

```
Checks if current OnlineSubsystem name is Sony specific
```

<a id="sym-544143"></a>

## USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem

Plugins/Online/OnlineFramework/Source/Party/Public/SocialSettings.h, строка 79 · prototype

```
UE_API const FSocialPlatformDescription * USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(const FName & OnlineSubsystemName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543048)

Комментарий исходника

```
Get a platform description (from GetSocialPlatformDescriptions) for a specific OnlineSubsystem.
@param OnlineSubsystemName the online subsystem name to search for
@return the social platform description for that online subsystem. May return null if it is not found.
```

<a id="sym-544144"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FUserDependentAction,USocialUser &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FUserDependentAction,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544145"></a>

## USocialToolkit::GetToolkitForPlayer

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 59 · function

```
ToolkitT * USocialToolkit::GetToolkitForPlayer(const ULocalPlayer * LocalPlayer)
```

AST · строки 59–63

```
61 Операция — static_assert(TIsDerivedFrom<ToolkitT, USocialToolkit>::IsDerived, "GetToolkitForPlayer only supports getting USocialToolkit type objects");
62 Возвращает Cast<ToolkitT>(GetToolkitForPlayerInternal(LocalPlayer))
```

<a id="sym-544146"></a>

## USocialToolkit::USocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 65 · prototype

```
UE_API USocialToolkit::USocialToolkit()
```

[Разбор связанной реализации](symbols-0544.md#sym-543061)

<a id="sym-544147"></a>

## USocialToolkit::InitializeToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 67 · prototype

```
UE_API void USocialToolkit::InitializeToolkit(ULocalPlayer & InOwningLocalPlayer)
```

[Разбор связанной реализации](symbols-0544.md#sym-543062)

<a id="sym-544148"></a>

## USocialToolkit::IsOwnerLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 68 · prototype

```
UE_API bool USocialToolkit::IsOwnerLoggedIn() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543063)

<a id="sym-544149"></a>

## USocialToolkit::GetChatManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 70 · prototype

```
UE_API USocialChatManager & USocialToolkit::GetChatManager() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543064)

<a id="sym-544150"></a>

## USocialToolkit::GetSocialOss

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 72 · prototype

```
UE_API IOnlineSubsystem * USocialToolkit::GetSocialOss(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543065)

<a id="sym-544151"></a>

## USocialToolkit::CreateUserList

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 74 · prototype

```
UE_API TSharedRef<ISocialUserList> USocialToolkit::CreateUserList(const FSocialUserListConfig & ListConfig) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543066)

<a id="sym-544152"></a>

## USocialToolkit::GetLocalUser

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 76 · prototype

```
UE_API USocialUser & USocialToolkit::GetLocalUser() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543069)

<a id="sym-544153"></a>

## USocialToolkit::GetLocalUserNetId

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 78 · prototype

```
UE_API FUniqueNetIdRepl USocialToolkit::GetLocalUserNetId(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543070)

<a id="sym-544154"></a>

## USocialToolkit::GetLocalUserNum

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 79 · prototype

```
UE_API int32 USocialToolkit::GetLocalUserNum() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543071)

<a id="sym-544155"></a>

## USocialToolkit::GetPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 81 · prototype

```
UE_API const FOnlineUserPresence * USocialToolkit::GetPresenceInfo(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543072)

<a id="sym-544156"></a>

## USocialToolkit::GetPresenceInfoV2

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 82 · prototype

```
UE_API const UE::Online::TOnlineResult<UE::Online::FGetCachedPresence> USocialToolkit::GetPresenceInfoV2(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543073)

<a id="sym-544157"></a>

## USocialToolkit::SetLocalUserOnlineState

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 83 · prototype

```
UE_API void USocialToolkit::SetLocalUserOnlineState(EOnlinePresenceState::Type OnlineState)
```

[Разбор связанной реализации](symbols-0544.md#sym-543074)

<a id="sym-544158"></a>

## USocialToolkit::SetLocalUserOnlineStateV2

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 84 · prototype

```
UE_API void USocialToolkit::SetLocalUserOnlineStateV2(UE::Online::EUserPresenceStatus OnlineState)
```

[Разбор связанной реализации](symbols-0544.md#sym-543075)

<a id="sym-544159"></a>

## USocialToolkit::AddLocalUserOnlineProperties

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 87 · prototype

```
UE_API void USocialToolkit::AddLocalUserOnlineProperties(FPresenceProperties OnlineProperties)
```

[Разбор связанной реализации](symbols-0544.md#sym-543076)

<a id="sym-544160"></a>

## USocialToolkit::GetOwningLocalPlayerPtr

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 89 · prototype

```
UE_API ULocalPlayer * USocialToolkit::GetOwningLocalPlayerPtr() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543078)

<a id="sym-544161"></a>

## USocialToolkit::GetSocialManager

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 90 · prototype

```
UE_API USocialManager & USocialToolkit::GetSocialManager() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543077)

<a id="sym-544162"></a>

## USocialToolkit::GetAllUsers

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 92 · function

```
const TArray<USocialUser * > & USocialToolkit::GetAllUsers() const
```

Границы Ctags · строки 92–92

```
92 Возвращает AllUsers
```

<a id="sym-544163"></a>

## USocialToolkit::FindUser

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 95 · prototype

```
UE_API USocialUser * USocialToolkit::FindUser(const FUniqueNetIdRepl & UserId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543079)

Комментарий исходника

```
Finds a SocialUser given a unique net ID from any OSS
```

<a id="sym-544164"></a>

## USocialToolkit::QueueUserDependentAction

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 105 · prototype

```
UE_API void USocialToolkit::QueueUserDependentAction(const FUniqueNetIdRepl & UserId,TFunction<void (USocialUser &)> && UserActionFunc,bool bExecutePostInit=true)
```

[Разбор связанной реализации](symbols-0544.md#sym-543085)

Комментарий исходника

```
Queues an action to be executed when a USocialUser corresponding to the given UniqueId has been established.
The process of creating and initializing a user varies in complexity depending on the local user's platform and the OSS the given Id corresponds to.

Up to the caller whether they want the action executed immediately upon creation of the USocialUser instance,
or after the instance is fully initialized (i.e. has finished discovering all available backend information)
 Default is to execute after initialization and is generally more appropriate.
```

<a id="sym-544165"></a>

## USocialToolkit::QueueUserDependentAction

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 106 · prototype

```
UE_API void USocialToolkit::QueueUserDependentAction(const FUniqueNetIdRepl & SubsystemId,FUserDependentAction UserActionDelegate)
```

[Разбор связанной реализации](symbols-0544.md#sym-543086)

<a id="sym-544166"></a>

## USocialToolkit::TrySendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 112 · prototype

```
UE_API void USocialToolkit::TrySendFriendInvite(const FString & DisplayNameOrEmail) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543080)

Комментарий исходника

```
Attempts to send a friend invite to another user based on display name or email.
Only necessary to use this path when you do not have a known USocialUser for this user already.
```

<a id="sym-544167"></a>

## USocialToolkit::IsFriendshipRestricted

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 114 · prototype

```
UE_API bool USocialToolkit::IsFriendshipRestricted(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543094)

<a id="sym-544168"></a>

## USocialToolkit::GetAuthAttribute

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 116 · prototype

```
UE_API bool USocialToolkit::GetAuthAttribute(ESocialSubsystem SubsystemType,const FString & AttributeKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543081)

<a id="sym-544169"></a>

## USocialToolkit::GetRecentPlayerNamespaceToQuery

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 118 · function

```
const FString & USocialToolkit::GetRecentPlayerNamespaceToQuery() const
```

Границы Ctags · строки 118–118

```
118 Возвращает RecentPlayerNamespaceToQuery
```

<a id="sym-544170"></a>

## USocialToolkit::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 121 · prototype

```
USocialToolkit::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLoginChanged,bool)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544171"></a>

## USocialToolkit::OnLoginChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 122 · function

```
FOnLoginChanged & USocialToolkit::OnLoginChanged() const
```

Границы Ctags · строки 122–122

```
122 Возвращает OnLoginChangedEvent
```

<a id="sym-544172"></a>

## USocialToolkit::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 124 · prototype

```
USocialToolkit::DECLARE_EVENT_OneParam(USocialToolkit,FPartyInviteEvent,USocialUser &)
```

Явное объявление · строки 124–124

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FPartyInviteEvent,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544173"></a>

## USocialToolkit::OnPartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 125 · function

```
FPartyInviteEvent & USocialToolkit::OnPartyInviteReceived() const
```

Границы Ctags · строки 125–125

```
125 Возвращает OnPartyInviteReceivedEvent
```

<a id="sym-544174"></a>

## USocialToolkit::OnPartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 126 · function

```
FPartyInviteEvent & USocialToolkit::OnPartyInviteRemoved() const
```

Границы Ctags · строки 126–126

```
126 Возвращает OnPartyInviteRemovedEvent
```

<a id="sym-544175"></a>

## USocialToolkit::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 128 · prototype

```
USocialToolkit::DECLARE_EVENT_TwoParams(USocialToolkit,FFriendInviteEvent,USocialUser &,ESocialSubsystem)
```

Явное объявление · строки 128–128

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FFriendInviteEvent,USocialUser &,ESocialSubsystem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-544176"></a>

## USocialToolkit::OnFriendInviteSent

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 129 · function

```
FFriendInviteEvent & USocialToolkit::OnFriendInviteSent() const
```

Границы Ctags · строки 129–129

```
129 Возвращает OnFriendInviteSentEvent
```

<a id="sym-544177"></a>

## USocialToolkit::OnFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 130 · function

```
FFriendInviteEvent & USocialToolkit::OnFriendInviteReceived() const
```

Границы Ctags · строки 130–130

```
130 Возвращает OnFriendInviteReceivedEvent
```

<a id="sym-544178"></a>

## USocialToolkit::DECLARE_EVENT_ThreeParams

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 132 · prototype

```
USocialToolkit::DECLARE_EVENT_ThreeParams(USocialToolkit,FOnRelationshipEstablished,USocialUser &,ESocialSubsystem,bool)
```

Явное объявление · строки 132–132

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnRelationshipEstablished,USocialUser &,ESocialSubsystem,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-544179"></a>

## USocialToolkit::OnFriendshipEstablished

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 133 · function

```
FOnRelationshipEstablished & USocialToolkit::OnFriendshipEstablished() const
```

Границы Ctags · строки 133–133

```
133 Возвращает OnFriendshipEstablishedEvent
```

<a id="sym-544180"></a>

## USocialToolkit::OnUserBlocked

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 134 · function

```
FOnRelationshipEstablished & USocialToolkit::OnUserBlocked() const
```

Границы Ctags · строки 134–134

```
134 Возвращает OnUserBlockedEvent
```

<a id="sym-544181"></a>

## USocialToolkit::OnRecentPlayerAdded

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 135 · function

```
FOnRelationshipEstablished & USocialToolkit::OnRecentPlayerAdded() const
```

Границы Ctags · строки 135–135

```
135 Возвращает OnRecentPlayerAddedEvent
```

<a id="sym-544182"></a>

## USocialToolkit::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 137 · prototype

```
USocialToolkit::DECLARE_EVENT_OneParam(USocialToolkit,FOnKnownUserInitialized,USocialUser &)
```

Явное объявление · строки 137–137

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnKnownUserInitialized,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544183"></a>

## USocialToolkit::OnKnownUserInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 138 · function

```
FOnKnownUserInitialized & USocialToolkit::OnKnownUserInitialized()
```

Границы Ctags · строки 138–138

```
138 Возвращает OnKnownUserInitializedEvent
```

<a id="sym-544184"></a>

## USocialToolkit::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 140 · prototype

```
USocialToolkit::DECLARE_EVENT_OneParam(USocialToolkit,FOnSocialUserInvalidated,const USocialUser &)
```

Явное объявление · строки 140–140

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnSocialUserInvalidated,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544185"></a>

## USocialToolkit::OnSocialUserInvalidated

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 141 · function

```
FOnSocialUserInvalidated & USocialToolkit::OnSocialUserInvalidated()
```

Границы Ctags · строки 141–141

```
141 Возвращает OnSocialUserInvalidatedEvent
```

<a id="sym-544186"></a>

## USocialToolkit::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 143 · prototype

```
USocialToolkit::DECLARE_EVENT(USocialToolkit,FBasicToolkitEvent)
```

Явное объявление · строки 143–143

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FBasicToolkitEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-544187"></a>

## USocialToolkit::OnToolkitReset

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 144 · function

```
FBasicToolkitEvent & USocialToolkit::OnToolkitReset() const
```

Границы Ctags · строки 144–144

```
144 Возвращает OnToolkitResetEvent
```

<a id="sym-544188"></a>

## USocialToolkit::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 146 · prototype

```
USocialToolkit::DECLARE_EVENT_OneParam(USocialToolkit,FOnPartyRequestToJoinSentEvent,const USocialUser &)
```

Явное объявление · строки 146–146

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnPartyRequestToJoinSentEvent,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544189"></a>

## USocialToolkit::OnPartyRequestToJoinSent

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 147 · function

```
FOnPartyRequestToJoinSentEvent & USocialToolkit::OnPartyRequestToJoinSent() const
```

Границы Ctags · строки 147–147

```
147 Возвращает OnPartyRequestToJoinSentEvent
```

<a id="sym-544190"></a>

## USocialToolkit::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 149 · prototype

```
USocialToolkit::DECLARE_EVENT_TwoParams(USocialToolkit,FOnPartyRequestToJoinReceivedEvent,USocialUser &,IOnlinePartyRequestToJoinInfoConstRef)
```

Явное объявление · строки 149–149

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnPartyRequestToJoinReceivedEvent,USocialUser &,IOnlinePartyRequestToJoinInfoConstRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-544191"></a>

## USocialToolkit::OnPartyRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 150 · function

```
FOnPartyRequestToJoinReceivedEvent & USocialToolkit::OnPartyRequestToJoinReceived() const
```

Границы Ctags · строки 150–150

```
150 Возвращает OnPartyRequestToJoinReceivedEvent
```

<a id="sym-544192"></a>

## USocialToolkit::DECLARE_EVENT_ThreeParams

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 152 · prototype

```
USocialToolkit::DECLARE_EVENT_ThreeParams(USocialToolkit,FOnPartyRequestToJoinRemovedEvent,USocialUser &,IOnlinePartyRequestToJoinInfoConstRef,EPartyRequestToJoinRemovedReason)
```

Явное объявление · строки 152–152

```
Объявляет событие. Аргументы объявления — (USocialToolkit,FOnPartyRequestToJoinRemovedEvent,USocialUser &,IOnlinePartyRequestToJoinInfoConstRef,EPartyRequestToJoinRemovedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-544193"></a>

## USocialToolkit::OnPartyRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 153 · function

```
FOnPartyRequestToJoinRemovedEvent & USocialToolkit::OnPartyRequestToJoinRemoved() const
```

Границы Ctags · строки 153–153

```
153 Возвращает OnPartyRequestToJoinRemovedEvent
```

<a id="sym-544194"></a>

## USocialToolkit::NotifyPartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 155 · prototype

```
UE_API void USocialToolkit::NotifyPartyInviteReceived(USocialUser & SocialUser,const IOnlinePartyJoinInfo & Invite)
```

[Разбор связанной реализации](symbols-0544.md#sym-543083)

<a id="sym-544195"></a>

## USocialToolkit::NotifyPartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 156 · prototype

```
UE_API void USocialToolkit::NotifyPartyInviteRemoved(USocialUser & SocialUser,const IOnlinePartyJoinInfo & Invite)
```

[Разбор связанной реализации](symbols-0544.md#sym-543084)

<a id="sym-544196"></a>

## USocialToolkit::CanAutoRecreatePersistentParty

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 164 · function

```
bool USocialToolkit::CanAutoRecreatePersistentParty() const
```

Возвращает результат IsOwnerLoggedIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает IsOwnerLoggedIn()
```

<a id="sym-544197"></a>

## USocialToolkit::Debug_IsRandomlyChangingPresence

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 167 · function

```
bool USocialToolkit::Debug_IsRandomlyChangingPresence() const
```

AST · строки 167–167

```
167 Возвращает bDebug_IsRandomlyChangingUserPresence
```

<a id="sym-544198"></a>

## USocialToolkit::NotifySubsystemIdEstablished

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 171 · prototype

```
UE_API void USocialToolkit::NotifySubsystemIdEstablished(USocialUser & SocialUser,ESocialSubsystem SubsystemType,const FUniqueNetIdRepl & SubsystemId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543089)

<a id="sym-544199"></a>

## USocialToolkit::GetChatManagerClass

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 172 · function

```
TSubclassOf<USocialChatManager> USocialToolkit::GetChatManagerClass()
```

AST · строки 172–172

```
172 Возвращает ChatManagerClass
```

<a id="sym-544200"></a>

## USocialToolkit::TrySendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 174 · prototype

```
UE_API bool USocialToolkit::TrySendFriendInvite(USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543090)

<a id="sym-544201"></a>

## USocialToolkit::AcceptFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 176 · prototype

```
UE_API bool USocialToolkit::AcceptFriendInvite(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543092)

<a id="sym-544202"></a>

## USocialToolkit::HandleUserInvalidated

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 178 · prototype

```
UE_API void USocialToolkit::HandleUserInvalidated(USocialUser & InvalidUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543141)

<a id="sym-544203"></a>

## USocialToolkit::NotifyPSNFriendsListRebuilt

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 181 · prototype

```
UE_API void USocialToolkit::NotifyPSNFriendsListRebuilt()
```

[Разбор связанной реализации](symbols-0544.md#sym-543082)

<a id="sym-544204"></a>

## USocialToolkit::SendFriendInviteInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 186 · prototype

```
UE_API bool USocialToolkit::SendFriendInviteInternal(USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543091)

Комментарий исходника

```
only handles sending a friend request via the friends interface, assumes all checks are handled previously *
```

<a id="sym-544205"></a>

## USocialToolkit::AcceptFriendInviteInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 188 · prototype

```
UE_API bool USocialToolkit::AcceptFriendInviteInternal(const USocialUser & SocialUser,ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543093)

Комментарий исходника

```
only handles accepting a friend request via the friends interface, assumes all checks are handled previously *
```

<a id="sym-544206"></a>

## USocialToolkit::OnOwnerLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 190 · prototype

```
UE_API void USocialToolkit::OnOwnerLoggedIn()
```

[Разбор связанной реализации](symbols-0544.md#sym-543095)

<a id="sym-544207"></a>

## USocialToolkit::OnOwnerLoggedOut

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 191 · prototype

```
UE_API void USocialToolkit::OnOwnerLoggedOut()
```

[Разбор связанной реализации](symbols-0544.md#sym-543096)

<a id="sym-544208"></a>

## USocialToolkit::OnSendFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 193 · function

```
void USocialToolkit::OnSendFriendInviteComplete(const FUniqueNetId & InvitedUserId,const FString & InviteeName,bool bInviteSuceeded,const FString & InviteError)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-544209"></a>

## USocialToolkit::OnAcceptFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 194 · function

```
void USocialToolkit::OnAcceptFriendInviteComplete(const FUniqueNetId & InviterUserId,bool bInviteSucceeded,const FString & InviteError)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-544210"></a>

## USocialToolkit::OnReadFriendsListComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 195 · function

```
void USocialToolkit::OnReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-544211"></a>

## USocialToolkit::OnQueryBlockedPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 196 · function

```
void USocialToolkit::OnQueryBlockedPlayersComplete(const FUniqueNetId & UserId,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-544212"></a>

## USocialToolkit::OnQueryRecentPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 197 · function

```
void USocialToolkit::OnQueryRecentPlayersComplete(const FUniqueNetId & UserId,const FString & Namespace,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-544213"></a>

## USocialToolkit::OnDeleteFriendComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 198 · function

```
void USocialToolkit::OnDeleteFriendComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FormerFriendId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-544214"></a>

## USocialToolkit::OnBlockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 199 · function

```
void USocialToolkit::OnBlockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & BlockedPlayerID,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-544215"></a>

## USocialToolkit::OnUnblockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 200 · function

```
void USocialToolkit::OnUnblockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UnblockedPlayerID,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-544216"></a>

## USocialToolkit::OnFriendPresenceDidChange

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 204 · function

```
void USocialToolkit::OnFriendPresenceDidChange(const USocialUser & FriendSocialUser,const TSharedRef<FOnlineUserPresence> & NewPresence,ESocialSubsystem SubsystemType)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-544217"></a>

## USocialToolkit::OnFriendPresenceDidChangeV2

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 205 · function

```
void USocialToolkit::OnFriendPresenceDidChangeV2(const USocialUser & FriendSocialUser,const TSharedRef<const UE::Online::FUserPresence> & NewPresence,ESocialSubsystem SubsystemType)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-544218"></a>

## USocialToolkit::QueryFriendsLists

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 207 · prototype

```
UE_API void USocialToolkit::QueryFriendsLists()
```

[Разбор связанной реализации](symbols-0544.md#sym-543097)

<a id="sym-544219"></a>

## USocialToolkit::QueryBlockedPlayers

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 208 · prototype

```
UE_API void USocialToolkit::QueryBlockedPlayers()
```

[Разбор связанной реализации](symbols-0544.md#sym-543098)

<a id="sym-544220"></a>

## USocialToolkit::QueryRecentPlayers

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 209 · prototype

```
UE_API void USocialToolkit::QueryRecentPlayers()
```

[Разбор связанной реализации](symbols-0544.md#sym-543099)

<a id="sym-544221"></a>

## USocialToolkit::OnQueryFriendsListSuccess

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 211 · function

```
void USocialToolkit::OnQueryFriendsListSuccess(ESocialSubsystem SubsystemType,const TArray<TSharedRef<FOnlineFriend>> & FriendsList)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-544222"></a>

## USocialToolkit::OnQueryBlockedPlayersSuccess

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 212 · function

```
void USocialToolkit::OnQueryBlockedPlayersSuccess(ESocialSubsystem SubsystemType,const TArray<TSharedRef<FOnlineBlockedPlayer>> & BlockedPlayers)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-544223"></a>

## USocialToolkit::OnQueryRecentPlayersSuccess

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 213 · function

```
void USocialToolkit::OnQueryRecentPlayersSuccess(ESocialSubsystem SubsystemType,const TArray<TSharedRef<FOnlineRecentPlayer>> & FriendsList)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-544224"></a>

## USocialToolkit::HandleSendFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 216 · prototype

```
UE_API void USocialToolkit::HandleSendFriendInviteComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & InvitedUserId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType,FString DisplayName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543120)

Комментарий исходника

```
handle result of TrySendFriendInviteInternal *
```

<a id="sym-544225"></a>

## USocialToolkit::HandleAcceptFriendInviteComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 218 · prototype

```
UE_API void USocialToolkit::HandleAcceptFriendInviteComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & InviterUserId,const FString & ListName,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0544.md#sym-543125)

Комментарий исходника

```
handle result of AcceptFriendInvite *
```

<a id="sym-544226"></a>

## USocialToolkit::IsInviteAllowedFromUser

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 239 · prototype

```
UE_API const bool USocialToolkit::IsInviteAllowedFromUser(const USocialUser & User,const TSharedRef<const IOnlinePartyJoinInfo> & InviteRef) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543126)

Комментарий исходника

```
Whether we allow other users to send us invites
```

<a id="sym-544227"></a>

## USocialToolkit::QueueUserDependentActionInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 242 · prototype

```
UE_API void USocialToolkit::QueueUserDependentActionInternal(const FUniqueNetIdRepl & SubsystemId,ESocialSubsystem SubsystemType,TFunction<void (USocialUser &)> && UserActionFunc,bool bExecutePostInit=true)
```

[Разбор связанной реализации](symbols-0544.md#sym-543087)

<a id="sym-544228"></a>

## USocialToolkit::ProcessUserList

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 245 · function

```
void USocialToolkit::ProcessUserList(const TArray<TSharedRef<OnlineUserT>> & OssUserList,ESocialSubsystem SubsystemType,FOnRelationshipEstablished & RelationshipEvent)
```

AST · строки 245–261

```
247 Вызывает UE_LOGF(LogParty, Verbose, "SocialToolkit [%d] processing queried list of [%d] users on subsystem [%ls]", GetLocalUserNum(), OssUserList.Num(), ToString(SubsystemType))
248 Перебор — for (const TSharedRef<OnlineUserT>& OssUserInfo : OssUserList)
250   Вызывает QueueUserDependentActionInternal(OssUserInfo->GetUserId(), SubsystemType, [WeakUserInfo = TWeakPtr<OnlineUserT>(OssUserInfo), SubsystemType, &RelationshipEvent](USocialUser& SocialUser) { // Make sure the OSS info is still around - given the async nature of all this it's possible that it's been replaced or removed if (WeakUserInfo.IsValid()) { SocialUser.EstablishOssInfo(WeakUserInfo.Pin().ToSharedRef(), SubsystemType); RelationshipEvent.Broadcast(SocialUser, SubsystemType, false); } })
```

<a id="sym-544229"></a>

## USocialToolkit::ProcessUserList::__anona45423100102

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 252 · function

```
USocialToolkit::ProcessUserList::__anona45423100102(USocialUser& SocialUser)
```

Лямбда AST · строки 252–259

```
251 Захват лямбды — [WeakUserInfo = TWeakPtr<OnlineUserT>(OssUserInfo), SubsystemType, &RelationshipEvent]
254 Если (WeakUserInfo.IsValid())
256   Вызывает SocialUser.EstablishOssInfo(WeakUserInfo.Pin().ToSharedRef(), SubsystemType)
257   Вызывает RelationshipEvent.Broadcast(SocialUser, SubsystemType, false)
```

<a id="sym-544230"></a>

## USocialToolkit::HandleControllerIdChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 264 · prototype

```
UE_API void USocialToolkit::HandleControllerIdChanged(int32 NewId,int32 OldId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543088)

<a id="sym-544231"></a>

## USocialToolkit::HandlePlayerLoginStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 265 · prototype

```
UE_API void USocialToolkit::HandlePlayerLoginStatusChanged(int32 LocalUserNum,ELoginStatus::Type OldStatus,ELoginStatus::Type NewStatus,const FUniqueNetId & NewId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543100)

<a id="sym-544232"></a>

## USocialToolkit::HandleReadFriendsListComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 267 · prototype

```
UE_API void USocialToolkit::HandleReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543101)

<a id="sym-544233"></a>

## USocialToolkit::HandleQueryBlockedPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 268 · prototype

```
UE_API void USocialToolkit::HandleQueryBlockedPlayersComplete(const FUniqueNetId & UserId,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543102)

<a id="sym-544234"></a>

## USocialToolkit::HandleQueryRecentPlayersComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 269 · prototype

```
UE_API void USocialToolkit::HandleQueryRecentPlayersComplete(const FUniqueNetId & UserId,const FString & Namespace,bool bWasSuccessful,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543103)

<a id="sym-544235"></a>

## USocialToolkit::HandleRecentPlayersAdded

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 271 · prototype

```
UE_API void USocialToolkit::HandleRecentPlayersAdded(const FUniqueNetId & LocalUserId,const TArray<TSharedRef<FOnlineRecentPlayer>> & NewRecentPlayers,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543104)

<a id="sym-544236"></a>

## USocialToolkit::HandleMapExternalIdComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 273 · prototype

```
UE_API void USocialToolkit::HandleMapExternalIdComplete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const FUniqueNetIdRepl & MappedPrimaryId,FUniqueNetIdRepl ExternalId,TFunction<void (USocialUser &)> UserActionFunc,bool bExecutePostInit)
```

[Разбор связанной реализации](symbols-0544.md#sym-543106)

<a id="sym-544237"></a>

## USocialToolkit::HandlePresenceReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 274 · prototype

```
UE_API void USocialToolkit::HandlePresenceReceived(const FUniqueNetId & UserId,const TSharedRef<FOnlineUserPresence> & NewPresence,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543110)

<a id="sym-544238"></a>

## USocialToolkit::HandleServicesPresenceUpdated

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 275 · prototype

```
UE_API void USocialToolkit::HandleServicesPresenceUpdated(const UE::Online::FPresenceUpdated & Event,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543108)

<a id="sym-544239"></a>

## USocialToolkit::HandlePresenceReadCVarChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 276 · prototype

```
void USocialToolkit::HandlePresenceReadCVarChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-0544.md#sym-543112)

<a id="sym-544240"></a>

## USocialToolkit::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 278 · prototype

```
UE_API void USocialToolkit::HandleFriendInviteReceived(const FUniqueNetId & LocalUserId,const FUniqueNetId & SenderId,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543115)

<a id="sym-544241"></a>

## USocialToolkit::HandleFriendInviteAccepted

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 279 · prototype

```
UE_API void USocialToolkit::HandleFriendInviteAccepted(const FUniqueNetId & LocalUserId,const FUniqueNetId & NewFriendId,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543117)

<a id="sym-544242"></a>

## USocialToolkit::HandleFriendInviteRejected

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 280 · prototype

```
UE_API void USocialToolkit::HandleFriendInviteRejected(const FUniqueNetId & LocalUserId,const FUniqueNetId & RejecterId,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543119)

<a id="sym-544243"></a>

## USocialToolkit::HandleFriendRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 281 · prototype

```
UE_API void USocialToolkit::HandleFriendRemoved(const FUniqueNetId & LocalUserId,const FUniqueNetId & FormerFriendId,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543122)

<a id="sym-544244"></a>

## USocialToolkit::HandleDeleteFriendComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 283 · prototype

```
UE_API void USocialToolkit::HandleDeleteFriendComplete(int32 LocalPlayer,bool bWasSuccessful,const FUniqueNetId & FormerFriendId,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543124)

<a id="sym-544245"></a>

## USocialToolkit::HandleFriendsChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 284 · prototype

```
UE_API void USocialToolkit::HandleFriendsChanged(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543123)

<a id="sym-544246"></a>

## USocialToolkit::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 286 · prototype

```
UE_API void USocialToolkit::HandlePartyInviteReceived(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invite)
```

[Разбор связанной реализации](symbols-0544.md#sym-543127)

<a id="sym-544247"></a>

## USocialToolkit::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 287 · prototype

```
UE_API void USocialToolkit::HandlePartyInviteRemoved(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invite,EPartyInvitationRemovedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543130)

<a id="sym-544248"></a>

## USocialToolkit::HandlePartyDataReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 288 · prototype

```
UE_API void USocialToolkit::HandlePartyDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyData)
```

[Разбор связанной реализации](symbols-0544.md#sym-543131)

<a id="sym-544249"></a>

## USocialToolkit::CanReceiveInviteFrom

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 291 · prototype

```
UE_API void USocialToolkit::CanReceiveInviteFrom(USocialUser & SocialUser,const IOnlinePartyJoinInfoConstRef & Invite,TFunction<void (const bool)> && CompletionFunc)
```

[Разбор связанной реализации](symbols-0543.md#sym-542561)

<a id="sym-544250"></a>

## USocialToolkit::HandleBlockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 294 · prototype

```
UE_API void USocialToolkit::HandleBlockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & BlockedPlayerID,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543132)

<a id="sym-544251"></a>

## USocialToolkit::HandleUnblockPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 295 · prototype

```
UE_API void USocialToolkit::HandleUnblockPlayerComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UnblockedPlayerID,const FString & ListName,const FString & ErrorStr,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543135)

<a id="sym-544252"></a>

## USocialToolkit::HandleBlockListChanged

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 297 · prototype

```
UE_API void USocialToolkit::HandleBlockListChanged(int32 LocalUserNum,const FString & ListName,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543136)

<a id="sym-544253"></a>

## USocialToolkit::HandleQueryPrimaryUserIdMappingComplete

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 299 · prototype

```
UE_API void USocialToolkit::HandleQueryPrimaryUserIdMappingComplete(bool bWasSuccessful,const FUniqueNetId & RequestingUserId,const FString & DisplayName,const FUniqueNetId & IdentifiedUserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543113)

<a id="sym-544254"></a>

## USocialToolkit::HandlePartyMemberExited

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 301 · prototype

```
UE_API void USocialToolkit::HandlePartyMemberExited(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,const EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543139)

<a id="sym-544255"></a>

## USocialToolkit::HandleGameDestroyed

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 302 · prototype

```
UE_API void USocialToolkit::HandleGameDestroyed(const FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0544.md#sym-543140)

<a id="sym-544256"></a>

## USocialToolkit::HandleExistingPartyInvites

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 304 · prototype

```
UE_API void USocialToolkit::HandleExistingPartyInvites(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543142)

<a id="sym-544257"></a>

## USocialToolkit::HandlePartyRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 306 · prototype

```
UE_API void USocialToolkit::HandlePartyRequestToJoinReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RequesterId,const IOnlinePartyRequestToJoinInfo & Request)
```

[Разбор связанной реализации](symbols-0544.md#sym-543143)

<a id="sym-544258"></a>

## USocialToolkit::HandlePartyRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 307 · prototype

```
UE_API void USocialToolkit::HandlePartyRequestToJoinRemoved(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RequesterId,const IOnlinePartyRequestToJoinInfo & Request,EPartyRequestToJoinRemovedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543145)

<a id="sym-544259"></a>

## USocialToolkit::Debug_OnStartRandomizeUserPresence

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 310 · prototype

```
UE_API void USocialToolkit::Debug_OnStartRandomizeUserPresence(uint8 NumRandomUser,float TickerTimer)
```

[Разбор связанной реализации](symbols-0544.md#sym-543147)

<a id="sym-544260"></a>

## USocialToolkit::Debug_OnStopRandomizeUserPresence

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 311 · prototype

```
UE_API void USocialToolkit::Debug_OnStopRandomizeUserPresence(bool bClearGeneratedPresence)
```

[Разбор связанной реализации](symbols-0544.md#sym-543148)

<a id="sym-544261"></a>

## USocialToolkit::Debug_HandleRandomizeUserPresenceTick

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 312 · prototype

```
UE_API bool USocialToolkit::Debug_HandleRandomizeUserPresenceTick(float DeltaTime,uint8 NumRandomUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543149)

<a id="sym-544262"></a>

## USocialToolkit::Debug_ChangeRandomUserPresence

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 313 · prototype

```
UE_API void USocialToolkit::Debug_ChangeRandomUserPresence(uint8 NumRandomUser)
```

[Разбор связанной реализации](symbols-0544.md#sym-543150)

<a id="sym-544263"></a>

## USocialToolkit::GetToolkitForPlayerInternal

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 326 · prototype

```
UE_API USocialToolkit * USocialToolkit::GetToolkitForPlayerInternal(const ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-0544.md#sym-543060)

<a id="sym-544264"></a>

## USocialToolkit::ProcessOSSBlockedPlayers

Plugins/Online/OnlineFramework/Source/Party/Public/SocialToolkit.h, строка 335 · prototype

```
void USocialToolkit::ProcessOSSBlockedPlayers(ESocialSubsystem SubsystemType,const TArray<TSharedRef<FOnlineBlockedPlayer>> & BlockedPlayers)
```

[Разбор связанной реализации](symbols-0544.md#sym-543137)

<a id="sym-544265"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 31 · function

```
const TCHAR * LexToString(ESocialSubsystem InSubsystem)
```

AST · строки 31–42

```
33 Выбор ветви — switch(InSubsystem)
35   Ветка ESocialSubsystem::Primary
36     Возвращает TEXT("Primary")
37   Ветка ESocialSubsystem::Platform
38     Возвращает TEXT("Platform")
41 Возвращает TEXT("Unknown")
```

<a id="sym-544266"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 61 · function

```
const TCHAR * LexToString(ESocialRelationship Relationship)
```

AST · строки 61–78

```
63 Выбор ветви — switch (Relationship)
65   Ветка ESocialRelationship::Any
65     Возвращает TEXT("Any")
66   Ветка ESocialRelationship::AnyWithLocal
66     Возвращает TEXT("AnyWithLocal")
67   Ветка ESocialRelationship::FriendInviteReceived
67     Возвращает TEXT("FriendInviteReceived")
68   Ветка ESocialRelationship::FriendInviteSent
68     Возвращает TEXT("FriendInviteSent")
69   Ветка ESocialRelationship::PartyInvite
69     Возвращает TEXT("PartyInvite")
70   Ветка ESocialRelationship::Friend
70     Возвращает TEXT("Friend")
71   Ветка ESocialRelationship::BlockedPlayer
71     Возвращает TEXT("BlockedPlayer")
72   Ветка ESocialRelationship::SuggestedFriend
72     Возвращает TEXT("SuggestedFriend")
73   Ветка ESocialRelationship::RecentPlayer
73     Возвращает TEXT("RecentPlayer")
74   Ветка ESocialRelationship::JoinRequest
74     Возвращает TEXT("JoinRequest")
77 Возвращает TEXT("Unknown")
```

<a id="sym-544267"></a>

## FUserPlatform::FUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 96 · prototype

```
UE_API FUserPlatform::FUserPlatform()
```

[Разбор связанной реализации](symbols-0544.md#sym-543151)

<a id="sym-544268"></a>

## FUserPlatform::FUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 97 · prototype

```
UE_API FUserPlatform::FUserPlatform(const FString & InPlatform)
```

[Разбор связанной реализации](symbols-0544.md#sym-543152)

<a id="sym-544269"></a>

## FUserPlatform::operator const FString&

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 99 · function

```
FUserPlatform::operator const FString&() const
```

Границы Ctags · строки 99–99

```
99 Возвращает PlatformDescription.Name
```

<a id="sym-544270"></a>

## FUserPlatform::ToString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 100 · function

```
const FString & FUserPlatform::ToString() const
```

Границы Ctags · строки 100–100

```
100 Возвращает PlatformDescription.Name
```

<a id="sym-544271"></a>

## FUserPlatform::GetTypeName

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 101 · function

```
const FString & FUserPlatform::GetTypeName() const
```

Границы Ctags · строки 101–101

```
101 Возвращает PlatformDescription.PlatformType
```

<a id="sym-544272"></a>

## FUserPlatform::GetPlatformDescription

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 102 · function

```
const FSocialPlatformDescription & FUserPlatform::GetPlatformDescription() const
```

Границы Ctags · строки 102–102

```
102 Возвращает PlatformDescription
```

<a id="sym-544273"></a>

## FUserPlatform::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 104 · prototype

```
UE_API bool FUserPlatform::operator ==(const FString & OtherStr) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543153)

<a id="sym-544274"></a>

## FUserPlatform::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 105 · function

```
bool FUserPlatform::operator !=(const FString & OtherStr) const
```

AST · строки 105–105

```
105 Возвращает !operator==(OtherStr)
```

<a id="sym-544275"></a>

## FUserPlatform::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 106 · prototype

```
UE_API bool FUserPlatform::operator ==(const FUserPlatform & Other) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543154)

<a id="sym-544276"></a>

## FUserPlatform::operator !=

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 107 · function

```
bool FUserPlatform::operator !=(const FUserPlatform & Other) const
```

AST · строки 107–107

```
107 Возвращает !operator==(Other)
```

<a id="sym-544277"></a>

## FUserPlatform::IsValid

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 109 · prototype

```
UE_API bool FUserPlatform::IsValid() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543155)

<a id="sym-544278"></a>

## FUserPlatform::IsDesktop

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 110 · prototype

```
UE_API bool FUserPlatform::IsDesktop() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543156)

<a id="sym-544279"></a>

## FUserPlatform::IsMobile

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 111 · prototype

```
UE_API bool FUserPlatform::IsMobile() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543157)

<a id="sym-544280"></a>

## FUserPlatform::IsConsole

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 112 · prototype

```
UE_API bool FUserPlatform::IsConsole() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543158)

<a id="sym-544281"></a>

## FUserPlatform::IsCrossplayWith

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 113 · prototype

```
UE_API bool FUserPlatform::IsCrossplayWith(const FString & OtherPlatformStr) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543160)

<a id="sym-544282"></a>

## FUserPlatform::IsCrossplayWith

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 114 · prototype

```
UE_API bool FUserPlatform::IsCrossplayWith(const FUserPlatform & OtherPlatform) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543159)

<a id="sym-544283"></a>

## FUserPlatform::IsCrossplayWithLocalPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 115 · prototype

```
UE_API bool FUserPlatform::IsCrossplayWithLocalPlatform() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543161)

<a id="sym-544284"></a>

## OptedOutOfCrossplay

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 122 · function

```
bool OptedOutOfCrossplay(ECrossplayPreference InPreference)
```

AST · строки 122–131

```
124 Выбор ветви — switch (InPreference)
126   Ветка ECrossplayPreference::OptedOut
127   Ветка ECrossplayPreference::OptedOutRestricted
128     Возвращает true
130 Возвращает false
```

<a id="sym-544285"></a>

## FSocialActionTimeTracker::BeginStep

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 135 · prototype

```
UE_API void FSocialActionTimeTracker::BeginStep(FName StepName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543162)

<a id="sym-544286"></a>

## FSocialActionTimeTracker::CompleteStep

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 136 · prototype

```
UE_API void FSocialActionTimeTracker::CompleteStep(FName StepName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543163)

<a id="sym-544287"></a>

## FSocialActionTimeTracker::GetActionStartTime

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 138 · prototype

```
UE_API double FSocialActionTimeTracker::GetActionStartTime() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543164)

<a id="sym-544288"></a>

## FSocialActionTimeTracker::GetTotalDurationMs

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 139 · prototype

```
UE_API double FSocialActionTimeTracker::GetTotalDurationMs() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543165)

<a id="sym-544289"></a>

## FSocialActionTimeTracker::GetCurrentStepName

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 141 · prototype

```
UE_API FName FSocialActionTimeTracker::GetCurrentStepName() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543166)

<a id="sym-544290"></a>

## FSocialActionTimeTracker::GetStepDurationMs

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 142 · prototype

```
UE_API double FSocialActionTimeTracker::GetStepDurationMs(FName StepName) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543167)

<a id="sym-544291"></a>

## FSocialActionTimeTracker::FSocialActionStep::GetDurationMs

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 151 · prototype

```
double FSocialActionTimeTracker::FSocialActionStep::GetDurationMs() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543168)

<a id="sym-544292"></a>

## FSocialActionTimeTracker::FSocialActionStep::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 152 · function

```
bool FSocialActionTimeTracker::FSocialActionStep::operator ==(FName OtherStepName) const
```

Результат определяет оператор == для левого операнда StepName и правого операнда OtherStepName.

AST · строки 152–152

```
152 Возвращает StepName == OtherStepName
```

<a id="sym-544293"></a>

## DECLARE_SHARED_PTR_ALIASES

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 175 · prototype

```
DECLARE_SHARED_PTR_ALIASES(ISocialUserList)
```

[Одноимённые определения макроса](macros.md#macro-365)

<a id="sym-544294"></a>

## DECLARE_SHARED_PTR_ALIASES

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 176 · prototype

```
DECLARE_SHARED_PTR_ALIASES(FSocialChatMessage)
```

[Одноимённые определения макроса](macros.md#macro-365)

<a id="sym-544295"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 178 · function

```
const TCHAR * ToString(ESocialSubsystem SocialSubsystem)
```

AST · строки 178–186

```
180 Выбор ветви — switch (SocialSubsystem)
182   Ветка ESocialSubsystem::Primary
182     Возвращает TEXT("Primary")
183   Ветка ESocialSubsystem::Platform
183     Возвращает TEXT("Platform")
185 Возвращает TEXT("Unknown")
```

<a id="sym-544296"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Party/Public/SocialTypes.h, строка 188 · function

```
const TCHAR * LexToString(ECrossplayPreference Preference)
```

AST · строки 188–197

```
190 Выбор ветви — switch (Preference)
192   Ветка ECrossplayPreference::NoSelection
192     Возвращает TEXT("NoSelection")
193   Ветка ECrossplayPreference::OptedIn
193     Возвращает TEXT("OptedIn")
194   Ветка ECrossplayPreference::OptedOut
194     Возвращает TEXT("OptedOut")
196 Возвращает TEXT("Unknown")
```

<a id="sym-544297"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 10 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCustomFilterUser,const USocialUser &)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCustomFilterUser,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-544298"></a>

## ENUM_CLASS_FLAGS

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(ESocialUserStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-544299"></a>

## FSocialUserListConfig::FSocialUserListConfig

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 31 · function

```
FSocialUserListConfig::FSocialUserListConfig()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-544300"></a>

## FSocialUserListConfig::operator ==

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 51 · function

```
bool FSocialUserListConfig::operator ==(const FSocialUserListConfig & OtherConfig) const
```

AST · строки 51–66

```
53 Объявляет — bool bHasSameConfigs = RelationshipType == OtherConfig.RelationshipType && RequiredPresenceFlags == OtherConfig.RequiredPresenceFlags && ForbiddenPresenceFlags == OtherConfig.ForbiddenPresenceFlags && CompoundSubsystemEnum(RelevantSubsystems) == CompoundSubsystemEnum(OtherConfig.RelevantSubsystems) && CompoundSubsystemEnum(ForbiddenSubsystems) == CompoundSubsystemEnum(OtherConfig.ForbiddenSubsystems);
59 Если (bHasSameConfigs && (OnCustomFilterUser.IsBound() || OtherConfig.OnCustomFilterUser.IsBound() || GameSpecificStatusFilters.Num() > 0 || OtherConfig.GameSpecificStatusFilters.Num() > 0))
61   Вызывает UE_LOGF(LogParty, Verbose, "Userlist %ls and Userlist %ls has the exact same list config, but one (or both) have custom filters or game specific filters so we are treating them as separate lists.", *Name, *OtherConfig.Name)
62   Возвращает false
65 Возвращает bHasSameConfigs
```

<a id="sym-544301"></a>

## FSocialUserListConfig::CompoundSubsystemEnum

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 69 · function

```
uint8 FSocialUserListConfig::CompoundSubsystemEnum(const TArray<ESocialSubsystem> & Subsystems) const
```

AST · строки 69–77

```
71 Объявляет — uint8 OutputValue = 0;
72 Перебор — for (ESocialSubsystem Subsystem : Subsystems)
74   Обновляет OutputValue операцией |= с 1 << (uint8)Subsystem
76 Возвращает OutputValue
```

<a id="sym-544302"></a>

## ISocialUserList::~ISocialUserList

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 83 · prototype

```
ISocialUserList::~ISocialUserList()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544303"></a>

## ISocialUserList::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 85 · prototype

```
ISocialUserList::DECLARE_EVENT_OneParam(ISocialUserList,FOnUserAdded,USocialUser &)
```

Явное объявление · строки 85–85

```
Объявляет событие. Аргументы объявления — (ISocialUserList,FOnUserAdded,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544304"></a>

## ISocialUserList::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 88 · prototype

```
ISocialUserList::DECLARE_EVENT_OneParam(ISocialUserList,FOnUserRemoved,const USocialUser &)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (ISocialUserList,FOnUserRemoved,const USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544305"></a>

## ISocialUserList::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 92 · prototype

```
ISocialUserList::DECLARE_EVENT(ISocialUserList,FOnUpdateComplete)
```

Явное объявление · строки 92–92

```
Объявляет событие. Аргументы объявления — (ISocialUserList,FOnUpdateComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-544306"></a>

## ISocialUserList::GetUsers

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 95 · prototype

```
const TArray<TWeakObjectPtr<USocialUser>> & ISocialUserList::GetUsers() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544307"></a>

## ISocialUserList::GetListName

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 96 · prototype

```
FString ISocialUserList::GetListName() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544308"></a>

## ISocialUserList::UpdateNow

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 99 · prototype

```
void ISocialUserList::UpdateNow()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544309"></a>

## ISocialUserList::SetAllowAutoUpdate

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 102 · prototype

```
void ISocialUserList::SetAllowAutoUpdate(bool bIsEnabled)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544310"></a>

## ISocialUserList::SetAllowSortDuringUpdate

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 104 · prototype

```
void ISocialUserList::SetAllowSortDuringUpdate(bool bIsEnabled)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544311"></a>

## ISocialUserList::MarkUserAsDirty

Plugins/Online/OnlineFramework/Source/Party/Public/User/ISocialUserList.h, строка 106 · prototype

```
void ISocialUserList::MarkUserAsDirty(USocialUser & User)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544312"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNewSocialUserInitialized,USocialUser &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewSocialUserInitialized,USocialUser &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544313"></a>

## USocialUser::USocialUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 46 · prototype

```
UE_API USocialUser::USocialUser()
```

[Разбор связанной реализации](symbols-0544.md#sym-543183)

<a id="sym-544314"></a>

## USocialUser::~USocialUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 47 · prototype

```
UE_API USocialUser::~USocialUser()
```

[Разбор связанной реализации](symbols-0544.md#sym-543184)

<a id="sym-544315"></a>

## USocialUser::RegisterInitCompleteHandler

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 49 · prototype

```
UE_API void USocialUser::RegisterInitCompleteHandler(const FOnNewSocialUserInitialized & OnInitializationComplete)
```

[Разбор связанной реализации](symbols-0544.md#sym-543187)

<a id="sym-544316"></a>

## USocialUser::IsInitialized

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 50 · function

```
bool USocialUser::IsInitialized() const
```

AST · строки 50–50

```
50 Возвращает bIsInitialized
```

<a id="sym-544317"></a>

## USocialUser::ValidateFriendInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 52 · prototype

```
UE_API void USocialUser::ValidateFriendInfo(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543188)

<a id="sym-544318"></a>

## USocialUser::GetRelationshipSubsystems

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 53 · prototype

```
UE_API TArray<ESocialSubsystem> USocialUser::GetRelationshipSubsystems(ESocialRelationship Relationship) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543189)

<a id="sym-544319"></a>

## USocialUser::GetRelevantSubsystems

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 54 · prototype

```
UE_API TArray<ESocialSubsystem> USocialUser::GetRelevantSubsystems() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543260)

<a id="sym-544320"></a>

## USocialUser::HasSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 55 · prototype

```
UE_API bool USocialUser::HasSubsystemInfo(ESocialSubsystem Subsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543262)

<a id="sym-544321"></a>

## USocialUser::HasSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 56 · prototype

```
UE_API bool USocialUser::HasSubsystemInfo(const TSet<ESocialSubsystem> & SubsystemTypes,bool bRequireAll=false)
```

[Разбор связанной реализации](symbols-0544.md#sym-543261)

<a id="sym-544322"></a>

## USocialUser::IsLocalUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 58 · prototype

```
UE_API bool USocialUser::IsLocalUser() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543190)

<a id="sym-544323"></a>

## USocialUser::HasNetId

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 59 · prototype

```
UE_API bool USocialUser::HasNetId(const FUniqueNetIdRepl & UniqueId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543191)

<a id="sym-544324"></a>

## USocialUser::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 60 · prototype

```
UE_API USocialToolkit & USocialUser::GetOwningToolkit() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543192)

<a id="sym-544325"></a>

## USocialUser::GetOnlineStatus

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 61 · prototype

```
UE_API EOnlinePresenceState::Type USocialUser::GetOnlineStatus() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543193)

<a id="sym-544326"></a>

## USocialUser::GetOnlineStatusV2

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 62 · prototype

```
UE_API UE::Online::EUserPresenceStatus USocialUser::GetOnlineStatusV2() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543194)

<a id="sym-544327"></a>

## USocialUser::GetUserId

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 64 · prototype

```
UE_API FUniqueNetIdRepl USocialUser::GetUserId(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543259)

<a id="sym-544328"></a>

## USocialUser::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 65 · prototype

```
UE_API FString USocialUser::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543200)

<a id="sym-544329"></a>

## USocialUser::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 66 · prototype

```
UE_API FString USocialUser::GetDisplayName(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543201)

<a id="sym-544330"></a>

## USocialUser::GetNickname

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 67 · prototype

```
UE_API FString USocialUser::GetNickname() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543202)

<a id="sym-544331"></a>

## USocialUser::SetNickname

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 68 · prototype

```
UE_API bool USocialUser::SetNickname(const FString & InNickName)
```

[Разбор связанной реализации](symbols-0544.md#sym-543203)

<a id="sym-544332"></a>

## USocialUser::GetFriendInviteStatus

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 70 · prototype

```
UE_API EInviteStatus::Type USocialUser::GetFriendInviteStatus(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543204)

<a id="sym-544333"></a>

## USocialUser::IsFriend

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 71 · prototype

```
UE_API bool USocialUser::IsFriend() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543206)

<a id="sym-544334"></a>

## USocialUser::IsFriend

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 72 · prototype

```
UE_API bool USocialUser::IsFriend(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543205)

<a id="sym-544335"></a>

## USocialUser::IsFriendshipPending

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 73 · prototype

```
UE_API bool USocialUser::IsFriendshipPending(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543207)

<a id="sym-544336"></a>

## USocialUser::IsAnyInboundFriendshipPending

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 74 · prototype

```
UE_API bool USocialUser::IsAnyInboundFriendshipPending() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543208)

<a id="sym-544337"></a>

## USocialUser::GetFriendPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 75 · prototype

```
UE_API const FOnlineUserPresence * USocialUser::GetFriendPresenceInfo(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543209)

<a id="sym-544338"></a>

## USocialUser::GetFriendPresenceInfoV2

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 76 · prototype

```
UE_API UE::Online::TOnlineResult<UE::Online::FGetCachedPresence> USocialUser::GetFriendPresenceInfoV2(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543210)

<a id="sym-544339"></a>

## USocialUser::GetFriendshipCreationDate

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 77 · prototype

```
UE_API FDateTime USocialUser::GetFriendshipCreationDate() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543211)

<a id="sym-544340"></a>

## USocialUser::GetLastOnlineDate

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 78 · prototype

```
UE_API FDateTime USocialUser::GetLastOnlineDate() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543212)

<a id="sym-544341"></a>

## USocialUser::GetSocialName

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 79 · prototype

```
UE_API FText USocialUser::GetSocialName() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543213)

<a id="sym-544342"></a>

## USocialUser::GetCurrentPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 80 · prototype

```
UE_API FUserPlatform USocialUser::GetCurrentPlatform() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543214)

<a id="sym-544343"></a>

## USocialUser::GetPlatformIconMarkupTag

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 82 · prototype

```
UE_API FString USocialUser::GetPlatformIconMarkupTag(EPlatformIconDisplayRule DisplayRule) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543215)

<a id="sym-544344"></a>

## USocialUser::GetPlatformIconMarkupTag

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 83 · prototype

```
UE_API FString USocialUser::GetPlatformIconMarkupTag(EPlatformIconDisplayRule DisplayRule,FString & OutLegacyString) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543216)

<a id="sym-544345"></a>

## USocialUser::GetMarkupTagForPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 84 · function

```
FString USocialUser::GetMarkupTagForPlatform(const FUserPlatform & RemoteUserPlatform) const
```

AST · строки 84–84

```
84 Возвращает RemoteUserPlatform
```

<a id="sym-544346"></a>

## USocialUser::GetRichPresenceText

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 86 · prototype

```
UE_API void USocialUser::GetRichPresenceText(FText & OutRichPresence) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543217)

<a id="sym-544347"></a>

## USocialUser::IsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 88 · prototype

```
UE_API bool USocialUser::IsRecentPlayer() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543219)

<a id="sym-544348"></a>

## USocialUser::IsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 89 · prototype

```
UE_API bool USocialUser::IsRecentPlayer(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543218)

<a id="sym-544349"></a>

## USocialUser::IsBlocked

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 91 · prototype

```
UE_API bool USocialUser::IsBlocked() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543221)

<a id="sym-544350"></a>

## USocialUser::IsBlocked

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 92 · prototype

```
UE_API bool USocialUser::IsBlocked(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543220)

<a id="sym-544351"></a>

## USocialUser::IsOnline

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 94 · prototype

```
UE_API bool USocialUser::IsOnline() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543222)

<a id="sym-544352"></a>

## USocialUser::IsPlayingThisGame

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 95 · prototype

```
UE_API bool USocialUser::IsPlayingThisGame() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543223)

<a id="sym-544353"></a>

## USocialUser::CanReceiveOfflineInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 97 · function

```
bool USocialUser::CanReceiveOfflineInvite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-544354"></a>

## USocialUser::GetInteractionScore

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 98 · function

```
int64 USocialUser::GetInteractionScore() const
```

AST · строки 98–98

```
98 Возвращает 0
```

<a id="sym-544355"></a>

## USocialUser::GetCustomSortValuePrimary

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 99 · function

```
int64 USocialUser::GetCustomSortValuePrimary() const
```

AST · строки 99–99

```
99 Возвращает 0
```

<a id="sym-544356"></a>

## USocialUser::GetCustomSortValueSecondary

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 100 · function

```
int64 USocialUser::GetCustomSortValueSecondary() const
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-544357"></a>

## USocialUser::GetCustomSortValueTertiary

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 101 · function

```
int64 USocialUser::GetCustomSortValueTertiary() const
```

AST · строки 101–101

```
101 Возвращает 0
```

<a id="sym-544358"></a>

## USocialUser::PopulateSortParameterList

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 104 · prototype

```
UE_API void USocialUser::PopulateSortParameterList(TArray<int64> & OutSortParams) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543285)

Комментарий исходника

```
Populate list with sort values in order of priority
```

<a id="sym-544359"></a>

## USocialUser::SetUserLocalAttribute

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 106 · prototype

```
UE_API bool USocialUser::SetUserLocalAttribute(ESocialSubsystem SubsystemType,const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0544.md#sym-543224)

<a id="sym-544360"></a>

## USocialUser::GetUserAttribute

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 107 · prototype

```
UE_API bool USocialUser::GetUserAttribute(ESocialSubsystem SubsystemType,const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543225)

<a id="sym-544361"></a>

## USocialUser::HasAnyInteractionsAvailable

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 109 · prototype

```
UE_API bool USocialUser::HasAnyInteractionsAvailable() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543226)

<a id="sym-544362"></a>

## USocialUser::GetAllAvailableInteractions

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 110 · prototype

```
UE_API TArray<FSocialInteractionHandle> USocialUser::GetAllAvailableInteractions() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543227)

<a id="sym-544363"></a>

## USocialUser::CanSendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 112 · prototype

```
UE_API bool USocialUser::CanSendFriendInvite(ESocialSubsystem SubsystemType) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543228)

<a id="sym-544364"></a>

## USocialUser::SendFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 113 · prototype

```
UE_API bool USocialUser::SendFriendInvite(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543240)

<a id="sym-544365"></a>

## USocialUser::AcceptFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 114 · prototype

```
UE_API bool USocialUser::AcceptFriendInvite(ESocialSubsystem SocialSubsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543241)

<a id="sym-544366"></a>

## USocialUser::RejectFriendInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 115 · prototype

```
UE_API bool USocialUser::RejectFriendInvite(ESocialSubsystem SocialSubsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543242)

<a id="sym-544367"></a>

## USocialUser::EndFriendship

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 116 · prototype

```
UE_API bool USocialUser::EndFriendship(ESocialSubsystem SocialSubsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543243)

<a id="sym-544368"></a>

## USocialUser::GetAnalyticsContext

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 118 · function

```
TMap<FString,FString> USocialUser::GetAnalyticsContext() const
```

AST · строки 118–118

```
118 Возвращает AnalyticsContext
```

<a id="sym-544369"></a>

## USocialUser::WithContext

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 119 · prototype

```
UE_API void USocialUser::WithContext(const TMap<FString,FString> & InAnalyticsContext,void (* Func)(USocialUser &))
```

[Разбор связанной реализации](symbols-0544.md#sym-543239)

<a id="sym-544370"></a>

## USocialUser::ShowPlatformProfile

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 121 · prototype

```
UE_API bool USocialUser::ShowPlatformProfile()
```

[Разбор связанной реализации](symbols-0544.md#sym-543245)

<a id="sym-544371"></a>

## USocialUser::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 123 · prototype

```
UE_API void USocialUser::HandlePartyInviteReceived(const IOnlinePartyJoinInfo & Invite)
```

[Разбор связанной реализации](symbols-0544.md#sym-543246)

<a id="sym-544372"></a>

## USocialUser::HandlePartyInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 124 · prototype

```
UE_API void USocialUser::HandlePartyInviteRemoved(const IOnlinePartyJoinInfo & Invite,EPartyInvitationRemovedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543247)

<a id="sym-544373"></a>

## USocialUser::CanRequestToJoin

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 126 · function

```
bool USocialUser::CanRequestToJoin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-544374"></a>

## USocialUser::HasRequestedToJoinUs

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 127 · function

```
bool USocialUser::HasRequestedToJoinUs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-544375"></a>

## USocialUser::HandleRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 128 · prototype

```
UE_API void USocialUser::HandleRequestToJoinReceived(const IOnlinePartyRequestToJoinInfo & Request)
```

[Разбор связанной реализации](symbols-0544.md#sym-543248)

<a id="sym-544376"></a>

## USocialUser::HandleRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 129 · prototype

```
UE_API void USocialUser::HandleRequestToJoinRemoved(const IOnlinePartyRequestToJoinInfo & Request,EPartyRequestToJoinRemovedReason Reason)
```

[Разбор связанной реализации](symbols-0544.md#sym-543249)

<a id="sym-544377"></a>

## USocialUser::RequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 131 · prototype

```
UE_API void USocialUser::RequestToJoinParty(const FName & JoinMethod)
```

[Разбор связанной реализации](symbols-0544.md#sym-543250)

<a id="sym-544378"></a>

## USocialUser::AcceptRequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 132 · prototype

```
UE_API void USocialUser::AcceptRequestToJoinParty() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543252)

<a id="sym-544379"></a>

## USocialUser::DismissRequestToJoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 133 · prototype

```
UE_API void USocialUser::DismissRequestToJoinParty() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543253)

<a id="sym-544380"></a>

## USocialUser::HandlePartyRequestToJoinSent

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 135 · prototype

```
UE_API void USocialUser::HandlePartyRequestToJoinSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & PartyLeaderId,const FDateTime & ExpiresAt,const ERequestToJoinPartyCompletionResult Result,FName JoinMethod,FString Metadata)
```

[Разбор связанной реализации](symbols-0544.md#sym-543254)

<a id="sym-544381"></a>

## USocialUser::HandlePartyRequestToJoinSent

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 138 · prototype

```
UE_API void USocialUser::HandlePartyRequestToJoinSent(const FUniqueNetId & LocalUserId,const FUniqueNetId & PartyLeaderId,const FDateTime & ExpiresAt,const ERequestToJoinPartyCompletionResult Result,FName JoinMethod)
```

[Разбор связанной реализации](symbols-0544.md#sym-543255)

<a id="sym-544382"></a>

## USocialUser::GetPartyJoinInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 140 · prototype

```
UE_API IOnlinePartyJoinInfoConstPtr USocialUser::GetPartyJoinInfo(const FOnlinePartyTypeId & PartyTypeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-544383"></a>

## USocialUser::HasSentPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 142 · prototype

```
UE_API bool USocialUser::HasSentPartyInvite(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543257)

<a id="sym-544384"></a>

## USocialUser::CheckPartyJoinability

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 143 · prototype

```
UE_API FJoinPartyResult USocialUser::CheckPartyJoinability(const FOnlinePartyTypeId & PartyTypeId,bool bCheckPlatformSession=true) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543244)

<a id="sym-544385"></a>

## USocialUser::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 145 · prototype

```
UE_API void USocialUser::JoinParty(const FOnlinePartyTypeId & PartyTypeId,const FName & JoinMethod) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543229)

<a id="sym-544386"></a>

## USocialUser::RejectPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 146 · prototype

```
UE_API void USocialUser::RejectPartyInvite(const FOnlinePartyTypeId & PartyTypeId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543231)

<a id="sym-544387"></a>

## USocialUser::HasBeenInvitedToParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 148 · prototype

```
UE_API bool USocialUser::HasBeenInvitedToParty(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543232)

<a id="sym-544388"></a>

## USocialUser::CanInviteToParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 149 · prototype

```
UE_API bool USocialUser::CanInviteToParty(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543233)

<a id="sym-544389"></a>

## USocialUser::InviteToParty

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 150 · prototype

```
UE_API bool USocialUser::InviteToParty(const FOnlinePartyTypeId & PartyTypeId,const ESocialPartyInviteMethod InviteMethod=ESocialPartyInviteMethod::Other,const FString & MetaData=FString ()) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543234)

<a id="sym-544390"></a>

## USocialUser::BlockUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 152 · prototype

```
UE_API bool USocialUser::BlockUser(ESocialSubsystem Subsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543235)

<a id="sym-544391"></a>

## USocialUser::UnblockUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 153 · prototype

```
UE_API bool USocialUser::UnblockUser(ESocialSubsystem Subsystem) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543236)

<a id="sym-544392"></a>

## USocialUser::GetPartyMember

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 155 · prototype

```
UE_API UPartyMember * USocialUser::GetPartyMember(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543237)

<a id="sym-544393"></a>

## USocialUser::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 157 · prototype

```
USocialUser::DECLARE_EVENT_OneParam(USocialUser,FOnNicknameChanged,const FText &)
```

Явное объявление · строки 157–157

```
Объявляет событие. Аргументы объявления — (USocialUser,FOnNicknameChanged,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-544394"></a>

## USocialUser::OnSetNicknameCompleted

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 158 · function

```
FOnNicknameChanged & USocialUser::OnSetNicknameCompleted() const
```

Границы Ctags · строки 158–158

```
158 Возвращает OnSetNicknameCompletedEvent
```

<a id="sym-544395"></a>

## USocialUser::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 160 · prototype

```
USocialUser::DECLARE_EVENT(USocialUser,FPartyInviteResponseEvent)
```

Явное объявление · строки 160–160

```
Объявляет событие. Аргументы объявления — (USocialUser,FPartyInviteResponseEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-544396"></a>

## USocialUser::OnPartyInviteAccepted

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 161 · function

```
FPartyInviteResponseEvent & USocialUser::OnPartyInviteAccepted() const
```

Границы Ctags · строки 161–161

```
161 Возвращает OnPartyInviteAcceptedEvent
```

<a id="sym-544397"></a>

## USocialUser::OnPartyInviteRejected

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 162 · function

```
FPartyInviteResponseEvent & USocialUser::OnPartyInviteRejected() const
```

Границы Ctags · строки 162–162

```
162 Возвращает OnPartyInviteRejectedEvent
```

<a id="sym-544398"></a>

## USocialUser::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 164 · function

```
USocialUser::DECLARE_EVENT_OneParam(USocialUser,FOnUserPresenceChanged,ESocialSubsystem)
```

Границы Ctags · строки 164–165

```
165 Возвращает OnUserPresenceChangedEvent
```

<a id="sym-544399"></a>

## USocialUser::DECLARE_EVENT

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 169 · function

```
USocialUser::DECLARE_EVENT(USocialUser,FOnUserGameSpecificStatusChanged)
```

Границы Ctags · строки 169–170

```
170 Возвращает OnUserGameSpecificStatusChangedEvent
```

<a id="sym-544400"></a>

## USocialUser::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 172 · function

```
USocialUser::DECLARE_EVENT_OneParam(USocialUser,FOnFriendRemoved,ESocialSubsystem)
```

Границы Ctags · строки 172–173

```
173 Возвращает OnFriendRemovedEvent
```

<a id="sym-544401"></a>

## USocialUser::OnFriendInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 174 · function

```
FOnFriendRemoved & USocialUser::OnFriendInviteRemoved() const
```

Границы Ctags · строки 174–174

```
174 Возвращает OnFriendInviteRemovedEvent
```

<a id="sym-544402"></a>

## USocialUser::DECLARE_EVENT_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 176 · function

```
USocialUser::DECLARE_EVENT_TwoParams(USocialUser,FOnBlockedStatusChanged,ESocialSubsystem,bool)
```

Границы Ctags · строки 176–177

```
177 Возвращает OnBlockedStatusChangedEvent
```

<a id="sym-544403"></a>

## USocialUser::DECLARE_EVENT_ThreeParams

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 179 · function

```
USocialUser::DECLARE_EVENT_ThreeParams(USocialUser,FOnSubsystemIdEstablished,USocialUser &,ESocialSubsystem,const FUniqueNetIdRepl &)
```

Границы Ctags · строки 179–180

```
180 Возвращает OnSubsystemIdEstablishedEvent
```

<a id="sym-544404"></a>

## USocialUser::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 184 · prototype

```
UE_API FString USocialUser::ToDebugString() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543238)

<a id="sym-544405"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 186 · prototype

```
UE_API void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineFriend> & FriendInfo,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543266)

<a id="sym-544406"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 187 · prototype

```
UE_API void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineBlockedPlayer> & BlockedPlayerInfo,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543267)

<a id="sym-544407"></a>

## USocialUser::EstablishOssInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 188 · prototype

```
UE_API void USocialUser::EstablishOssInfo(const TSharedRef<FOnlineRecentPlayer> & RecentPlayerInfo,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543268)

<a id="sym-544408"></a>

## USocialUser::InitLocalUser

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 191 · prototype

```
UE_API void USocialUser::InitLocalUser()
```

[Разбор связанной реализации](symbols-0544.md#sym-543185)

<a id="sym-544409"></a>

## USocialUser::Initialize

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 192 · prototype

```
UE_API void USocialUser::Initialize(const FUniqueNetIdRepl & PrimaryId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543186)

<a id="sym-544410"></a>

## USocialUser::NotifyPresenceChanged

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 194 · prototype

```
UE_API void USocialUser::NotifyPresenceChanged(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543274)

<a id="sym-544411"></a>

## USocialUser::NotifyUserUnblocked

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 195 · prototype

```
UE_API void USocialUser::NotifyUserUnblocked(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543263)

<a id="sym-544412"></a>

## USocialUser::NotifyFriendInviteRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 196 · prototype

```
UE_API void USocialUser::NotifyFriendInviteRemoved(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543264)

<a id="sym-544413"></a>

## USocialUser::NotifyUserUnfriended

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 197 · prototype

```
UE_API void USocialUser::NotifyUserUnfriended(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543265)

<a id="sym-544414"></a>

## USocialUser::Debug_RandomizePresence

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 200 · prototype

```
UE_API void USocialUser::Debug_RandomizePresence()
```

[Разбор связанной реализации](symbols-0544.md#sym-543269)

<a id="sym-544415"></a>

## USocialUser::OnPresenceChangedInternalV2

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 207 · prototype

```
UE_API void USocialUser::OnPresenceChangedInternalV2(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543270)

<a id="sym-544416"></a>

## USocialUser::OnPresenceChangedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 208 · prototype

```
UE_API void USocialUser::OnPresenceChangedInternal(ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543271)

<a id="sym-544417"></a>

## USocialUser::OnPartyInviteAcceptedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 209 · prototype

```
UE_API void USocialUser::OnPartyInviteAcceptedInternal(const FOnlinePartyTypeId & PartyTypeId,const IOnlinePartyJoinInfo & Invite) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543272)

<a id="sym-544418"></a>

## USocialUser::OnPartyInviteRejectedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 210 · prototype

```
UE_API void USocialUser::OnPartyInviteRejectedInternal(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543273)

<a id="sym-544419"></a>

## USocialUser::HandleSetNicknameComplete

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 211 · prototype

```
UE_API void USocialUser::HandleSetNicknameComplete(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0544.md#sym-543283)

<a id="sym-544420"></a>

## USocialUser::SetSubsystemId

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 212 · prototype

```
UE_API void USocialUser::SetSubsystemId(ESocialSubsystem SubsystemType,const FUniqueNetIdRepl & SubsystemId)
```

[Разбор связанной реализации](symbols-0544.md#sym-543275)

<a id="sym-544421"></a>

## USocialUser::OnPartyInviteAcceptedInternal

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 215 · function

```
void USocialUser::OnPartyInviteAcceptedInternal(const FOnlinePartyTypeId & PartyTypeId) const
```

Границы Ctags · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-544422"></a>

## USocialUser::GetRequestToJoinMetadata

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 217 · prototype

```
UE_API FString USocialUser::GetRequestToJoinMetadata(const FString & ExistingMetadata)
```

[Разбор связанной реализации](symbols-0544.md#sym-543251)

<a id="sym-544423"></a>

## USocialUser::NotifyRequestToJoinReceived

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 218 · function

```
void USocialUser::NotifyRequestToJoinReceived(const IOnlinePartyRequestToJoinInfo & Request)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-544424"></a>

## USocialUser::NotifyRequestToJoinRemoved

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 219 · function

```
void USocialUser::NotifyRequestToJoinRemoved(const IOnlinePartyRequestToJoinInfo & Request,EPartyRequestToJoinRemovedReason Reason)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-544425"></a>

## USocialUser::GetSentPartyInvite

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 223 · prototype

```
UE_API IOnlinePartyJoinInfoConstPtr USocialUser::GetSentPartyInvite(const FOnlinePartyTypeId & PartyTypeId) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543258)

<a id="sym-544426"></a>

## USocialUser::TryBroadcastInitializationComplete

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 224 · prototype

```
UE_API void USocialUser::TryBroadcastInitializationComplete()
```

[Разбор связанной реализации](symbols-0544.md#sym-543195)

<a id="sym-544427"></a>

## USocialUser::FSubsystemUserInfo::FSubsystemUserInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 228 · function

```
USocialUser::FSubsystemUserInfo::FSubsystemUserInfo(const FUniqueNetIdRepl & InUserId)
```

AST · строки 228–230

```
229 Инициализирует — : UserId(InUserId)
230 Пустое тело функции.
```

<a id="sym-544428"></a>

## USocialUser::FSubsystemUserInfo::IsValid

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 232 · prototype

```
bool USocialUser::FSubsystemUserInfo::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-544429"></a>

## USocialUser::FSubsystemUserInfo::GetUserId

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 233 · function

```
const FUniqueNetIdRepl & USocialUser::FSubsystemUserInfo::GetUserId() const
```

Границы Ctags · строки 233–233

```
233 Возвращает UserId
```

<a id="sym-544430"></a>

## USocialUser::FSubsystemUserInfo::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 234 · function

```
FString USocialUser::FSubsystemUserInfo::GetDisplayName() const
```

AST · строки 234–234

```
234 Возвращает UserInfo.IsValid() ? UserInfo.Pin()->GetDisplayName() : TEXT("")
```

<a id="sym-544431"></a>

## USocialUser::FSubsystemUserInfo::IsFriend

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 235 · function

```
bool USocialUser::FSubsystemUserInfo::IsFriend() const
```

AST · строки 235–235

```
235 Возвращает GetFriendInviteStatus() == EInviteStatus::Accepted
```

<a id="sym-544432"></a>

## USocialUser::FSubsystemUserInfo::IsBlocked

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 236 · function

```
bool USocialUser::FSubsystemUserInfo::IsBlocked() const
```

AST · строки 236–236

```
236 Возвращает BlockedPlayerInfo.IsValid() || GetFriendInviteStatus() == EInviteStatus::Blocked
```

<a id="sym-544433"></a>

## USocialUser::FSubsystemUserInfo::GetFriendInviteStatus

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 237 · function

```
EInviteStatus::Type USocialUser::FSubsystemUserInfo::GetFriendInviteStatus() const
```

AST · строки 237–237

```
237 Возвращает FriendInfo.IsValid() ? FriendInfo.Pin()->GetInviteStatus() : EInviteStatus::Unknown
```

<a id="sym-544434"></a>

## USocialUser::FSubsystemUserInfo::HasValidPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 238 · function

```
bool USocialUser::FSubsystemUserInfo::HasValidPresenceInfo() const
```

Возвращает результат IsFriend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает IsFriend()
```

<a id="sym-544435"></a>

## USocialUser::FSubsystemUserInfo::GetPresenceInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 239 · prototype

```
const FOnlineUserPresence * USocialUser::FSubsystemUserInfo::GetPresenceInfo() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543182)

<a id="sym-544436"></a>

## USocialUser::GetSubsystemUserInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 249 · function

```
const FSubsystemUserInfo * USocialUser::GetSubsystemUserInfo(ESocialSubsystem Subsystem) const
```

Возвращает результат SubsystemInfoByType.Find с аргументами Subsystem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает SubsystemInfoByType.Find(Subsystem)
```

<a id="sym-544437"></a>

## USocialUser::SetUserInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 251 · prototype

```
UE_API void USocialUser::SetUserInfo(ESocialSubsystem SubsystemType,const TSharedRef<FOnlineUser> & UserInfo)
```

[Разбор связанной реализации](symbols-0544.md#sym-543278)

<a id="sym-544438"></a>

## USocialUser::SetupCommonAccount

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 254 · prototype

```
UE_API TFuture<void> USocialUser::SetupCommonAccount()
```

[Разбор связанной реализации](symbols-0544.md#sym-543279)

Комментарий исходника

```
This method should be extended in derived classes to asynchronously set up the correct CommonAccount state for the given social user.
```

<a id="sym-544439"></a>

## USocialUser::ShouldSpecifyDisplayNameServicesProvider

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 256 · prototype

```
UE_API bool USocialUser::ShouldSpecifyDisplayNameServicesProvider(const FSubsystemUserInfo * SubsystemInfo) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543280)

Комментарий исходника

```
This method should be extended in derived classes to make any additional subsystem user info checks needed that might modify the services provider used in GetDisplayName
```

<a id="sym-544440"></a>

## USocialUser::GetDisplayNameOnlinePlatformTypeFromUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 257 · prototype

```
UE_API UE::Online::EOnlinePlatformType USocialUser::GetDisplayNameOnlinePlatformTypeFromUserPlatform(const FString & UserCurrentPlatformStr) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543199)

<a id="sym-544441"></a>

## USocialUser::ShouldReadUserInfoFromOnlineServices

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 259 · prototype

```
UE_API bool USocialUser::ShouldReadUserInfoFromOnlineServices() const
```

[Разбор связанной реализации](symbols-0544.md#sym-543198)

<a id="sym-544442"></a>

## USocialUser::HandleQueryUserInfoComplete

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 262 · prototype

```
UE_API void USocialUser::HandleQueryUserInfoComplete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const TSharedPtr<FOnlineUser> & UserInfo)
```

[Разбор связанной реализации](symbols-0544.md#sym-543281)

<a id="sym-544443"></a>

## USocialUser::HandleQueryUserInfoV2Complete

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 263 · prototype

```
UE_API void USocialUser::HandleQueryUserInfoV2Complete(ESocialSubsystem SubsystemType,bool bWasSuccessful,const TValueOrError<TSharedRef<UE::Online::FUserInfo>,UE::Online::FOnlineError> & Result)
```

[Разбор связанной реализации](symbols-0544.md#sym-543282)

<a id="sym-544444"></a>

## USocialUser::SanitizePresenceString

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 265 · prototype

```
UE_API FString USocialUser::SanitizePresenceString(FString InString) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543284)

<a id="sym-544445"></a>

## USocialUser::FindOrCreateSubsystemInfo

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 269 · prototype

```
UE_API FSubsystemUserInfo & USocialUser::FindOrCreateSubsystemInfo(const FUniqueNetIdRepl & SubsystemId,ESocialSubsystem SubsystemType)
```

[Разбор связанной реализации](symbols-0544.md#sym-543197)

<a id="sym-544446"></a>

## USocialUser::FinishInitialization

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 272 · prototype

```
UE_API void USocialUser::FinishInitialization()
```

[Разбор связанной реализации](symbols-0544.md#sym-543196)

<a id="sym-544447"></a>

## USocialUser::OnJoinPartyComplete

Plugins/Online/OnlineFramework/Source/Party/Public/User/SocialUser.h, строка 274 · prototype

```
UE_API void USocialUser::OnJoinPartyComplete(const FJoinPartyResult & JoinPartyResult,FOnlinePartyTypeId PartyTypeId,IOnlinePartyJoinInfoConstPtr SentInvite) const
```

[Разбор связанной реализации](symbols-0544.md#sym-543230)

<a id="sym-544448"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogPatchCheck)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-544449"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 17 · function

```
const TCHAR * LexToString(EPatchCheckResult Value)
```

AST · строки 17–27

```
19 Выбор ветви — switch (Value)
21   Ветка EPatchCheckResult::NoPatchRequired
21     Возвращает TEXT("NoPatchRequired")
22   Ветка EPatchCheckResult::PatchRequired
22     Возвращает TEXT("PatchRequired")
23   Ветка EPatchCheckResult::NoLoggedInUser
23     Возвращает TEXT("NoLoggedInUser")
24   Ветка default
24     Вызывает checkNoEntry()
25   Ветка EPatchCheckResult::PatchCheckFailure
25     Возвращает TEXT("PatchCheckFailure")
```

<a id="sym-544450"></a>

## FPatchCheck::Get

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 29 · function

```
FPatchCheck & FPatchCheck::Get()
```

Границы Ctags · строки 29–60

```
31 Объявляет — static IPatchCheckModule* ConfiguredModule = nullptr;
33 Если (ConfiguredModule && ConfiguredModule->GetPatchCheck())
35   Возвращает *ConfiguredModule->GetPatchCheck()
38 Объявляет — FString ModuleName;
39 Если (GConfig->GetString(TEXT("PatchCheck"), TEXT("ModuleName"), ModuleName, GEngineIni))
41   Если (FModuleManager::Get().ModuleExists(*ModuleName))
43     Записывает в ConfiguredModule значение FModuleManager::LoadModulePtr<IPatchCheckModule>(*ModuleName)
46   Если (ConfiguredModule && ConfiguredModule->GetPatchCheck())
48     Возвращает *ConfiguredModule->GetPatchCheck()
50   Иначе
53     Вызывает ensureMsgf(false, TEXT("FPatchCheck: Couldn't find module with Name %s, using default"), ModuleName.IsEmpty() ? TEXT("None") : *ModuleName)
58 Записывает в ConfiguredModule значение &FModuleManager::LoadModuleChecked<IPatchCheckModule>(TEXT("PatchCheck"))
59 Возвращает *ConfiguredModule->MakePatchCheck()
```

<a id="sym-544451"></a>

## FPatchCheck::~FPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 62 · function

```
FPatchCheck::~FPatchCheck()
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-544452"></a>

## FPatchCheck::FPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 67 · function

```
FPatchCheck::FPatchCheck()
```

Передаёт управление RefreshConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RefreshConfig()
```

<a id="sym-544453"></a>

## FPatchCheck::RefreshConfig

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 72 · function

```
void FPatchCheck::RefreshConfig()
```

AST · строки 72–96

```
74 Если (!GConfig->GetBool(TEXT("PatchCheck"), TEXT("bCheckPlatformOSSForUpdate"), bCheckPlatformOSSForUpdate, GEngineIni))
77   Если (GConfig->GetBool(TEXT("/Script/Hotfix.UpdateManager"), TEXT("bCheckPlatformOSSForUpdate"), bCheckPlatformOSSForUpdate, GEngineIni))
79     Вызывает ensureMsgf(false, TEXT("UpdateManager::bCheckPlatformOSSForUpdate is deprecated, Set FPatchCheck::bCheckPlatformOSSForUpdate using section [PatchCheck] instead."))
83 Если (!GConfig->GetBool(TEXT("PatchCheck"), TEXT("bCheckOSSForUpdate"), bCheckOSSForUpdate, GEngineIni))
86   Если (GConfig->GetBool(TEXT("/Script/Hotfix.UpdateManager"), TEXT("bCheckOSSForUpdate"), bCheckOSSForUpdate, GEngineIni))
88     Вызывает ensureMsgf(false, TEXT("UpdateManager::bCheckOSSForUpdate is deprecated, Set FPatchCheck::bCheckOSSForUpdate using section [PatchCheck] instead."))
92 Вызывает GConfig->GetBool(TEXT("PatchCheck"), TEXT("bPlatformEnvironmentDetectionEnabled"), bPlatformEnvironmentDetectionEnabled, GEngineIni)
94 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s] [bCheckPlatformOSSForUpdate=%ls], [bCheckOSSForUpdate=%ls], [bPlatformEnvironmentDetectionEnabled=%ls]", __FUNCTION__, *LexToString(bCheckPlatformOSSForUpdate), *LexToString(bCheckOSSForUpdate), *LexToString(bPlatformEnvironmentDetectionEnabled))
```

<a id="sym-544454"></a>

## FPatchCheck::OnDetectPlatformEnvironmentComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 98 · function

```
void FPatchCheck::OnDetectPlatformEnvironmentComplete(const FOnlineError & Result)
```

AST · строки 98–134

```
100 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s] [Result=%ls]", __FUNCTION__, *Result.ToLogString())
101 Если (TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin())
103   Вызывает StrongStats->OnPatchCheckStep_DetectEnvironmentComplete(Result.WasSuccessful(), Result.ToLogString())
106 Если (Result.WasSuccessful())
108   Записывает в bPlatformEnvironmentDetected значение true
109   Вызывает HandleOSSPatchCheck()
111 Иначе
113   Если (Result.GetErrorCode().Contains(TEXT("getUserAccessCode failed : 0x8055000f"), ESearchCase::IgnoreCase))
115     Вызывает UE_LOGF(LogPatchCheck, Warning, "[%s] Failed to complete login because patch is required", __FUNCTION__)
116     Вызывает PatchCheckComplete(EPatchCheckResult::PatchRequired)
118   Иначе
120     Если (Result.GetErrorCode().Contains(TEXT("com.epicgames.identity.notloggedin"), ESearchCase::IgnoreCase))
122       Вызывает UE_LOGF(LogPatchCheck, Warning, "[%s] Failed to detect online environment for the platform, no user signed in", __FUNCTION__)
123       Вызывает PatchCheckComplete(EPatchCheckResult::NoLoggedInUser)
125     Иначе
128       Вызывает UE_LOGF(LogPatchCheck, Warning, "[%s] Failed to detect online environment for the platform", __FUNCTION__)
129       Записывает в bPlatformEnvironmentDetected значение true
130       Вызывает HandleOSSPatchCheck()
```

<a id="sym-544455"></a>

## FPatchCheck::StartPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 136 · function

```
void FPatchCheck::StartPatchCheck()
```

AST · строки 136–167

```
138 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s] [bIsCheckInProgress=%ls], [bPlatformEnvironmentDetectionEnabled=%ls], [bPlatformEnvironmentDetected=%ls]", __FUNCTION__, *LexToString(bIsCheckInProgress), *LexToString(bPlatformEnvironmentDetectionEnabled), *LexToString(bPlatformEnvironmentDetected))
140 Если (bIsCheckInProgress)
141   Завершает вызов без значения
143 Вызывает RefreshConfig()
145 Объявляет — TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin();
146 Если (StrongStats)
148   Вызывает StrongStats->OnPatchCheckStarted()
151 Если (bPlatformEnvironmentDetectionEnabled && !bPlatformEnvironmentDetected)
153   Если (StrongStats)
155     Вызывает StrongStats->OnPatchCheckStep_DetectEnvironmentStarted()
158   Ветка препроцессора — #if PATCH_CHECK_PLATFORM_ENVIRONMENT_DETECTION
159     Если (DetectPlatformEnvironment())
161       Завершает вызов без значения
166 Вызывает HandleOSSPatchCheck()
```

<a id="sym-544456"></a>

## FPatchCheck::HandleOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 169 · function

```
void FPatchCheck::HandleOSSPatchCheck()
```

AST · строки 169–186

```
171 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s]", __FUNCTION__)
172 Если (bCheckPlatformOSSForUpdate && IOnlineSubsystem::GetByPlatform() != nullptr)
174   Записывает в bIsCheckInProgress значение true
175   Вызывает StartPlatformOSSPatchCheck()
177 Иначе
177   Если (bCheckOSSForUpdate)
179     Записывает в bIsCheckInProgress значение true
180     Вызывает StartOSSPatchCheck()
182   Иначе
184     Вызывает UE_LOGF(LogPatchCheck, Warning, "Patch check disabled for both Platform and Default OSS")
```

<a id="sym-544457"></a>

## FPatchCheck::AddEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 188 · function

```
void FPatchCheck::AddEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag,FEnvironmentWantsPatchCheck Delegate)
```

AST · строки 188–191

```
190 Вызывает BackCompatEnvironmentWantsPatchCheckDelegates.Emplace(Tag, MoveTemp(Delegate))
```

<a id="sym-544458"></a>

## FPatchCheck::RemoveEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 193 · function

```
void FPatchCheck::RemoveEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag)
```

Передаёт управление BackCompatEnvironmentWantsPatchCheckDelegates.Remove с аргументами Tag. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает BackCompatEnvironmentWantsPatchCheckDelegates.Remove(Tag)
```

<a id="sym-544459"></a>

## FPatchCheck::RegisterStatsCollector

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 198 · function

```
void FPatchCheck::RegisterStatsCollector(const TSharedPtr<IPatchCheckStatsCollector> & InStats)
```

Выполняет присваивание Stats из InStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в Stats значение InStats
```

<a id="sym-544460"></a>

## FPatchCheck::StartPlatformOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 203 · function

```
void FPatchCheck::StartPlatformOSSPatchCheck()
```

AST · строки 203–244

```
205 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s]", __FUNCTION__)
206 Если (TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin())
208   Вызывает StrongStats->OnPatchCheckStep_CheckPlatformPatchStarted()
211 Объявляет — EPatchCheckResult PatchResult = EPatchCheckResult::PatchCheckFailure;
212 Объявляет — bool bStarted = false;
214 Объявляет — IOnlineSubsystem* PlatformOnlineSub = IOnlineSubsystem::GetByPlatform();
215 Вызывает check(PlatformOnlineSub)
216 Объявляет — IOnlineIdentityPtr PlatformOnlineIdentity = PlatformOnlineSub->GetIdentityInterface();
217 Если (PlatformOnlineIdentity.IsValid())
219   Объявляет — FUniqueNetIdPtr UserId = GetFirstSignedInUser(PlatformOnlineIdentity);
220   Ветка препроцессора — #if !PATCH_CHECK_PRIVILEGE_MUST_BE_LOGGED_IN
222     Объявляет — const bool bCanCheckPlayOnlinePrivilege = UserId.IsValid() && (PlatformOnlineIdentity->GetLoginStatus(*UserId) != ELoginStatus::NotLoggedIn);
223     Ветка препроцессора — #else
224       Объявляет — const bool bCanCheckPlayOnlinePrivilege = UserId.IsValid() && (PlatformOnlineIdentity->GetLoginStatus(*UserId) == ELoginStatus::LoggedIn);
226   Если (bCanCheckPlayOnlinePrivilege)
228     Записывает в bStarted значение true
229     Вызывает PlatformOnlineIdentity->GetUserPrivilege(*UserId, EUserPrivileges::CanPlayOnline, IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateRaw(this, &FPatchCheck::OnCheckForPatchComplete, true))
232   Иначе
234     Вызывает UE_LOGF(LogPatchCheck, Warning, "No valid platform user id when starting patch check!")
235     Записывает в PatchResult значение EPatchCheckResult::NoLoggedInUser
239 Если (!bStarted)
242   Вызывает PatchCheckComplete(PatchResult)
```

<a id="sym-544461"></a>

## FPatchCheck::StartOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 246 · function

```
void FPatchCheck::StartOSSPatchCheck()
```

AST · строки 246–286

```
248 Объявляет — const bool bSkipPatchCheck = SkipPatchCheck();
249 Вызывает UE_LOGF(LogPatchCheck, Verbose, "[%s] [bSkipPatchCheck=%ls]", __FUNCTION__, *LexToString(bSkipPatchCheck))
250 Если (TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin())
252   Вызывает StrongStats->OnPatchCheckStep_CheckOnlineServicePatchStarted()
255 Если (bSkipPatchCheck)
258   Вызывает PatchCheckComplete(EPatchCheckResult::NoPatchRequired)
260 Иначе
262   Объявляет — EPatchCheckResult PatchResult = EPatchCheckResult::PatchCheckFailure;
263   Объявляет — bool bStarted = false;
267   Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface();
268   Если (IdentityInt.IsValid())
271     Объявляет — FUniqueNetIdPtr UserId = IdentityInt->CreateUniquePlayerId(TEXT("InvalidUser"));
272     Если (UserId.IsValid())
274       Записывает в bStarted значение true
275       Вызывает IdentityInt->GetUserPrivilege(*UserId, EUserPrivileges::CanPlayOnline, IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateRaw(this, &FPatchCheck::OnCheckForPatchComplete, false))
280   Если (!bStarted)
283     Вызывает PatchCheckComplete(PatchResult)
```

<a id="sym-544462"></a>

## FPatchCheck::EnvironmentWantsPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 288 · function

```
bool FPatchCheck::EnvironmentWantsPatchCheck() const
```

AST · строки 288–302

```
290 Если (BackCompatEnvironmentWantsPatchCheckDelegates.Num() > 0)
292   Перебор — for (const TPair<FName, FEnvironmentWantsPatchCheck>& Pair : BackCompatEnvironmentWantsPatchCheckDelegates)
294     Если (Pair.Value.IsBound() && Pair.Value.Execute())
296       Возвращает true
301 Возвращает false
```

<a id="sym-544463"></a>

## FPatchCheck::EditorWantsPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 304 · function

```
bool FPatchCheck::EditorWantsPatchCheck() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 304–307

```
306 Возвращает false
```

<a id="sym-544464"></a>

## FPatchCheck::SkipPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 309 · function

```
bool FPatchCheck::SkipPatchCheck() const
```

AST · строки 309–335

```
312 Объявляет — const bool bEnvironmentWantsPatchCheck = EnvironmentWantsPatchCheck();
315 Объявляет — const bool bForcePatchCheck = FParse::Param(FCommandLine::Get(), TEXT("ForcePatchCheck"));
318 Объявляет — const bool bEditorWantsPatchCheck = EditorWantsPatchCheck();
319 Объявляет — const bool bSkipDueToEditor = UE_EDITOR && !bEditorWantsPatchCheck;
322 Объявляет — const bool bSkipDueToDedicatedServer = IsRunningDedicatedServer();
325 Объявляет — const bool bSkipDueToUnattended = FApp::IsUnattended();
328 Объявляет — const bool bForceSkipCheck = FParse::Param(FCommandLine::Get(), TEXT("SkipPatchCheck"));
329 Объявляет — const bool bSkipPatchCheck = !bForcePatchCheck && (!bEnvironmentWantsPatchCheck || bSkipDueToEditor || bSkipDueToDedicatedServer || bForceSkipCheck || bSkipDueToUnattended);
331 Вызывает UE_LOGF(LogPatchCheck, VeryVerbose, "[%s] [bSkipPatchCheck=%ls], [bForcePatchCheck=%ls], [bEnvironmentWantsPatchCheck=%ls], [bSkipDueToEditor=%ls], [bSkipDueToDedicatedServer=%ls], [bForceSkipCheck=%ls], [bSkipDueToUnattended=%ls]", __FUNCTION__, *LexToString(bSkipPatchCheck), *LexToString(bForcePatchCheck), *LexToString(bEnvironmentWantsPatchCheck), *LexToString(bSkipDueToEditor), *LexToString(bSkipDueToDedicatedServer), *LexToString(bForceSkipCheck), *LexToString(bSkipDueToUnattended))
334 Возвращает bSkipPatchCheck
```

<a id="sym-544465"></a>

## TranslatePatchCheckResult

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 337 · function

```
EPatchCheckResult TranslatePatchCheckResult(uint32 PrivilegeResult)
```

AST · строки 337–359

```
339 Объявляет — EPatchCheckResult Result = EPatchCheckResult::NoPatchRequired;
341 Если (PrivilegeResult & (uint32)IOnlineIdentity::EPrivilegeResults::RequiredSystemUpdate)
343   Записывает в Result значение EPatchCheckResult::PatchRequired
345 Иначе
345   Если (PrivilegeResult & (uint32)IOnlineIdentity::EPrivilegeResults::RequiredPatchAvailable)
347     Записывает в Result значение EPatchCheckResult::PatchRequired
349   Иначе
349     Если (PrivilegeResult & ((uint32)IOnlineIdentity::EPrivilegeResults::UserNotLoggedIn | (uint32)IOnlineIdentity::EPrivilegeResults::UserNotFound))
351       Записывает в Result значение EPatchCheckResult::NoLoggedInUser
353     Иначе
353       Если (PrivilegeResult & (uint32)IOnlineIdentity::EPrivilegeResults::GenericFailure)
355         Записывает в Result значение EPatchCheckResult::PatchCheckFailure
358 Возвращает Result
```

<a id="sym-544466"></a>

## FPatchCheck::OnCheckForPatchComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 361 · function

```
void FPatchCheck::OnCheckForPatchComplete(const FUniqueNetId & UniqueId,EUserPrivileges::Type Privilege,uint32 PrivilegeResult,bool bConsoleCheck)
```

AST · строки 361–430

```
363 Объявляет — EPatchCheckResult Result = Privilege == EUserPrivileges::CanPlayOnline ? TranslatePatchCheckResult(PrivilegeResult) : EPatchCheckResult::NoPatchRequired;
365 Ветка препроцессора — #if !UE_BUILD_SHIPPING
367   Объявляет — static bool bPatchCheckMockFailure = FParse::Param(FCommandLine::Get(), TEXT("PatchCheckMockFailure"));
368   Если (bPatchCheckMockFailure)
370     Вызывает UE_LOGF(LogPatchCheck, Log, "[%s] Simulating patch check failure.", __FUNCTION__)
371     Записывает в Result значение EPatchCheckResult::PatchCheckFailure
375   Объявляет — static bool bPatchCheckMockPatchRequired = FParse::Param(FCommandLine::Get(), TEXT("PatchCheckMockPatchRequired"));
376   Если (bPatchCheckMockPatchRequired)
378     Вызывает UE_LOGF(LogPatchCheck, Log, "[%s] Simulating required patch available.", __FUNCTION__)
379     Записывает в Result значение EPatchCheckResult::PatchRequired
383 Вызывает UE_LOGF(LogPatchCheck, Verbose, "[%s] [Type=%ls], [Privilege=%ls], [PrivilegeResult=%ls], [PrivilegeResultValue=%d], [PatchCheckResult=%ls]", __FUNCTION__, bConsoleCheck ? TEXT("PlatformOSS") : TEXT("DefaultOSS"), *ToDebugString(Privilege), *ToDebugString(static_cast<IOnlineIdentity::EPrivilegeResults>(PrivilegeResult)), PrivilegeResult, LexToString(Result))
387 Если (TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin())
389   Объявляет — const bool bSucceeded = Result == EPatchCheckResult::NoPatchRequired;
390   Если (bConsoleCheck)
392     Вызывает StrongStats->OnPatchCheckStep_CheckPlatformPatchComplete(bSucceeded, LexToString(Result))
394   Иначе
396     Вызывает StrongStats->OnPatchCheckStep_CheckOnlineServicePatchComplete(bSucceeded, LexToString(Result))
401 Объявляет — TOptional<FPreviousSuccessInfo>& PreviousCachedSuccess = bConsoleCheck ? PreviousPlatformSuccess : PreviousOnlineServiceSuccess;
402 Если (Result == EPatchCheckResult::PatchCheckFailure)
404   Если (CVarPatchCheckFailOpenOnError.GetValueOnGameThread())
406     Объявляет — auto GetLastSuccessString = [](const TOptional<FPreviousSuccessInfo>& CachedSuccess) -> FString { return CachedSuccess.IsSet() ? FString::Printf(TEXT("%f seconds ago"), FPlatformTime::Seconds() - CachedSuccess->ResultTime) : TEXT("Never"); };
410     Вызывает UE_LOGF(LogPatchCheck, Log, "[%s] Remapping failure to NoPatchRequired. [Type=%ls], [LastSuccess=%ls]", __FUNCTION__, bConsoleCheck ? TEXT("PlatformOSS") : TEXT("DefaultOSS"), *GetLastSuccessString(PreviousCachedSuccess))
412     Записывает в Result значение EPatchCheckResult::NoPatchRequired
415 Иначе
415   Если (Result == EPatchCheckResult::NoPatchRequired)
418     Объявляет — FPreviousSuccessInfo& SuccessInfo = PreviousCachedSuccess.IsSet() ? *PreviousCachedSuccess : PreviousCachedSuccess.Emplace();
419     Записывает в SuccessInfo.ResultTime значение FPlatformTime::Seconds()
422 Если (bCheckOSSForUpdate && bConsoleCheck && Result == EPatchCheckResult::NoPatchRequired)
425   Вызывает StartOSSPatchCheck()
426   Завершает вызов без значения
429 Вызывает PatchCheckComplete(Result)
```

<a id="sym-544467"></a>

## FPatchCheck::OnCheckForPatchComplete::__anonf4eff9320102

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 407 · function

```
FString FPatchCheck::OnCheckForPatchComplete::__anonf4eff9320102(const TOptional<FPreviousSuccessInfo>& CachedSuccess)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — []
408 Возвращает CachedSuccess.IsSet() ? FString::Printf(TEXT("%f seconds ago"), FPlatformTime::Seconds() - CachedSuccess->ResultTime) : TEXT("Never")
```

<a id="sym-544468"></a>

## FPatchCheck::PatchCheckComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheck.cpp, строка 432 · function

```
void FPatchCheck::PatchCheckComplete(EPatchCheckResult PatchResult)
```

AST · строки 432–443

```
434 Вызывает UE_LOGF(LogPatchCheck, Log, "[%s] [PatchResult=%ls]", __FUNCTION__, LexToString(PatchResult))
435 Если (TSharedPtr<IPatchCheckStatsCollector> StrongStats = Stats.Pin())
437   Вызывает StrongStats->OnPatchCheckComplete(PatchResult)
440 Записывает в LastPatchCheckResult значение PatchResult
441 Вызывает OnComplete.Broadcast(PatchResult)
442 Записывает в bIsCheckInProgress значение false
```

<a id="sym-544469"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/PatchCheck/Private/PatchCheckModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FPatchCheckModule,PatchCheck)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-544470"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPatchCheck,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-544471"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 28 · prototype

```
const TCHAR * LexToString(EPatchCheckResult Value)
```

[Разбор связанной реализации](symbols-0545.md#sym-544449)

<a id="sym-544472"></a>

## IPatchCheckStatsCollector::~IPatchCheckStatsCollector

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 33 · prototype

```
IPatchCheckStatsCollector::~IPatchCheckStatsCollector()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544473"></a>

## IPatchCheckStatsCollector::OnPatchCheckStarted

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 36 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStarted()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544474"></a>

## IPatchCheckStatsCollector::OnPatchCheckComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 37 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckComplete(EPatchCheckResult Result)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544475"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_DetectEnvironmentStarted

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 40 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_DetectEnvironmentStarted()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544476"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_DetectEnvironmentComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 41 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_DetectEnvironmentComplete(bool bSuccess,const FString & Error)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544477"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_CheckPlatformPatchStarted

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 42 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_CheckPlatformPatchStarted()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544478"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_CheckPlatformPatchComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 43 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_CheckPlatformPatchComplete(bool bSuccess,const FString & Error)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544479"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_CheckOnlineServicePatchStarted

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 44 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_CheckOnlineServicePatchStarted()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544480"></a>

## IPatchCheckStatsCollector::OnPatchCheckStep_CheckOnlineServicePatchComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 45 · prototype

```
void IPatchCheckStatsCollector::OnPatchCheckStep_CheckOnlineServicePatchComplete(bool bSuccess,const FString & Error)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544481"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 48 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPatchCheckComplete,EPatchCheckResult)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPatchCheckComplete,EPatchCheckResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544482"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 51 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FEnvironmentWantsPatchCheck)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FEnvironmentWantsPatchCheck). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-544483"></a>

## FPatchCheck::Get

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 56 · prototype

```
UE_API FPatchCheck & FPatchCheck::Get()
```

[Разбор связанной реализации](symbols-0545.md#sym-544450)

<a id="sym-544484"></a>

## FPatchCheck::~FPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 58 · prototype

```
UE_API FPatchCheck::~FPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544451)

<a id="sym-544485"></a>

## FPatchCheck::FPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 61 · prototype

```
UE_API FPatchCheck::FPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544452)

<a id="sym-544486"></a>

## FPatchCheck::FPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 64 · prototype

```
FPatchCheck::FPatchCheck(const FPatchCheck & Other)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-544487"></a>

## FPatchCheck::operator =

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 66 · prototype

```
FPatchCheck & FPatchCheck::operator =(const FPatchCheck & Other)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-544488"></a>

## FPatchCheck::StartPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 69 · prototype

```
UE_API void FPatchCheck::StartPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544455)

<a id="sym-544489"></a>

## FPatchCheck::AddEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 71 · prototype

```
UE_API void FPatchCheck::AddEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag,FEnvironmentWantsPatchCheck Delegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544457)

<a id="sym-544490"></a>

## FPatchCheck::RemoveEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 72 · prototype

```
UE_API void FPatchCheck::RemoveEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag)
```

[Разбор связанной реализации](symbols-0545.md#sym-544458)

<a id="sym-544491"></a>

## FPatchCheck::GetOnComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 74 · function

```
FOnPatchCheckComplete & FPatchCheck::GetOnComplete()
```

Границы Ctags · строки 74–74

```
74 Возвращает OnComplete
```

<a id="sym-544492"></a>

## FPatchCheck::GetLastPatchCheckResult

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 75 · function

```
TOptional<EPatchCheckResult> FPatchCheck::GetLastPatchCheckResult() const
```

AST · строки 75–75

```
75 Возвращает LastPatchCheckResult
```

<a id="sym-544493"></a>

## FPatchCheck::RegisterStatsCollector

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 77 · prototype

```
UE_API void FPatchCheck::RegisterStatsCollector(const TSharedPtr<IPatchCheckStatsCollector> & InStats)
```

[Разбор связанной реализации](symbols-0545.md#sym-544459)

<a id="sym-544494"></a>

## FPatchCheck::RefreshConfig

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 80 · prototype

```
UE_API void FPatchCheck::RefreshConfig()
```

[Разбор связанной реализации](symbols-0545.md#sym-544453)

<a id="sym-544495"></a>

## FPatchCheck::StartPlatformOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 81 · prototype

```
UE_API void FPatchCheck::StartPlatformOSSPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544460)

<a id="sym-544496"></a>

## FPatchCheck::StartOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 82 · prototype

```
UE_API void FPatchCheck::StartOSSPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544461)

<a id="sym-544497"></a>

## FPatchCheck::HandleOSSPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 83 · prototype

```
UE_API void FPatchCheck::HandleOSSPatchCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544456)

<a id="sym-544498"></a>

## FPatchCheck::EnvironmentWantsPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 84 · prototype

```
UE_API bool FPatchCheck::EnvironmentWantsPatchCheck() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544462)

<a id="sym-544499"></a>

## FPatchCheck::EditorWantsPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 85 · prototype

```
UE_API bool FPatchCheck::EditorWantsPatchCheck() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544463)

<a id="sym-544500"></a>

## FPatchCheck::SkipPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 86 · prototype

```
UE_API bool FPatchCheck::SkipPatchCheck() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544464)

<a id="sym-544501"></a>

## FPatchCheck::OnCheckForPatchComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 87 · prototype

```
UE_API void FPatchCheck::OnCheckForPatchComplete(const FUniqueNetId & UniqueId,EUserPrivileges::Type Privilege,uint32 PrivilegeResult,bool bConsoleCheck)
```

[Разбор связанной реализации](symbols-0545.md#sym-544466)

<a id="sym-544502"></a>

## FPatchCheck::PatchCheckComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 88 · prototype

```
UE_API void FPatchCheck::PatchCheckComplete(EPatchCheckResult PatchResult)
```

[Разбор связанной реализации](symbols-0545.md#sym-544468)

<a id="sym-544503"></a>

## FPatchCheck::DetectPlatformEnvironment

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 95 · prototype

```
UE_API bool FPatchCheck::DetectPlatformEnvironment()
```

Комментарий исходника

```
Platform specific implementation of platform environment detection
@return true if the detection began.  false if the detection did not begin and we should continue the checks.
```

<a id="sym-544504"></a>

## FPatchCheck::DetectPlatformEnvironment_OnLoginConsoleComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 100 · prototype

```
UE_API void FPatchCheck::DetectPlatformEnvironment_OnLoginConsoleComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

Комментарий исходника

```
Platform specific callback for logging in on console which is needed for the platform environment detection
```

<a id="sym-544505"></a>

## FPatchCheck::OnDetectPlatformEnvironmentComplete

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheck.h, строка 105 · prototype

```
UE_API void FPatchCheck::OnDetectPlatformEnvironmentComplete(const FOnlineError & Result)
```

[Разбор связанной реализации](symbols-0545.md#sym-544454)

Комментарий исходника

```
Callback when detecting platform environment completes
```

<a id="sym-544506"></a>

## IPatchCheckModule::StartupModule

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheckModule.h, строка 14 · function

```
void IPatchCheckModule::StartupModule()
```

AST · строки 14–24

```
17 Объявляет — FString ModuleName;
18 Вызывает GConfig->GetString(TEXT("PatchCheck"), TEXT("ModuleName"), ModuleName, GEngineIni)
20 Если (FModuleManager::Get().GetModule(*ModuleName) == this)
22   Вызывает MakePatchCheck()
```

<a id="sym-544507"></a>

## IPatchCheckModule::PreUnloadCallback

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheckModule.h, строка 26 · function

```
void IPatchCheckModule::PreUnloadCallback()
```

Выполняет присваивание PatchCheck из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в PatchCheck значение nullptr
```

<a id="sym-544508"></a>

## IPatchCheckModule::MakePatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheckModule.h, строка 31 · prototype

```
FPatchCheck * IPatchCheckModule::MakePatchCheck()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544509"></a>

## IPatchCheckModule::GetPatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheckModule.h, строка 33 · function

```
FPatchCheck * IPatchCheckModule::GetPatchCheck()
```

Возвращает результат PatchCheck.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает PatchCheck.Get()
```

<a id="sym-544510"></a>

## TPatchCheckModule::MakePatchCheck

Plugins/Online/OnlineFramework/Source/PatchCheck/Public/PatchCheckModule.h, строка 46 · function

```
FPatchCheck * TPatchCheckModule::MakePatchCheck()
```

AST · строки 46–53

```
48 Если (PatchCheck == nullptr)
50   Записывает в PatchCheck значение TUniquePtr<PatchCheckClass>(new PatchCheckClass())
52 Возвращает PatchCheck.Get()
```

<a id="sym-544511"></a>

## FPlayTimeLimitImpl::FPlayTimeLimitImpl

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 13 · function

```
FPlayTimeLimitImpl::FPlayTimeLimitImpl()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-544512"></a>

## FPlayTimeLimitImpl::~FPlayTimeLimitImpl

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 17 · function

```
FPlayTimeLimitImpl::~FPlayTimeLimitImpl()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-544513"></a>

## FPlayTimeLimitImpl::Get

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 21 · function

```
FPlayTimeLimitImpl & FPlayTimeLimitImpl::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FPlayTimeLimitImpl Singleton;
24 Возвращает Singleton
```

<a id="sym-544514"></a>

## FPlayTimeLimitImpl::Initialize

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 27 · function

```
void FPlayTimeLimitImpl::Initialize()
```

AST · строки 27–45

```
29 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
32 Вызывает ConfigRates.Emplace(0, 60, 1.0f)
33 Вызывает ConfigRates.Emplace(3 * 60, 30, 0.5f)
34 Вызывает ConfigRates.Emplace(5 * 60, 15, 0.0f)
37 Вызывает ConfigRates.Sort([](const FOnlinePlayLimitConfigEntry& A, const FOnlinePlayLimitConfigEntry& B) { return A.TimeStartMinutes < B.TimeStartMinutes; })
39 Если (ensure(!TickHandle.IsValid()))
42   Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FPlayTimeLimitImpl::Tick);
43   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, 0.0f)
```

<a id="sym-544515"></a>

## FPlayTimeLimitImpl::Initialize::__anon411930b00102

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 37 · function

```
FPlayTimeLimitImpl::Initialize::__anon411930b00102(const FOnlinePlayLimitConfigEntry& A, const FOnlinePlayLimitConfigEntry& B)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает A.TimeStartMinutes < B.TimeStartMinutes
```

<a id="sym-544516"></a>

## FPlayTimeLimitImpl::Shutdown

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 47 · function

```
void FPlayTimeLimitImpl::Shutdown()
```

AST · строки 47–58

```
49 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
51 Если (TickHandle.IsValid())
53   Вызывает FTSTicker::RemoveTicker(TickHandle)
54   Вызывает TickHandle.Reset()
57 Вызывает Users.Empty()
```

<a id="sym-544517"></a>

## FPlayTimeLimitImpl::Tick

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 60 · function

```
bool FPlayTimeLimitImpl::Tick(float DeltaTime)
```

AST · строки 60–108

```
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPlayTimeLimitImpl_Tick)
63 Объявляет — const bool bRetick = true;
64 Если (Users.Num() == 0)
66   Возвращает bRetick
70 Объявляет — static constexpr double TickFrequencySeconds = 1.0;
71 Объявляет — const double Now = FPlatformTime::Seconds();
72 Если ((LastTickLogicTime == 0) || ((Now - LastTickLogicTime) > TickFrequencySeconds))
74   Перебор — for (const FPlayTimeLimitUserPtr& User : Users)
76     Вызывает User->Tick()
77     Если (User->HasTimeLimit())
79       Объявляет — const float LastKnownRewardRate = User->GetLastKnownRewardRate();
80       Объявляет — const float RewardRate = User->GetRewardRate();
81       Объявляет — const TOptional<double> NextNotificationTime = User->GetNextNotificationTime();
83       Объявляет — const bool bRewardRateChanged = !FMath::IsNearlyEqual(LastKnownRewardRate, RewardRate);
84       Объявляет — const bool bShouldNotifyFromPeriodicReminder = NextNotificationTime.IsSet() && NextNotificationTime.GetValue() < Now;
85       Объявляет — const bool bShouldNotify = bRewardRateChanged || bShouldNotifyFromPeriodicReminder;
87       Если (bRewardRateChanged)
89         Вызывает User->SetLastKnownRewardRate(RewardRate)
90         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
92           Вызывает UE_LOGF(LogPlayTimeLimit, Log, "FPlayTimeLimitImpl: User [%ls] RewardRate changed from %0.2f to %0.2f", *User->GetUserId()->ToDebugString(), LastKnownRewardRate, RewardRate)
96       Если (bShouldNotify)
98         Объявляет — const int32 PlayTimeMinutes = User->GetPlayTimeMinutes();
99         Вызывает GetWarnUserPlayTimeDelegate().Broadcast(*User->GetUserId(), PlayTimeMinutes, RewardRate, *User->OverrideDialogTitle, *User->OverrideDialogText, *User->OverrideButtonText)
100         Вызывает UpdateNextNotificationTime(*User, PlayTimeMinutes)
101         Вызывает User->ClearDialogOverrideText()
105   Записывает в LastTickLogicTime значение Now
107 Возвращает bRetick
```

<a id="sym-544518"></a>

## FPlayTimeLimitImpl::RegisterUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 110 · function

```
void FPlayTimeLimitImpl::RegisterUser(const FUniqueNetId & UserId)
```

AST · строки 110–140

```
112 Если (!Users.ContainsByPredicate([&UserId](const FPlayTimeLimitUserPtr& User) { return *User->GetUserId() == UserId; }))
114   Если (OnRequestCreateUser.IsBound())
116     Объявляет — FPlayTimeLimitUserRawPtr NewUser = OnRequestCreateUser.Execute(UserId);
117     Если (NewUser)
119       Объявляет — FPlayTimeLimitUserPtr User = MakeShareable(NewUser);
120       Вызывает Users.Emplace(User)
122       Вызывает User->Init()
123       Объявляет — const int32 PlayTimeMinutes = User->GetPlayTimeMinutes();
124       Вызывает UpdateNextNotificationTime(*User, PlayTimeMinutes)
126     Иначе
128       Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "FPlayTimeLimitImpl: OnRequestCreateUser Delegate returned a null User.")
131   Иначе
133     Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "FPlayTimeLimitImpl: No OnRequestCreateUser delegate bound.")
136 Иначе
138   Вызывает UE_LOGF(LogPlayTimeLimit, Log, "FPlayTimeLimitImpl: User [%ls] already registered", *UserId.ToDebugString())
```

<a id="sym-544519"></a>

## FPlayTimeLimitImpl::RegisterUser::__anon411930b00202

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 112 · function

```
FPlayTimeLimitImpl::RegisterUser::__anon411930b00202(const FPlayTimeLimitUserPtr& User)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&UserId]
112 Возвращает *User->GetUserId() == UserId
```

<a id="sym-544520"></a>

## FPlayTimeLimitImpl::UnregisterUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 142 · function

```
void FPlayTimeLimitImpl::UnregisterUser(const FUniqueNetId & UserId)
```

AST · строки 142–153

```
144 Объявляет — const int32 Index = Users.IndexOfByPredicate([&UserId](const FPlayTimeLimitUserPtr& User) { return *User->GetUserId() == UserId; });
145 Если (Index != INDEX_NONE)
147   Вызывает Users.RemoveAtSwap(Index)
149 Иначе
151   Вызывает UE_LOGF(LogPlayTimeLimit, Log, "FPlayTimeLimitImpl: User [%ls] not registered", *UserId.ToDebugString())
```

<a id="sym-544521"></a>

## FPlayTimeLimitImpl::UnregisterUser::__anon411930b00302

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 144 · function

```
FPlayTimeLimitImpl::UnregisterUser::__anon411930b00302(const FPlayTimeLimitUserPtr& User)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&UserId]
144 Возвращает *User->GetUserId() == UserId
```

<a id="sym-544522"></a>

## FPlayTimeLimitImpl::MockUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 155 · function

```
void FPlayTimeLimitImpl::MockUser(const FUniqueNetId & UserId,const bool bHasTimeLimit,const double CurrentPlayTimeMinutes)
```

AST · строки 155–194

```
157 Ветка препроцессора — #if ALLOW_PLAY_LIMIT_MOCK
158   Объявляет — const int32 ExistingIndex = Users.IndexOfByPredicate([&UserId](const FPlayTimeLimitUserPtr& User) { return *User->GetUserId() == UserId; });
159   Если (ExistingIndex != INDEX_NONE)
161     Вызывает Users.RemoveAtSwap(ExistingIndex)
162     Объявляет — const FPlayTimeLimitUserPtr& User = Users[Users.Emplace(new FPlayTimeLimitUserMock(UserId.AsShared(), bHasTimeLimit, CurrentPlayTimeMinutes))];
166     Объявляет — const FOnlinePlayLimitConfigEntry* ConfigRate = nullptr;
167     Если (User->HasTimeLimit())
169       Записывает в ConfigRate значение GetConfigEntry(static_cast<int32>(CurrentPlayTimeMinutes))
172     Объявляет — const float RewardRate = (ConfigRate != nullptr) ? ConfigRate->RewardRate : 1.0f;
173     Вызывает User->SetLastKnownRewardRate(RewardRate)
175     Объявляет — int32 SecondsToNextNotification = 0;
176     Если (ConfigRate && ConfigRate->NotificationRateMinutes != 0)
178       Объявляет — const double NumMinutesInBracketAlready = CurrentPlayTimeMinutes - ConfigRate->TimeStartMinutes;
179       Объявляет — const int32 NumNotificationsInBracketAlready = static_cast<int32>(NumMinutesInBracketAlready) / ConfigRate->NotificationRateMinutes;
180       Объявляет — const double NowSeconds = FPlatformTime::Seconds();
181       Объявляет — const double BracketStartTime = NowSeconds - (NumMinutesInBracketAlready * 60);
182       Объявляет — const double NextNotificationTime = BracketStartTime + ((NumNotificationsInBracketAlready + 1) * ConfigRate->NotificationRateMinutes * 60);
183       Вызывает User->SetNextNotificationTime(NextNotificationTime)
185       Записывает в SecondsToNextNotification значение static_cast<int32>(NextNotificationTime - NowSeconds)
187     Иначе
189       Вызывает User->SetNextNotificationTime(TOptional<double>())
191     Вызывает UE_LOGF(LogPlayTimeLimit, Log, "MockUser: UserId=%ls, bHasTimeLimit=%ls, CurrentPlayTimeMinutes=%d, SecondsToNextNotification=%d", *UserId.ToDebugString(), bHasTimeLimit ? TEXT("true") : TEXT("false"), static_cast<int32>(CurrentPlayTimeMinutes), SecondsToNextNotification)
```

<a id="sym-544523"></a>

## FPlayTimeLimitImpl::MockUser::__anon411930b00402

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 158 · function

```
FPlayTimeLimitImpl::MockUser::__anon411930b00402(const FPlayTimeLimitUserPtr& User)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [&UserId]
158 Возвращает *User->GetUserId() == UserId
```

<a id="sym-544524"></a>

## FPlayTimeLimitImpl::NotifyNow

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 196 · function

```
void FPlayTimeLimitImpl::NotifyNow()
```

AST · строки 196–205

```
199 Записывает в LastTickLogicTime значение 0.0
200 Объявляет — double Now = FPlatformTime::Seconds();
201 Перебор — for (const FPlayTimeLimitUserPtr& User : Users)
203   Вызывает User->SetNextNotificationTime(Now)
```

<a id="sym-544525"></a>

## FPlayTimeLimitImpl::DumpState

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 207 · function

```
void FPlayTimeLimitImpl::DumpState()
```

AST · строки 207–239

```
209 Вызывает UE_LOGF(LogPlayTimeLimit, Display, "FPlayTimeLimitImpl::DumpState: Begin")
210 Если (Users.Num() != 0)
212   Объявляет — const double Now = FPlatformTime::Seconds();
213   Перебор — for (const FPlayTimeLimitUserPtr& User : Users)
215     Объявляет — FString NextNotificationTimeString;
216     Объявляет — const TOptional<double> NextNotificationTime = User->GetNextNotificationTime();
217     Если (NextNotificationTime.IsSet())
219       Объявляет — double SecondsToNextNotification = NextNotificationTime.GetValue() - Now;
220       Записывает в NextNotificationTimeString значение FPlatformTime::PrettyTime(SecondsToNextNotification)
222     Иначе
224       Записывает в NextNotificationTimeString значение TEXT("n/a")
226     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "  User [%ls]", *User->GetUserId()->ToDebugString())
227     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "    HasTimeLimit: [%ls]", User->HasTimeLimit() ? TEXT("true") : TEXT("false"))
228     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "    NextNotificationTime: [%ls]", *NextNotificationTimeString)
229     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "    LastKnownRewardRate: %0.2f", User->GetLastKnownRewardRate())
230     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "    RewardRate: %0.2f", User->GetRewardRate())
231     Вызывает UE_LOGF(LogPlayTimeLimit, Display, "    PlayTimeMinutes: %d", User->GetPlayTimeMinutes())
234 Иначе
236   Вызывает UE_LOGF(LogPlayTimeLimit, Display, "No users")
238 Вызывает UE_LOGF(LogPlayTimeLimit, Display, "FPlayTimeLimitImpl::DumpState: End")
```

<a id="sym-544526"></a>

## FPlayTimeLimitImpl::HasTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 241 · function

```
bool FPlayTimeLimitImpl::HasTimeLimit(const FUniqueNetId & UserId)
```

AST · строки 241–254

```
243 Объявляет — bool bHasTimeLimit = false;
244 Объявляет — const FPlayTimeLimitUserPtr* const User = Users.FindByPredicate([&UserId](const FPlayTimeLimitUserPtr& ExistingUser) { return *ExistingUser->GetUserId() == UserId; });
245 Если (User != nullptr)
247   Записывает в bHasTimeLimit значение (*User)->HasTimeLimit()
249 Иначе
251   Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "HasTimeLimit: UserId [%ls] is not registered", *UserId.ToDebugString())
253 Возвращает bHasTimeLimit
```

<a id="sym-544527"></a>

## FPlayTimeLimitImpl::HasTimeLimit::__anon411930b00502

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 244 · function

```
FPlayTimeLimitImpl::HasTimeLimit::__anon411930b00502(const FPlayTimeLimitUserPtr& ExistingUser)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [&UserId]
244 Возвращает *ExistingUser->GetUserId() == UserId
```

<a id="sym-544528"></a>

## FPlayTimeLimitImpl::GetPlayTimeMinutes

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 256 · function

```
int32 FPlayTimeLimitImpl::GetPlayTimeMinutes(const FUniqueNetId & UserId)
```

AST · строки 256–269

```
258 Объявляет — int32 PlayTimeMinutes = 0;
259 Объявляет — const FPlayTimeLimitUserPtr* const User = Users.FindByPredicate([&UserId](const FPlayTimeLimitUserPtr& ExistingUser) { return *ExistingUser->GetUserId() == UserId; });
260 Если (User != nullptr)
262   Записывает в PlayTimeMinutes значение (*User)->GetPlayTimeMinutes()
264 Иначе
266   Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "GetPlayTimeMinutes: UserId [%ls] is not registered", *UserId.ToDebugString())
268 Возвращает PlayTimeMinutes
```

<a id="sym-544529"></a>

## FPlayTimeLimitImpl::GetPlayTimeMinutes::__anon411930b00602

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 259 · function

```
FPlayTimeLimitImpl::GetPlayTimeMinutes::__anon411930b00602(const FPlayTimeLimitUserPtr& ExistingUser)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [&UserId]
259 Возвращает *ExistingUser->GetUserId() == UserId
```

<a id="sym-544530"></a>

## FPlayTimeLimitImpl::GetRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 271 · function

```
float FPlayTimeLimitImpl::GetRewardRate(const FUniqueNetId & UserId)
```

AST · строки 271–296

```
273 Объявляет — float RewardRate = 1.0f;
274 Объявляет — const FPlayTimeLimitUserPtr* const User = Users.FindByPredicate([&UserId](const FPlayTimeLimitUserPtr& ExistingUser) { return *ExistingUser->GetUserId() == UserId; });
275 Если (User != nullptr)
277   Записывает в RewardRate значение (*User)->GetLastKnownRewardRate()
279 Иначе
281   Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "GetRewardRate: UserId [%ls] is not registered", *UserId.ToDebugString())
283 Если (RewardRate > 1.0f || RewardRate < 0.0f)
286   Объявляет — static bool bWarned = false;
287   Если (!bWarned)
289     Объявляет — const int32 PlayTimeMinutes = GetPlayTimeMinutes(UserId);
290     Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "GetRewardRate: Received RewardRate=%0.2f (Expected range: [0.0, 1.0]). PlayTimeMinutes=%d. Clamping to the expected range.", RewardRate, PlayTimeMinutes)
291     Записывает в bWarned значение true
293   Записывает в RewardRate значение FMath::Clamp(RewardRate, 0.0f, 1.0f)
295 Возвращает RewardRate
```

<a id="sym-544531"></a>

## FPlayTimeLimitImpl::GetRewardRate::__anon411930b00702

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 274 · function

```
FPlayTimeLimitImpl::GetRewardRate::__anon411930b00702(const FPlayTimeLimitUserPtr& ExistingUser)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [&UserId]
274 Возвращает *ExistingUser->GetUserId() == UserId
```

<a id="sym-544532"></a>

## FPlayTimeLimitImpl::GetWarnUserPlayTimeDelegate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 298 · function

```
FWarnUserPlayTime & FPlayTimeLimitImpl::GetWarnUserPlayTimeDelegate()
```

Границы Ctags · строки 298–301

```
300 Возвращает WarnUserPlayTimeDelegate
```

<a id="sym-544533"></a>

## FPlayTimeLimitImpl::GameExitByRequest

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 303 · function

```
void FPlayTimeLimitImpl::GameExitByRequest()
```

Передаёт управление OnGameExitRequestedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает OnGameExitRequestedDelegate.Broadcast()
```

<a id="sym-544534"></a>

## FPlayTimeLimitImpl::GetConfigEntry

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 308 · function

```
const FOnlinePlayLimitConfigEntry * FPlayTimeLimitImpl::GetConfigEntry(const int32 PlayTimeMinutes) const
```

AST · строки 308–326

```
310 Объявляет — const FOnlinePlayLimitConfigEntry* Result = nullptr;
313 Перебор — for (const FOnlinePlayLimitConfigEntry& ConfigRate : ConfigRates)
315   Если (PlayTimeMinutes >= ConfigRate.TimeStartMinutes)
318     Записывает в Result значение &ConfigRate
320   Иначе
322     Выходит из ближайшего цикла или switch — break;
325 Возвращает Result
```

<a id="sym-544535"></a>

## FPlayTimeLimitImpl::UpdateNextNotificationTime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitImpl.cpp, строка 328 · function

```
void FPlayTimeLimitImpl::UpdateNextNotificationTime(FPlayTimeLimitUser & User,const int32 PlayTimeMinutes) const
```

AST · строки 328–343

```
330 Объявляет — const FOnlinePlayLimitConfigEntry* ConfigRate = nullptr;
331 Если (User.HasTimeLimit())
333   Записывает в ConfigRate значение GetConfigEntry(PlayTimeMinutes)
335 Если (ConfigRate && ConfigRate->NotificationRateMinutes != 0)
337   Вызывает User.SetNextNotificationTime(FPlatformTime::Seconds() + (ConfigRate->NotificationRateMinutes * 60))
339 Иначе
341   Вызывает User.SetNextNotificationTime(TOptional<double>())
```

<a id="sym-544536"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FPlayTimeLimitModule,PlayTimeLimit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-544537"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogPlayTimeLimit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-544538"></a>

## FPlayTimeLimitModule::StartupModule

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitModule.cpp, строка 15 · function

```
void FPlayTimeLimitModule::StartupModule()
```

AST · строки 15–22

```
17 Вызывает GConfig->GetBool(TEXT("PlayTimeLimit"), TEXT("bEnabled"), bPlayTimeLimitEnabled, GEngineIni)
18 Если (bPlayTimeLimitEnabled)
20   Вызывает FPlayTimeLimitImpl::Get().Initialize()
```

<a id="sym-544539"></a>

## FPlayTimeLimitModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitModule.cpp, строка 24 · function

```
void FPlayTimeLimitModule::ShutdownModule()
```

AST · строки 24–30

```
26 Если (bPlayTimeLimitEnabled)
28   Вызывает FPlayTimeLimitImpl::Get().Shutdown()
```

<a id="sym-544540"></a>

## FPlayTimeLimitModule::Exec_Runtime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitModule.cpp, строка 32 · function

```
bool FPlayTimeLimitModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 32–120

```
34 Объявляет — bool bWasHandled = false;
37 Если (FParse::Command(&Cmd, TEXT("PlayTimeLimit")))
39   Если (bPlayTimeLimitEnabled)
41     Записывает в bWasHandled значение true
42     Объявляет — FPlayTimeLimitImpl& PlayTimeLimit = FPlayTimeLimitImpl::Get();
43     Если (FParse::Command(&Cmd, TEXT("DUMP")))
45       Вызывает PlayTimeLimit.DumpState()
47     Иначе
47       Если (FParse::Command(&Cmd, TEXT("NOTIFYNOW")))
49         Вызывает PlayTimeLimit.NotifyNow()
51       Иначе
51         Если (FParse::Command(&Cmd, TEXT("SETUSERLIMITS")))
57           Объявляет — FString SubNameString;
58           Вызывает FParse::Value(Cmd, TEXT("Sub="), SubNameString)
60           Если (SubNameString.Len() > 0)
62             Обновляет Cmd операцией += с FCString::Strlen(TEXT("Sub=")) + SubNameString.Len()
64           Иначе
66             Вызывает FParse::Value(Cmd, TEXT("Subsystem="), SubNameString)
67             Если (SubNameString.Len() > 0)
69               Обновляет Cmd операцией += с FCString::Strlen(TEXT("Subsystem=")) + SubNameString.Len()
73           Объявляет — FName SubName(NAME_None);
74           Если (!SubNameString.IsEmpty())
76             Записывает в SubName значение FName(*SubNameString)
79           Объявляет — const int32 LocalUserNum = FCString::Atoi(*FParse::Token(Cmd, false));
80           Объявляет — const bool bHasLimit = FCString::ToBool(*FParse::Token(Cmd, false));
81           Объявляет — const double CurrentPlayTimeMinutes = FCString::Atof(*FParse::Token(Cmd, false));
83           Объявляет — IOnlineSubsystem* const OnlineSubsystem = IOnlineSubsystem::Get(SubName);
84           Если (OnlineSubsystem)
86             Объявляет — const IOnlineIdentityPtr IdentityInt = OnlineSubsystem->GetIdentityInterface();
87             Если (IdentityInt.IsValid())
89               Объявляет — const FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(LocalUserNum);
90               Если (UserId.IsValid())
92                 Вызывает PlayTimeLimit.MockUser(*UserId, bHasLimit, CurrentPlayTimeMinutes)
94               Иначе
96                 Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "SETUSERLIMITS: Could not get player id from user num=%d, ensure you are logged in first", LocalUserNum)
99             Иначе
101               Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "SETUSERLIMITS: Missing Identity interface")
104           Иначе
106             Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "SETUSERLIMITS: Missing OnlineSubsystem")
109         Иначе
111           Записывает в bWasHandled значение false
114   Иначе
116     Вызывает UE_LOGF(LogPlayTimeLimit, Warning, "PlayTimeLimit is not enabled by config file")
119 Возвращает bWasHandled
```

<a id="sym-544541"></a>

## FPlayTimeLimitUserMock::FPlayTimeLimitUserMock

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitUserMock.cpp, строка 9 · function

```
FPlayTimeLimitUserMock::FPlayTimeLimitUserMock(const FUniqueNetIdRef & InUserId,const bool bInHasTimeLimit,const double InPlayTimeMinutes)
```

AST · строки 9–15

```
10 Инициализирует — : FPlayTimeLimitUser(InUserId) , bHasTimeLimit(bInHasTimeLimit) , PlayTimeMinutesStart(InPlayTimeMinutes) , TimeOverrideSet(FPlatformTime::Seconds())
14 Пустое тело функции.
```

<a id="sym-544542"></a>

## FPlayTimeLimitUserMock::HasTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitUserMock.cpp, строка 17 · function

```
bool FPlayTimeLimitUserMock::HasTimeLimit() const
```

AST · строки 17–20

```
19 Возвращает bHasTimeLimit
```

<a id="sym-544543"></a>

## FPlayTimeLimitUserMock::GetPlayTimeMinutes

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitUserMock.cpp, строка 22 · function

```
int32 FPlayTimeLimitUserMock::GetPlayTimeMinutes() const
```

AST · строки 22–32

```
24 Объявляет — int32 PlayTimeMinutes = 0;
26 Если (bHasTimeLimit)
28   Объявляет — const double Now(FPlatformTime::Seconds());
29   Записывает в PlayTimeMinutes значение static_cast<int32>(PlayTimeMinutesStart + ((Now - TimeOverrideSet) / 60.0))
31 Возвращает PlayTimeMinutes
```

<a id="sym-544544"></a>

## FPlayTimeLimitUserMock::GetRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Private/PlayTimeLimitUserMock.cpp, строка 34 · function

```
float FPlayTimeLimitUserMock::GetRewardRate() const
```

AST · строки 34–47

```
36 Объявляет — float RewardRate = 1.0f;
37 Если (bHasTimeLimit)
39   Объявляет — const int32 PlayTimeMinutes = GetPlayTimeMinutes();
40   Объявляет — const FOnlinePlayLimitConfigEntry* const ConfigEntry = FPlayTimeLimitImpl::Get().GetConfigEntry(PlayTimeMinutes);
41   Если (ConfigEntry != nullptr)
43     Записывает в RewardRate значение ConfigEntry->RewardRate
46 Возвращает RewardRate
```

<a id="sym-544545"></a>

## FOnlinePlayLimitConfigEntry::FOnlinePlayLimitConfigEntry

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 17 · function

```
FOnlinePlayLimitConfigEntry::FOnlinePlayLimitConfigEntry(int32 InTimeStartMinutes,int32 InNotificationRateMinutes,float InRewardRate)
```

AST · строки 17–21

```
18 Инициализирует — : TimeStartMinutes(InTimeStartMinutes) , NotificationRateMinutes(InNotificationRateMinutes) , RewardRate(InRewardRate)
21 Пустое тело функции.
```

<a id="sym-544546"></a>

## FPlayTimeLimitImpl::FPlayTimeLimitImpl

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 41 · prototype

```
UE_API FPlayTimeLimitImpl::FPlayTimeLimitImpl()
```

[Разбор связанной реализации](symbols-0545.md#sym-544511)

Комментарий исходника

```
Default constructor
```

<a id="sym-544547"></a>

## FPlayTimeLimitImpl::~FPlayTimeLimitImpl

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 43 · prototype

```
UE_API FPlayTimeLimitImpl::~FPlayTimeLimitImpl()
```

[Разбор связанной реализации](symbols-0545.md#sym-544512)

Комментарий исходника

```
Destructor
```

<a id="sym-544548"></a>

## FPlayTimeLimitImpl::Get

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 49 · prototype

```
UE_API FPlayTimeLimitImpl & FPlayTimeLimitImpl::Get()
```

[Разбор связанной реализации](symbols-0545.md#sym-544513)

Комментарий исходника

```
Get the singleton
@return Singleton instance
```

<a id="sym-544549"></a>

## FPlayTimeLimitImpl::Initialize

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 54 · prototype

```
UE_API void FPlayTimeLimitImpl::Initialize()
```

[Разбор связанной реализации](symbols-0545.md#sym-544514)

Комментарий исходника

```
Initialize
```

<a id="sym-544550"></a>

## FPlayTimeLimitImpl::Shutdown

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 59 · prototype

```
UE_API void FPlayTimeLimitImpl::Shutdown()
```

[Разбор связанной реализации](symbols-0545.md#sym-544516)

Комментарий исходника

```
Shutdown
```

<a id="sym-544551"></a>

## FPlayTimeLimitImpl::Tick

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 64 · prototype

```
UE_API bool FPlayTimeLimitImpl::Tick(float Delta)
```

[Разбор связанной реализации](symbols-0545.md#sym-544517)

Комментарий исходника

```
Tick - update users and execute warn time delegates
```

<a id="sym-544552"></a>

## FPlayTimeLimitImpl::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 66 · prototype

```
FPlayTimeLimitImpl::DECLARE_DELEGATE_RetVal_OneParam(FPlayTimeLimitUserRawPtr,OnRequestCreateUserDelegate,const FUniqueNetId &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FPlayTimeLimitUserRawPtr,OnRequestCreateUserDelegate,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-544553"></a>

## FPlayTimeLimitImpl::DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 71 · prototype

```
FPlayTimeLimitImpl::DECLARE_MULTICAST_DELEGATE(FOnGameExitRequested)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameExitRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-544554"></a>

## FPlayTimeLimitImpl::RegisterUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 79 · prototype

```
UE_API void FPlayTimeLimitImpl::RegisterUser(const FUniqueNetId & NewUser)
```

[Разбор связанной реализации](symbols-0545.md#sym-544518)

Комментарий исходника

```
Register a user to monitor their play time
@see UnregisterUser
@param NewUser the user to register
```

<a id="sym-544555"></a>

## FPlayTimeLimitImpl::UnregisterUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 86 · prototype

```
UE_API void FPlayTimeLimitImpl::UnregisterUser(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544520)

Комментарий исходника

```
Unregister a user
@see RegisterUser
@param UserId the user id
```

<a id="sym-544556"></a>

## FPlayTimeLimitImpl::MockUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 92 · prototype

```
UE_API void FPlayTimeLimitImpl::MockUser(const FUniqueNetId & UserId,const bool bHasTimeLimit,const double CurrentPlayTimeMinutes)
```

[Разбор связанной реализации](symbols-0545.md#sym-544522)

Комментарий исходника

```
Override a user's play time
For testing the system without needing to potentially wait hours - waiting to accumulate time and waiting for the time to reset
```

<a id="sym-544557"></a>

## FPlayTimeLimitImpl::NotifyNow

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 97 · prototype

```
UE_API void FPlayTimeLimitImpl::NotifyNow()
```

[Разбор связанной реализации](symbols-0545.md#sym-544524)

Комментарий исходника

```
Cheat function to trigger the notification to players of their play time immediately
```

<a id="sym-544558"></a>

## FPlayTimeLimitImpl::HasTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 100 · prototype

```
UE_API bool FPlayTimeLimitImpl::HasTimeLimit(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544526)

Комментарий исходника

```
Begin IOnlinePlayTimeLimit
```

<a id="sym-544559"></a>

## FPlayTimeLimitImpl::GetPlayTimeMinutes

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 101 · prototype

```
UE_API int32 FPlayTimeLimitImpl::GetPlayTimeMinutes(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544528)

<a id="sym-544560"></a>

## FPlayTimeLimitImpl::GetRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 102 · prototype

```
UE_API float FPlayTimeLimitImpl::GetRewardRate(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544530)

<a id="sym-544561"></a>

## FPlayTimeLimitImpl::GetWarnUserPlayTimeDelegate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 103 · prototype

```
UE_API FWarnUserPlayTime & FPlayTimeLimitImpl::GetWarnUserPlayTimeDelegate()
```

[Разбор связанной реализации](symbols-0545.md#sym-544532)

<a id="sym-544562"></a>

## FPlayTimeLimitImpl::GameExitByRequest

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 104 · prototype

```
UE_API void FPlayTimeLimitImpl::GameExitByRequest()
```

[Разбор связанной реализации](symbols-0545.md#sym-544533)

<a id="sym-544563"></a>

## FPlayTimeLimitImpl::GetConfigEntry

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 112 · prototype

```
UE_API const FOnlinePlayLimitConfigEntry * FPlayTimeLimitImpl::GetConfigEntry(const int32 PlayTimeMinutes) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544534)

Комментарий исходника

```
Get the config entry that corresponds to the number of minutes played
@param PlayTimeMinutes the number of minutes played to get the entry for
@return the entry corresponding to the number of minutes played
```

<a id="sym-544564"></a>

## FPlayTimeLimitImpl::DumpState

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 117 · prototype

```
UE_API void FPlayTimeLimitImpl::DumpState()
```

[Разбор связанной реализации](symbols-0545.md#sym-544525)

Комментарий исходника

```
Dump state to log
```

<a id="sym-544565"></a>

## FPlayTimeLimitImpl::UpdateNextNotificationTime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 129 · prototype

```
UE_API void FPlayTimeLimitImpl::UpdateNextNotificationTime(FPlayTimeLimitUser & User,const int32 PlayTimeMinutes) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544535)

Комментарий исходника

```
Update the next notification time for a user based on their current play time
@param User the user to update
```

<a id="sym-544566"></a>

## FPlayTimeLimitImpl::FPlayTimeLimitImpl

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 148 · prototype

```
FPlayTimeLimitImpl::FPlayTimeLimitImpl(const FPlayTimeLimitImpl & Other)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-544567"></a>

## FPlayTimeLimitImpl::operator =

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitImpl.h, строка 149 · prototype

```
FPlayTimeLimitImpl & FPlayTimeLimitImpl::operator =(FPlayTimeLimitImpl & Other)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-544568"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlayTimeLimit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-544569"></a>

## FPlayTimeLimitModule::Get

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 23 · function

```
FPlayTimeLimitModule & FPlayTimeLimitModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<FPlayTimeLimitModule>("PlayTimeLimit")
```

<a id="sym-544570"></a>

## FPlayTimeLimitModule::IsAvailable

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 33 · function

```
bool FPlayTimeLimitModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded("PlayTimeLimit")
```

<a id="sym-544571"></a>

## FPlayTimeLimitModule::Exec_Runtime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 40 · prototype

```
bool FPlayTimeLimitModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0545.md#sym-544540)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-544572"></a>

## FPlayTimeLimitModule::StartupModule

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 50 · prototype

```
void FPlayTimeLimitModule::StartupModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544538)

Комментарий исходника

```
Called when party module is loaded
Initialize platform specific parts of voice handling
```

<a id="sym-544573"></a>

## FPlayTimeLimitModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitModule.h, строка 56 · prototype

```
void FPlayTimeLimitModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544539)

Комментарий исходника

```
Called when party module is unloaded
Shutdown platform specific parts of voice handling
```

<a id="sym-544574"></a>

## FPlayTimeLimitUser::FPlayTimeLimitUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 15 · function

```
FPlayTimeLimitUser::FPlayTimeLimitUser(const FUniqueNetIdRef & InUserId)
```

AST · строки 15–19

```
16 Инициализирует — : UserId(InUserId) , NextNotificationTime(0) , LastKnownRewardRate(0.0f)
19 Пустое тело функции.
```

<a id="sym-544575"></a>

## FPlayTimeLimitUser::Init

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 21 · function

```
void FPlayTimeLimitUser::Init()
```

AST · строки 21–24

```
23 Записывает в LastKnownRewardRate значение GetRewardRate()
```

<a id="sym-544576"></a>

## FPlayTimeLimitUser::~FPlayTimeLimitUser

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 27 · prototype

```
FPlayTimeLimitUser::~FPlayTimeLimitUser()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544577"></a>

## FPlayTimeLimitUser::GetUserId

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 33 · function

```
FUniqueNetIdRef FPlayTimeLimitUser::GetUserId() const
```

AST · строки 33–33

```
33 Возвращает UserId
```

<a id="sym-544578"></a>

## FPlayTimeLimitUser::Tick

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 38 · function

```
void FPlayTimeLimitUser::Tick()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-544579"></a>

## FPlayTimeLimitUser::HasTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 44 · prototype

```
bool FPlayTimeLimitUser::HasTimeLimit() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544580"></a>

## FPlayTimeLimitUser::GetPlayTimeMinutes

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 50 · prototype

```
int32 FPlayTimeLimitUser::GetPlayTimeMinutes() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544581"></a>

## FPlayTimeLimitUser::GetRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 56 · prototype

```
float FPlayTimeLimitUser::GetRewardRate() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-544582"></a>

## FPlayTimeLimitUser::GetNextNotificationTime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 63 · function

```
TOptional<double> FPlayTimeLimitUser::GetNextNotificationTime() const
```

AST · строки 63–63

```
63 Возвращает NextNotificationTime
```

<a id="sym-544583"></a>

## FPlayTimeLimitUser::SetNextNotificationTime

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 70 · function

```
void FPlayTimeLimitUser::SetNextNotificationTime(const TOptional<double> & InNextNotificationTime)
```

Выполняет присваивание NextNotificationTime из InNextNotificationTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в NextNotificationTime значение InNextNotificationTime
```

<a id="sym-544584"></a>

## FPlayTimeLimitUser::GetLastKnownRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 76 · function

```
float FPlayTimeLimitUser::GetLastKnownRewardRate() const
```

AST · строки 76–76

```
76 Возвращает LastKnownRewardRate
```

<a id="sym-544585"></a>

## FPlayTimeLimitUser::SetLastKnownRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 82 · function

```
void FPlayTimeLimitUser::SetLastKnownRewardRate(float InLastKnownRewardRate)
```

Выполняет присваивание LastKnownRewardRate из InLastKnownRewardRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в LastKnownRewardRate значение InLastKnownRewardRate
```

<a id="sym-544586"></a>

## FPlayTimeLimitUser::ClearDialogOverrideText

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUser.h, строка 87 · function

```
void FPlayTimeLimitUser::ClearDialogOverrideText()
```

AST · строки 87–91

```
88 Вызывает OverrideDialogTitle.Empty()
89 Вызывает OverrideDialogText.Empty()
90 Вызывает OverrideButtonText.Empty()
```

<a id="sym-544587"></a>

## FPlayTimeLimitUserMock::FPlayTimeLimitUserMock

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUserMock.h, строка 19 · prototype

```
FPlayTimeLimitUserMock::FPlayTimeLimitUserMock(const FUniqueNetIdRef & InUserId,const bool bInHasTimeLimit,const double InPlayTimeMinutes)
```

[Разбор связанной реализации](symbols-0545.md#sym-544541)

<a id="sym-544588"></a>

## FPlayTimeLimitUserMock::HasTimeLimit

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUserMock.h, строка 22 · prototype

```
bool FPlayTimeLimitUserMock::HasTimeLimit() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544542)

Комментарий исходника

```
~ Begin FPlayTimeLimitUser Interface
```

<a id="sym-544589"></a>

## FPlayTimeLimitUserMock::GetPlayTimeMinutes

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUserMock.h, строка 23 · prototype

```
int32 FPlayTimeLimitUserMock::GetPlayTimeMinutes() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544543)

<a id="sym-544590"></a>

## FPlayTimeLimitUserMock::GetRewardRate

Plugins/Online/OnlineFramework/Source/PlayTimeLimit/Public/PlayTimeLimitUserMock.h, строка 24 · prototype

```
float FPlayTimeLimitUserMock::GetRewardRate() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544544)

<a id="sym-544591"></a>

## AQosBeaconClient::AQosBeaconClient

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 11 · function

```
AQosBeaconClient::AQosBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
11 Инициализирует — : Super(ObjectInitializer), ConnectionStartTime(0.0), QosStartTime(0.0), bPendingQosRequest(false)
16 Пустое тело функции.
```

<a id="sym-544592"></a>

## AQosBeaconClient::OnConnected

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 19 · function

```
void AQosBeaconClient::OnConnected()
```

AST · строки 19–26

```
22 Вызывает UE_LOGF(LogBeacon, Verbose, "Qos beacon connection established, sending request.")
23 Вызывает ServerQosRequest(DestSessionId)
24 Записывает в QosStartTime значение FPlatformTime::Seconds()
25 Записывает в bPendingQosRequest значение true
```

<a id="sym-544593"></a>

## AQosBeaconClient::SendQosRequest

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 28 · function

```
void AQosBeaconClient::SendQosRequest(const FOnlineSessionSearchResult & DesiredHost)
```

AST · строки 28–61

```
30 Объявляет — bool bSuccess = false;
31 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(GetWorld());
32 Если (OnlineSub)
34   Объявляет — IOnlineSessionPtr SessionInt = OnlineSub->GetSessionInterface();
35   Если (SessionInt.IsValid())
37     Объявляет — FString ConnectInfo;
38     Если (SessionInt->GetResolvedConnectString(DesiredHost, NAME_BeaconPort, ConnectInfo))
40       Объявляет — FURL ConnectURL(NULL, *ConnectInfo, TRAVEL_Absolute);
41       Если (InitClient(ConnectURL) && DesiredHost.Session.SessionInfo.IsValid())
43         Записывает в ConnectionStartTime значение FPlatformTime::Seconds()
45         Записывает в DestSessionId значение DesiredHost.Session.SessionInfo->GetSessionId().ToString()
46         Записывает в bPendingQosRequest значение false
47         Записывает в bSuccess значение true
49       Иначе
51         Вызывает UE_LOGF(LogBeacon, Warning, "SendQosRequest: Failure to init client beacon with %ls.", *ConnectURL.ToString())
57 Если (!bSuccess)
59   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_qosclient_init_failure"))
```

<a id="sym-544594"></a>

## AQosBeaconClient::ServerQosRequest_Validate

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 63 · function

```
bool AQosBeaconClient::ServerQosRequest_Validate(const FString & InSessionId)
```

AST · строки 63–66

```
65 Возвращает !InSessionId.IsEmpty()
```

<a id="sym-544595"></a>

## AQosBeaconClient::ServerQosRequest_Implementation

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 68 · function

```
void AQosBeaconClient::ServerQosRequest_Implementation(const FString & InSessionId)
```

AST · строки 68–75

```
70 Объявляет — AQosBeaconHost* BeaconHost = Cast<AQosBeaconHost>(GetBeaconOwner());
71 Если (BeaconHost)
73   Вызывает BeaconHost->ProcessQosRequest(this, InSessionId)
```

<a id="sym-544596"></a>

## AQosBeaconClient::ClientQosResponse_Implementation

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconClient.cpp, строка 77 · function

```
void AQosBeaconClient::ClientQosResponse_Implementation(EQosResponseType Response)
```

AST · строки 77–84

```
79 Объявляет — double EndTime = FPlatformTime::Seconds();
80 Вызывает UE_LOGF(LogBeacon, Display, "ClientQosResponse: total time: %f RPC time: %f.", EndTime - ConnectionStartTime, EndTime - QosStartTime)
82 Объявляет — int32 ResponseTime = FMath::TruncToInt((EndTime - QosStartTime) * 1000.0);
83 Вызывает QosRequestComplete.ExecuteIfBound(EQosResponseType::Success, ResponseTime)
```

<a id="sym-544597"></a>

## AQosBeaconHost::AQosBeaconHost

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconHost.cpp, строка 12 · function

```
AQosBeaconHost::AQosBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
12 Инициализирует — : Super(ObjectInitializer), SessionName(NAME_None), NumQosRequests(0)
17 Записывает в ClientBeaconActorClass значение AQosBeaconClient::StaticClass()
18 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
```

<a id="sym-544598"></a>

## AQosBeaconHost::Init

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconHost.cpp, строка 21 · function

```
bool AQosBeaconHost::Init(FName InSessionName)
```

AST · строки 21–26

```
23 Записывает в SessionName значение InSessionName
24 Записывает в NumQosRequests значение 0
25 Возвращает true
```

<a id="sym-544599"></a>

## AQosBeaconHost::DoesSessionMatch

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconHost.cpp, строка 28 · function

```
bool AQosBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

AST · строки 28–40

```
30 Объявляет — UWorld* World = GetWorld();
32 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
33 Объявляет — FNamedOnlineSession* Session = SessionInt.IsValid() ? SessionInt->GetNamedSession(SessionName) : NULL;
34 Если (Session && Session->SessionInfo.IsValid() && !SessionId.IsEmpty() && Session->SessionInfo->GetSessionId().ToString() == SessionId)
36   Возвращает true
39 Возвращает false
```

<a id="sym-544600"></a>

## AQosBeaconHost::ProcessQosRequest

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconHost.cpp, строка 42 · function

```
void AQosBeaconHost::ProcessQosRequest(AQosBeaconClient * Client,const FString & SessionId)
```

AST · строки 42–62

```
44 Вызывает UE_LOGF(LogBeacon, Verbose, "ProcessQosRequest %ls SessionId %ls from (%ls)", Client ? *Client->GetName() : TEXT("NULL"), *SessionId, Client ? *Client->GetNetConnection()->LowLevelDescribe() : TEXT("NULL"))
49 Операция — NumQosRequests++
51 Если (Client)
53   Если (DoesSessionMatch(SessionId))
55     Вызывает Client->ClientQosResponse(EQosResponseType::Success)
57   Иначе
59     Вызывает Client->ClientQosResponse(EQosResponseType::Failure)
```

<a id="sym-544601"></a>

## AQosBeaconHost::DumpState

Plugins/Online/OnlineFramework/Source/Qos/Private/QosBeaconHost.cpp, строка 64 · function

```
void AQosBeaconHost::DumpState() const
```

AST · строки 64–69

```
66 Вызывает UE_LOGF(LogBeacon, Display, "Qos Beacon: %ls", *GetBeaconType())
67 Вызывает UE_LOGF(LogBeacon, Display, "Session that beacon is for: %ls", *SessionName.ToString())
68 Вызывает UE_LOGF(LogBeacon, Display, "Number of Qos requests: %d", NumQosRequests)
```

<a id="sym-544602"></a>

## UQosEvaluator::UQosEvaluator

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 12 · function

```
UQosEvaluator::UQosEvaluator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer) , ParentWorld(nullptr) , StartTimestamp(0.0) , bInProgress(false) , bCancelOperation(false) , AnalyticsProvider(nullptr) , QosStats(nullptr)
20 Пустое тело функции.
```

<a id="sym-544603"></a>

## UQosEvaluator::SetWorld

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 23 · function

```
void UQosEvaluator::SetWorld(UWorld * InWorld)
```

Выполняет присваивание ParentWorld из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в ParentWorld значение InWorld
```

<a id="sym-544604"></a>

## UQosEvaluator::SetAnalyticsProvider

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 28 · function

```
void UQosEvaluator::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InAnalyticsProvider)
```

Выполняет присваивание AnalyticsProvider из InAnalyticsProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в AnalyticsProvider значение InAnalyticsProvider
```

<a id="sym-544605"></a>

## UQosEvaluator::Cancel

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 33 · function

```
void UQosEvaluator::Cancel()
```

Выполняет присваивание bCancelOperation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в bCancelOperation значение true
```

<a id="sym-544606"></a>

## UQosEvaluator::FindDatacenters

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 38 · function

```
void UQosEvaluator::FindDatacenters(const FQosParams & InParams,const TArray<FQosRegionInfo> & InRegions,const TArray<FQosDatacenterInfo> & InDatacenters,const FOnQosSearchComplete & InCompletionDelegate)
```

AST · строки 38–91

```
40 Если (!IsActive())
42   Записывает в bInProgress значение true
43   Записывает в StartTimestamp значение FPlatformTime::Seconds()
45   Вызывает StartAnalytics()
47   Вызывает Datacenters.Empty(InDatacenters.Num())
48   Перебор — for (const FQosRegionInfo& Region : InRegions)
50     Если (Region.IsPingable())
52       Объявляет — int32 NumDatacenters = 0;
53       Перебор — for (const FQosDatacenterInfo& Datacenter : InDatacenters)
55         Если (Datacenter.RegionId == Region.RegionId)
57           Если (Datacenter.IsPingable())
59             Вызывает Datacenters.Emplace(Datacenter, Region.IsUsable())
60             Операция — NumDatacenters++
62           Иначе
64             Вызывает UE_LOGF(LogQos, Verbose, "Skipping datacenter [%ls]", *Datacenter.Id)
69       Если (NumDatacenters == 0)
71         Вызывает UE_LOGF(LogQos, Warning, "Region [%ls] has no usable datacenters", *Region.RegionId)
74     Иначе
76       Вызывает UE_LOGF(LogQos, Verbose, "Skipping region [%ls]", *Region.RegionId)
81   Вызывает PingRegionServers(InParams, InCompletionDelegate)
83 Иначе
85   Вызывает UE_LOGF(LogQos, Log, "Qos evaluation already in progress, ignoring")
87   Вызывает GetWorldTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([InCompletionDelegate]() { InCompletionDelegate.ExecuteIfBound(EQosCompletionResult::Failure, TArray<FDatacenterQosInstance>(), nullptr, nullptr); }))
```

<a id="sym-544607"></a>

## UQosEvaluator::FindDatacenters::__anon30844daf0102

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 87 · function

```
UQosEvaluator::FindDatacenters::__anon30844daf0102()
```

Лямбда AST · строки 87–89

```
87 Захват лямбды — [InCompletionDelegate]
88 Вызывает InCompletionDelegate.ExecuteIfBound(EQosCompletionResult::Failure, TArray<FDatacenterQosInstance>(), nullptr, nullptr)
```

<a id="sym-544608"></a>

## UQosEvaluator::CalculatePingAverages

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 93 · function

```
void UQosEvaluator::CalculatePingAverages(int32 TimeToDiscount)
```

AST · строки 93–129

```
95 Вызывает UE_LOGF(LogQos, Verbose, "ping average detail per datacenter:")
96 Перебор — for (FDatacenterQosInstance& Datacenter : Datacenters)
98   Объявляет — int32 TotalPingInMs = 0;
99   Объявляет — int32 NumResults = 0;
100   Объявляет — int32 NumUnreachable = 0;
101   Цикл — for (int32 PingIdx = 0; PingIdx < Datacenter.PingResults.Num(); PingIdx++)
103     Если (Datacenter.PingResults[PingIdx] != UNREACHABLE_PING)
105       Обновляет TotalPingInMs операцией += с Datacenter.PingResults[PingIdx]
106       Операция — NumResults++
108     Иначе
110       Операция — NumUnreachable++
114   Объявляет — int32 RawAvgPing = UNREACHABLE_PING;
115   Записывает в Datacenter.AvgPingMs значение RawAvgPing
116   Если (NumResults > 0)
118     Записывает в RawAvgPing значение TotalPingInMs / NumResults
119     Записывает в Datacenter.AvgPingMs значение FMath::Max<int32>(RawAvgPing - TimeToDiscount, 1)
122   Вызывает UE_LOGF(LogQos, Verbose, "\t%ls (%ls): %d/%d queries succeeded, average ping: %dms (adj: %dms)", *Datacenter.Definition.Id, *Datacenter.Definition.RegionId, NumResults, NumResults + NumUnreachable, Datacenter.AvgPingMs, RawAvgPing)
124   Если (QosStats.IsValid())
126     Вызывает QosStats->RecordRegionInfo(Datacenter, NumResults)
```

<a id="sym-544609"></a>

## UQosEvaluator::AreAllRegionsComplete

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 131 · function

```
bool UQosEvaluator::AreAllRegionsComplete()
```

AST · строки 131–142

```
133 Перебор — for (FDatacenterQosInstance& Region : Datacenters)
135   Если (Region.Definition.bEnabled && Region.Result == EQosDatacenterResult::Invalid)
137     Возвращает false
141 Возвращает true
```

<a id="sym-544610"></a>

## UQosEvaluator::OnEchoManyCompleted

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 144 · function

```
void UQosEvaluator::OnEchoManyCompleted(FIcmpEchoManyCompleteResult FinalResult,int32 NumTestsPerRegion,const FOnQosSearchComplete & InQosSearchCompleteDelegate)
```

AST · строки 144–247

```
146 Вызывает UE_LOGF(LogQos, Log, "UQosEvaluator OnEchoManyCompleted; result status=%d", int(FinalResult.Status))
150 Перебор — for (const FIcmpEchoManyResult& EchoManyResult : FinalResult.AllResults)
152   Объявляет — const FIcmpEchoResult& Result = EchoManyResult.EchoResult;
153   Объявляет — const FIcmpTarget& Target = EchoManyResult.Target;
156   Объявляет — FDatacenterQosInstance* const FoundDatacenter = FindDatacenterByAddress( Datacenters, Target.Address, Target.Port);
159   Если (FoundDatacenter)
161     Объявляет — FDatacenterQosInstance& Region = *FoundDatacenter;
163     Вызывает UE_LOGF(LogQos, VeryVerbose, "Ping Complete %ls %ls: %d", *Region.Definition.ToDebugString(), *Result.ResolvedAddress, static_cast<int32>(Result.Time * 1000.0f))
166     Объявляет — int32 PingInMs = UNREACHABLE_PING;
167     Объявляет — const bool bSuccess = (Result.Status == EIcmpResponseStatus::Success);
168     Если (bSuccess)
170       Записывает в PingInMs значение static_cast<int32>(Result.Time * 1000.0f)
171       Операция — ++Region.NumResponses
173     Вызывает Region.PingResults.Add(PingInMs)
175     Если (QosStats.IsValid())
177       Объявляет — const FString& DatacenterId = Region.Definition.Id;
179       Вызывает UE_LOGF(LogQos, VeryVerbose, "Record Qos attempt; ping=%d ms", PingInMs)
180       Вызывает QosStats->RecordQosAttempt(DatacenterId, Result.ResolvedAddress, PingInMs, bSuccess)
183     Если (Region.PingResults.Num() == NumTestsPerRegion)
185       Записывает в Region.LastCheckTimestamp значение FDateTime::UtcNow()
186       Записывает в Region.Result значение (Region.NumResponses == NumTestsPerRegion) ? EQosDatacenterResult::Success : EQosDatacenterResult::Incomplete
189     Вызывает UE_LOGF(LogQos, VeryVerbose, "Got %d/%d ping results (%d reachable) for datacenter (%ls, %ls); status=%d", Region.PingResults.Num(), NumTestsPerRegion, Region.NumResponses, *Region.Definition.Id, *Region.Definition.RegionId, int(Region.Result))
192   Иначе
194     Вызывает UE_LOGF(LogQos, Verbose, "could not find matching datacenter for result (%ls) from %ls:%d!", LexToString(Result.Status), *Target.Address, Target.Port)
198 Объявляет — EQosCompletionResult CompletionResult = EQosCompletionResult::Invalid;
200 Выбор ветви — switch (FinalResult.Status)
202   Ветка EIcmpEchoManyStatus::Success
204     Вызывает UE_LOGF(LogQos, Verbose, "Qos complete in %0.2f s  (all regions: %ls)", FPlatformTime::Seconds() - StartTimestamp, AreAllRegionsComplete() ? TEXT("yes") : TEXT("no"))
207     Записывает в CompletionResult значение EQosCompletionResult::Success
208     Вызывает CalculatePingAverages()
209     Объявляет — FString SelectedSubRegion;
210     Объявляет — FString SelectedRegion;
211     Вызывает InQosSearchCompleteDelegate.ExecuteIfBound(CompletionResult, Datacenters, &SelectedRegion, &SelectedSubRegion)
213     Если (QosStats.IsValid())
215       Вызывает QosStats->SetChosenRegion(MoveTemp(SelectedRegion))
216       Вызывает QosStats->SetChosenSubRegion(MoveTemp(SelectedSubRegion))
218     Вызывает EndAnalytics(CompletionResult)
220     Выходит из ближайшего цикла или switch — break;
222   Ветка EIcmpEchoManyStatus::Failure
224     Вызывает UE_LOGF(LogQos, Verbose, "Qos failed after in %0.2f s", FPlatformTime::Seconds() - StartTimestamp)
226     Записывает в CompletionResult значение EQosCompletionResult::Failure
227     Вызывает EndAnalytics(CompletionResult)
228     Вызывает InQosSearchCompleteDelegate.ExecuteIfBound(CompletionResult, Datacenters, nullptr, nullptr)
230     Выходит из ближайшего цикла или switch — break;
232   Ветка EIcmpEchoManyStatus::Canceled
234     Вызывает UE_LOGF(LogQos, Verbose, "Qos canceled after %0.2f s", FPlatformTime::Seconds() - StartTimestamp)
236     Записывает в CompletionResult значение EQosCompletionResult::Canceled
237     Вызывает EndAnalytics(CompletionResult)
238     Вызывает InQosSearchCompleteDelegate.ExecuteIfBound(CompletionResult, Datacenters, nullptr, nullptr)
240     Выходит из ближайшего цикла или switch — break;
242   Ветка default
243     Выходит из ближайшего цикла или switch — break;
244 Операция — ;
246 Вызывает UE_LOGF(LogQos, Verbose, "UQosEvaluator OnEchoManyCompleted; Qos result=%d", int(CompletionResult))
```

<a id="sym-544611"></a>

## UQosEvaluator::StartAnalytics

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 249 · function

```
void UQosEvaluator::StartAnalytics()
```

AST · строки 249–257

```
251 Если (AnalyticsProvider.IsValid())
253   Вызывает ensure(!QosStats.IsValid())
254   Записывает в QosStats значение MakeShareable(new FQosDatacenterStats())
255   Вызывает QosStats->StartQosPass()
```

<a id="sym-544612"></a>

## UQosEvaluator::EndAnalytics

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 259 · function

```
void UQosEvaluator::EndAnalytics(EQosCompletionResult CompletionResult)
```

AST · строки 259–276

```
261 Если (QosStats.IsValid())
263   Если (CompletionResult != EQosCompletionResult::Canceled)
265     Объявляет — EDatacenterResultType ResultType = EDatacenterResultType::Failure;
266     Если (CompletionResult != EQosCompletionResult::Failure)
268       Записывает в ResultType значение EDatacenterResultType::Normal
270     Вызывает QosStats->EndQosPass(ResultType)
271     Вызывает QosStats->Upload(AnalyticsProvider)
274   Записывает в QosStats значение nullptr
```

<a id="sym-544613"></a>

## UQosEvaluator::GetWorld

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 278 · function

```
UWorld * UQosEvaluator::GetWorld() const
```

AST · строки 278–283

```
280 Объявляет — UWorld* World = ParentWorld.Get();
281 Вызывает check(World)
282 Возвращает World
```

<a id="sym-544614"></a>

## UQosEvaluator::GetWorldTimerManager

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 285 · function

```
FTimerManager & UQosEvaluator::GetWorldTimerManager() const
```

Границы Ctags · строки 285–288

```
287 Возвращает GetWorld()->GetTimerManager()
```

<a id="sym-544615"></a>

## UQosEvaluator::ResetDatacenterPingResults

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 290 · function

```
void UQosEvaluator::ResetDatacenterPingResults()
```

AST · строки 290–299

```
292 Перебор — for (FDatacenterQosInstance& Datacenter : Datacenters)
294   Если (Datacenter.Definition.IsPingable())
296     Записывает в Datacenter.Result значение EQosDatacenterResult::Invalid
```

<a id="sym-544616"></a>

## UQosEvaluator::PopulatePingRequestList

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 301 · function

```
TArray<FIcmpTarget> & UQosEvaluator::PopulatePingRequestList(TArray<FIcmpTarget> & OutTargets,const TArray<FDatacenterQosInstance> & Datacenters,int32 NumTestsPerRegion)
```

Границы Ctags · строки 301–317

```
304 Перебор — for (const FDatacenterQosInstance& Datacenter : Datacenters)
306   Если (Datacenter.Definition.IsPingable())
308     Вызывает PopulatePingRequestList(OutTargets, Datacenter.Definition, NumTestsPerRegion)
310   Иначе
312     Вызывает UE_LOGF(LogQos, Verbose, "Datacenter disabled %ls", *Datacenter.Definition.ToDebugString())
316 Возвращает OutTargets
```

<a id="sym-544617"></a>

## UQosEvaluator::PopulatePingRequestList

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 319 · function

```
TArray<FIcmpTarget> & UQosEvaluator::PopulatePingRequestList(TArray<FIcmpTarget> & OutTargets,const FQosDatacenterInfo & DatacenterDefinition,int32 NumTestsPerRegion)
```

Границы Ctags · строки 319–338

```
322 Объявляет — const TArray<FQosPingServerInfo>& Servers = DatacenterDefinition.Servers;
323 Объявляет — const int NumServers = Servers.Num();
325 Объявляет — const int ServerStartIdx = FMath::RandHelper(NumServers);
326 Объявляет — const int NumPings = NumTestsPerRegion;
328 Цикл — for (int PingIdx = 0; PingIdx < NumPings; ++PingIdx)
330   Объявляет — const int ServerIdx = (ServerStartIdx + PingIdx) % NumServers;
331   Объявляет — const FQosPingServerInfo& Server = Servers[ServerIdx];
333   Объявляет — FIcmpTarget Target(Server.Address, Server.Port);
334   Вызывает OutTargets.Add(Target)
337 Возвращает OutTargets
```

<a id="sym-544618"></a>

## UQosEvaluator::FindDatacenterByAddress

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 340 · function

```
FDatacenterQosInstance * const UQosEvaluator::FindDatacenterByAddress(TArray<FDatacenterQosInstance> & Datacenters,const FString & ServerAddress,int32 ServerPort)
```

AST · строки 340–356

```
344 Перебор — for (FDatacenterQosInstance& Datacenter : Datacenters)
346   Перебор — for (const FQosPingServerInfo& Server : Datacenter.Definition.Servers)
348     Если ((Server.Address == ServerAddress) && (Server.Port == ServerPort))
350       Возвращает &Datacenter
355 Возвращает nullptr
```

<a id="sym-544619"></a>

## UQosEvaluator::PingRegionServers

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 358 · function

```
bool UQosEvaluator::PingRegionServers(const FQosParams & InParams,const FOnQosSearchComplete & InQosSearchCompleteDelegate)
```

AST · строки 358–385

```
360 Объявляет — const int32 NumTestsPerRegion = InParams.NumTestsPerRegion;
362 Объявляет — TArray<FIcmpTarget> Targets;
363 Вызывает PopulatePingRequestList(Targets, Datacenters, NumTestsPerRegion)
365 Если (0 == Targets.Num())
368   Вызывает InQosSearchCompleteDelegate.ExecuteIfBound(EQosCompletionResult::Failure, Datacenters, nullptr, nullptr)
369   Возвращает false
373 Вызывает ResetDatacenterPingResults()
375 Объявляет — auto PingCompletionCallback = FIcmpEchoManyCompleteDelegate::CreateWeakLambda(this, [this, NumTestsPerRegion, InQosSearchCompleteDelegate](FIcmpEchoManyCompleteResult FinalResult) { // Process total data set from async task OnEchoManyCompleted(FinalResult, NumTestsPerRegion, InQosSearchCompleteDelegate); });
382 Вызывает FUDPPing::UDPEchoMany(Targets, InParams.Timeout, PingCompletionCallback)
384 Возвращает true
```

<a id="sym-544620"></a>

## UQosEvaluator::PingRegionServers::__anon30844daf0202

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.cpp, строка 377 · function

```
UQosEvaluator::PingRegionServers::__anon30844daf0202(FIcmpEchoManyCompleteResult FinalResult)
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [this, NumTestsPerRegion, InQosSearchCompleteDelegate]
379 Вызывает OnEchoManyCompleted(FinalResult, NumTestsPerRegion, InQosSearchCompleteDelegate)
```

<a id="sym-544621"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 34 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQosPingEvalComplete,EQosCompletionResult)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQosPingEvalComplete,EQosCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544622"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 44 · prototype

```
DECLARE_DELEGATE_FourParams(FOnQosSearchComplete,EQosCompletionResult,const TArray<FDatacenterQosInstance> &,FString *,FString *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQosSearchComplete,EQosCompletionResult,const TArray<FDatacenterQosInstance> &,FString *,FString *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-544623"></a>

## UQosEvaluator::FindDatacenters

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 71 · prototype

```
UE_API void UQosEvaluator::FindDatacenters(const FQosParams & InParams,const TArray<FQosRegionInfo> & InRegions,const TArray<FQosDatacenterInfo> & InDatacenters,const FOnQosSearchComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544606)

Комментарий исходника

```
Find all the advertised datacenters and begin the process of evaluating ping results
Will return the default datacenter in the event of failure or no advertised datacenters

@param InParams parameters defining the 
@param InRegions array of regions to query
@param InDatacenters array of datacenters to query
@param InCompletionDelegate delegate to fire when a datacenter choice has been made
```

<a id="sym-544624"></a>

## UQosEvaluator::IsActive

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 78 · function

```
bool UQosEvaluator::IsActive() const
```

AST · строки 78–78

```
78 Возвращает bInProgress
```

<a id="sym-544625"></a>

## UQosEvaluator::Cancel

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 83 · prototype

```
UE_API void UQosEvaluator::Cancel()
```

[Разбор связанной реализации](symbols-0545.md#sym-544605)

Комментарий исходника

```
Cancel the current QoS operation at the earliest opportunity
```

<a id="sym-544626"></a>

## UQosEvaluator::SetWorld

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 85 · prototype

```
UE_API void UQosEvaluator::SetWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0545.md#sym-544603)

<a id="sym-544627"></a>

## UQosEvaluator::IsCanceled

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 87 · function

```
bool UQosEvaluator::IsCanceled() const
```

AST · строки 87–87

```
87 Возвращает bCancelOperation
```

<a id="sym-544628"></a>

## UQosEvaluator::PingRegionServers

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 97 · prototype

```
UE_API bool UQosEvaluator::PingRegionServers(const FQosParams & InParams,const FOnQosSearchComplete & InQosSearchCompleteDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544619)

Комментарий исходника

```
Use the udp ping code to ping known servers

@param InParams parameters defining the request
@param InQosSearchCompleteDelegate delegate to fire when all regions have completed their tests
```

<a id="sym-544629"></a>

## UQosEvaluator::ResetDatacenterPingResults

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 101 · prototype

```
UE_API void UQosEvaluator::ResetDatacenterPingResults()
```

[Разбор связанной реализации](symbols-0545.md#sym-544615)

<a id="sym-544630"></a>

## UQosEvaluator::PopulatePingRequestList

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 103 · prototype

```
UE_API TArray<FIcmpTarget> & UQosEvaluator::PopulatePingRequestList(TArray<FIcmpTarget> & OutTargets,const TArray<FDatacenterQosInstance> & Datacenters,int32 NumTestsPerRegion)
```

[Разбор связанной реализации](symbols-0545.md#sym-544616)

<a id="sym-544631"></a>

## UQosEvaluator::PopulatePingRequestList

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 106 · prototype

```
UE_API TArray<FIcmpTarget> & UQosEvaluator::PopulatePingRequestList(TArray<FIcmpTarget> & OutTargets,const FQosDatacenterInfo & DatacenterDefinition,int32 NumTestsPerRegion)
```

[Разбор связанной реализации](symbols-0545.md#sym-544617)

<a id="sym-544632"></a>

## UQosEvaluator::FindDatacenterByAddress

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 109 · prototype

```
UE_API FDatacenterQosInstance * const UQosEvaluator::FindDatacenterByAddress(TArray<FDatacenterQosInstance> & Datacenters,const FString & ServerAddress,int32 ServerPort)
```

[Разбор связанной реализации](symbols-0545.md#sym-544618)

<a id="sym-544633"></a>

## UQosEvaluator::OnEchoManyCompleted

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 112 · prototype

```
UE_API void UQosEvaluator::OnEchoManyCompleted(FIcmpEchoManyCompleteResult FinalResult,int32 NumTestsPerRegion,const FOnQosSearchComplete & InQosSearchCompleteDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544610)

<a id="sym-544634"></a>

## UQosEvaluator::AreAllRegionsComplete

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 137 · prototype

```
UE_API bool UQosEvaluator::AreAllRegionsComplete()
```

[Разбор связанной реализации](symbols-0545.md#sym-544609)

Комментарий исходника

```
@return true if all ping requests have completed (new method)
```

<a id="sym-544635"></a>

## UQosEvaluator::CalculatePingAverages

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 144 · prototype

```
UE_API void UQosEvaluator::CalculatePingAverages(int32 TimeToDiscount=0)
```

[Разбор связанной реализации](symbols-0545.md#sym-544608)

Комментарий исходника

```
Take all found ping results and process them before consumption at higher levels

@param TimeToDiscount amount of time to subtract from calculation to compensate for external factors (frame rate, etc)
```

<a id="sym-544636"></a>

## UQosEvaluator::SetAnalyticsProvider

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 152 · prototype

```
UE_API void UQosEvaluator::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InAnalyticsProvider)
```

[Разбор связанной реализации](symbols-0545.md#sym-544604)

<a id="sym-544637"></a>

## UQosEvaluator::StartAnalytics

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 156 · prototype

```
UE_API void UQosEvaluator::StartAnalytics()
```

[Разбор связанной реализации](symbols-0545.md#sym-544611)

<a id="sym-544638"></a>

## UQosEvaluator::EndAnalytics

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 157 · prototype

```
UE_API void UQosEvaluator::EndAnalytics(EQosCompletionResult CompletionResult)
```

[Разбор связанной реализации](symbols-0545.md#sym-544612)

<a id="sym-544639"></a>

## UQosEvaluator::GetWorld

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 171 · prototype

```
UE_API UWorld * UQosEvaluator::GetWorld() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544613)

Комментарий исходника

```
Quick access to the current world
```

<a id="sym-544640"></a>

## UQosEvaluator::GetWorldTimerManager

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 174 · prototype

```
UE_API FTimerManager & UQosEvaluator::GetWorldTimerManager() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544614)

Комментарий исходника

```
Quick access to the world timer manager
```

<a id="sym-544641"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 177 · function

```
const TCHAR * ToString(EQosDatacenterResult Result)
```

AST · строки 177–196

```
179 Выбор ветви — switch (Result)
181   Ветка EQosDatacenterResult::Invalid
183     Возвращает TEXT("Invalid")
185   Ветка EQosDatacenterResult::Success
187     Возвращает TEXT("Success")
189   Ветка EQosDatacenterResult::Incomplete
191     Возвращает TEXT("Incomplete")
195 Возвращает TEXT("")
```

<a id="sym-544642"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Qos/Private/QosEvaluator.h, строка 198 · function

```
const TCHAR * ToString(EQosCompletionResult Result)
```

AST · строки 198–221

```
200 Выбор ветви — switch (Result)
202   Ветка EQosCompletionResult::Invalid
204     Возвращает TEXT("Invalid")
206   Ветка EQosCompletionResult::Success
208     Возвращает TEXT("Success")
210   Ветка EQosCompletionResult::Failure
212     Возвращает TEXT("Failure")
214   Ветка EQosCompletionResult::Canceled
216     Возвращает TEXT("Canceled")
220 Возвращает TEXT("")
```

<a id="sym-544643"></a>

## FQosInterface::Get

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 8 · function

```
TSharedRef<FQosInterface> FQosInterface::Get()
```

AST · строки 8–11

```
10 Возвращает FQosModule::Get().GetQosInterface()
```

<a id="sym-544644"></a>

## FQosInterface::FQosInterface

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 13 · function

```
FQosInterface::FQosInterface()
```

AST · строки 13–16

```
14 Инициализирует — : RegionManager(nullptr)
15 Пустое тело функции.
```

<a id="sym-544645"></a>

## FQosInterface::Init

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 18 · function

```
bool FQosInterface::Init()
```

AST · строки 18–22

```
20 Записывает в RegionManager значение NewObject<UQosRegionManager>()
21 Возвращает RegionManager != nullptr
```

<a id="sym-544646"></a>

## FQosInterface::AddReferencedObjects

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 24 · function

```
void FQosInterface::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 24–30

```
26 Если (RegionManager)
28   Вызывает Collector.AddReferencedObject(RegionManager)
```

<a id="sym-544647"></a>

## FQosInterface::GetDatacenterId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 33 · function

```
FString FQosInterface::GetDatacenterId()
```

Возвращает результат UQosRegionManager::GetDatacenterId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UQosRegionManager::GetDatacenterId()
```

<a id="sym-544648"></a>

## FQosInterface::GetAdvertisedSubregionId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 38 · function

```
FString FQosInterface::GetAdvertisedSubregionId()
```

Возвращает результат UQosRegionManager::GetAdvertisedSubregionId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UQosRegionManager::GetAdvertisedSubregionId()
```

<a id="sym-544649"></a>

## FQosInterface::BeginQosEvaluation

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 43 · function

```
void FQosInterface::BeginQosEvaluation(UWorld * World,const TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,const FSimpleDelegate & OnComplete)
```

AST · строки 43–47

```
45 Вызывает check(RegionManager)
46 Вызывает RegionManager->BeginQosEvaluation(World, AnalyticsProvider, OnComplete)
```

<a id="sym-544650"></a>

## FQosInterface::OnQosEvalComplete

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 49 · function

```
FQosInterface::FOnQosEvalCompleteDelegate & FQosInterface::OnQosEvalComplete()
```

Границы Ctags · строки 49–53

```
51 Вызывает check(RegionManager)
52 Возвращает RegionManager->OnQosEvalComplete()
```

<a id="sym-544651"></a>

## FQosInterface::IsQosEvaluationInProgress

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 55 · function

```
bool FQosInterface::IsQosEvaluationInProgress() const
```

AST · строки 55–59

```
57 Вызывает check(RegionManager)
58 Возвращает RegionManager->IsQosEvaluationInProgress()
```

<a id="sym-544652"></a>

## FQosInterface::GetRegionId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 61 · function

```
FString FQosInterface::GetRegionId() const
```

AST · строки 61–65

```
63 Вызывает check(RegionManager)
64 Возвращает RegionManager->GetRegionId()
```

<a id="sym-544653"></a>

## FQosInterface::GetBestRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 67 · function

```
FString FQosInterface::GetBestRegion() const
```

AST · строки 67–71

```
69 Вызывает check(RegionManager)
70 Возвращает RegionManager->GetBestRegion()
```

<a id="sym-544654"></a>

## FQosInterface::AllRegionsFound

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 73 · function

```
bool FQosInterface::AllRegionsFound() const
```

AST · строки 73–77

```
75 Вызывает check(RegionManager)
76 Возвращает RegionManager->AllRegionsFound()
```

<a id="sym-544655"></a>

## FQosInterface::GetRegionOptions

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 79 · function

```
const TArray<FRegionQosInstance> & FQosInterface::GetRegionOptions() const
```

Границы Ctags · строки 79–83

```
81 Вызывает check(RegionManager)
82 Возвращает RegionManager->GetRegionOptions()
```

<a id="sym-544656"></a>

## FQosInterface::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 85 · function

```
void FQosInterface::GetSubregionPreferences(const FString & RegionId,TArray<FString> & OutSubregions) const
```

AST · строки 85–89

```
87 Вызывает check(RegionManager)
88 Возвращает RegionManager->GetSubregionPreferences(RegionId, OutSubregions)
```

<a id="sym-544657"></a>

## FQosInterface::GetAllSubregionPingsMap

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 91 · function

```
TMap<FString,int64> FQosInterface::GetAllSubregionPingsMap() const
```

AST · строки 91–95

```
93 Вызывает check(RegionManager)
94 Возвращает RegionManager->GetAllSubregionPingsMap()
```

<a id="sym-544658"></a>

## FQosInterface::ForceSelectRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 97 · function

```
void FQosInterface::ForceSelectRegion(const FString & InRegionId)
```

AST · строки 97–101

```
99 Вызывает check(RegionManager)
100 Вызывает RegionManager->ForceSelectRegion(InRegionId)
```

<a id="sym-544659"></a>

## FQosInterface::IsUsableRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 103 · function

```
bool FQosInterface::IsUsableRegion(const FString & InRegionId) const
```

AST · строки 103–107

```
105 Вызывает check(RegionManager)
106 Возвращает RegionManager->IsUsableRegion(InRegionId)
```

<a id="sym-544660"></a>

## FQosInterface::SetSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 109 · function

```
bool FQosInterface::SetSelectedRegion(const FString & InRegionId)
```

AST · строки 109–113

```
111 Вызывает check(RegionManager)
112 Возвращает RegionManager->SetSelectedRegion(InRegionId)
```

<a id="sym-544661"></a>

## FQosInterface::ClearSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 115 · function

```
void FQosInterface::ClearSelectedRegion()
```

AST · строки 115–119

```
117 Вызывает check(RegionManager)
118 Вызывает RegionManager->ClearSelectedRegion()
```

<a id="sym-544662"></a>

## FQosInterface::DumpRegionStats

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 121 · function

```
void FQosInterface::DumpRegionStats()
```

AST · строки 121–125

```
123 Вызывает check(RegionManager)
124 Возвращает RegionManager->DumpRegionStats()
```

<a id="sym-544663"></a>

## FQosInterface::RegisterQoSSettingsChangedDelegate

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 127 · function

```
void FQosInterface::RegisterQoSSettingsChangedDelegate(const FSimpleDelegate & OnQoSSettingsChanged)
```

AST · строки 127–131

```
129 Вызывает check(RegionManager)
130 Вызывает RegionManager->RegisterQoSSettingsChangedDelegate(OnQoSSettingsChanged)
```

<a id="sym-544664"></a>

## FQosInterface::OnQosRegionIdChanged

Plugins/Online/OnlineFramework/Source/Qos/Private/QosInterface.cpp, строка 133 · function

```
FQosInterface::FOnQosRegionIdChanged & FQosInterface::OnQosRegionIdChanged()
```

Границы Ctags · строки 133–137

```
135 Вызывает check(RegionManager)
136 Возвращает RegionManager->OnQosRegionIdChanged()
```

<a id="sym-544665"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FQosModule,Qos)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-544666"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogQos)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-544667"></a>

## FQosModule::StartupModule

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 11 · function

```
void FQosModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-544668"></a>

## FQosModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 15 · function

```
void FQosModule::ShutdownModule()
```

AST · строки 15–19

```
17 Вызывает ensure(!QosInterface.IsValid() || QosInterface.IsUnique())
18 Записывает в QosInterface значение nullptr
```

<a id="sym-544669"></a>

## FQosModule::GetQosInterface

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 21 · function

```
TSharedRef<FQosInterface> FQosModule::GetQosInterface()
```

AST · строки 21–29

```
23 Если (!QosInterface.IsValid())
25   Записывает в QosInterface значение MakeShareable(new FQosInterface())
26   Вызывает QosInterface->Init()
28 Возвращает QosInterface.ToSharedRef()
```

<a id="sym-544670"></a>

## FQosModule::Exec_Runtime

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 31 · function

```
bool FQosModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 31–55

```
33 Объявляет — bool bWasHandled = false;
36 Если (FParse::Command(&Cmd, TEXT("Qos")))
38   Если (FParse::Command(&Cmd, TEXT("Ping")))
40     Вызывает GetQosInterface()->BeginQosEvaluation(InWorld, nullptr, FSimpleDelegate::CreateLambda([this]() { UE_LOGF(LogQos, Log, "ExecQosPingComplete!"); GetQosInterface()->DumpRegionStats(); }))
45     Записывает в bWasHandled значение true
47   Иначе
47     Если (FParse::Command(&Cmd, TEXT("DumpRegions")))
49       Вызывает GetQosInterface()->DumpRegionStats()
50       Записывает в bWasHandled значение true
54 Возвращает bWasHandled
```

<a id="sym-544671"></a>

## FQosModule::Exec_Runtime::__anon6c778b620102

Plugins/Online/OnlineFramework/Source/Qos/Private/QosModule.cpp, строка 41 · function

```
FQosModule::Exec_Runtime::__anon6c778b620102()
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this]
42 Вызывает UE_LOGF(LogQos, Log, "ExecQosPingComplete!")
43 Вызывает GetQosInterface()->DumpRegionStats()
```

<a id="sym-544672"></a>

## FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 30 · function

```
bool FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(const FDatacenterQosInstance & A,const FDatacenterQosInstance & B,const FQosSubspaceComparisonParams & ComparisonParams,const TCHAR * const SubspaceDelimiter)
```

AST · строки 30–50

```
36 Если (A.Definition.IsSubspace(SubspaceDelimiter) == B.Definition.IsSubspace(SubspaceDelimiter))
39   Возвращает A.AvgPingMs < B.AvgPingMs
43 Объявляет — const bool bAIsSubspace = A.Definition.IsSubspace(SubspaceDelimiter);
44 Объявляет — const FDatacenterQosInstance& Subspace = bAIsSubspace ? A : B;
45 Объявляет — const FDatacenterQosInstance& NonSubspace = bAIsSubspace ? B : A;
46 Объявляет — const bool bIsNonSubspaceRecommended = IsNonSubspaceRecommended(NonSubspace, Subspace, ComparisonParams);
48 Объявляет — const bool bResult = bIsNonSubspaceRecommended != bAIsSubspace;
49 Возвращает bResult
```

<a id="sym-544673"></a>

## FDatacenterQosInstance::IsNonSubspaceRecommended

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 52 · function

```
bool FDatacenterQosInstance::IsNonSubspaceRecommended(const FDatacenterQosInstance & NonSubspace,const FDatacenterQosInstance & Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

AST · строки 52–77

```
57 Объявляет — const int32 NonSubspacePingMs = NonSubspace.AvgPingMs;
58 Объявляет — const int32 SubspacePingMs = Subspace.AvgPingMs;
60 Если (NonSubspacePingMs < SubspacePingMs)
63   Возвращает true
66 Объявляет — const int32 PingMsDelta = NonSubspacePingMs - SubspacePingMs;
68 Объявляет — const float ScaledMaxToleranceMs = ComparisonParams.CalcScaledMaxToleranceMs(NonSubspacePingMs);
71 Объявляет — bool bDisqualify = (ComparisonParams.MaxNonSubspacePingMs > 0) && (NonSubspacePingMs > ComparisonParams.MaxNonSubspacePingMs);
72 Записывает в bDisqualify значение bDisqualify || ((ComparisonParams.MinSubspacePingMs > 0) && (SubspacePingMs < ComparisonParams.MinSubspacePingMs))
73 Записывает в bDisqualify значение bDisqualify || ((ComparisonParams.ConstantMaxToleranceMs > 0) && (PingMsDelta > ComparisonParams.ConstantMaxToleranceMs))
74 Записывает в bDisqualify значение bDisqualify || ((ComparisonParams.ScaledMaxTolerancePct > 0.0f) && (static_cast<float>(PingMsDelta) > ScaledMaxToleranceMs))
76 Возвращает !bDisqualify
```

<a id="sym-544674"></a>

## FDatacenterQosInstance::CompareBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 79 · function

```
const FDatacenterQosInstance & FDatacenterQosInstance::CompareBiasedTowardsNonSubspace(const FDatacenterQosInstance & NonSubspace,const FDatacenterQosInstance & Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

Границы Ctags · строки 79–85

```
83 Объявляет — const bool bPreferNonSubspace = IsNonSubspaceRecommended(NonSubspace, Subspace, ComparisonParams);
84 Возвращает bPreferNonSubspace ? NonSubspace : Subspace
```

<a id="sym-544675"></a>

## FDatacenterQosInstance::CompareBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 87 · function

```
const FDatacenterQosInstance * const FDatacenterQosInstance::CompareBiasedTowardsNonSubspace(const FDatacenterQosInstance * const NonSubspace,const FDatacenterQosInstance * const Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

AST · строки 87–95

```
91 Вызывает check(NonSubspace)
92 Вызывает check(Subspace)
93 Объявляет — const bool bPreferNonSubspace = IsNonSubspaceRecommended(*NonSubspace, *Subspace, ComparisonParams);
94 Возвращает bPreferNonSubspace ? NonSubspace : Subspace
```

<a id="sym-544676"></a>

## FRegionQosInstance::GetRegionResult

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 97 · function

```
EQosDatacenterResult FRegionQosInstance::GetRegionResult() const
```

AST · строки 97–115

```
99 Объявляет — EQosDatacenterResult Result = EQosDatacenterResult::Success;
100 Перебор — for (const FDatacenterQosInstance& Datacenter : DatacenterOptions)
102   Если (Datacenter.Result == EQosDatacenterResult::Invalid)
104     Записывает в Result значение EQosDatacenterResult::Invalid
105     Выходит из ближайшего цикла или switch — break;
107   Если (Datacenter.Result == EQosDatacenterResult::Incomplete)
109     Записывает в Result значение EQosDatacenterResult::Incomplete
110     Выходит из ближайшего цикла или switch — break;
114 Возвращает Result
```

<a id="sym-544677"></a>

## FRegionQosInstance::GetBestAvgPing

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 117 · function

```
int32 FRegionQosInstance::GetBestAvgPing() const
```

AST · строки 117–127

```
119 Объявляет — int32 BestPing = UNREACHABLE_PING;
120 Если (DatacenterOptions.Num() > 0)
123   Записывает в BestPing значение DatacenterOptions[0].AvgPingMs
126 Возвращает BestPing
```

<a id="sym-544678"></a>

## FRegionQosInstance::GetBestSubregion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 129 · function

```
FString FRegionQosInstance::GetBestSubregion() const
```

AST · строки 129–139

```
131 Объявляет — FString BestDatacenterId;
132 Если (DatacenterOptions.Num() > 0)
135   Записывает в BestDatacenterId значение DatacenterOptions[0].Definition.Id
138 Возвращает BestDatacenterId
```

<a id="sym-544679"></a>

## FRegionQosInstance::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 141 · function

```
void FRegionQosInstance::GetSubregionPreferences(TArray<FString> & OutSubregions) const
```

AST · строки 141–159

```
143 Ветка препроцессора — #if !UE_BUILD_SHIPPING
144   Объявляет — FString OverrideSubregion;
145   Если (FParse::Value(FCommandLine::Get(), TEXT("McpSubregion="), OverrideSubregion))
148     Вызывает OutSubregions.Add(OverrideSubregion)
149     Вызывает UE_LOGF(LogQos, Verbose, "[FRegionQosInstance::GetSubregionPreferences] overriding subregion to %ls", *OverrideSubregion)
150     Завершает вызов без значения
155 Перебор — for (const FDatacenterQosInstance& Option : DatacenterOptions)
157   Вызывает OutSubregions.Add(Option.Definition.Id)
```

<a id="sym-544680"></a>

## FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 161 · function

```
void FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc()
```

AST · строки 161–171

```
163 Вызывает UE_LOGF(LogQos, VeryVerbose, "[FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc] sorting datacenter results for region %ls", *GetRegionId())
166 Вызывает DatacenterOptions.Sort( [](const FDatacenterQosInstance& A, const FDatacenterQosInstance& B) { return A.AvgPingMs < B.AvgPingMs; } )
```

<a id="sym-544681"></a>

## FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc::__anon87cf587b0102

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 167 · function

```
FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc::__anon87cf587b0102(const FDatacenterQosInstance& A, const FDatacenterQosInstance& B)
```

Лямбда AST · строки 167–169

```
167 Захват лямбды — []
168 Возвращает A.AvgPingMs < B.AvgPingMs
```

<a id="sym-544682"></a>

## FRegionQosInstance::SortDatacenterSubspacesByRecommended

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 173 · function

```
void FRegionQosInstance::SortDatacenterSubspacesByRecommended(const FQosSubspaceComparisonParams & ComparisonParams,const TCHAR * const SubspaceDelimiter)
```

AST · строки 173–183

```
175 Вызывает UE_LOGF(LogQos, VeryVerbose, "[FRegionQosInstance::SortDatacenterSubspacesByRecommended] sorting datacenter results for region %ls", *GetRegionId())
178 Вызывает DatacenterOptions.Sort( [&ComparisonParams, &SubspaceDelimiter](const FDatacenterQosInstance& A, const FDatacenterQosInstance& B) { return FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(A, B, ComparisonParams, SubspaceDelimiter); } )
```

<a id="sym-544683"></a>

## FRegionQosInstance::SortDatacenterSubspacesByRecommended::__anon87cf587b0202

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 179 · function

```
FRegionQosInstance::SortDatacenterSubspacesByRecommended::__anon87cf587b0202(const FDatacenterQosInstance& A, const FDatacenterQosInstance& B)
```

Лямбда AST · строки 179–181

```
179 Захват лямбды — [&ComparisonParams, &SubspaceDelimiter]
180 Возвращает FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(A, B, ComparisonParams, SubspaceDelimiter)
```

<a id="sym-544684"></a>

## FRegionQosInstance::LogDatacenterResults

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 185 · function

```
void FRegionQosInstance::LogDatacenterResults() const
```

AST · строки 185–193

```
187 Вызывает UE_LOGF(LogQos, VeryVerbose, "Region %ls:", *GetRegionId())
189 Перебор — for (const FDatacenterQosInstance& Datacenter : DatacenterOptions)
191   Вызывает UE_LOGF(LogQos, VeryVerbose, "  %ls  avg ping: %dms, num responses: %d", *Datacenter.Definition.Id, Datacenter.AvgPingMs, Datacenter.NumResponses)
```

<a id="sym-544685"></a>

## UQosRegionManager::UQosRegionManager

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 198 · function

```
UQosRegionManager::UQosRegionManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 198–219

```
199 Инициализирует — : NumTestsPerRegion(3) , PingTimeout(5.0f) , bEnableSubspaceBiasOrder(false) , SubspaceDelimiter(SubspaceDelimiterDefault) , LastCheckTimestamp(0) , Evaluator(nullptr) , QosEvalResult(EQosCompletionResult::Invalid)
207 Вызывает check(GConfig)
208 Вызывает GConfig->GetString(TEXT("Qos"), TEXT("ForceRegionId"), ForceRegionId, GEngineIni)
211 Записывает в bRegionForcedViaCommandline значение FParse::Value(FCommandLine::Get(), TEXT("McpRegion="), ForceRegionId)
212 Если (!ForceRegionId.IsEmpty())
214   Вызывает ForceRegionId.ToUpperInline()
218 Объявляет — static FTrackedActivity Ta(TEXT("McpRegion"), *ForceRegionId, FTrackedActivity::ELight::None, FTrackedActivity::EType::Info);
```

<a id="sym-544686"></a>

## UQosRegionManager::PostReloadConfig

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 221 · function

```
void UQosRegionManager::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 221–284

```
223 Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::PostReloadConfig] begin")
224 Если (!HasAnyFlags(RF_ClassDefaultObject))
226   Цикл — for (int32 RegionIdx = RegionOptions.Num() - 1; RegionIdx >= 0; RegionIdx--)
228     Объявляет — FRegionQosInstance& RegionOption = RegionOptions[RegionIdx];
230     Объявляет — bool bFound = false;
231     Перебор — for (FQosRegionInfo& RegionDef : RegionDefinitions)
233       Если (RegionDef.RegionId == RegionOption.Definition.RegionId)
235         Записывает в bFound значение true
239     Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::PostReloadConfig] RegionId '%ls' found in RegionDefinitions? %d", *RegionOption.Definition.RegionId, bFound)
240     Если (!bFound)
243       Вызывает RegionOptions.RemoveAt(RegionIdx)
247   Цикл — for (int32 RegionIdx = 0; RegionIdx < RegionDefinitions.Num(); RegionIdx++)
249     Объявляет — FQosRegionInfo& RegionDef = RegionDefinitions[RegionIdx];
251     Объявляет — bool bFound = false;
252     Перебор — for (FRegionQosInstance& RegionOption : RegionOptions)
254       Если (RegionDef.RegionId == RegionOption.Definition.RegionId)
257         Записывает в RegionOption.Definition значение RegionDef
258         Записывает в bFound значение true
262     Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::PostReloadConfig] RegionId '%ls' found in RegionOptions? %d", *RegionDef.RegionId, bFound)
264     Если (!bFound)
267       Объявляет — FRegionQosInstance NewRegion(RegionDef);
268       Вызывает RegionOptions.Insert(NewRegion, RegionIdx)
272   Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::PostReloadConfig] firing OnQoSSettingsChanged delegate")
273   Вызывает OnQoSSettingsChangedDelegate.ExecuteIfBound()
276   Если (QosEvalResult != EQosCompletionResult::Invalid)
278     Вызывает TrySetDefaultRegion()
281   Вызывает RefreshUsableSubregions()
282   Вызывает SanityCheckDefinitions()
```

<a id="sym-544687"></a>

## UQosRegionManager::GetMaxPingMs

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 286 · function

```
int32 UQosRegionManager::GetMaxPingMs() const
```

AST · строки 286–294

```
288 Объявляет — int32 MaxPing = -1;
289 Если (GConfig->GetInt(TEXT("Qos"), TEXT("MaximumPingMs"), MaxPing, GEngineIni) && MaxPing > 0)
291   Возвращает MaxPing
293 Возвращает -1
```

<a id="sym-544688"></a>

## UQosRegionManager::IsSubspaceBiasOrderEnabled

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 296 · function

```
bool UQosRegionManager::IsSubspaceBiasOrderEnabled() const
```

AST · строки 296–310

```
299 Объявляет — bool bEnabledCommandLine = false;
300 Если (FParse::Bool(FCommandLine::Get(), TEXT("qossubspacebias="), bEnabledCommandLine))
302   Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::IsSubspaceBiasOrderEnabled] overridden by command-line to: %ls", *LexToString(bEnabledCommandLine))
303   Возвращает bEnabledCommandLine
306 Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::IsSubspaceBiasOrderEnabled] set in ini or defaulted to: %ls", *LexToString(bEnableSubspaceBiasOrder))
309 Возвращает bEnableSubspaceBiasOrder
```

<a id="sym-544689"></a>

## UQosRegionManager::IsSubspaceBiasOrderEnabled

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 312 · function

```
bool UQosRegionManager::IsSubspaceBiasOrderEnabled(const FQosRegionInfo & RegionDefinition) const
```

AST · строки 312–315

```
314 Возвращает IsSubspaceBiasOrderEnabled() && RegionDefinition.bAllowSubspaceBias
```

<a id="sym-544690"></a>

## UQosRegionManager::RefreshUsableSubregions

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 317 · function

```
void UQosRegionManager::RefreshUsableSubregions()
```

AST · строки 317–345

```
319 Объявляет — TArray<const FDatacenterQosInstance*> UsableDatacentersByPing;
320 Вызывает UsableDatacentersByPing.Reserve(DatacenterDefinitions.Num())
321 Перебор — for (const FRegionQosInstance& RegionInstance : RegionOptions)
323   Если (RegionInstance.IsUsable())
325     Перебор — for (const FDatacenterQosInstance& DatacenterInstance : RegionInstance.DatacenterOptions)
327       Вызывает UsableDatacentersByPing.Add(&DatacenterInstance)
332 Вызывает UsableDatacentersByPing.Sort( [&SubspaceBiasParams = SubspaceBiasParams, SubspaceDelimiter = GetSubspaceDelimiter()](const FDatacenterQosInstance& A, const FDatacenterQosInstance& B) { return FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(A, B, SubspaceBiasParams, SubspaceDelimiter); })
337 Вызывает UsableSubregions.Empty(UsableDatacentersByPing.Num())
338 Вызывает Algo::Transform(UsableDatacentersByPing, UsableSubregions, [](const FDatacenterQosInstance* Datacenter) { return Datacenter->Definition.Id; })
344 Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::RefreshUsableSubregions] Refreshed subreion list. [%ls]", *FString::Join(UsableSubregions, TEXT(",")))
```

<a id="sym-544691"></a>

## UQosRegionManager::RefreshUsableSubregions::__anon87cf587b0302

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 333 · function

```
UQosRegionManager::RefreshUsableSubregions::__anon87cf587b0302(const FDatacenterQosInstance& A, const FDatacenterQosInstance& B)
```

Лямбда AST · строки 333–335

```
333 Захват лямбды — [&SubspaceBiasParams = SubspaceBiasParams, SubspaceDelimiter = GetSubspaceDelimiter()]
334 Возвращает FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(A, B, SubspaceBiasParams, SubspaceDelimiter)
```

<a id="sym-544692"></a>

## UQosRegionManager::RefreshUsableSubregions::__anon87cf587b0402

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 340 · function

```
UQosRegionManager::RefreshUsableSubregions::__anon87cf587b0402(const FDatacenterQosInstance* Datacenter)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает Datacenter->Definition.Id
```

<a id="sym-544693"></a>

## UQosRegionManager::GetDatacenterId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 348 · function

```
FString UQosRegionManager::GetDatacenterId()
```

AST · строки 348–380

```
350 Операция — struct FDcidInfo { FDcidInfo() { FString OverrideDCID; if (FParse::Value(FCommandLine::Get(), TEXT("DCID="), OverrideDCID)) { // DCID specified on command line DCIDString = OverrideDCID.ToUpper(); } else { FString DefaultDCID; check(GConfig); if (GConfig->GetString(TEXT("Qos"), TEXT("DCID"), DefaultDCID, GEngineIni)) { // DCID specified in ini file DCIDString = DefaultDCID.ToUpper(); } } } FString DCIDString; }
378 Объявляет — FDcidInfo DCID;
379 Возвращает DCID.DCIDString
```

<a id="sym-544694"></a>

## UQosRegionManager::GetDatacenterId::FDcidInfo::FDcidInfo

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 352 · function

```
UQosRegionManager::GetDatacenterId::FDcidInfo::FDcidInfo()
```

AST · строки 352–370

```
354 Объявляет — FString OverrideDCID;
355 Если (FParse::Value(FCommandLine::Get(), TEXT("DCID="), OverrideDCID))
358   Записывает в DCIDString значение OverrideDCID.ToUpper()
360 Иначе
362   Объявляет — FString DefaultDCID;
363   Вызывает check(GConfig)
364   Если (GConfig->GetString(TEXT("Qos"), TEXT("DCID"), DefaultDCID, GEngineIni))
367     Записывает в DCIDString значение DefaultDCID.ToUpper()
```

<a id="sym-544695"></a>

## UQosRegionManager::GetAdvertisedSubregionId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 382 · function

```
FString UQosRegionManager::GetAdvertisedSubregionId()
```

AST · строки 382–414

```
384 Операция — struct FSubregion { FSubregion() { FString OverrideSubregion; if (FParse::Value(FCommandLine::Get(), TEXT("McpSubregion="), OverrideSubregion)) { // Subregion specified on command line SubregionString = OverrideSubregion.ToUpper(); } else { FString DefaultSubregion; check(GConfig); if (GConfig->GetString(TEXT("Qos"), TEXT("McpSubregion"), DefaultSubregion, GEngineIni)) { // DCID specified in ini file SubregionString = DefaultSubregion.ToUpper(); } } } FString SubregionString; }
412 Объявляет — FSubregion Subregion;
413 Возвращает Subregion.SubregionString
```

<a id="sym-544696"></a>

## UQosRegionManager::GetAdvertisedSubregionId::FSubregion::FSubregion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 386 · function

```
UQosRegionManager::GetAdvertisedSubregionId::FSubregion::FSubregion()
```

AST · строки 386–404

```
388 Объявляет — FString OverrideSubregion;
389 Если (FParse::Value(FCommandLine::Get(), TEXT("McpSubregion="), OverrideSubregion))
392   Записывает в SubregionString значение OverrideSubregion.ToUpper()
394 Иначе
396   Объявляет — FString DefaultSubregion;
397   Вызывает check(GConfig)
398   Если (GConfig->GetString(TEXT("Qos"), TEXT("McpSubregion"), DefaultSubregion, GEngineIni))
401     Записывает в SubregionString значение DefaultSubregion.ToUpper()
```

<a id="sym-544697"></a>

## UQosRegionManager::BeginQosEvaluation

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 416 · function

```
void UQosRegionManager::BeginQosEvaluation(UWorld * World,const TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,const FSimpleDelegate & OnComplete)
```

AST · строки 416–452

```
418 Вызывает check(World)
420 Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::BeginQosEvaluation] starting!")
422 Если ((RegionOptions.Num() > 0) && (QosEvalResult == EQosCompletionResult::Success) && (FDateTime::UtcNow() - LastCheckTimestamp).GetTotalSeconds() <= LAST_REGION_EVALUATION)
426   Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::BeginQosEvaluation] cached results are valid (from %.2f sec ago), using those", (FDateTime::UtcNow() - LastCheckTimestamp).GetTotalSeconds())
427   Вызывает World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([OnComplete]() { OnComplete.ExecuteIfBound(); }))
431   Завершает вызов без значения
435 Вызывает OnQosEvalCompleteDelegate.Add(OnComplete)
438 Если (Evaluator == nullptr)
440   Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::BeginQosEvaluation] no eval in progress, creating new evaluator")
442   Записывает в Evaluator значение NewObject<UQosEvaluator>()
443   Вызывает Evaluator->AddToRoot()
444   Вызывает Evaluator->SetWorld(World)
445   Вызывает Evaluator->SetAnalyticsProvider(AnalyticsProvider)
447   Объявляет — FQosParams Params;
448   Записывает в Params.NumTestsPerRegion значение NumTestsPerRegion
449   Записывает в Params.Timeout значение PingTimeout
450   Вызывает Evaluator->FindDatacenters(Params, RegionDefinitions, DatacenterDefinitions, FOnQosSearchComplete::CreateUObject(this, &UQosRegionManager::OnQosEvaluationComplete))
```

<a id="sym-544698"></a>

## UQosRegionManager::BeginQosEvaluation::__anon87cf587b0502

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 428 · function

```
UQosRegionManager::BeginQosEvaluation::__anon87cf587b0502()
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [OnComplete]
429 Вызывает OnComplete.ExecuteIfBound()
```

<a id="sym-544699"></a>

## UQosRegionManager::IsQosEvaluationInProgress

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 454 · function

```
bool UQosRegionManager::IsQosEvaluationInProgress() const
```

Результат определяет оператор != для левого операнда Evaluator и правого операнда nullptr.

AST · строки 454–457

```
456 Возвращает Evaluator != nullptr
```

<a id="sym-544700"></a>

## UQosRegionManager::OnQosEvaluationComplete

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 459 · function

```
void UQosRegionManager::OnQosEvaluationComplete(EQosCompletionResult Result,const TArray<FDatacenterQosInstance> & DatacenterInstances,FString * OutSelectedRegion,FString * OutSelectedSubRegion)
```

AST · строки 459–579

```
462 Если (Evaluator != nullptr)
464   Вызывает Evaluator->RemoveFromRoot()
465   Вызывает Evaluator->MarkAsGarbage()
466   Записывает в Evaluator значение nullptr
468 Записывает в QosEvalResult значение Result
469 Вызывает RegionOptions.Empty(RegionDefinitions.Num())
471 Объявляет — TMultiMap<FString, FDatacenterQosInstance> DatacenterMap;
472 Перебор — for (const FDatacenterQosInstance& Datacenter : DatacenterInstances)
474   Вызывает DatacenterMap.Add(Datacenter.Definition.RegionId, Datacenter)
477 Объявляет — const bool bSubspaceBiasEnabled = IsSubspaceBiasOrderEnabled();
478 Объявляет — const TCHAR* const Delim = GetSubspaceDelimiter();
480 Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::OnQosEvaluationComplete] bSubspaceBiasEnabled=%ls", *LexToString(bSubspaceBiasEnabled))
482 Ветка препроцессора — #if DEBUG_SUBCOMPARE_BY_SUBSPACE
485   Вызывает TestCompareDatacentersBySubspace()
486   Вызывает TestSortDatacenterSubspacesByRecommended()
488   Объявляет — FRegionQosInstance TestRegion = TestCreateExampleRegionResult();
489   Вызывает TestRegion.SortDatacenterSubspacesByRecommended(TestRegion.Definition.SubspaceBiasParams, TEXT("_"))
493 Перебор — for (const FQosRegionInfo& RegionInfo : RegionDefinitions)
495   Если (RegionInfo.IsPingable())
497     Если (DatacenterMap.Num(RegionInfo.RegionId))
500       Объявляет — FRegionQosInstance* NewRegion = new (RegionOptions) FRegionQosInstance(RegionInfo);
501       Вызывает DatacenterMap.MultiFind(RegionInfo.RegionId, NewRegion->DatacenterOptions)
503       Объявляет — const bool bSubspaceBias = bSubspaceBiasEnabled && RegionInfo.bAllowSubspaceBias;
505       Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::OnQosEvaluationComplete] pre-sort results for region=%ls, bias=%ls", *RegionInfo.RegionId, *LexToString(bSubspaceBias))
507       Вызывает NewRegion->LogDatacenterResults()
509       Если (bSubspaceBias)
513         Объявляет — const FQosSubspaceComparisonParams ComparisonParams = RegionInfo.SubspaceBiasParams;
514         Вызывает NewRegion->SortDatacenterSubspacesByRecommended(ComparisonParams, Delim)
516       Иначе
519         Вызывает NewRegion->SortDatacenterOptionsByAvgPingAsc()
522       Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::OnQosEvaluationComplete] post-sort results for region=%ls, bias=%ls", *RegionInfo.RegionId, *LexToString(bSubspaceBias))
524       Вызывает NewRegion->LogDatacenterResults()
526     Иначе
528       Вызывает UE_LOGF(LogQos, Warning, "No datacenters for region %ls", *RegionInfo.RegionId)
533 Вызывает RefreshUsableSubregions()
534 Записывает в LastCheckTimestamp значение FDateTime::UtcNow()
536 Если (!SelectedRegionId.IsEmpty() && SelectedRegionId == NO_REGION)
539   Вызывает ForceSelectRegion(SelectedRegionId)
543 Если (RegionOptions.Num() <= 0)
545   Записывает в QosEvalResult значение EQosCompletionResult::Failure
548 Если (QosEvalResult == EQosCompletionResult::Success || QosEvalResult == EQosCompletionResult::Failure)
551   Если (RegionOptions.Num() > 0)
554     Вызывает TrySetDefaultRegion()
557 Объявляет — FString BestRegion = GetBestRegion();
558 Объявляет — TArray<FString> BestRegionSubregions;
559 Вызывает GetSubregionPreferences(BestRegion, BestRegionSubregions)
560 Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::OnQosEvaluationComplete] ping eval has completed.  Best region is '%ls', recommended subregion is '%ls'", *BestRegion, BestRegionSubregions.Num() ? *BestRegionSubregions[0] : TEXT("NONE"))
563 Если (OutSelectedRegion)
565   Записывает в *OutSelectedRegion значение BestRegion
568 Если (OutSelectedSubRegion)
570   Записывает в *OutSelectedSubRegion значение BestRegionSubregions.Num() ? *BestRegionSubregions[0] : FString()
573 Ветка препроцессора — #if DEBUG_SUBCOMPARE_BY_SUBSPACE
574   Вызывает DumpRegionStats()
577 Вызывает OnQosEvalCompleteDelegate.Broadcast()
578 Вызывает OnQosEvalCompleteDelegate.Clear()
```

<a id="sym-544701"></a>

## UQosRegionManager::GetRegionId

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 581 · function

```
FString UQosRegionManager::GetRegionId() const
```

AST · строки 581–609

```
583 Если (!ForceRegionId.IsEmpty())
588   Возвращает ForceRegionId
591 Если (QosEvalResult == EQosCompletionResult::Invalid)
593   Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::GetRegionId] No QoS result: \"%ls\"", NO_REGION)
597   Возвращает NO_REGION
600 Если (SelectedRegionId.IsEmpty())
603   Вызывает UE_LOGF(LogQos, Verbose, "No region currently set.")
604   Возвращает NO_REGION
607 Вызывает UE_LOGF(LogQos, VeryVerbose, "[UQosRegionManager::GetRegionId] Selected region: \"%ls\"", *SelectedRegionId)
608 Возвращает SelectedRegionId
```

<a id="sym-544702"></a>

## UQosRegionManager::GetSubspaceDelimiter

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 611 · function

```
const TCHAR * UQosRegionManager::GetSubspaceDelimiter() const
```

AST · строки 611–614

```
613 Возвращает SubspaceDelimiter.IsEmpty() ? SubspaceDelimiterDefault : *SubspaceDelimiter
```

<a id="sym-544703"></a>

## UQosRegionManager::FindQosRegionById

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 616 · function

```
const FRegionQosInstance * UQosRegionManager::FindQosRegionById(const TArray<FRegionQosInstance> & Regions,const FString & RegionId)
```

AST · строки 616–625

```
618 Объявляет — const FRegionQosInstance* Found = Regions.FindByPredicate( [&RegionId](const FRegionQosInstance& Elem) { return Elem.Definition.RegionId == RegionId; } );
624 Возвращает Found
```

<a id="sym-544704"></a>

## UQosRegionManager::FindQosRegionById::__anon87cf587b0602

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 619 · function

```
UQosRegionManager::FindQosRegionById::__anon87cf587b0602(const FRegionQosInstance& Elem)
```

Лямбда AST · строки 619–621

```
619 Захват лямбды — [&RegionId]
620 Возвращает Elem.Definition.RegionId == RegionId
```

<a id="sym-544705"></a>

## UQosRegionManager::FindBestQosRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 627 · function

```
const FRegionQosInstance * UQosRegionManager::FindBestQosRegion(const TArray<FRegionQosInstance> & Regions)
```

AST · строки 627–644

```
629 Объявляет — int32 LowestRegionPing = UNREACHABLE_PING;
630 Объявляет — const FRegionQosInstance* BestRegion = nullptr;
634 Перебор — for (const FRegionQosInstance& Region : Regions)
636   Если (Region.IsAutoAssignable() && Region.GetBestAvgPing() < LowestRegionPing)
638     Записывает в LowestRegionPing значение Region.GetBestAvgPing()
639     Записывает в BestRegion значение &Region
643 Возвращает BestRegion
```

<a id="sym-544706"></a>

## UQosRegionManager::GetBestRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 646 · function

```
FString UQosRegionManager::GetBestRegion() const
```

AST · строки 646–663

```
648 Если (!ForceRegionId.IsEmpty())
650   Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::GetBestRegion] Force region: %ls", *ForceRegionId)
652   Возвращает ForceRegionId
655 Объявляет — const TArray<FRegionQosInstance>& LocalRegionOptions = GetRegionOptions();
656 Объявляет — const FRegionQosInstance* BestRegion = FindBestQosRegion(LocalRegionOptions);
657 Объявляет — const FString BestRegionId = BestRegion ? BestRegion->Definition.RegionId : FString();
659 Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::GetBestRegion] Best region: \"%ls\"  (Current selected: \"%ls\")", *BestRegionId, *SelectedRegionId)
662 Возвращает BestRegionId
```

<a id="sym-544707"></a>

## UQosRegionManager::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 665 · function

```
void UQosRegionManager::GetSubregionPreferences(const FString & RegionId,TArray<FString> & OutSubregions) const
```

AST · строки 665–682

```
667 Если (QosCvars::bIncludeAllSubregionPreferences && !bRegionForcedViaCommandline)
669   Записывает в OutSubregions значение UsableSubregions
670   Завершает вызов без значения
673 Объявляет — const TArray<FRegionQosInstance>& LocalRegionOptions = GetRegionOptions();
674 Перебор — for (const FRegionQosInstance& Region : LocalRegionOptions)
676   Если (Region.Definition.RegionId == RegionId)
678     Вызывает Region.GetSubregionPreferences(OutSubregions)
679     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-544708"></a>

## UQosRegionManager::GetAllSubregionPingsMap

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 684 · function

```
TMap<FString,int64> UQosRegionManager::GetAllSubregionPingsMap() const
```

AST · строки 684–695

```
686 Объявляет — TMap<FString, int64> Pings;
687 Перебор — for (const FRegionQosInstance& Region : RegionOptions)
689   Перебор — for (const FDatacenterQosInstance& Option : Region.DatacenterOptions)
691     Вызывает Pings.Add(Option.Definition.Id, Option.AvgPingMs)
694 Возвращает Pings
```

<a id="sym-544709"></a>

## UQosRegionManager::GetRegionOptions

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 697 · function

```
const TArray<FRegionQosInstance> & UQosRegionManager::GetRegionOptions() const
```

Границы Ctags · строки 697–730

```
699 Если (ForceRegionId.IsEmpty())
701   Возвращает RegionOptions
704 Объявляет — static TArray<FRegionQosInstance> ForcedRegionOptions;
705 Вызывает ForcedRegionOptions.Empty(1)
706 Перебор — for (const FRegionQosInstance& RegionOption : RegionOptions)
708   Если (RegionOption.Definition.RegionId == ForceRegionId)
710     Вызывает ForcedRegionOptions.Add(RegionOption)
713 Ветка препроцессора — #if !UE_BUILD_SHIPPING
714   Если (ForcedRegionOptions.Num() == 0)
716     Объявляет — FRegionQosInstance FakeRegionInfo;
717     Записывает в FakeRegionInfo.Definition.DisplayName значение NSLOCTEXT("MMRegion", "DevRegion", "Development")
718     Записывает в FakeRegionInfo.Definition.RegionId значение ForceRegionId
719     Записывает в FakeRegionInfo.Definition.bEnabled значение true
720     Записывает в FakeRegionInfo.Definition.bVisible значение true
721     Записывает в FakeRegionInfo.Definition.bAutoAssignable значение false
722     Объявляет — FDatacenterQosInstance FakeDatacenterInfo;
723     Записывает в FakeDatacenterInfo.Result значение EQosDatacenterResult::Success
724     Записывает в FakeDatacenterInfo.AvgPingMs значение 0
725     Вызывает FakeRegionInfo.DatacenterOptions.Add(MoveTemp(FakeDatacenterInfo))
726     Вызывает ForcedRegionOptions.Add(MoveTemp(FakeRegionInfo))
729 Возвращает ForcedRegionOptions
```

<a id="sym-544710"></a>

## UQosRegionManager::ForceSelectRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 732 · function

```
void UQosRegionManager::ForceSelectRegion(const FString & InRegionId)
```

AST · строки 732–752

```
734 Если (!bRegionForcedViaCommandline)
736   Записывает в QosEvalResult значение EQosCompletionResult::Success
737   Записывает в ForceRegionId значение InRegionId.ToUpper()
739   Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::ForceSelectRegion] Force region: \"%ls\"", *ForceRegionId)
742   Если (!SetSelectedRegion(ForceRegionId, true))
744     Вызывает UE_LOGF(LogQos, Log, "Failed to force set region id %ls", *ForceRegionId)
745     Вызывает ForceRegionId.Empty()
748 Иначе
750   Вызывает UE_LOGF(LogQos, Log, "Forcing region %ls skipped because commandline override used %ls", *InRegionId, *ForceRegionId)
```

<a id="sym-544711"></a>

## UQosRegionManager::TrySetDefaultRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 754 · function

```
void UQosRegionManager::TrySetDefaultRegion()
```

AST · строки 754–775

```
756 Если (!IsRunningDedicatedServer())
758   Объявляет — const FString& RegionId = GetRegionId();
759   Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::TrySetDefaultRegion] setting default from GetRegionId() (%ls)", *RegionId)
762   Если (!SetSelectedRegion(RegionId))
764     Объявляет — FString BestRegionId = GetBestRegion();
765     Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::TrySetDefaultRegion] setting default from best (%ls)", *BestRegionId)
767     Если (!SetSelectedRegion(BestRegionId))
769       Вызывает UE_LOGF(LogQos, Warning, "Unable to set a good region!  Wanted to set '%ls'; fall back to '%ls' failed; current selected: '%ls'", *GetRegionId(), *BestRegionId, *SelectedRegionId)
771       Вызывает DumpRegionStats()
```

<a id="sym-544712"></a>

## UQosRegionManager::IsUsableRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 777 · function

```
bool UQosRegionManager::IsUsableRegion(const FString & InRegionId) const
```

AST · строки 777–790

```
779 Объявляет — const TArray<FRegionQosInstance>& LocalRegionOptions = GetRegionOptions();
780 Перебор — for (const FRegionQosInstance& RegionInfo : LocalRegionOptions)
782   Если (RegionInfo.Definition.RegionId == InRegionId)
784     Возвращает RegionInfo.IsUsable()
788 Вызывает UE_LOGF(LogQos, Log, "IsUsableRegion: failed to find region id %ls", *InRegionId)
789 Возвращает false
```

<a id="sym-544713"></a>

## UQosRegionManager::SetSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 792 · function

```
bool UQosRegionManager::SetSelectedRegion(const FString & InRegionId,bool bForce)
```

AST · строки 792–830

```
795 Если (bForce || QosEvalResult == EQosCompletionResult::Success)
798   Объявляет — FString RegionId = InRegionId.ToUpper();
800   Объявляет — const TArray<FRegionQosInstance>& LocalRegionOptions = GetRegionOptions();
801   Перебор — for (const FRegionQosInstance& RegionInfo : LocalRegionOptions)
803     Если (RegionInfo.Definition.RegionId == RegionId)
805       Если (RegionInfo.IsUsable())
807         Объявляет — FString OldRegionId(SelectedRegionId);
808         Записывает в SelectedRegionId значение MoveTemp(RegionId)
810         Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::SetSelectedRegion] Old: \"%ls\"  New: \"%ls\"  (force? %ls)", *OldRegionId, *SelectedRegionId, *LexToString(bForce))
813         Вызывает OnQosRegionIdChanged().Broadcast(OldRegionId, SelectedRegionId)
814         Возвращает true
816       Иначе
818         Возвращает false
825 Если (!InRegionId.IsEmpty() && (InRegionId != NO_REGION))
827   Вызывает UE_LOGF(LogQos, Log, "SetSelectedRegion: failed to find region id %ls", *InRegionId)
829 Возвращает false
```

<a id="sym-544714"></a>

## UQosRegionManager::ClearSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 832 · function

```
void UQosRegionManager::ClearSelectedRegion()
```

AST · строки 832–843

```
834 Вызывает UE_LOGF(LogQos, Verbose, "[UQosRegionManager::ClearSelectedRegion] Selected region: \"%ls\"  Forced region: \"%ls\"  bRegionForcedViaCommandline=%ls", *SelectedRegionId, *ForceRegionId, *LexToString(bRegionForcedViaCommandline))
838 Вызывает SelectedRegionId.Empty()
839 Если (!bRegionForcedViaCommandline)
841   Вызывает ForceRegionId.Empty()
```

<a id="sym-544715"></a>

## UQosRegionManager::AllRegionsFound

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 845 · function

```
bool UQosRegionManager::AllRegionsFound() const
```

AST · строки 845–867

```
847 Объявляет — int32 NumDatacenters = 0;
848 Перебор — for (const FQosDatacenterInfo& Datacenter : DatacenterDefinitions)
850   Если (Datacenter.IsPingable())
852     Операция — ++NumDatacenters
856 Объявляет — int32 NumDatacentersWithGoodResponses = 0;
857 Перебор — for (const FRegionQosInstance& Region : RegionOptions)
859   Перебор — for (const FDatacenterQosInstance& Datacenter : Region.DatacenterOptions)
861     Объявляет — const bool bGoodPercentage = (((float)Datacenter.NumResponses / (float)NumTestsPerRegion) >= 0.5f);
862     Обновляет NumDatacentersWithGoodResponses операцией += с bGoodPercentage ? 1 : 0
866 Возвращает (NumDatacenters > 0) && (NumDatacentersWithGoodResponses > 0) && (NumDatacenters == NumDatacentersWithGoodResponses)
```

<a id="sym-544716"></a>

## UQosRegionManager::SanityCheckDefinitions

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 869 · function

```
void UQosRegionManager::SanityCheckDefinitions() const
```

AST · строки 869–962

```
872 Перебор — for (const FQosRegionInfo& Region : RegionDefinitions)
874   Вызывает UE_CLOGF(!Region.IsValid(), LogQos, Warning, "Invalid QOS region entry!")
878 Перебор — for (const FQosDatacenterInfo& Datacenter : DatacenterDefinitions)
880   Вызывает UE_CLOGF(!Datacenter.IsValid(), LogQos, Warning, "Invalid QOS datacenter entry!")
884 Перебор — for (const FQosDatacenterInfo& Datacenter : DatacenterDefinitions)
886   Объявляет — bool bFoundParentRegion = false;
887   Перебор — for (const FQosRegionInfo& Region : RegionDefinitions)
889     Если (Datacenter.RegionId == Region.RegionId)
891       Записывает в bFoundParentRegion значение true
892       Выходит из ближайшего цикла или switch — break;
896   Если (!bFoundParentRegion)
898     Вызывает UE_LOGF(LogQos, Warning, "Datacenter %ls has undefined parent region %ls", *Datacenter.Id, *Datacenter.RegionId)
903 Перебор — for (const FQosRegionInfo& Region : RegionDefinitions)
905   Объявляет — int32 NumDatacenters = 0;
906   Объявляет — int32 NumPingableDatacenters = 0;
907   Перебор — for (const FQosDatacenterInfo& Datacenter : DatacenterDefinitions)
909     Если (Datacenter.RegionId == Region.RegionId)
911       Операция — NumDatacenters++
912       Если (Datacenter.IsPingable())
914         Операция — NumPingableDatacenters++
919   Если (NumDatacenters == 0)
921     Вызывает UE_LOGF(LogQos, Warning, "Region %ls has no datacenters", *Region.RegionId)
924   Если (NumDatacenters > 0 && NumPingableDatacenters == 0)
926     Вызывает UE_LOGF(LogQos, Warning, "Region %ls has %d datacenters, all disabled", *Region.RegionId, NumDatacenters)
931 Объявляет — int32 NumAutoAssignableRegions = 0;
932 Перебор — for (const FQosRegionInfo& Region : RegionDefinitions)
934   Если (Region.IsAutoAssignable())
936     Объявляет — int32 NumPingableDatacenters = 0;
937     Перебор — for (const FQosDatacenterInfo& Datacenter : DatacenterDefinitions)
939       Если (Datacenter.RegionId == Region.RegionId)
941         Если (Datacenter.IsPingable())
943           Операция — NumPingableDatacenters++
948     Если (NumPingableDatacenters)
950       Операция — NumAutoAssignableRegions++
953     Вызывает UE_LOGF(LogQos, Display, "AutoRegion %ls: %d datacenters available", *Region.RegionId, NumPingableDatacenters)
958 Если (NumAutoAssignableRegions == 0)
960   Вызывает UE_LOGF(LogQos, Warning, "No auto assignable regions available!")
```

<a id="sym-544717"></a>

## UQosRegionManager::DumpRegionStats

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 964 · function

```
void UQosRegionManager::DumpRegionStats() const
```

AST · строки 964–1032

```
966 Вызывает UE_LOGF(LogQos, Display, "Region Info:")
967 Вызывает UE_LOGF(LogQos, Display, "Current: %ls ", *SelectedRegionId)
968 Если (!ForceRegionId.IsEmpty())
970   Вызывает UE_LOGF(LogQos, Display, "Forced: %ls ", *ForceRegionId)
973 Объявляет — TMultiMap<FString, const FQosDatacenterInfo*> DatacentersByRegion;
974 Перебор — for (const FQosDatacenterInfo& DatacenterDef : DatacenterDefinitions)
976   Вызывает DatacentersByRegion.Emplace(DatacenterDef.RegionId, &DatacenterDef)
979 Объявляет — TMap<FString, const FRegionQosInstance* const> RegionInstanceByRegion;
980 Перебор — for (const FRegionQosInstance& Region : RegionOptions)
982   Вызывает RegionInstanceByRegion.Emplace(Region.Definition.RegionId, &Region)
986 Вызывает UE_LOGF(LogQos, Display, "Definitions:")
987 Перебор — for (const FQosRegionInfo& RegionDef : RegionDefinitions)
989   Объявляет — const FRegionQosInstance* const* RegionInst = RegionInstanceByRegion.Find(RegionDef.RegionId);
991   Объявляет — TArray<const FQosDatacenterInfo*> OutValues;
992   Вызывает DatacentersByRegion.MultiFind(RegionDef.RegionId, OutValues)
994   Вызывает UE_LOGF(LogQos, Display, "\tRegion: %ls [%ls] (%d datacenters)", *RegionDef.DisplayName.ToString(), *RegionDef.RegionId, OutValues.Num())
995   Вызывает UE_LOGF(LogQos, Display, "\t Enabled: %d Visible: %d Beta: %d", RegionDef.bEnabled, RegionDef.bVisible, RegionDef.bAutoAssignable)
997   Объявляет — TSet<FString> FoundSubregions;
998   Если (RegionInst)
1000     Перебор — for (const FDatacenterQosInstance& Datacenter : (*RegionInst)->DatacenterOptions)
1002       Перебор — for (const FQosDatacenterInfo* DatacenterDef : OutValues)
1004         Если (DatacenterDef->Id == Datacenter.Definition.Id)
1006           Вызывает FoundSubregions.Add(DatacenterDef->Id)
1007           Объявляет — float ResponsePercent = (static_cast<float>(Datacenter.NumResponses) / static_cast<float>(NumTestsPerRegion)) * 100.0f;
1008           Вызывает UE_LOGF(LogQos, Display, "\t  Datacenter: %ls%ls %dms (%0.2f%%) %ls", *DatacenterDef->Id, !DatacenterDef->bEnabled ? TEXT(" Disabled") : TEXT(""), Datacenter.AvgPingMs, ResponsePercent, ToString(Datacenter.Result) )
1012           Выходит из ближайшего цикла или switch — break;
1018   Перебор — for (const FQosDatacenterInfo* DatacenterDef : OutValues)
1020     Вызывает UE_CLOGF(!FoundSubregions.Contains(DatacenterDef->Id), LogQos, Display, "\t  Datacenter: %ls%ls", *DatacenterDef->Id, !DatacenterDef->bEnabled ? TEXT(" Disabled") : TEXT(""))
1023   Если (!RegionInst)
1025     Вызывает UE_LOGF(LogQos, Display, "No instances for region")
1029 Вызывает UE_LOGF(LogQos, Display, "Results: %ls", ToString(QosEvalResult))
1031 Вызывает SanityCheckDefinitions()
```

<a id="sym-544718"></a>

## UQosRegionManager::RegisterQoSSettingsChangedDelegate

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 1034 · function

```
void UQosRegionManager::RegisterQoSSettingsChangedDelegate(const FSimpleDelegate & OnQoSSettingsChanged)
```

AST · строки 1034–1039

```
1036 Вызывает UE_LOGF(LogQos, Log, "[UQosRegionManager::RegisterQoSSettingsChangedDelegate] delegate was replaced")
1038 Записывает в OnQoSSettingsChangedDelegate значение OnQoSSettingsChanged
```

<a id="sym-544719"></a>

## UQosRegionManager::TestCompareDatacentersBySubspace

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 1043 · function

```
bool UQosRegionManager::TestCompareDatacentersBySubspace()
```

AST · строки 1043–1193

```
1045 Объявляет — const FQosSubspaceComparisonParams Invariants(300, 8, 25, 50.0f);
1048 Объявляет — FQosDatacenterInfo ParentDatacenter;
1049 Записывает в ParentDatacenter.Id значение TEXT("DE")
1050 Записывает в ParentDatacenter.RegionId значение TEXT("EU")
1051 Вызывает ParentDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.1.1", 2345 })
1052 Вызывает ParentDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.1.2", 2345 })
1053 Вызывает ParentDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.1.3", 2345 })
1056 Объявляет — FQosDatacenterInfo ChildDatacenter;
1057 Записывает в ChildDatacenter.Id значение TEXT("DE_S")
1058 Записывает в ChildDatacenter.RegionId значение TEXT("EU")
1059 Вызывает ChildDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.2.11", 2345 })
1060 Вызывает ChildDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.2.12", 2345 })
1061 Вызывает ChildDatacenter.Servers.Add(FQosPingServerInfo{ "100.1.2.13", 2345 })
1067 Объявляет — FDatacenterQosInstance ChildSubregion;
1068 Записывает в ChildSubregion.Definition значение ChildDatacenter
1069 Записывает в ChildSubregion.AvgPingMs значение 68
1071 Объявляет — FDatacenterQosInstance ParentSubregion;
1072 Записывает в ParentSubregion.Definition значение ParentDatacenter
1073 Записывает в ParentSubregion.AvgPingMs значение 24
1075 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1077 Вызывает check(&RecommendedSubregion == &ParentSubregion)
1084 Объявляет — FDatacenterQosInstance ChildSubregion;
1085 Записывает в ChildSubregion.Definition значение ChildDatacenter
1086 Записывает в ChildSubregion.AvgPingMs значение 48
1088 Объявляет — FDatacenterQosInstance ParentSubregion;
1089 Записывает в ParentSubregion.Definition значение ParentDatacenter
1090 Записывает в ParentSubregion.AvgPingMs значение 360
1092 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1094 Вызывает check(&RecommendedSubregion == &ChildSubregion)
1101 Объявляет — FDatacenterQosInstance ChildSubregion;
1102 Записывает в ChildSubregion.Definition значение ChildDatacenter
1103 Записывает в ChildSubregion.AvgPingMs значение 6
1105 Объявляет — FDatacenterQosInstance ParentSubregion;
1106 Записывает в ParentSubregion.Definition значение ParentDatacenter
1107 Записывает в ParentSubregion.AvgPingMs значение 34
1109 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1111 Вызывает check(&RecommendedSubregion == &ChildSubregion)
1119 Объявляет — FDatacenterQosInstance ChildSubregion;
1120 Записывает в ChildSubregion.Definition значение ChildDatacenter
1121 Записывает в ChildSubregion.AvgPingMs значение 48
1123 Объявляет — FDatacenterQosInstance ParentSubregion;
1124 Записывает в ParentSubregion.Definition значение ParentDatacenter
1125 Записывает в ParentSubregion.AvgPingMs значение 78
1127 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1129 Вызывает check(&RecommendedSubregion == &ChildSubregion)
1141 Объявляет — FDatacenterQosInstance ChildSubregion;
1142 Записывает в ChildSubregion.Definition значение ChildDatacenter
1143 Записывает в ChildSubregion.AvgPingMs значение 10
1145 Объявляет — FDatacenterQosInstance ParentSubregion;
1146 Записывает в ParentSubregion.Definition значение ParentDatacenter
1147 Записывает в ParentSubregion.AvgPingMs значение 24
1149 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1151 Вызывает check(&RecommendedSubregion == &ChildSubregion)
1160 Объявляет — FDatacenterQosInstance ChildSubregion;
1161 Записывает в ChildSubregion.Definition значение ChildDatacenter
1162 Записывает в ChildSubregion.AvgPingMs значение 10
1164 Объявляет — FDatacenterQosInstance ParentSubregion;
1165 Записывает в ParentSubregion.Definition значение ParentDatacenter
1166 Записывает в ParentSubregion.AvgPingMs значение 16
1168 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1170 Вызывает check(&RecommendedSubregion == &ParentSubregion)
1179 Объявляет — FDatacenterQosInstance ChildSubregion;
1180 Записывает в ChildSubregion.Definition значение ChildDatacenter
1181 Записывает в ChildSubregion.AvgPingMs значение 12
1183 Объявляет — FDatacenterQosInstance ParentSubregion;
1184 Записывает в ParentSubregion.Definition значение ParentDatacenter
1185 Записывает в ParentSubregion.AvgPingMs значение 24
1187 Объявляет — const FDatacenterQosInstance& RecommendedSubregion = FDatacenterQosInstance::CompareBiasedTowardsNonSubspace( ParentSubregion, ChildSubregion, Invariants);
1189 Вызывает check(&RecommendedSubregion == &ParentSubregion)
1192 Возвращает true
```

<a id="sym-544720"></a>

## UQosRegionManager::TestSortDatacenterSubspacesByRecommended

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 1195 · function

```
bool UQosRegionManager::TestSortDatacenterSubspacesByRecommended()
```

AST · строки 1195–1298

```
1197 Объявляет — const FQosSubspaceComparisonParams Invariants(300, 8, 25, 50.0f);
1201 Объявляет — FQosRegionInfo ExampleRegion;
1202 Записывает в ExampleRegion.DisplayName значение NSLOCTEXT("MMRegion", "Europe", "Europe")
1203 Записывает в ExampleRegion.RegionId значение TEXT("EU")
1205 Объявляет — FQosDatacenterInfo ParentDatacenter_DE;
1206 Записывает в ParentDatacenter_DE.Id значение TEXT("DE")
1207 Записывает в ParentDatacenter_DE.RegionId значение TEXT("EU")
1208 Вызывает ParentDatacenter_DE.Servers.Add(FQosPingServerInfo{ "100.1.1.1", 2345 })
1209 Вызывает ParentDatacenter_DE.Servers.Add(FQosPingServerInfo{ "100.1.1.2", 2345 })
1210 Вызывает ParentDatacenter_DE.Servers.Add(FQosPingServerInfo{ "100.1.1.3", 2345 })
1212 Объявляет — FQosDatacenterInfo ChildDatacenter_DE_S1;
1213 Записывает в ChildDatacenter_DE_S1.Id значение TEXT("DE_S1")
1214 Записывает в ChildDatacenter_DE_S1.RegionId значение TEXT("EU")
1215 Вызывает ChildDatacenter_DE_S1.Servers.Add(FQosPingServerInfo{ "100.2.1.11", 2345 })
1216 Вызывает ChildDatacenter_DE_S1.Servers.Add(FQosPingServerInfo{ "100.2.1.12", 2345 })
1217 Вызывает ChildDatacenter_DE_S1.Servers.Add(FQosPingServerInfo{ "100.2.1.13", 2345 })
1219 Объявляет — FQosDatacenterInfo ChildDatacenter_DE_S2;
1220 Записывает в ChildDatacenter_DE_S2.Id значение TEXT("DE_S2")
1221 Записывает в ChildDatacenter_DE_S2.RegionId значение TEXT("EU")
1222 Вызывает ChildDatacenter_DE_S2.Servers.Add(FQosPingServerInfo{ "100.3.1.11", 2345 })
1223 Вызывает ChildDatacenter_DE_S2.Servers.Add(FQosPingServerInfo{ "100.3.1.12", 2345 })
1224 Вызывает ChildDatacenter_DE_S2.Servers.Add(FQosPingServerInfo{ "100.3.1.13", 2345 })
1226 Объявляет — FQosDatacenterInfo ParentDatacenter_FR;
1227 Записывает в ParentDatacenter_FR.Id значение TEXT("FR")
1228 Записывает в ParentDatacenter_FR.RegionId значение TEXT("EU")
1229 Вызывает ParentDatacenter_FR.Servers.Add(FQosPingServerInfo{ "105.1.1.1", 2345 })
1230 Вызывает ParentDatacenter_FR.Servers.Add(FQosPingServerInfo{ "105.1.1.2", 2345 })
1231 Вызывает ParentDatacenter_FR.Servers.Add(FQosPingServerInfo{ "105.1.1.3", 2345 })
1233 Объявляет — FQosDatacenterInfo ParentDatacenter_GB;
1234 Записывает в ParentDatacenter_GB.Id значение TEXT("GB")
1235 Записывает в ParentDatacenter_GB.RegionId значение TEXT("EU")
1236 Вызывает ParentDatacenter_GB.Servers.Add(FQosPingServerInfo{ "120.1.1.1", 2345 })
1237 Вызывает ParentDatacenter_GB.Servers.Add(FQosPingServerInfo{ "120.1.1.2", 2345 })
1238 Вызывает ParentDatacenter_GB.Servers.Add(FQosPingServerInfo{ "120.1.1.3", 2345 })
1240 Объявляет — FQosDatacenterInfo ChildDatacenter_GB_S;
1241 Записывает в ChildDatacenter_GB_S.Id значение TEXT("GB_S")
1242 Записывает в ChildDatacenter_GB_S.RegionId значение TEXT("EU")
1243 Вызывает ChildDatacenter_GB_S.Servers.Add(FQosPingServerInfo{ "120.2.1.11", 2345 })
1244 Вызывает ChildDatacenter_GB_S.Servers.Add(FQosPingServerInfo{ "120.2.1.12", 2345 })
1245 Вызывает ChildDatacenter_GB_S.Servers.Add(FQosPingServerInfo{ "120.2.1.13", 2345 })
1247 Объявляет — const TCHAR* const SubspaceDelimiter = TEXT("_");
1251 Объявляет — FRegionQosInstance TestRegionQosResult;
1252 Записывает в TestRegionQosResult.Definition значение ExampleRegion
1255 Объявляет — FDatacenterQosInstance SubregionResult_DE;
1256 Записывает в SubregionResult_DE.Definition значение ParentDatacenter_DE
1257 Записывает в SubregionResult_DE.AvgPingMs значение 56
1259 Объявляет — FDatacenterQosInstance SubregionResult_DE_S1;
1260 Записывает в SubregionResult_DE_S1.Definition значение ChildDatacenter_DE_S1
1261 Записывает в SubregionResult_DE_S1.AvgPingMs значение 48
1263 Объявляет — FDatacenterQosInstance SubregionResult_DE_S2;
1264 Записывает в SubregionResult_DE_S2.Definition значение ChildDatacenter_DE_S2
1265 Записывает в SubregionResult_DE_S2.AvgPingMs значение 36
1267 Объявляет — FDatacenterQosInstance SubregionResult_FR;
1268 Записывает в SubregionResult_FR.Definition значение ParentDatacenter_FR
1269 Записывает в SubregionResult_FR.AvgPingMs значение 74
1271 Объявляет — FDatacenterQosInstance SubregionResult_GB;
1272 Записывает в SubregionResult_GB.Definition значение ParentDatacenter_GB
1273 Записывает в SubregionResult_GB.AvgPingMs значение 92
1275 Объявляет — FDatacenterQosInstance SubregionResult_GB_S;
1276 Записывает в SubregionResult_GB_S.Definition значение ChildDatacenter_GB_S
1277 Записывает в SubregionResult_GB_S.AvgPingMs значение 84
1279 Вызывает TestRegionQosResult.DatacenterOptions.Empty()
1280 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_DE)
1281 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_DE_S1)
1282 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_DE_S2)
1283 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_FR)
1284 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_GB)
1285 Вызывает TestRegionQosResult.DatacenterOptions.Add(SubregionResult_GB_S)
1287 Вызывает TestRegionQosResult.SortDatacenterSubspacesByRecommended(Invariants, SubspaceDelimiter)
1289 Вызывает check(TestRegionQosResult.DatacenterOptions[0].Definition.Id == SubregionResult_DE.Definition.Id)
1290 Вызывает check(TestRegionQosResult.DatacenterOptions[1].Definition.Id == SubregionResult_DE_S2.Definition.Id)
1291 Вызывает check(TestRegionQosResult.DatacenterOptions[2].Definition.Id == SubregionResult_DE_S1.Definition.Id)
1292 Вызывает check(TestRegionQosResult.DatacenterOptions[3].Definition.Id == SubregionResult_FR.Definition.Id)
1293 Вызывает check(TestRegionQosResult.DatacenterOptions[4].Definition.Id == SubregionResult_GB.Definition.Id)
1294 Вызывает check(TestRegionQosResult.DatacenterOptions[5].Definition.Id == SubregionResult_GB_S.Definition.Id)
1297 Возвращает true
```

<a id="sym-544721"></a>

## UQosRegionManager::TestCreateExampleRegionResult

Plugins/Online/OnlineFramework/Source/Qos/Private/QosRegionManager.cpp, строка 1300 · function

```
FRegionQosInstance UQosRegionManager::TestCreateExampleRegionResult()
```

AST · строки 1300–1404

```
1304 Объявляет — static const FString RegionId = TEXT("NAE");
1306 Объявляет — FQosRegionInfo ExampleRegion;
1307 Записывает в ExampleRegion.DisplayName значение NSLOCTEXT("MMRegion", "NA-East", "NA-East")
1308 Записывает в ExampleRegion.RegionId значение RegionId
1309 Записывает в ExampleRegion.RegionId значение RegionId
1310 Записывает в ExampleRegion.bEnabled значение true
1311 Записывает в ExampleRegion.bVisible значение true
1312 Записывает в ExampleRegion.bAutoAssignable значение true
1314 Записывает в ExampleRegion.bAllowSubspaceBias значение true
1315 Записывает в ExampleRegion.SubspaceBiasParams значение FQosSubspaceComparisonParams(300, 8, 25, 50.0f)
1317 Объявляет — FQosDatacenterInfo ParentDatacenter_VA;
1318 Записывает в ParentDatacenter_VA.Id значение TEXT("VA")
1319 Записывает в ParentDatacenter_VA.RegionId значение RegionId
1320 Записывает в ParentDatacenter_VA.bEnabled значение true
1321 Вызывает ParentDatacenter_VA.Servers.Add(FQosPingServerInfo{ "334.193.154.39", 22222 })
1322 Вызывает ParentDatacenter_VA.Servers.Add(FQosPingServerInfo{ "352.203.3.55", 22222 })
1323 Вызывает ParentDatacenter_VA.Servers.Add(FQosPingServerInfo{ "354.82.195.216", 22222 })
1324 Вызывает ParentDatacenter_VA.Servers.Add(FQosPingServerInfo{ "334.194.116.183", 22222 })
1326 Объявляет — FQosDatacenterInfo ChildDatacenter_VA_S1;
1327 Записывает в ChildDatacenter_VA_S1.Id значение TEXT("VA_S1")
1328 Записывает в ChildDatacenter_VA_S1.RegionId значение RegionId
1329 Записывает в ChildDatacenter_VA_S1.bEnabled значение true
1330 Вызывает ChildDatacenter_VA_S1.Servers.Add(FQosPingServerInfo{ "352.203.34.155", 22222 })
1331 Вызывает ChildDatacenter_VA_S1.Servers.Add(FQosPingServerInfo{ "352.203.34.156", 22222 })
1332 Вызывает ChildDatacenter_VA_S1.Servers.Add(FQosPingServerInfo{ "352.203.34.157", 22222 })
1334 Объявляет — FQosDatacenterInfo ChildDatacenter_VA_S2;
1335 Записывает в ChildDatacenter_VA_S2.Id значение TEXT("VA_S2")
1336 Записывает в ChildDatacenter_VA_S2.RegionId значение RegionId
1337 Записывает в ChildDatacenter_VA_S2.bEnabled значение true
1338 Вызывает ChildDatacenter_VA_S2.Servers.Add(FQosPingServerInfo{ "354.82.199.216", 22222 })
1339 Вызывает ChildDatacenter_VA_S2.Servers.Add(FQosPingServerInfo{ "354.82.199.217", 22222 })
1340 Вызывает ChildDatacenter_VA_S2.Servers.Add(FQosPingServerInfo{ "354.82.199.218", 22222 })
1342 Объявляет — FQosDatacenterInfo ChildDatacenter_VA_S3;
1343 Записывает в ChildDatacenter_VA_S3.Id значение TEXT("VA_S3")
1344 Записывает в ChildDatacenter_VA_S3.RegionId значение RegionId
1345 Записывает в ChildDatacenter_VA_S3.bEnabled значение true
1346 Вызывает ChildDatacenter_VA_S3.Servers.Add(FQosPingServerInfo{ "334.194.111.183", 22222 })
1347 Вызывает ChildDatacenter_VA_S3.Servers.Add(FQosPingServerInfo{ "334.194.111.184", 22222 })
1348 Вызывает ChildDatacenter_VA_S3.Servers.Add(FQosPingServerInfo{ "334.194.111.185", 22222 })
1350 Объявляет — FQosDatacenterInfo ParentDatacenter_OH;
1351 Записывает в ParentDatacenter_OH.Id значение TEXT("OH")
1352 Записывает в ParentDatacenter_OH.RegionId значение RegionId
1353 Записывает в ParentDatacenter_OH.bEnabled значение true
1354 Вызывает ParentDatacenter_OH.Servers.Add(FQosPingServerInfo{ "313.59.18.131", 22222 })
1355 Вызывает ParentDatacenter_OH.Servers.Add(FQosPingServerInfo{ "318.216.47.148", 22222 })
1356 Вызывает ParentDatacenter_OH.Servers.Add(FQosPingServerInfo{ "318.221.198.242", 22222 })
1357 Вызывает ParentDatacenter_OH.Servers.Add(FQosPingServerInfo{ "352.15.144.157", 22222 })
1359 Объявляет — FQosDatacenterInfo ChildDatacenter_OH_S;
1360 Записывает в ChildDatacenter_OH_S.Id значение TEXT("OH_S")
1361 Записывает в ChildDatacenter_OH_S.RegionId значение RegionId
1362 Записывает в ChildDatacenter_OH_S.bEnabled значение true
1363 Вызывает ChildDatacenter_OH_S.Servers.Add(FQosPingServerInfo{ "318.216.49.148", 22222 })
1364 Вызывает ChildDatacenter_OH_S.Servers.Add(FQosPingServerInfo{ "318.216.49.149", 22222 })
1365 Вызывает ChildDatacenter_OH_S.Servers.Add(FQosPingServerInfo{ "318.216.49.150", 22222 })
1369 Объявляет — FRegionQosInstance OutRegionResult;
1370 Записывает в OutRegionResult.Definition значение ExampleRegion
1371 Вызывает OutRegionResult.DatacenterOptions.Empty()
1373 Объявляет — FDatacenterQosInstance SubregionResult_VA;
1374 Записывает в SubregionResult_VA.Definition значение ParentDatacenter_VA
1375 Записывает в SubregionResult_VA.AvgPingMs значение 96
1376 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_VA)
1378 Объявляет — FDatacenterQosInstance SubregionResult_VA_S1;
1379 Записывает в SubregionResult_VA_S1.Definition значение ChildDatacenter_VA_S1
1380 Записывает в SubregionResult_VA_S1.AvgPingMs значение 91
1381 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_VA_S1)
1383 Объявляет — FDatacenterQosInstance SubregionResult_VA_S2;
1384 Записывает в SubregionResult_VA_S2.Definition значение ChildDatacenter_VA_S2
1385 Записывает в SubregionResult_VA_S2.AvgPingMs значение 88
1386 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_VA_S2)
1388 Объявляет — FDatacenterQosInstance SubregionResult_VA_S3;
1389 Записывает в SubregionResult_VA_S3.Definition значение ChildDatacenter_VA_S3
1390 Записывает в SubregionResult_VA_S3.AvgPingMs значение 90
1391 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_VA_S3)
1393 Объявляет — FDatacenterQosInstance SubregionResult_OH;
1394 Записывает в SubregionResult_OH.Definition значение ParentDatacenter_OH
1395 Записывает в SubregionResult_OH.AvgPingMs значение 117
1396 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_OH)
1398 Объявляет — FDatacenterQosInstance SubregionResult_OH_S;
1399 Записывает в SubregionResult_OH_S.Definition значение ChildDatacenter_OH_S
1400 Записывает в SubregionResult_OH_S.AvgPingMs значение 97
1401 Вызывает OutRegionResult.DatacenterOptions.Add(SubregionResult_OH_S)
1403 Возвращает OutRegionResult
```

<a id="sym-544722"></a>

## PrintEventAndAttributes

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 41 · function

```
void PrintEventAndAttributes(const FString & StatsEvent,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 41–51

```
43 Ветка препроцессора — #if DEBUG_QOS_STATS
44   Вызывает UE_LOGF(LogQos, Display, "Event: %ls", *StatsEvent)
45   Цикл — for (int32 AttrIdx = 0; AttrIdx<Attributes.Num(); AttrIdx++)
47     Объявляет — const FAnalyticsEventAttribute& Attr = Attributes[AttrIdx];
48     Вызывает UE_LOGF(LogQos, Display, "\t%ls : %ls", *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-544723"></a>

## FQosDatacenterStats::FQosDatacenterStats

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 53 · function

```
FQosDatacenterStats::FQosDatacenterStats()
```

AST · строки 53–57

```
53 Инициализирует — : StatsVersion(QOS_STATS_VERSION), bAnalyticsInProgress(false)
56 Пустое тело функции.
```

<a id="sym-544724"></a>

## FQosDatacenterStats::StartTimer

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 59 · function

```
void FQosDatacenterStats::StartTimer(FQosStats_Timer & Timer)
```

AST · строки 59–63

```
61 Записывает в Timer.MSecs значение FPlatformTime::Seconds()
62 Записывает в Timer.bInProgress значение true
```

<a id="sym-544725"></a>

## FQosDatacenterStats::StopTimer

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 65 · function

```
void FQosDatacenterStats::StopTimer(FQosStats_Timer & Timer)
```

AST · строки 65–72

```
67 Если (Timer.bInProgress)
69   Записывает в Timer.MSecs значение (FPlatformTime::Seconds() - Timer.MSecs) * 1000
70   Записывает в Timer.bInProgress значение false
```

<a id="sym-544726"></a>

## FQosDatacenterStats::StartQosPass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 74 · function

```
void FQosDatacenterStats::StartQosPass()
```

AST · строки 74–84

```
76 Если (!bAnalyticsInProgress)
78   Объявляет — FDateTime UTCTime = FDateTime::UtcNow();
79   Записывает в QosData.Timestamp значение UTCTime.ToString()
81   Вызывает StartTimer(QosData.SearchTime)
82   Записывает в bAnalyticsInProgress значение true
```

<a id="sym-544727"></a>

## FQosDatacenterStats::RecordRegionInfo

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 86 · function

```
void FQosDatacenterStats::RecordRegionInfo(const FDatacenterQosInstance & RegionInfo,int32 NumResults)
```

AST · строки 86–97

```
88 Если (bAnalyticsInProgress)
90   Объявляет — FQosStats_RegionInfo& NewRegion = *new (QosData.Regions) FQosStats_RegionInfo();
91   Записывает в NewRegion.RegionId значение RegionInfo.Definition.Id
92   Записывает в NewRegion.ParentRegionId значение RegionInfo.Definition.RegionId
93   Записывает в NewRegion.AvgPing значение RegionInfo.AvgPingMs
94   Записывает в NewRegion.bUsable значение RegionInfo.bUsable
95   Записывает в NewRegion.NumResults значение NumResults
```

<a id="sym-544728"></a>

## FQosDatacenterStats::RecordQosAttempt

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 99 · function

```
void FQosDatacenterStats::RecordQosAttempt(const FString & Region,const FString & OwnerId,int32 PingInMs,bool bSuccess)
```

AST · строки 99–112

```
101 Если (bAnalyticsInProgress)
103   Операция — QosData.NumTotalSearches++
104   Обновляет QosData.NumSuccessAttempts операцией += с bSuccess ? 1 : 0
106   Объявляет — FQosStats_QosSearchResult& NewSearchResult = *new (QosData.SearchResults) FQosStats_QosSearchResult();
107   Записывает в NewSearchResult.OwnerId значение OwnerId
108   Записывает в NewSearchResult.PingInMs значение PingInMs
109   Записывает в NewSearchResult.DatacenterId значение Region
110   Записывает в NewSearchResult.bIsValid значение true
```

<a id="sym-544729"></a>

## FQosDatacenterStats::SetChosenSubRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 114 · function

```
void FQosDatacenterStats::SetChosenSubRegion(FString && SubRegion)
```

AST · строки 114–120

```
116 Если (bAnalyticsInProgress)
118   Записывает в QosData.RulesChosenSubRegion значение MoveTemp(SubRegion)
```

<a id="sym-544730"></a>

## FQosDatacenterStats::SetChosenRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 122 · function

```
void FQosDatacenterStats::SetChosenRegion(FString && Region)
```

AST · строки 122–128

```
124 Если (bAnalyticsInProgress)
126   Записывает в QosData.RulesChosenRegion значение MoveTemp(Region)
```

<a id="sym-544731"></a>

## FQosDatacenterStats::EndQosPass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 130 · function

```
void FQosDatacenterStats::EndQosPass(EDatacenterResultType Result)
```

AST · строки 130–137

```
132 Если (bAnalyticsInProgress)
134   Вызывает Finalize()
135   Записывает в QosData.DeterminationType значение Result
```

<a id="sym-544732"></a>

## FQosDatacenterStats::Finalize

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 139 · function

```
void FQosDatacenterStats::Finalize()
```

AST · строки 139–143

```
141 Вызывает StopTimer(QosData.SearchTime)
142 Записывает в bAnalyticsInProgress значение false
```

<a id="sym-544733"></a>

## FQosDatacenterStats::Upload

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 145 · function

```
void FQosDatacenterStats::Upload(TSharedPtr<IAnalyticsProvider> & AnalyticsProvider)
```

AST · строки 145–157

```
147 Если (bAnalyticsInProgress)
149   Вызывает Finalize()
153 Объявляет — FGuid QosStatsGuid;
154 Вызывает FPlatformMisc::CreateGuid(QosStatsGuid)
156 Вызывает ParseQosResults(AnalyticsProvider, QosStatsGuid)
```

<a id="sym-544734"></a>

## FQosDatacenterStats::ParseQosResults

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.cpp, строка 183 · function

```
void FQosDatacenterStats::ParseQosResults(TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,FGuid & SessionId)
```

AST · строки 183–289

```
185 Объявляет — TArray<FAnalyticsEventAttribute> QoSAttributes = MakeAnalyticsEventAttributeArray( QosStats_SessionId, SessionId.ToString(), QosStats_Version, StatsVersion, QosStats_Timestamp, QosData.Timestamp, QosStats_TotalTime, QosData.SearchTime.MSecs, QosStats_DeterminationType, ToString(QosData.DeterminationType), QosStats_NumRegions, QosData.Regions.Num(), QosStats_NumResults, QosData.NumTotalSearches, QosStats_NumSuccessCount, QosData.NumSuccessAttempts, QosStats_NetworkType, FPlatformMisc::GetNetworkConnectionType() );
198 Объявляет — FString BestRegionId(TEXT("Unknown"));
199 Объявляет — int32 BestPing = INT_MAX;
200 Объявляет — FString BestEndpointId(TEXT("Unknown"));
201 Объявляет — int32 BestEndpointPing = INT_MAX;
203 Объявляет — FString ChosenSubRegionId(TEXT("Unknown"));
204 Объявляет — int32 ChosenSubRegionPing = INT_MAX;
206 Перебор — for (const FQosStats_RegionInfo& Region : QosData.Regions)
208   Если (Region.AvgPing < BestPing)
210     Если (Region.bUsable)
212       Записывает в BestRegionId значение Region.RegionId
213       Записывает в BestPing значение Region.AvgPing
216     Записывает в BestEndpointId значение Region.RegionId
217     Записывает в BestEndpointPing значение Region.AvgPing
220   Если (Region.RegionId == QosData.RulesChosenSubRegion)
222     Записывает в ChosenSubRegionId значение Region.RegionId
223     Записывает в ChosenSubRegionPing значение Region.AvgPing
227 Записывает в BestPing значение FMath::Clamp(BestPing, 0, UNREACHABLE_PING)
228 Записывает в ChosenSubRegionPing значение FMath::Clamp(ChosenSubRegionPing, 0, UNREACHABLE_PING)
229 Если (BestPing < UNREACHABLE_PING)
231   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestRegionId, BestRegionId))
232   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestRegionPing, BestPing))
234 Иначе
236   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestRegionId, TEXT("UNREACHABLE")))
237   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestRegionPing, 0))
240 Если (ChosenSubRegionPing < UNREACHABLE_PING)
242   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_ChosenSubRegionId, ChosenSubRegionId))
243   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_ChosenSubRegionPing, ChosenSubRegionPing))
245 Иначе
247   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_ChosenSubRegionId, TEXT("UNREACHABLE")))
248   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_ChosenSubRegionPing, 0))
251 Если (!QosData.RulesChosenRegion.IsEmpty())
253   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_ChosenRegionId, QosData.RulesChosenRegion))
256 Записывает в BestEndpointPing значение FMath::Clamp(BestEndpointPing, 0, UNREACHABLE_PING)
257 Если (BestEndpointPing < UNREACHABLE_PING)
259   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestEndpointId, BestEndpointId))
260   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestEndpointPing, BestEndpointPing))
262 Иначе
264   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestEndpointId, TEXT("UNREACHABLE")))
265   Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_BestEndpointPing, 0))
270 Объявляет — FString StatsJson;
271 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy< TCHAR > > > JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy< TCHAR > >::Create(&StatsJson);
272 Объявляет — FJsonSerializerWriter<TCHAR, TCondensedJsonPrintPolicy< TCHAR > > Serializer(JsonWriter);
273 Вызывает Serializer.StartArray()
274 Перебор — for (FQosStats_RegionInfo& Region : QosData.Regions)
276   Вызывает Region.Serialize(Serializer, false)
278 Вызывает Serializer.EndArray()
279 Вызывает JsonWriter->Close()
281 Вызывает QoSAttributes.Add(FAnalyticsEventAttribute(QosStats_RegionDetails, FJsonFragment(MoveTemp(StatsJson))))
284 Вызывает PrintEventAndAttributes(QosStats_DatacenterEvent, QoSAttributes)
285 Если (AnalyticsProvider.IsValid())
287   Вызывает AnalyticsProvider->RecordEvent(QosStats_DatacenterEvent, QoSAttributes)
```

<a id="sym-544735"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 29 · function

```
const TCHAR * ToString(EDatacenterResultType ResultType)
```

AST · строки 29–56

```
31 Выбор ветви — switch (ResultType)
33   Ветка EDatacenterResultType::Normal
35     Возвращает TEXT("Normal")
37   Ветка EDatacenterResultType::Cached
39     Возвращает TEXT("Cached")
41   Ветка EDatacenterResultType::Forced
43     Возвращает TEXT("Forced")
45   Ветка EDatacenterResultType::Default
47     Возвращает TEXT("Default")
49   Ветка EDatacenterResultType::Failure
51     Возвращает TEXT("Failure")
55 Возвращает TEXT("")
```

<a id="sym-544736"></a>

## FQosDatacenterStats::FQosStats_Timer::FQosStats_Timer

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 72 · function

```
FQosDatacenterStats::FQosStats_Timer::FQosStats_Timer()
```

AST · строки 72–75

```
72 Инициализирует — : MSecs(0.0), bInProgress(false)
75 Пустое тело функции.
```

<a id="sym-544737"></a>

## FQosDatacenterStats::FQosStats_RegionInfo::FQosStats_RegionInfo

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 91 · function

```
FQosDatacenterStats::FQosStats_RegionInfo::FQosStats_RegionInfo()
```

AST · строки 91–97

```
92 Инициализирует — : RegionId(TEXT("Unknown")) , ParentRegionId(TEXT("Unknown")) , NumResults(0) , AvgPing(UNREACHABLE_PING) , bUsable(false)
97 Пустое тело функции.
```

<a id="sym-544738"></a>

## FQosDatacenterStats::FQosStats_QosSearchResult::FQosStats_QosSearchResult

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 120 · function

```
FQosDatacenterStats::FQosStats_QosSearchResult::FQosStats_QosSearchResult()
```

AST · строки 120–123

```
120 Инициализирует — : PingInMs(0), bIsValid(false)
123 Пустое тело функции.
```

<a id="sym-544739"></a>

## FQosDatacenterStats::FQosStats_CompletePass::FQosStats_CompletePass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 147 · function

```
FQosDatacenterStats::FQosStats_CompletePass::FQosStats_CompletePass()
```

AST · строки 147–151

```
147 Инициализирует — : DeterminationType(EDatacenterResultType::Failure), NumTotalSearches(0), NumSuccessAttempts(0)
151 Пустое тело функции.
```

<a id="sym-544740"></a>

## FQosDatacenterStats::FQosStats_CompletePass::~FQosStats_CompletePass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 152 · prototype

```
FQosDatacenterStats::FQosStats_CompletePass::~FQosStats_CompletePass()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544741"></a>

## FQosDatacenterStats::StartTimer

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 195 · prototype

```
void FQosDatacenterStats::StartTimer(FQosStats_Timer & Timer)
```

[Разбор связанной реализации](symbols-0545.md#sym-544724)

Комментарий исходника

```
Start the timer for a given stats container 

@param Timer Timer to start
```

<a id="sym-544742"></a>

## FQosDatacenterStats::StopTimer

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 202 · prototype

```
void FQosDatacenterStats::StopTimer(FQosStats_Timer & Timer)
```

[Разбор связанной реализации](symbols-0545.md#sym-544725)

Комментарий исходника

```
Stops the timer for a given stats container 

@param Timer Timer to stop
```

<a id="sym-544743"></a>

## FQosDatacenterStats::Finalize

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 207 · prototype

```
void FQosDatacenterStats::Finalize()
```

[Разбор связанной реализации](symbols-0545.md#sym-544732)

Комментарий исходника

```
Finalize all the data, stopping timers, etc
```

<a id="sym-544744"></a>

## FQosDatacenterStats::ParseQosResults

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 215 · prototype

```
void FQosDatacenterStats::ParseQosResults(TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544734)

Комментарий исходника

```
Parse an entire search, adding its data to the recorded event

@param AnalyticsProvider provider recording the event
@param SessionId unique id for the qos event
```

<a id="sym-544745"></a>

## FQosDatacenterStats::FQosDatacenterStats

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 219 · prototype

```
FQosDatacenterStats::FQosDatacenterStats()
```

[Разбор связанной реализации](symbols-0545.md#sym-544723)

<a id="sym-544746"></a>

## FQosDatacenterStats::~FQosDatacenterStats

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 220 · prototype

```
FQosDatacenterStats::~FQosDatacenterStats()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544747"></a>

## FQosDatacenterStats::StartQosPass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 225 · prototype

```
void FQosDatacenterStats::StartQosPass()
```

[Разбор связанной реализации](symbols-0545.md#sym-544726)

Комментарий исходника

```
Start a Qos search pass
```

<a id="sym-544748"></a>

## FQosDatacenterStats::RecordRegionInfo

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 233 · prototype

```
void FQosDatacenterStats::RecordRegionInfo(const FDatacenterQosInstance & RegionInfo,int32 NumResults)
```

[Разбор связанной реализации](symbols-0545.md#sym-544727)

Комментарий исходника

```
Record a new region

@param RegionInfo info obtained about a region
@param NumResults num results considered
```

<a id="sym-544749"></a>

## FQosDatacenterStats::RecordQosAttempt

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 243 · prototype

```
void FQosDatacenterStats::RecordQosAttempt(const FString & Region,const FString & OwnerId,int32 PingInMs,bool bSuccess)
```

[Разбор связанной реализации](symbols-0545.md#sym-544728)

Комментарий исходника

```
Record a single ping attempt

@param Region region of the server
@param OwnerId the owner of the server (ip address)
@param PingInMs ping to the server
@param bSuccess was the attempt successful
```

<a id="sym-544750"></a>

## FQosDatacenterStats::EndQosPass

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 250 · prototype

```
void FQosDatacenterStats::EndQosPass(EDatacenterResultType Result)
```

[Разбор связанной реализации](symbols-0545.md#sym-544731)

Комментарий исходника

```
End recording of a Qos determination

@param Result results of the qos pass
```

<a id="sym-544751"></a>

## FQosDatacenterStats::SetChosenRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 257 · prototype

```
void FQosDatacenterStats::SetChosenRegion(FString && Region)
```

[Разбор связанной реализации](symbols-0545.md#sym-544730)

Комментарий исходника

```
Set the chosen region from Qos Evaluation (may differ from the fastest/best based on rules)

@param Region string region code of chosen region
```

<a id="sym-544752"></a>

## FQosDatacenterStats::SetChosenSubRegion

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 264 · prototype

```
void FQosDatacenterStats::SetChosenSubRegion(FString && SubRegion)
```

[Разбор связанной реализации](symbols-0545.md#sym-544729)

Комментарий исходника

```
Set the chosen SubRegion from Qos Evaluation (may differ from the fastest/best based on rules)

@param Region string SubRegion code of chosen region
```

<a id="sym-544753"></a>

## FQosDatacenterStats::Upload

Plugins/Online/OnlineFramework/Source/Qos/Private/QosStats.h, строка 271 · prototype

```
void FQosDatacenterStats::Upload(TSharedPtr<IAnalyticsProvider> & AnalyticsProvider)
```

[Разбор связанной реализации](symbols-0545.md#sym-544733)

Комментарий исходника

```
Record previously saved stats to an analytics provider

@param AnalyticsProvider provider to record stats to
```

<a id="sym-544754"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 32 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnQosRequestComplete,EQosResponseType,int32)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQosRequestComplete,EQosResponseType,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-544755"></a>

## AQosBeaconClient::OnConnected

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 43 · prototype

```
UE_API void AQosBeaconClient::OnConnected()
```

[Разбор связанной реализации](symbols-0545.md#sym-544592)

Комментарий исходника

```
Begin AOnlineBeaconClient Interface
```

<a id="sym-544756"></a>

## AQosBeaconClient::SendQosRequest

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 49 · prototype

```
UE_API void AQosBeaconClient::SendQosRequest(const FOnlineSessionSearchResult & DesiredHost)
```

[Разбор связанной реализации](symbols-0545.md#sym-544593)

Комментарий исходника

```
Initiate a Qos request with a given server
```

<a id="sym-544757"></a>

## AQosBeaconClient::OnQosRequestComplete

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 56 · function

```
FOnQosRequestComplete & AQosBeaconClient::OnQosRequestComplete()
```

Границы Ctags · строки 56–56

```
56 Возвращает QosRequestComplete
```

<a id="sym-544758"></a>

## AQosBeaconClient::ServerQosRequest

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 78 · prototype

```
UE_API void AQosBeaconClient::ServerQosRequest(const FString & InSessionId)
```

Комментарий исходника

```
Contact the server with a Qos request and begin timing

@param InSessionId reference session id to make sure the session is the correct one
```

<a id="sym-544759"></a>

## AQosBeaconClient::ClientQosResponse

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconClient.h, строка 84 · prototype

```
UE_API void AQosBeaconClient::ClientQosResponse(EQosResponseType Response)
```

Комментарий исходника

```
Response from the host session after making a Qos request
```

<a id="sym-544760"></a>

## AQosBeaconHost::Init

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconHost.h, строка 23 · prototype

```
UE_API bool AQosBeaconHost::Init(FName InSessionName)
```

[Разбор связанной реализации](symbols-0545.md#sym-544598)

<a id="sym-544761"></a>

## AQosBeaconHost::ProcessQosRequest

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconHost.h, строка 31 · prototype

```
UE_API void AQosBeaconHost::ProcessQosRequest(AQosBeaconClient * Client,const FString & SessionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544600)

Комментарий исходника

```
Handle a single Qos request received from an incoming client

@param Client client beacon making the request
@param SessionId id of the session that is being checked
```

<a id="sym-544762"></a>

## AQosBeaconHost::DoesSessionMatch

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconHost.h, строка 32 · prototype

```
UE_API bool AQosBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544599)

<a id="sym-544763"></a>

## AQosBeaconHost::DumpState

Plugins/Online/OnlineFramework/Source/Qos/Public/QosBeaconHost.h, строка 37 · prototype

```
UE_API void AQosBeaconHost::DumpState() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544601)

Комментарий исходника

```
Output current state of beacon to log
```

<a id="sym-544764"></a>

## FQosInterface::Get

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 26 · prototype

```
UE_API TSharedRef<FQosInterface> FQosInterface::Get()
```

[Разбор связанной реализации](symbols-0545.md#sym-544643)

Комментарий исходника

```
Get the interface singleton
```

<a id="sym-544765"></a>

## FQosInterface::Init

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 31 · prototype

```
UE_API bool FQosInterface::Init()
```

[Разбор связанной реализации](symbols-0545.md#sym-544645)

Комментарий исходника

```
Re-initialize our FQosRegionManager instance
```

<a id="sym-544766"></a>

## FQosInterface::BeginQosEvaluation

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 36 · prototype

```
UE_API void FQosInterface::BeginQosEvaluation(UWorld * World,const TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,const FSimpleDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-0545.md#sym-544649)

Комментарий исходника

```
Start running the async QoS evaluation
```

<a id="sym-544767"></a>

## FQosInterface::DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 38 · prototype

```
FQosInterface::DECLARE_MULTICAST_DELEGATE(FOnQosEvalCompleteDelegate)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQosEvalCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-544768"></a>

## FQosInterface::OnQosEvalComplete

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 43 · prototype

```
UE_API FOnQosEvalCompleteDelegate & FQosInterface::OnQosEvalComplete()
```

[Разбор связанной реализации](symbols-0545.md#sym-544650)

Комментарий исходника

```
Get the delegate that is invoked when the current/next QoS evaluation completes.
```

<a id="sym-544769"></a>

## FQosInterface::IsQosEvaluationInProgress

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 48 · prototype

```
UE_API bool FQosInterface::IsQosEvaluationInProgress() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544651)

Комментарий исходника

```
Returns true if Qos is in the process of being evaluated
```

<a id="sym-544770"></a>

## FQosInterface::GetRegionId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 59 · prototype

```
UE_API FString FQosInterface::GetRegionId() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544652)

Комментарий исходника

```
Get the region ID for this instance, checking ini and commandline overrides.

Dedicated servers will have this value specified on the commandline

Clients pull this value from the settings (or command line) and do a ping test to determine if the setting is viable.

@return the current region identifier
```

<a id="sym-544771"></a>

## FQosInterface::GetBestRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 66 · prototype

```
UE_API FString FQosInterface::GetBestRegion() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544653)

Комментарий исходника

```
Get the region ID with the current best ping time, checking ini and commandline overrides.

@return the default region identifier
```

<a id="sym-544772"></a>

## FQosInterface::AllRegionsFound

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 69 · prototype

```
UE_API bool FQosInterface::AllRegionsFound() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544654)

Комментарий исходника

```
@return true if a reasonable enough number of results were returned from all known regions, false otherwise
```

<a id="sym-544773"></a>

## FQosInterface::GetRegionOptions

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 76 · prototype

```
UE_API const TArray<FRegionQosInstance> & FQosInterface::GetRegionOptions() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544655)

Комментарий исходника

```
Get the list of regions that the client can choose from (returned from search and must meet min ping requirements)

If this list is empty, the client cannot play.
```

<a id="sym-544774"></a>

## FQosInterface::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 84 · prototype

```
UE_API void FQosInterface::GetSubregionPreferences(const FString & RegionId,TArray<FString> & OutSubregions) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544656)

Комментарий исходника

```
Get a sorted list of subregions within a region

@param RegionId region of interest
@param OutSubregions list of subregions in sorted order
```

<a id="sym-544775"></a>

## FQosInterface::GetAllSubregionPingsMap

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 89 · prototype

```
UE_API TMap<FString,int64> FQosInterface::GetAllSubregionPingsMap() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544657)

Комментарий исходника

```
@return a map of subregion to the computed AvgPing for that subregion
```

<a id="sym-544776"></a>

## FQosInterface::IsUsableRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 94 · prototype

```
UE_API bool FQosInterface::IsUsableRegion(const FString & InRegionId) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544659)

Комментарий исходника

```
@return true if this is a usable region, false otherwise
```

<a id="sym-544777"></a>

## FQosInterface::SetSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 99 · prototype

```
UE_API bool FQosInterface::SetSelectedRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544660)

Комментарий исходника

```
Try to set the selected region ID (must be present in GetRegionOptions)
```

<a id="sym-544778"></a>

## FQosInterface::ClearSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 102 · prototype

```
UE_API void FQosInterface::ClearSelectedRegion()
```

[Разбор связанной реализации](symbols-0545.md#sym-544661)

Комментарий исходника

```
Clear the region to nothing, used for logging out
```

<a id="sym-544779"></a>

## FQosInterface::ForceSelectRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 107 · prototype

```
UE_API void FQosInterface::ForceSelectRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544658)

Комментарий исходника

```
Force the selected region creating a fake RegionOption if necessary
```

<a id="sym-544780"></a>

## FQosInterface::GetDatacenterId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 116 · prototype

```
UE_API FString FQosInterface::GetDatacenterId()
```

[Разбор связанной реализации](symbols-0545.md#sym-544647)

Комментарий исходника

```
Get the datacenter id for this instance, checking ini and commandline overrides
This is only relevant for dedicated servers (so they can advertise). 
Client does not search on this in any way

@return the default datacenter identifier
```

<a id="sym-544781"></a>

## FQosInterface::GetAdvertisedSubregionId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 123 · prototype

```
UE_API FString FQosInterface::GetAdvertisedSubregionId()
```

[Разбор связанной реализации](symbols-0545.md#sym-544648)

Комментарий исходника

```
Get the subregion id for this instance, checking ini and commandline overrides
This is only relevant for dedicated servers (so they can advertise). Client does
not search on this (but may choose to prioritize results later)
```

<a id="sym-544782"></a>

## FQosInterface::DumpRegionStats

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 128 · prototype

```
UE_API void FQosInterface::DumpRegionStats()
```

[Разбор связанной реализации](symbols-0545.md#sym-544662)

Комментарий исходника

```
Debug output for current region / datacenter information
```

<a id="sym-544783"></a>

## FQosInterface::RegisterQoSSettingsChangedDelegate

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 133 · prototype

```
UE_API void FQosInterface::RegisterQoSSettingsChangedDelegate(const FSimpleDelegate & OnQoSSettingsChanged)
```

[Разбор связанной реализации](symbols-0545.md#sym-544663)

Комментарий исходника

```
Register a delegate to be called when QoS settings have changed.
```

<a id="sym-544784"></a>

## FQosInterface::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 138 · prototype

```
FQosInterface::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnQosRegionIdChanged,const FString &,const FString &)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQosRegionIdChanged,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-544785"></a>

## FQosInterface::OnQosRegionIdChanged

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 139 · prototype

```
UE_API FOnQosRegionIdChanged & FQosInterface::OnQosRegionIdChanged()
```

[Разбор связанной реализации](symbols-0545.md#sym-544664)

<a id="sym-544786"></a>

## FQosInterface::FQosInterface

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 144 · prototype

```
UE_API FQosInterface::FQosInterface()
```

[Разбор связанной реализации](symbols-0545.md#sym-544644)

<a id="sym-544787"></a>

## FQosInterface::AddReferencedObjects

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 147 · prototype

```
UE_API void FQosInterface::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0545.md#sym-544646)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-544788"></a>

## FQosInterface::GetReferencerName

Plugins/Online/OnlineFramework/Source/Qos/Public/QosInterface.h, строка 148 · function

```
FString FQosInterface::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FQosInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("FQosInterface")
```

<a id="sym-544789"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogQos,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to parties
```

<a id="sym-544790"></a>

## FQosModule::Get

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 29 · function

```
FQosModule & FQosModule::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<FQosModule>("Qos")
```

<a id="sym-544791"></a>

## FQosModule::IsAvailable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 39 · function

```
bool FQosModule::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded("Qos")
```

<a id="sym-544792"></a>

## FQosModule::GetQosInterface

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 47 · prototype

```
UE_API TSharedRef<FQosInterface> FQosModule::GetQosInterface()
```

[Разбор связанной реализации](symbols-0545.md#sym-544669)

Комментарий исходника

```
Get the interface singleton
```

<a id="sym-544793"></a>

## FQosModule::Exec_Runtime

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 51 · prototype

```
UE_API bool FQosModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0545.md#sym-544670)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-544794"></a>

## FQosModule::StartupModule

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 64 · prototype

```
UE_API void FQosModule::StartupModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544667)

Комментарий исходника

```
Called when voice module is loaded
Initialize platform specific parts of template handling
```

<a id="sym-544795"></a>

## FQosModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Qos/Public/QosModule.h, строка 70 · prototype

```
UE_API void FQosModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544668)

Комментарий исходника

```
Called when voice module is unloaded
Shutdown platform specific parts of template handling
```

<a id="sym-544796"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 30 · function

```
const TCHAR * LexToString(EQosDatacenterResult Result)
```

AST · строки 30–39

```
32 Выбор ветви — switch (Result)
34   Ветка EQosDatacenterResult::Invalid
34     Возвращает TEXT("Invalid")
35   Ветка EQosDatacenterResult::Success
35     Возвращает TEXT("Success")
36   Ветка EQosDatacenterResult::Incomplete
36     Возвращает TEXT("Incomplete")
37   Ветка default
37     Возвращает TEXT("Unknown")
```

<a id="sym-544797"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 55 · function

```
const TCHAR * LexToString(EQosCompletionResult Result)
```

AST · строки 55–65

```
57 Выбор ветви — switch (Result)
59   Ветка EQosCompletionResult::Invalid
59     Возвращает TEXT("Invalid")
60   Ветка EQosCompletionResult::Success
60     Возвращает TEXT("Success")
61   Ветка EQosCompletionResult::Failure
61     Возвращает TEXT("Failure")
62   Ветка EQosCompletionResult::Canceled
62     Возвращает TEXT("Canceled")
63   Ветка default
63     Возвращает TEXT("Unknown")
```

<a id="sym-544798"></a>

## FQosSubspaceComparisonParams::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 75 · prototype

```
FQosSubspaceComparisonParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544799"></a>

## FQosSubspaceComparisonParams::FQosSubspaceComparisonParams

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 111 · function

```
FQosSubspaceComparisonParams::FQosSubspaceComparisonParams()
```

AST · строки 111–117

```
112 Инициализирует — : MaxNonSubspacePingMs(0) , MinSubspacePingMs(0) , ConstantMaxToleranceMs(0) , ScaledMaxTolerancePct(0.0f)
116 Пустое тело функции.
```

<a id="sym-544800"></a>

## FQosSubspaceComparisonParams::FQosSubspaceComparisonParams

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 119 · function

```
FQosSubspaceComparisonParams::FQosSubspaceComparisonParams(int32 InMaxNonSubspacePingMs,int32 InMinSubspacePingMs,int32 InConstantMaxToleranceMs,float InScaledMaxTolerancePct)
```

AST · строки 119–125

```
120 Инициализирует — : MaxNonSubspacePingMs(InMaxNonSubspacePingMs) , MinSubspacePingMs(InMinSubspacePingMs) , ConstantMaxToleranceMs(InConstantMaxToleranceMs) , ScaledMaxTolerancePct(InScaledMaxTolerancePct)
124 Пустое тело функции.
```

<a id="sym-544801"></a>

## FQosSubspaceComparisonParams::CalcScaledMaxToleranceMs

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 127 · function

```
float FQosSubspaceComparisonParams::CalcScaledMaxToleranceMs(int32 PingMs) const
```

AST · строки 127–130

```
129 Возвращает 0.01f * ScaledMaxTolerancePct * PingMs
```

<a id="sym-544802"></a>

## FQosPingServerInfo::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 139 · prototype

```
FQosPingServerInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544803"></a>

## FQosDatacenterInfo::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 155 · prototype

```
FQosDatacenterInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544804"></a>

## FQosDatacenterInfo::FQosDatacenterInfo

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 170 · function

```
FQosDatacenterInfo::FQosDatacenterInfo()
```

AST · строки 170–173

```
171 Инициализирует — : bEnabled(true)
172 Пустое тело функции.
```

<a id="sym-544805"></a>

## FQosDatacenterInfo::IsValid

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 175 · function

```
bool FQosDatacenterInfo::IsValid() const
```

AST · строки 175–178

```
177 Возвращает !Id.IsEmpty() && !RegionId.IsEmpty()
```

<a id="sym-544806"></a>

## FQosDatacenterInfo::IsPingable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 180 · function

```
bool FQosDatacenterInfo::IsPingable() const
```

AST · строки 180–183

```
182 Возвращает bEnabled && IsValid()
```

<a id="sym-544807"></a>

## FQosDatacenterInfo::IsSubspace

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 185 · function

```
bool FQosDatacenterInfo::IsSubspace(const TCHAR * const SubspaceDelimiter) const
```

Возвращает результат Id.Contains с аргументами SubspaceDelimiter, ESearchCase::IgnoreCase, ESearchDir::FromStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает Id.Contains(SubspaceDelimiter, ESearchCase::IgnoreCase, ESearchDir::FromStart)
```

<a id="sym-544808"></a>

## FQosDatacenterInfo::ToDebugString

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 190 · function

```
FString FQosDatacenterInfo::ToDebugString() const
```

AST · строки 190–193

```
192 Возвращает FString::Printf(TEXT("[%s][%s]"), *RegionId, *Id)
```

<a id="sym-544809"></a>

## FQosRegionInfo::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 202 · prototype

```
FQosRegionInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544810"></a>

## FQosRegionInfo::FQosRegionInfo

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 226 · function

```
FQosRegionInfo::FQosRegionInfo()
```

AST · строки 226–232

```
227 Инициализирует — : bEnabled(true) , bVisible(true) , bAutoAssignable(true) , bAllowSubspaceBias(false)
231 Пустое тело функции.
```

<a id="sym-544811"></a>

## FQosRegionInfo::IsValid

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 234 · function

```
bool FQosRegionInfo::IsValid() const
```

AST · строки 234–237

```
236 Возвращает !RegionId.IsEmpty()
```

<a id="sym-544812"></a>

## FQosRegionInfo::IsPingable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 240 · function

```
bool FQosRegionInfo::IsPingable() const
```

AST · строки 240–243

```
242 Возвращает bEnabled
```

<a id="sym-544813"></a>

## FQosRegionInfo::IsUsable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 246 · function

```
bool FQosRegionInfo::IsUsable() const
```

AST · строки 246–249

```
248 Возвращает bVisible && IsPingable()
```

<a id="sym-544814"></a>

## FQosRegionInfo::IsAutoAssignable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 252 · function

```
bool FQosRegionInfo::IsAutoAssignable() const
```

AST · строки 252–255

```
254 Возвращает bAutoAssignable && IsUsable()
```

<a id="sym-544815"></a>

## FDatacenterQosInstance::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 262 · prototype

```
FDatacenterQosInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544816"></a>

## FDatacenterQosInstance::FDatacenterQosInstance

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 285 · function

```
FDatacenterQosInstance::FDatacenterQosInstance()
```

AST · строки 285–292

```
286 Инициализирует — : Result(EQosDatacenterResult::Invalid) , AvgPingMs(UNREACHABLE_PING) , NumResponses(0) , LastCheckTimestamp(0) , bUsable(true)
291 Пустое тело функции.
```

<a id="sym-544817"></a>

## FDatacenterQosInstance::FDatacenterQosInstance

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 294 · function

```
FDatacenterQosInstance::FDatacenterQosInstance(const FQosDatacenterInfo & InMeta,bool bInUsable)
```

AST · строки 294–302

```
295 Инициализирует — : Definition(InMeta) , Result(EQosDatacenterResult::Invalid) , AvgPingMs(UNREACHABLE_PING) , NumResponses(0) , LastCheckTimestamp(0) , bUsable(bInUsable)
301 Пустое тело функции.
```

<a id="sym-544818"></a>

## FDatacenterQosInstance::Reset

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 305 · function

```
void FDatacenterQosInstance::Reset()
```

AST · строки 305–314

```
308 Записывает в Result значение EQosDatacenterResult::Invalid
309 Записывает в AvgPingMs значение UNREACHABLE_PING
310 Вызывает PingResults.Empty()
311 Записывает в NumResponses значение 0
312 Записывает в LastCheckTimestamp значение FDateTime(0)
313 Записывает в bUsable значение false
```

<a id="sym-544819"></a>

## FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 332 · prototype

```
UE_API bool FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(const FDatacenterQosInstance & A,const FDatacenterQosInstance & B,const FQosSubspaceComparisonParams & ComparisonParams,const TCHAR * const SubspaceDelimiter)
```

[Разбор связанной реализации](symbols-0545.md#sym-544672)

Комментарий исходника

```
Compares the avg ping of two datacenters, handling cases where one is a subspace
and the other is not, and like-for-like.

When comparing subspace vs non-subspace, this will bias towards the non-subspace,
as long as it satisfies the series of qualifying rules.
When comparing like-for-like, average ping is compared, as usual.

@param A - Left-hand datacenter QoS data to compare
@param B - Right-hand datacenter QoS data to compare
@param ComparisonParams - Rules settings for subspace vs non-subspace comparison
@param SubspaceDelimiter - Search term to look for in datacenter ID; if found, implies that it is a subspace
@return True if left-hand datacenter is "better", otherwise false (right-hand datacenter is "better")

@see FDatacenterQosInstance::IsNonSubspaceRecommended(const FDatacenterQosInstance&, const FDatacenterQosInstance&, const FQosSubspaceComparisonParams&)
```

<a id="sym-544820"></a>

## FDatacenterQosInstance::IsNonSubspaceRecommended

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 344 · prototype

```
UE_API bool FDatacenterQosInstance::IsNonSubspaceRecommended(const FDatacenterQosInstance & NonSubspace,const FDatacenterQosInstance & Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

[Разбор связанной реализации](symbols-0545.md#sym-544673)

Комментарий исходника

```
Compares a subspace datacenter and a non-subspace datacenter, applying the qualifying
rules to bias non-subspaces, configured via the supplied comparison parameters.

@param NonSubspace - The non-subspace datacenter QoS data (must be already known to not be a subspace)
@param Subspace - The subspace datacenter QoS data (must be already known to be a subspace)
@param ComparisonParams - Granulator adjustments to the comparison rules
@return True if the NonSubspace is "better" (i.e. passes the qualifying rules), otherwise false.
```

<a id="sym-544821"></a>

## FDatacenterQosInstance::CompareBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 358 · prototype

```
UE_API const FDatacenterQosInstance & FDatacenterQosInstance::CompareBiasedTowardsNonSubspace(const FDatacenterQosInstance & NonSubspace,const FDatacenterQosInstance & Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

[Разбор связанной реализации](symbols-0545.md#sym-544674)

Комментарий исходника

```
Compares a subspace datacenter and a non-subspace datacenter, applying the qualifying
rules to bias non-subspaces, configured via the supplied comparison parameters.

@param NonSubspace - The non-subspace datacenter QoS data (must be already known to not be a subspace)
@param Subspace - The subspace datacenter QoS data (must be already known to be a subspace)
@param ComparisonParams - Granulator adjustments to the comparison rules
@return A reference to the input datacenter that is considered "better" after rules-based comparison.

@see FDatacenterQosInstance::IsNonSubspaceRecommended(const FDatacenterQosInstance&, const FDatacenterQosInstance&, const FQosSubspaceComparisonParams&)
```

<a id="sym-544822"></a>

## FDatacenterQosInstance::CompareBiasedTowardsNonSubspace

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 373 · prototype

```
UE_API const FDatacenterQosInstance * const FDatacenterQosInstance::CompareBiasedTowardsNonSubspace(const FDatacenterQosInstance * const NonSubspace,const FDatacenterQosInstance * const Subspace,const FQosSubspaceComparisonParams & ComparisonParams)
```

[Разбор связанной реализации](symbols-0545.md#sym-544675)

Комментарий исходника

```
Compares a subspace datacenter and a non-subspace datacenter, applying the qualifying
rules to bias non-subspaces, configured via the supplied comparison parameters.

@param NonSubspace - The non-subspace datacenter QoS data (must be already known to not be a subspace)
@param Subspace - The subspace datacenter QoS data (must be already known to be a subspace)
@param ComparisonParams - Granulator adjustments to the comparison rules
@return A pointer to the input datacenter that is considered "better" after rules-based comparison.

@see FDatacenterQosInstance::IsNonSubspaceRecommended(const FDatacenterQosInstance&, const FDatacenterQosInstance&, const FQosSubspaceComparisonParams&)
```

<a id="sym-544823"></a>

## FRegionQosInstance::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 381 · prototype

```
FRegionQosInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-544824"></a>

## FRegionQosInstance::FRegionQosInstance

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 391 · function

```
FRegionQosInstance::FRegionQosInstance()
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-544825"></a>

## FRegionQosInstance::FRegionQosInstance

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 395 · function

```
FRegionQosInstance::FRegionQosInstance(const FQosRegionInfo & InMeta)
```

AST · строки 395–398

```
396 Инициализирует — : Definition(InMeta)
397 Пустое тело функции.
```

<a id="sym-544826"></a>

## FRegionQosInstance::GetRegionId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 401 · function

```
const FString & FRegionQosInstance::GetRegionId() const
```

Границы Ctags · строки 401–404

```
403 Возвращает Definition.RegionId
```

<a id="sym-544827"></a>

## FRegionQosInstance::IsUsable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 407 · function

```
bool FRegionQosInstance::IsUsable() const
```

Возвращает результат Definition.IsUsable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает Definition.IsUsable()
```

<a id="sym-544828"></a>

## FRegionQosInstance::IsAutoAssignable

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 413 · function

```
bool FRegionQosInstance::IsAutoAssignable() const
```

AST · строки 413–417

```
415 Объявляет — bool bValidResults = (GetRegionResult() == EQosDatacenterResult::Success) || (GetRegionResult() == EQosDatacenterResult::Incomplete);
416 Возвращает Definition.IsAutoAssignable() && IsUsable() && bValidResults
```

<a id="sym-544829"></a>

## FRegionQosInstance::GetRegionResult

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 420 · prototype

```
UE_API EQosDatacenterResult FRegionQosInstance::GetRegionResult() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544676)

Комментарий исходника

```
@return the result of this region ping request
```

<a id="sym-544830"></a>

## FRegionQosInstance::GetBestAvgPing

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 423 · prototype

```
UE_API int32 FRegionQosInstance::GetBestAvgPing() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544677)

Комментарий исходника

```
@return the ping recorded in the best sub region
```

<a id="sym-544831"></a>

## FRegionQosInstance::GetBestSubregion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 426 · prototype

```
UE_API FString FRegionQosInstance::GetBestSubregion() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544678)

Комментарий исходника

```
@return the subregion with the best ping
```

<a id="sym-544832"></a>

## FRegionQosInstance::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 429 · prototype

```
UE_API void FRegionQosInstance::GetSubregionPreferences(TArray<FString> & OutSubregions) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544679)

Комментарий исходника

```
@return sorted list of subregions by best ping
```

<a id="sym-544833"></a>

## FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 432 · prototype

```
UE_API void FRegionQosInstance::SortDatacenterOptionsByAvgPingAsc()
```

[Разбор связанной реализации](symbols-0545.md#sym-544680)

Комментарий исходника

```
Sort the list of datacenter options into ascending order of average ping
```

<a id="sym-544834"></a>

## FRegionQosInstance::SortDatacenterSubspacesByRecommended

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 445 · prototype

```
UE_API void FRegionQosInstance::SortDatacenterSubspacesByRecommended(const FQosSubspaceComparisonParams & ComparisonParams,const TCHAR * const SubspaceDelimiter)
```

[Разбор связанной реализации](symbols-0545.md#sym-544682)

Комментарий исходника

```
Sort the list of datacenter options into ascending order, using rules-based comparison
for cases where a subspace is being compared to a non-subspace; non-subspace will be
favoured if it passes the rules check.
Like-for-like comparisons are favour lower average ping.

@param ComparisonParams - Granulator adjustments to the comparison rules
@param SubspaceDelimiter - Search term to look for in datacenter ID; if found, implies that it is a subspace

@see FDatacenterQosInstance::IsLessWhenBiasedTowardsNonSubspace(const FDatacenterQosInstance&, const FDatacenterQosInstance&, const FQosSubspaceComparisonParams&, const TCHAR*);
```

<a id="sym-544835"></a>

## FRegionQosInstance::LogDatacenterResults

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 448 · prototype

```
UE_API void FRegionQosInstance::LogDatacenterResults() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544684)

Комментарий исходника

```
Print list of datacenters results for this region to QoS log.
```

<a id="sym-544836"></a>

## UQosRegionManager::BeginQosEvaluation

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 465 · prototype

```
UE_API void UQosRegionManager::BeginQosEvaluation(UWorld * World,const TSharedPtr<IAnalyticsProvider> & AnalyticsProvider,const FSimpleDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-0545.md#sym-544697)

Комментарий исходника

```
Start running the async QoS evaluation
```

<a id="sym-544837"></a>

## UQosRegionManager::IsQosEvaluationInProgress

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 470 · prototype

```
UE_API bool UQosRegionManager::IsQosEvaluationInProgress() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544699)

Комментарий исходника

```
Returns true if Qos is in the process of being evaluated
```

<a id="sym-544838"></a>

## UQosRegionManager::GetRegionId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 481 · prototype

```
UE_API FString UQosRegionManager::GetRegionId() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544701)

Комментарий исходника

```
Get the region ID for this instance, checking ini and commandline overrides.

Dedicated servers will have this value specified on the commandline

Clients pull this value from the settings (or command line) and do a ping test to determine if the setting is viable.

@return the current region identifier
```

<a id="sym-544839"></a>

## UQosRegionManager::GetBestRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 488 · prototype

```
UE_API FString UQosRegionManager::GetBestRegion() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544706)

Комментарий исходника

```
Get the region ID with the current best ping time, checking ini and commandline overrides.

@return the default region identifier
```

<a id="sym-544840"></a>

## UQosRegionManager::GetRegionOptions

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 495 · prototype

```
UE_API const TArray<FRegionQosInstance> & UQosRegionManager::GetRegionOptions() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544709)

Комментарий исходника

```
Get the list of regions that the client can choose from (returned from search and must meet min ping requirements)

If this list is empty, the client cannot play.
```

<a id="sym-544841"></a>

## UQosRegionManager::GetSubregionPreferences

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 503 · prototype

```
UE_API void UQosRegionManager::GetSubregionPreferences(const FString & RegionId,TArray<FString> & OutSubregions) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544707)

Комментарий исходника

```
Get a sorted list of subregions within a region

@param RegionId region of interest
@param OutSubregions list of subregions in sorted order
```

<a id="sym-544842"></a>

## UQosRegionManager::GetAllSubregionPingsMap

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 506 · prototype

```
UE_API TMap<FString,int64> UQosRegionManager::GetAllSubregionPingsMap() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544708)

Комментарий исходника

```
@return map of all subregions to avg ping times
```

<a id="sym-544843"></a>

## UQosRegionManager::IsUsableRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 511 · prototype

```
UE_API bool UQosRegionManager::IsUsableRegion(const FString & InRegionId) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544712)

Комментарий исходника

```
@return true if this is a usable region, false otherwise
```

<a id="sym-544844"></a>

## UQosRegionManager::SetSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 518 · prototype

```
UE_API bool UQosRegionManager::SetSelectedRegion(const FString & RegionId,bool bForce=false)
```

[Разбор связанной реализации](symbols-0545.md#sym-544713)

Комментарий исходника

```
Try to set the selected region ID (must be present in GetRegionOptions)

@param bForce if true then use selected region even if QoS eval has not completed successfully
```

<a id="sym-544845"></a>

## UQosRegionManager::ClearSelectedRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 521 · prototype

```
UE_API void UQosRegionManager::ClearSelectedRegion()
```

[Разбор связанной реализации](symbols-0545.md#sym-544714)

Комментарий исходника

```
Clear the region to nothing, used for logging out
```

<a id="sym-544846"></a>

## UQosRegionManager::ForceSelectRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 526 · prototype

```
UE_API void UQosRegionManager::ForceSelectRegion(const FString & RegionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544710)

Комментарий исходника

```
Force the selected region creating a fake RegionOption if necessary
```

<a id="sym-544847"></a>

## UQosRegionManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 531 · prototype

```
UQosRegionManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnQosRegionIdChanged,const FString &,const FString &)
```

Явное объявление · строки 531–531

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQosRegionIdChanged,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-544848"></a>

## UQosRegionManager::OnQosRegionIdChanged

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 532 · function

```
FOnQosRegionIdChanged & UQosRegionManager::OnQosRegionIdChanged()
```

Границы Ctags · строки 532–532

```
532 Возвращает OnQosRegionIdChangedDelegate
```

<a id="sym-544849"></a>

## UQosRegionManager::GetDatacenterId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 541 · prototype

```
UE_API FString UQosRegionManager::GetDatacenterId()
```

[Разбор связанной реализации](symbols-0545.md#sym-544693)

Комментарий исходника

```
Get the datacenter id for this instance, checking ini and commandline overrides
This is only relevant for dedicated servers (so they can advertise). 
Client does not search on this in any way

@return the default datacenter identifier
```

<a id="sym-544850"></a>

## UQosRegionManager::GetAdvertisedSubregionId

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 548 · prototype

```
UE_API FString UQosRegionManager::GetAdvertisedSubregionId()
```

[Разбор связанной реализации](symbols-0545.md#sym-544695)

Комментарий исходника

```
Get the subregion id for this instance, checking ini and commandline overrides
This is only relevant for dedicated servers (so they can advertise). Client does
not search on this (but may choose to prioritize results later)
```

<a id="sym-544851"></a>

## UQosRegionManager::AllRegionsFound

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 551 · prototype

```
UE_API bool UQosRegionManager::AllRegionsFound() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544715)

Комментарий исходника

```
@return true if a reasonable enough number of results were returned from all known regions, false otherwise
```

<a id="sym-544852"></a>

## UQosRegionManager::DumpRegionStats

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 556 · prototype

```
UE_API void UQosRegionManager::DumpRegionStats() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544717)

Комментарий исходника

```
Debug output for current region / datacenter information
```

<a id="sym-544853"></a>

## UQosRegionManager::RegisterQoSSettingsChangedDelegate

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 558 · prototype

```
UE_API void UQosRegionManager::RegisterQoSSettingsChangedDelegate(const FSimpleDelegate & OnQoSSettingsChanged)
```

[Разбор связанной реализации](symbols-0545.md#sym-544718)

<a id="sym-544854"></a>

## UQosRegionManager::DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 560 · prototype

```
UQosRegionManager::DECLARE_MULTICAST_DELEGATE(FOnQosEvalCompleteDelegate)
```

Явное объявление · строки 560–560

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQosEvalCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-544855"></a>

## UQosRegionManager::OnQosEvalComplete

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 565 · function

```
FOnQosEvalCompleteDelegate & UQosRegionManager::OnQosEvalComplete()
```

Границы Ctags · строки 565–565

```
565 Возвращает OnQosEvalCompleteDelegate
```

<a id="sym-544856"></a>

## UQosRegionManager::PostReloadConfig

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 570 · prototype

```
UE_API void UQosRegionManager::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0545.md#sym-544686)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-544857"></a>

## UQosRegionManager::GetSubspaceDelimiter

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 578 · prototype

```
UE_API const TCHAR * UQosRegionManager::GetSubspaceDelimiter() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544702)

Комментарий исходника

```
Get the delimiter string used to split primary subspace ID from a subregion ID.
```

<a id="sym-544858"></a>

## UQosRegionManager::FindQosRegionById

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 585 · prototype

```
UE_API const FRegionQosInstance * UQosRegionManager::FindQosRegionById(const TArray<FRegionQosInstance> & Regions,const FString & RegionId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544703)

Комментарий исходника

```
Finds the QOS region result that matches the given region ID from an array of region results.

@return pointer the the region result if found, otherwise nullptr
```

<a id="sym-544859"></a>

## UQosRegionManager::FindBestQosRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 594 · prototype

```
UE_API const FRegionQosInstance * UQosRegionManager::FindBestQosRegion(const TArray<FRegionQosInstance> & Regions)
```

[Разбор связанной реализации](symbols-0545.md#sym-544705)

Комментарий исходника

```
Finds the QOS region result that has the "best" ping result.
Assumes that the datacenter results within each region result are pre-sorted,
e.g. by average ping, or via a recommendation bias algorithm.

@return pointer to the "best" region result, determined by a previous sort of region datacenters, otherwise nullptr if no results exist.
```

<a id="sym-544860"></a>

## UQosRegionManager::TestCompareDatacentersBySubspace

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 598 · prototype

```
UE_API bool UQosRegionManager::TestCompareDatacentersBySubspace()
```

[Разбор связанной реализации](symbols-0545.md#sym-544719)

Комментарий исходника

```
Test methods for debugging datacenter comparisons that use special rules when dealing with subspaces.
```

<a id="sym-544861"></a>

## UQosRegionManager::TestSortDatacenterSubspacesByRecommended

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 599 · prototype

```
UE_API bool UQosRegionManager::TestSortDatacenterSubspacesByRecommended()
```

[Разбор связанной реализации](symbols-0545.md#sym-544720)

<a id="sym-544862"></a>

## UQosRegionManager::TestCreateExampleRegionResult

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 600 · prototype

```
UE_API FRegionQosInstance UQosRegionManager::TestCreateExampleRegionResult()
```

[Разбор связанной реализации](symbols-0545.md#sym-544721)

<a id="sym-544863"></a>

## UQosRegionManager::SanityCheckDefinitions

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 608 · prototype

```
UE_API void UQosRegionManager::SanityCheckDefinitions() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544716)

Комментарий исходника

```
Double check assumptions based on current region/datacenter definitions
```

<a id="sym-544864"></a>

## UQosRegionManager::OnQosEvaluationComplete

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 610 · prototype

```
UE_API void UQosRegionManager::OnQosEvaluationComplete(EQosCompletionResult Result,const TArray<FDatacenterQosInstance> & DatacenterInstances,FString * OutSelectedRegion,FString * OutSelectedSubRegion)
```

[Разбор связанной реализации](symbols-0545.md#sym-544700)

<a id="sym-544865"></a>

## UQosRegionManager::TrySetDefaultRegion

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 615 · prototype

```
UE_API void UQosRegionManager::TrySetDefaultRegion()
```

[Разбор связанной реализации](symbols-0545.md#sym-544711)

Комментарий исходника

```
Use the existing set value, or if it is currently invalid, set the next best region available
```

<a id="sym-544866"></a>

## UQosRegionManager::GetMaxPingMs

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 620 · prototype

```
UE_API int32 UQosRegionManager::GetMaxPingMs() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544687)

Комментарий исходника

```
@return max allowable ping to any region and still be allowed to play
```

<a id="sym-544867"></a>

## UQosRegionManager::IsSubspaceBiasOrderEnabled

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 630 · prototype

```
UE_API bool UQosRegionManager::IsSubspaceBiasOrderEnabled() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544688)

Комментарий исходника

```
Should datacenter QoS results be sorted using rules-based comparison where subspaces are encountered?

Determined via bEnableSubspaceBiasOrder engine configuration param for QosRegionManager.
Global enable/disable may be overridden by `qossubspacebias=true|false` command-line arg.

@return True if rules-based sorting (when dealing with subspaces) is enabled, otherwise false.
```

<a id="sym-544868"></a>

## UQosRegionManager::IsSubspaceBiasOrderEnabled

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 642 · prototype

```
UE_API bool UQosRegionManager::IsSubspaceBiasOrderEnabled(const FQosRegionInfo & RegionDefinition) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544689)

Комментарий исходника

```
Should datacenter QoS results be sorted using rules-based comparison where subspaces are encountered
for the given region's QoS data?

Determined via bEnableSubspaceBiasOrder engine configuration param for QosRegionManager,
and the specific region's RegionDefinition entry.
Global enable/disable may be overridden by `qossubspacebias=true|false` command-line arg.

@return True if rules-based sorting (when dealing with subspaces) is enabled, otherwise false.
```

<a id="sym-544869"></a>

## UQosRegionManager::RefreshUsableSubregions

Plugins/Online/OnlineFramework/Source/Qos/Public/QosRegionManager.h, строка 647 · prototype

```
void UQosRegionManager::RefreshUsableSubregions()
```

[Разбор связанной реализации](symbols-0545.md#sym-544690)

Комментарий исходника

```
Rebuild the list of usable subregions sorted by ping ascending.
```

<a id="sym-544870"></a>

## URejoinCheck::URejoinCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 19 · function

```
URejoinCheck::URejoinCheck()
```

AST · строки 19–24

```
20 Инициализирует — : LastKnownStatus(ERejoinStatus::NeedsRecheck) , bRejoinAfterCheck(false) , bAttemptingRejoin(false)
23 Пустое тело функции.
```

<a id="sym-544871"></a>

## URejoinCheck::IsRejoinCheckEnabled

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 26 · function

```
bool URejoinCheck::IsRejoinCheckEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-544872"></a>

## URejoinCheck::GetStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 32 · function

```
ERejoinStatus URejoinCheck::GetStatus() const
```

AST · строки 32–46

```
34 Объявляет — int32 DbgVal = CVarDebugRejoin.GetValueOnGameThread();
35 Если (DbgVal >= 0 && DbgVal <= (int32)ERejoinStatus::NoMatchToRejoin_MatchEnded)
37   Возвращает (ERejoinStatus)DbgVal
40 Если (!IsRejoinCheckEnabled())
42   Возвращает ERejoinStatus::NoMatchToRejoin
45 Возвращает LastKnownStatus
```

<a id="sym-544873"></a>

## URejoinCheck::HasCompletedCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 49 · function

```
bool URejoinCheck::HasCompletedCheck() const
```

AST · строки 49–53

```
51 Объявляет — ERejoinStatus CurrentStatus = GetStatus();
52 Возвращает (CurrentStatus != ERejoinStatus::NeedsRecheck && CurrentStatus != ERejoinStatus::UpdatingStatus)
```

<a id="sym-544874"></a>

## URejoinCheck::IsRejoinAvailable

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 55 · function

```
bool URejoinCheck::IsRejoinAvailable() const
```

AST · строки 55–60

```
57 Объявляет — ERejoinStatus CurrentStatus = GetStatus();
58 Возвращает (CurrentStatus != ERejoinStatus::NoMatchToRejoin && CurrentStatus != ERejoinStatus::NoMatchToRejoin_MatchEnded)
```

<a id="sym-544875"></a>

## URejoinCheck::CheckRejoinStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 62 · function

```
void URejoinCheck::CheckRejoinStatus(const FOnRejoinCheckComplete & InCompletionDelegate)
```

AST · строки 62–134

```
64 Ветка препроцессора — #if !UE_BUILD_SHIPPING
65   Если (!IsRejoinCheckEnabled())
67     Вызывает SetStatus(ERejoinStatus::NoMatchToRejoin)
68     Вызывает InCompletionDelegate.ExecuteIfBound(LastKnownStatus)
69     Завершает вызов без значения
73 Если (LastKnownStatus != ERejoinStatus::UpdatingStatus)
75   Объявляет — bool bSuccess = false;
77   Вызывает SetStatus(ERejoinStatus::UpdatingStatus)
79   Объявляет — UGameInstance* GameInstance = GetGameInstance<UGameInstance>();
80   Вызывает check(GameInstance)
82   Объявляет — UWorld* World = GetWorld();
83   Вызывает check(World)
85   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
86   Если (SessionInt.IsValid())
88     Объявляет — IOnlineIdentityPtr IdentityInt = Online::GetIdentityInterface(World);
89     Если (IdentityInt.IsValid())
91       Объявляет — FUniqueNetIdRepl PrimaryUniqueId = GameInstance->GetPrimaryPlayerUniqueIdRepl();
92       Если (ensure(PrimaryUniqueId.IsValid()))
94         Объявляет — ULocalPlayer* LP = GameInstance->FindLocalPlayerFromUniqueNetId(PrimaryUniqueId);
95         Если (ensure(LP))
97           Объявляет — FOnFindFriendSessionCompleteDelegate CompletionDelegate;
98           Вызывает CompletionDelegate.BindUObject(this, &ThisClass::OnCheckRejoinComplete, InCompletionDelegate)
100           Записывает в FindFriendSessionCompleteDelegateHandle значение SessionInt->AddOnFindFriendSessionCompleteDelegate_Handle(LP->GetControllerId(), CompletionDelegate)
101           Записывает в bSuccess значение SessionInt->FindFriendSession(*PrimaryUniqueId, *PrimaryUniqueId)
103         Иначе
105           Вызывает UE_LOGF(LogOnline, Warning, "Invalid local player during rejoin check")
108       Иначе
110         Вызывает UE_LOGF(LogOnline, Warning, "Invalid user during rejoin check")
113     Иначе
115       Вызывает UE_LOGF(LogOnline, Warning, "No identity interface during rejoin check")
118   Иначе
120     Вызывает UE_LOGF(LogOnline, Warning, "No session interface during rejoin check")
123   Если (!bSuccess)
125     Объявляет — TArray<FOnlineSessionSearchResult> EmptySearchResults;
126     Вызывает ProcessRejoinCheck(false, EmptySearchResults, InCompletionDelegate)
129 Иначе
131   Вызывает UE_LOGF(LogOnline, Log, "Rejoin check in progress, ignoring call.")
132   Вызывает InCompletionDelegate.ExecuteIfBound(ERejoinStatus::UpdatingStatus)
```

<a id="sym-544876"></a>

## URejoinCheck::OnCheckRejoinComplete

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 136 · function

```
void URejoinCheck::OnCheckRejoinComplete(int32 ControllerId,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & InSearchResults,FOnRejoinCheckComplete InCompletionDelegate)
```

AST · строки 136–148

```
138 Объявляет — UWorld* World = GetWorld();
139 Вызывает check(World)
141 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
142 Если (SessionInt.IsValid())
144   Вызывает SessionInt->ClearOnFindFriendSessionCompleteDelegate_Handle(ControllerId, FindFriendSessionCompleteDelegateHandle)
147 Вызывает ProcessRejoinCheck(bWasSuccessful, InSearchResults, InCompletionDelegate)
```

<a id="sym-544877"></a>

## URejoinCheck::ProcessRejoinCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 150 · function

```
void URejoinCheck::ProcessRejoinCheck(bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & InSearchResults,const FOnRejoinCheckComplete & InCompletionDelegate)
```

AST · строки 150–200

```
152 Если (LastKnownStatus == ERejoinStatus::UpdatingStatus)
154   Объявляет — ERejoinStatus NewStatus = bShouldRecheckIfRejoinCheckUnsuccessful ? ERejoinStatus::NeedsRecheck : ERejoinStatus::NoMatchToRejoin;
155   Если (bWasSuccessful)
157     Записывает в NewStatus значение ERejoinStatus::NoMatchToRejoin
158     Если (InSearchResults.Num() > 0 && InSearchResults[0].IsValid())
160       Записывает в NewStatus значение GetRejoinStateFromSearchResult(InSearchResults[0])
163     Если (NewStatus == ERejoinStatus::RejoinAvailable && InSearchResults.Num() > 0)
165       Если (InSearchResults[0].GetSessionIdStr() != SearchResult.GetSessionIdStr())
169         Вызывает Analytics_RecordRejoinDetected(InSearchResults[0])
171       Записывает в SearchResult значение InSearchResults[0]
173     Иначе
175       Записывает в SearchResult значение FOnlineSessionSearchResult()
179   Вызывает SetStatus(NewStatus)
182   Вызывает InCompletionDelegate.ExecuteIfBound(NewStatus)
184   Если (bAttemptingRejoin)
186     Если (bRejoinAfterCheck)
190       Записывает в bRejoinAfterCheck значение false
191       Вызывает OnFinalRejoinCheckComplete(LastKnownStatus)
194   Иначе
194     Если (IsRejoinAvailable())
197       Вызывает StartRejoinChecks()
```

<a id="sym-544878"></a>

## URejoinCheck::RejoinCheckTimer

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 202 · function

```
void URejoinCheck::RejoinCheckTimer()
```

AST · строки 202–208

```
204 Если (LastKnownStatus != ERejoinStatus::UpdatingStatus)
206   Вызывает CheckRejoinStatus()
```

<a id="sym-544879"></a>

## URejoinCheck::RejoinLastSession

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 210 · function

```
void URejoinCheck::RejoinLastSession(const FOnRejoinLastSessionComplete & InCompletionDelegate)
```

AST · строки 210–255

```
212 Если (LastKnownStatus == ERejoinStatus::UpdatingStatus)
214   Если (!bAttemptingRejoin)
216     Записывает в bAttemptingRejoin значение true
218     Вызывает UE_LOGF(LogOnline, Warning, "RejoinLastSession called while check in progress, will react on completion")
219     Записывает в bRejoinAfterCheck значение true
220     Записывает в RejoinLastSessionCompleteDelegate значение InCompletionDelegate
222   Иначе
224     Вызывает UE_LOGF(LogOnline, Warning, "RejoinLastSession called already attempting a rejoin.")
225     Вызывает InCompletionDelegate.ExecuteIfBound(ERejoinAttemptResult::RejoinInProgress)
228 Иначе
228   Если (IsRejoinAvailable())
230     Если (!bAttemptingRejoin)
232       Записывает в bAttemptingRejoin значение true
234       Записывает в RejoinLastSessionCompleteDelegate значение InCompletionDelegate
237       Вызывает ClearTimers()
240       Объявляет — FOnRejoinCheckComplete CompletionDelegate;
241       Вызывает CompletionDelegate.BindUObject(this, &ThisClass::OnFinalRejoinCheckComplete)
242       Вызывает CheckRejoinStatus(CompletionDelegate)
244     Иначе
246       Вызывает UE_LOGF(LogOnline, Warning, "RejoinLastSession called already attempting a rejoin.")
247       Вызывает InCompletionDelegate.ExecuteIfBound(ERejoinAttemptResult::RejoinInProgress)
250   Иначе
252     Вызывает UE_LOGF(LogOnline, Warning, "RejoinLastSession called but no session to join")
253     Вызывает InCompletionDelegate.ExecuteIfBound(ERejoinAttemptResult::NothingToRejoin)
```

<a id="sym-544880"></a>

## URejoinCheck::SetStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 257 · function

```
void URejoinCheck::SetStatus(ERejoinStatus NewStatus)
```

AST · строки 257–264

```
259 Если (LastKnownStatus != NewStatus)
261   Записывает в LastKnownStatus значение NewStatus
262   Вызывает OnRejoinCheckStatusChanged().Broadcast(NewStatus)
```

<a id="sym-544881"></a>

## URejoinCheck::Reset

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 266 · function

```
void URejoinCheck::Reset()
```

AST · строки 266–275

```
268 Записывает в bRejoinAfterCheck значение false
269 Записывает в bAttemptingRejoin значение false
271 Записывает в SearchResult значение FOnlineSessionSearchResult()
273 Вызывает ClearTimers()
274 Вызывает SetStatus(ERejoinStatus::NeedsRecheck)
```

<a id="sym-544882"></a>

## URejoinCheck::ClearTimers

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 277 · function

```
void URejoinCheck::ClearTimers()
```

AST · строки 277–289

```
279 Объявляет — const UWorld* const World = GetWorld();
280 Если (World)
282   Если (RejoinCheckTimerHandle.IsValid())
284     Объявляет — FTimerManager& TM = World->GetTimerManager();
285     Вызывает TM.ClearTimer(RejoinCheckTimerHandle)
286     Вызывает RejoinCheckTimerHandle.Invalidate()
```

<a id="sym-544883"></a>

## URejoinCheck::OnFinalRejoinCheckComplete

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 291 · function

```
void URejoinCheck::OnFinalRejoinCheckComplete(ERejoinStatus Result)
```

AST · строки 291–304

```
293 Вызывает UE_LOGF(LogOnline, Verbose, "OnFinalRejoinCheckComplete %ls", ToString(Result))
294 Если (Result == ERejoinStatus::RejoinAvailable)
297   Вызывает RejoinViaSession()
299 Иначе
301   Объявляет — const bool bNoRejoin = (Result == ERejoinStatus::NoMatchToRejoin || Result == ERejoinStatus::NoMatchToRejoin_MatchEnded);
302   Вызывает OnRejoinFailure(bNoRejoin ? ERejoinAttemptResult::NothingToRejoin : ERejoinAttemptResult::RejoinFailure)
```

<a id="sym-544884"></a>

## URejoinCheck::TravelToSession

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 306 · function

```
void URejoinCheck::TravelToSession()
```

AST · строки 306–343

```
308 Объявляет — bool bResult = false;
311 Объявляет — UGameInstance* GameInstance = GetGameInstance<UGameInstance>();
312 Вызывает check(GameInstance)
314 Объявляет — ULocalPlayer* LP = GEngine->GetFirstGamePlayer(GetWorld());
315 Если (ensure(LP))
317   Записывает в bResult значение GameInstance->ClientTravelToSession(LP->GetControllerId(), NAME_GameSession)
318   Если (bResult)
320     Вызывает UE_LOGF(LogOnline, Log, "URejoinCheck::TravelToSession: Performing ClientTravelToSession")
323     Вызывает Analytics_RecordRejoinAttempt(SearchResult, ERejoinAttemptResult::RejoinSuccess)
326     Вызывает Reset()
327     Вызывает OnRejoinLastSessionComplete().ExecuteIfBound(ERejoinAttemptResult::RejoinSuccess)
329   Иначе
331     Вызывает UE_LOGF(LogOnline, Log, "URejoinCheck::TravelToSession: Failed to travel to session")
334 Иначе
336   Вызывает UE_LOGF(LogOnline, Log, "URejoinCheck::TravelToSession: Failed to find local player")
339 Если (!bResult)
341   Вызывает OnRejoinFailure(ERejoinAttemptResult::RejoinTravelFailure)
```

<a id="sym-544885"></a>

## URejoinCheck::OnRejoinFailure

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 345 · function

```
void URejoinCheck::OnRejoinFailure(ERejoinAttemptResult Result)
```

AST · строки 345–365

```
347 Вызывает UE_LOGF(LogOnline, Warning, "OnRejoinFailure %ls", ToString(Result))
350 Вызывает Analytics_RecordRejoinAttempt(SearchResult, Result)
352 Записывает в bAttemptingRejoin значение false
354 Если (Result == ERejoinAttemptResult::NothingToRejoin)
356   Вызывает SetStatus(ERejoinStatus::NoMatchToRejoin)
358 Иначе
360   Вызывает SetStatus(ERejoinStatus::NeedsRecheck)
361   Вызывает StartRejoinChecks()
364 Вызывает OnRejoinLastSessionComplete().ExecuteIfBound(Result)
```

<a id="sym-544886"></a>

## URejoinCheck::StartRejoinChecks

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 367 · function

```
void URejoinCheck::StartRejoinChecks()
```

AST · строки 367–374

```
369 Объявляет — FTimerDelegate TimerDelegate;
370 Вызывает TimerDelegate.BindUObject(this, &ThisClass::RejoinCheckTimer)
372 Объявляет — FTimerManager& TM = GetWorld()->GetTimerManager();
373 Вызывает TM.SetTimer(RejoinCheckTimerHandle, TimerDelegate, REJOIN_CHECK_TIMER, false)
```

<a id="sym-544887"></a>

## URejoinCheck::GetWorld

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinCheck.cpp, строка 376 · function

```
UWorld * URejoinCheck::GetWorld() const
```

AST · строки 376–385

```
378 Объявляет — UGameInstance* GameInstance = GetGameInstance<UGameInstance>();
379 Если (GameInstance)
381   Возвращает GameInstance->GetWorld()
384 Возвращает nullptr
```

<a id="sym-544888"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FRejoinModule,Rejoin)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-544889"></a>

## FRejoinModule::StartupModule

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinModule.cpp, строка 8 · function

```
void FRejoinModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-544890"></a>

## FRejoinModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Rejoin/Private/RejoinModule.cpp, строка 12 · function

```
void FRejoinModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-544891"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRejoinCheckComplete,ERejoinStatus)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRejoinCheckComplete,ERejoinStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544892"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 42 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnRejoinCheckStatusChanged,ERejoinStatus)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRejoinCheckStatusChanged,ERejoinStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544893"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 71 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRejoinLastSessionComplete,ERejoinAttemptResult)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRejoinLastSessionComplete,ERejoinAttemptResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-544894"></a>

## URejoinCheck::URejoinCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 83 · prototype

```
UE_API URejoinCheck::URejoinCheck()
```

[Разбор связанной реализации](symbols-0545.md#sym-544870)

<a id="sym-544895"></a>

## URejoinCheck::CheckRejoinStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 91 · prototype

```
UE_API void URejoinCheck::CheckRejoinStatus(const FOnRejoinCheckComplete & CompletionDelegate=FOnRejoinCheckComplete ())
```

[Разбор связанной реализации](symbols-0545.md#sym-544875)

Комментарий исходника

```
Check the backend for the existence of game session that the local player is registered with
It will continue to return a valid value until that session is complete

@param CompletionDelegate delegate called after the check for possible rejoin is complete
```

<a id="sym-544896"></a>

## URejoinCheck::RejoinLastSession

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 99 · prototype

```
UE_API void URejoinCheck::RejoinLastSession(const FOnRejoinLastSessionComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544879)

Комментарий исходника

```
Rejoin the last session if one is found.  One final call to CheckRejoinStatus is made to
verify the session still exists

@param InCompletionDelegate delegate called after the rejoin attempt is complete
```

<a id="sym-544897"></a>

## URejoinCheck::SetStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 106 · prototype

```
UE_API void URejoinCheck::SetStatus(ERejoinStatus NewStatus)
```

[Разбор связанной реализации](symbols-0545.md#sym-544880)

Комментарий исходника

```
Manually set the status of rejoins.  Used when entering/leaving a map as a hint for future check requirements

@param NewStatus change current status to a new value
```

<a id="sym-544898"></a>

## URejoinCheck::OnRejoinCheckStatusChanged

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 111 · function

```
FOnRejoinCheckStatusChanged & URejoinCheck::OnRejoinCheckStatusChanged()
```

Границы Ctags · строки 111–111

```
111 Возвращает RejoinCheckStatusChanged
```

<a id="sym-544899"></a>

## URejoinCheck::IsRejoinCheckEnabled

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 116 · prototype

```
UE_API bool URejoinCheck::IsRejoinCheckEnabled() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544871)

<a id="sym-544900"></a>

## URejoinCheck::Reset

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 121 · prototype

```
UE_API void URejoinCheck::Reset()
```

[Разбор связанной реализации](symbols-0545.md#sym-544881)

Комментарий исходника

```
Reset the rejoin state. Sets status to NeedsRecheck, clears the cached search result, timer, and flags.
```

<a id="sym-544901"></a>

## URejoinCheck::GetStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 128 · function

```
ERejoinStatus URejoinCheck::GetStatus() const
```

AST · строки 128–128

```
128 Возвращает LastKnownStatus
```

<a id="sym-544902"></a>

## URejoinCheck::GetStatus

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 130 · prototype

```
UE_API ERejoinStatus URejoinCheck::GetStatus() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544872)

<a id="sym-544903"></a>

## URejoinCheck::HasCompletedCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 134 · prototype

```
UE_API bool URejoinCheck::HasCompletedCheck() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544873)

Комментарий исходника

```
@return True if the rejoin check has completed and does not need to be rerun.
```

<a id="sym-544904"></a>

## URejoinCheck::IsRejoinAvailable

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 137 · prototype

```
UE_API bool URejoinCheck::IsRejoinAvailable() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544874)

Комментарий исходника

```
@return True if it's possible that there's a match to rejoin
```

<a id="sym-544905"></a>

## URejoinCheck::OnRejoinFailure

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 146 · prototype

```
UE_API void URejoinCheck::OnRejoinFailure(ERejoinAttemptResult Result)
```

[Разбор связанной реализации](symbols-0545.md#sym-544885)

Комментарий исходника

```
Called any time there is a failure to complete the attempted rejoin

@param Result rejoin failure reason
```

<a id="sym-544906"></a>

## URejoinCheck::TravelToSession

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 152 · prototype

```
UE_API void URejoinCheck::TravelToSession()
```

[Разбор связанной реализации](symbols-0545.md#sym-544884)

Комментарий исходника

```
Use the search result to travel to the given server session
Called after a session has been joined by the online platform
```

<a id="sym-544907"></a>

## URejoinCheck::GetSearchResult

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 159 · function

```
const FOnlineSessionSearchResult & URejoinCheck::GetSearchResult() const
```

Границы Ctags · строки 159–159

```
159 Возвращает SearchResult
```

<a id="sym-544908"></a>

## URejoinCheck::IsAttemptingRejoin

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 161 · function

```
bool URejoinCheck::IsAttemptingRejoin() const
```

AST · строки 161–161

```
161 Возвращает bAttemptingRejoin
```

<a id="sym-544909"></a>

## URejoinCheck::GetWorld

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 163 · prototype

```
UE_API UWorld * URejoinCheck::GetWorld() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544887)

<a id="sym-544910"></a>

## URejoinCheck::GetGameInstance

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 166 · function

```
T * URejoinCheck::GetGameInstance() const
```

AST · строки 166–169

```
168 Возвращает GetTypedOuter<T>()
```

<a id="sym-544911"></a>

## URejoinCheck::ClearTimers

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 172 · prototype

```
UE_API void URejoinCheck::ClearTimers()
```

[Разбор связанной реализации](symbols-0545.md#sym-544882)

Комментарий исходника

```
Clear all timers associated with rejoin
```

<a id="sym-544912"></a>

## URejoinCheck::OnRejoinLastSessionComplete

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 204 · function

```
FOnRejoinLastSessionComplete & URejoinCheck::OnRejoinLastSessionComplete()
```

Границы Ctags · строки 204–204

```
204 Возвращает RejoinLastSessionCompleteDelegate
```

<a id="sym-544913"></a>

## URejoinCheck::GetRejoinStateFromSearchResult

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 213 · prototype

```
ERejoinStatus URejoinCheck::GetRejoinStateFromSearchResult(const FOnlineSessionSearchResult & InSearchResult) const
```

Явное объявление · строки 213–213

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-544914"></a>

## URejoinCheck::OnCheckRejoinComplete

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 223 · prototype

```
UE_API void URejoinCheck::OnCheckRejoinComplete(int32 ControllerId,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & InSearchResults,FOnRejoinCheckComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544876)

Комментарий исходника

```
Delegate fired when a rejoin check has completed

@param ControllerId controller id of the calling user
@param bWasSuccessful did the call reach the backend and return with a valid result
@param InSearchSearch possibly valid search result to rejoin depending on the success of the call
@param InCompletionDelegate external delegate to call after finishing internal code
```

<a id="sym-544915"></a>

## URejoinCheck::ProcessRejoinCheck

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 232 · prototype

```
UE_API void URejoinCheck::ProcessRejoinCheck(bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & InSearchResults,const FOnRejoinCheckComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0545.md#sym-544877)

Комментарий исходника

```
Common function for handling the result of a rejoin check

@param bWasSuccessful did the call reach the backend and return with a valid result
@param InSearchSearch possibly valid search result to rejoin depending on the success of the call
@param InCompletionDelegate external delegate to call after finishing internal code
```

<a id="sym-544916"></a>

## URejoinCheck::OnFinalRejoinCheckComplete

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 239 · prototype

```
UE_API void URejoinCheck::OnFinalRejoinCheckComplete(ERejoinStatus Result)
```

[Разбор связанной реализации](symbols-0545.md#sym-544883)

Комментарий исходника

```
Delegate fired after the last rejoin check completed with the intention of joining a search result if valid

@param Result final result of the rejoin check
```

<a id="sym-544917"></a>

## URejoinCheck::RejoinViaSession

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 245 · prototype

```
void URejoinCheck::RejoinViaSession()
```

Явное объявление · строки 245–245

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-544918"></a>

## URejoinCheck::StartRejoinChecks

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 250 · prototype

```
UE_API void URejoinCheck::StartRejoinChecks()
```

[Разбор связанной реализации](symbols-0545.md#sym-544886)

Комментарий исходника

```
Set the timer for another rejoin search after a given time period
```

<a id="sym-544919"></a>

## URejoinCheck::RejoinCheckTimer

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 255 · prototype

```
UE_API void URejoinCheck::RejoinCheckTimer()
```

[Разбор связанной реализации](symbols-0545.md#sym-544878)

Комментарий исходника

```
Called after the rejoin check timer expires to make another backend request
```

<a id="sym-544920"></a>

## URejoinCheck::Analytics_RecordRejoinDetected

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 261 · function

```
void URejoinCheck::Analytics_RecordRejoinDetected(const FOnlineSessionSearchResult & InSearchResult) const
```

Границы Ctags · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-544921"></a>

## URejoinCheck::Analytics_RecordRejoinAttempt

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 262 · function

```
void URejoinCheck::Analytics_RecordRejoinAttempt(const FOnlineSessionSearchResult & InSearchResult,ERejoinAttemptResult InAttemptResult) const
```

Границы Ctags · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-544922"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 265 · function

```
const TCHAR * ToString(ERejoinStatus Result)
```

AST · строки 265–292

```
267 Выбор ветви — switch (Result)
269   Ветка ERejoinStatus::NoMatchToRejoin
271     Возвращает TEXT("RejoinNotRequired")
273   Ветка ERejoinStatus::RejoinAvailable
275     Возвращает TEXT("RejoinFound")
277   Ветка ERejoinStatus::UpdatingStatus
279     Возвращает TEXT("RejoinCheckFailure")
281   Ветка ERejoinStatus::NeedsRecheck
283     Возвращает TEXT("NeedsRecheck")
285   Ветка ERejoinStatus::NoMatchToRejoin_MatchEnded
287     Возвращает TEXT("NoMatchToRejoin_MatchEnded")
291 Возвращает TEXT("")
```

<a id="sym-544923"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinCheck.h, строка 294 · function

```
const TCHAR * ToString(ERejoinAttemptResult Result)
```

AST · строки 294–329

```
296 Выбор ветви — switch (Result)
298   Ветка ERejoinAttemptResult::RejoinFailure
300     Возвращает TEXT("RejoinFailure")
302   Ветка ERejoinAttemptResult::RejoinInProgress
304     Возвращает TEXT("RejoinInProgress")
306   Ветка ERejoinAttemptResult::RejoinSuccess
308     Возвращает TEXT("RejoinSuccess")
310   Ветка ERejoinAttemptResult::NothingToRejoin
312     Возвращает TEXT("RejoinNothingToRejoin")
314   Ветка ERejoinAttemptResult::InvalidSessionFailure
316     Возвращает TEXT("InvalidSessionFailure")
318   Ветка ERejoinAttemptResult::JoinSessionFailure
320     Возвращает TEXT("JoinSessionFailure")
322   Ветка ERejoinAttemptResult::RejoinTravelFailure
324     Возвращает TEXT("RejoinTravelFailure")
328 Возвращает TEXT("")
```

<a id="sym-544924"></a>

## FRejoinModule::StartupModule

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinModule.h, строка 15 · prototype

```
void FRejoinModule::StartupModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544889)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-544925"></a>

## FRejoinModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Rejoin/Public/RejoinModule.h, строка 16 · prototype

```
void FRejoinModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544890)

<a id="sym-544926"></a>

## UE::OnlineFramework::FCommonAccount::FCommonAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 11 · function

```
UE::OnlineFramework::FCommonAccount::FCommonAccount(FPrivateToken,const FCommonAccountManagerRef & InManager,const FCommonConfig & InCommonConfig)
```

AST · строки 11–15

```
12 Инициализирует — : Manager(InManager) , CommonConfig(InCommonConfig)
14 Пустое тело функции.
```

<a id="sym-544927"></a>

## UE::OnlineFramework::FCommonAccount::GetId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 17 · function

```
UE::Online::FAccountId UE::OnlineFramework::FCommonAccount::GetId(FName FrameworkInstance) const
```

AST · строки 17–33

```
19 Вызывает check(!FrameworkInstance.IsNone())
20 Объявляет — FCommonAccountIdType AccountIdType = GetCommonAccountIdType(CommonConfig, FrameworkInstance);
21 Если (const UE::Online::FAccountId* const Id = AccountIds.Find(AccountIdType))
23   Возвращает *Id
25 Иначе
25   Если (RedirectAccount.IsValid())
27     Если (FCommonAccountPtr PinnedRedirectAccount = RedirectAccount.Pin())
29       Возвращает PinnedRedirectAccount->GetId(FrameworkInstance)
32 Возвращает UE::Online::FAccountId{}
```

<a id="sym-544928"></a>

## UE::OnlineFramework::FCommonAccount::GetIdAsync

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 35 · function

```
void UE::OnlineFramework::FCommonAccount::GetIdAsync(FName FrameworkInstance,FOnGetIdAsyncComplete && OnComplete)
```

AST · строки 35–61

```
37 Объявляет — UE::Online::FAccountId ExistingAccountId = GetId(FrameworkInstance);
38 Если (ExistingAccountId.IsValid())
40   Вызывает OnComplete.ExecuteIfBound(AsShared(), ExistingAccountId)
41   Завершает вызов без значения
43 Иначе
43   Если (RedirectAccount.IsValid())
45     Если (FCommonAccountPtr PinnedRedirectAccount = RedirectAccount.Pin())
47       Вызывает PinnedRedirectAccount->GetIdAsync(FrameworkInstance, MoveTemp(OnComplete))
48       Завершает вызов без значения
51 Объявляет — FCommonAccountManagerPtr StrongManager = Manager.Pin();
52 Если (LIKELY(StrongManager.IsValid()))
54   Вызывает StrongManager->LookupIdAsync(AsShared(), FrameworkInstance).Next([OnComplete = MoveTemp(OnComplete)](FCommonAccountManager::FLookupIdAsync&& Result) { OnComplete.ExecuteIfBound(Result.Key, Result.Value); })
58   Завершает вызов без значения
60 Вызывает OnComplete.ExecuteIfBound(AsShared(), UE::Online::FAccountId{})
```

<a id="sym-544929"></a>

## UE::OnlineFramework::FCommonAccount::GetIdAsync::__anon624959130102

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 55 · function

```
UE::OnlineFramework::FCommonAccount::GetIdAsync::__anon624959130102(FCommonAccountManager::FLookupIdAsync&& Result)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [OnComplete = MoveTemp(OnComplete)]
56 Вызывает OnComplete.ExecuteIfBound(Result.Key, Result.Value)
```

<a id="sym-544930"></a>

## UE::OnlineFramework::FCommonAccount::AddId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 63 · function

```
bool UE::OnlineFramework::FCommonAccount::AddId(FName FrameworkInstance,UE::Online::FAccountId AccountId)
```

AST · строки 63–88

```
65 Объявляет — UE::Online::FAccountId ExistingAccountId = GetId(FrameworkInstance);
66 Если (ExistingAccountId.IsValid())
68   Вызывает ensure(ExistingAccountId == AccountId)
69   Возвращает false
71 Иначе
71   Если (RedirectAccount.IsValid())
73     Если (FCommonAccountPtr PinnedRedirectAccount = RedirectAccount.Pin())
75       Возвращает PinnedRedirectAccount->AddId(FrameworkInstance, AccountId)
79 Объявляет — FCommonAccountManagerPtr StrongManager = Manager.Pin();
80 Объявляет — TOptional<FCommonConfigInstance> ConfigInstance = CommonConfig.GetFrameworkInstanceConfig(FrameworkInstance);
81 Если (!StrongManager || !ConfigInstance)
83   Возвращает false
86 Вызывает StrongManager->AddAccountId(AsShared(), AccountId, MoveTemp(ConfigInstance.GetValue()))
87 Возвращает true
```

<a id="sym-544931"></a>

## UE::OnlineFramework::FCommonAccount::Equals

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 90 · function

```
bool UE::OnlineFramework::FCommonAccount::Equals(const FCommonAccount & OtherAccount) const
```

AST · строки 90–105

```
92 Если (this == &OtherAccount)
94   Возвращает true
96 Если (TSharedPtr<const FCommonAccount> PinnedRedirectAccount = RedirectAccount.Pin())
98   Возвращает PinnedRedirectAccount->Equals(OtherAccount)
100 Если (TSharedPtr<const FCommonAccount> PinnedOtherRedirectAccount = OtherAccount.RedirectAccount.Pin())
102   Возвращает PinnedOtherRedirectAccount->Equals(*this)
104 Возвращает false
```

<a id="sym-544932"></a>

## UE::OnlineFramework::FCommonAccount::AddAccountId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 107 · function

```
void UE::OnlineFramework::FCommonAccount::AddAccountId(UE::Online::FAccountId AccountId,const FCommonAccountIdType & AccountIdType)
```

AST · строки 107–111

```
109 Вызывает check(!AccountIds.Contains(AccountIdType))
110 Вызывает AccountIds.Emplace(AccountIdType, AccountId)
```

<a id="sym-544933"></a>

## UE::OnlineFramework::FCommonAccount::ToLogString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 113 · function

```
FString UE::OnlineFramework::FCommonAccount::ToLogString() const
```

AST · строки 113–132

```
115 Если (RedirectAccount.IsValid())
117   Если (FCommonAccountPtr PinnedRedirectAccount = RedirectAccount.Pin())
119     Возвращает PinnedRedirectAccount->ToLogString()
122 Возвращает FString::JoinBy(AccountIds, TEXT("&"), [](const TPair<FCommonAccountIdType, UE::Online::FAccountId>& Pair) { const UE::Online::EOnlineServices& OnlineServicesType = Pair.Key.Key; const FName& OnlineServicesConfigInstance = Pair.Key.Value; const UE::Online::FAccountId& AccountId = Pair.Value; return FString::Printf(TEXT("%s[%s]:%s"), LexToString(OnlineServicesType), *OnlineServicesConfigInstance.ToString(), // Will typically be None, but include it to have a consistently parsable format *UE::Online::ToLogString(AccountId)); })
```

<a id="sym-544934"></a>

## UE::OnlineFramework::FCommonAccount::ToLogString::__anon624959130202

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccount.cpp, строка 123 · function

```
UE::OnlineFramework::FCommonAccount::ToLogString::__anon624959130202(const TPair<FCommonAccountIdType, UE::Online::FAccountId>& Pair)
```

Лямбда AST · строки 123–131

```
122 Захват лямбды — []
124 Объявляет — const UE::Online::EOnlineServices& OnlineServicesType = Pair.Key.Key;
125 Объявляет — const FName& OnlineServicesConfigInstance = Pair.Key.Value;
126 Объявляет — const UE::Online::FAccountId& AccountId = Pair.Value;
127 Возвращает FString::Printf(TEXT("%s[%s]:%s"), LexToString(OnlineServicesType), *OnlineServicesConfigInstance.ToString(), // Will typically be None, but include it to have a consistently parsable format *UE::Online::ToLogString(AccountId))
```

<a id="sym-544935"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 12 · function

```
UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle(FCommonAccountManagerRef InManager,int InRegisteredId)
```

AST · строки 12–16

```
13 Инициализирует — : Manager(InManager) , RegisteredId(InRegisteredId)
15 Пустое тело функции.
```

<a id="sym-544936"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Unbind

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 18 · function

```
void UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Unbind()
```

AST · строки 18–26

```
20 Если (FCommonAccountManagerPtr PinnedManager = Manager.Pin())
22   Вызывает PinnedManager->Unbind(RegisteredId)
24 Вызывает Manager.Reset()
25 Записывает в RegisteredId значение 0
```

<a id="sym-544937"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Reassign

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 28 · function

```
void UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Reassign(FCommonAccountLookupAccountIdFnHandle && InHandle)
```

AST · строки 28–35

```
30 Вызывает Unbind()
31 Записывает в Manager значение InHandle.Manager
32 Записывает в RegisteredId значение InHandle.RegisteredId
33 Вызывает InHandle.Manager.Reset()
34 Записывает в InHandle.RegisteredId значение 0
```

<a id="sym-544938"></a>

## UE::OnlineFramework::FCommonAccountManager::FCommonAccountManager

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 40 · function

```
UE::OnlineFramework::FCommonAccountManager::FCommonAccountManager(FPrivateToken,const FCommonConfig & InCommonConfig)
```

AST · строки 40–43

```
41 Инициализирует — : CommonConfig(InCommonConfig)
42 Пустое тело функции.
```

<a id="sym-544939"></a>

## UE::OnlineFramework::FCommonAccountManager::~FCommonAccountManager

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 45 · function

```
UE::OnlineFramework::FCommonAccountManager::~FCommonAccountManager()
```

AST · строки 45–49

```
47 Записывает в bCanPerformAsyncLookup значение false
48 Вызывает FailPendingLookups()
```

<a id="sym-544940"></a>

## UE::OnlineFramework::FCommonAccountManager::GetAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 51 · function

```
FCommonAccountPtr UE::OnlineFramework::FCommonAccountManager::GetAccount(UE::Online::FAccountId AccountId,FName FrameworkInstance)
```

AST · строки 51–63

```
53 Если (!AccountId.IsValid())
56   Возвращает {}
58 Если (FCommonAccountPtr ExistingAccount = FindExistingAccount(AccountId))
60   Возвращает ExistingAccount
62 Возвращает CreateNewAccount(AccountId, FrameworkInstance)
```

<a id="sym-544941"></a>

## UE::OnlineFramework::FCommonAccountManager::CreateNewAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 65 · function

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::CreateNewAccount(UE::Online::FAccountId AccountId,FName FrameworkInstance)
```

AST · строки 65–75

```
67 Объявляет — const FCommonAccountRef NewAccount = MakeShared<FCommonAccount>(FCommonAccount::FPrivateToken{}, AsShared(), CommonConfig);
68 Объявляет — const FCommonAccountIdType AccountIdType = GetCommonAccountIdType(CommonConfig, FrameworkInstance);
69 Вызывает check(AccountIdType.Key == AccountId.GetOnlineServicesType())
70 Вызывает NewAccount->AddAccountId(AccountId, AccountIdType)
71 Вызывает Accounts.Emplace(AccountId, NewAccount)
72 Вызывает OnCommonAccountCreated().Broadcast(NewAccount)
73 Вызывает OnCommonAccountIdAdded().Broadcast(NewAccount, AccountId)
74 Возвращает NewAccount
```

<a id="sym-544942"></a>

## UE::OnlineFramework::FCommonAccountManager::FindExistingAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 77 · function

```
FCommonAccountPtr UE::OnlineFramework::FCommonAccountManager::FindExistingAccount(UE::Online::FAccountId AccountId) const
```

AST · строки 77–84

```
79 Если (const FCommonAccountRef* ExistingAccount = Accounts.Find(AccountId))
81   Возвращает *ExistingAccount
83 Возвращает {}
```

<a id="sym-544943"></a>

## UE::OnlineFramework::FCommonAccountManager::LookupIdAsync

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 86 · function

```
TFuture<FCommonAccountManager::FLookupIdAsync> UE::OnlineFramework::FCommonAccountManager::LookupIdAsync(const FCommonAccountRef & Account,FName FrameworkInstance)
```

AST · строки 86–100

```
88 Если (bCanPerformAsyncLookup)
90   Объявляет — TOptional<FCommonConfigInstance> ConfigInstance = CommonConfig.GetFrameworkInstanceConfig(FrameworkInstance);
91   Если (ConfigInstance)
93     Объявляет — TSharedRef<TPromise<FLookupIdAsync>> Promise = MakeShared<TPromise<FLookupIdAsync>>();
94     Вызывает PendingLookups.Emplace(Promise, Account)
95     Вызывает ExecuteNextLookup(Account, Promise, FrameworkInstance, MoveTemp(ConfigInstance.GetValue()), 0)
96     Возвращает Promise->GetFuture()
99 Возвращает MakeFulfilledPromise<FLookupIdAsync>(Account, UE::Online::FAccountId{}).GetFuture()
```

<a id="sym-544944"></a>

## UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 102 · function

```
void UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup(const FCommonAccountRef & Account,TSharedRef<TPromise<FLookupIdAsync>> Promise,FName FrameworkInstance,FCommonConfigInstance && ConfigInstance,int InNextRegisteredId)
```

AST · строки 102–183

```
105 Объявляет — int NextRegisteredId = InNextRegisteredId;
106 Цикл с условием — while (true)
110   Объявляет — int32 NextFunctionIdx;
111   Цикл — for (NextFunctionIdx = 0; NextFunctionIdx < AccountIdLookups.Num(); ++NextFunctionIdx)
113     Если (AccountIdLookups[NextFunctionIdx].RegisteredId >= NextRegisteredId)
115       Выходит из ближайшего цикла или switch — break;
119   Если (NextFunctionIdx >= AccountIdLookups.Num())
121     Объявляет — FCommonAccountPtr OriginatingAccount;
122     Вызывает verify(PendingLookups.RemoveAndCopyValue(Promise, OriginatingAccount))
123     Вызывает Promise->EmplaceValue(OriginatingAccount.ToSharedRef(), UE::Online::FAccountId{})
124     Завершает вызов без значения
127   Записывает в NextRegisteredId значение AccountIdLookups[NextFunctionIdx].RegisteredId + 1
128   Объявляет — TFuture<UE::Online::FAccountId> LookupFuture = AccountIdLookups[NextFunctionIdx].Function(*Account, FrameworkInstance, ConfigInstance);
129   Если (LookupFuture.IsReady())
132     Объявляет — UE::Online::FAccountId FoundAccountId = LookupFuture.Get();
133     Если (FoundAccountId.IsValid())
135       Если (FoundAccountId.GetOnlineServicesType() == ConfigInstance.OnlineServices)
137         Вызывает HandleAccountIdFound(Account, FoundAccountId, MoveTemp(ConfigInstance), Promise)
139         Завершает вызов без значения
141       Иначе
144         Вызывает checkNoEntry()
149   Иначе
152     Вызывает LookupFuture.Next([WeakThis = AsWeak(), Account, WeakPromise = Promise.ToWeakPtr(), FrameworkInstance, ConfigInstance = MoveTemp(ConfigInstance), NextRegisteredId](UE::Online::FAccountId FoundAccountId) mutable { TSharedPtr<TPromise<FLookupIdAsync>> StrongPromise = WeakPromise.Pin(); if (!StrongPromise) { // Nothing is waiting for this result anymore return; } FCommonAccountManagerPtr StrongThis = WeakThis.Pin(); check(StrongThis.IsValid()); // Expected to be valid if the promise is valid. if (FoundAccountId.IsValid()) { if (FoundAccountId.GetOnlineServicesType() == ConfigInstance.OnlineServices) { StrongThis->HandleAccountIdFound(Account, FoundAccountId, MoveTemp(ConfigInstance), StrongPromise.ToSharedRef()); // Lookup complete, promise fulfilled return; } else { // The lookup method looked up the wrong online services type. checkNoEntry(); } } // Did not handle a success case, need to try the next function. StrongThis->ExecuteNextLookup(Account, StrongPromise.ToSharedRef(), FrameworkInstance, MoveTemp(ConfigInstance), NextRegisteredId); })
180     Завершает вызов без значения
```

<a id="sym-544945"></a>

## UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup::__anon8bcfcb2e0102

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 153 · function

```
UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup::__anon8bcfcb2e0102(UE::Online::FAccountId FoundAccountId)
```

Лямбда AST · строки 153–179

```
152 Захват лямбды — [WeakThis = AsWeak(), Account, WeakPromise = Promise.ToWeakPtr(), FrameworkInstance, ConfigInstance = MoveTemp(ConfigInstance), NextRegisteredId]
154 Объявляет — TSharedPtr<TPromise<FLookupIdAsync>> StrongPromise = WeakPromise.Pin();
155 Если (!StrongPromise)
158   Завершает вызов без значения
161 Объявляет — FCommonAccountManagerPtr StrongThis = WeakThis.Pin();
162 Вызывает check(StrongThis.IsValid())
163 Если (FoundAccountId.IsValid())
165   Если (FoundAccountId.GetOnlineServicesType() == ConfigInstance.OnlineServices)
167     Вызывает StrongThis->HandleAccountIdFound(Account, FoundAccountId, MoveTemp(ConfigInstance), StrongPromise.ToSharedRef())
169     Завершает вызов без значения
171   Иначе
174     Вызывает checkNoEntry()
178 Вызывает StrongThis->ExecuteNextLookup(Account, StrongPromise.ToSharedRef(), FrameworkInstance, MoveTemp(ConfigInstance), NextRegisteredId)
```

<a id="sym-544946"></a>

## UE::OnlineFramework::FCommonAccountManager::HandleAccountIdFound

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 185 · function

```
void UE::OnlineFramework::FCommonAccountManager::HandleAccountIdFound(const FCommonAccountRef & InAccount,UE::Online::FAccountId AccountId,FCommonConfigInstance && ConfigInstance,const TSharedRef<TPromise<FLookupIdAsync>> & LookupPromise)
```

AST · строки 185–190

```
187 Вызывает verify(PendingLookups.Remove(LookupPromise) > 0)
188 Объявляет — FCommonAccountRef Account = AddAccountId(InAccount, AccountId, MoveTemp(ConfigInstance));
189 Вызывает LookupPromise->EmplaceValue(Account, AccountId)
```

<a id="sym-544947"></a>

## UE::OnlineFramework::FCommonAccountManager::AddAccountId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 192 · function

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::AddAccountId(const FCommonAccountRef & InAccount,UE::Online::FAccountId AccountId,FCommonConfigInstance && ConfigInstance)
```

AST · строки 192–209

```
194 Объявляет — FCommonAccountRef Account = InAccount;
195 Объявляет — const bool bRequiresResolution = Accounts.Contains(AccountId);
196 Если (bRequiresResolution)
198   Записывает в Account значение ResolveAccountIdAssociationConflict(Account, AccountId)
200 Иначе
202   Вызывает check(ConfigInstance.OnlineServices == AccountId.GetOnlineServicesType())
203   Вызывает Account->AddAccountId(AccountId, GetCommonAccountIdType(ConfigInstance))
206 Вызывает Accounts.Emplace(AccountId, Account)
207 Вызывает OnCommonAccountIdAdded().Broadcast(Account, AccountId)
208 Возвращает Account
```

<a id="sym-544948"></a>

## UE::OnlineFramework::__anon8bcfcb2e0211::PickBestAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 214 · function

```
FCommonAccountRef UE::OnlineFramework::__anon8bcfcb2e0211::PickBestAccount(const FCommonAccountRef & Account1,const FCommonAccountRef & Account2)
```

AST · строки 214–218

```
217 Возвращает Account2
```

<a id="sym-544949"></a>

## UE::OnlineFramework::FCommonAccountManager::ResolveAccountIdAssociationConflict

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 222 · function

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::ResolveAccountIdAssociationConflict(const FCommonAccountRef & Account,UE::Online::FAccountId ConflictingAccountId)
```

AST · строки 222–249

```
224 Объявляет — FCommonAccountRef ConflictingAccount = Accounts.FindChecked(ConflictingAccountId);
225 Если (ConflictingAccount == Account)
227   Возвращает Account
230 Объявляет — FCommonAccountRef BestAccount = PickBestAccount(Account, ConflictingAccount);
231 Объявляет — const FCommonAccountRef& ReplacedAccount = (BestAccount == Account) ? ConflictingAccount : Account;
232 Вызывает check(!ReplacedAccount->RedirectAccount.IsValid())
233 Вызывает UE_LOGF(LogOnlineFrameworkCommon, Verbose, "ResolveAccountIdAssociationConflict: Account=[%ls] replaced with Account=[%ls]", *ReplacedAccount->ToLogString(), *BestAccount->ToLogString())
234 Записывает в ReplacedAccount->RedirectAccount значение BestAccount
236 Объявляет — TMap<FCommonAccountIdType, UE::Online::FAccountId> AddedAccountIds = ReplacedAccount->AccountIds;
237 Перебор — for (TPair<FCommonAccountIdType, UE::Online::FAccountId>& AccountId : AddedAccountIds)
239   Вызывает BestAccount->AddAccountId(AccountId.Value, AccountId.Key)
241   Вызывает Accounts.Emplace(AccountId.Value, BestAccount)
243 Перебор — for (TPair<FCommonAccountIdType, UE::Online::FAccountId>& AccountId : AddedAccountIds)
245   Вызывает OnCommonAccountIdAdded().Broadcast(BestAccount, AccountId.Value)
247 Вызывает OnCommonAccountDuplicateDetected().Broadcast(BestAccount, ReplacedAccount)
248 Возвращает BestAccount
```

<a id="sym-544950"></a>

## UE::OnlineFramework::FCommonAccountManager::RegisterAccountIdLookup

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 251 · function

```
FCommonAccountLookupAccountIdFnHandle UE::OnlineFramework::FCommonAccountManager::RegisterAccountIdLookup(FStringView Name,FCommonAccountLookupAccountIdFn && InAccountIdFn)
```

AST · строки 251–261

```
253 Вызывает check(InAccountIdFn)
254 Объявляет — int RegisteredId = RegisteredIdCounter++;
255 Вызывает UE_LOGF(LogOnlineFrameworkCommon, VeryVerbose, "Registered AccountIdLookup=[%.*ls] Id=%d", Name.Len(), Name.GetData(), RegisteredId)
256 Объявляет — FRegisteredLookupFunction& RegisteredFunction = AccountIdLookups.Emplace_GetRef();
257 Записывает в RegisteredFunction.Name значение Name
258 Записывает в RegisteredFunction.Function значение MoveTemp(InAccountIdFn)
259 Записывает в RegisteredFunction.RegisteredId значение RegisteredId
260 Возвращает FCommonAccountLookupAccountIdFnHandle(AsShared(), RegisteredId)
```

<a id="sym-544951"></a>

## UE::OnlineFramework::FCommonAccountManager::FailPendingLookups

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 263 · function

```
void UE::OnlineFramework::FCommonAccountManager::FailPendingLookups()
```

AST · строки 263–271

```
265 Объявляет — TMap<TSharedRef<TPromise<FLookupIdAsync>>, FCommonAccountPtr> LocalPendingLookups = MoveTemp(PendingLookups);
266 Вызывает PendingLookups.Reset()
267 Перебор — for (TPair<TSharedRef<TPromise<FLookupIdAsync>>, FCommonAccountPtr>& PendingLookup : LocalPendingLookups)
269   Вызывает PendingLookup.Key->EmplaceValue(PendingLookup.Value.ToSharedRef(), UE::Online::FAccountId{})
```

<a id="sym-544952"></a>

## UE::OnlineFramework::FCommonAccountManager::Unbind

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 273 · function

```
void UE::OnlineFramework::FCommonAccountManager::Unbind(int RegisteredId)
```

AST · строки 273–286

```
275 Объявляет — int32 Index = AccountIdLookups.IndexOfByKey(RegisteredId);
276 Если (Index != INDEX_NONE)
278   Вызывает UE_LOGF(LogOnlineFrameworkCommon, VeryVerbose, "Unregistered AccountIdLookup=[%ls] Id=%d", *AccountIdLookups[Index].Name, RegisteredId)
279   Вызывает AccountIdLookups.RemoveAt(Index)
281 Иначе
284   Вызывает checkNoEntry()
```

<a id="sym-544953"></a>

## UE::OnlineFramework::FCommonAccountManager::Get

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 288 · function

```
FCommonAccountManagerPtr UE::OnlineFramework::FCommonAccountManager::Get(const FCommonConfig & InCommonConfig)
```

AST · строки 288–302

```
290 Объявляет — FOnlineFrameworkCommonModule* Module = FOnlineFrameworkCommonModule::Get();
291 Если (!Module)
293   Возвращает nullptr
296 Возвращает Module->CachedAccountManagers.FindOrAdd(InCommonConfig.GetWorldContextName(), [&InCommonConfig]() { TSharedRef<FCommonAccountManager> AccountManager = MakeShared<FCommonAccountManager>(FPrivateToken{}, InCommonConfig); return AccountManager; })
```

<a id="sym-544954"></a>

## UE::OnlineFramework::FCommonAccountManager::Get::__anon8bcfcb2e0302

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 298 · function

```
UE::OnlineFramework::FCommonAccountManager::Get::__anon8bcfcb2e0302()
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [&InCommonConfig]
299 Объявляет — TSharedRef<FCommonAccountManager> AccountManager = MakeShared<FCommonAccountManager>(FPrivateToken{}, InCommonConfig);
300 Возвращает AccountManager
```

<a id="sym-544955"></a>

## UE::OnlineFramework::FCommonAccountManager::ClearRegistered

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountManager.cpp, строка 304 · function

```
void UE::OnlineFramework::FCommonAccountManager::ClearRegistered(const FCommonConfig & InCommonConfig)
```

AST · строки 304–310

```
306 Если (FOnlineFrameworkCommonModule* const Module = FOnlineFrameworkCommonModule::Get())
308   Вызывает Module->CachedAccountManagers.Clear(InCommonConfig.GetWorldContextName())
```

<a id="sym-544956"></a>

## UE::OnlineFramework::GetCommonAccountIdType

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 18 · function

```
FCommonAccountIdType UE::OnlineFramework::GetCommonAccountIdType(const FCommonConfig & CommonConfig,FName FrameworkInstance)
```

AST · строки 18–25

```
20 Если (TOptional<FCommonConfigInstance> CommonConfigInstance = CommonConfig.GetFrameworkInstanceConfig(FrameworkInstance))
22   Возвращает GetCommonAccountIdType(CommonConfigInstance.GetValue())
24 Возвращает {}
```

<a id="sym-544957"></a>

## UE::OnlineFramework::GetCommonAccountIdType

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 27 · function

```
FCommonAccountIdType UE::OnlineFramework::GetCommonAccountIdType(const FCommonConfigInstance & CommonConfigInstance)
```

AST · строки 27–30

```
29 Возвращает { CommonConfigInstance.OnlineServices, CommonConfigInstance.OnlineServicesInstanceConfigName }
```

<a id="sym-544958"></a>

## UE::OnlineFramework::GetAccountV2FromV1

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 32 · function

```
UE::Online::FAccountId UE::OnlineFramework::GetAccountV2FromV1(const FCommonConfig & CommonConfig,const FUniqueNetIdPtr & InId,FName FrameworkInstance)
```

AST · строки 32–51

```
34 Объявляет — UE::Online::FAccountId AccountId;
36 Если (InId.IsValid())
38   Если (UE::Online::IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(FrameworkInstance))
40     Если (OnlineServices->GetServicesProvider() == UE::Online::EOnlineServices::Null && InId->GetType() == FName("Null"))
42       Записывает в AccountId значение UE::Online::FOnlineAccountIdRegistryNull::Get().FindOrAddAccountId(InId->ToString())
44     Иначе
44       Если (UE::Online::FAuthOSSAdapterPtr AuthAdapter = OnlineServices->GetInterface<UE::Online::FAuthOSSAdapter>())
46         Записывает в AccountId значение AuthAdapter->GetAccountId(InId.ToSharedRef())
50 Возвращает AccountId
```

<a id="sym-544959"></a>

## UE::OnlineFramework::GetCommonAccountFromV1

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 53 · function

```
FCommonAccountPtr UE::OnlineFramework::GetCommonAccountFromV1(const FCommonConfig & CommonConfig,const FUniqueNetIdPtr & InId,FName FrameworkInstance)
```

AST · строки 53–63

```
55 Если (UE::Online::FAccountId AccountId = GetAccountV2FromV1(CommonConfig, InId, FrameworkInstance))
57   Если (FCommonAccountManagerPtr CommonAccountManager = FCommonAccountManager::Get(CommonConfig))
59     Возвращает CommonAccountManager->GetAccount(AccountId, FrameworkInstance)
62 Возвращает nullptr
```

<a id="sym-544960"></a>

## UE::OnlineFramework::GetCommonAccountFromV2

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 65 · function

```
FCommonAccountPtr UE::OnlineFramework::GetCommonAccountFromV2(const FCommonConfig & CommonConfig,const UE::Online::FAccountId & InAccountId,FName FrameworkInstance)
```

AST · строки 65–75

```
67 Если (InAccountId.IsValid())
69   Если (TSharedPtr<FCommonAccountManager> CommonAccountManager = FCommonAccountManager::Get(CommonConfig))
71     Возвращает CommonAccountManager->GetAccount(InAccountId, FrameworkInstance)
74 Возвращает nullptr
```

<a id="sym-544961"></a>

## UE::OnlineFramework::GetV1FromCommonAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 77 · function

```
FUniqueNetIdPtr UE::OnlineFramework::GetV1FromCommonAccount(const FCommonAccountRef & CommonAccount,FName FrameworkInstance)
```

AST · строки 77–104

```
79 Объявляет — FUniqueNetIdPtr AccountIdV1;
80 Если (UE::Online::FAccountId AccountIdV2 = CommonAccount->GetId(FrameworkInstance))
82   Если (UE::Online::IOnlineServicesPtr OnlineServices = CommonAccount->GetCommonConfig().GetServices(FrameworkInstance))
85     Если (OnlineServices->GetServicesProvider() == UE::Online::EOnlineServices::Null)
87       Если (IOnlineSubsystem* NullSubsystem = IOnlineSubsystem::Get(NULL_SUBSYSTEM))
89         Если (IOnlineIdentityPtr Identity = NullSubsystem->GetIdentityInterface())
91           Объявляет — const FString& NullAccountIdString = UE::Online::FOnlineAccountIdRegistryNull::Get().ToString(AccountIdV2);
92           Записывает в AccountIdV1 значение Identity->CreateUniquePlayerId(NullAccountIdString)
96     Иначе
96       Если (UE::Online::FAuthOSSAdapterPtr AuthAdapter = OnlineServices->GetInterface<UE::Online::FAuthOSSAdapter>())
98         Записывает в AccountIdV1 значение AuthAdapter->GetUniqueNetId(AccountIdV2)
103 Возвращает AccountIdV1
```

<a id="sym-544962"></a>

## UE::OnlineFramework::GetFirstFrameworkInstanceName

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonAccountUtils.cpp, строка 106 · function

```
FName UE::OnlineFramework::GetFirstFrameworkInstanceName(const FUniqueNetIdWrapper & InId)
```

AST · строки 106–135

```
112 Объявляет — FName FrameworkInstance;
113 Если (InId.IsValid())
115   Если (InId.IsV1())
118     Записывает в FrameworkInstance значение InId.GetV1Unsafe()->GetType()
120   Иначе
120     Если (FOnlineFrameworkCommonModule* CommonModule = FOnlineFrameworkCommonModule::Get())
122       Объявляет — UE::Online::EOnlineServices Services = InId.GetV2Unsafe().GetOnlineServicesType();
123       Перебор — for (const TPair<TPair<FName, ECommonConfigContextType>, FCommonConfigInstance>& Config : CommonModule->GetConfig().FrameworkConfigs)
125         Объявляет — const FCommonConfigInstance& ConfigInstance = Config.Value;
126         Если (ConfigInstance.OnlineServices == Services)
128           Записывает в FrameworkInstance значение Config.Key.Key
129           Выходит из ближайшего цикла или switch — break;
134 Возвращает FrameworkInstance
```

<a id="sym-544963"></a>

## UE::OnlineFramework::LexToString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 16 · function

```
const TCHAR * UE::OnlineFramework::LexToString(const ECommonConfigContextType Value)
```

AST · строки 16–26

```
18 Выбор ветви — switch (Value)
20   Ветка default
20     Операция — [[fallthrough]];
21   Ветка ECommonConfigContextType::Default
21     Возвращает TEXT("Default")
22   Ветка ECommonConfigContextType::Client
22     Возвращает TEXT("Client")
23   Ветка ECommonConfigContextType::Server
23     Возвращает TEXT("Server")
24   Ветка ECommonConfigContextType::Editor
24     Возвращает TEXT("Editor")
```

<a id="sym-544964"></a>

## UE::OnlineFramework::LexTryParseString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 28 · function

```
bool UE::OnlineFramework::LexTryParseString(ECommonConfigContextType & OutValue,FStringView StringView)
```

AST · строки 28–51

```
30 Если (StringView == TEXT("Default"))
32   Записывает в OutValue значение ECommonConfigContextType::Default
34 Иначе
34   Если (StringView == TEXT("Client"))
36     Записывает в OutValue значение ECommonConfigContextType::Client
38   Иначе
38     Если (StringView == TEXT("Server"))
40       Записывает в OutValue значение ECommonConfigContextType::Server
42     Иначе
42       Если (StringView == TEXT("Editor"))
44         Записывает в OutValue значение ECommonConfigContextType::Editor
46       Иначе
48         Возвращает false
50 Возвращает true
```

<a id="sym-544965"></a>

## UE::OnlineFramework::LexFromString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 53 · function

```
void UE::OnlineFramework::LexFromString(ECommonConfigContextType & OutValue,FStringView StringView)
```

AST · строки 53–59

```
55 Если (!ensureAlwaysMsgf(LexTryParseString(OutValue, StringView), TEXT("Unable to parse ECommonConfigContextType value: %.*s"), StringView.Len(), StringView.GetData()))
57   Записывает в OutValue значение ECommonConfigContextType::Default
```

<a id="sym-544966"></a>

## UE::OnlineFramework::FCommonConfig::FCommonConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 61 · function

```
UE::OnlineFramework::FCommonConfig::FCommonConfig(const UObject * ContextObject)
```

AST · строки 61–121

```
65 Если (IsRunningDedicatedServer())
67   Записывает в ContextType значение ECommonConfigContextType::Server
68   Завершает вызов без значения
71 Если (IsRunningGame())
73   Записывает в ContextType значение ECommonConfigContextType::Client
74   Завершает вызов без значения
77 Ветка препроцессора — #if WITH_EDITOR
78   Если (ContextObject)
80     Если (const UWorld* const World = ContextObject->GetWorld())
82       Если (World->IsPlayInEditor())
84         Объявляет — const FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
85         Если (WorldContext)
87           Записывает в WorldContextName значение WorldContext->ContextHandle
88           Записывает в ContextType значение WorldContext->RunAsDedicated ? ECommonConfigContextType::Server : ECommonConfigContextType::Client
90         Иначе
93           Вызывает UE_LOGF(LogOnlineFrameworkCommon, Warning, "[FCommonFrameworkContext] PIE world without a world context")
94           Записывает в ContextType значение ECommonConfigContextType::Editor
97       Иначе
100         Записывает в ContextType значение ECommonConfigContextType::Editor
103     Иначе
108       Вызывает UE_LOGF(LogOnlineFrameworkCommon, Warning, "[FCommonFrameworkContext] Editor context without a world")
109       Записывает в ContextType значение ECommonConfigContextType::Editor
112   Иначе
115     Записывает в ContextType значение ECommonConfigContextType::Editor
117   Ветка препроцессора — #else
119     Записывает в ContextType значение ECommonConfigContextType::Default
```

<a id="sym-544967"></a>

## UE::OnlineFramework::FCommonConfig::GetFrameworkInstanceConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 123 · function

```
TOptional<FCommonConfigInstance> UE::OnlineFramework::FCommonConfig::GetFrameworkInstanceConfig(FName FrameworkInstance) const
```

AST · строки 123–130

```
125 Если (const FCommonConfigInstance* Found = FindFrameworkInstanceConfig(FrameworkInstance))
127   Возвращает { *Found }
129 Возвращает {}
```

<a id="sym-544968"></a>

## UE::OnlineFramework::FCommonConfig::FindFrameworkInstanceConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 132 · function

```
const FCommonConfigInstance * UE::OnlineFramework::FCommonConfig::FindFrameworkInstanceConfig(FName FrameworkInstance) const
```

AST · строки 132–153

```
134 Если (FOnlineFrameworkCommonModule* CommonModule = FOnlineFrameworkCommonModule::Get())
136   Объявляет — const FOnlineFrameworkCommonConfig& ModuleConfig = CommonModule->GetConfig();
139   Если (ContextType != ECommonConfigContextType::Default)
141     Если (const FCommonConfigInstance* const FoundConfigInstance = ModuleConfig.FrameworkConfigs.Find({ FrameworkInstance, ContextType }))
143       Возвращает FoundConfigInstance
147   Если (const FCommonConfigInstance* const FoundConfigInstance = ModuleConfig.FrameworkConfigs.Find({ FrameworkInstance, ECommonConfigContextType::Default }))
149     Возвращает FoundConfigInstance
152 Возвращает nullptr
```

<a id="sym-544969"></a>

## UE::OnlineFramework::FCommonConfig::GetServices

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonConfig.cpp, строка 155 · function

```
TSharedPtr<UE::Online::IOnlineServices> UE::OnlineFramework::FCommonConfig::GetServices(FName FrameworkInstance) const
```

AST · строки 155–164

```
157 Объявляет — using namespace UE::Online;
158 Объявляет — TSharedPtr<IOnlineServices> OnlineServices;
159 Если (const FCommonConfigInstance* FrameworkInstanceConfig = FindFrameworkInstanceConfig(FrameworkInstance))
161   Записывает в OnlineServices значение UE::Online::GetServices(FrameworkInstanceConfig->OnlineServices, WorldContextName, FrameworkInstanceConfig->OnlineServicesInstanceConfigName)
163 Возвращает OnlineServices
```

<a id="sym-544970"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineFrameworkCommon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-544971"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::~FOnlineFrameworkCommonModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 17 · prototype

```
UE::OnlineFramework::FOnlineFrameworkCommonModule::~FOnlineFrameworkCommonModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544972"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::Get

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 19 · function

```
FOnlineFrameworkCommonModule * UE::OnlineFramework::FOnlineFrameworkCommonModule::Get()
```

AST · строки 19–24

```
21 Объявляет — FOnlineFrameworkCommonModule* Module = FModuleManager::GetModulePtr<FOnlineFrameworkCommonModule>("OnlineFrameworkCommon");
22 Вызывает UE_CLOGF(!Module, LogOnlineFrameworkCommon, Error, "%s Module not loaded.", __FUNCTION__)
23 Возвращает Module
```

<a id="sym-544973"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::StartupModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 26 · function

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::StartupModule()
```

AST · строки 26–30

```
28 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FOnlineFrameworkCommonModule::OnConfigSectionsChanged)
29 Вызывает UpdateFromConfig()
```

<a id="sym-544974"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::ShutdownModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 32 · function

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::ShutdownModule()
```

AST · строки 32–35

```
34 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
```

<a id="sym-544975"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::OnConfigSectionsChanged

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 37 · function

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 37–43

```
39 Если (IniFilename == GGameIni && SectionNames.Contains(OnlineFrameworkCommonConfigIniSectionName))
41   Вызывает UpdateFromConfig()
```

<a id="sym-544976"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::UpdateFromConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 45 · function

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::UpdateFromConfig()
```

AST · строки 45–88

```
47 Объявляет — using namespace UE::Online;
48 Записывает в Config значение {}
50 Объявляет — TArray<FString> ConfigStrings;
51 Вызывает GConfig->GetArray(OnlineFrameworkCommonConfigIniSectionName, TEXT("Instances"), ConfigStrings, GGameIni)
52 Перебор — for (FString& ConfigString : ConfigStrings)
56   Вызывает ConfigString.TrimStartAndEndInline()
57   Если (ConfigString.Len() >= 2 && ConfigString[0] == '(' && ConfigString[ConfigString.Len() - 1] == ')')
59     Вызывает ConfigString.MidInline(1, ConfigString.Len() - 2)
63   Объявляет — FName InstanceName;
64   Объявляет — FString OnlineServicesString;
65   Если (FParse::Value(*ConfigString, TEXT("Name="), InstanceName) && ensureAlways(!InstanceName.IsNone()) && FParse::Value(*ConfigString, TEXT("OnlineServices="), OnlineServicesString))
68     Объявляет — FCommonConfigInstance FrameworkConfig;
69     Вызывает LexFromString(FrameworkConfig.OnlineServices, *OnlineServicesString)
70     Если (FrameworkConfig.OnlineServices == EOnlineServices::None)
72       Вызывает ensureMsgf(OnlineServicesString == LexToString(EOnlineServices::None), TEXT("%hs Invalid type [%s]"), __FUNCTION__, *OnlineServicesString)
73       Переходит к следующей итерации — continue;
75     Вызывает FParse::Value(*ConfigString, TEXT("ConfigInstance="), FrameworkConfig.OnlineServicesInstanceConfigName)
76     Объявляет — FString TypeStr;
77     Если (FParse::Value(*ConfigString, TEXT("Type="), TypeStr))
79       Вызывает LexFromString(FrameworkConfig.Type, *TypeStr)
81     Вызывает Config.FrameworkConfigs.Emplace({ InstanceName, FrameworkConfig.Type }, MoveTemp(FrameworkConfig))
83   Иначе
85     Вызывает UE_LOGF(LogOnlineFrameworkCommon, Warning, "%s Failed to parse line [%ls]", __FUNCTION__, *ConfigString)
```

<a id="sym-544977"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(UE::OnlineFramework::FOnlineFrameworkCommonModule,OnlineFrameworkCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-544978"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineFrameworkCommon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-544979"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::~FOnlineFrameworkCommonModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 30 · prototype

```
UE::OnlineFramework::FOnlineFrameworkCommonModule::~FOnlineFrameworkCommonModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544971)

<a id="sym-544980"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::Get

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 32 · prototype

```
FOnlineFrameworkCommonModule * UE::OnlineFramework::FOnlineFrameworkCommonModule::Get()
```

[Разбор связанной реализации](symbols-0545.md#sym-544972)

<a id="sym-544981"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::GetConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 33 · function

```
const FOnlineFrameworkCommonConfig & UE::OnlineFramework::FOnlineFrameworkCommonModule::GetConfig() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Config
```

<a id="sym-544982"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::StartupModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 38 · prototype

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::StartupModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544973)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-544983"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::ShutdownModule

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 39 · prototype

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0545.md#sym-544974)

<a id="sym-544984"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::OnConfigSectionsChanged

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 42 · prototype

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-0545.md#sym-544975)

<a id="sym-544985"></a>

## UE::OnlineFramework::FOnlineFrameworkCommonModule::UpdateFromConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Private/OnlineFramework/CommonModule.h, строка 43 · prototype

```
void UE::OnlineFramework::FOnlineFrameworkCommonModule::UpdateFromConfig()
```

[Разбор связанной реализации](symbols-0545.md#sym-544976)

<a id="sym-544986"></a>

## UE::OnlineFramework::FCommonAccount::GetId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 30 · prototype

```
UE::Online::FAccountId UE::OnlineFramework::FCommonAccount::GetId(FName FrameworkInstance) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544927)

Комментарий исходника

```
Get the cached id for a framework instance
@see GetIdAsync
@see FCommonConfig
@param FrameworkInstance the type of account id to retrieve
@return the cached account id, or a default constructed id if there is no cached id
```

<a id="sym-544987"></a>

## UE::OnlineFramework::FCommonAccount::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 39 · prototype

```
UE::OnlineFramework::FCommonAccount::DECLARE_DELEGATE_TwoParams(FOnGetIdAsyncComplete,const FCommonAccountRef &,UE::Online::FAccountId)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetIdAsyncComplete,const FCommonAccountRef &,UE::Online::FAccountId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-544988"></a>

## UE::OnlineFramework::FCommonAccount::GetIdAsync

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 48 · prototype

```
void UE::OnlineFramework::FCommonAccount::GetIdAsync(FName FrameworkInstance,FOnGetIdAsyncComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0545.md#sym-544928)

Комментарий исходника

```
Lookup an account id for this account. This will prefer any cached values, then call all registered lookup methods for the registered ids.
@see GetId
@see FCommonConfig
@param FrameworkInstance the type of account id to retrieve
@param OnComplete completion delegate to call on complete
```

<a id="sym-544989"></a>

## UE::OnlineFramework::FCommonAccount::AddId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 56 · prototype

```
bool UE::OnlineFramework::FCommonAccount::AddId(FName FrameworkInstance,UE::Online::FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544930)

Комментарий исходника

```
Add an account id for this account. If the id already exists for the framework instance, or if the manager or framework instance not valid, no changes are made and this returns false.
@param FrameworkInstance the type of account id to add
@param AccountId the account ID to add
@return whether the account id was added
```

<a id="sym-544990"></a>

## UE::OnlineFramework::FCommonAccount::Equals

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 64 · prototype

```
bool UE::OnlineFramework::FCommonAccount::Equals(const FCommonAccount & OtherAccount) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544931)

Комментарий исходника

```
Check if the target account equals this one. Generally, there should only be one common account associated with an account id, but 
after GetIdAsync we may merge them and systems may have lingering references to the replaced common account
@param OtherAccount the account to test
@return true if they are the same, false if not
```

<a id="sym-544991"></a>

## UE::OnlineFramework::operator ==

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 65 · function

```
bool UE::OnlineFramework::operator ==(const FCommonAccount & Lhs,const FCommonAccount & Rhs)
```

Возвращает результат Lhs.Equals с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Lhs.Equals(Rhs)
```

<a id="sym-544992"></a>

## UE::OnlineFramework::FCommonAccount::ToLogString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 74 · prototype

```
FString UE::OnlineFramework::FCommonAccount::ToLogString() const
```

[Разбор связанной реализации](symbols-0545.md#sym-544933)

Комментарий исходника

```
Get a loggable version of this account
@return a loggable version of this account
```

<a id="sym-544993"></a>

## UE::OnlineFramework::ToLogString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 76 · function

```
FString UE::OnlineFramework::ToLogString(const FCommonAccount & InCommonAccount)
```

Возвращает результат InCommonAccount.ToLogString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает InCommonAccount.ToLogString()
```

<a id="sym-544994"></a>

## UE::OnlineFramework::GetTypeHash

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 80 · function

```
uint32 UE::OnlineFramework::GetTypeHash(const FCommonAccount & InCommonAccount)
```

AST · строки 80–83

```
82 Возвращает ::GetTypeHash(&InCommonAccount)
```

<a id="sym-544995"></a>

## UE::OnlineFramework::FCommonAccount::GetCommonConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 85 · function

```
const FCommonConfig & UE::OnlineFramework::FCommonAccount::GetCommonConfig()
```

Границы Ctags · строки 85–88

```
87 Возвращает CommonConfig
```

<a id="sym-544996"></a>

## UE::OnlineFramework::FCommonAccount::AddAccountId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 92 · prototype

```
void UE::OnlineFramework::FCommonAccount::AddAccountId(UE::Online::FAccountId AccountId,const FCommonAccountIdType & AccountIdType)
```

[Разбор связанной реализации](symbols-0545.md#sym-544932)

<a id="sym-544997"></a>

## UE::OnlineFramework::FCommonAccount::FPrivateToken::FPrivateToken

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 104 · prototype

```
UE::OnlineFramework::FCommonAccount::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-544998"></a>

## UE::OnlineFramework::FCommonAccount::FCommonAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccount.h, строка 106 · prototype

```
UE::OnlineFramework::FCommonAccount::FCommonAccount(FPrivateToken,const FCommonAccountManagerRef & Inmanager,const FCommonConfig & InCommonConfig)
```

[Разбор связанной реализации](symbols-0545.md#sym-544926)

<a id="sym-544999"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 26 · function

```
UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-545000"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 27 · function

```
UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle(FCommonAccountLookupAccountIdFnHandle && InHandle)
```

AST · строки 27–27

```
27 Вызывает Reassign(MoveTemp(InHandle))
```

