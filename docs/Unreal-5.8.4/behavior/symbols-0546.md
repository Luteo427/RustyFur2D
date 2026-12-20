# Записи 545001–546000

[По модулям](README.md) · [Предыдущий том](symbols-0545.md) · [Следующий том](symbols-0547.md)

<a id="sym-545001"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::operator =

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 28 · function

```
FCommonAccountLookupAccountIdFnHandle & UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::operator =(FCommonAccountLookupAccountIdFnHandle && InHandle)
```

Границы Ctags · строки 28–28

```
28 Вызывает Reassign(MoveTemp(InHandle))
28 Возвращает *this
```

<a id="sym-545002"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::~FCommonAccountLookupAccountIdFnHandle

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 29 · function

```
UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::~FCommonAccountLookupAccountIdFnHandle()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Unbind()
```

<a id="sym-545003"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Unbind

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 31 · prototype

```
void UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Unbind()
```

[Разбор связанной реализации](symbols-0545.md#sym-544936)

<a id="sym-545004"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Reassign

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 33 · prototype

```
void UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::Reassign(FCommonAccountLookupAccountIdFnHandle && InHandle)
```

[Разбор связанной реализации](symbols-0545.md#sym-544937)

<a id="sym-545005"></a>

## UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 35 · prototype

```
UE::OnlineFramework::FCommonAccountLookupAccountIdFnHandle::FCommonAccountLookupAccountIdFnHandle(FCommonAccountManagerRef InManager,int InRegisteredId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544935)

<a id="sym-545006"></a>

## UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 45 · prototype

```
UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCommonAccountCreated,const FCommonAccountRef &)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommonAccountCreated,const FCommonAccountRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-545007"></a>

## UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 51 · prototype

```
UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCommonAccountIdAdded,const FCommonAccountRef &,UE::Online::FAccountId)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommonAccountIdAdded,const FCommonAccountRef &,UE::Online::FAccountId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-545008"></a>

## UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 59 · prototype

```
UE::OnlineFramework::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCommonAccountDuplicateDetected,const FCommonAccountRef &,const FCommonAccountRef &)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommonAccountDuplicateDetected,const FCommonAccountRef &,const FCommonAccountRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-545009"></a>

## UE::OnlineFramework::FCommonAccountManager::UE_NONCOPYABLE

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 67 · prototype

```
UE::OnlineFramework::FCommonAccountManager::UE_NONCOPYABLE(FCommonAccountManager)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-545010"></a>

## UE::OnlineFramework::FCommonAccountManager::~FCommonAccountManager

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 69 · prototype

```
UE::OnlineFramework::FCommonAccountManager::~FCommonAccountManager()
```

[Разбор связанной реализации](symbols-0545.md#sym-544939)

<a id="sym-545011"></a>

## UE::OnlineFramework::FCommonAccountManager::Get

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 76 · prototype

```
FCommonAccountManagerPtr UE::OnlineFramework::FCommonAccountManager::Get(const FCommonConfig & InCommonConfig)
```

[Разбор связанной реализации](symbols-0545.md#sym-544953)

Комментарий исходника

```
Get the account manager for a context
@param InContext the context to get the account manager for.
@return the common account manager for the context
```

<a id="sym-545012"></a>

## UE::OnlineFramework::FCommonAccountManager::ClearRegistered

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 82 · prototype

```
void UE::OnlineFramework::FCommonAccountManager::ClearRegistered(const FCommonConfig & InCommonConfig)
```

[Разбор связанной реализации](symbols-0545.md#sym-544955)

Комментарий исходника

```
Clear the account manager for a context. Expected to only be used in strictly controlled scenarios, such as automated tests.
@param InContext the context to clear the account manager for.
```

<a id="sym-545013"></a>

## UE::OnlineFramework::FCommonAccountManager::GetAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 90 · prototype

```
FCommonAccountPtr UE::OnlineFramework::FCommonAccountManager::GetAccount(UE::Online::FAccountId AccountId,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544940)

Комментарий исходника

```
Get an existing or create a new account given an account id and FrameworkInstance
@param AccountId the account id for the account
@param FrameworkInstance the framework instance that defines the account id's type
@return the common account for the id. Will return nullptr only if AccountId is invalid.
```

<a id="sym-545014"></a>

## UE::OnlineFramework::FCommonAccountManager::RegisterAccountIdLookup

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 96 · prototype

```
FCommonAccountLookupAccountIdFnHandle UE::OnlineFramework::FCommonAccountManager::RegisterAccountIdLookup(FStringView Name,FCommonAccountLookupAccountIdFn && InAccountIdFn)
```

[Разбор связанной реализации](symbols-0545.md#sym-544950)

Комментарий исходника

```
Register a function to perform lookups
@param Name the name of the function for debugging
```

<a id="sym-545015"></a>

## UE::OnlineFramework::FCommonAccountManager::OnCommonAccountCreated

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 98 · function

```
FOnCommonAccountCreated & UE::OnlineFramework::FCommonAccountManager::OnCommonAccountCreated()
```

Границы Ctags · строки 98–98

```
98 Возвращает OnCommonAccountCreatedEvent
```

<a id="sym-545016"></a>

## UE::OnlineFramework::FCommonAccountManager::OnCommonAccountIdAdded

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 99 · function

```
FOnCommonAccountIdAdded & UE::OnlineFramework::FCommonAccountManager::OnCommonAccountIdAdded()
```

Границы Ctags · строки 99–99

```
99 Возвращает OnCommonAccountIdAddedEvent
```

<a id="sym-545017"></a>

## UE::OnlineFramework::FCommonAccountManager::OnCommonAccountDuplicateDetected

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 100 · function

```
FOnCommonAccountDuplicateDetected & UE::OnlineFramework::FCommonAccountManager::OnCommonAccountDuplicateDetected()
```

Границы Ctags · строки 100–100

```
100 Возвращает OnCommonAccountDuplicateDetectedEvent
```

<a id="sym-545018"></a>

## UE::OnlineFramework::FCommonAccountManager::CreateNewAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 105 · prototype

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::CreateNewAccount(UE::Online::FAccountId AccountId,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544941)

Комментарий исходника

```
Create a new account
```

<a id="sym-545019"></a>

## UE::OnlineFramework::FCommonAccountManager::FindExistingAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 107 · prototype

```
FCommonAccountPtr UE::OnlineFramework::FCommonAccountManager::FindExistingAccount(UE::Online::FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544942)

Комментарий исходника

```
Find an existing account
```

<a id="sym-545020"></a>

## UE::OnlineFramework::FCommonAccountManager::LookupIdAsync

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 110 · prototype

```
TFuture<FLookupIdAsync> UE::OnlineFramework::FCommonAccountManager::LookupIdAsync(const FCommonAccountRef & InAccount,FName FrameworkInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-545021"></a>

## UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 112 · prototype

```
void UE::OnlineFramework::FCommonAccountManager::ExecuteNextLookup(const FCommonAccountRef & InAccount,TSharedRef<TPromise<FLookupIdAsync>> Promise,FName FrameworkInstance,FCommonConfigInstance && ConfigInstance,int LastRegisteredId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544944)

Комментарий исходника

```
Continue a lookup on the next registered function
```

<a id="sym-545022"></a>

## UE::OnlineFramework::FCommonAccountManager::HandleAccountIdFound

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 114 · prototype

```
void UE::OnlineFramework::FCommonAccountManager::HandleAccountIdFound(const FCommonAccountRef & Account,UE::Online::FAccountId AccountId,FCommonConfigInstance && ConfigInstance,const TSharedRef<TPromise<FLookupIdAsync>> & LookupPromise)
```

[Разбор связанной реализации](symbols-0545.md#sym-544946)

Комментарий исходника

```
Handle an async lookup completing
```

<a id="sym-545023"></a>

## UE::OnlineFramework::FCommonAccountManager::AddAccountId

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 116 · prototype

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::AddAccountId(const FCommonAccountRef & Account,UE::Online::FAccountId AccountId,FCommonConfigInstance && ConfigInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544947)

Комментарий исходника

```
Add a new account ID
```

<a id="sym-545024"></a>

## UE::OnlineFramework::FCommonAccountManager::ResolveAccountIdAssociationConflict

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 118 · prototype

```
FCommonAccountRef UE::OnlineFramework::FCommonAccountManager::ResolveAccountIdAssociationConflict(const FCommonAccountRef & Account,UE::Online::FAccountId ConflictingAccountId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544949)

Комментарий исходника

```
Resolve an account id association conflict where we find out two common accounts are actually the same account after discovering a linked account
```

<a id="sym-545025"></a>

## UE::OnlineFramework::FCommonAccountManager::Unbind

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 121 · prototype

```
void UE::OnlineFramework::FCommonAccountManager::Unbind(int RegisteredId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544952)

Комментарий исходника

```
Unbind a registered function
```

<a id="sym-545026"></a>

## UE::OnlineFramework::FCommonAccountManager::FailPendingLookups

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 123 · prototype

```
void UE::OnlineFramework::FCommonAccountManager::FailPendingLookups()
```

[Разбор связанной реализации](symbols-0545.md#sym-544951)

Комментарий исходника

```
Complete all pending lookups. Called on destruction to ensure we have no unfulfilled promises.
```

<a id="sym-545027"></a>

## UE::OnlineFramework::FCommonAccountManager::operator ==

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 135 · function

```
bool UE::OnlineFramework::FCommonAccountManager::operator ==(const FRegisteredLookupFunction & This,int InRegisteredId)
```

Результат определяет оператор == для левого операнда This.RegisteredId и правого операнда InRegisteredId.

AST · строки 135–135

```
135 Возвращает This.RegisteredId == InRegisteredId
```

<a id="sym-545028"></a>

## UE::OnlineFramework::FCommonAccountManager::FPrivateToken::FPrivateToken

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 149 · prototype

```
UE::OnlineFramework::FCommonAccountManager::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545029"></a>

## UE::OnlineFramework::FCommonAccountManager::FCommonAccountManager

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountManager.h, строка 152 · prototype

```
UE::OnlineFramework::FCommonAccountManager::FCommonAccountManager(FPrivateToken,const FCommonConfig & InCommonConfig)
```

[Разбор связанной реализации](symbols-0545.md#sym-544938)

Комментарий исходника

```
Constructor: Do not construct directly. Use Create instead.
```

<a id="sym-545030"></a>

## UE::OnlineFramework::GetCommonAccountIdType

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 21 · prototype

```
FCommonAccountIdType UE::OnlineFramework::GetCommonAccountIdType(const FCommonConfig & CommonConfig,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544956)

<a id="sym-545031"></a>

## UE::OnlineFramework::GetCommonAccountIdType

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 22 · prototype

```
FCommonAccountIdType UE::OnlineFramework::GetCommonAccountIdType(const FCommonConfigInstance & CommonConfigInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544957)

<a id="sym-545032"></a>

## UE::OnlineFramework::GetAccountV2FromV1

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 23 · prototype

```
UE::Online::FAccountId UE::OnlineFramework::GetAccountV2FromV1(const FCommonConfig & CommonConfig,const FUniqueNetIdPtr & InId,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544958)

<a id="sym-545033"></a>

## UE::OnlineFramework::GetCommonAccountFromV1

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 24 · prototype

```
FCommonAccountPtr UE::OnlineFramework::GetCommonAccountFromV1(const FCommonConfig & CommonConfig,const FUniqueNetIdPtr & InId,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544959)

<a id="sym-545034"></a>

## UE::OnlineFramework::GetCommonAccountFromV2

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 25 · prototype

```
FCommonAccountPtr UE::OnlineFramework::GetCommonAccountFromV2(const FCommonConfig & CommonConfig,const UE::Online::FAccountId & InAccountId,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544960)

<a id="sym-545035"></a>

## UE::OnlineFramework::GetV1FromCommonAccount

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 26 · prototype

```
FUniqueNetIdPtr UE::OnlineFramework::GetV1FromCommonAccount(const FCommonAccountRef & CommonAccount,FName FrameworkInstance)
```

[Разбор связанной реализации](symbols-0545.md#sym-544961)

<a id="sym-545036"></a>

## UE::OnlineFramework::GetFirstFrameworkInstanceName

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonAccountUtils.h, строка 36 · prototype

```
FName UE::OnlineFramework::GetFirstFrameworkInstanceName(const FUniqueNetIdWrapper & InId)
```

[Разбор связанной реализации](symbols-0545.md#sym-544962)

Комментарий исходника

```
Get the first framework instance that matches the input account id.
Unsafe if the account id's type could have multiple, incompatible online services instances associated with it. Otherwise, generally safe.
For V1 net ids, requires a common config entry with Name=OnlineSubsystemName
Prefer having your system know by config or other inputs what the framework instance is.
Intended to be a utility while converting existing systems over to using newer online frameworks.
@param InId the account id to get the framework instance name for
@return the first framework instance that matches the input's type, or NAME_None if none is found.
```

<a id="sym-545037"></a>

## UE::OnlineFramework::LexToString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 28 · prototype

```
const TCHAR * UE::OnlineFramework::LexToString(const ECommonConfigContextType Value)
```

[Разбор связанной реализации](symbols-0545.md#sym-544963)

<a id="sym-545038"></a>

## UE::OnlineFramework::LexTryParseString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 29 · prototype

```
bool UE::OnlineFramework::LexTryParseString(ECommonConfigContextType & OutValue,FStringView StringView)
```

[Разбор связанной реализации](symbols-0545.md#sym-544964)

<a id="sym-545039"></a>

## UE::OnlineFramework::LexFromString

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 30 · prototype

```
void UE::OnlineFramework::LexFromString(ECommonConfigContextType & OutValue,FStringView StringView)
```

[Разбор связанной реализации](symbols-0545.md#sym-544965)

<a id="sym-545040"></a>

## UE::OnlineFramework::FCommonConfig::FCommonConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 46 · function

```
UE::OnlineFramework::FCommonConfig::FCommonConfig(FName InWorldContextName,ECommonConfigContextType InContextType)
```

AST · строки 46–50

```
47 Инициализирует — : WorldContextName(InWorldContextName) , ContextType(InContextType)
49 Пустое тело функции.
```

<a id="sym-545041"></a>

## UE::OnlineFramework::FCommonConfig::FCommonConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 52 · prototype

```
UE::OnlineFramework::FCommonConfig::FCommonConfig(const UObject * ContextObject)
```

[Разбор связанной реализации](symbols-0545.md#sym-544966)

Комментарий исходника

```
Constructor to determine the context from a UObject. Intentionally implicit.
```

<a id="sym-545042"></a>

## UE::OnlineFramework::FCommonConfig::FCommonConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 54 · prototype

```
UE::OnlineFramework::FCommonConfig::FCommonConfig()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-545043"></a>

## UE::OnlineFramework::FCommonConfig::GetFrameworkInstanceConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 61 · prototype

```
TOptional<FCommonConfigInstance> UE::OnlineFramework::FCommonConfig::GetFrameworkInstanceConfig(FName FrameworkInstance) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544967)

Комментарий исходника

```
Get the config for a framework instance
@param FrameworkInstance the framework instance name
@return the config, or an unset optional if the config is not present.
```

<a id="sym-545044"></a>

## UE::OnlineFramework::FCommonConfig::GetServices

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 68 · prototype

```
TSharedPtr<UE::Online::IOnlineServices> UE::OnlineFramework::FCommonConfig::GetServices(FName FrameworkInstance) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544969)

Комментарий исходника

```
Get the online services configured for a framework instance
@param FrameworkInstance the framework instance name
@return the online services. May be null if the framework instance is not configured, or if the online services is unavailable
```

<a id="sym-545045"></a>

## UE::OnlineFramework::FCommonConfig::GetWorldContextName

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 74 · function

```
FName UE::OnlineFramework::FCommonConfig::GetWorldContextName() const
```

AST · строки 74–77

```
76 Возвращает WorldContextName
```

<a id="sym-545046"></a>

## UE::OnlineFramework::FCommonConfig::GetContextType

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 83 · function

```
ECommonConfigContextType UE::OnlineFramework::FCommonConfig::GetContextType() const
```

AST · строки 83–86

```
85 Возвращает ContextType
```

<a id="sym-545047"></a>

## UE::OnlineFramework::FCommonConfig::FindFrameworkInstanceConfig

Plugins/Online/OnlineFrameworkCommon/Source/OnlineFrameworkCommon/Public/OnlineFramework/CommonConfig.h, строка 89 · prototype

```
const FCommonConfigInstance * UE::OnlineFramework::FCommonConfig::FindFrameworkInstanceConfig(FName FrameworkInstance) const
```

[Разбор связанной реализации](symbols-0545.md#sym-544968)

<a id="sym-545048"></a>

## UE::Online::FAchievementUnlockRule::ContainsStat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 10 · function

```
bool UE::Online::FAchievementUnlockRule::ContainsStat(const FString & StatName) const
```

AST · строки 10–13

```
12 Возвращает Conditions.ContainsByPredicate([&StatName](const FAchievementUnlockCondition& Condition) { return Condition.StatName == StatName; })
```

<a id="sym-545049"></a>

## UE::Online::FAchievementUnlockRule::ContainsStat::__anonf09889770102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 12 · function

```
UE::Online::FAchievementUnlockRule::ContainsStat::__anonf09889770102(const FAchievementUnlockCondition& Condition)
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — [&StatName]
12 Возвращает Condition.StatName == StatName
```

<a id="sym-545050"></a>

## UE::Online::FAchievementsCommon::FAchievementsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 15 · function

```
UE::Online::FAchievementsCommon::FAchievementsCommon(FOnlineServicesCommon & InServices)
```

AST · строки 15–18

```
16 Инициализирует — : TOnlineComponent(TEXT("Achievements"), InServices)
17 Пустое тело функции.
```

<a id="sym-545051"></a>

## UE::Online::FAchievementsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 20 · function

```
void UE::Online::FAchievementsCommon::Initialize()
```

AST · строки 20–28

```
22 Вызывает TOnlineComponent<IAchievements>::Initialize()
24 Если (IStats* StatsInterface = Services.Get<IStats>())
26   Записывает в StatEventHandle значение StatsInterface->OnStatsUpdated().Add([this](const FStatsUpdated& StatsUpdated) { UnlockAchievementsByStats(StatsUpdated); })
```

<a id="sym-545052"></a>

## UE::Online::FAchievementsCommon::Initialize::__anonf09889770202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 26 · function

```
UE::Online::FAchievementsCommon::Initialize::__anonf09889770202(const FStatsUpdated& StatsUpdated)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Вызывает UnlockAchievementsByStats(StatsUpdated)
```

<a id="sym-545053"></a>

## UE::Online::FAchievementsCommon::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 30 · function

```
void UE::Online::FAchievementsCommon::Shutdown()
```

AST · строки 30–35

```
32 Вызывает StatEventHandle.Unbind()
34 Вызывает TOnlineComponent<IAchievements>::Shutdown()
```

<a id="sym-545054"></a>

## UE::Online::FAchievementsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 37 · function

```
void UE::Online::FAchievementsCommon::UpdateConfig()
```

AST · строки 37–41

```
39 Вызывает TOnlineComponent<IAchievements>::UpdateConfig()
40 Вызывает TOnlineComponent<IAchievements>::LoadConfig(Config)
```

<a id="sym-545055"></a>

## UE::Online::FAchievementsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 43 · function

```
void UE::Online::FAchievementsCommon::RegisterCommands()
```

AST · строки 43–52

```
45 Вызывает RegisterCommand(&FAchievementsCommon::QueryAchievementDefinitions)
46 Вызывает RegisterCommand(&FAchievementsCommon::GetAchievementIds)
47 Вызывает RegisterCommand(&FAchievementsCommon::GetAchievementDefinition)
48 Вызывает RegisterCommand(&FAchievementsCommon::QueryAchievementStates)
49 Вызывает RegisterCommand(&FAchievementsCommon::GetAchievementState)
50 Вызывает RegisterCommand(&FAchievementsCommon::UnlockAchievements)
51 Вызывает RegisterCommand(&FAchievementsCommon::DisplayAchievementUI)
```

<a id="sym-545056"></a>

## UE::Online::FAchievementsCommon::QueryAchievementDefinitions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 54 · function

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsCommon::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

AST · строки 54–59

```
56 Объявляет — TOnlineAsyncOpRef<FQueryAchievementDefinitions> Operation = GetOp<FQueryAchievementDefinitions>(MoveTemp(Params));
57 Вызывает Operation->SetError(Errors::NotImplemented())
58 Возвращает Operation->GetHandle()
```

<a id="sym-545057"></a>

## UE::Online::FAchievementsCommon::OnAchievementStatesQueried

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 61 · function

```
void UE::Online::FAchievementsCommon::OnAchievementStatesQueried(const FAccountId & AccountId)
```

AST · строки 61–84

```
63 Если (!Config.bIsTitleManaged)
65   Завершает вызов без значения
68 Если (IStats* Stats = Services.Get<IStats>())
70   Объявляет — TOnlineResult<FGetCachedStats> CachedStatsResult = Stats->GetCachedStats({});
71   Вызывает check(CachedStatsResult.IsOk())
72   Объявляет — const TArray<FUserStats>& UsersStats = CachedStatsResult.GetOkValue().UsersStats;
73   Перебор — for (const FUserStats& UserStats : UsersStats)
75     Если (UserStats.AccountId == AccountId)
77       Объявляет — FStatsUpdated StatsUpdated;
78       Записывает в StatsUpdated.LocalAccountId значение AccountId
79       Вызывает StatsUpdated.UpdateUsersStats.Add(UserStats)
80       Вызывает UnlockAchievementsByStats(StatsUpdated)
```

<a id="sym-545058"></a>

## UE::Online::FAchievementsCommon::GetAchievementIds

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 86 · function

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsCommon::GetAchievementIds(FGetAchievementIds::Params && Params)
```

AST · строки 86–89

```
88 Возвращает TOnlineResult<FGetAchievementIds>(Errors::NotImplemented())
```

<a id="sym-545059"></a>

## UE::Online::FAchievementsCommon::GetAchievementDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 91 · function

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsCommon::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

AST · строки 91–94

```
93 Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::NotImplemented())
```

<a id="sym-545060"></a>

## UE::Online::FAchievementsCommon::QueryAchievementStates

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 96 · function

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsCommon::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

AST · строки 96–101

```
98 Объявляет — TOnlineAsyncOpRef<FQueryAchievementStates> Operation = GetOp<FQueryAchievementStates>(MoveTemp(Params));
99 Вызывает Operation->SetError(Errors::NotImplemented())
100 Возвращает Operation->GetHandle()
```

<a id="sym-545061"></a>

## UE::Online::FAchievementsCommon::GetAchievementState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 103 · function

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsCommon::GetAchievementState(FGetAchievementState::Params && Params) const
```

AST · строки 103–106

```
105 Возвращает TOnlineResult<FGetAchievementState>(Errors::NotImplemented())
```

<a id="sym-545062"></a>

## UE::Online::FAchievementsCommon::UnlockAchievements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 108 · function

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsCommon::UnlockAchievements(FUnlockAchievements::Params && Params)
```

AST · строки 108–113

```
110 Объявляет — TOnlineAsyncOpRef<FUnlockAchievements> Operation = GetOp<FUnlockAchievements>(MoveTemp(Params));
111 Вызывает Operation->SetError(Errors::NotImplemented())
112 Возвращает Operation->GetHandle()
```

<a id="sym-545063"></a>

## UE::Online::FAchievementsCommon::DisplayAchievementUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 115 · function

```
TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsCommon::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

AST · строки 115–118

```
117 Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::NotImplemented())
```

<a id="sym-545064"></a>

## UE::Online::FAchievementsCommon::OnAchievementStateUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 120 · function

```
TOnlineEvent<void (const FAchievementStateUpdated &)> UE::Online::FAchievementsCommon::OnAchievementStateUpdated()
```

AST · строки 120–123

```
122 Возвращает OnAchievementStateUpdatedEvent
```

<a id="sym-545065"></a>

## UE::Online::FAchievementsCommon::UnlockAchievementsByStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 125 · function

```
void UE::Online::FAchievementsCommon::UnlockAchievementsByStats(const FStatsUpdated & StatsUpdated)
```

AST · строки 125–196

```
127 Если (!Config.bIsTitleManaged)
129   Завершает вызов без значения
132 Объявляет — IStats* StatsInterface = Services.Get<IStats>();
133 Если (!StatsInterface)
135   Завершает вызов без значения
138 Объявляет — TArray<FString> StatNames;
139 Объявляет — TArray<FAccountId> AccountIds;
140 Перебор — for (const FUserStats& UserStats : StatsUpdated.UpdateUsersStats)
142   Если (AchievementStates.Find(UserStats.AccountId))
144     Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
146       Перебор — for (const FAchievementUnlockRule& AchievementUnlockRule : Config.UnlockRules)
148         Если (AchievementUnlockRule.ContainsStat(StatPair.Key))
150           Перебор — for (const FAchievementUnlockCondition& Condition : AchievementUnlockRule.Conditions)
152             Вызывает StatNames.AddUnique(Condition.StatName)
158     Вызывает AccountIds.AddUnique(UserStats.AccountId)
162 Если (StatNames.IsEmpty() || AccountIds.IsEmpty())
164   Завершает вызов без значения
167 Объявляет — FBatchQueryStats::Params BatchQueryStatsParam;
168 Записывает в BatchQueryStatsParam.LocalAccountId значение StatsUpdated.LocalAccountId
169 Записывает в BatchQueryStatsParam.TargetAccountIds значение MoveTemp(AccountIds)
170 Записывает в BatchQueryStatsParam.StatNames значение MoveTemp(StatNames)
172 Вызывает StatsInterface->BatchQueryStats(MoveTemp(BatchQueryStatsParam)) .OnComplete([this](const TOnlineResult<FBatchQueryStats>& Result) { if (Result.IsOk()) { const FBatchQueryStats::Result& BatchQueryStatsResult = Result.GetOkValue(); for (const FUserStats& UserStats : BatchQueryStatsResult.UsersStats) { TArray<FString> AchievementsToUnlock; for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats) { ExecuteUnlockRulesRelatedToStat(UserStats.AccountId, StatPair.Key, UserStats.Stats, AchievementsToUnlock); } if (!AchievementsToUnlock.IsEmpty()) { FUnlockAchievements::Params UnlockAchievementsParams; UnlockAchievementsParams.LocalAccountId = UserStats.AccountId; UnlockAchievementsParams.AchievementIds = MoveTemp(AchievementsToUnlock); UnlockAchievements(MoveTemp(UnlockAchievementsParams)); } } } })
```

<a id="sym-545066"></a>

## UE::Online::FAchievementsCommon::UnlockAchievementsByStats::__anonf09889770302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 174 · function

```
UE::Online::FAchievementsCommon::UnlockAchievementsByStats::__anonf09889770302(const TOnlineResult<FBatchQueryStats>& Result)
```

Лямбда AST · строки 174–195

```
173 Захват лямбды — [this]
175 Если (Result.IsOk())
177   Объявляет — const FBatchQueryStats::Result& BatchQueryStatsResult = Result.GetOkValue();
178   Перебор — for (const FUserStats& UserStats : BatchQueryStatsResult.UsersStats)
180     Объявляет — TArray<FString> AchievementsToUnlock;
181     Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
183       Вызывает ExecuteUnlockRulesRelatedToStat(UserStats.AccountId, StatPair.Key, UserStats.Stats, AchievementsToUnlock)
186     Если (!AchievementsToUnlock.IsEmpty())
188       Объявляет — FUnlockAchievements::Params UnlockAchievementsParams;
189       Записывает в UnlockAchievementsParams.LocalAccountId значение UserStats.AccountId
190       Записывает в UnlockAchievementsParams.AchievementIds значение MoveTemp(AchievementsToUnlock)
191       Вызывает UnlockAchievements(MoveTemp(UnlockAchievementsParams))
```

<a id="sym-545067"></a>

## UE::Online::FAchievementsCommon::ExecuteUnlockRulesRelatedToStat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 198 · function

```
void UE::Online::FAchievementsCommon::ExecuteUnlockRulesRelatedToStat(const FAccountId & AccountId,const FString & StatName,const TMap<FString,FStatValue> & Stats,TArray<FString> & OutAchievementsToUnlock)
```

AST · строки 198–214

```
200 Если (!Config.bIsTitleManaged)
202   Завершает вызов без значения
205 Перебор — for (const FAchievementUnlockRule& AchievementUnlockRule : Config.UnlockRules)
207   Если (AchievementUnlockRule.ContainsStat(StatName) && !IsUnlocked(AccountId, AchievementUnlockRule.AchievementId) && MeetUnlockCondition(AchievementUnlockRule, Stats))
211     Вызывает OutAchievementsToUnlock.AddUnique(AchievementUnlockRule.AchievementId)
```

<a id="sym-545068"></a>

## UE::Online::FAchievementsCommon::MeetUnlockCondition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 216 · function

```
bool UE::Online::FAchievementsCommon::MeetUnlockCondition(const FAchievementUnlockRule & AchievementUnlockRule,const TMap<FString,FStatValue> & Stats)
```

AST · строки 216–266

```
218 Если (!Config.bIsTitleManaged)
220   Возвращает false
223 Объявляет — FStatsCommon* StatsInterface = Services.Get<FStatsCommon>();
224 Если (!StatsInterface)
226   Возвращает false
229 Перебор — for (const FAchievementUnlockCondition& Condition : AchievementUnlockRule.Conditions)
231   Если (const FStatDefinition* StatDefinition = StatsInterface->GetStatDefinition(Condition.StatName))
233     Объявляет — const FStatValue* StatValue = Stats.Find(Condition.StatName);
234     Если (!StatValue)
236       Вызывает UE_LOGF(LogOnlineServices, Warning, "Can't find stat %ls when check if it can unlock achievement.", *Condition.StatName)
237       Возвращает false
240     Выбор ветви — switch (StatDefinition->ModifyMethod)
242       Ветка EStatModifyMethod::Sum
243       Ветка EStatModifyMethod::Largest
244         Если (StatValue->GetInt64() < Condition.UnlockThreshold.GetInt64())
246           Возвращает false
248         Выходит из ближайшего цикла или switch — break;
249       Ветка EStatModifyMethod::Set
250         Если (StatValue->GetInt64() != Condition.UnlockThreshold.GetInt64())
252           Возвращает false
254         Выходит из ближайшего цикла или switch — break;
255       Ветка EStatModifyMethod::Smallest
256         Если (StatValue->GetInt64() > Condition.UnlockThreshold.GetInt64())
258           Возвращает false
260         Выходит из ближайшего цикла или switch — break;
265 Возвращает true
```

<a id="sym-545069"></a>

## UE::Online::FAchievementsCommon::IsUnlocked

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AchievementsCommon.cpp, строка 268 · function

```
bool UE::Online::FAchievementsCommon::IsUnlocked(const FAccountId & AccountId,const FString & AchievementName) const
```

AST · строки 268–283

```
270 Объявляет — FGetAchievementState::Params Params;
271 Записывает в Params.LocalAccountId значение AccountId
272 Записывает в Params.AchievementId значение AchievementName
273 Объявляет — TOnlineResult<FGetAchievementState> Result = GetAchievementState(MoveTemp(Params));
274 Если (Result.IsOk())
276   Объявляет — const FAchievementState& AchievementState = Result.GetOkValue().AchievementState;
277   Возвращает FMath::IsNearlyEqual(AchievementState.Progress, 1.0f)
280 Вызывает UE_LOGF(LogOnlineServices, Warning, "Can't find state of achievement %ls when check if it's unlocked.", *AchievementName)
282 Возвращает false
```

<a id="sym-545070"></a>

## UE::Online::FAccountInfoRegistry::Find

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 11 · function

```
TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::Find(FPlatformUserId PlatformUserId) const
```

AST · строки 11–15

```
13 Объявляет — FReadScopeLock Lock(IndexLock);
14 Возвращает FindNoLock(PlatformUserId)
```

<a id="sym-545071"></a>

## UE::Online::FAccountInfoRegistry::Find

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 17 · function

```
TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::Find(FAccountId AccountId) const
```

AST · строки 17–21

```
19 Объявляет — FReadScopeLock Lock(IndexLock);
20 Возвращает FindNoLock(AccountId)
```

<a id="sym-545072"></a>

## UE::Online::FAccountInfoRegistry::GetAllAccountInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 23 · function

```
TArray<TSharedRef<FAccountInfo>> UE::Online::FAccountInfoRegistry::GetAllAccountInfo(TFunction<bool (const TSharedRef<FAccountInfo> &)> Predicate) const
```

AST · строки 23–40

```
25 Объявляет — FReadScopeLock Lock(IndexLock);
26 Объявляет — TArray<TSharedRef<FAccountInfo>> Result;
27 Вызывает Result.Reserve(AuthDataByPlatformUserId.Num())
28 Вызывает Algo::TransformIf( AuthDataByPlatformUserId, Result, [Predicate](const TPair<FPlatformUserId, TSharedRef<FAccountInfo>>& Value) { return Predicate(Value.Get<1>()); }, [](const TPair<FPlatformUserId, TSharedRef<FAccountInfo>>& Value) { return Value.Get<1>(); })
39 Возвращает Result
```

<a id="sym-545073"></a>

## UE::Online::FAccountInfoRegistry::GetAllAccountInfo::__anon51fa2b4d0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 32 · function

```
UE::Online::FAccountInfoRegistry::GetAllAccountInfo::__anon51fa2b4d0102(const TPair<FPlatformUserId, TSharedRef<FAccountInfo>>& Value)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [Predicate]
33 Возвращает Predicate(Value.Get<1>())
```

<a id="sym-545074"></a>

## UE::Online::FAccountInfoRegistry::GetAllAccountInfo::__anon51fa2b4d0202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 36 · function

```
UE::Online::FAccountInfoRegistry::GetAllAccountInfo::__anon51fa2b4d0202(const TPair<FPlatformUserId, TSharedRef<FAccountInfo>>& Value)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает Value.Get<1>()
```

<a id="sym-545075"></a>

## UE::Online::FAccountInfoRegistry::FindNoLock

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 42 · function

```
TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::FindNoLock(FPlatformUserId PlatformUserId) const
```

AST · строки 42–46

```
44 Объявляет — const TSharedRef<FAccountInfo>* FoundPtr = AuthDataByPlatformUserId.Find(PlatformUserId);
45 Возвращает FoundPtr ? TSharedPtr<FAccountInfo>(*FoundPtr) : TSharedPtr<FAccountInfo>()
```

<a id="sym-545076"></a>

## UE::Online::FAccountInfoRegistry::FindNoLock

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 48 · function

```
TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::FindNoLock(FAccountId AccountId) const
```

AST · строки 48–52

```
50 Объявляет — const TSharedRef<FAccountInfo>* FoundPtr = AuthDataByOnlineAccountIdHandle.Find(AccountId);
51 Возвращает FoundPtr ? TSharedPtr<FAccountInfo>(*FoundPtr) : TSharedPtr<FAccountInfo>()
```

<a id="sym-545077"></a>

## UE::Online::FAccountInfoRegistry::DoRegister

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 54 · function

```
void UE::Online::FAccountInfoRegistry::DoRegister(const TSharedRef<FAccountInfo> & AccountInfo)
```

AST · строки 54–65

```
56 Если (ensure(AccountInfo->PlatformUserId != PLATFORMUSERID_NONE))
58   Вызывает AuthDataByPlatformUserId.Add(AccountInfo->PlatformUserId, AccountInfo)
61 Если (ensure(AccountInfo->AccountId.IsValid()))
63   Вызывает AuthDataByOnlineAccountIdHandle.Add(AccountInfo->AccountId, AccountInfo)
```

<a id="sym-545078"></a>

## UE::Online::FAccountInfoRegistry::DoUnregister

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 66 · function

```
void UE::Online::FAccountInfoRegistry::DoUnregister(const TSharedRef<FAccountInfo> & AccountInfo)
```

AST · строки 66–77

```
68 Если (ensure(AccountInfo->PlatformUserId != PLATFORMUSERID_NONE))
70   Вызывает AuthDataByPlatformUserId.Remove(AccountInfo->PlatformUserId)
73 Если (ensure(AccountInfo->AccountId.IsValid()))
75   Вызывает AuthDataByOnlineAccountIdHandle.Remove(AccountInfo->AccountId)
```

<a id="sym-545079"></a>

## UE::Online::FAuthCommon::FAuthCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 79 · function

```
UE::Online::FAuthCommon::FAuthCommon(FOnlineServicesCommon & InServices)
```

AST · строки 79–82

```
80 Инициализирует — : TOnlineComponent(TEXT("Auth"), InServices)
81 Пустое тело функции.
```

<a id="sym-545080"></a>

## UE::Online::FAuthCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 84 · function

```
void UE::Online::FAuthCommon::RegisterCommands()
```

AST · строки 84–102

```
86 Вызывает RegisterCommand(&FAuthCommon::Login)
87 Вызывает RegisterCommand(&FAuthCommon::Logout)
88 Вызывает RegisterCommand(&FAuthCommon::CreateAccount)
89 Вызывает RegisterCommand(&FAuthCommon::LinkAccount)
90 Вызывает RegisterCommand(&FAuthCommon::ModifyAccountAttributes)
91 Вызывает RegisterCommand(&FAuthCommon::QueryExternalServerAuthTicket)
92 Вызывает RegisterCommand(&FAuthCommon::QueryExternalAuthToken)
93 Вызывает RegisterCommand(&FAuthCommon::QueryVerifiedAuthTicket)
94 Вызывает RegisterCommand(&FAuthCommon::CancelVerifiedAuthTicket)
95 Вызывает RegisterCommand(&FAuthCommon::BeginVerifiedAuthSession)
96 Вызывает RegisterCommand(&FAuthCommon::EndVerifiedAuthSession)
97 Вызывает RegisterCommand(&FAuthCommon::GetLocalOnlineUserByOnlineAccountId)
98 Вызывает RegisterCommand(&FAuthCommon::GetLocalOnlineUserByPlatformUserId)
99 Вызывает RegisterCommand(&FAuthCommon::GetAllLocalOnlineUsers)
100 Вызывает RegisterCommand(&FAuthCommon::GetLinkAccountContinuationId)
101 Вызывает RegisterCommand(&FAuthCommon::GetRelyingParty)
```

<a id="sym-545081"></a>

## UE::Online::FAuthCommon::Login

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 104 · function

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthCommon::Login(FAuthLogin::Params && Params)
```

AST · строки 104–109

```
106 Объявляет — TOnlineAsyncOpRef<FAuthLogin> Operation = GetOp<FAuthLogin>(MoveTemp(Params));
107 Вызывает Operation->SetError(Errors::NotImplemented())
108 Возвращает Operation->GetHandle()
```

<a id="sym-545082"></a>

## UE::Online::FAuthCommon::Logout

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 111 · function

```
TOnlineAsyncOpHandle<FAuthLogout> UE::Online::FAuthCommon::Logout(FAuthLogout::Params && Params)
```

AST · строки 111–116

```
113 Объявляет — TOnlineAsyncOpRef<FAuthLogout> Operation = GetOp<FAuthLogout>(MoveTemp(Params));
114 Вызывает Operation->SetError(Errors::NotImplemented())
115 Возвращает Operation->GetHandle()
```

<a id="sym-545083"></a>

## UE::Online::FAuthCommon::CreateAccount

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 118 · function

```
TOnlineAsyncOpHandle<FAuthCreateAccount> UE::Online::FAuthCommon::CreateAccount(FAuthCreateAccount::Params && Params)
```

AST · строки 118–123

```
120 Объявляет — TOnlineAsyncOpRef<FAuthCreateAccount> Operation = GetOp<FAuthCreateAccount>(MoveTemp(Params));
121 Вызывает Operation->SetError(Errors::NotImplemented())
122 Возвращает Operation->GetHandle()
```

<a id="sym-545084"></a>

## UE::Online::FAuthCommon::LinkAccount

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 125 · function

```
TOnlineAsyncOpHandle<FAuthLinkAccount> UE::Online::FAuthCommon::LinkAccount(FAuthLinkAccount::Params && Params)
```

AST · строки 125–130

```
127 Объявляет — TOnlineAsyncOpRef<FAuthLinkAccount> Operation = GetOp<FAuthLinkAccount>(MoveTemp(Params));
128 Вызывает Operation->SetError(Errors::NotImplemented())
129 Возвращает Operation->GetHandle()
```

<a id="sym-545085"></a>

## UE::Online::FAuthCommon::ModifyAccountAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 132 · function

```
TOnlineAsyncOpHandle<FAuthModifyAccountAttributes> UE::Online::FAuthCommon::ModifyAccountAttributes(FAuthModifyAccountAttributes::Params && Params)
```

AST · строки 132–137

```
134 Объявляет — TOnlineAsyncOpRef<FAuthModifyAccountAttributes> Operation = GetOp<FAuthModifyAccountAttributes>(MoveTemp(Params));
135 Вызывает Operation->SetError(Errors::NotImplemented())
136 Возвращает Operation->GetHandle()
```

<a id="sym-545086"></a>

## UE::Online::FAuthCommon::QueryExternalServerAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 139 · function

```
TOnlineAsyncOpHandle<FAuthQueryExternalServerAuthTicket> UE::Online::FAuthCommon::QueryExternalServerAuthTicket(FAuthQueryExternalServerAuthTicket::Params && Params)
```

AST · строки 139–144

```
141 Объявляет — TOnlineAsyncOpRef<FAuthQueryExternalServerAuthTicket> Operation = GetOp<FAuthQueryExternalServerAuthTicket>(MoveTemp(Params));
142 Вызывает Operation->SetError(Errors::NotImplemented())
143 Возвращает Operation->GetHandle()
```

<a id="sym-545087"></a>

## UE::Online::FAuthCommon::QueryExternalAuthToken

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 146 · function

```
TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthCommon::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

AST · строки 146–151

```
148 Объявляет — TOnlineAsyncOpRef<FAuthQueryExternalAuthToken> Operation = GetOp<FAuthQueryExternalAuthToken>(MoveTemp(Params));
149 Вызывает Operation->SetError(Errors::NotImplemented())
150 Возвращает Operation->GetHandle()
```

<a id="sym-545088"></a>

## UE::Online::FAuthCommon::QueryVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 153 · function

```
TOnlineAsyncOpHandle<FAuthQueryVerifiedAuthTicket> UE::Online::FAuthCommon::QueryVerifiedAuthTicket(FAuthQueryVerifiedAuthTicket::Params && Params)
```

AST · строки 153–158

```
155 Объявляет — TOnlineAsyncOpRef<FAuthQueryVerifiedAuthTicket> Operation = GetOp<FAuthQueryVerifiedAuthTicket>(MoveTemp(Params));
156 Вызывает Operation->SetError(Errors::NotImplemented())
157 Возвращает Operation->GetHandle()
```

<a id="sym-545089"></a>

## UE::Online::FAuthCommon::CancelVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 160 · function

```
TOnlineAsyncOpHandle<FAuthCancelVerifiedAuthTicket> UE::Online::FAuthCommon::CancelVerifiedAuthTicket(FAuthCancelVerifiedAuthTicket::Params && Params)
```

AST · строки 160–165

```
162 Объявляет — TOnlineAsyncOpRef<FAuthCancelVerifiedAuthTicket> Operation = GetOp<FAuthCancelVerifiedAuthTicket>(MoveTemp(Params));
163 Вызывает Operation->SetError(Errors::NotImplemented())
164 Возвращает Operation->GetHandle()
```

<a id="sym-545090"></a>

## UE::Online::FAuthCommon::BeginVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 167 · function

```
TOnlineAsyncOpHandle<FAuthBeginVerifiedAuthSession> UE::Online::FAuthCommon::BeginVerifiedAuthSession(FAuthBeginVerifiedAuthSession::Params && Params)
```

AST · строки 167–172

```
169 Объявляет — TOnlineAsyncOpRef<FAuthBeginVerifiedAuthSession> Operation = GetOp<FAuthBeginVerifiedAuthSession>(MoveTemp(Params));
170 Вызывает Operation->SetError(Errors::NotImplemented())
171 Возвращает Operation->GetHandle()
```

<a id="sym-545091"></a>

## UE::Online::FAuthCommon::EndVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 174 · function

```
TOnlineAsyncOpHandle<FAuthEndVerifiedAuthSession> UE::Online::FAuthCommon::EndVerifiedAuthSession(FAuthEndVerifiedAuthSession::Params && Params)
```

AST · строки 174–179

```
176 Объявляет — TOnlineAsyncOpRef<FAuthEndVerifiedAuthSession> Operation = GetOp<FAuthEndVerifiedAuthSession>(MoveTemp(Params));
177 Вызывает Operation->SetError(Errors::NotImplemented())
178 Возвращает Operation->GetHandle()
```

<a id="sym-545092"></a>

## UE::Online::FAuthCommon::GetLocalOnlineUserByPlatformUserId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 181 · function

```
TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> UE::Online::FAuthCommon::GetLocalOnlineUserByPlatformUserId(FAuthGetLocalOnlineUserByPlatformUserId::Params && Params) const
```

AST · строки 181–187

```
183 Объявляет — TSharedPtr<FAccountInfo> AccountInfo = GetAccountInfoRegistry().Find(Params.PlatformUserId);
184 Возвращает (AccountInfo && IsOnlineStatus(AccountInfo->LoginStatus)) ? TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId>(FAuthGetLocalOnlineUserByPlatformUserId::Result{ AccountInfo.ToSharedRef() }) : TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId>(Errors::InvalidUser())
```

<a id="sym-545093"></a>

## UE::Online::FAuthCommon::GetLocalOnlineUserByOnlineAccountId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 189 · function

```
TOnlineResult<FAuthGetLocalOnlineUserByOnlineAccountId> UE::Online::FAuthCommon::GetLocalOnlineUserByOnlineAccountId(FAuthGetLocalOnlineUserByOnlineAccountId::Params && Params) const
```

AST · строки 189–195

```
191 Объявляет — TSharedPtr<FAccountInfo> AccountInfo = GetAccountInfoRegistry().Find(Params.LocalAccountId);
192 Возвращает (AccountInfo && IsOnlineStatus(AccountInfo->LoginStatus)) ? TOnlineResult<FAuthGetLocalOnlineUserByOnlineAccountId>(FAuthGetLocalOnlineUserByOnlineAccountId::Result{ AccountInfo.ToSharedRef() }) : TOnlineResult<FAuthGetLocalOnlineUserByOnlineAccountId>(Errors::InvalidUser())
```

<a id="sym-545094"></a>

## UE::Online::FAuthCommon::GetAllLocalOnlineUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 197 · function

```
TOnlineResult<FAuthGetAllLocalOnlineUsers> UE::Online::FAuthCommon::GetAllLocalOnlineUsers(FAuthGetAllLocalOnlineUsers::Params && Params) const
```

AST · строки 197–201

```
199 Возвращает TOnlineResult<FAuthGetAllLocalOnlineUsers>(FAuthGetAllLocalOnlineUsers::Result{ GetAccountInfoRegistry().GetAllAccountInfo([](const TSharedRef<FAccountInfo>& AccountInfo) { return IsOnlineStatus(AccountInfo->LoginStatus); }) })
```

<a id="sym-545095"></a>

## UE::Online::FAuthCommon::GetAllLocalOnlineUsers::__anon51fa2b4d0302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 200 · function

```
UE::Online::FAuthCommon::GetAllLocalOnlineUsers::__anon51fa2b4d0302(const TSharedRef<FAccountInfo>& AccountInfo)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает IsOnlineStatus(AccountInfo->LoginStatus)
```

<a id="sym-545096"></a>

## UE::Online::FAuthCommon::GetLinkAccountContinuationId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 203 · function

```
TOnlineResult<FAuthGetLinkAccountContinuationId> UE::Online::FAuthCommon::GetLinkAccountContinuationId(FAuthGetLinkAccountContinuationId::Params && Params) const
```

AST · строки 203–206

```
205 Возвращает TOnlineResult<FAuthGetLinkAccountContinuationId>(Errors::NotImplemented())
```

<a id="sym-545097"></a>

## UE::Online::FAuthCommon::GetRelyingParty

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 208 · function

```
TOnlineResult<FAuthGetRelyingParty> UE::Online::FAuthCommon::GetRelyingParty(FAuthGetRelyingParty::Params && Params) const
```

AST · строки 208–211

```
210 Возвращает TOnlineResult<FAuthGetRelyingParty>(Errors::NotImplemented())
```

<a id="sym-545098"></a>

## UE::Online::FAuthCommon::OnLoginStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 213 · function

```
TOnlineEvent<void (const FAuthLoginStatusChanged &)> UE::Online::FAuthCommon::OnLoginStatusChanged()
```

AST · строки 213–216

```
215 Возвращает OnAuthLoginStatusChangedEvent
```

<a id="sym-545099"></a>

## UE::Online::FAuthCommon::OnPendingAuthExpiration

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 218 · function

```
TOnlineEvent<void (const FAuthPendingAuthExpiration &)> UE::Online::FAuthCommon::OnPendingAuthExpiration()
```

AST · строки 218–221

```
220 Возвращает OnAuthPendingAuthExpirationEvent
```

<a id="sym-545100"></a>

## UE::Online::FAuthCommon::OnAccountAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 223 · function

```
TOnlineEvent<void (const FAuthAccountAttributesChanged &)> UE::Online::FAuthCommon::OnAccountAttributesChanged()
```

AST · строки 223–226

```
225 Возвращает OnAuthAccountAttributesChangedEvent
```

<a id="sym-545101"></a>

## UE::Online::FAuthCommon::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 228 · function

```
bool UE::Online::FAuthCommon::IsLoggedIn(const FAccountId & AccountId) const
```

AST · строки 228–232

```
230 Объявляет — const TSharedPtr<FAccountInfo> AccountInfo = GetAccountInfoRegistry().Find(AccountId);
231 Возвращает (AccountInfo && IsOnlineStatus(AccountInfo->LoginStatus))
```

<a id="sym-545102"></a>

## UE::Online::FAuthCommon::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/AuthCommon.cpp, строка 234 · function

```
bool UE::Online::FAuthCommon::IsLoggedIn(const FPlatformUserId & PlatformUserId) const
```

AST · строки 234–238

```
236 Объявляет — const TSharedPtr<FAccountInfo> AccountInfo = GetAccountInfoRegistry().Find(PlatformUserId);
237 Возвращает (AccountInfo && IsOnlineStatus(AccountInfo->LoginStatus))
```

<a id="sym-545103"></a>

## UE::Online::FCommerceCommon::FCommerceCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 8 · function

```
UE::Online::FCommerceCommon::FCommerceCommon(FOnlineServicesCommon & InServices)
```

AST · строки 8–11

```
9 Инициализирует — : TOnlineComponent(TEXT("Commerce"), InServices)
10 Пустое тело функции.
```

<a id="sym-545104"></a>

## UE::Online::FCommerceCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 13 · function

```
void UE::Online::FCommerceCommon::RegisterCommands()
```

AST · строки 13–26

```
15 Вызывает RegisterCommand(&FCommerceCommon::QueryOffers)
16 Вызывает RegisterCommand(&FCommerceCommon::QueryOffersById)
17 Вызывает RegisterCommand(&FCommerceCommon::GetOffers)
18 Вызывает RegisterCommand(&FCommerceCommon::GetOffersById)
19 Вызывает RegisterCommand(&FCommerceCommon::ShowStoreUI)
20 Вызывает RegisterCommand(&FCommerceCommon::Checkout)
21 Вызывает RegisterCommand(&FCommerceCommon::QueryTransactionEntitlements)
22 Вызывает RegisterCommand(&FCommerceCommon::QueryEntitlements)
23 Вызывает RegisterCommand(&FCommerceCommon::GetEntitlements)
24 Вызывает RegisterCommand(&FCommerceCommon::RedeemEntitlement)
25 Вызывает RegisterCommand(&FCommerceCommon::RetrieveS2SToken)
```

<a id="sym-545105"></a>

## UE::Online::FCommerceCommon::QueryOffers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 28 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceCommon::QueryOffers(FCommerceQueryOffers::Params && Params)
```

AST · строки 28–33

```
30 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffers> Op = GetOp<FCommerceQueryOffers>(MoveTemp(Params));
31 Вызывает Op->SetError(Errors::NotImplemented())
32 Возвращает Op->GetHandle()
```

<a id="sym-545106"></a>

## UE::Online::FCommerceCommon::QueryOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 35 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceCommon::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

AST · строки 35–40

```
37 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffersById> Op = GetOp<FCommerceQueryOffersById>(MoveTemp(Params));
38 Вызывает Op->SetError(Errors::NotImplemented())
39 Возвращает Op->GetHandle()
```

<a id="sym-545107"></a>

## UE::Online::FCommerceCommon::GetOffers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 42 · function

```
TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceCommon::GetOffers(FCommerceGetOffers::Params && Params)
```

AST · строки 42–45

```
44 Возвращает TOnlineResult<FCommerceGetOffers>(Errors::NotImplemented())
```

<a id="sym-545108"></a>

## UE::Online::FCommerceCommon::GetOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 47 · function

```
TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceCommon::GetOffersById(FCommerceGetOffersById::Params && Params)
```

AST · строки 47–50

```
49 Возвращает TOnlineResult<FCommerceGetOffersById>(Errors::NotImplemented())
```

<a id="sym-545109"></a>

## UE::Online::FCommerceCommon::ShowStoreUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 52 · function

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceCommon::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

AST · строки 52–57

```
54 Объявляет — TOnlineAsyncOpRef<FCommerceShowStoreUI> Op = GetOp<FCommerceShowStoreUI>(MoveTemp(Params));
55 Вызывает Op->SetError(Errors::NotImplemented())
56 Возвращает Op->GetHandle()
```

<a id="sym-545110"></a>

## UE::Online::FCommerceCommon::Checkout

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 59 · function

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceCommon::Checkout(FCommerceCheckout::Params && Params)
```

AST · строки 59–64

```
61 Объявляет — TOnlineAsyncOpRef<FCommerceCheckout> Op = GetOp<FCommerceCheckout>(MoveTemp(Params));
62 Вызывает Op->SetError(Errors::NotImplemented())
63 Возвращает Op->GetHandle()
```

<a id="sym-545111"></a>

## UE::Online::FCommerceCommon::QueryTransactionEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 66 · function

```
TOnlineAsyncOpHandle<FCommerceQueryTransactionEntitlements> UE::Online::FCommerceCommon::QueryTransactionEntitlements(FCommerceQueryTransactionEntitlements::Params && Params)
```

AST · строки 66–71

```
68 Объявляет — TOnlineAsyncOpRef<FCommerceQueryTransactionEntitlements> Op = GetOp<FCommerceQueryTransactionEntitlements>(MoveTemp(Params));
69 Вызывает Op->SetError(Errors::NotImplemented())
70 Возвращает Op->GetHandle()
```

<a id="sym-545112"></a>

## UE::Online::FCommerceCommon::QueryEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 73 · function

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceCommon::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

AST · строки 73–78

```
75 Объявляет — TOnlineAsyncOpRef<FCommerceQueryEntitlements> Op = GetOp<FCommerceQueryEntitlements>(MoveTemp(Params));
76 Вызывает Op->SetError(Errors::NotImplemented())
77 Возвращает Op->GetHandle()
```

<a id="sym-545113"></a>

## UE::Online::FCommerceCommon::GetEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 80 · function

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceCommon::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

AST · строки 80–83

```
82 Возвращает TOnlineResult<FCommerceGetEntitlements>(Errors::NotImplemented())
```

<a id="sym-545114"></a>

## UE::Online::FCommerceCommon::RedeemEntitlement

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 85 · function

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceCommon::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

AST · строки 85–90

```
87 Объявляет — TOnlineAsyncOpRef<FCommerceRedeemEntitlement> Op = GetOp<FCommerceRedeemEntitlement>(MoveTemp(Params));
88 Вызывает Op->SetError(Errors::NotImplemented())
89 Возвращает Op->GetHandle()
```

<a id="sym-545115"></a>

## UE::Online::FCommerceCommon::RetrieveS2SToken

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 92 · function

```
TOnlineAsyncOpHandle<FCommerceRetrieveS2SToken> UE::Online::FCommerceCommon::RetrieveS2SToken(FCommerceRetrieveS2SToken::Params && Params)
```

AST · строки 92–97

```
94 Объявляет — TOnlineAsyncOpRef<FCommerceRetrieveS2SToken> Op = GetOp<FCommerceRetrieveS2SToken>(MoveTemp(Params));
95 Вызывает Op->SetError(Errors::NotImplemented())
96 Возвращает Op->GetHandle()
```

<a id="sym-545116"></a>

## UE::Online::FCommerceCommon::OnPurchaseCompleted

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 99 · function

```
TOnlineEvent<void (const FCommerceOnPurchaseComplete &)> UE::Online::FCommerceCommon::OnPurchaseCompleted()
```

AST · строки 99–102

```
101 Возвращает OnPurchaseCompletedEvent
```

<a id="sym-545117"></a>

## UE::Online::FCommerceCommon::GetFormattedPrice

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/CommerceCommon.cpp, строка 104 · function

```
FText UE::Online::FCommerceCommon::GetFormattedPrice(uint64 Price,int32 DecimalPoint,FString CurrencyCode)
```

Возвращает результат FText::AsCurrencyBase с аргументами Price, CurrencyCode, NULL, DecimalPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FText::AsCurrencyBase(Price, CurrencyCode, NULL, DecimalPoint)
```

<a id="sym-545118"></a>

## UE::Online::FConnectivityCommon::FConnectivityCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ConnectivityCommon.cpp, строка 9 · function

```
UE::Online::FConnectivityCommon::FConnectivityCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("Connectivity"), InServices)
11 Пустое тело функции.
```

<a id="sym-545119"></a>

## UE::Online::FConnectivityCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ConnectivityCommon.cpp, строка 14 · function

```
void UE::Online::FConnectivityCommon::RegisterCommands()
```

Передаёт управление RegisterCommand с аргументами &FConnectivityCommon::GetConnectionStatus. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает RegisterCommand(&FConnectivityCommon::GetConnectionStatus)
```

<a id="sym-545120"></a>

## UE::Online::FConnectivityCommon::GetConnectionStatus

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ConnectivityCommon.cpp, строка 19 · function

```
TOnlineResult<FGetConnectionStatus> UE::Online::FConnectivityCommon::GetConnectionStatus(FGetConnectionStatus::Params && Params)
```

AST · строки 19–25

```
21 Объявляет — FGetConnectionStatus::Result Result;
22 Записывает в Result.Status значение ConnectionStatus
24 Возвращает TOnlineResult<FGetConnectionStatus>(Result)
```

<a id="sym-545121"></a>

## UE::Online::FConnectivityCommon::OnConnectionStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ConnectivityCommon.cpp, строка 27 · function

```
TOnlineEvent<void (const FConnectionStatusChanged &)> UE::Online::FConnectivityCommon::OnConnectionStatusChanged()
```

AST · строки 27–30

```
29 Возвращает OnConnectionStatusChangedEvent
```

<a id="sym-545122"></a>

## UE::Online::FExternalUICommon::FExternalUICommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ExternalUICommon.cpp, строка 9 · function

```
UE::Online::FExternalUICommon::FExternalUICommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("ExternalUI"), InServices)
11 Пустое тело функции.
```

<a id="sym-545123"></a>

## UE::Online::FExternalUICommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ExternalUICommon.cpp, строка 14 · function

```
void UE::Online::FExternalUICommon::RegisterCommands()
```

Передаёт управление RegisterCommand с аргументами &FExternalUICommon::ShowFriendsUI. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает RegisterCommand(&FExternalUICommon::ShowFriendsUI)
```

<a id="sym-545124"></a>

## UE::Online::FExternalUICommon::ShowLoginUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ExternalUICommon.cpp, строка 19 · function

```
TOnlineAsyncOpHandle<FExternalUIShowLoginUI> UE::Online::FExternalUICommon::ShowLoginUI(FExternalUIShowLoginUI::Params && Params)
```

AST · строки 19–24

```
21 Объявляет — TOnlineAsyncOpRef<FExternalUIShowLoginUI> Operation = GetOp<FExternalUIShowLoginUI>(MoveTemp(Params));
22 Вызывает Operation->SetError(Errors::NotImplemented())
23 Возвращает Operation->GetHandle()
```

<a id="sym-545125"></a>

## UE::Online::FExternalUICommon::ShowFriendsUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ExternalUICommon.cpp, строка 26 · function

```
TOnlineAsyncOpHandle<FExternalUIShowFriendsUI> UE::Online::FExternalUICommon::ShowFriendsUI(FExternalUIShowFriendsUI::Params && Params)
```

AST · строки 26–31

```
28 Объявляет — TOnlineAsyncOpRef<FExternalUIShowFriendsUI> Operation = GetOp<FExternalUIShowFriendsUI>(MoveTemp(Params));
29 Вызывает Operation->SetError(Errors::NotImplemented())
30 Возвращает Operation->GetHandle()
```

<a id="sym-545126"></a>

## UE::Online::FExternalUICommon::OnExternalUIStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/ExternalUICommon.cpp, строка 33 · function

```
TOnlineEvent<void (const FExternalUIStatusChanged &)> UE::Online::FExternalUICommon::OnExternalUIStatusChanged()
```

AST · строки 33–36

```
35 Возвращает OnExternalUIStatusChangedEvent
```

<a id="sym-545127"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 9 · function

```
const TCHAR * UE::Online::LexToString(ELeaderboardUpdateMethod Value)
```

AST · строки 9–19

```
11 Выбор ветви — switch (Value)
13   Ветка ELeaderboardUpdateMethod::Force
14     Возвращает TEXT("Force")
15   Ветка default
15     Вызывает checkNoEntry()
16   Ветка ELeaderboardUpdateMethod::KeepBest
17     Возвращает TEXT("KeepBest")
```

<a id="sym-545128"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 21 · function

```
void UE::Online::LexFromString(ELeaderboardUpdateMethod & OutValue,const TCHAR * InStr)
```

AST · строки 21–36

```
23 Если (FCString::Stricmp(InStr, TEXT("KeepBest")) == 0)
25   Записывает в OutValue значение ELeaderboardUpdateMethod::KeepBest
27 Иначе
27   Если (FCString::Stricmp(InStr, TEXT("Force")) == 0)
29     Записывает в OutValue значение ELeaderboardUpdateMethod::Force
31   Иначе
33     Вызывает ensureMsgf(false, TEXT("Can't convert %s to ELeaderboardUpdateMethod"), InStr)
34     Записывает в OutValue значение ELeaderboardUpdateMethod::KeepBest
```

<a id="sym-545129"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 38 · function

```
const TCHAR * UE::Online::LexToString(ELeaderboardOrderMethod Value)
```

AST · строки 38–48

```
40 Выбор ветви — switch (Value)
42   Ветка ELeaderboardOrderMethod::Ascending
43     Возвращает TEXT("Ascending")
44   Ветка default
44     Вызывает checkNoEntry()
45   Ветка ELeaderboardOrderMethod::Descending
46     Возвращает TEXT("Descending")
```

<a id="sym-545130"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 50 · function

```
void UE::Online::LexFromString(ELeaderboardOrderMethod & OutValue,const TCHAR * InStr)
```

AST · строки 50–65

```
52 Если (FCString::Stricmp(InStr, TEXT("Ascending")) == 0)
54   Записывает в OutValue значение ELeaderboardOrderMethod::Ascending
56 Иначе
56   Если (FCString::Stricmp(InStr, TEXT("Descending")) == 0)
58     Записывает в OutValue значение ELeaderboardOrderMethod::Descending
60   Иначе
62     Вызывает ensureMsgf(false, TEXT("Can't convert %s to ELeaderboardOrderMethod"), InStr)
63     Записывает в OutValue значение ELeaderboardOrderMethod::Descending
```

<a id="sym-545131"></a>

## UE::Online::FLeaderboardsCommon::FLeaderboardsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 67 · function

```
UE::Online::FLeaderboardsCommon::FLeaderboardsCommon(FOnlineServicesCommon & InServices)
```

AST · строки 67–70

```
68 Инициализирует — : Super(TEXT("Leaderboards"), InServices)
69 Пустое тело функции.
```

<a id="sym-545132"></a>

## UE::Online::FLeaderboardsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 72 · function

```
void UE::Online::FLeaderboardsCommon::Initialize()
```

AST · строки 72–80

```
74 Вызывает Super::Initialize()
76 Если (IStats* StatsInterface = Services.Get<IStats>())
78   Записывает в StatEventHandle значение StatsInterface->OnStatsUpdated().Add([this](const FStatsUpdated& StatsUpdated) { WriteLeaderboardsByStats(StatsUpdated); })
```

<a id="sym-545133"></a>

## UE::Online::FLeaderboardsCommon::Initialize::__anon8e90bac30102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 78 · function

```
UE::Online::FLeaderboardsCommon::Initialize::__anon8e90bac30102(const FStatsUpdated& StatsUpdated)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Вызывает WriteLeaderboardsByStats(StatsUpdated)
```

<a id="sym-545134"></a>

## UE::Online::FLeaderboardsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 82 · function

```
void UE::Online::FLeaderboardsCommon::UpdateConfig()
```

AST · строки 82–96

```
84 Вызывает Super::UpdateConfig()
86 Объявляет — FLeaderboardsCommonConfig Config;
87 Вызывает TOnlineComponent::LoadConfig(Config)
89 Записывает в bIsTitleManaged значение Config.bIsTitleManaged
91 Перебор — for (FLeaderboardDefinition& LeaderboardDefinition : Config.LeaderboardDefinitions)
93   Объявляет — FString LeaderboardName = LeaderboardDefinition.Name;
94   Вызывает LeaderboardDefinitions.Emplace(MoveTemp(LeaderboardName), MoveTemp(LeaderboardDefinition))
```

<a id="sym-545135"></a>

## UE::Online::FLeaderboardsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 98 · function

```
void UE::Online::FLeaderboardsCommon::RegisterCommands()
```

AST · строки 98–105

```
100 Вызывает Super::RegisterCommands()
102 Вызывает RegisterCommand(&FLeaderboardsCommon::ReadEntriesForUsers)
103 Вызывает RegisterCommand(&FLeaderboardsCommon::ReadEntriesAroundRank)
104 Вызывает RegisterCommand(&FLeaderboardsCommon::ReadEntriesAroundUser)
```

<a id="sym-545136"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesForUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 107 · function

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsCommon::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

AST · строки 107–112

```
109 Объявляет — TOnlineAsyncOpRef<FReadEntriesForUsers> Operation = GetOp<FReadEntriesForUsers>(MoveTemp(Params));
110 Вызывает Operation->SetError(Errors::NotImplemented())
111 Возвращает Operation->GetHandle()
```

<a id="sym-545137"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesAroundRank

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 114 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsCommon::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

AST · строки 114–119

```
116 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundRank> Operation = GetOp<FReadEntriesAroundRank>(MoveTemp(Params));
117 Вызывает Operation->SetError(Errors::NotImplemented())
118 Возвращает Operation->GetHandle()
```

<a id="sym-545138"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesAroundUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 121 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsCommon::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

AST · строки 121–126

```
123 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundUser> Operation = GetOp<FReadEntriesAroundUser>(MoveTemp(Params));
124 Вызывает Operation->SetError(Errors::NotImplemented())
125 Возвращает Operation->GetHandle()
```

<a id="sym-545139"></a>

## UE::Online::FLeaderboardsCommon::WriteLeaderboardScores

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 128 · function

```
TOnlineAsyncOpHandle<FWriteLeaderboardScores> UE::Online::FLeaderboardsCommon::WriteLeaderboardScores(FWriteLeaderboardScores::Params && Params)
```

AST · строки 128–133

```
130 Объявляет — TOnlineAsyncOpRef<FWriteLeaderboardScores> Operation = GetOp<FWriteLeaderboardScores>(MoveTemp(Params));
131 Вызывает Operation->SetError(Errors::NotImplemented())
132 Возвращает Operation->GetHandle()
```

<a id="sym-545140"></a>

## UE::Online::FLeaderboardsCommon::WriteLeaderboardsByStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LeaderboardsCommon.cpp, строка 135 · function

```
void UE::Online::FLeaderboardsCommon::WriteLeaderboardsByStats(const FStatsUpdated & StatsUpdated)
```

AST · строки 135–156

```
137 Если (!bIsTitleManaged)
139   Завершает вызов без значения
142 Перебор — for (const FUserStats& UserStats : StatsUpdated.UpdateUsersStats)
144   Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
146     Если (LeaderboardDefinitions.Contains(StatPair.Key))
148       Объявляет — FWriteLeaderboardScores::Params WriteLeaderboardScoresParam;
149       Записывает в WriteLeaderboardScoresParam.LocalAccountId значение UserStats.AccountId
150       Записывает в WriteLeaderboardScoresParam.BoardName значение StatPair.Key
151       Записывает в WriteLeaderboardScoresParam.Score значение StatPair.Value.GetInt64()
152       Вызывает WriteLeaderboardScores(MoveTemp(WriteLeaderboardScoresParam))
```

<a id="sym-545141"></a>

## UE::Online::FLobbiesCommon::FLobbiesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 10 · function

```
UE::Online::FLobbiesCommon::FLobbiesCommon(FOnlineServicesCommon & InServices)
```

AST · строки 10–14

```
11 Инициализирует — : TOnlineComponent(TEXT("Lobbies"), InServices) , SchemaRegistry(MakeShared<FSchemaRegistry>())
13 Пустое тело функции.
```

<a id="sym-545142"></a>

## UE::Online::FLobbiesCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 16 · function

```
void UE::Online::FLobbiesCommon::Initialize()
```

AST · строки 16–27

```
18 Вызывает TOnlineComponent<ILobbies>::Initialize()
20 Объявляет — FSchemaRegistryDescriptorConfig SchemaConfig;
21 Вызывает LoadConfig(SchemaConfig)
23 Если (!SchemaRegistry->ParseConfig(SchemaConfig))
25   Вызывает UE_LOGF(LogOnlineServices, Error, "[FLobbiesCommon::Initialize] Failed to initialize schema registry")
```

<a id="sym-545143"></a>

## UE::Online::FLobbiesCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 29 · function

```
void UE::Online::FLobbiesCommon::RegisterCommands()
```

AST · строки 29–54

```
31 Вызывает TOnlineComponent<ILobbies>::RegisterCommands()
33 Вызывает RegisterCommand(&FLobbiesCommon::CreateLobby)
34 Вызывает RegisterCommand(&FLobbiesCommon::FindLobbies)
35 Вызывает RegisterCommand(&FLobbiesCommon::RestoreLobbies)
36 Вызывает RegisterCommand(&FLobbiesCommon::JoinLobby)
37 Вызывает RegisterCommand(&FLobbiesCommon::LeaveLobby)
38 Вызывает RegisterCommand(&FLobbiesCommon::InviteLobbyMember)
39 Вызывает RegisterCommand(&FLobbiesCommon::DeclineLobbyInvitation)
40 Вызывает RegisterCommand(&FLobbiesCommon::KickLobbyMember)
41 Вызывает RegisterCommand(&FLobbiesCommon::PromoteLobbyMember)
42 Вызывает RegisterCommand(&FLobbiesCommon::ModifyLobbySchema)
43 Вызывает RegisterCommand(&FLobbiesCommon::ModifyLobbyJoinPolicy)
44 Вызывает RegisterCommand(&FLobbiesCommon::ModifyLobbyAttributes)
45 Вызывает RegisterCommand(&FLobbiesCommon::ModifyLobbyMemberAttributes)
46 Вызывает RegisterCommand(&FLobbiesCommon::GetPresenceLobby)
47 Вызывает RegisterCommand(&FLobbiesCommon::IsPresenceLobby)
48 Вызывает RegisterCommand(&FLobbiesCommon::GetJoinedLobbies)
49 Вызывает RegisterCommand(&FLobbiesCommon::GetReceivedInvitations)
51 Ветка препроцессора — #if LOBBIES_FUNCTIONAL_TEST_ENABLED
52   Вызывает RegisterCommand(&FLobbiesCommon::FunctionalTest)
```

<a id="sym-545144"></a>

## UE::Online::FLobbiesCommon::CreateLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 56 · function

```
TOnlineAsyncOpHandle<FCreateLobby> UE::Online::FLobbiesCommon::CreateLobby(FCreateLobby::Params && Params)
```

AST · строки 56–61

```
58 Объявляет — TOnlineAsyncOpRef<FCreateLobby> Operation = GetOp<FCreateLobby>(MoveTemp(Params));
59 Вызывает Operation->SetError(Errors::NotImplemented())
60 Возвращает Operation->GetHandle()
```

<a id="sym-545145"></a>

## UE::Online::FLobbiesCommon::FindLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 63 · function

```
TOnlineAsyncOpHandle<FFindLobbies> UE::Online::FLobbiesCommon::FindLobbies(FFindLobbies::Params && Params)
```

AST · строки 63–68

```
65 Объявляет — TOnlineAsyncOpRef<FFindLobbies> Operation = GetOp<FFindLobbies>(MoveTemp(Params));
66 Вызывает Operation->SetError(Errors::NotImplemented())
67 Возвращает Operation->GetHandle()
```

<a id="sym-545146"></a>

## UE::Online::FLobbiesCommon::RestoreLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 70 · function

```
TOnlineAsyncOpHandle<FRestoreLobbies> UE::Online::FLobbiesCommon::RestoreLobbies(FRestoreLobbies::Params && Params)
```

AST · строки 70–75

```
72 Объявляет — TOnlineAsyncOpRef<FRestoreLobbies> Operation = GetOp<FRestoreLobbies>(MoveTemp(Params));
73 Вызывает Operation->SetError(Errors::NotImplemented())
74 Возвращает Operation->GetHandle()
```

<a id="sym-545147"></a>

## UE::Online::FLobbiesCommon::JoinLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 77 · function

```
TOnlineAsyncOpHandle<FJoinLobby> UE::Online::FLobbiesCommon::JoinLobby(FJoinLobby::Params && Params)
```

AST · строки 77–82

```
79 Объявляет — TOnlineAsyncOpRef<FJoinLobby> Operation = GetOp<FJoinLobby>(MoveTemp(Params));
80 Вызывает Operation->SetError(Errors::NotImplemented())
81 Возвращает Operation->GetHandle()
```

<a id="sym-545148"></a>

## UE::Online::FLobbiesCommon::LeaveLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 84 · function

```
TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::FLobbiesCommon::LeaveLobby(FLeaveLobby::Params && Params)
```

AST · строки 84–89

```
86 Объявляет — TOnlineAsyncOpRef<FLeaveLobby> Operation = GetOp<FLeaveLobby>(MoveTemp(Params));
87 Вызывает Operation->SetError(Errors::NotImplemented())
88 Возвращает Operation->GetHandle()
```

<a id="sym-545149"></a>

## UE::Online::FLobbiesCommon::InviteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 91 · function

```
TOnlineAsyncOpHandle<FInviteLobbyMember> UE::Online::FLobbiesCommon::InviteLobbyMember(FInviteLobbyMember::Params && Params)
```

AST · строки 91–96

```
93 Объявляет — TOnlineAsyncOpRef<FInviteLobbyMember> Operation = GetOp<FInviteLobbyMember>(MoveTemp(Params));
94 Вызывает Operation->SetError(Errors::NotImplemented())
95 Возвращает Operation->GetHandle()
```

<a id="sym-545150"></a>

## UE::Online::FLobbiesCommon::DeclineLobbyInvitation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 98 · function

```
TOnlineAsyncOpHandle<FDeclineLobbyInvitation> UE::Online::FLobbiesCommon::DeclineLobbyInvitation(FDeclineLobbyInvitation::Params && Params)
```

AST · строки 98–103

```
100 Объявляет — TOnlineAsyncOpRef<FDeclineLobbyInvitation> Operation = GetOp<FDeclineLobbyInvitation>(MoveTemp(Params));
101 Вызывает Operation->SetError(Errors::NotImplemented())
102 Возвращает Operation->GetHandle()
```

<a id="sym-545151"></a>

## UE::Online::FLobbiesCommon::KickLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 105 · function

```
TOnlineAsyncOpHandle<FKickLobbyMember> UE::Online::FLobbiesCommon::KickLobbyMember(FKickLobbyMember::Params && Params)
```

AST · строки 105–110

```
107 Объявляет — TOnlineAsyncOpRef<FKickLobbyMember> Operation = GetOp<FKickLobbyMember>(MoveTemp(Params));
108 Вызывает Operation->SetError(Errors::NotImplemented())
109 Возвращает Operation->GetHandle()
```

<a id="sym-545152"></a>

## UE::Online::FLobbiesCommon::PromoteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 112 · function

```
TOnlineAsyncOpHandle<FPromoteLobbyMember> UE::Online::FLobbiesCommon::PromoteLobbyMember(FPromoteLobbyMember::Params && Params)
```

AST · строки 112–117

```
114 Объявляет — TOnlineAsyncOpRef<FPromoteLobbyMember> Operation = GetOp<FPromoteLobbyMember>(MoveTemp(Params));
115 Вызывает Operation->SetError(Errors::NotImplemented())
116 Возвращает Operation->GetHandle()
```

<a id="sym-545153"></a>

## UE::Online::FLobbiesCommon::ModifyLobbySchema

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 119 · function

```
TOnlineAsyncOpHandle<FModifyLobbySchema> UE::Online::FLobbiesCommon::ModifyLobbySchema(FModifyLobbySchema::Params && Params)
```

AST · строки 119–124

```
121 Объявляет — TOnlineAsyncOpRef<FModifyLobbySchema> Operation = GetOp<FModifyLobbySchema>(MoveTemp(Params));
122 Вызывает Operation->SetError(Errors::NotImplemented())
123 Возвращает Operation->GetHandle()
```

<a id="sym-545154"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyJoinPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 126 · function

```
TOnlineAsyncOpHandle<FModifyLobbyJoinPolicy> UE::Online::FLobbiesCommon::ModifyLobbyJoinPolicy(FModifyLobbyJoinPolicy::Params && Params)
```

AST · строки 126–131

```
128 Объявляет — TOnlineAsyncOpRef<FModifyLobbyJoinPolicy> Operation = GetOp<FModifyLobbyJoinPolicy>(MoveTemp(Params));
129 Вызывает Operation->SetError(Errors::NotImplemented())
130 Возвращает Operation->GetHandle()
```

<a id="sym-545155"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 133 · function

```
TOnlineAsyncOpHandle<FModifyLobbyAttributes> UE::Online::FLobbiesCommon::ModifyLobbyAttributes(FModifyLobbyAttributes::Params && Params)
```

AST · строки 133–138

```
135 Объявляет — TOnlineAsyncOpRef<FModifyLobbyAttributes> Operation = GetOp<FModifyLobbyAttributes>(MoveTemp(Params));
136 Вызывает Operation->SetError(Errors::NotImplemented())
137 Возвращает Operation->GetHandle()
```

<a id="sym-545156"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyMemberAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 140 · function

```
TOnlineAsyncOpHandle<FModifyLobbyMemberAttributes> UE::Online::FLobbiesCommon::ModifyLobbyMemberAttributes(FModifyLobbyMemberAttributes::Params && Params)
```

AST · строки 140–145

```
142 Объявляет — TOnlineAsyncOpRef<FModifyLobbyMemberAttributes> Operation = GetOp<FModifyLobbyMemberAttributes>(MoveTemp(Params));
143 Вызывает Operation->SetError(Errors::NotImplemented())
144 Возвращает Operation->GetHandle()
```

<a id="sym-545157"></a>

## UE::Online::FLobbiesCommon::GetPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 147 · function

```
TOnlineResult<FGetPresenceLobby> UE::Online::FLobbiesCommon::GetPresenceLobby(FGetPresenceLobby::Params && Params)
```

AST · строки 147–183

```
149 Если (!Params.LocalAccountId.IsValid())
151   Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] Value of Params.LocalAccountId invalid.", UTF8_TO_TCHAR(__FUNCTION__))
152   Возвращает TOnlineResult<FGetPresenceLobby>(Errors::InvalidParams())
155 Если (const FLobbyId* PresenceLobbyId = PresenceLobbiesUserMap.Find(Params.LocalAccountId))
157   Объявляет — TOnlineResult<FGetJoinedLobbies> GetJoinedLobbiesResult = GetJoinedLobbies({ Params.LocalAccountId });
158   Если (GetJoinedLobbiesResult.IsOk())
160     Объявляет — const TArray<TSharedRef<const FLobby>>& JoinedLobbies = GetJoinedLobbiesResult.GetOkValue().Lobbies;
161     Перебор — for (const TSharedRef<const FLobby>& Lobby : JoinedLobbies)
163       Если (Lobby->LobbyId == *PresenceLobbyId)
165         Возвращает TOnlineResult<FGetPresenceLobby>({ Lobby })
169     Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] Presence Lobby was not found among Joined Lobbies", UTF8_TO_TCHAR(__FUNCTION__))
170     Возвращает TOnlineResult<FGetPresenceLobby>({ Errors::NotFound() })
172   Иначе
174     Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] GetJoinedLobbies was not successful", UTF8_TO_TCHAR(__FUNCTION__))
175     Возвращает TOnlineResult<FGetPresenceLobby>(GetJoinedLobbiesResult.GetErrorValue())
178 Иначе
180   Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] No data found for user [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
181   Возвращает TOnlineResult<FGetPresenceLobby>({ Errors::InvalidState() })
```

<a id="sym-545158"></a>

## UE::Online::FLobbiesCommon::IsPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 185 · function

```
TOnlineResult<FIsPresenceLobby> UE::Online::FLobbiesCommon::IsPresenceLobby(FIsPresenceLobby::Params && Params)
```

AST · строки 185–208

```
187 Если (!Params.LocalAccountId.IsValid())
189   Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] Value of Params.LocalAccountId invalid.", UTF8_TO_TCHAR(__FUNCTION__))
190   Возвращает TOnlineResult<FIsPresenceLobby>(Errors::InvalidParams())
193 Если (!Params.LobbyId.IsValid())
195   Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] Value of Params.LobbyId invalid.", UTF8_TO_TCHAR(__FUNCTION__))
196   Возвращает TOnlineResult<FIsPresenceLobby>(Errors::InvalidParams())
199 Если (const FLobbyId* PresenceLobbyId = PresenceLobbiesUserMap.Find(Params.LocalAccountId))
201   Возвращает TOnlineResult<FIsPresenceLobby>(FIsPresenceLobby::Result{ Params.LobbyId == (*PresenceLobbyId) })
203 Иначе
205   Вызывает UE_LOGF(LogTemp, Verbose, "[%ls] No data found for user [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
206   Возвращает TOnlineResult<FIsPresenceLobby>({ Errors::InvalidState() })
```

<a id="sym-545159"></a>

## UE::Online::FLobbiesCommon::GetJoinedLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 210 · function

```
TOnlineResult<FGetJoinedLobbies> UE::Online::FLobbiesCommon::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

AST · строки 210–213

```
212 Возвращает TOnlineResult<FGetJoinedLobbies>(Errors::NotImplemented())
```

<a id="sym-545160"></a>

## UE::Online::FLobbiesCommon::GetReceivedInvitations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 215 · function

```
TOnlineResult<FGetReceivedInvitations> UE::Online::FLobbiesCommon::GetReceivedInvitations(FGetReceivedInvitations::Params && Params)
```

AST · строки 215–218

```
217 Возвращает TOnlineResult<FGetReceivedInvitations>(Errors::NotImplemented())
```

<a id="sym-545161"></a>

## UE::Online::FLobbiesCommon::OnLobbyJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 220 · function

```
TOnlineEvent<void (const FLobbyJoined &)> UE::Online::FLobbiesCommon::OnLobbyJoined()
```

AST · строки 220–223

```
222 Возвращает LobbyEvents.OnLobbyJoined
```

<a id="sym-545162"></a>

## UE::Online::FLobbiesCommon::OnLobbyLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 225 · function

```
TOnlineEvent<void (const FLobbyLeft &)> UE::Online::FLobbiesCommon::OnLobbyLeft()
```

AST · строки 225–228

```
227 Возвращает LobbyEvents.OnLobbyLeft
```

<a id="sym-545163"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 230 · function

```
TOnlineEvent<void (const FLobbyMemberJoined &)> UE::Online::FLobbiesCommon::OnLobbyMemberJoined()
```

AST · строки 230–233

```
232 Возвращает LobbyEvents.OnLobbyMemberJoined
```

<a id="sym-545164"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 235 · function

```
TOnlineEvent<void (const FLobbyMemberLeft &)> UE::Online::FLobbiesCommon::OnLobbyMemberLeft()
```

AST · строки 235–238

```
237 Возвращает LobbyEvents.OnLobbyMemberLeft
```

<a id="sym-545165"></a>

## UE::Online::FLobbiesCommon::OnLobbyLeaderChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 240 · function

```
TOnlineEvent<void (const FLobbyLeaderChanged &)> UE::Online::FLobbiesCommon::OnLobbyLeaderChanged()
```

AST · строки 240–243

```
242 Возвращает LobbyEvents.OnLobbyLeaderChanged
```

<a id="sym-545166"></a>

## UE::Online::FLobbiesCommon::OnLobbySchemaChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 245 · function

```
TOnlineEvent<void (const FLobbySchemaChanged &)> UE::Online::FLobbiesCommon::OnLobbySchemaChanged()
```

AST · строки 245–248

```
247 Возвращает LobbyEvents.OnLobbySchemaChanged
```

<a id="sym-545167"></a>

## UE::Online::FLobbiesCommon::OnLobbyAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 250 · function

```
TOnlineEvent<void (const FLobbyAttributesChanged &)> UE::Online::FLobbiesCommon::OnLobbyAttributesChanged()
```

AST · строки 250–253

```
252 Возвращает LobbyEvents.OnLobbyAttributesChanged
```

<a id="sym-545168"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 255 · function

```
TOnlineEvent<void (const FLobbyMemberAttributesChanged &)> UE::Online::FLobbiesCommon::OnLobbyMemberAttributesChanged()
```

AST · строки 255–258

```
257 Возвращает LobbyEvents.OnLobbyMemberAttributesChanged
```

<a id="sym-545169"></a>

## UE::Online::FLobbiesCommon::OnLobbyInvitationAdded

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 260 · function

```
TOnlineEvent<void (const FLobbyInvitationAdded &)> UE::Online::FLobbiesCommon::OnLobbyInvitationAdded()
```

AST · строки 260–263

```
262 Возвращает LobbyEvents.OnLobbyInvitationAdded
```

<a id="sym-545170"></a>

## UE::Online::FLobbiesCommon::OnLobbyInvitationRemoved

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 265 · function

```
TOnlineEvent<void (const FLobbyInvitationRemoved &)> UE::Online::FLobbiesCommon::OnLobbyInvitationRemoved()
```

AST · строки 265–268

```
267 Возвращает LobbyEvents.OnLobbyInvitationRemoved
```

<a id="sym-545171"></a>

## UE::Online::FLobbiesCommon::OnUILobbyJoinRequested

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 270 · function

```
TOnlineEvent<void (const FUILobbyJoinRequested &)> UE::Online::FLobbiesCommon::OnUILobbyJoinRequested()
```

AST · строки 270–273

```
272 Возвращает LobbyEvents.OnUILobbyJoinRequested
```

<a id="sym-545172"></a>

## UE::Online::FLobbiesCommon::FunctionalTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommon.cpp, строка 276 · function

```
TOnlineAsyncOpHandle<FFunctionalTestLobbies> UE::Online::FLobbiesCommon::FunctionalTest(FFunctionalTestLobbies::Params && Params)
```

AST · строки 276–287

```
278 Объявляет — IAuth* AuthInterface = Services.Get<IAuth>();
279 Если (!AuthInterface)
281   Объявляет — TOnlineAsyncOpRef<FFunctionalTestLobbies> Operation = GetOp<FFunctionalTestLobbies>(MoveTemp(Params));
282   Вызывает Operation->SetError(Errors::MissingInterface())
283   Возвращает Operation->GetHandle()
286 Возвращает RunLobbyFunctionalTest(*AuthInterface, *this, LobbyEvents)
```

<a id="sym-545173"></a>

## UE::Online::FLobbyEventCapture::UE_NONCOPYABLE

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 15 · prototype

```
UE::Online::FLobbyEventCapture::UE_NONCOPYABLE(FLobbyEventCapture)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-545174"></a>

## UE::Online::FLobbyEventCapture::FLobbyEventCapture

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 17 · function

```
UE::Online::FLobbyEventCapture::FLobbyEventCapture(FLobbyEvents & LobbyEvents)
```

AST · строки 17–29

```
18 Инициализирует — : LobbyJoinedHandle(LobbyEvents.OnLobbyJoined.Add(this, &FLobbyEventCapture::OnLobbyJoined)) , LobbyLeftHandle(LobbyEvents.OnLobbyLeft.Add(this, &FLobbyEventCapture::OnLobbyLeft)) , LobbyMemberJoinedHandle(LobbyEvents.OnLobbyMemberJoined.Add(this, &FLobbyEventCapture::OnLobbyMemberJoined)) , LobbyMemberLeftHandle(LobbyEvents.OnLobbyMemberLeft.Add(this, &FLobbyEventCapture::OnLobbyMemberLeft)) , LobbyLeaderChangedHandle(LobbyEvents.OnLobbyLeaderChanged.Add(this, &FLobbyEventCapture::OnLobbyLeaderChanged)) , LobbySchemaChangedHandle(LobbyEvents.OnLobbySchemaChanged.Add(this, &FLobbyEventCapture::OnLobbySchemaChanged)) , LobbyAttributesChangedHandle(LobbyEvents.OnLobbyAttributesChanged.Add(this, &FLobbyEventCapture::OnLobbyAttributesChanged)) , LobbyMemberAttributesChangedHandle(LobbyEvents.OnLobbyMemberAttributesChanged.Add(this, &FLobbyEventCapture::OnLobbyMemberAttributesChanged)) , LobbyInvitationAddedHandle(LobbyEvents.OnLobbyInvitationAdded.Add(this, &FLobbyEventCapture::OnLobbyInvitationAdded)) , LobbyInvitationRemovedHandle(LobbyEvents.OnLobbyInvitationRemoved.Add(this, &FLobbyEventCapture::OnLobbyInvitationRemoved))
28 Пустое тело функции.
```

<a id="sym-545175"></a>

## UE::Online::FLobbyEventCapture::Empty

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 31 · function

```
void UE::Online::FLobbyEventCapture::Empty()
```

AST · строки 31–45

```
33 Вызывает LobbyJoined.Empty()
34 Вызывает LobbyLeft.Empty()
35 Вызывает LobbyMemberJoined.Empty()
36 Вызывает LobbyMemberLeft.Empty()
37 Вызывает LobbyLeaderChanged.Empty()
38 Вызывает LobbySchemaChanged.Empty()
39 Вызывает LobbyAttributesChanged.Empty()
40 Вызывает LobbyMemberAttributesChanged.Empty()
41 Вызывает LobbyInvitationAdded.Empty()
42 Вызывает LobbyInvitationRemoved.Empty()
43 Записывает в NextIndex значение 0
44 Записывает в TotalNotificationsReceived значение 0
```

<a id="sym-545176"></a>

## UE::Online::FLobbyEventCapture::GetTotalNotificationsReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 47 · function

```
uint32 UE::Online::FLobbyEventCapture::GetTotalNotificationsReceived() const
```

AST · строки 47–50

```
49 Возвращает TotalNotificationsReceived
```

<a id="sym-545177"></a>

## UE::Online::FLobbyEventCapture::AddEvent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 72 · function

```
void UE::Online::FLobbyEventCapture::AddEvent(ContainerType & Container,const NotificationType & Notification)
```

AST · строки 72–76

```
74 Вызывает Container.Add({Notification, NextIndex++})
75 Операция — ++TotalNotificationsReceived
```

<a id="sym-545178"></a>

## UE::Online::FLobbyEventCapture::OnLobbyJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 78 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyJoined(const FLobbyJoined & Notification)
```

Передаёт управление AddEvent с аргументами LobbyJoined, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает AddEvent(LobbyJoined, Notification)
```

<a id="sym-545179"></a>

## UE::Online::FLobbyEventCapture::OnLobbyLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 79 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyLeft(const FLobbyLeft & Notification)
```

Передаёт управление AddEvent с аргументами LobbyLeft, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает AddEvent(LobbyLeft, Notification)
```

<a id="sym-545180"></a>

## UE::Online::FLobbyEventCapture::OnLobbyMemberJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 80 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyMemberJoined(const FLobbyMemberJoined & Notification)
```

Передаёт управление AddEvent с аргументами LobbyMemberJoined, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает AddEvent(LobbyMemberJoined, Notification)
```

<a id="sym-545181"></a>

## UE::Online::FLobbyEventCapture::OnLobbyMemberLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 81 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyMemberLeft(const FLobbyMemberLeft & Notification)
```

Передаёт управление AddEvent с аргументами LobbyMemberLeft, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает AddEvent(LobbyMemberLeft, Notification)
```

<a id="sym-545182"></a>

## UE::Online::FLobbyEventCapture::OnLobbyLeaderChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 82 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyLeaderChanged(const FLobbyLeaderChanged & Notification)
```

Передаёт управление AddEvent с аргументами LobbyLeaderChanged, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает AddEvent(LobbyLeaderChanged, Notification)
```

<a id="sym-545183"></a>

## UE::Online::FLobbyEventCapture::OnLobbySchemaChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 83 · function

```
void UE::Online::FLobbyEventCapture::OnLobbySchemaChanged(const FLobbySchemaChanged & Notification)
```

Передаёт управление AddEvent с аргументами LobbySchemaChanged, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает AddEvent(LobbySchemaChanged, Notification)
```

<a id="sym-545184"></a>

## UE::Online::FLobbyEventCapture::OnLobbyAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 84 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyAttributesChanged(const FLobbyAttributesChanged & Notification)
```

Передаёт управление AddEvent с аргументами LobbyAttributesChanged, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает AddEvent(LobbyAttributesChanged, Notification)
```

<a id="sym-545185"></a>

## UE::Online::FLobbyEventCapture::OnLobbyMemberAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 85 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyMemberAttributesChanged(const FLobbyMemberAttributesChanged & Notification)
```

Передаёт управление AddEvent с аргументами LobbyMemberAttributesChanged, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает AddEvent(LobbyMemberAttributesChanged, Notification)
```

<a id="sym-545186"></a>

## UE::Online::FLobbyEventCapture::OnLobbyInvitationAdded

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 86 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyInvitationAdded(const FLobbyInvitationAdded & Notification)
```

Передаёт управление AddEvent с аргументами LobbyInvitationAdded, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает AddEvent(LobbyInvitationAdded, Notification)
```

<a id="sym-545187"></a>

## UE::Online::FLobbyEventCapture::OnLobbyInvitationRemoved

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 87 · function

```
void UE::Online::FLobbyEventCapture::OnLobbyInvitationRemoved(const FLobbyInvitationRemoved & Notification)
```

Передаёт управление AddEvent с аргументами LobbyInvitationRemoved, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает AddEvent(LobbyInvitationRemoved, Notification)
```

<a id="sym-545188"></a>

## UE::Online::FClientLobbyDataTest::RunTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 110 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FClientLobbyDataTest,"System.Engine.Online.ClientLobbyDataTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::Online::FClientLobbyDataTest::RunTest(const FString & Parameters)
```

AST · строки 110–1345

```
112 Объявляет — FSchemaId LobbySchemaId1 = TEXT("Lobby1");
113 Объявляет — FSchemaId LobbySchemaId2 = TEXT("Lobby2");
114 Объявляет — FSchemaCategoryId LobbyCategoryId = TEXT("Lobby");
115 Объявляет — FSchemaCategoryId LobbyMemberCategoryId = TEXT("LobbyMember");
116 Объявляет — FSchemaServiceDescriptorId LobbyServiceDescriptorId = TEXT("LobbyServiceDescriptor");
117 Объявляет — FSchemaServiceAttributeId LobbyServiceAttributeId1 = TEXT("LobbyServiceAttributeId1");
118 Объявляет — FSchemaServiceAttributeId LobbyServiceAttributeId2 = TEXT("LobbyServiceAttributeId2");
119 Объявляет — FSchemaServiceAttributeId LobbyServiceAttributeId3 = TEXT("LobbyServiceAttributeId3");
120 Объявляет — FSchemaServiceDescriptorId LobbyMemberServiceDescriptorId = TEXT("LobbyMemberServiceDescriptor");
121 Объявляет — FSchemaServiceAttributeId LobbyMemberServiceAttributeId1 = TEXT("LobbyMemberServiceAttributeId1");
122 Объявляет — FSchemaServiceAttributeId LobbyMemberServiceAttributeId2 = TEXT("LobbyMemberServiceAttributeId2");
123 Объявляет — const TArray<ESchemaServiceAttributeSupportedTypeFlags> AllSupportedServiceAttributeTypes = { ESchemaServiceAttributeSupportedTypeFlags::Bool, ESchemaServiceAttributeSupportedTypeFlags::Int64, ESchemaServiceAttributeSupportedTypeFlags::Double, ESchemaServiceAttributeSupportedTypeFlags::String };
128 Объявляет — const TArray<ESchemaServiceAttributeFlags> AllSupportedServiceAttributeFlags = { ESchemaServiceAttributeFlags::Searchable, ESchemaServiceAttributeFlags::Public, ESchemaServiceAttributeFlags::Private };
133 Объявляет — FSchemaAttributeId SchemaCompatibilityAttributeId = TEXT("SchemaCompatibilityAttribute");
134 Объявляет — FSchemaAttributeId LobbyAttributeId1 = TEXT("LobbyAttribute1");
135 Объявляет — FSchemaAttributeId LobbyAttributeId2 = TEXT("LobbyAttribute2");
136 Объявляет — FSchemaAttributeId LobbyMemberAttributeId1 = TEXT("LobbyMemberAttribute1");
137 Объявляет — FSchemaAttributeId LobbyMemberAttributeId2 = TEXT("LobbyMemberAttribute2");
139 Объявляет — FSchemaRegistryDescriptorConfig SchemaConfig;
140 Вызывает SchemaConfig.SchemaDescriptors.Add({ LobbyBaseSchemaId, FSchemaId(), { LobbyCategoryId, LobbyMemberCategoryId } })
141 Вызывает SchemaConfig.SchemaCategoryDescriptors.Add({ LobbyCategoryId, LobbyServiceDescriptorId })
142 Вызывает SchemaConfig.SchemaCategoryDescriptors.Add({ LobbyMemberCategoryId, LobbyMemberServiceDescriptorId })
143 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbyBaseSchemaId, LobbyCategoryId, { SchemaCompatibilityAttributeId } })
144 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbyBaseSchemaId, LobbyMemberCategoryId, {} })
145 Вызывает SchemaConfig.SchemaAttributeDescriptors.Add({ SchemaCompatibilityAttributeId, ESchemaAttributeType::Int64, { ESchemaAttributeFlags::Public, ESchemaAttributeFlags::SchemaCompatibilityId }, 0, 0 })
147 Вызывает SchemaConfig.SchemaDescriptors.Add({ LobbySchemaId1, LobbyBaseSchemaId })
148 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbySchemaId1, LobbyCategoryId, { LobbyAttributeId1, LobbyAttributeId2 } })
149 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbySchemaId1, LobbyMemberCategoryId, { LobbyMemberAttributeId1, LobbyMemberAttributeId2 } })
151 Вызывает SchemaConfig.SchemaDescriptors.Add({ LobbySchemaId2, LobbyBaseSchemaId })
152 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbySchemaId2, LobbyCategoryId, { LobbyAttributeId1, LobbyAttributeId2 } })
153 Вызывает SchemaConfig.SchemaCategoryAttributeDescriptors.Add({ LobbySchemaId2, LobbyMemberCategoryId, { LobbyMemberAttributeId1, LobbyMemberAttributeId2 } })
155 Вызывает SchemaConfig.SchemaAttributeDescriptors.Add({ LobbyAttributeId1, ESchemaAttributeType::String, { ESchemaAttributeFlags::Public }, 0, 64 })
156 Вызывает SchemaConfig.SchemaAttributeDescriptors.Add({ LobbyAttributeId2, ESchemaAttributeType::String, { ESchemaAttributeFlags::Public }, 0, 64 })
157 Вызывает SchemaConfig.SchemaAttributeDescriptors.Add({ LobbyMemberAttributeId1, ESchemaAttributeType::String, { ESchemaAttributeFlags::Public }, 0, 64 })
158 Вызывает SchemaConfig.SchemaAttributeDescriptors.Add({ LobbyMemberAttributeId2, ESchemaAttributeType::String, { ESchemaAttributeFlags::Public }, 0, 64 })
160 Вызывает SchemaConfig.ServiceDescriptors.Add({ LobbyServiceDescriptorId, { LobbyServiceAttributeId1, LobbyServiceAttributeId2, LobbyServiceAttributeId3 } })
161 Вызывает SchemaConfig.ServiceAttributeDescriptors.Add({ LobbyServiceAttributeId1, AllSupportedServiceAttributeTypes, AllSupportedServiceAttributeFlags, 64 })
162 Вызывает SchemaConfig.ServiceAttributeDescriptors.Add({ LobbyServiceAttributeId2, AllSupportedServiceAttributeTypes, AllSupportedServiceAttributeFlags, 64 })
163 Вызывает SchemaConfig.ServiceAttributeDescriptors.Add({ LobbyServiceAttributeId3, AllSupportedServiceAttributeTypes, AllSupportedServiceAttributeFlags, 64 })
164 Вызывает SchemaConfig.ServiceDescriptors.Add({ LobbyMemberServiceDescriptorId, { LobbyMemberServiceAttributeId1, LobbyMemberServiceAttributeId2 } })
165 Вызывает SchemaConfig.ServiceAttributeDescriptors.Add({ LobbyMemberServiceAttributeId1, AllSupportedServiceAttributeTypes, AllSupportedServiceAttributeFlags, 64 })
166 Вызывает SchemaConfig.ServiceAttributeDescriptors.Add({ LobbyMemberServiceAttributeId2, AllSupportedServiceAttributeTypes, AllSupportedServiceAttributeFlags, 64 })
168 Объявляет — TSharedRef<FSchemaRegistry> SchemaRegistry = MakeShared<FSchemaRegistry>();
169 Вызывает UTEST_TRUE("Schema config parsed successfully.", SchemaRegistry->ParseConfig(SchemaConfig))
171 Объявляет — TSharedPtr<const FSchemaDefinition> LobbySchemaDefinition = SchemaRegistry->GetDefinition(LobbySchemaId1);
172 Вызывает UTEST_NOT_NULL("Lobby schema definition exists.", LobbySchemaDefinition.Get())
174 Объявляет — FSchemaVariant SchemaCompatibilityAttributeValue(LobbySchemaDefinition->CompatibilityId);
175 Объявляет — FSchemaVariant LobbyAttribute1Value1(TEXT("Attribute1-Value1"));
176 Объявляет — FSchemaVariant LobbyAttribute1Value2(TEXT("Attribute1-Value2"));
177 Объявляет — FSchemaVariant LobbyAttribute2Value1(TEXT("Attribute2-Value1"));
178 Объявляет — FSchemaVariant LobbyAttribute2Value2(TEXT("Attribute2-Value2"));
179 Объявляет — FSchemaVariant LobbyMemberAttribute1Value1(TEXT("MemberAttribute1-Value1"));
180 Объявляет — FSchemaVariant LobbyMemberAttribute1Value2(TEXT("MemberAttribute1-Value2"));
181 Объявляет — FSchemaVariant LobbyMemberAttribute2Value1(TEXT("MemberAttribute2-Value1"));
182 Объявляет — FSchemaVariant LobbyMemberAttribute2Value2(TEXT("MemberAttribute2-Value2"));
186 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
187 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
188 Объявляет — int32 LobbyMaxMembers = 5;
189 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
191 Объявляет — FLobbyEvents LobbyEvents;
192 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
193 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
194 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
198 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
200 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
201 Записывает в MemberSnapshot.AccountId значение User1
202 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
205 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
206 Записывает в MemberSnapshot.AccountId значение User2
209 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
210 Записывает в LobbySnapshot.OwnerAccountId значение User1
211 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
212 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
213 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
214 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
215 Записывает в LobbySnapshot.Members значение {User1, User2}
217 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
218 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons)});
219 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
221 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
222 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
227 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
228 Вызывает UTEST_EQUAL("Verify lobby owner.", ClientData.GetPublicData().OwnerAccountId, User1)
229 Вызывает UTEST_EQUAL("Verify lobby schema.", ClientData.GetPublicData().SchemaId, LobbySchemaId1)
230 Вызывает UTEST_EQUAL("Verify lobby max members.", ClientData.GetPublicData().MaxMembers, LobbyMaxMembers)
231 Вызывает UTEST_EQUAL("Verify lobby join policy.", ClientData.GetPublicData().JoinPolicy, LobbyJoinPolicy)
232 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 1)
233 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Find(LobbyAttributeId1))
234 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes[LobbyAttributeId1], LobbyAttribute1Value1)
235 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 2)
236 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User1))
237 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members[User1]->AccountId, User1)
238 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User2))
239 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members[User2]->AccountId, User2)
240 Вызывает UTEST_EQUAL("Verify lobby member attributes.", ClientData.GetPublicData().Members[User1]->Attributes.Num(), 1)
241 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", ClientData.GetPublicData().Members[User1]->Attributes.Find(LobbyMemberAttributeId1))
242 Вызывает UTEST_EQUAL("Verify lobby member attributes.", ClientData.GetPublicData().Members[User1]->Attributes[LobbyMemberAttributeId1], LobbyMemberAttribute1Value1)
247 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
248 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
249 Записывает в LobbySnapshot.OwnerAccountId значение User2
250 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
251 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
252 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
253 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
254 Записывает в LobbySnapshot.Members значение {User1, User2}
256 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
257 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
258 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
260 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
261 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
266 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
267 Вызывает UTEST_EQUAL("Verify lobby owner.", ClientData.GetPublicData().OwnerAccountId, User2)
268 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 1)
269 Объявляет — const FSchemaVariant* LobbyAttribute1 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId1);
270 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute1)
271 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute1, LobbyAttribute1Value1)
272 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 2)
273 Объявляет — const TSharedRef<const FLobbyMember>* User1Data = ClientData.GetPublicData().Members.Find(User1);
274 Вызывает UTEST_NOT_NULL("Verify lobby members.", User1Data)
275 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User2))
276 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User1Data)->Attributes.Num(), 1)
277 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId1);
278 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute1)
279 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
284 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
286 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
287 Записывает в MemberSnapshot.AccountId значение User1
288 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
289 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId2, LobbyMemberAttribute2Value1)
292 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
293 Записывает в MemberSnapshot.AccountId значение User2
296 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
297 Записывает в LobbySnapshot.OwnerAccountId значение User2
298 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
299 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
300 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
301 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
302 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId3, LobbyAttribute2Value1)
303 Записывает в LobbySnapshot.Members значение { User1, User2 }
305 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
306 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
307 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
309 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
310 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
316 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
317 Вызывает UTEST_EQUAL("Verify lobby owner.", ClientData.GetPublicData().OwnerAccountId, User2)
318 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 2)
319 Объявляет — const FSchemaVariant* LobbyAttribute1 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId1);
320 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute1)
321 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute1, LobbyAttribute1Value1)
322 Объявляет — const FSchemaVariant* LobbyAttribute2 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId2);
323 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute2)
324 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute2, LobbyAttribute2Value1)
325 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 2)
326 Объявляет — const TSharedRef<const FLobbyMember>* User1Data = ClientData.GetPublicData().Members.Find(User1);
327 Вызывает UTEST_NOT_NULL("Verify lobby members.", User1Data)
328 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User1Data)->Attributes.Num(), 2)
329 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId1);
330 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute1)
331 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
332 Объявляет — const FSchemaVariant* LobbyMemberAttribute2 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId2);
333 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute2)
334 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute2, LobbyMemberAttribute2Value1)
335 Объявляет — const TSharedRef<const FLobbyMember>* User2Data = ClientData.GetPublicData().Members.Find(User2);
336 Вызывает UTEST_NOT_NULL("Verify lobby members.", User2Data)
337 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User2Data)->Attributes.Num(), 0)
342 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
344 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
345 Записывает в MemberSnapshot.AccountId значение User1
346 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
347 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId2, LobbyMemberAttribute2Value2)
350 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
351 Записывает в MemberSnapshot.AccountId значение User2
354 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
355 Записывает в LobbySnapshot.OwnerAccountId значение User2
356 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
357 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
358 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
359 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
360 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId3, LobbyAttribute2Value2)
361 Записывает в LobbySnapshot.Members значение { User1, User2 }
363 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
364 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
365 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
367 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
368 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
374 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
375 Вызывает UTEST_EQUAL("Verify lobby owner.", ClientData.GetPublicData().OwnerAccountId, User2)
376 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 2)
377 Объявляет — const FSchemaVariant* LobbyAttribute1 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId1);
378 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute1)
379 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute1, LobbyAttribute1Value1)
380 Объявляет — const FSchemaVariant* LobbyAttribute2 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId2);
381 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute2)
382 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute2, LobbyAttribute2Value2)
383 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 2)
384 Объявляет — const TSharedRef<const FLobbyMember>* User1Data = ClientData.GetPublicData().Members.Find(User1);
385 Вызывает UTEST_NOT_NULL("Verify lobby members.", User1Data)
386 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User1Data)->Attributes.Num(), 2)
387 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId1);
388 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute1)
389 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
390 Объявляет — const FSchemaVariant* LobbyMemberAttribute2 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId2);
391 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute2)
392 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute2, LobbyMemberAttribute2Value2)
393 Объявляет — const TSharedRef<const FLobbyMember>* User2Data = ClientData.GetPublicData().Members.Find(User2);
394 Вызывает UTEST_NOT_NULL("Verify lobby members.", User2Data)
395 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User2Data)->Attributes.Num(), 0)
400 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
402 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
403 Записывает в MemberSnapshot.AccountId значение User1
404 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
407 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
408 Записывает в MemberSnapshot.AccountId значение User2
411 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
412 Записывает в LobbySnapshot.OwnerAccountId значение User2
413 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
414 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
415 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
416 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
417 Записывает в LobbySnapshot.Members значение { User1, User2 }
419 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
420 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
421 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
423 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
424 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
430 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
431 Вызывает UTEST_EQUAL("Verify lobby owner.", ClientData.GetPublicData().OwnerAccountId, User2)
432 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 1)
433 Объявляет — const FSchemaVariant* LobbyAttribute1 = ClientData.GetPublicData().Attributes.Find(LobbyAttributeId1);
434 Вызывает UTEST_NOT_NULL("Verify lobby attributes.", LobbyAttribute1)
435 Вызывает UTEST_EQUAL("Verify lobby attributes.", *LobbyAttribute1, LobbyAttribute1Value1)
436 Объявляет — const TSharedRef<const FLobbyMember>* User1Data = ClientData.GetPublicData().Members.Find(User1);
437 Вызывает UTEST_NOT_NULL("Verify lobby members.", User1Data)
438 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User1Data)->Attributes.Num(), 1)
439 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = (*User1Data)->Attributes.Find(LobbyMemberAttributeId1);
440 Вызывает UTEST_NOT_NULL("Verify lobby member attributes.", LobbyMemberAttribute1)
441 Вызывает UTEST_EQUAL("Verify lobby member attributes.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
442 Объявляет — const TSharedRef<const FLobbyMember>* User2Data = ClientData.GetPublicData().Members.Find(User2);
443 Вызывает UTEST_NOT_NULL("Verify lobby members.", User2Data)
444 Вызывает UTEST_EQUAL("Verify lobby member attributes.", (*User2Data)->Attributes.Num(), 0)
449 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
451 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
452 Записывает в MemberSnapshot.AccountId значение User1
455 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
456 Записывает в LobbySnapshot.OwnerAccountId значение User1
457 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
458 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
459 Записывает в LobbySnapshot.Members значение {User1}
461 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
462 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
463 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
465 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
466 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
471 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
472 Вызывает UTEST_EQUAL("Verify lobby attributes.", ClientData.GetPublicData().Attributes.Num(), 0)
473 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 1)
474 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User1))
475 Вызывает UTEST_EQUAL("Verify lobby member attributes.", ClientData.GetPublicData().Members[User1]->Attributes.Num(), 0)
481 Объявляет — FLobbyEvents LobbyEvents;
482 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
483 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
484 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
486 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
487 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
488 Объявляет — int32 LobbyMaxMembers = 5;
489 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
493 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
495 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
496 Записывает в MemberSnapshot.AccountId значение User1
497 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
500 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
501 Записывает в MemberSnapshot.AccountId значение User2
504 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
505 Записывает в LobbySnapshot.OwnerAccountId значение User1
506 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
507 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
508 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
509 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
510 Записывает в LobbySnapshot.Members значение {User1, User2}
512 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
513 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
514 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
516 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
517 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
522 Вызывает UTEST_EQUAL("Snapshot does not trigger any events.", EventCapture.GetTotalNotificationsReceived(), 0)
523 Вызывает UTEST_EQUAL("Verify lobby members.", ClientData.GetPublicData().Members.Num(), 2)
524 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User1))
525 Вызывает UTEST_NOT_NULL("Verify lobby members.", ClientData.GetPublicData().Members.Find(User2))
530 Вызывает EventCapture.Empty()
532 Объявляет — FLobbyClientChanges LobbyChanges;
533 Записывает в LobbyChanges.MemberAttributes значение FLobbyClientMemberAttributeChanges()
534 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
535 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
537 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
538 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
543 Вызывает UTEST_EQUAL("Check lobby and member joined events were received.", EventCapture.GetTotalNotificationsReceived(), 3)
544 Вызывает UTEST_EQUAL("Check lobby joined event received.", EventCapture.LobbyJoined.Num(), 1)
545 Вызывает UTEST_EQUAL("Check lobby joined event received first.", EventCapture.LobbyJoined[0].GlobalIndex, 0)
546 Вызывает UTEST_EQUAL("Check lobby joined event is valid.", EventCapture.LobbyJoined[0].Notification.Lobby, ClientData.GetPublicDataPtr())
547 Вызывает UTEST_EQUAL("Check member joined events received.", EventCapture.LobbyMemberJoined.Num(), 2)
548 Вызывает UTEST_EQUAL("Check member joined event is valid.", EventCapture.LobbyMemberJoined[0].Notification.Lobby, ClientData.GetPublicDataPtr())
549 Вызывает UTEST_TRUE("Check member joined event is valid.", EventCapture.LobbyMemberJoined[0].Notification.Member->AccountId.IsValid())
554 Вызывает EventCapture.Empty()
556 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
558 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
559 Записывает в MemberSnapshot.AccountId значение User1
560 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
563 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
564 Записывает в LobbySnapshot.OwnerAccountId значение User2
565 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
566 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
567 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
568 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
569 Записывает в LobbySnapshot.Members значение {User1, User2}
571 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
572 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
573 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
575 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
576 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
581 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 1)
582 Вызывает UTEST_EQUAL("Check LobbySchemaChanged is valid.", EventCapture.LobbySchemaChanged.Num(), 0)
583 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged.Num(), 1)
584 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
585 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged[0].Notification.Leader->AccountId, User2)
590 Вызывает EventCapture.Empty()
592 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
594 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
595 Записывает в MemberSnapshot.AccountId значение User1
596 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
597 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId2, LobbyMemberAttribute2Value1)
600 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
601 Записывает в LobbySnapshot.OwnerAccountId значение User2
602 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
603 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
604 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
605 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
606 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId3, LobbyAttribute2Value1)
607 Записывает в LobbySnapshot.Members значение { User1, User2 }
609 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
610 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
611 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
613 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
614 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
620 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
621 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
622 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
623 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 1)
624 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
625 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
626 Объявляет — const FSchemaVariant* LobbyAttribute2 = EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Find(LobbyAttributeId2);
627 Вызывает UTEST_NOT_NULL("Check LobbyAttributesChanged is valid.", LobbyAttribute2)
628 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", *LobbyAttribute2, LobbyAttribute2Value1)
629 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
630 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
631 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
632 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 1)
633 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
634 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
635 Объявляет — const FSchemaVariant* LobbyMemberAttribute2 = EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Find(LobbyMemberAttributeId2);
636 Вызывает UTEST_NOT_NULL("Check LobbyMemberAttributesChanged is valid.", LobbyMemberAttribute2)
637 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", *LobbyMemberAttribute2, LobbyMemberAttribute2Value1)
642 Вызывает EventCapture.Empty()
644 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
646 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
647 Записывает в MemberSnapshot.AccountId значение User1
648 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
649 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId2, LobbyMemberAttribute2Value2)
652 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
653 Записывает в LobbySnapshot.OwnerAccountId значение User2
654 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
655 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
656 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
657 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
658 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId3, LobbyAttribute2Value2)
659 Записывает в LobbySnapshot.Members значение { User1, User2 }
661 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
662 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
663 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
665 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
666 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
672 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
673 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
674 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
675 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
676 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 1)
677 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
678 Объявляет — const TPair<FSchemaVariant, FSchemaVariant>* LobbyAttribute2 = EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Find(LobbyAttributeId2);
679 Вызывает UTEST_NOT_NULL("Check LobbyAttributesChanged is valid.", LobbyAttribute2)
680 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", *LobbyAttribute2, (TPair<FSchemaVariant, FSchemaVariant>(LobbyAttribute2Value1, LobbyAttribute2Value2)))
681 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
682 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
683 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
684 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
685 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 1)
686 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
687 Объявляет — const TPair<FSchemaVariant, FSchemaVariant>* LobbyMemberAttribute2 = EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Find(LobbyMemberAttributeId2);
688 Вызывает UTEST_NOT_NULL("Check LobbyMemberAttributesChanged is valid.", LobbyMemberAttribute2)
689 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", *LobbyMemberAttribute2, (TPair<FSchemaVariant, FSchemaVariant>(LobbyMemberAttribute2Value1, LobbyMemberAttribute2Value2)))
694 Вызывает EventCapture.Empty()
696 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
698 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
699 Записывает в MemberSnapshot.AccountId значение User1
700 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
703 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
704 Записывает в LobbySnapshot.OwnerAccountId значение User2
705 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
706 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
707 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
708 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
709 Записывает в LobbySnapshot.Members значение { User1, User2 }
711 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
712 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
713 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
715 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
716 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
722 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
723 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
724 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
725 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
726 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
727 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 1)
728 Вызывает UTEST_TRUE("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Contains(LobbyAttributeId2))
729 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
730 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
731 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
732 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
733 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
734 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 1)
735 Вызывает UTEST_TRUE("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Contains(LobbyMemberAttributeId2))
740 Вызывает EventCapture.Empty()
742 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
744 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
745 Записывает в MemberSnapshot.AccountId значение User2
748 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
749 Записывает в LobbySnapshot.OwnerAccountId значение User2
750 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
751 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
752 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
753 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
754 Записывает в LobbySnapshot.Members значение {User2}
756 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
757 Вызывает LeaveReasons.Add(User1, ELobbyMemberLeaveReason::Kicked)
759 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
760 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
762 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
763 Вызывает UTEST_EQUAL("Check local member left.", CommitResult.LeavingLocalMembers.Num(), 1)
764 Вызывает UTEST_EQUAL("Check local member left.", CommitResult.LeavingLocalMembers[0], User1)
769 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 3)
770 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft.Num(), 2)
771 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* User1LeaveNotification = EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId == User1 ? &EventCapture.LobbyMemberLeft[0] : &EventCapture.LobbyMemberLeft[1];
772 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* User2LeaveNotification = EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId == User2 ? &EventCapture.LobbyMemberLeft[0] : &EventCapture.LobbyMemberLeft[1];
773 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
774 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Member->AccountId, User1)
775 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Reason, ELobbyMemberLeaveReason::Kicked)
776 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
777 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Member->AccountId, User2)
778 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Reason, ELobbyMemberLeaveReason::Left)
779 Вызывает UTEST_EQUAL("Check LobbyLeft valid.", EventCapture.LobbyLeft.Num(), 1)
780 Вызывает UTEST_EQUAL("Check LobbyLeft valid.", EventCapture.LobbyLeft[0].Notification.Lobby, ClientData.GetPublicDataPtr())
781 Вызывает UTEST_EQUAL("Check LobbyLeft ordering.", EventCapture.LobbyLeft[0].GlobalIndex, EventCapture.GetTotalNotificationsReceived() - 1)
782 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* LastMemberLeaveNotification = User1LeaveNotification->GlobalIndex > User2LeaveNotification->GlobalIndex ? User1LeaveNotification : User2LeaveNotification;
783 Вызывает UTEST_EQUAL("Check LobbyMemberLeft ordering.", LastMemberLeaveNotification->GlobalIndex, EventCapture.LobbyLeft[0].GlobalIndex - 1)
789 Объявляет — FLobbyEvents LobbyEvents;
790 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
791 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
792 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
794 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
795 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
796 Объявляет — int32 LobbyMaxMembers = 5;
797 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
801 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
803 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
804 Записывает в MemberSnapshot.AccountId значение User1
807 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
808 Записывает в MemberSnapshot.AccountId значение User2
811 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
812 Записывает в LobbySnapshot.OwnerAccountId значение User1
813 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
814 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
815 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
816 Записывает в LobbySnapshot.Members значение {User1, User2}
818 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
819 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
820 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
822 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
823 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
828 Объявляет — FLobbyClientChanges LobbyChanges;
829 Записывает в LobbyChanges.MemberAttributes значение FLobbyClientMemberAttributeChanges()
830 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
831 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
833 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
834 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
839 Вызывает EventCapture.Empty()
841 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
843 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
844 Записывает в MemberSnapshot.AccountId значение User1
847 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
848 Записывает в LobbySnapshot.OwnerAccountId значение User1
849 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
850 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
851 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
852 Записывает в LobbySnapshot.Members значение {User1}
854 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
855 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
856 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
858 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
859 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
864 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 1)
865 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft.Num(), 1)
866 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Lobby, ClientData.GetPublicDataPtr())
867 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId, User2)
868 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Reason, ELobbyMemberLeaveReason::Disconnected)
873 Вызывает EventCapture.Empty()
875 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
877 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
878 Записывает в MemberSnapshot.AccountId значение User1
881 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
882 Записывает в MemberSnapshot.AccountId значение User2
885 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
886 Записывает в LobbySnapshot.OwnerAccountId значение User1
887 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
888 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
889 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
890 Записывает в LobbySnapshot.Members значение {User1}
892 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
893 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
894 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
896 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
897 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
902 Вызывает UTEST_EQUAL("Check no events received.", EventCapture.GetTotalNotificationsReceived(), 0)
907 Вызывает EventCapture.Empty()
909 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
911 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
912 Записывает в MemberSnapshot.AccountId значение User2
915 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
916 Записывает в LobbySnapshot.OwnerAccountId значение User1
917 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
918 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
919 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
920 Записывает в LobbySnapshot.Members значение {User1, User2}
922 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
923 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
924 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
926 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
927 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
932 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 1)
933 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", EventCapture.LobbyMemberJoined.Num(), 1)
934 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", EventCapture.LobbyMemberJoined[0].Notification.Lobby, ClientData.GetPublicDataPtr())
935 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", EventCapture.LobbyMemberJoined[0].Notification.Member->AccountId, User2)
941 Объявляет — FLobbyEvents LobbyEvents;
942 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
943 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
944 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
946 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
947 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
948 Объявляет — int32 LobbyMaxMembers = 5;
949 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
953 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
955 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
956 Записывает в MemberSnapshot.AccountId значение User1
957 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
960 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
961 Записывает в MemberSnapshot.AccountId значение User2
964 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
965 Записывает в LobbySnapshot.OwnerAccountId значение User1
966 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
967 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
968 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
969 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
970 Записывает в LobbySnapshot.Members значение {User1, User2}
972 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
973 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
974 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
976 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
977 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
980 Вызывает UTEST_EQUAL("Check no events received.", EventCapture.GetTotalNotificationsReceived(), 0)
984 Объявляет — FLobbyClientChanges LobbyChanges;
985 Записывает в LobbyChanges.Attributes значение { { { LobbyAttributeId1, LobbyAttribute1Value2 } }, {} }
986 Записывает в LobbyChanges.OwnerAccountId значение User2
987 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User2, MoveTemp(LobbyChanges) });
988 Вызывает UTEST_FALSE("Check PrepareClientChanges failed as expected.", PrepareResult.IsOk())
993 Объявляет — FLobbyClientChanges LobbyChanges;
994 Записывает в LobbyChanges.MemberAttributes значение FLobbyClientMemberAttributeChanges()
995 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
996 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
998 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
999 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1004 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 3)
1005 Вызывает UTEST_EQUAL("Check LobbyJoined valid.", EventCapture.LobbyJoined.Num(), 1)
1006 Вызывает UTEST_EQUAL("Check LobbyJoined valid.", EventCapture.LobbyJoined[0].GlobalIndex, 0)
1007 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", EventCapture.LobbyJoined[0].Notification.Lobby->Attributes.Num(), 1)
1008 Объявляет — const FSchemaVariant* LobbyAttribute1 = EventCapture.LobbyJoined[0].Notification.Lobby->Attributes.Find(LobbyAttributeId1);
1009 Вызывает UTEST_NOT_NULL("Check LobbyMemberJoined valid.", LobbyAttribute1)
1010 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", *LobbyAttribute1, LobbyAttribute1Value1)
1011 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", EventCapture.LobbyMemberJoined.Num(), 2)
1012 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberJoined>* User1JoinNotification = EventCapture.LobbyMemberJoined[0].Notification.Member->AccountId == User1 ? &EventCapture.LobbyMemberJoined[0] : &EventCapture.LobbyMemberJoined[1];
1013 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberJoined>* User2JoinNotification = EventCapture.LobbyMemberJoined[0].Notification.Member->AccountId == User2 ? &EventCapture.LobbyMemberJoined[0] : &EventCapture.LobbyMemberJoined[1];
1014 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", User1JoinNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
1015 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", User1JoinNotification->Notification.Member->AccountId, User1)
1016 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", User1JoinNotification->Notification.Member->Attributes.Num(), 1)
1017 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = User1JoinNotification->Notification.Member->Attributes.Find(LobbyMemberAttributeId1);
1018 Вызывает UTEST_NOT_NULL("Check LobbyMemberJoined valid.", LobbyMemberAttribute1)
1019 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
1020 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", User2JoinNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
1021 Вызывает UTEST_EQUAL("Check LobbyMemberJoined valid.", User2JoinNotification->Notification.Member->AccountId, User2)
1026 Вызывает EventCapture.Empty()
1028 Объявляет — FLobbyClientChanges LobbyChanges;
1029 Записывает в LobbyChanges.Attributes значение { {{ LobbyAttributeId2, LobbyAttribute2Value1 }}, {} }
1030 Записывает в LobbyChanges.MemberAttributes значение { {{ LobbyMemberAttributeId2, LobbyMemberAttribute2Value1 }}, {} }
1031 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1032 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1034 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1035 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1041 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
1042 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
1043 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1044 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 1)
1045 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
1046 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
1047 Объявляет — const FSchemaVariant* LobbyAttribute2 = EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Find(LobbyAttributeId2);
1048 Вызывает UTEST_NOT_NULL("Check LobbyAttributesChanged is valid.", LobbyAttribute2)
1049 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", *LobbyAttribute2, LobbyAttribute2Value1)
1050 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
1051 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1052 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
1053 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 1)
1054 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
1055 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
1056 Объявляет — const FSchemaVariant* LobbyMemberAttribute2 = EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Find(LobbyMemberAttributeId2);
1057 Вызывает UTEST_NOT_NULL("Check LobbyMemberAttributesChanged is valid.", LobbyMemberAttribute2)
1058 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", *LobbyMemberAttribute2, LobbyMemberAttribute2Value1)
1063 Вызывает EventCapture.Empty()
1065 Объявляет — FLobbyClientChanges LobbyChanges;
1066 Записывает в LobbyChanges.Attributes значение { {{ LobbyAttributeId2, LobbyAttribute2Value2 }}, {} }
1067 Записывает в LobbyChanges.MemberAttributes значение { {{ LobbyMemberAttributeId2, LobbyMemberAttribute2Value2 }}, {} }
1068 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1069 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1071 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1072 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1078 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
1079 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
1080 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1081 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
1082 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 1)
1083 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
1084 Объявляет — const TPair<FSchemaVariant, FSchemaVariant>* LobbyAttribute2 = EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Find(LobbyAttributeId2);
1085 Вызывает UTEST_NOT_NULL("Check LobbyAttributesChanged is valid.", LobbyAttribute2)
1086 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", *LobbyAttribute2, (TPair<FSchemaVariant, FSchemaVariant>(LobbyAttribute2Value1, LobbyAttribute2Value2)))
1087 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
1088 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1089 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
1090 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
1091 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 1)
1092 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 0)
1093 Объявляет — const TPair<FSchemaVariant, FSchemaVariant>* LobbyMemberAttribute2 = EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Find(LobbyMemberAttributeId2);
1094 Вызывает UTEST_NOT_NULL("Check LobbyMemberAttributesChanged is valid.", LobbyMemberAttribute2)
1095 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", *LobbyMemberAttribute2, (TPair<FSchemaVariant, FSchemaVariant>(LobbyMemberAttribute2Value1, LobbyMemberAttribute2Value2)))
1100 Вызывает EventCapture.Empty()
1102 Объявляет — FLobbyClientChanges LobbyChanges;
1103 Записывает в LobbyChanges.Attributes значение { {}, { LobbyAttributeId2 } }
1104 Записывает в LobbyChanges.MemberAttributes значение { {}, { LobbyMemberAttributeId2 } }
1105 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1106 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1108 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1109 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1115 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 2)
1116 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged.Num(), 1)
1117 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1118 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
1119 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
1120 Вызывает UTEST_EQUAL("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Num(), 1)
1121 Вызывает UTEST_TRUE("Check LobbyAttributesChanged is valid.", EventCapture.LobbyAttributesChanged[0].Notification.RemovedAttributes.Contains(LobbyAttributeId2))
1122 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged.Num(), 1)
1123 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1124 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.Member->AccountId, User1)
1125 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.AddedAttributes.Num(), 0)
1126 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.ChangedAttributes.Num(), 0)
1127 Вызывает UTEST_EQUAL("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Num(), 1)
1128 Вызывает UTEST_TRUE("Check LobbyMemberAttributesChanged is valid.", EventCapture.LobbyMemberAttributesChanged[0].Notification.RemovedAttributes.Contains(LobbyMemberAttributeId2))
1133 Вызывает EventCapture.Empty()
1135 Объявляет — FLobbyClientChanges LobbyChanges;
1136 Записывает в LobbyChanges.OwnerAccountId значение User2
1137 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1138 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1140 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1141 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1146 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 1)
1147 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged.Num(), 1)
1148 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1149 Вызывает UTEST_EQUAL("Check LobbyLeaderChanged is valid.", EventCapture.LobbyLeaderChanged[0].Notification.Leader->AccountId, User2)
1154 Объявляет — FLobbyClientChanges LobbyChanges;
1155 Записывает в LobbyChanges.MemberAttributes значение { {}, { LobbyMemberAttributeId1 } }
1156 Записывает в LobbyChanges.LocalUserLeaveReason значение ELobbyMemberLeaveReason::Left
1157 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1158 Вызывает UTEST_FALSE("Check PrepareClientChanges failed as expected.", PrepareResult.IsOk())
1163 Объявляет — FLobbyClientChanges LobbyChanges;
1164 Записывает в LobbyChanges.Attributes значение { {}, { LobbyAttributeId1 } }
1165 Записывает в LobbyChanges.LocalUserLeaveReason значение ELobbyMemberLeaveReason::Left
1166 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1167 Вызывает UTEST_FALSE("Check PrepareClientChanges failed as expected.", PrepareResult.IsOk())
1172 Вызывает EventCapture.Empty()
1174 Объявляет — FLobbyClientChanges LobbyChanges;
1175 Записывает в LobbyChanges.LocalUserLeaveReason значение ELobbyMemberLeaveReason::Left
1176 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1177 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1179 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1180 Вызывает UTEST_EQUAL("Check local member left.", CommitResult.LeavingLocalMembers.Num(), 1)
1181 Вызывает UTEST_EQUAL("Check local member left.", CommitResult.LeavingLocalMembers[0], User1)
1186 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 3)
1187 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft.Num(), 2)
1188 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* User1LeaveNotification = EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId == User1 ? &EventCapture.LobbyMemberLeft[0] : &EventCapture.LobbyMemberLeft[1];
1189 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* User2LeaveNotification = EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId == User2 ? &EventCapture.LobbyMemberLeft[0] : &EventCapture.LobbyMemberLeft[1];
1190 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
1191 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Member->AccountId, User1)
1192 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User1LeaveNotification->Notification.Reason, ELobbyMemberLeaveReason::Left)
1193 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Lobby, ClientData.GetPublicDataPtr())
1194 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Member->AccountId, User2)
1195 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", User2LeaveNotification->Notification.Reason, ELobbyMemberLeaveReason::Left)
1196 Вызывает UTEST_EQUAL("Check LobbyLeft valid.", EventCapture.LobbyLeft.Num(), 1)
1197 Вызывает UTEST_EQUAL("Check LobbyLeft valid.", EventCapture.LobbyLeft[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1198 Вызывает UTEST_EQUAL("Check LobbyLeft ordering.", EventCapture.LobbyLeft[0].GlobalIndex, EventCapture.GetTotalNotificationsReceived() - 1)
1199 Объявляет — FLobbyEventCapture::TNotificationInfo<FLobbyMemberLeft>* LastMemberLeaveNotification = User1LeaveNotification->GlobalIndex > User2LeaveNotification->GlobalIndex ? User1LeaveNotification : User2LeaveNotification;
1200 Вызывает UTEST_EQUAL("Check LobbyMemberLeft ordering.", LastMemberLeaveNotification->GlobalIndex, EventCapture.LobbyLeft[0].GlobalIndex - 1)
1206 Объявляет — FLobbyEvents LobbyEvents;
1207 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
1208 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
1209 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
1211 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
1212 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
1213 Объявляет — int32 LobbyMaxMembers = 5;
1214 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
1218 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
1220 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
1221 Записывает в MemberSnapshot.AccountId значение User1
1222 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
1225 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User2);
1226 Записывает в MemberSnapshot.AccountId значение User2
1229 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
1230 Записывает в LobbySnapshot.OwnerAccountId значение User1
1231 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
1232 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
1233 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
1234 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
1235 Записывает в LobbySnapshot.Members значение {User1, User2}
1237 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
1238 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
1239 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
1241 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
1242 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1247 Объявляет — FLobbyClientChanges LobbyChanges;
1248 Записывает в LobbyChanges.MemberAttributes значение { {}, {} }
1249 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1250 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1252 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1253 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1258 Вызывает EventCapture.Empty()
1260 Объявляет — FLobbyClientChanges LobbyChanges;
1261 Записывает в LobbyChanges.KickedTargetMember значение User2
1262 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User1, MoveTemp(LobbyChanges) });
1263 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1265 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1266 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1270 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 1)
1271 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft.Num(), 1)
1272 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Lobby, ClientData.GetPublicDataPtr())
1273 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Member->AccountId, User2)
1274 Вызывает UTEST_EQUAL("Check LobbyMemberLeft valid.", EventCapture.LobbyMemberLeft[0].Notification.Reason, ELobbyMemberLeaveReason::Kicked)
1279 Объявляет — FLobbyEvents LobbyEvents;
1280 Объявляет — FLobbyEventCapture EventCapture(LobbyEvents);
1281 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, 1);
1282 Объявляет — FLobbyClientData ClientData(LobbyId, SchemaRegistry);
1284 Объявляет — FAccountId User1(EOnlineServices::Null, 1);
1285 Объявляет — FAccountId User2(EOnlineServices::Null, 2);
1286 Объявляет — int32 LobbyMaxMembers = 5;
1287 Объявляет — ELobbyJoinPolicy LobbyJoinPolicy = ELobbyJoinPolicy::PublicAdvertised;
1291 Объявляет — TMap<FAccountId, FLobbyMemberServiceSnapshot> LobbyMemberSnapshots;
1293 Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = LobbyMemberSnapshots.Add(User1);
1294 Записывает в MemberSnapshot.AccountId значение User1
1295 Вызывает MemberSnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyMemberServiceAttributeId1, LobbyMemberAttribute1Value1)
1298 Объявляет — FLobbyServiceSnapshot LobbySnapshot;
1299 Записывает в LobbySnapshot.OwnerAccountId значение User1
1300 Записывает в LobbySnapshot.MaxMembers значение LobbyMaxMembers
1301 Записывает в LobbySnapshot.JoinPolicy значение LobbyJoinPolicy
1302 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId1, SchemaCompatibilityAttributeValue)
1303 Вызывает LobbySnapshot.SchemaServiceSnapshot.Attributes.Add(LobbyServiceAttributeId2, LobbyAttribute1Value1)
1304 Записывает в LobbySnapshot.Members значение {User1}
1306 Объявляет — TMap<FAccountId, ELobbyMemberLeaveReason> LeaveReasons;
1307 Объявляет — TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> PrepareResult = ClientData.PrepareServiceSnapshot({ MoveTemp(LobbySnapshot), MoveTemp(LobbyMemberSnapshots), MoveTemp(LeaveReasons) });
1308 Вызывает UTEST_TRUE("Check PrepareServiceSnapshot succeeded.", PrepareResult.IsOk())
1310 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult = ClientData.CommitServiceSnapshot({ &LobbyEvents });
1311 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1316 Объявляет — FLobbyClientChanges LobbyChanges;
1317 Записывает в LobbyChanges.MemberAttributes значение { {{ LobbyMemberAttributeId1, LobbyMemberAttribute1Value2 }}, {} }
1318 Объявляет — TOnlineResult<FLobbyClientDataPrepareClientChanges> PrepareResult = ClientData.PrepareClientChanges({ User2, MoveTemp(LobbyChanges) });
1319 Вызывает UTEST_TRUE("Check PrepareClientChanges succeeded.", PrepareResult.IsOk())
1321 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult = ClientData.CommitClientChanges({ &LobbyEvents });
1322 Вызывает UTEST_EQUAL("Check no local members left.", CommitResult.LeavingLocalMembers.Num(), 0)
1326 Вызывает UTEST_EQUAL("Check events received.", EventCapture.GetTotalNotificationsReceived(), 3)
1327 Вызывает UTEST_EQUAL("Check LobbyJoined valid.", EventCapture.LobbyJoined.Num(), 1)
1328 Вызывает UTEST_EQUAL("Check LobbyJoined valid.", EventCapture.LobbyJoined[0].GlobalIndex, 0)
1329 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[0] valid.", EventCapture.LobbyMemberJoined.Num(), 2)
1330 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[0] valid.", EventCapture.LobbyMemberJoined[0].GlobalIndex, 1)
1331 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[0] valid.", EventCapture.LobbyMemberJoined[0].Notification.Member->AccountId, User1)
1332 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[0] attributes are valid.", EventCapture.LobbyMemberJoined[0].Notification.Member->Attributes.Num(), 1)
1333 Объявляет — const FSchemaVariant* LobbyMemberAttribute1 = EventCapture.LobbyMemberJoined[0].Notification.Member->Attributes.Find(LobbyMemberAttributeId1);
1334 Вызывает UTEST_NOT_NULL("Check LobbyMemberJoined[0] attributes are valid.", LobbyMemberAttribute1)
1335 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[0] attributes are valid.", *LobbyMemberAttribute1, LobbyMemberAttribute1Value1)
1336 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[1] valid.", EventCapture.LobbyMemberJoined[1].GlobalIndex, 2)
1337 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[1] valid.", EventCapture.LobbyMemberJoined[1].Notification.Member->AccountId, User2)
1338 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[1] attributes are valid.", EventCapture.LobbyMemberJoined[1].Notification.Member->Attributes.Num(), 1)
1339 Объявляет — const FSchemaVariant* LobbyMemberAttribute2 = EventCapture.LobbyMemberJoined[1].Notification.Member->Attributes.Find(LobbyMemberAttributeId1);
1340 Вызывает UTEST_NOT_NULL("Check LobbyMemberJoined[1] attributes are valid.", LobbyMemberAttribute2)
1341 Вызывает UTEST_EQUAL("Check LobbyMemberJoined[1] attributes are valid.", *LobbyMemberAttribute2, LobbyMemberAttribute1Value2)
1344 Возвращает true
```

<a id="sym-545189"></a>

## UE::Online::Private::ConsumeStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1355 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &,typename SecondaryOpType::Params &&)> UE::Online::Private::ConsumeStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,Function Func)
```

AST · строки 1355–1381

```
1357 Возвращает [Func](TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams) mutable { TPromise<void> Promise; auto Future = Promise.GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise.EmplaceValue(); }); return Future; }
```

<a id="sym-545190"></a>

## UE::Online::Private::ConsumeStepResult::__anon564a862e0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1358 · function

```
UE::Online::Private::ConsumeStepResult::__anon564a862e0102(TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams)
```

Лямбда AST · строки 1358–1380

```
1357 Захват лямбды — [Func]
1359 Объявляет — TPromise<void> Promise;
1360 Объявляет — auto Future = Promise.GetFuture();
1362 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1364 Вызывает Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise.EmplaceValue(); })
1379 Возвращает Future
```

<a id="sym-545191"></a>

## UE::Online::Private::ConsumeStepResult::__anon564a862e0102::__anon564a862e0202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1366 · function

```
UE::Online::Private::ConsumeStepResult::__anon564a862e0102::__anon564a862e0202(TFuture<TOnlineResult<SecondaryOpType>>&& Future)
```

Лямбда AST · строки 1366–1377

```
1365 Захват лямбды — [Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()]
1367 Если (Future.Get().IsError())
1369   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString())
1370   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue())))
1372 Иначе
1374   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name)
1376 Вызывает Promise.EmplaceValue()
```

<a id="sym-545192"></a>

## UE::Online::Private::ConsumeStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1384 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &)> UE::Online::Private::ConsumeStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,Function Func,typename SecondaryOpType::Params && InParams)
```

AST · строки 1384–1410

```
1386 Возвращает [Func, InParams = MoveTempIfPossible(InParams)](TOnlineAsyncOp<OpType>& InAsyncOp) mutable { TPromise<void> Promise; auto Future = Promise.GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise.EmplaceValue(); }); return Future; }
```

<a id="sym-545193"></a>

## UE::Online::Private::ConsumeStepResult::__anon564a862e0302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1387 · function

```
UE::Online::Private::ConsumeStepResult::__anon564a862e0302(TOnlineAsyncOp<OpType>& InAsyncOp)
```

Лямбда AST · строки 1387–1409

```
1386 Захват лямбды — [Func, InParams = MoveTempIfPossible(InParams)]
1388 Объявляет — TPromise<void> Promise;
1389 Объявляет — auto Future = Promise.GetFuture();
1391 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1393 Вызывает Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise.EmplaceValue(); })
1408 Возвращает Future
```

<a id="sym-545194"></a>

## UE::Online::Private::ConsumeStepResult::__anon564a862e0302::__anon564a862e0402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1395 · function

```
UE::Online::Private::ConsumeStepResult::__anon564a862e0302::__anon564a862e0402(TFuture<TOnlineResult<SecondaryOpType>>&& Future)
```

Лямбда AST · строки 1395–1406

```
1394 Захват лямбды — [Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared()]
1396 Если (Future.Get().IsError())
1398   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString())
1399   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue())))
1401 Иначе
1403   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeStepResult] Completed secondary operation %ls.", SecondaryOpType::Name)
1405 Вызывает Promise.EmplaceValue()
```

<a id="sym-545195"></a>

## UE::Online::Private::CaptureStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1413 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &,typename SecondaryOpType::Params &&)> UE::Online::Private::CaptureStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,const FString & ResultKey,Function Func)
```

AST · строки 1413–1440

```
1415 Возвращает [ResultKey, Func](TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams) mutable { TPromise<void> Promise; auto Future = Promise.GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, MoveTempIfPossible(Future.Get().GetOkValue())); } Promise.EmplaceValue(); }); return Future; }
```

<a id="sym-545196"></a>

## UE::Online::Private::CaptureStepResult::__anon564a862e0502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1416 · function

```
UE::Online::Private::CaptureStepResult::__anon564a862e0502(TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams)
```

Лямбда AST · строки 1416–1439

```
1415 Захват лямбды — [ResultKey, Func]
1417 Объявляет — TPromise<void> Promise;
1418 Объявляет — auto Future = Promise.GetFuture();
1420 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1422 Вызывает Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { if (Future.Get().IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, MoveTempIfPossible(Future.Get().GetOkValue())); } Promise.EmplaceValue(); })
1438 Возвращает Future
```

<a id="sym-545197"></a>

## UE::Online::Private::CaptureStepResult::__anon564a862e0502::__anon564a862e0602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1424 · function

```
UE::Online::Private::CaptureStepResult::__anon564a862e0502::__anon564a862e0602(TFuture<TOnlineResult<SecondaryOpType>>&& Future)
```

Лямбда AST · строки 1424–1436

```
1423 Захват лямбды — [Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey]
1425 Если (Future.Get().IsError())
1427   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Future.Get().GetErrorValue().GetLogString())
1428   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Future.Get().GetErrorValue())))
1430 Иначе
1432   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey)
1433   Вызывает Op->Data.Set(ResultKey, MoveTempIfPossible(Future.Get().GetOkValue()))
1435 Вызывает Promise.EmplaceValue()
```

<a id="sym-545198"></a>

## UE::Online::Private::CaptureStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1443 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &)> UE::Online::Private::CaptureStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,const FString & ResultKey,Function Func,typename SecondaryOpType::Params && InParams)
```

AST · строки 1443–1471

```
1445 Возвращает [ResultKey, Func, InParams = MoveTempIfPossible(InParams)](TOnlineAsyncOp<OpType>& InAsyncOp) mutable { TPromise<void> Promise; auto Future = Promise.GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { TOnlineResult<SecondaryOpType> Result = Future.Consume(); if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, MoveTempIfPossible(Result.GetOkValue())); } Promise.EmplaceValue(); }); return Future; }
```

<a id="sym-545199"></a>

## UE::Online::Private::CaptureStepResult::__anon564a862e0702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1446 · function

```
UE::Online::Private::CaptureStepResult::__anon564a862e0702(TOnlineAsyncOp<OpType>& InAsyncOp)
```

Лямбда AST · строки 1446–1470

```
1445 Захват лямбды — [ResultKey, Func, InParams = MoveTempIfPossible(InParams)]
1447 Объявляет — TPromise<void> Promise;
1448 Объявляет — auto Future = Promise.GetFuture();
1450 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1452 Вызывает Func(MoveTempIfPossible(InParams)) .Then([Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey](TFuture<TOnlineResult<SecondaryOpType>>&& Future) mutable { TOnlineResult<SecondaryOpType> Result = Future.Consume(); if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, MoveTempIfPossible(Result.GetOkValue())); } Promise.EmplaceValue(); })
1469 Возвращает Future
```

<a id="sym-545200"></a>

## UE::Online::Private::CaptureStepResult::__anon564a862e0702::__anon564a862e0802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1454 · function

```
UE::Online::Private::CaptureStepResult::__anon564a862e0702::__anon564a862e0802(TFuture<TOnlineResult<SecondaryOpType>>&& Future)
```

Лямбда AST · строки 1454–1467

```
1453 Захват лямбды — [Promise = MoveTemp(Promise), Op = InAsyncOp.AsShared(), ResultKey]
1455 Объявляет — TOnlineResult<SecondaryOpType> Result = Future.Consume();
1456 Если (Result.IsError())
1458   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString())
1459   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue())))
1461 Иначе
1463   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey)
1464   Вызывает Op->Data.Set(ResultKey, MoveTempIfPossible(Result.GetOkValue()))
1466 Вызывает Promise.EmplaceValue()
```

<a id="sym-545201"></a>

## UE::Online::Private::ConsumeOperationStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1474 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &,typename SecondaryOpType::Params &&)> UE::Online::Private::ConsumeOperationStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,Function Func)
```

AST · строки 1474–1500

```
1476 Возвращает [Func](TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams) mutable -> TFuture<void> { auto Promise = MakeShared<TPromise<void>>(); auto Future = Promise->GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared()](const TOnlineResult<SecondaryOpType>& Result) mutable -> void { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise->EmplaceValue(); }); return Future; }
```

<a id="sym-545202"></a>

## UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1477 · function

```
TFuture<void> UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0902(TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams)
```

Лямбда AST · строки 1477–1499

```
1476 Захват лямбды — [Func]
1478 Объявляет — auto Promise = MakeShared<TPromise<void>>();
1479 Объявляет — auto Future = Promise->GetFuture();
1481 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1483 Вызывает Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared()](const TOnlineResult<SecondaryOpType>& Result) mutable -> void { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise->EmplaceValue(); })
1498 Возвращает Future
```

<a id="sym-545203"></a>

## UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0902::__anon564a862e0a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1485 · function

```
UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0902::__anon564a862e0a02(const TOnlineResult<SecondaryOpType>& Result)
```

Лямбда AST · строки 1485–1496

```
1484 Захват лямбды — [Promise, Op = InAsyncOp.AsShared()]
1486 Если (Result.IsError())
1488   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString())
1489   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue())))
1491 Иначе
1493   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name)
1495 Вызывает Promise->EmplaceValue()
```

<a id="sym-545204"></a>

## UE::Online::Private::ConsumeOperationStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1503 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &)> UE::Online::Private::ConsumeOperationStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,Function Func,typename SecondaryOpType::Params && InParams)
```

AST · строки 1503–1529

```
1505 Возвращает [Func, InParams = MoveTempIfPossible(InParams)](TOnlineAsyncOp<OpType>& InAsyncOp) mutable { auto Promise = MakeShared<TPromise<void>>(); auto Future = Promise->GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared()](const TOnlineResult<SecondaryOpType>& Result) mutable { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise->EmplaceValue(); }); return Future; }
```

<a id="sym-545205"></a>

## UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1506 · function

```
UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0b02(TOnlineAsyncOp<OpType>& InAsyncOp)
```

Лямбда AST · строки 1506–1528

```
1505 Захват лямбды — [Func, InParams = MoveTempIfPossible(InParams)]
1507 Объявляет — auto Promise = MakeShared<TPromise<void>>();
1508 Объявляет — auto Future = Promise->GetFuture();
1510 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1512 Вызывает Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared()](const TOnlineResult<SecondaryOpType>& Result) mutable { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name); } Promise->EmplaceValue(); })
1527 Возвращает Future
```

<a id="sym-545206"></a>

## UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0b02::__anon564a862e0c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1514 · function

```
UE::Online::Private::ConsumeOperationStepResult::__anon564a862e0b02::__anon564a862e0c02(const TOnlineResult<SecondaryOpType>& Result)
```

Лямбда AST · строки 1514–1525

```
1513 Захват лямбды — [Promise, Op = InAsyncOp.AsShared()]
1515 Если (Result.IsError())
1517   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString())
1518   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue())))
1520 Иначе
1522   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::ConsumeOperationStepResult] Completed secondary operation %ls.", SecondaryOpType::Name)
1524 Вызывает Promise->EmplaceValue()
```

<a id="sym-545207"></a>

## UE::Online::Private::CaptureOperationStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1532 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &,typename SecondaryOpType::Params &&)> UE::Online::Private::CaptureOperationStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,const FString & ResultKey,Function Func)
```

AST · строки 1532–1559

```
1534 Возвращает [ResultKey, Func](TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams) mutable -> TFuture<void> { auto Promise = MakeShared<TPromise<void>>(); auto Future = Promise->GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared(), ResultKey](const TOnlineResult<SecondaryOpType>& Result) mutable -> void { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, Result.GetOkValue()); } Promise->EmplaceValue(); }); return Future; }
```

<a id="sym-545208"></a>

## UE::Online::Private::CaptureOperationStepResult::__anon564a862e0d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1535 · function

```
TFuture<void> UE::Online::Private::CaptureOperationStepResult::__anon564a862e0d02(TOnlineAsyncOp<OpType>& InAsyncOp, typename SecondaryOpType::Params&& InParams)
```

Лямбда AST · строки 1535–1558

```
1534 Захват лямбды — [ResultKey, Func]
1536 Объявляет — auto Promise = MakeShared<TPromise<void>>();
1537 Объявляет — auto Future = Promise->GetFuture();
1539 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1541 Вызывает Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared(), ResultKey](const TOnlineResult<SecondaryOpType>& Result) mutable -> void { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, Result.GetOkValue()); } Promise->EmplaceValue(); })
1557 Возвращает Future
```

<a id="sym-545209"></a>

## UE::Online::Private::CaptureOperationStepResult::__anon564a862e0d02::__anon564a862e0e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1543 · function

```
UE::Online::Private::CaptureOperationStepResult::__anon564a862e0d02::__anon564a862e0e02(const TOnlineResult<SecondaryOpType>& Result)
```

Лямбда AST · строки 1543–1555

```
1542 Захват лямбды — [Promise, Op = InAsyncOp.AsShared(), ResultKey]
1544 Если (Result.IsError())
1546   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString())
1547   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue())))
1549 Иначе
1551   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey)
1552   Вызывает Op->Data.Set(ResultKey, Result.GetOkValue())
1554 Вызывает Promise->EmplaceValue()
```

<a id="sym-545210"></a>

## UE::Online::Private::CaptureOperationStepResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1562 · function

```
TFunction<TFuture<void> (TOnlineAsyncOp<OpType> &)> UE::Online::Private::CaptureOperationStepResult(TOnlineAsyncOp<OpType> & InAsyncOp,const FString & ResultKey,Function Func,typename SecondaryOpType::Params && InParams)
```

AST · строки 1562–1589

```
1564 Возвращает [ResultKey, Func, InParams = MoveTempIfPossible(InParams)](TOnlineAsyncOp<OpType>& InAsyncOp) mutable { auto Promise = MakeShared<TPromise<void>>(); auto Future = Promise->GetFuture(); UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name); Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared(), ResultKey](const TOnlineResult<SecondaryOpType>& Result) mutable { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, Result.GetOkValue()); } Promise->EmplaceValue(); }); return Future; }
```

<a id="sym-545211"></a>

## UE::Online::Private::CaptureOperationStepResult::__anon564a862e0f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1565 · function

```
UE::Online::Private::CaptureOperationStepResult::__anon564a862e0f02(TOnlineAsyncOp<OpType>& InAsyncOp)
```

Лямбда AST · строки 1565–1588

```
1564 Захват лямбды — [ResultKey, Func, InParams = MoveTempIfPossible(InParams)]
1566 Объявляет — auto Promise = MakeShared<TPromise<void>>();
1567 Объявляет — auto Future = Promise->GetFuture();
1569 Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Starting secondary operation %ls.", SecondaryOpType::Name)
1571 Вызывает Func(MoveTempIfPossible(InParams)) .OnComplete([Promise, Op = InAsyncOp.AsShared(), ResultKey](const TOnlineResult<SecondaryOpType>& Result) mutable { if (Result.IsError()) { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString()); Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue()))); } else { UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey); Op->Data.Set(ResultKey, Result.GetOkValue()); } Promise->EmplaceValue(); })
1587 Возвращает Future
```

<a id="sym-545212"></a>

## UE::Online::Private::CaptureOperationStepResult::__anon564a862e0f02::__anon564a862e1002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1573 · function

```
UE::Online::Private::CaptureOperationStepResult::__anon564a862e0f02::__anon564a862e1002(const TOnlineResult<SecondaryOpType>& Result)
```

Лямбда AST · строки 1573–1585

```
1572 Захват лямбды — [Promise, Op = InAsyncOp.AsShared(), ResultKey]
1574 Если (Result.IsError())
1576   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Failed secondary operation %ls. Error: %ls", SecondaryOpType::Name, *Result.GetErrorValue().GetLogString())
1577   Вызывает Op->SetError(Errors::RequestFailure(MoveTempIfPossible(Result.GetErrorValue())))
1579 Иначе
1581   Вызывает UE_LOGF(LogOnlineServices, Log, "[LobbiesFunctionalTest::CaptureOperationStepResult] Captured secondary operation %ls as %ls", SecondaryOpType::Name, *ResultKey)
1582   Вызывает Op->Data.Set(ResultKey, Result.GetOkValue())
1584 Вызывает Promise->EmplaceValue()
```

<a id="sym-545213"></a>

## UE::Online::Private::AwaitSleepFor

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1592 · function

```
TFuture<int> UE::Online::Private::AwaitSleepFor(double Seconds)
```

AST · строки 1592–1607

```
1594 Объявляет — TSharedRef<TPromise<int>> Promise = MakeShared<TPromise<int>>();
1595 Объявляет — TFuture<int> Future = Promise->GetFuture();
1597 Вызывает FTSTicker::GetCoreTicker().AddTicker( TEXT("LobbiesFunctionalTest::AwaitSleepFor"), Seconds, [Promise](float) { Promise->EmplaceValue(); return false; })
1606 Возвращает Future
```

<a id="sym-545214"></a>

## UE::Online::Private::AwaitSleepFor::__anon564a862e1102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1601 · function

```
UE::Online::Private::AwaitSleepFor::__anon564a862e1102(float)
```

Лямбда AST · строки 1601–1604

```
1600 Захват лямбды — [Promise]
1602 Вызывает Promise->EmplaceValue()
1603 Возвращает false
```

<a id="sym-545215"></a>

## UE::Online::Private::AwaitNextGameTick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1610 · function

```
TFuture<int> UE::Online::Private::AwaitNextGameTick()
```

Возвращает результат AwaitSleepFor с аргументами 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1610–1613

```
1612 Возвращает AwaitSleepFor(0.f)
```

<a id="sym-545216"></a>

## UE::Online::Private::AwaitInvitation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1615 · function

```
TFuture<TDefaultErrorResultInternal<FLobbyId>> UE::Online::Private::AwaitInvitation(FLobbyEvents & LobbyEvents,FAccountId TargetAccountId,FLobbyId LobbyId,float TimeoutSeconds)
```

AST · строки 1615–1671

```
1622 Операция — struct AwaitInvitationState { TPromise<TDefaultErrorResultInternal<FLobbyId>> Promise; FOnlineEventDelegateHandle OnLobbyInvitationAddedHandle; FTSTicker::FDelegateHandle OnAwaitExpiredHandle; bool bSignaled = false; }
1630 Объявляет — TSharedRef<AwaitInvitationState> AwaitState = MakeShared<AwaitInvitationState>();
1632 Записывает в AwaitState->OnLobbyInvitationAddedHandle значение LobbyEvents.OnLobbyInvitationAdded.Add( [TargetAccountId, LobbyId, AwaitState](const FLobbyInvitationAdded& Notification) { FOnlineEventDelegateHandle DelegateHandle = MoveTemp(AwaitState->OnLobbyInvitationAddedHandle); if (!AwaitState->bSignaled) { if (Notification.Lobby->LobbyId == LobbyId && Notification.LocalAccountId == TargetAccountId) { FTSTicker::RemoveTicker(AwaitState->OnAwaitExpiredHandle); AwaitState->bSignaled = true; AwaitNextGameTick() .Then([AwaitState, LobbyId](TFuture<int>&&) { AwaitState->Promise.EmplaceValue(LobbyId); }); } } })
1653 Записывает в AwaitState->OnAwaitExpiredHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("LobbiesFunctionalTest::AwaitInvitation"), TimeoutSeconds, [AwaitState](float) { if (!AwaitState->bSignaled) { // Todo: Errors. AwaitState->bSignaled = true; AwaitState->OnLobbyInvitationAddedHandle.Unbind(); AwaitState->Promise.EmplaceValue(Errors::NotImplemented()); FTSTicker::RemoveTicker(AwaitState->OnAwaitExpiredHandle); } return false; })
1670 Возвращает AwaitState->Promise.GetFuture()
```

<a id="sym-545217"></a>

## UE::Online::Private::AwaitInvitation::__anon564a862e1202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1634 · function

```
UE::Online::Private::AwaitInvitation::__anon564a862e1202(const FLobbyInvitationAdded& Notification)
```

Лямбда AST · строки 1634–1651

```
1633 Захват лямбды — [TargetAccountId, LobbyId, AwaitState]
1635 Объявляет — FOnlineEventDelegateHandle DelegateHandle = MoveTemp(AwaitState->OnLobbyInvitationAddedHandle);
1637 Если (!AwaitState->bSignaled)
1639   Если (Notification.Lobby->LobbyId == LobbyId && Notification.LocalAccountId == TargetAccountId)
1641     Вызывает FTSTicker::RemoveTicker(AwaitState->OnAwaitExpiredHandle)
1642     Записывает в AwaitState->bSignaled значение true
1644     Вызывает AwaitNextGameTick() .Then([AwaitState, LobbyId](TFuture<int>&&) { AwaitState->Promise.EmplaceValue(LobbyId); })
```

<a id="sym-545218"></a>

## UE::Online::Private::AwaitInvitation::__anon564a862e1202::__anon564a862e1302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1646 · function

```
UE::Online::Private::AwaitInvitation::__anon564a862e1202::__anon564a862e1302(TFuture<int>&&)
```

Лямбда AST · строки 1646–1648

```
1645 Захват лямбды — [AwaitState, LobbyId]
1647 Вызывает AwaitState->Promise.EmplaceValue(LobbyId)
```

<a id="sym-545219"></a>

## UE::Online::Private::AwaitInvitation::__anon564a862e1402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1657 · function

```
UE::Online::Private::AwaitInvitation::__anon564a862e1402(float)
```

Лямбда AST · строки 1657–1668

```
1656 Захват лямбды — [AwaitState]
1658 Если (!AwaitState->bSignaled)
1661   Записывает в AwaitState->bSignaled значение true
1662   Вызывает AwaitState->OnLobbyInvitationAddedHandle.Unbind()
1663   Вызывает AwaitState->Promise.EmplaceValue(Errors::NotImplemented())
1664   Вызывает FTSTicker::RemoveTicker(AwaitState->OnAwaitExpiredHandle)
1667 Возвращает false
```

<a id="sym-545220"></a>

## UE::Online::Private::FunctionalTestLoginUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1721 · function

```
TFuture<TOnlineResult<FFunctionalTestLoginUser>> UE::Online::Private::FunctionalTestLoginUser(FFunctionalTestLoginUser::Params && Params)
```

AST · строки 1721–1751

```
1723 Если (!Params.AuthInterface)
1725   Возвращает MakeFulfilledPromise<TOnlineResult<FFunctionalTestLoginUser>>(Errors::MissingInterface()).GetFuture()
1728 Объявляет — TSharedRef<TPromise<TOnlineResult<FFunctionalTestLoginUser>>> Promise = MakeShared<TPromise<TOnlineResult<FFunctionalTestLoginUser>>>();
1729 Объявляет — TFuture<TOnlineResult<FFunctionalTestLoginUser>> Future = Promise->GetFuture();
1731 Объявляет — FAuthLogin::Params LoginParams;
1732 Записывает в LoginParams.PlatformUserId значение Params.PlatformUserId
1733 Записывает в LoginParams.CredentialsType значение Params.Type
1734 Записывает в LoginParams.CredentialsId значение Params.Id
1735 Вызывает LoginParams.CredentialsToken.Set<FString>(Params.Token)
1737 Вызывает Params.AuthInterface->Login(MoveTemp(LoginParams)) .OnComplete([Promise, PlatformUserId = Params.PlatformUserId](const TOnlineResult<FAuthLogin>& LoginResult) { if (LoginResult.IsError()) { Promise->EmplaceValue(Errors::RequestFailure()); } else { Promise->EmplaceValue(FFunctionalTestLoginUser::Result{LoginResult.GetOkValue().AccountInfo}); } })
1750 Возвращает Future
```

<a id="sym-545221"></a>

## UE::Online::Private::FunctionalTestLoginUser::__anon564a862e1502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1739 · function

```
UE::Online::Private::FunctionalTestLoginUser::__anon564a862e1502(const TOnlineResult<FAuthLogin>& LoginResult)
```

Лямбда AST · строки 1739–1748

```
1738 Захват лямбды — [Promise, PlatformUserId = Params.PlatformUserId]
1740 Если (LoginResult.IsError())
1742   Вызывает Promise->EmplaceValue(Errors::RequestFailure())
1744 Иначе
1746   Вызывает Promise->EmplaceValue(FFunctionalTestLoginUser::Result{LoginResult.GetOkValue().AccountInfo})
```

<a id="sym-545222"></a>

## UE::Online::Private::FunctionalTestLogoutUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1753 · function

```
TFuture<TOnlineResult<FFunctionalTestLogoutUser>> UE::Online::Private::FunctionalTestLogoutUser(FFunctionalTestLogoutUser::Params && Params)
```

AST · строки 1753–1802

```
1755 Если (!Params.AuthInterface)
1757   Возвращает MakeFulfilledPromise<TOnlineResult<FFunctionalTestLogoutUser>>(Errors::MissingInterface()).GetFuture()
1760 Объявляет — FAuthGetLocalOnlineUserByPlatformUserId::Params GetAccountParams;
1761 Записывает в GetAccountParams.PlatformUserId значение Params.PlatformUserId
1762 Объявляет — TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> Result = Params.AuthInterface->GetLocalOnlineUserByPlatformUserId(MoveTemp(GetAccountParams));
1763 Если (Result.IsError())
1766   Если (Result.GetErrorValue() == Errors::InvalidUser())
1768     Возвращает MakeFulfilledPromise<TOnlineResult<FFunctionalTestLogoutUser>>(FFunctionalTestLogoutUser::Result{}).GetFuture()
1770   Иначе
1772     Возвращает MakeFulfilledPromise<TOnlineResult<FFunctionalTestLogoutUser>>(Errors::Unknown(MoveTemp(Result.GetErrorValue()))).GetFuture()
1776 Объявляет — TSharedRef<FAccountInfo> AccountInfo = Result.GetOkValue().AccountInfo;
1777 Если (AccountInfo->LoginStatus == ELoginStatus::NotLoggedIn)
1779   Возвращает MakeFulfilledPromise<TOnlineResult<FFunctionalTestLogoutUser>>(Errors::InvalidUser()).GetFuture()
1782 Объявляет — TSharedRef<TPromise<TOnlineResult<FFunctionalTestLogoutUser>>> Promise = MakeShared<TPromise<TOnlineResult<FFunctionalTestLogoutUser>>>();
1783 Объявляет — TFuture<TOnlineResult<FFunctionalTestLogoutUser>> Future = Promise->GetFuture();
1785 Объявляет — FAuthLogout::Params LogoutParams;
1786 Записывает в LogoutParams.LocalAccountId значение AccountInfo->AccountId
1788 Вызывает Params.AuthInterface->Logout(MoveTemp(LogoutParams)) .OnComplete([Promise, PlatformUserId = Params.PlatformUserId](const TOnlineResult<FAuthLogout>& LogoutResult) { if (LogoutResult.IsError()) { Promise->EmplaceValue(Errors::RequestFailure()); } else { Promise->EmplaceValue(FFunctionalTestLogoutUser::Result{}); } })
1801 Возвращает Future
```

<a id="sym-545223"></a>

## UE::Online::Private::FunctionalTestLogoutUser::__anon564a862e1602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1790 · function

```
UE::Online::Private::FunctionalTestLogoutUser::__anon564a862e1602(const TOnlineResult<FAuthLogout>& LogoutResult)
```

Лямбда AST · строки 1790–1799

```
1789 Захват лямбды — [Promise, PlatformUserId = Params.PlatformUserId]
1791 Если (LogoutResult.IsError())
1793   Вызывает Promise->EmplaceValue(Errors::RequestFailure())
1795 Иначе
1797   Вызывает Promise->EmplaceValue(FFunctionalTestLogoutUser::Result{})
```

<a id="sym-545224"></a>

## UE::Online::Private::FunctionalTestLogoutAllUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1804 · function

```
TFuture<TOnlineResult<FFunctionalTestLogoutAllUsers>> UE::Online::Private::FunctionalTestLogoutAllUsers(FFunctionalTestLogoutAllUsers::Params && Params)
```

AST · строки 1804–1835

```
1806 Объявляет — TArray<TFuture<TOnlineResult<FFunctionalTestLogoutUser>>> LogoutFutures;
1807 Цикл — for (int32 index = 0; index < MAX_LOCAL_PLAYERS; ++index)
1809   Вызывает LogoutFutures.Emplace(FunctionalTestLogoutUser(FFunctionalTestLogoutUser::Params{Params.AuthInterface, FPlatformMisc::GetPlatformUserForUserIndex(index)}))
1812 Объявляет — TSharedRef<TPromise<TOnlineResult<FFunctionalTestLogoutAllUsers>>> Promise = MakeShared<TPromise<TOnlineResult<FFunctionalTestLogoutAllUsers>>>();
1813 Объявляет — TFuture<TOnlineResult<FFunctionalTestLogoutAllUsers>> Future = Promise->GetFuture();
1815 Вызывает WhenAll(MoveTempIfPossible(LogoutFutures)) .Then([Promise = MoveTemp(Promise)](TFuture<TArray<TOnlineResult<FFunctionalTestLogoutUser>>>&& Results) { bool HasAnyError = false; for (const TOnlineResult<FFunctionalTestLogoutUser>& Result : Results.Get()) { HasAnyError |= Result.IsError(); } if (HasAnyError) { Promise->EmplaceValue(Errors::RequestFailure()); } else { Promise->EmplaceValue(FFunctionalTestLogoutAllUsers::Result{}); } })
1834 Возвращает Future
```

<a id="sym-545225"></a>

## UE::Online::Private::FunctionalTestLogoutAllUsers::__anon564a862e1702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1817 · function

```
UE::Online::Private::FunctionalTestLogoutAllUsers::__anon564a862e1702(TFuture<TArray<TOnlineResult<FFunctionalTestLogoutUser>>>&& Results)
```

Лямбда AST · строки 1817–1832

```
1816 Захват лямбды — [Promise = MoveTemp(Promise)]
1818 Объявляет — bool HasAnyError = false;
1819 Перебор — for (const TOnlineResult<FFunctionalTestLogoutUser>& Result : Results.Get())
1821   Обновляет HasAnyError операцией |= с Result.IsError()
1824 Если (HasAnyError)
1826   Вызывает Promise->EmplaceValue(Errors::RequestFailure())
1828 Иначе
1830   Вызывает Promise->EmplaceValue(FFunctionalTestLogoutAllUsers::Result{})
```

<a id="sym-545226"></a>

## UE::Online::Private::FBindOperation::FBindImplBase::~FBindImplBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1844 · prototype

```
UE::Online::Private::FBindOperation::FBindImplBase::~FBindImplBase()
```

Явное объявление · строки 1844–1844

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545227"></a>

## UE::Online::Private::FBindOperation::FBindImplBase::operator ()

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1845 · prototype

```
TOnlineAsyncOpHandle<OperationType> UE::Online::Private::FBindOperation::FBindImplBase::operator ()(typename OperationType::Params && Params) const
```

Явное объявление · строки 1845–1845

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-545228"></a>

## UE::Online::Private::FBindOperation::FBindImpl::FBindImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1852 · function

```
UE::Online::Private::FBindOperation::FBindImpl::FBindImpl(ObjectType * Object,Callable Func)
```

AST · строки 1852–1856

```
1853 Инициализирует — : Object(Object) , Func(Func)
1855 Пустое тело функции.
```

<a id="sym-545229"></a>

## UE::Online::Private::FBindOperation::FBindImpl::~FBindImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1858 · prototype

```
UE::Online::Private::FBindOperation::FBindImpl::~FBindImpl()
```

Явное объявление · строки 1858–1858

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545230"></a>

## UE::Online::Private::FBindOperation::FBindImpl::operator ()

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1860 · function

```
TOnlineAsyncOpHandle<OperationType> UE::Online::Private::FBindOperation::FBindImpl::operator ()(typename OperationType::Params && Params) const
```

AST с фрагментами · строки 1860–1863

```
1862 Возвращает (Object->*Func)(MoveTempIfPossible(Params))
```

<a id="sym-545231"></a>

## UE::Online::Private::FBindOperation::FBindOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1872 · function

```
UE::Online::Private::FBindOperation::FBindOperation(ObjectType * Object,Callable Func)
```

AST · строки 1872–1875

```
1873 Инициализирует — : Impl(MakeShared<FBindImpl<ObjectType, Callable>>(Object, MoveTempIfPossible(Func)))
1874 Пустое тело функции.
```

<a id="sym-545232"></a>

## UE::Online::Private::FBindOperation::operator ()

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1877 · function

```
TOnlineAsyncOpHandle<OperationType> UE::Online::Private::FBindOperation::operator ()(typename OperationType::Params && Params) const
```

AST · строки 1877–1881

```
1879 Вызывает check(Impl)
1880 Возвращает (*Impl)(MoveTempIfPossible(Params))
```

<a id="sym-545233"></a>

## UE::Online::RunLobbyFunctionalTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1933 · function

```
TOnlineAsyncOpHandle<FFunctionalTestLobbies> UE::Online::RunLobbyFunctionalTest(IAuth & AuthInterface,FLobbiesCommon & LobbiesCommon,FLobbyEvents & LobbyEvents)
```

AST · строки 1933–2436

```
1935 Объявляет — static const FString ConfigName = TEXT("FunctionalTest");
1936 Объявляет — static const FString User1KeyName = TEXT("User1");
1937 Объявляет — static const FString User2KeyName = TEXT("User2");
1938 Объявляет — static const FString CreateLobbyKeyName = TEXT("CreateLobby");
1939 Объявляет — static const FString FindLobbyKeyName = TEXT("FindLobby");
1940 Объявляет — static const FString LobbyEventCaptureKeyName = TEXT("LobbyEventCapture");
1941 Объявляет — static const FString ConfigNameKeyName = TEXT("Config");
1942 Объявляет — static const FString SearchKeyName = TEXT("SearchKey");
1944 Объявляет — static const FSchemaId LobbySchemaId = TEXT("FunctionalTestLobbies");
1945 Объявляет — static const FSchemaAttributeId LobbyCreateTimeAttributeId = TEXT("LobbyCreateTime");
1946 Объявляет — static const FSchemaAttributeId LobbyAttributeId1 = TEXT("LobbyAttributeId1");
1947 Объявляет — static const FSchemaAttributeId LobbyMemberAttributeId1 = TEXT("LobbyMemberAttributeId1");
1948 Объявляет — static const FSchemaVariant LobbyAttribute1Value1 = TEXT("LobbyAttribute1Value1");
1949 Объявляет — static const FSchemaVariant LobbyAttribute1Value2 = TEXT("LobbyAttribute1Value2");
1950 Объявляет — static const FSchemaVariant LobbyMemberAttribute1Value1 = TEXT("LobbyMemberAttribute1Value1");
1951 Объявляет — static const FSchemaVariant LobbyMemberAttribute1Value2 = TEXT("LobbyMemberAttribute1Value2");
1952 Объявляет — static const FName LocalLobbyName = TEXT("test");
1954 Операция — struct FSearchParams { int64 LobbyCreateTime = 0; }
1959 Объявляет — TSharedRef<FFunctionalTestConfig> TestConfig = MakeShared<FFunctionalTestConfig>();
1960 Вызывает LobbiesCommon.LoadConfig(*TestConfig, ConfigName)
1962 Объявляет — TOnlineAsyncOpRef<FFunctionalTestLobbies> Op = LobbiesCommon.GetOp<FFunctionalTestLobbies>(FFunctionalTestLobbies::Params{});
1965 Вызывает Op->Data.Set(LobbyEventCaptureKeyName, MakeShared<FLobbyEventCapture>(LobbyEvents))
1967 Вызывает Op->Then(Private::ConsumeStepResult<Private::FFunctionalTestLogoutAllUsers>(*Op, &Private::FunctionalTestLogoutAllUsers, Private::FFunctionalTestLogoutAllUsers::Params{&AuthInterface})) .Then(Private::CaptureStepResult<Private::FFunctionalTestLoginUser>(*Op, User1KeyName, &Private::FunctionalTestLoginUser, Private::FFunctionalTestLoginUser::Params{&AuthInterface, FPlatformMisc::GetPlatformUserForUserIndex(0), *TestConfig->TestAccount1Type, TestConfig->TestAccount1Id, TestConfig->TestAccount1Token})) .Then(Private::CaptureStepResult<Private::FFunctionalTestLoginUser>(*Op, User2KeyName, &Private::FunctionalTestLoginUser, Private::FFunctionalTestLoginUser::Params{&AuthInterface, FPlatformMisc::GetPlatformUserForUserIndex(1), *TestConfig->TestAccount2Type, TestConfig->TestAccount2Id, TestConfig->TestAccount2Token})) //---------------------------------------------------------------------------------------------- // Test 1: // Step 1: Create a lobby with primary user. // Step 2: Modify lobby attribute. // Step 3: Modify lobby member attribute. // Step 4: Leave lobby with primary user. //---------------------------------------------------------------------------------------------- .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); // Create a lobby FCreateLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LocalName = LocalLobbyName; Params.SchemaId = LobbySchemaId; Params.MaxMembers = 2; Params.JoinPolicy = ELobbyJoinPolicy::InvitationOnly; Params.Attributes.Add(LobbyAttributeId1, LobbyAttribute1Value1); Params.UserAttributes.Add(LobbyMemberAttributeId1, LobbyMemberAttribute1Value1); return Params; }) .Then(Private::CaptureOperationStepResult<FCreateLobby>(*Op, CreateLobbyKeyName, Private::FBindOperation<FCreateLobby>(&LobbiesCommon, &FLobbiesCommon::CreateLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); // Check both lobby joined events were received and in the correct order. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } // Check lobby attributes are set to the expected values. if (!CreateResult.Lobby->Attributes.OrderIndependentCompareEqual( TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyAttributeId1, LobbyAttribute1Value1}})) { InAsyncOp.SetError(Errors::Cancelled()); } const TSharedRef<const FLobbyMember>* MemberData = CreateResult.Lobby->Members.Find(User1Info.AccountInfo->AccountId); if (CreateResult.Lobby->Members.Num() == 1 && MemberData != nullptr) { if (!(**MemberData).Attributes.OrderIndependentCompareEqual( TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyMemberAttributeId1, LobbyMemberAttribute1Value1}})) { InAsyncOp.SetError(Errors::Cancelled()); } } else { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FModifyLobbyAttributes::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; Params.UpdatedAttributes = {{LobbyAttributeId1, LobbyAttribute1Value2}}; return Params; }) .Then(Private::ConsumeOperationStepResult<FModifyLobbyAttributes>(*Op, Private::FBindOperation<FModifyLobbyAttributes>(&LobbiesCommon, &FLobbiesCommon::ModifyLobbyAttributes))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check that modification event was received. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->LobbyAttributesChanged.Num() == 1) { const FLobbyAttributesChanged& Notification = EventCapture->LobbyAttributesChanged[0].Notification; TSet<FSchemaAttributeId> ChangedKeys; Notification.ChangedAttributes.GetKeys(ChangedKeys); if (!ChangedKeys.Difference(TSet<FSchemaAttributeId>{LobbyAttributeId1}).IsEmpty() || !Notification.Lobby->Attributes.OrderIndependentCompareEqual(TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyAttributeId1, LobbyAttribute1Value2}})) { InAsyncOp.SetError(Errors::Cancelled()); } } else { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FModifyLobbyMemberAttributes::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; Params.UpdatedAttributes = {{LobbyMemberAttributeId1, LobbyMemberAttribute1Value2}}; return Params; }) .Then(Private::ConsumeOperationStepResult<FModifyLobbyMemberAttributes>(*Op, Private::FBindOperation<FModifyLobbyMemberAttributes>(&LobbiesCommon, &FLobbiesCommon::ModifyLobbyMemberAttributes))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); // Check that modification event was received. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->LobbyMemberAttributesChanged.Num() == 1) { const FLobbyMemberAttributesChanged& Notification = EventCapture->LobbyMemberAttributesChanged[0].Notification; if (const TSharedRef<const FLobbyMember>* MemberData = Notification.Lobby->Members.Find(User1Info.AccountInfo->AccountId)) { TSet<FSchemaAttributeId> ChangedKeys; Notification.ChangedAttributes.GetKeys(ChangedKeys); if (!ChangedKeys.Difference(TSet<FSchemaAttributeId>{LobbyMemberAttributeId1}).IsEmpty() || !(**MemberData).Attributes.OrderIndependentCompareEqual(TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyMemberAttributeId1, LobbyMemberAttribute1Value2}})) { InAsyncOp.SetError(Errors::Cancelled()); } } else { InAsyncOp.SetError(Errors::Cancelled()); } } else { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FLeaveLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FLeaveLobby>(*Op, Private::FBindOperation<FLeaveLobby>(&LobbiesCommon, &FLobbiesCommon::LeaveLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check for expected events. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } }) //---------------------------------------------------------------------------------------------- // Test 2: // Step 1: Create a lobby with primary user. // Step 2: Primary user invites secondary user. // Step 3: Join lobby with secondary user. // Step 4: Leave lobby with secondary user. // Step 5: Leave lobby with primary user. //---------------------------------------------------------------------------------------------- .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); FCreateLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LocalName = LocalLobbyName; Params.SchemaId = LobbySchemaId; Params.MaxMembers = 2; Params.JoinPolicy = ELobbyJoinPolicy::InvitationOnly; //Params.Attributes; return Params; }) .Then(Private::CaptureOperationStepResult<FCreateLobby>(*Op, CreateLobbyKeyName, Private::FBindOperation<FCreateLobby>(&LobbiesCommon, &FLobbiesCommon::CreateLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check both lobby joined events were received and in the correct order. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FInviteLobbyMember::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; Params.TargetAccountId = User2Info.AccountInfo->AccountId; return Params; }) .Then(Private::ConsumeOperationStepResult<FInviteLobbyMember>(*Op, Private::FBindOperation<FInviteLobbyMember>(&LobbiesCommon, &FLobbiesCommon::InviteLobbyMember))) .Then([TestConfig, LobbyEventsPtr = &LobbyEvents](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); return Private::AwaitInvitation(*LobbyEventsPtr, User2Info.AccountInfo->AccountId, CreateLobbyResult.Lobby->LobbyId, TestConfig->InvitationWaitSeconds); }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp, TDefaultErrorResultInternal<FLobbyId>&& Result) { if (Result.IsError()) { InAsyncOp.SetError(Errors::Cancelled(Result.GetErrorValue())); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FJoinLobby::Params Params; Params.LocalAccountId = User2Info.AccountInfo->AccountId; Params.LocalName = LocalLobbyName; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FJoinLobby>(*Op, Private::FBindOperation<FJoinLobby>(&LobbiesCommon, &FLobbiesCommon::JoinLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check both lobby joined events were received and in the correct order. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberJoined.Num() != 1) { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FLeaveLobby::Params Params; Params.LocalAccountId = User2Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FLeaveLobby>(*Op, Private::FBindOperation<FLeaveLobby>(&LobbiesCommon, &FLobbiesCommon::LeaveLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check for expected events. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberLeft.Num() != 1) { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FLeaveLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FLeaveLobby>(*Op, Private::FBindOperation<FLeaveLobby>(&LobbiesCommon, &FLobbiesCommon::LeaveLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check for expected events. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } }) //---------------------------------------------------------------------------------------------- // Test 3: Simple search // Step 1: Create a lobby with primary user. // Step 2: Secondary user searches for lobbies. // Step 3: Join lobby with secondary user. // Step 4: Leave lobby with secondary user. // Step 5: Leave lobby with primary user. //---------------------------------------------------------------------------------------------- // todo: additional functional tests for search. // find by lobby id, find by user, find by attributes. Search types are mutually exclusive and // should return invalid args if multiple search types are passed for a search. .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); TSharedRef<FSearchParams> SearchParams = MakeShared<FSearchParams>(); SearchParams->LobbyCreateTime = static_cast<int64>(FPlatformTime::Seconds()); InAsyncOp.Data.Set(SearchKeyName, TSharedRef<FSearchParams>(SearchParams)); FCreateLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LocalName = LocalLobbyName; Params.SchemaId = LobbySchemaId; Params.MaxMembers = 2; Params.JoinPolicy = ELobbyJoinPolicy::PublicAdvertised; Params.Attributes = {{ LobbyCreateTimeAttributeId, SearchParams->LobbyCreateTime }}; return Params; }) .Then(Private::CaptureOperationStepResult<FCreateLobby>(*Op, CreateLobbyKeyName, Private::FBindOperation<FCreateLobby>(&LobbiesCommon, &FLobbiesCommon::CreateLobby))) .Then([TestConfig](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check both lobby joined events were received and in the correct order. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } // Wait some time so lobby creation can propagate before searching for it on another client. return Private::AwaitSleepFor(TestConfig->FindMatchReplicationDelay); }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp, int) { }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); const TSharedRef<FSearchParams>& SearchParams = GetOpDataChecked<TSharedRef<FSearchParams>>(InAsyncOp, SearchKeyName); // Search for lobby from create. Searching by attribute will also limit results by bucket id. FFindLobbies::Params Params; Params.LocalAccountId = User2Info.AccountInfo->AccountId; Params.Filters = {{LobbyCreateTimeAttributeId, ESchemaAttributeComparisonOp::Equals, SearchParams->LobbyCreateTime}}; return Params; }) .Then(Private::CaptureOperationStepResult<FFindLobbies>(*Op, FindLobbyKeyName, Private::FBindOperation<FFindLobbies>(&LobbiesCommon, &FLobbiesCommon::FindLobbies))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); const FFindLobbies::Result& FindResults = GetOpDataChecked<FFindLobbies::Result>(InAsyncOp, FindLobbyKeyName); if (FindResults.Lobbies.Num() != 1) { InAsyncOp.SetError(Errors::Cancelled()); return FJoinLobby::Params{}; } FJoinLobby::Params Params; Params.LocalAccountId = User2Info.AccountInfo->AccountId; Params.LocalName = LocalLobbyName; Params.LobbyId = FindResults.Lobbies[0]->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FJoinLobby>(*Op, Private::FBindOperation<FJoinLobby>(&LobbiesCommon, &FLobbiesCommon::JoinLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check both lobby joined events were received and in the correct order. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberJoined.Num() != 1) { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FLeaveLobby::Params Params; Params.LocalAccountId = User2Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FLeaveLobby>(*Op, Private::FBindOperation<FLeaveLobby>(&LobbiesCommon, &FLobbiesCommon::LeaveLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check for expected events. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 1|| EventCapture->LobbyMemberLeft.Num() != 1) { InAsyncOp.SetError(Errors::Cancelled()); } }) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Prepare for next test check. GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty(); const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName); const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName); FLeaveLobby::Params Params; Params.LocalAccountId = User1Info.AccountInfo->AccountId; Params.LobbyId = CreateLobbyResult.Lobby->LobbyId; return Params; }) .Then(Private::ConsumeOperationStepResult<FLeaveLobby>(*Op, Private::FBindOperation<FLeaveLobby>(&LobbiesCommon, &FLobbiesCommon::LeaveLobby))) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { // Check for expected events. const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName); if (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex) { InAsyncOp.SetError(Errors::Cancelled()); } }) //---------------------------------------------------------------------------------------------- // Complete //---------------------------------------------------------------------------------------------- // Complete the test by logging out all users. .Then(Private::ConsumeStepResult<Private::FFunctionalTestLogoutAllUsers>(*Op, &Private::FunctionalTestLogoutAllUsers, Private::FFunctionalTestLogoutAllUsers::Params{ &AuthInterface })) .Then([](TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp) { InAsyncOp.SetResult(FFunctionalTestLobbies::Result{}); }) .Enqueue(LobbiesCommon.GetServices().GetParallelQueue())
2435 Возвращает Op->GetHandle()
```

<a id="sym-545234"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1980 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1802(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 1980–1996

```
1979 Захват лямбды — []
1982 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
1984 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
1987 Объявляет — FCreateLobby::Params Params;
1988 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
1989 Записывает в Params.LocalName значение LocalLobbyName
1990 Записывает в Params.SchemaId значение LobbySchemaId
1991 Записывает в Params.MaxMembers значение 2
1992 Записывает в Params.JoinPolicy значение ELobbyJoinPolicy::InvitationOnly
1993 Вызывает Params.Attributes.Add(LobbyAttributeId1, LobbyAttribute1Value1)
1994 Вызывает Params.UserAttributes.Add(LobbyMemberAttributeId1, LobbyMemberAttribute1Value1)
1995 Возвращает Params
```

<a id="sym-545235"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 1999 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1902(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 1999–2032

```
1998 Захват лямбды — []
2000 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2001 Объявляет — const FCreateLobby::Result& CreateResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2004 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2005 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex)
2009   Вызывает InAsyncOp.SetError(Errors::Cancelled())
2013 Если (!CreateResult.Lobby->Attributes.OrderIndependentCompareEqual( TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyAttributeId1, LobbyAttribute1Value1}}))
2016   Вызывает InAsyncOp.SetError(Errors::Cancelled())
2019 Объявляет — const TSharedRef<const FLobbyMember>* MemberData = CreateResult.Lobby->Members.Find(User1Info.AccountInfo->AccountId);
2020 Если (CreateResult.Lobby->Members.Num() == 1 && MemberData != nullptr)
2022   Если (!(**MemberData).Attributes.OrderIndependentCompareEqual( TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyMemberAttributeId1, LobbyMemberAttribute1Value1}}))
2025     Вызывает InAsyncOp.SetError(Errors::Cancelled())
2028 Иначе
2030   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545236"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2034 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1a02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2034–2046

```
2033 Захват лямбды — []
2036 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2038 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2039 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2041 Объявляет — FModifyLobbyAttributes::Params Params;
2042 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2043 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2044 Записывает в Params.UpdatedAttributes значение {{LobbyAttributeId1, LobbyAttribute1Value2}}
2045 Возвращает Params
```

<a id="sym-545237"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2049 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1b02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2049–2069

```
2048 Захват лямбды — []
2051 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2052 Если (EventCapture->LobbyAttributesChanged.Num() == 1)
2054   Объявляет — const FLobbyAttributesChanged& Notification = EventCapture->LobbyAttributesChanged[0].Notification;
2056   Объявляет — TSet<FSchemaAttributeId> ChangedKeys;
2057   Вызывает Notification.ChangedAttributes.GetKeys(ChangedKeys)
2059   Если (!ChangedKeys.Difference(TSet<FSchemaAttributeId>{LobbyAttributeId1}).IsEmpty() || !Notification.Lobby->Attributes.OrderIndependentCompareEqual(TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyAttributeId1, LobbyAttribute1Value2}}))
2062     Вызывает InAsyncOp.SetError(Errors::Cancelled())
2065 Иначе
2067   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545238"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2071 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1c02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2071–2083

```
2070 Захват лямбды — []
2073 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2075 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2076 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2078 Объявляет — FModifyLobbyMemberAttributes::Params Params;
2079 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2080 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2081 Записывает в Params.UpdatedAttributes значение {{LobbyMemberAttributeId1, LobbyMemberAttribute1Value2}}
2082 Возвращает Params
```

<a id="sym-545239"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2086 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1d02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2086–2114

```
2085 Захват лямбды — []
2087 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2090 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2091 Если (EventCapture->LobbyMemberAttributesChanged.Num() == 1)
2093   Объявляет — const FLobbyMemberAttributesChanged& Notification = EventCapture->LobbyMemberAttributesChanged[0].Notification;
2094   Если (const TSharedRef<const FLobbyMember>* MemberData = Notification.Lobby->Members.Find(User1Info.AccountInfo->AccountId))
2096     Объявляет — TSet<FSchemaAttributeId> ChangedKeys;
2097     Вызывает Notification.ChangedAttributes.GetKeys(ChangedKeys)
2099     Если (!ChangedKeys.Difference(TSet<FSchemaAttributeId>{LobbyMemberAttributeId1}).IsEmpty() || !(**MemberData).Attributes.OrderIndependentCompareEqual(TMap<FSchemaAttributeId, FSchemaVariant>{{LobbyMemberAttributeId1, LobbyMemberAttribute1Value2}}))
2102       Вызывает InAsyncOp.SetError(Errors::Cancelled())
2105   Иначе
2107     Вызывает InAsyncOp.SetError(Errors::Cancelled())
2110 Иначе
2112   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545240"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2116 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1e02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2116–2127

```
2115 Захват лямбды — []
2118 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2120 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2121 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2123 Объявляет — FLeaveLobby::Params Params;
2124 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2125 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2126 Возвращает Params
```

<a id="sym-545241"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e1f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2130 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e1f02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2130–2139

```
2129 Захват лямбды — []
2132 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2133 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex)
2137   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545242"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2151 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2002(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2151–2165

```
2150 Захват лямбды — []
2153 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2155 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2157 Объявляет — FCreateLobby::Params Params;
2158 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2159 Записывает в Params.LocalName значение LocalLobbyName
2160 Записывает в Params.SchemaId значение LobbySchemaId
2161 Записывает в Params.MaxMembers значение 2
2162 Записывает в Params.JoinPolicy значение ELobbyJoinPolicy::InvitationOnly
2164 Возвращает Params
```

<a id="sym-545243"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2168 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2102(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2168–2177

```
2167 Захват лямбды — []
2170 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2171 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex)
2175   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545244"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2179 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2202(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2179–2192

```
2178 Захват лямбды — []
2181 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2183 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2184 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2185 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2187 Объявляет — FInviteLobbyMember::Params Params;
2188 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2189 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2190 Записывает в Params.TargetAccountId значение User2Info.AccountInfo->AccountId
2191 Возвращает Params
```

<a id="sym-545245"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2195 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2302(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2195–2199

```
2194 Захват лямбды — [TestConfig, LobbyEventsPtr = &LobbyEvents]
2196 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2197 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2198 Возвращает Private::AwaitInvitation(*LobbyEventsPtr, User2Info.AccountInfo->AccountId, CreateLobbyResult.Lobby->LobbyId, TestConfig->InvitationWaitSeconds)
```

<a id="sym-545246"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2201 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2402(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp, TDefaultErrorResultInternal<FLobbyId>&& Result)
```

Лямбда AST · строки 2201–2206

```
2200 Захват лямбды — []
2202 Если (Result.IsError())
2204   Вызывает InAsyncOp.SetError(Errors::Cancelled(Result.GetErrorValue()))
```

<a id="sym-545247"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2208 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2502(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2208–2220

```
2207 Захват лямбды — []
2210 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2212 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2213 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2215 Объявляет — FJoinLobby::Params Params;
2216 Записывает в Params.LocalAccountId значение User2Info.AccountInfo->AccountId
2217 Записывает в Params.LocalName значение LocalLobbyName
2218 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2219 Возвращает Params
```

<a id="sym-545248"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2223 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2602(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2223–2230

```
2222 Захват лямбды — []
2225 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2226 Если (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberJoined.Num() != 1)
2228   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545249"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2232 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2702(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2232–2243

```
2231 Захват лямбды — []
2234 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2236 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2237 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2239 Объявляет — FLeaveLobby::Params Params;
2240 Записывает в Params.LocalAccountId значение User2Info.AccountInfo->AccountId
2241 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2242 Возвращает Params
```

<a id="sym-545250"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2246 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2802(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2246–2253

```
2245 Захват лямбды — []
2248 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2249 Если (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberLeft.Num() != 1)
2251   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545251"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2255 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2902(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2255–2266

```
2254 Захват лямбды — []
2257 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2259 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2260 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2262 Объявляет — FLeaveLobby::Params Params;
2263 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2264 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2265 Возвращает Params
```

<a id="sym-545252"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2269 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2a02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2269–2278

```
2268 Захват лямбды — []
2271 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2272 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex)
2276   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545253"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2294 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2b02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2294–2312

```
2293 Захват лямбды — []
2296 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2298 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2300 Объявляет — TSharedRef<FSearchParams> SearchParams = MakeShared<FSearchParams>();
2301 Записывает в SearchParams->LobbyCreateTime значение static_cast<int64>(FPlatformTime::Seconds())
2302 Вызывает InAsyncOp.Data.Set(SearchKeyName, TSharedRef<FSearchParams>(SearchParams))
2304 Объявляет — FCreateLobby::Params Params;
2305 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2306 Записывает в Params.LocalName значение LocalLobbyName
2307 Записывает в Params.SchemaId значение LobbySchemaId
2308 Записывает в Params.MaxMembers значение 2
2309 Записывает в Params.JoinPolicy значение ELobbyJoinPolicy::PublicAdvertised
2310 Записывает в Params.Attributes значение {{ LobbyCreateTimeAttributeId, SearchParams->LobbyCreateTime }}
2311 Возвращает Params
```

<a id="sym-545254"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2315 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2c02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2315–2327

```
2314 Захват лямбды — [TestConfig]
2317 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2318 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyJoined.Num() != 1 || EventCapture->LobbyMemberJoined.Num() != 1 || EventCapture->LobbyJoined[0].GlobalIndex > EventCapture->LobbyMemberJoined[0].GlobalIndex)
2322   Вызывает InAsyncOp.SetError(Errors::Cancelled())
2326 Возвращает Private::AwaitSleepFor(TestConfig->FindMatchReplicationDelay)
```

<a id="sym-545255"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2329 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2d02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp, int)
```

Лямбда AST · строки 2329–2330

```
2328 Захват лямбды — []
2329 Пустое тело функции.
```

<a id="sym-545256"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2332 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2e02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2332–2342

```
2331 Захват лямбды — []
2333 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2334 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2335 Объявляет — const TSharedRef<FSearchParams>& SearchParams = GetOpDataChecked<TSharedRef<FSearchParams>>(InAsyncOp, SearchKeyName);
2338 Объявляет — FFindLobbies::Params Params;
2339 Записывает в Params.LocalAccountId значение User2Info.AccountInfo->AccountId
2340 Записывает в Params.Filters значение {{LobbyCreateTimeAttributeId, ESchemaAttributeComparisonOp::Equals, SearchParams->LobbyCreateTime}}
2341 Возвращает Params
```

<a id="sym-545257"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e2f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2345 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e2f02(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2345–2364

```
2344 Захват лямбды — []
2347 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2349 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2350 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2351 Объявляет — const FFindLobbies::Result& FindResults = GetOpDataChecked<FFindLobbies::Result>(InAsyncOp, FindLobbyKeyName);
2353 Если (FindResults.Lobbies.Num() != 1)
2355   Вызывает InAsyncOp.SetError(Errors::Cancelled())
2356   Возвращает FJoinLobby::Params{}
2359 Объявляет — FJoinLobby::Params Params;
2360 Записывает в Params.LocalAccountId значение User2Info.AccountInfo->AccountId
2361 Записывает в Params.LocalName значение LocalLobbyName
2362 Записывает в Params.LobbyId значение FindResults.Lobbies[0]->LobbyId
2363 Возвращает Params
```

<a id="sym-545258"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2367 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3002(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2367–2374

```
2366 Захват лямбды — []
2369 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2370 Если (EventCapture->GetTotalNotificationsReceived() != 1 || EventCapture->LobbyMemberJoined.Num() != 1)
2372   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545259"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2376 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3102(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2376–2387

```
2375 Захват лямбды — []
2378 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2380 Объявляет — const Private::FFunctionalTestLoginUser::Result& User2Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User2KeyName);
2381 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2383 Объявляет — FLeaveLobby::Params Params;
2384 Записывает в Params.LocalAccountId значение User2Info.AccountInfo->AccountId
2385 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2386 Возвращает Params
```

<a id="sym-545260"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2390 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3202(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2390–2397

```
2389 Захват лямбды — []
2392 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2393 Если (EventCapture->GetTotalNotificationsReceived() != 1|| EventCapture->LobbyMemberLeft.Num() != 1)
2395   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545261"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2399 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3302(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2399–2410

```
2398 Захват лямбды — []
2401 Вызывает GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName)->Empty()
2403 Объявляет — const Private::FFunctionalTestLoginUser::Result& User1Info = GetOpDataChecked<Private::FFunctionalTestLoginUser::Result>(InAsyncOp, User1KeyName);
2404 Объявляет — const FCreateLobby::Result& CreateLobbyResult = GetOpDataChecked<FCreateLobby::Result>(InAsyncOp, CreateLobbyKeyName);
2406 Объявляет — FLeaveLobby::Params Params;
2407 Записывает в Params.LocalAccountId значение User1Info.AccountInfo->AccountId
2408 Записывает в Params.LobbyId значение CreateLobbyResult.Lobby->LobbyId
2409 Возвращает Params
```

<a id="sym-545262"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2413 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3402(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2413–2422

```
2412 Захват лямбды — []
2415 Объявляет — const TSharedRef<FLobbyEventCapture>& EventCapture = GetOpDataChecked<TSharedRef<FLobbyEventCapture>>(InAsyncOp, LobbyEventCaptureKeyName);
2416 Если (EventCapture->GetTotalNotificationsReceived() != 2 || EventCapture->LobbyLeft.Num() != 1 || EventCapture->LobbyMemberLeft.Num() != 1 || EventCapture->LobbyLeft[0].GlobalIndex < EventCapture->LobbyMemberLeft[0].GlobalIndex)
2420   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-545263"></a>

## UE::Online::RunLobbyFunctionalTest::__anon564a862e3502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.cpp, строка 2430 · function

```
UE::Online::RunLobbyFunctionalTest::__anon564a862e3502(TOnlineAsyncOp<FFunctionalTestLobbies>& InAsyncOp)
```

Лямбда AST · строки 2430–2432

```
2429 Захват лямбды — []
2431 Вызывает InAsyncOp.SetResult(FFunctionalTestLobbies::Result{})
```

<a id="sym-545264"></a>

## UE::Online::RunLobbyFunctionalTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTests.h, строка 15 · prototype

```
TOnlineAsyncOpHandle<FFunctionalTestLobbies> UE::Online::RunLobbyFunctionalTest(IAuth & AuthInterface,FLobbiesCommon & LobbiesCommon,FLobbyEvents & LobbyEvents)
```

[Разбор связанной реализации](symbols-0546.md#sym-545233)

<a id="sym-545265"></a>

## UE::Online::FLobbyClientData::FLobbyClientData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 13 · function

```
UE::Online::FLobbyClientData::FLobbyClientData(FLobbyId LobbyId,const TSharedRef<const FSchemaRegistry> & InSchemaRegistry)
```

AST · строки 13–18

```
14 Инициализирует — : SchemaRegistry(InSchemaRegistry) , InternalPublicData(MakeShared<FLobbyInternal>(InSchemaRegistry))
17 Записывает в InternalPublicData->LobbyId значение LobbyId
```

<a id="sym-545266"></a>

## UE::Online::FLobbyClientData::GetMemberData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 20 · function

```
TSharedPtr<const FLobbyMemberInternal> UE::Online::FLobbyClientData::GetMemberData(FAccountId MemberAccountId) const
```

AST · строки 20–24

```
22 Объявляет — const TSharedRef<FLobbyMemberInternal>* FoundMemberData = MemberDataStorage.Find(MemberAccountId);
23 Возвращает FoundMemberData ? *FoundMemberData : TSharedPtr<const FLobbyMemberInternal>()
```

<a id="sym-545267"></a>

## UE::Online::FLobbyClientData::PrepareServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 26 · function

```
TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> UE::Online::FLobbyClientData::PrepareServiceSnapshot(FLobbyClientDataPrepareServiceSnapshot::Params && Params) const
```

AST · строки 26–139

```
28 Объявляет — FPreparedServiceChanges NewPreparedServiceChanges;
31 Вызывает ResetPreparedChanges()
34 Объявляет — TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot> PrepareLobbyServiceSnapshotResult = InternalPublicData->SchemaData.PrepareServiceSnapshot({ TOptional<FSchemaId>(), MoveTemp(Params.LobbySnapshot.SchemaServiceSnapshot) });
36 Если (PrepareLobbyServiceSnapshotResult.IsError())
38   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareServiceSnapshot] Failed to prepare lobby service snapshot: Lobby[%ls], Result[%ls]", *ToLogString(InternalPublicData->LobbyId), *PrepareLobbyServiceSnapshotResult.GetErrorValue().GetLogString())
40   Возвращает TOnlineResult<FLobbyClientDataPrepareServiceSnapshot>(MoveTemp(PrepareLobbyServiceSnapshotResult.GetErrorValue()))
45 Объявляет — TOptional<FSchemaId> NewDerivedSchemaId = PrepareLobbyServiceSnapshotResult.GetOkValue().DerivedSchemaId;
49 Перебор — for (const TPair<FAccountId, TSharedRef<FLobbyMemberInternal>>& MemberData : MemberDataStorage)
52   Если (!Params.LobbySnapshot.Members.Contains(MemberData.Key))
55     Если (const ELobbyMemberLeaveReason* MemberLeaveReason = Params.LeaveReasons.Find(MemberData.Key))
57       Вызывает NewPreparedServiceChanges.LeavingMembers.Add({MemberData.Value, *MemberLeaveReason})
59     Иначе
61       Объявляет — const ELobbyMemberLeaveReason DefaultLeaveReason = ELobbyMemberLeaveReason::Disconnected;
62       Вызывает NewPreparedServiceChanges.LeavingMembers.Add({ MemberData.Value, DefaultLeaveReason })
63       Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareServiceSnapshot] Member left lobby without giving reason, defaulting to %ls: Lobby[%ls], Member[%ls]", *ToLogString(InternalPublicData->LobbyId), LexToString(DefaultLeaveReason), *ToLogString(MemberData.Key))
71 Перебор — for (TPair<FAccountId, FLobbyMemberServiceSnapshot>& MemberSnapshotPair : Params.LobbyMemberSnapshots)
73   Если (!Params.LobbySnapshot.Members.Contains(MemberSnapshotPair.Key))
75     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareServiceSnapshot] Member update ignored for unknown member: Lobby[%ls], Member[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(MemberSnapshotPair.Key))
78   Иначе
80     Объявляет — FLobbyMemberServiceSnapshot& MemberSnapshot = MemberSnapshotPair.Value;
81     Объявляет — FLobbyMemberInternal* PreparingMemberData = nullptr;
84     Если (const TSharedRef<FLobbyMemberInternal>* MemberData = MemberDataStorage.Find(MemberSnapshot.AccountId))
86       Вызывает NewPreparedServiceChanges.UpdatedMemberDataStorage.Add(*MemberData)
87       Записывает в PreparingMemberData значение &MemberData->Get()
89     Иначе
92       Объявляет — TSharedRef<FLobbyMemberInternal> NewMemberData = MakeShared<FLobbyMemberInternal>(SchemaRegistry);
93       Записывает в NewMemberData->AccountId значение MemberSnapshot.AccountId
94       Вызывает NewPreparedServiceChanges.NewMemberDataStorage.Add(NewMemberData)
95       Записывает в PreparingMemberData значение &NewMemberData.Get()
99     Объявляет — TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot> PrepareLobbyMemberServiceSnapshotResult = PreparingMemberData->SchemaData.PrepareServiceSnapshot({ NewDerivedSchemaId, MoveTemp(MemberSnapshot.SchemaServiceSnapshot) });
101     Если (PrepareLobbyMemberServiceSnapshotResult.IsError())
103       Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareServiceSnapshot] Failed to prepare lobby member service snapshot: Lobby[%ls], Member[%ls], Result[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(MemberSnapshot.AccountId), *PrepareLobbyMemberServiceSnapshotResult.GetErrorValue().GetLogString())
105       Возвращает TOnlineResult<FLobbyClientDataPrepareServiceSnapshot>(MoveTemp(PrepareLobbyMemberServiceSnapshotResult.GetErrorValue()))
111 Если (InternalPublicData->OwnerAccountId != Params.LobbySnapshot.OwnerAccountId)
113   Если (!Params.LobbySnapshot.Members.Contains(Params.LobbySnapshot.OwnerAccountId))
115     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareServiceSnapshot] Lobby owner chage failed - lobby member data not found: Lobby[%ls], Member[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LobbySnapshot.OwnerAccountId))
117     Возвращает TOnlineResult<FLobbyClientDataPrepareServiceSnapshot>(Errors::InvalidState())
120   Записывает в NewPreparedServiceChanges.OwnerAccountId значение Params.LobbySnapshot.OwnerAccountId
124 Если (InternalPublicData->MaxMembers != Params.LobbySnapshot.MaxMembers)
126   Записывает в NewPreparedServiceChanges.MaxMembers значение Params.LobbySnapshot.MaxMembers
130 Если (InternalPublicData->JoinPolicy != Params.LobbySnapshot.JoinPolicy)
132   Записывает в NewPreparedServiceChanges.JoinPolicy значение Params.LobbySnapshot.JoinPolicy
136 Записывает в PreparedServiceChanges значение MoveTemp(NewPreparedServiceChanges)
138 Возвращает TOnlineResult<FLobbyClientDataPrepareServiceSnapshot>(FLobbyClientDataPrepareServiceSnapshot::Result{})
```

<a id="sym-545268"></a>

## UE::Online::FLobbyClientData::CommitServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 141 · function

```
FLobbyClientDataCommitServiceSnapshot::Result UE::Online::FLobbyClientData::CommitServiceSnapshot(FLobbyClientDataCommitServiceSnapshot::Params && Params)
```

AST · строки 141–289

```
143 Объявляет — FLobbyClientDataCommitServiceSnapshot::Result CommitResult;
144 Объявляет — const bool bDispatchNotifications = Params.LobbyEvents != nullptr && !LocalMembers.IsEmpty();
146 Если (!PreparedServiceChanges)
148   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::CommitServiceSnapshot] Commit failed, no pending changes found: Lobby[%ls]", *ToLogString(InternalPublicData->LobbyId))
150   Возвращает CommitResult
154 Объявляет — FSchemaCategoryInstanceCommitServiceSnapshot::Result CommitLobbyServiceSnapshotResult = InternalPublicData->SchemaData.CommitServiceSnapshot();
155 Объявляет — FSchemaServiceClientChanges& LobbyServiceClientChanges = CommitLobbyServiceSnapshotResult.ClientChanges;
159 Если (LobbyServiceClientChanges.SchemaId)
161   Объявляет — FLobbySchemaChanged LobbySchemaChanged = { InternalPublicData, InternalPublicData->SchemaId, *LobbyServiceClientChanges.SchemaId };
162   Записывает в InternalPublicData->SchemaId значение *LobbyServiceClientChanges.SchemaId
163   Если (bDispatchNotifications)
165     Вызывает Params.LobbyEvents->OnLobbySchemaChanged.Broadcast(LobbySchemaChanged)
169 Объявляет — const bool bAnyLobbyAttributesChanged = !LobbyServiceClientChanges.AddedAttributes.IsEmpty() || !LobbyServiceClientChanges.ChangedAttributes.IsEmpty() || !LobbyServiceClientChanges.RemovedAttributes.IsEmpty();
175 Если (bDispatchNotifications && bAnyLobbyAttributesChanged)
177   Вызывает Params.LobbyEvents->OnLobbyAttributesChanged.Broadcast({ InternalPublicData, MoveTemp(LobbyServiceClientChanges.AddedAttributes), MoveTemp(LobbyServiceClientChanges.ChangedAttributes), MoveTemp(LobbyServiceClientChanges.RemovedAttributes) })
185 Перебор — for (TSharedRef<FLobbyMemberInternal> NewMember : PreparedServiceChanges->NewMemberDataStorage)
188   Вызывает NewMember->SchemaData.CommitServiceSnapshot()
191   Вызывает AddMember(NewMember)
194   Если (bDispatchNotifications)
196     Вызывает Params.LobbyEvents->OnLobbyMemberJoined.Broadcast({ InternalPublicData, NewMember })
201 Перебор — for (TSharedRef<FLobbyMemberInternal> UpdatedMember : PreparedServiceChanges->UpdatedMemberDataStorage)
204   Объявляет — FSchemaCategoryInstanceCommitServiceSnapshot::Result CommitLobbyMemberServiceSnapshotResult = UpdatedMember->SchemaData.CommitServiceSnapshot();
205   Объявляет — FSchemaServiceClientChanges& LobbyMemberServiceClientChanges = CommitLobbyMemberServiceSnapshotResult.ClientChanges;
207   Объявляет — const bool bAnyLobbyMemberAttributesChanged = !LobbyMemberServiceClientChanges.AddedAttributes.IsEmpty() || !LobbyMemberServiceClientChanges.ChangedAttributes.IsEmpty() || !LobbyMemberServiceClientChanges.RemovedAttributes.IsEmpty();
213   Если (bDispatchNotifications && bAnyLobbyMemberAttributesChanged)
215     Вызывает Params.LobbyEvents->OnLobbyMemberAttributesChanged.Broadcast({ InternalPublicData, UpdatedMember, MoveTemp(LobbyMemberServiceClientChanges.AddedAttributes), MoveTemp(LobbyMemberServiceClientChanges.ChangedAttributes), MoveTemp(LobbyMemberServiceClientChanges.RemovedAttributes) })
225 Перебор — for (TPair<TSharedRef<FLobbyMemberInternal>, ELobbyMemberLeaveReason> LeavingMemberPair : PreparedServiceChanges->LeavingMembers)
227   Вызывает RemoveMember(LeavingMemberPair.Key)
229   Если (LeavingMemberPair.Key->bIsLocalMember)
231     Вызывает CommitResult.LeavingLocalMembers.Add(LeavingMemberPair.Key->AccountId)
234   Если (bDispatchNotifications)
236     Вызывает Params.LobbyEvents->OnLobbyMemberLeft.Broadcast({ InternalPublicData, LeavingMemberPair.Key, LeavingMemberPair.Value })
241 Если (PreparedServiceChanges->OwnerAccountId)
244   Если (TSharedRef<FLobbyMemberInternal>* OwnerMemberData = MemberDataStorage.Find(*PreparedServiceChanges->OwnerAccountId))
246     Записывает в InternalPublicData->OwnerAccountId значение *PreparedServiceChanges->OwnerAccountId
248     Если (bDispatchNotifications)
250       Вызывает Params.LobbyEvents->OnLobbyLeaderChanged.Broadcast(FLobbyLeaderChanged{ InternalPublicData, *OwnerMemberData })
253   Иначе
255     Записывает в InternalPublicData->OwnerAccountId значение FAccountId()
260 Если (PreparedServiceChanges->MaxMembers)
262   Записывает в InternalPublicData->MaxMembers значение *PreparedServiceChanges->MaxMembers
266 Если (PreparedServiceChanges->JoinPolicy)
268   Записывает в InternalPublicData->JoinPolicy значение *PreparedServiceChanges->JoinPolicy
272 Если (bDispatchNotifications && LocalMembers.IsEmpty())
274   Объявляет — TArray<TSharedRef<FLobbyMemberInternal>> LeavingRemoteMembers;
275   Вызывает MemberDataStorage.GenerateValueArray(LeavingRemoteMembers)
277   Перебор — for (TSharedRef<FLobbyMemberInternal>& LeavingRemoteMember : LeavingRemoteMembers)
279     Вызывает RemoveMember(LeavingRemoteMember)
280     Вызывает Params.LobbyEvents->OnLobbyMemberLeft.Broadcast(FLobbyMemberLeft{ InternalPublicData, LeavingRemoteMember, ELobbyMemberLeaveReason::Left })
283   Вызывает Params.LobbyEvents->OnLobbyLeft.Broadcast(FLobbyLeft{ InternalPublicData })
287 Вызывает ResetPreparedChanges()
288 Возвращает CommitResult
```

<a id="sym-545269"></a>

## UE::Online::FLobbyClientData::PrepareClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 291 · function

```
TOnlineResult<FLobbyClientDataPrepareClientChanges> UE::Online::FLobbyClientData::PrepareClientChanges(FLobbyClientDataPrepareClientChanges::Params && Params) const
```

AST · строки 291–492

```
293 Объявляет — FPreparedClientChanges NewPreparedClientChanges;
294 Объявляет — FLobbyClientDataPrepareClientChanges::Result PrepareResult;
297 Вызывает ResetPreparedChanges()
300 Объявляет — FSchemaId LobbySchemaId = InternalPublicData->SchemaId;
302 Записывает в NewPreparedClientChanges.LocalAccountId значение Params.LocalAccountId
307 Объявляет — bool bLobbyDataChanged = false;
310 Если (Params.ClientChanges.LocalName && InternalPublicData->LocalName != *Params.ClientChanges.LocalName)
312   Если (InternalPublicData->LocalName != FName())
314     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Local name chage failed - local name cannot be changed once set: Lobby[%ls], CurrentName[%ls], NewName[%ls]", *ToLogString(InternalPublicData->LobbyId), *InternalPublicData->LocalName.ToString().ToLower(), *Params.ClientChanges.LocalName->ToString().ToLower())
316     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
319   Записывает в NewPreparedClientChanges.LocalName значение *Params.ClientChanges.LocalName
323 Если (Params.ClientChanges.JoinPolicy && InternalPublicData->JoinPolicy != Params.ClientChanges.JoinPolicy)
325   Записывает в bLobbyDataChanged значение true
326   Записывает в NewPreparedClientChanges.JoinPolicy значение *Params.ClientChanges.JoinPolicy
327   Записывает в PrepareResult.ServiceChanges.JoinPolicy значение *Params.ClientChanges.JoinPolicy
331 Если (Params.ClientChanges.OwnerAccountId && InternalPublicData->OwnerAccountId != Params.ClientChanges.OwnerAccountId)
333   Если (!MemberDataStorage.Contains(*Params.ClientChanges.OwnerAccountId))
335     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Lobby owner chage failed - new owner is not in lobby: Lobby[%ls], NewOwner[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(*Params.ClientChanges.OwnerAccountId))
337     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
340   Записывает в bLobbyDataChanged значение true
341   Записывает в NewPreparedClientChanges.OwnerAccountId значение *Params.ClientChanges.OwnerAccountId
342   Записывает в PrepareResult.ServiceChanges.OwnerAccountId значение *Params.ClientChanges.OwnerAccountId
346 Если (Params.ClientChanges.KickedTargetMember)
348   Если (!MemberDataStorage.Contains(*Params.ClientChanges.KickedTargetMember))
350     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Kick target member failed - target is not in the lobby: Lobby[%ls], KickedTargetMember[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(*Params.ClientChanges.KickedTargetMember))
352     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
355   Записывает в bLobbyDataChanged значение true
356   Записывает в NewPreparedClientChanges.KickedTargetMember значение *Params.ClientChanges.KickedTargetMember
357   Записывает в PrepareResult.ServiceChanges.KickedTargetMember значение *Params.ClientChanges.KickedTargetMember
361 Если (Params.ClientChanges.LobbySchema || Params.ClientChanges.Attributes)
363   Записывает в bLobbyDataChanged значение true
366   Объявляет — FSchemaCategoryInstancePrepareClientChanges::Params PrepareClientChangesParams;
367   Если (Params.ClientChanges.LobbySchema)
369     Записывает в PrepareClientChangesParams.ClientChanges.SchemaId значение *Params.ClientChanges.LobbySchema
372     Записывает в LobbySchemaId значение *Params.ClientChanges.LobbySchema
374   Если (Params.ClientChanges.Attributes)
376     Записывает в PrepareClientChangesParams.ClientChanges.UpdatedAttributes значение MoveTemp(Params.ClientChanges.Attributes->UpdatedAttributes)
377     Записывает в PrepareClientChangesParams.ClientChanges.RemovedAttributes значение MoveTemp(Params.ClientChanges.Attributes->RemovedAttributes)
380   Объявляет — TOnlineResult<FSchemaCategoryInstancePrepareClientChanges> PrepareClientChangesResult = InternalPublicData->SchemaData.PrepareClientChanges(MoveTemp(PrepareClientChangesParams));
382   Если (PrepareClientChangesResult.IsError())
384     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Failed to prepare lobby attribute changes: Lobby[%ls], Result[%ls]", *ToLogString(InternalPublicData->LobbyId), *PrepareClientChangesResult.GetErrorValue().GetLogString())
386     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(MoveTemp(PrepareClientChangesResult.GetErrorValue()))
390   Записывает в PrepareResult.ServiceChanges.UpdatedAttributes значение MoveTemp(PrepareClientChangesResult.GetOkValue().ServiceChanges.UpdatedAttributes)
391   Записывает в PrepareResult.ServiceChanges.RemovedAttributes значение MoveTemp(PrepareClientChangesResult.GetOkValue().ServiceChanges.RemovedAttributes)
393   Записывает в NewPreparedClientChanges.bLobbyAttributesChanged значение true
396 Если (bLobbyDataChanged)
399   Если (Params.LocalAccountId != InternalPublicData->OwnerAccountId)
401     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Failed to prepare lobby changes. LocalAccountId is not the lobby owner: Lobby[%ls], LocalAccountId[%ls], OwnerAccountId[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LocalAccountId), *ToLogString(InternalPublicData->OwnerAccountId))
403     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
407   Если (Params.ClientChanges.LocalUserLeaveReason)
409     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Failed to prepare lobby changes. Unable to modify the lobby while leaving: Lobby[%ls], LocalAccountId[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LocalAccountId))
411     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
419 Если (Params.ClientChanges.MemberAttributes && Params.ClientChanges.LocalUserLeaveReason)
421   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Failed to prepare lobby member changes. Member cannot be updated and removed: Lobby[%ls], LocalAccountId[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LocalAccountId))
423   Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
427 Если (Params.ClientChanges.MemberAttributes)
429   Объявляет — FLobbyMemberInternal* PreparingMemberData = nullptr;
432   Если (const TSharedRef<FLobbyMemberInternal>* MemberData = MemberDataStorage.Find(Params.LocalAccountId))
434     Записывает в NewPreparedClientChanges.UpdatedLocalMember значение *MemberData
435     Записывает в PreparingMemberData значение &MemberData->Get()
439     Если (!LocalMembers.Contains(Params.LocalAccountId))
441       Записывает в NewPreparedClientChanges.JoiningLocalMember значение *MemberData
444   Иначе
447     Объявляет — TSharedRef<FLobbyMemberInternal> NewMemberData = MakeShared<FLobbyMemberInternal>(SchemaRegistry, LobbySchemaId);
448     Записывает в NewMemberData->AccountId значение Params.LocalAccountId
449     Записывает в NewPreparedClientChanges.JoiningLocalMember значение NewMemberData
450     Записывает в PreparingMemberData значение &NewMemberData.Get()
454   Объявляет — FSchemaCategoryInstancePrepareClientChanges::Params PrepareClientChangesParams;
455   Если (LobbySchemaId != InternalPublicData->SchemaId)
457     Записывает в PrepareClientChangesParams.ClientChanges.SchemaId значение LobbySchemaId
459   Записывает в PrepareClientChangesParams.ClientChanges.UpdatedAttributes значение MoveTemp(Params.ClientChanges.MemberAttributes->UpdatedAttributes)
460   Записывает в PrepareClientChangesParams.ClientChanges.RemovedAttributes значение MoveTemp(Params.ClientChanges.MemberAttributes->RemovedAttributes)
462   Объявляет — TOnlineResult<FSchemaCategoryInstancePrepareClientChanges> PrepareClientChangesResult = PreparingMemberData->SchemaData.PrepareClientChanges(MoveTemp(PrepareClientChangesParams));
464   Если (PrepareClientChangesResult.IsError())
466     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Failed to prepare lobby member attribute changes: Lobby[%ls], LocalMember[%ls], Result[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LocalAccountId), *PrepareClientChangesResult.GetErrorValue().GetLogString())
468     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(MoveTemp(PrepareClientChangesResult.GetErrorValue()))
472   Записывает в PrepareResult.ServiceChanges.UpdatedMemberAttributes значение MoveTemp(PrepareClientChangesResult.GetOkValue().ServiceChanges.UpdatedAttributes)
473   Записывает в PrepareResult.ServiceChanges.RemovedMemberAttributes значение MoveTemp(PrepareClientChangesResult.GetOkValue().ServiceChanges.RemovedAttributes)
477 Если (Params.ClientChanges.LocalUserLeaveReason)
479   Если (!MemberDataStorage.Contains(Params.LocalAccountId))
481     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::PrepareClientChanges] Local user leave faild - user is not in the lobby: Lobby[%ls], LocalAccountId[%ls]", *ToLogString(InternalPublicData->LobbyId), *ToLogString(Params.LocalAccountId))
483     Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(Errors::InvalidParams())
486   Записывает в NewPreparedClientChanges.LocalUserLeaveReason значение *Params.ClientChanges.LocalUserLeaveReason
490 Записывает в PreparedClientChanges значение NewPreparedClientChanges
491 Возвращает TOnlineResult<FLobbyClientDataPrepareClientChanges>(MoveTemp(PrepareResult))
```

<a id="sym-545270"></a>

## UE::Online::FLobbyClientData::CommitClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 494 · function

```
FLobbyClientDataCommitClientChanges::Result UE::Online::FLobbyClientData::CommitClientChanges(FLobbyClientDataCommitClientChanges::Params && Params)
```

AST · строки 494–681

```
496 Объявляет — FLobbyClientDataCommitClientChanges::Result CommitResult;
497 Объявляет — bool bDispatchNotifications = Params.LobbyEvents != nullptr && !LocalMembers.IsEmpty();
499 Если (!PreparedClientChanges)
501   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FLobbyClientData::CommitClientChanges] Commit failed, no pending changes found: Lobby[%ls]", *ToLogString(InternalPublicData->LobbyId))
503   Возвращает CommitResult
509 Если (PreparedClientChanges->LocalName)
511   Записывает в InternalPublicData->LocalName значение *PreparedClientChanges->LocalName
515 Если (PreparedClientChanges->JoinPolicy)
517   Записывает в InternalPublicData->JoinPolicy значение *PreparedClientChanges->JoinPolicy
521 Если (PreparedClientChanges->OwnerAccountId)
523   Записывает в InternalPublicData->OwnerAccountId значение *PreparedClientChanges->OwnerAccountId
525   Если (bDispatchNotifications)
527     Объявляет — TSharedRef<FLobbyMemberInternal> MemberData = MemberDataStorage.FindChecked(InternalPublicData->OwnerAccountId);
528     Вызывает Params.LobbyEvents->OnLobbyLeaderChanged.Broadcast({ InternalPublicData, MemberData })
533 Если (PreparedClientChanges->KickedTargetMember)
535   Объявляет — TSharedRef<FLobbyMemberInternal> MemberData = MemberDataStorage.FindChecked(*PreparedClientChanges->KickedTargetMember);
536   Вызывает RemoveMember(MemberData)
538   Если (bDispatchNotifications)
540     Вызывает Params.LobbyEvents->OnLobbyMemberLeft.Broadcast({ InternalPublicData, MemberData, ELobbyMemberLeaveReason::Kicked })
545 Если (PreparedClientChanges->bLobbyAttributesChanged)
547   Объявляет — FSchemaCategoryInstanceCommitClientChanges::Result CommitLobbyServiceSnapshotResult = InternalPublicData->SchemaData.CommitClientChanges();
548   Объявляет — FSchemaServiceClientChanges& LobbyServiceClientChanges = CommitLobbyServiceSnapshotResult.ClientChanges;
552   Если (LobbyServiceClientChanges.SchemaId)
554     Объявляет — FLobbySchemaChanged LobbySchemaChanged = { InternalPublicData, InternalPublicData->SchemaId, *LobbyServiceClientChanges.SchemaId };
555     Записывает в InternalPublicData->SchemaId значение *LobbyServiceClientChanges.SchemaId
556     Если (bDispatchNotifications)
558       Вызывает Params.LobbyEvents->OnLobbySchemaChanged.Broadcast(LobbySchemaChanged)
562   Объявляет — const bool bAnyLobbyAttributesChanged = !LobbyServiceClientChanges.AddedAttributes.IsEmpty() || !LobbyServiceClientChanges.ChangedAttributes.IsEmpty() || !LobbyServiceClientChanges.RemovedAttributes.IsEmpty();
568   Если (bDispatchNotifications && bAnyLobbyAttributesChanged)
570     Вызывает Params.LobbyEvents->OnLobbyAttributesChanged.Broadcast({ InternalPublicData, MoveTemp(LobbyServiceClientChanges.AddedAttributes), MoveTemp(LobbyServiceClientChanges.ChangedAttributes), MoveTemp(LobbyServiceClientChanges.RemovedAttributes) })
580 Если (PreparedClientChanges->UpdatedLocalMember)
582   Объявляет — TSharedRef<FLobbyMemberInternal> UpdatedMember = PreparedClientChanges->UpdatedLocalMember.ToSharedRef();
585   Объявляет — FSchemaCategoryInstanceCommitClientChanges::Result CommitLobbyMemberServiceSnapshotResult = UpdatedMember->SchemaData.CommitClientChanges();
586   Объявляет — FSchemaServiceClientChanges& LobbyMemberServiceClientChanges = CommitLobbyMemberServiceSnapshotResult.ClientChanges;
588   Объявляет — const bool bAnyLobbyMemberAttributesChanged = !LobbyMemberServiceClientChanges.AddedAttributes.IsEmpty() || !LobbyMemberServiceClientChanges.ChangedAttributes.IsEmpty() || !LobbyMemberServiceClientChanges.RemovedAttributes.IsEmpty();
594   Если (bDispatchNotifications && bAnyLobbyMemberAttributesChanged)
596     Вызывает Params.LobbyEvents->OnLobbyMemberAttributesChanged.Broadcast({ InternalPublicData, UpdatedMember, MoveTemp(LobbyMemberServiceClientChanges.AddedAttributes), MoveTemp(LobbyMemberServiceClientChanges.ChangedAttributes), MoveTemp(LobbyMemberServiceClientChanges.RemovedAttributes) })
608 Если (PreparedClientChanges->JoiningLocalMember)
611   Если (LocalMembers.IsEmpty())
613     Записывает в bDispatchNotifications значение Params.LobbyEvents != nullptr
614     Если (bDispatchNotifications)
617       Вызывает Params.LobbyEvents->OnLobbyJoined.Broadcast({ InternalPublicData })
620       Перебор — for (TPair<FAccountId, TSharedRef<FLobbyMemberInternal>>& MemberPair : MemberDataStorage)
622         Вызывает Params.LobbyEvents->OnLobbyMemberJoined.Broadcast({ InternalPublicData, MemberPair.Value })
627   Объявляет — TSharedRef<FLobbyMemberInternal> JoinedMember = PreparedClientChanges->JoiningLocalMember.ToSharedRef();
629   Записывает в JoinedMember->bIsLocalMember значение true
634   Объявляет — const bool bWasAlreadyJoined = MemberDataStorage.Contains(JoinedMember->AccountId);
637   Вызывает AddMember(JoinedMember)
640   Вызывает JoinedMember->SchemaData.CommitClientChanges()
643   Если (bDispatchNotifications && !bWasAlreadyJoined)
645     Вызывает Params.LobbyEvents->OnLobbyMemberJoined.Broadcast({ InternalPublicData, JoinedMember })
650 Если (PreparedClientChanges->LocalUserLeaveReason)
652   Объявляет — TSharedRef<FLobbyMemberInternal> LeavingMember = MemberDataStorage.FindChecked(PreparedClientChanges->LocalAccountId);
653   Вызывает RemoveMember(LeavingMember)
654   Вызывает CommitResult.LeavingLocalMembers.Add(PreparedClientChanges->LocalAccountId)
656   Если (bDispatchNotifications)
658     Вызывает Params.LobbyEvents->OnLobbyMemberLeft.Broadcast({ InternalPublicData, LeavingMember, *PreparedClientChanges->LocalUserLeaveReason })
660     Если (LocalMembers.IsEmpty())
663       Объявляет — TArray<TSharedRef<FLobbyMemberInternal>> LeavingRemoteMembers;
664       Вызывает MemberDataStorage.GenerateValueArray(LeavingRemoteMembers)
666       Перебор — for (TSharedRef<FLobbyMemberInternal>& LeavingRemoteMember : LeavingRemoteMembers)
668         Вызывает RemoveMember(LeavingMember)
669         Вызывает Params.LobbyEvents->OnLobbyMemberLeft.Broadcast(FLobbyMemberLeft{ InternalPublicData, LeavingRemoteMember, ELobbyMemberLeaveReason::Left })
673       Вызывает Params.LobbyEvents->OnLobbyLeft.Broadcast({ InternalPublicData })
679 Вызывает ResetPreparedChanges()
680 Возвращает CommitResult
```

<a id="sym-545271"></a>

## UE::Online::FLobbyClientData::ResetPreparedChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 683 · function

```
void UE::Online::FLobbyClientData::ResetPreparedChanges() const
```

AST · строки 683–687

```
685 Вызывает PreparedServiceChanges.Reset()
686 Вызывает PreparedClientChanges.Reset()
```

<a id="sym-545272"></a>

## UE::Online::FLobbyClientData::AddMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 689 · function

```
void UE::Online::FLobbyClientData::AddMember(const TSharedRef<FLobbyMemberInternal> & Member)
```

AST · строки 689–698

```
691 Вызывает MemberDataStorage.Add(Member->AccountId, Member)
692 Вызывает InternalPublicData->Members.Add(Member->AccountId, Member)
694 Если (Member->bIsLocalMember)
696   Вызывает LocalMembers.Add(Member->AccountId)
```

<a id="sym-545273"></a>

## UE::Online::FLobbyClientData::RemoveMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/LobbiesCommonTypes.cpp, строка 700 · function

```
void UE::Online::FLobbyClientData::RemoveMember(const TSharedRef<FLobbyMemberInternal> & Member)
```

AST · строки 700–709

```
702 Вызывает MemberDataStorage.Remove(Member->AccountId)
703 Вызывает InternalPublicData->Members.Remove(Member->AccountId)
705 Если (Member->bIsLocalMember)
707   Вызывает LocalMembers.Remove(Member->AccountId)
```

<a id="sym-545274"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 16 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSchemaVariant & Data)
```

AST · строки 16–27

```
18 Операция — Packet << (uint8)Data.VariantType
20 Выбор ветви — switch (Data.VariantType)
22   Ветка ESchemaAttributeType::Bool
22     Операция — Packet << Data.GetBoolean()
22     Выходит из ближайшего цикла или switch — break;
23   Ветка ESchemaAttributeType::Double
23     Операция — Packet << Data.GetDouble()
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ESchemaAttributeType::Int64
24     Операция — Packet << (int32)Data.GetInt64()
24     Выходит из ближайшего цикла или switch — break;
25   Ветка ESchemaAttributeType::String
25     Операция — Packet << Data.GetString()
25     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-545275"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 29 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FCustomSessionSetting & CustomSessionSetting)
```

AST · строки 29–34

```
31 Вызывает SerializeToBuffer(Packet, CustomSessionSetting.Data)
32 Операция — Packet << CustomSessionSetting.ID
33 Операция — Packet << (uint8)CustomSessionSetting.Visibility
```

<a id="sym-545276"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 36 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FCustomSessionSettingsMap & CustomSessionSettingsMap)
```

AST · строки 36–61

```
39 Объявляет — int32 NumAdvertisedProperties = 0;
40 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : CustomSessionSettingsMap)
42   Объявляет — const FCustomSessionSetting& Setting = Entry.Value;
43   Если (Setting.Visibility == ESchemaAttributeVisibility::Public)
45     Операция — NumAdvertisedProperties++
50 Операция — Packet << NumAdvertisedProperties
52 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : CustomSessionSettingsMap)
54   Объявляет — const FCustomSessionSetting& Setting = Entry.Value;
55   Если (Setting.Visibility == ESchemaAttributeVisibility::Public)
57     Операция — Packet << Entry.Key
58     Вызывает SerializeToBuffer(Packet, Setting)
```

<a id="sym-545277"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 63 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionInfo & SessionInfo)
```

AST · строки 63–71

```
65 Операция — Packet << SessionInfo.bAllowSanctionedPlayers
66 Операция — Packet << SessionInfo.bAntiCheatProtected
67 Операция — Packet << SessionInfo.bIsDedicatedServerSession
68 Операция — Packet << SessionInfo.bIsLANSession
69 Операция — Packet << SessionInfo.SessionIdOverride
```

<a id="sym-545278"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 73 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionSettings & SessionSettings)
```

AST · строки 73–80

```
75 Операция — Packet << SessionSettings.bAllowNewMembers
76 Вызывает SerializeToBuffer(Packet, SessionSettings.CustomSettings)
77 Операция — Packet << (uint8)SessionSettings.JoinPolicy
78 Операция — Packet << SessionSettings.NumMaxConnections
79 Операция — Packet << SessionSettings.SchemaName
```

<a id="sym-545279"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 82 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionCommon & Session)
```

AST · строки 82–88

```
85 Вызывает SerializeToBuffer(Packet, Session.SessionInfo)
86 Вызывает SerializeToBuffer(Packet, Session.SessionSettings)
```

<a id="sym-545280"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 92 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSchemaVariant & Data)
```

AST · строки 92–129

```
94 Объявляет — uint8 VariantType = 0;
95 Операция — Packet >> VariantType
96 Записывает в Data.VariantType значение (ESchemaAttributeType)VariantType
98 Выбор ветви — switch (Data.VariantType)
100   Ветка ESchemaAttributeType::Bool
102     Объявляет — uint8 Read;
103     Операция — Packet >> Read
104     Вызывает Data.Set(!!Read)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка ESchemaAttributeType::Double
109     Объявляет — double Read = 0.0;
110     Операция — Packet >> Read
111     Вызывает Data.Set(Read)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ESchemaAttributeType::Int64
116     Объявляет — int32 Read = 0;
117     Операция — Packet >> Read
118     Вызывает Data.Set((int64)Read)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка ESchemaAttributeType::String
123     Объявляет — FString Read;
124     Операция — Packet >> Read
125     Вызывает Data.Set(Read)
126     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-545281"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 131 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FCustomSessionSetting & CustomSessionSetting)
```

AST · строки 131–138

```
133 Вызывает SerializeFromBuffer(Packet, CustomSessionSetting.Data)
134 Операция — Packet >> CustomSessionSetting.ID
135 Объявляет — uint8 VisibilityNum = 0;
136 Операция — Packet >> VisibilityNum
137 Записывает в CustomSessionSetting.Visibility значение (ESchemaAttributeVisibility)VisibilityNum
```

<a id="sym-545282"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 140 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FCustomSessionSettingsMap & CustomSessionSettingsMap)
```

AST · строки 140–155

```
142 Объявляет — int32 NumEntries = 0;
143 Операция — Packet >> NumEntries
145 Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
147   Объявляет — FSchemaAttributeId Key;
148   Операция — Packet >> Key
150   Объявляет — FCustomSessionSetting Value;
151   Вызывает SerializeFromBuffer(Packet, Value)
153   Вызывает CustomSessionSettingsMap.Emplace(Key, Value)
```

<a id="sym-545283"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 157 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionInfo & SessionInfo)
```

AST · строки 157–166

```
159 Операция — Packet >> SessionInfo.bAllowSanctionedPlayers
160 Операция — Packet >> SessionInfo.bAntiCheatProtected
161 Операция — Packet >> SessionInfo.bIsDedicatedServerSession
162 Операция — Packet >> SessionInfo.bIsLANSession
163 Операция — Packet >> SessionInfo.SessionIdOverride
```

<a id="sym-545284"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 168 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionSettings & SessionSettings)
```

AST · строки 168–180

```
170 Операция — Packet >> SessionSettings.bAllowNewMembers
172 Вызывает SerializeFromBuffer(Packet, SessionSettings.CustomSettings)
174 Объявляет — uint8 Read = 0;
175 Операция — Packet >> Read
176 Записывает в SessionSettings.JoinPolicy значение (ESessionJoinPolicy)Read
178 Операция — Packet >> SessionSettings.NumMaxConnections
179 Операция — Packet >> SessionSettings.SchemaName
```

<a id="sym-545285"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/NboSerializerCommonSvc.cpp, строка 182 · function

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionCommon & Session)
```

AST · строки 182–188

```
185 Вызывает SerializeFromBuffer(Packet, Session.SessionInfo)
186 Вызывает SerializeFromBuffer(Packet, Session.SessionSettings)
```

<a id="sym-545286"></a>

## UE::Online::FOnlineAsyncOpCache::GetSharedThis

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 9 · function

```
TSharedRef<FOnlineAsyncOpCache> UE::Online::FOnlineAsyncOpCache::GetSharedThis()
```

AST · строки 9–12

```
11 Возвращает TSharedRef<FOnlineAsyncOpCache>(Services.AsShared(), this)
```

<a id="sym-545287"></a>

## UE::Online::FOnlineAsyncOpCache::ClearAllCallbacks

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 14 · function

```
void UE::Online::FOnlineAsyncOpCache::ClearAllCallbacks()
```

AST · строки 14–27

```
16 Перебор — for (const TUniquePtr<IWrappedOperation>& WrappedOp : IndependentOperations)
18   Вызывает WrappedOp->ClearCallback()
21 Перебор — for (const TPair<FAccountId, TMap<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>>& UserOperationPair : UserOperations)
23   Вызывает ClearCallbacks(UserOperationPair.Value)
26 Вызывает ClearCallbacks(Operations)
```

<a id="sym-545288"></a>

## UE::Online::FOnlineAsyncOpCache::CancelAll

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 29 · function

```
void UE::Online::FOnlineAsyncOpCache::CancelAll()
```

AST · строки 29–44

```
32 Объявляет — TArray<TUniquePtr<IWrappedOperation>> TempIndependentOperations = MoveTemp(IndependentOperations);
33 Перебор — for (const TUniquePtr<IWrappedOperation>& WrappedOp : TempIndependentOperations)
35   Вызывает WrappedOp->Cancel()
38 Перебор — for (const TPair<FAccountId, TMap<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>>& UserOperationPair : UserOperations)
40   Вызывает CancelOperations(UserOperationPair.Value)
43 Вызывает CancelOperations(Operations)
```

<a id="sym-545289"></a>

## UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 46 · function

```
bool UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperation() const
```

AST · строки 46–65

```
48 Перебор — for (const TUniquePtr<IWrappedOperation>& WrappedOp : IndependentOperations)
50   Если (WrappedOp->GetAsyncOpState() < EAsyncOpState::Complete)
52     Возвращает true
56 Перебор — for (const TPair<FAccountId, TMap<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>>& UserOperationPair : UserOperations)
58   Если (HasAnyRunningOperationIn(UserOperationPair.Value))
60     Возвращает true
64 Возвращает HasAnyRunningOperationIn(Operations)
```

<a id="sym-545290"></a>

## UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperationIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 67 · function

```
bool UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperationIn(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations) const
```

AST · строки 67–79

```
69 Перебор — for (const TPair<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>& OperationPair : InOperations)
71   Объявляет — const TUniquePtr<IWrappedOperation>& WrappedOp = OperationPair.Value;
72   Если (WrappedOp->GetAsyncOpState() < EAsyncOpState::Complete)
74     Возвращает true
78 Возвращает false
```

<a id="sym-545291"></a>

## UE::Online::FOnlineAsyncOpCache::ClearCallbacks

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 81 · function

```
void UE::Online::FOnlineAsyncOpCache::ClearCallbacks(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations)
```

AST · строки 81–88

```
83 Перебор — for (const TPair<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>& OperationPair : InOperations)
85   Объявляет — const TUniquePtr<IWrappedOperation>& WrappedOp = OperationPair.Value;
86   Вызывает WrappedOp->ClearCallback()
```

<a id="sym-545292"></a>

## UE::Online::FOnlineAsyncOpCache::CancelOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineAsyncOpCache.cpp, строка 90 · function

```
void UE::Online::FOnlineAsyncOpCache::CancelOperations(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations)
```

AST · строки 90–109

```
92 Объявляет — bool bAllCanceled = false;
93 Цикл с условием — while (!bAllCanceled)
95   Записывает в bAllCanceled значение true
97   Перебор — for (const TPair<FWrappedOperationKey, TUniquePtr<IWrappedOperation>>& OperationPair : InOperations)
99     Объявляет — const TUniquePtr<IWrappedOperation>& WrappedOp = OperationPair.Value;
100     Если (WrappedOp->GetAsyncOpState() < EAsyncOpState::Complete)
102       Вызывает WrappedOp->Cancel()
103       Записывает в bAllCanceled значение false
105       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-545293"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOnlineServicesConfig,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-545294"></a>

## __anondab2d92d0111::SkipWhitespace

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 16 · function

```
void __anondab2d92d0111::SkipWhitespace(const TCHAR * & Str)
```

AST · строки 16–22

```
18 Цикл с условием — while (FChar::IsWhitespace(*Str))
20   Операция — Str++
```

<a id="sym-545295"></a>

## __anondab2d92d0111::ParseField

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 24 · function

```
const TCHAR * __anondab2d92d0111::ParseField(const TCHAR * InStr,TMap<FString,FString> & OutMap)
```

AST · строки 24–111

```
26 Объявляет — const TCHAR* Start = InStr;
27 Объявляет — const TCHAR* Str = FAsciiSet::FindFirstOrEnd(Start, Equals);
28 Если (*Str)
30   Объявляет — int32 Len = UE_PTRDIFF_TO_INT32(Str - Start);
31   Объявляет — FString FieldName = FString::ConstructFromPtrSize(Start, Len);
33   Операция — Str++
34   Записывает в Start значение Str
36   Если (*Str == TCHAR('\"'))
38     Операция — Start++
39     Тело цикла — do
39       Операция — Str++
39     Условие продолжения — (*Str && *Str != TCHAR('\"'))
40     Если (*Str != TCHAR('\"'))
42       Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched quoted string: %ls", InStr)
43       Возвращает nullptr
46     Записывает в Len значение UE_PTRDIFF_TO_INT32(Str - Start)
47     Объявляет — FString FieldValue= FString::ConstructFromPtrSize(Start, Len);
49     Вызывает OutMap.Emplace(MoveTemp(FieldName), MoveTemp(FieldValue))
50     Операция — Str++
53   Иначе
53     Если (*Str == TCHAR('('))
55       Объявляет — int SubCount = 0;
56       Операция — Str++
57       Цикл с условием — while (*Str && (SubCount > 0 || *Str != TCHAR(')')))
59         Вызывает SkipWhitespace(Str)
60         Если (*Str == TCHAR('\"'))
62           Тело цикла — do
62             Операция — Str++
62           Условие продолжения — (*Str && *Str != TCHAR('\"'))
63           Если (*Str != TCHAR('\"'))
65             Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched quoted string: %ls", InStr)
66             Возвращает nullptr
69         Иначе
69           Если (*Str == TCHAR('('))
71             Операция — SubCount++
73           Иначе
73             Если (*Str == TCHAR(')'))
75               Операция — SubCount--
76               Если (SubCount < 0)
78                 Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Too many closing parenthesis in: %ls", InStr)
79                 Возвращает nullptr
82         Операция — Str++
84       Операция — Str++
86       Записывает в Len значение UE_PTRDIFF_TO_INT32(Str - Start)
87       Объявляет — FString FieldValue = FString::ConstructFromPtrSize(Start, Len);
89       Вызывает OutMap.Emplace(MoveTemp(FieldName), MoveTemp(FieldValue))
92     Иначе
94       Записывает в Str значение FAsciiSet::Skip(Str, StringChars)
96       Записывает в Len значение UE_PTRDIFF_TO_INT32(Str - Start)
97       Объявляет — FString FieldValue = FString::ConstructFromPtrSize(Start, Len);
99       Вызывает OutMap.Emplace(MoveTemp(FieldName), MoveTemp(FieldValue))
103   Если (*Str == TCHAR(','))
105     Операция — Str++
107   Вызывает SkipWhitespace(Str)
110 Возвращает Str
```

<a id="sym-545296"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateStruct

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 116 · function

```
IOnlineConfigStructPtr UE::Online::FOnlineConfigStructGConfig::CreateStruct(const FString & InConfigValue)
```

AST · строки 116–121

```
118 Объявляет — IOnlineConfigStructPtr Result;
119 Вызывает ParseStruct(GetData(InConfigValue), Result)
120 Возвращает Result
```

<a id="sym-545297"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateStructArray

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 123 · function

```
TArray<IOnlineConfigStructPtr> UE::Online::FOnlineConfigStructGConfig::CreateStructArray(const FString & InConfigValue)
```

AST · строки 123–152

```
125 Объявляет — TArray<IOnlineConfigStructPtr> Result;
127 Если (!InConfigValue.IsEmpty())
129   Объявляет — const TCHAR* Str = GetData(InConfigValue);
131   Если (*Str == TCHAR('('))
133     Операция — Str++
135     Цикл с условием — while (Str && *Str == TCHAR('('))
137       Объявляет — IOnlineConfigStructPtr StructPtr;
138       Записывает в Str значение ParseStruct(Str, StructPtr)
139       Если (StructPtr)
141         Вызывает Result.Emplace(MoveTemp(StructPtr))
144     Если (Str && *Str != TCHAR(')'))
146       Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched opening parenthesis: %ls", Str)
151 Возвращает Result
```

<a id="sym-545298"></a>

## UE::Online::FOnlineConfigStructGConfig::ParseStruct

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 154 · function

```
const TCHAR * UE::Online::FOnlineConfigStructGConfig::ParseStruct(const TCHAR * InStr,IOnlineConfigStructPtr & OutPtr)
```

AST · строки 154–191

```
156 Объявляет — const TCHAR* Str = InStr;
157 Если (*Str && *Str == TCHAR('('))
159   Операция — Str++
160   Объявляет — FOnlineConfigStructGConfig Struct { FPrivateToken{} };
161   Цикл с условием — while (*Str && *Str != TCHAR(')'))
163     Записывает в Str значение ParseField(Str, Struct.StructMembers)
164     Если (!Str)
166       Возвращает nullptr
169   Если (*Str != TCHAR(')'))
171     Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched opening parenthesis: %ls", Str)
172     Возвращает nullptr
174   Операция — Str++
176   Если (*Str == TCHAR(','))
178     Операция — Str++
180   Вызывает SkipWhitespace(Str)
182   Записывает в OutPtr значение MakeShared<FOnlineConfigStructGConfig>(MoveTemp(Struct))
184 Иначе
186   Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Failed to parse struct: %ls", Str)
187   Возвращает nullptr
190 Возвращает Str
```

<a id="sym-545299"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateValueArray

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 193 · function

```
TArray<FString> UE::Online::FOnlineConfigStructGConfig::CreateValueArray(const FString & InConfigValue)
```

AST · строки 193–249

```
195 Объявляет — TArray<FString> Result;
197 Если (!InConfigValue.IsEmpty())
199   Объявляет — const TCHAR* Str = GetData(InConfigValue);
201   Если (*Str == TCHAR('('))
203     Операция — Str++
204     Цикл с условием — while (*Str && *Str != TCHAR(')'))
206       Объявляет — const TCHAR* Start = Str;
209       Если (*Str == TCHAR('\"'))
211         Операция — Start++
212         Тело цикла — do
212           Операция — Str++
212         Условие продолжения — (*Str && *Str != TCHAR('\"'))
213         Если (*Str != TCHAR('\"'))
215           Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched quoted string: %ls", Str)
216           Возвращает Result
219         Объявляет — const int32 Len = UE_PTRDIFF_TO_INT32(Str - Start);
220         Объявляет — FString FieldValue = FString::ConstructFromPtrSize(Start, Len);
221         Вызывает Result.Emplace(MoveTemp(FieldValue))
222         Операция — Str++
225       Иначе
227         Записывает в Str значение FAsciiSet::Skip(Str, StringChars)
229         Объявляет — const int32 Len = UE_PTRDIFF_TO_INT32(Str - Start);
230         Объявляет — FString FieldValue = FString::ConstructFromPtrSize(Start, Len);
231         Вызывает Result.Emplace(MoveTemp(FieldValue))
235       Если (*Str == TCHAR(','))
237         Операция — Str++
239       Вызывает SkipWhitespace(Str)
241     Если (*Str != TCHAR(')'))
243       Вызывает UE_LOGF(LogOnlineServicesConfig, Warning, "Unmatched opening parenthesis: %ls", Str)
248 Возвращает Result
```

<a id="sym-545300"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 251 · function

```
bool UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,FString & Value)
```

AST · строки 251–259

```
253 Если (const FString* Found = StructMembers.Find(Key))
255   Записывает в Value значение *Found
256   Возвращает true
258 Возвращает false
```

<a id="sym-545301"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 261 · function

```
int32 UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,TArray<FString> & Value)
```

AST · строки 261–269

```
263 Если (const FString* Found = StructMembers.Find(Key))
265   Записывает в Value значение CreateValueArray(*Found)
266   Возвращает Value.Num()
268 Возвращает 0
```

<a id="sym-545302"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 271 · function

```
bool UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

AST · строки 271–282

```
273 Если (const FString* Found = StructMembers.Find(Key))
275   Если (IOnlineConfigStructPtr ConfigStructPtr = CreateStruct(*Found))
277     Записывает в Value значение ConfigStructPtr
278     Возвращает true
281 Возвращает false
```

<a id="sym-545303"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 284 · function

```
int32 UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

AST · строки 284–292

```
286 Если (const FString* Found = StructMembers.Find(Key))
288   Записывает в Value значение CreateStructArray(*Found)
289   Возвращает Value.Num()
291 Возвращает 0
```

<a id="sym-545304"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 294 · function

```
bool UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,FString & Value)
```

Возвращает результат GConfig->GetValue с аргументами Section, Key, Value, ConfigFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает GConfig->GetValue(Section, Key, Value, ConfigFile)
```

<a id="sym-545305"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 299 · function

```
int32 UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value)
```

Возвращает результат GConfig->GetValue с аргументами Section, Key, Value, ConfigFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает GConfig->GetValue(Section, Key, Value, ConfigFile)
```

<a id="sym-545306"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 304 · function

```
bool UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

AST · строки 304–318

```
306 Объявляет — FString ConfigValue;
307 Если (GConfig->GetValue(Section, Key, ConfigValue, ConfigFile))
309   Если (IOnlineConfigStructPtr StructPtr = FOnlineConfigStructGConfig::CreateStruct(ConfigValue))
311     Записывает в Value значение MoveTemp(StructPtr)
312     Возвращает true
316 Записывает в Value значение nullptr
317 Возвращает false
```

<a id="sym-545307"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineConfig.cpp, строка 320 · function

```
int32 UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

AST · строки 320–336

```
322 Вызывает Value.Empty()
323 Объявляет — TArray<FString> ConfigValues;
324 Если (GConfig->GetValue(Section, Key, ConfigValues, ConfigFile))
326   Вызывает Value.Reserve(ConfigValues.Num())
327   Перебор — for (const FString& ConfigValue : ConfigValues)
329     Если (IOnlineConfigStructPtr StructPtr = FOnlineConfigStructGConfig::CreateStruct(ConfigValue))
331       Вызывает Value.Emplace(MoveTemp(StructPtr))
335 Возвращает Value.Num()
```

<a id="sym-545308"></a>

## UE::Online::FOnlineServicesCommon::FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 30 · function

```
UE::Online::FOnlineServicesCommon::FOnlineServicesCommon(const FString & InServiceConfigName,FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 30–40

```
31 Инициализирует — : OpCache(InServiceConfigName, *this) , InstanceIndex(NextInstanceIndex++) , InstanceName(InInstanceName) , InstanceConfigName(InInstanceConfigName) , ConfigProvider(MakeUnique<FOnlineConfigProviderGConfig>(GEngineIni)) , ServiceConfigName(InServiceConfigName) , SerialQueue(ParallelQueue) , bPreShutdownComplete(false)
39 Пустое тело функции.
```

<a id="sym-545309"></a>

## UE::Online::FOnlineServicesCommon::~FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 42 · function

```
UE::Online::FOnlineServicesCommon::~FOnlineServicesCommon()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-545310"></a>

## UE::Online::FOnlineServicesCommon::Init

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 46 · function

```
void UE::Online::FOnlineServicesCommon::Init()
```

AST · строки 46–59

```
48 Вызывает OpCache.SetLoadConfigFn( [this](FOperationConfig& OperationConfig, const TArray<FString>& SectionHierarchy) { return LoadConfig(OperationConfig, SectionHierarchy); })
54 Вызывает RegisterComponents()
55 Вызывает Initialize()
56 Вызывает PostInitialize()
58 Вызывает UE_LOGF(LogOnlineServices, Log, "%p %ls online services instance initialize", this, LexToString(GetServicesProvider()))
```

<a id="sym-545311"></a>

## UE::Online::FOnlineServicesCommon::Init::__anonc82856840102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 50 · function

```
UE::Online::FOnlineServicesCommon::Init::__anonc82856840102(FOperationConfig& OperationConfig, const TArray<FString>& SectionHierarchy)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Возвращает LoadConfig(OperationConfig, SectionHierarchy)
```

<a id="sym-545312"></a>

## UE::Online::FOnlineServicesCommon::Flush

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 61 · function

```
void UE::Online::FOnlineServicesCommon::Flush(EAsyncOpFlushReason FlushReason)
```

AST · строки 61–93

```
63 Вызывает UE_LOGF(LogOnlineServices, Log, "%p %ls online services instance flushing remain operations", this, LexToString(GetServicesProvider()))
65 Объявляет — FOnlineServicesCommonConfig Config;
66 Вызывает LoadConfig(Config)
68 Объявляет — float SecondsToSleep = Config.SecondsToSleepForOutstandingOperations;
69 Объявляет — double CurrentTime = FPlatformTime::Seconds();
70 Объявляет — double LastFlushTickTime = CurrentTime;
71 Объявляет — double BeginWaitTime = CurrentTime;
72 Объявляет — double TimeToWaitBeforeCanceling = Config.SecondsToFlushForOutstandingOperations;
74 Цикл с условием — while (OpCache.HasAnyRunningOperation() && (CurrentTime - BeginWaitTime) < TimeToWaitBeforeCanceling)
76   Вызывает FlushTick(CurrentTime - LastFlushTickTime)
77   Записывает в LastFlushTickTime значение CurrentTime
78   Вызывает FPlatformProcess::Sleep(SecondsToSleep)
79   Записывает в CurrentTime значение FPlatformTime::Seconds()
82 Если (OpCache.HasAnyRunningOperation())
84   Вызывает UE_LOGF(LogOnlineServices, Warning, "%p %ls online services flush timed out, cancelling all operations", this, LexToString(GetServicesProvider()))
86   Если (FlushReason == EAsyncOpFlushReason::Shutdown)
88     Вызывает OpCache.ClearAllCallbacks()
91   Вызывает OpCache.CancelAll()
```

<a id="sym-545313"></a>

## UE::Online::FOnlineServicesCommon::FlushTick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 95 · function

```
void UE::Online::FOnlineServicesCommon::FlushTick(float DeltaSeconds)
```

AST · строки 95–104

```
97 Вызывает Tick(DeltaSeconds)
100 Вызывает FTSTicker::GetCoreTicker().Tick(DeltaSeconds)
103 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
```

<a id="sym-545314"></a>

## UE::Online::FOnlineServicesCommon::Destroy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 106 · function

```
void UE::Online::FOnlineServicesCommon::Destroy()
```

AST · строки 106–118

```
108 Если (OpCache.HasAnyRunningOperation())
110   Вызывает Flush(EAsyncOpFlushReason::Shutdown)
113 Вызывает UE_LOGF(LogOnlineServices, Log, "%p %ls online services instance destroy", this, LexToString(GetServicesProvider()))
115 Вызывает PreShutdown()
117 Вызывает Shutdown()
```

<a id="sym-545315"></a>

## UE::Online::FOnlineServicesCommon::GetAchievementsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 120 · function

```
IAchievementsPtr UE::Online::FOnlineServicesCommon::GetAchievementsInterface()
```

AST · строки 120–123

```
122 Возвращает IAchievementsPtr(AsShared(), Get<IAchievements>())
```

<a id="sym-545316"></a>

## UE::Online::FOnlineServicesCommon::GetCommerceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 125 · function

```
ICommercePtr UE::Online::FOnlineServicesCommon::GetCommerceInterface()
```

AST · строки 125–128

```
127 Возвращает ICommercePtr(AsShared(), Get<ICommerce>())
```

<a id="sym-545317"></a>

## UE::Online::FOnlineServicesCommon::GetAuthInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 131 · function

```
IAuthPtr UE::Online::FOnlineServicesCommon::GetAuthInterface()
```

AST · строки 131–134

```
133 Возвращает IAuthPtr(AsShared(), Get<IAuth>())
```

<a id="sym-545318"></a>

## UE::Online::FOnlineServicesCommon::GetUserInfoInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 136 · function

```
IUserInfoPtr UE::Online::FOnlineServicesCommon::GetUserInfoInterface()
```

AST · строки 136–139

```
138 Возвращает IUserInfoPtr(AsShared(), Get<IUserInfo>())
```

<a id="sym-545319"></a>

## UE::Online::FOnlineServicesCommon::GetSocialInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 141 · function

```
ISocialPtr UE::Online::FOnlineServicesCommon::GetSocialInterface()
```

AST · строки 141–144

```
143 Возвращает ISocialPtr(AsShared(), Get<ISocial>())
```

<a id="sym-545320"></a>

## UE::Online::FOnlineServicesCommon::GetPresenceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 146 · function

```
IPresencePtr UE::Online::FOnlineServicesCommon::GetPresenceInterface()
```

AST · строки 146–149

```
148 Возвращает IPresencePtr(AsShared(), Get<IPresence>())
```

<a id="sym-545321"></a>

## UE::Online::FOnlineServicesCommon::GetExternalUIInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 151 · function

```
IExternalUIPtr UE::Online::FOnlineServicesCommon::GetExternalUIInterface()
```

AST · строки 151–154

```
153 Возвращает IExternalUIPtr(AsShared(), Get<IExternalUI>())
```

<a id="sym-545322"></a>

## UE::Online::FOnlineServicesCommon::GetLeaderboardsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 156 · function

```
ILeaderboardsPtr UE::Online::FOnlineServicesCommon::GetLeaderboardsInterface()
```

AST · строки 156–159

```
158 Возвращает ILeaderboardsPtr(AsShared(), Get<ILeaderboards>())
```

<a id="sym-545323"></a>

## UE::Online::FOnlineServicesCommon::GetLobbiesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 161 · function

```
ILobbiesPtr UE::Online::FOnlineServicesCommon::GetLobbiesInterface()
```

AST · строки 161–164

```
163 Возвращает ILobbiesPtr(AsShared(), Get<ILobbies>())
```

<a id="sym-545324"></a>

## UE::Online::FOnlineServicesCommon::GetSessionsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 166 · function

```
ISessionsPtr UE::Online::FOnlineServicesCommon::GetSessionsInterface()
```

AST · строки 166–169

```
168 Возвращает ISessionsPtr(AsShared(), Get<ISessions>())
```

<a id="sym-545325"></a>

## UE::Online::FOnlineServicesCommon::GetStatsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 171 · function

```
IStatsPtr UE::Online::FOnlineServicesCommon::GetStatsInterface()
```

AST · строки 171–174

```
173 Возвращает IStatsPtr(AsShared(), Get<IStats>())
```

<a id="sym-545326"></a>

## UE::Online::FOnlineServicesCommon::GetConnectivityInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 176 · function

```
IConnectivityPtr UE::Online::FOnlineServicesCommon::GetConnectivityInterface()
```

AST · строки 176–179

```
178 Возвращает IConnectivityPtr(AsShared(), Get<IConnectivity>())
```

<a id="sym-545327"></a>

## UE::Online::FOnlineServicesCommon::GetPrivilegesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 181 · function

```
IPrivilegesPtr UE::Online::FOnlineServicesCommon::GetPrivilegesInterface()
```

AST · строки 181–184

```
183 Возвращает IPrivilegesPtr(AsShared(), Get<IPrivileges>())
```

<a id="sym-545328"></a>

## UE::Online::FOnlineServicesCommon::GetTitleFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 186 · function

```
ITitleFilePtr UE::Online::FOnlineServicesCommon::GetTitleFileInterface()
```

AST · строки 186–189

```
188 Возвращает ITitleFilePtr(AsShared(), Get<ITitleFile>())
```

<a id="sym-545329"></a>

## UE::Online::FOnlineServicesCommon::GetUserFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 191 · function

```
IUserFilePtr UE::Online::FOnlineServicesCommon::GetUserFileInterface()
```

AST · строки 191–194

```
193 Возвращает IUserFilePtr(AsShared(), Get<IUserFile>())
```

<a id="sym-545330"></a>

## UE::Online::FOnlineServicesCommon::GetResolvedConnectString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 196 · function

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesCommon::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

AST · строки 196–199

```
198 Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::NotImplemented())
```

<a id="sym-545331"></a>

## UE::Online::FOnlineServicesCommon::GetInstanceName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 201 · function

```
FName UE::Online::FOnlineServicesCommon::GetInstanceName() const
```

AST · строки 201–204

```
203 Возвращает InstanceName
```

<a id="sym-545332"></a>

## UE::Online::FOnlineServicesCommon::GetInstanceConfigName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 206 · function

```
FName UE::Online::FOnlineServicesCommon::GetInstanceConfigName() const
```

AST · строки 206–209

```
208 Возвращает InstanceConfigName
```

<a id="sym-545333"></a>

## UE::Online::FOnlineServicesCommon::AssignBaseInterfaceSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 211 · function

```
void UE::Online::FOnlineServicesCommon::AssignBaseInterfaceSharedPtr(const FOnlineTypeName & TypeName,void * OutBaseInterfaceSP)
```

Передаёт управление Components.AssignBaseSharedPtr с аргументами TypeName, OutBaseInterfaceSP. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает Components.AssignBaseSharedPtr(TypeName, OutBaseInterfaceSP)
```

<a id="sym-545334"></a>

## UE::Online::FOnlineServicesCommon::RegisterComponents

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 216 · function

```
void UE::Online::FOnlineServicesCommon::RegisterComponents()
```

AST · строки 216–218

```
217 Пустое тело функции.
```

<a id="sym-545335"></a>

## UE::Online::FOnlineServicesCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 220 · function

```
void UE::Online::FOnlineServicesCommon::Initialize()
```

Передаёт управление Components.Visit с аргументами &IOnlineComponent::Initialize. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Components.Visit(&IOnlineComponent::Initialize)
```

<a id="sym-545336"></a>

## UE::Online::FOnlineServicesCommon::PostInitialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 225 · function

```
void UE::Online::FOnlineServicesCommon::PostInitialize()
```

AST · строки 225–230

```
227 Вызывает Components.Visit(&IOnlineComponent::PostInitialize)
229 Вызывает LoadCommonConfig()
```

<a id="sym-545337"></a>

## UE::Online::FOnlineServicesCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 232 · function

```
void UE::Online::FOnlineServicesCommon::UpdateConfig()
```

AST · строки 232–237

```
234 Вызывает Components.Visit(&IOnlineComponent::UpdateConfig)
236 Вызывает LoadCommonConfig()
```

<a id="sym-545338"></a>

## UE::Online::FOnlineServicesCommon::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 239 · function

```
bool UE::Online::FOnlineServicesCommon::Tick(float DeltaSeconds)
```

AST · строки 239–246

```
241 Вызывает Components.Visit(&IOnlineComponent::Tick, DeltaSeconds)
243 Вызывает ParallelQueue.Tick(DeltaSeconds)
245 Возвращает true
```

<a id="sym-545339"></a>

## UE::Online::FOnlineServicesCommon::PreShutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 248 · function

```
void UE::Online::FOnlineServicesCommon::PreShutdown()
```

AST · строки 248–253

```
250 Вызывает Components.Visit(&IOnlineComponent::PreShutdown)
252 Записывает в bPreShutdownComplete значение true
```

<a id="sym-545340"></a>

## UE::Online::FOnlineServicesCommon::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 255 · function

```
void UE::Online::FOnlineServicesCommon::Shutdown()
```

Передаёт управление Components.Visit с аргументами &IOnlineComponent::Shutdown. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает Components.Visit(&IOnlineComponent::Shutdown)
```

<a id="sym-545341"></a>

## UE::Online::FOnlineServicesCommon::GetParallelQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 260 · function

```
FOnlineAsyncOpQueueParallel & UE::Online::FOnlineServicesCommon::GetParallelQueue()
```

Границы Ctags · строки 260–263

```
262 Возвращает ParallelQueue
```

<a id="sym-545342"></a>

## UE::Online::FOnlineServicesCommon::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 265 · function

```
FOnlineAsyncOpQueue & UE::Online::FOnlineServicesCommon::GetSerialQueue()
```

Границы Ctags · строки 265–268

```
267 Возвращает SerialQueue
```

<a id="sym-545343"></a>

## UE::Online::FOnlineServicesCommon::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 270 · function

```
FOnlineAsyncOpQueue & UE::Online::FOnlineServicesCommon::GetSerialQueue(const FAccountId & AccountId)
```

Границы Ctags · строки 270–279

```
272 Объявляет — TUniquePtr<FOnlineAsyncOpQueueSerial>* Queue = PerUserSerialQueue.Find(AccountId);
273 Если (Queue == nullptr)
275   Записывает в Queue значение &PerUserSerialQueue.Emplace(AccountId, MakeUnique<FOnlineAsyncOpQueueSerial>(ParallelQueue))
278 Возвращает **Queue
```

<a id="sym-545344"></a>

## UE::Online::FOnlineServicesCommon::RegisterExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 281 · function

```
void UE::Online::FOnlineServicesCommon::RegisterExecHandler(const FString & Name,TUniquePtr<IOnlineExecHandler> && Handler)
```

AST · строки 281–284

```
283 Вызывает ExecCommands.Emplace(Name, MoveTemp(Handler))
```

<a id="sym-545345"></a>

## UE::Online::FOnlineServicesCommon::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 287 · function

```
bool UE::Online::FOnlineServicesCommon::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 287–312

```
289 Если (FParse::Command(&Cmd, TEXT("OnlineServices")))
291   Объявляет — int Index = 0;
292   Если (FParse::Value(Cmd, TEXT("Index="), Index) && Index == InstanceIndex)
294     Вызывает FParse::Token(Cmd, false)
296     Объявляет — FString Command;
297     Если (FParse::Token(Cmd, Command, false))
299       Если (TUniquePtr<IOnlineExecHandler>* ExecHandler = ExecCommands.Find(Command))
301         Возвращает (*ExecHandler)->Exec(World, Cmd, Ar)
305   Иначе
305     Если (FParse::Command(&Cmd, TEXT("List")))
307       Вызывает Ar.Logf(TEXT("%u: ServiceConfigName=[%s] InstanceName=[%s] InstanceConfigName=[%s]"), InstanceIndex, *GetServiceConfigName(), *GetInstanceName().ToString(), *GetInstanceConfigName().ToString())
311 Возвращает false
```

<a id="sym-545346"></a>

## UE::Online::FOnlineServicesCommon::LoadCommonConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommon.cpp, строка 315 · function

```
void UE::Online::FOnlineServicesCommon::LoadCommonConfig()
```

AST · строки 315–321

```
317 Объявляет — FOnlineServicesCommonConfig Config;
318 Вызывает LoadConfig(Config)
320 Вызывает ParallelQueue.SetMaxConcurrentOperations(Config.MaxConcurrentOperations)
```

<a id="sym-545347"></a>

## UE::Online::FOnOnlineAsyncOpCompletedParams::FOnOnlineAsyncOpCompletedParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineServicesCommonDelegates.cpp, строка 8 · function

```
UE::Online::FOnOnlineAsyncOpCompletedParams::FOnOnlineAsyncOpCompletedParams(FOnlineServicesCommon & InOnlineServicesCommon,const TOptional<FOnlineError> & InOnlineError)
```

AST · строки 8–12

```
9 Инициализирует — : OnlineServicesCommon(StaticCastWeakPtr<FOnlineServicesCommon>(InOnlineServicesCommon.AsWeak())) , OnlineError(InOnlineError)
11 Пустое тело функции.
```

<a id="sym-545348"></a>

## UE::Online::Test::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 85 · function

```
FTestMutation & UE::Online::Test::operator +=(FTestMutation & A,const FTestMutation & B)
```

Границы Ctags · строки 85–85

```
85 Возвращает A
```

<a id="sym-545349"></a>

## UE::Online::Test::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 86 · function

```
FTestMutation & UE::Online::Test::operator +=(FTestMutation & A,FTestMutation && B)
```

Границы Ctags · строки 86–86

```
86 Возвращает A
```

<a id="sym-545350"></a>

## UE::Online::TestAsyncOpContinuationSyntax

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 173 · function

```
void UE::Online::TestAsyncOpContinuationSyntax(FOnlineServicesCommon & Services)
```

AST · строки 173–217

```
175 Объявляет — TSharedRef<TOnlineAsyncOp<FTestOp>> SharedOp = MakeShared<TOnlineAsyncOp<FTestOp>>(Services, FTestOp::Params());
176 Объявляет — TOnlineAsyncOp<FTestOp>& Op = SharedOp.Get();
177 Объявляет — TOnlineChainableAsyncOp<FTestOp, void> ChainableOp = Op;
178 Если (true /* condition to enable optional steps */)
180   Записывает в ChainableOp значение ChainableOp.Then([](FOnlineAsyncOp&) {}) .Then([](FOnlineAsyncOp&) { return MakeFulfilledPromise<void>().GetFuture(); })
183 Вызывает ChainableOp.Then([](FOnlineAsyncOp&) {}) .Then([](FOnlineAsyncOp&) { return MakeFulfilledPromise<void>().GetFuture(); }) .Then([](FOnlineAsyncOp&) {}) .Then([](TOnlineAsyncOp<FTestOp>&) { return 1; }) .Then([](TOnlineAsyncOp<FTestOp>&, int) { return MakeFulfilledPromise<FString>().GetFuture(); }) .Then([](TOnlineAsyncOp<FTestOp>&, FString) { return FString(); }) .Then([](TOnlineAsyncOp<FTestOp>&, const FString&) { return FString(); }) .Then([](TOnlineAsyncOp<FTestOp>&, FString) {}) .Then([](TOnlineAsyncOp<FTestOp>&) { return 1.0f; }) .Then([](TOnlineAsyncOp<FTestOp>&, float) { return MakeFulfilledPromise<void>().GetFuture(); }) .Then([](TOnlineAsyncOp<FTestOp>&) { return MakeFulfilledPromise<void>().GetFuture(); }) .Then([](TOnlineAsyncOp<FTestOp>&, TPromise<int>&& Promise) { Promise.SetValue(1); }) .Then([](TOnlineAsyncOp<FTestOp>&, int, TPromise<FString>&& Promise) { Promise.SetValue(FString()); }) .Then([](TOnlineAsyncOp<FTestOp>&, const FString&, TPromise<int>&& Promise) { Promise.SetValue(1); }) .Then([](TOnlineAsyncOp<FTestOp>&, int) { return TArray<int>{ 1, 2, 3, 4 }; }) .ForEach([](TOnlineAsyncOp<FTestOp>&, int Value) { return Value; }) .ForEach([](TOnlineAsyncOp<FTestOp>&, int Value, TPromise<int>&& Promise) { Promise.SetValue(Value); }) .ForEach([](TOnlineAsyncOp<FTestOp>&, int Value) { return MakeFulfilledPromise<int>(Value).GetFuture(); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value) { return TArray<int>(Value); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value, TPromise<TArray<int>>&& Promise) { return Promise.SetValue(TArray<int>(Value)); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value) { return MakeFulfilledPromise<TArray<int>>(Value).GetFuture(); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value) { return 1; }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value) { return MakeFulfilledPromise<int>(1).GetFuture(); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value, TPromise<int>&& Promise) { Promise.SetValue(1); }) .ForEachN(2, [](TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value) { TArray<int> IntArray = { 1, 2 }; return TArray<int>(IntArray); }) .Then([](TOnlineAsyncOp<FTestOp>&, const TArray<int>&) { return 1; }) .Then([](TOnlineAsyncOp<FTestOp>&, int) {}) .Then([](TOnlineAsyncOp<FTestOp>&) { return TContinuationResult<int>::Complete(1); }) .Then([](TOnlineAsyncOp<FTestOp>&, int) { return MakeFulfilledPromise<TContinuationResult<int>>(TContinuationResult<int>::Complete(1)).GetFuture(); }) .Then([](TOnlineAsyncOp<FTestOp>&, int) { return MakeFulfilledPromise<TContinuationResult<void>>(TContinuationResult<void>::Complete()).GetFuture(); }) .Then([](TOnlineAsyncOp<FTestOp>&) { return TContinuationResult<void>::Complete(); }) .Enqueue(Services.GetParallelQueue())
215 Вызывает Op.GetHandle()
216 Вызывает Op.GetWrappedHandle<FTestOp2>([](const TOnlineResult<FTestOp>& Result) { return TOnlineResult<FTestOp2>(FTestOp2::Result()); })
```

<a id="sym-545351"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 180 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310102(FOnlineAsyncOp&)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Пустое тело функции.
```

<a id="sym-545352"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 181 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310202(FOnlineAsyncOp&)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — []
181 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-545353"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 183 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310302(FOnlineAsyncOp&)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Пустое тело функции.
```

<a id="sym-545354"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 184 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310402(FOnlineAsyncOp&)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — []
184 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-545355"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 185 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310502(FOnlineAsyncOp&)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Пустое тело функции.
```

<a id="sym-545356"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 186 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310602(TOnlineAsyncOp<FTestOp>&)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает 1
```

<a id="sym-545357"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 187 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310702(TOnlineAsyncOp<FTestOp>&, int)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — []
187 Возвращает MakeFulfilledPromise<FString>().GetFuture()
```

<a id="sym-545358"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 188 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310802(TOnlineAsyncOp<FTestOp>&, FString)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает FString()
```

<a id="sym-545359"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 189 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310902(TOnlineAsyncOp<FTestOp>&, const FString&)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает FString()
```

<a id="sym-545360"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 190 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310a02(TOnlineAsyncOp<FTestOp>&, FString)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Пустое тело функции.
```

<a id="sym-545361"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 191 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310b02(TOnlineAsyncOp<FTestOp>&)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает 1.0f
```

<a id="sym-545362"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 192 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310c02(TOnlineAsyncOp<FTestOp>&, float)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — []
192 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-545363"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 193 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310d02(TOnlineAsyncOp<FTestOp>&)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-545364"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 194 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310e02(TOnlineAsyncOp<FTestOp>&, TPromise<int>&& Promise)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Вызывает Promise.SetValue(1)
```

<a id="sym-545365"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 195 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86310f02(TOnlineAsyncOp<FTestOp>&, int, TPromise<FString>&& Promise)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — []
195 Вызывает Promise.SetValue(FString())
```

<a id="sym-545366"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 196 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311002(TOnlineAsyncOp<FTestOp>&, const FString&, TPromise<int>&& Promise)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Вызывает Promise.SetValue(1)
```

<a id="sym-545367"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 197 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311102(TOnlineAsyncOp<FTestOp>&, int)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает TArray<int>{ 1, 2, 3, 4 }
```

<a id="sym-545368"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 198 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311202(TOnlineAsyncOp<FTestOp>&, int Value)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает Value
```

<a id="sym-545369"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 199 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311302(TOnlineAsyncOp<FTestOp>&, int Value, TPromise<int>&& Promise)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Вызывает Promise.SetValue(Value)
```

<a id="sym-545370"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 200 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311402(TOnlineAsyncOp<FTestOp>&, int Value)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает MakeFulfilledPromise<int>(Value).GetFuture()
```

<a id="sym-545371"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 201 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311502(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Возвращает TArray<int>(Value)
```

<a id="sym-545372"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 202 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311602(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value, TPromise<TArray<int>>&& Promise)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает Promise.SetValue(TArray<int>(Value))
```

<a id="sym-545373"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 203 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311702(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — []
203 Возвращает MakeFulfilledPromise<TArray<int>>(Value).GetFuture()
```

<a id="sym-545374"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 204 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311802(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает 1
```

<a id="sym-545375"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 205 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311902(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Возвращает MakeFulfilledPromise<int>(1).GetFuture()
```

<a id="sym-545376"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 206 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311a02(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value, TPromise<int>&& Promise)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Вызывает Promise.SetValue(1)
```

<a id="sym-545377"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 207 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311b02(TOnlineAsyncOp<FTestOp>&, TArrayView<int> Value)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Объявляет — TArray<int> IntArray = { 1, 2 };
207 Возвращает TArray<int>(IntArray)
```

<a id="sym-545378"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 208 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311c02(TOnlineAsyncOp<FTestOp>&, const TArray<int>&)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — []
208 Возвращает 1
```

<a id="sym-545379"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 209 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311d02(TOnlineAsyncOp<FTestOp>&, int)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Пустое тело функции.
```

<a id="sym-545380"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 210 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311e02(TOnlineAsyncOp<FTestOp>&)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает TContinuationResult<int>::Complete(1)
```

<a id="sym-545381"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 211 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86311f02(TOnlineAsyncOp<FTestOp>&, int)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — []
211 Возвращает MakeFulfilledPromise<TContinuationResult<int>>(TContinuationResult<int>::Complete(1)).GetFuture()
```

<a id="sym-545382"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 212 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312002(TOnlineAsyncOp<FTestOp>&, int)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Возвращает MakeFulfilledPromise<TContinuationResult<void>>(TContinuationResult<void>::Complete()).GetFuture()
```

<a id="sym-545383"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 213 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312102(TOnlineAsyncOp<FTestOp>&)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает TContinuationResult<void>::Complete()
```

<a id="sym-545384"></a>

## UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 216 · function

```
UE::Online::TestAsyncOpContinuationSyntax::__anon59ec86312202(const TOnlineResult<FTestOp>& Result)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает TOnlineResult<FTestOp2>(FTestOp2::Result())
```

<a id="sym-545385"></a>

## FSPTest::FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 229 · function

```
void FSPTest::FN(int,const FString &)
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-545386"></a>

## FSPTest::FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 230 · function

```
void FSPTest::FN2(int,const FString &,float)
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-545387"></a>

## FSPTest::CFN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 231 · function

```
void FSPTest::CFN(int,const FString &) const
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-545388"></a>

## FSPTest::CFN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 232 · function

```
void FSPTest::CFN2(int,const FString &,float) const
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-545389"></a>

## FTSSPTest::FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 238 · function

```
void FTSSPTest::FN(int,const FString &)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-545390"></a>

## FTSSPTest::FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 239 · function

```
void FTSSPTest::FN2(int,const FString &,float)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-545391"></a>

## FTSSPTest::CFN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 240 · function

```
void FTSSPTest::CFN(int,const FString &) const
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-545392"></a>

## FTSSPTest::CFN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 241 · function

```
void FTSSPTest::CFN2(int,const FString &,float) const
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-545393"></a>

## FRawTest::FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 247 · function

```
void FRawTest::FN(int,const FString &)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-545394"></a>

## FRawTest::FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 248 · function

```
void FRawTest::FN2(int,const FString &,float)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-545395"></a>

## FRawTest::CFN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 249 · function

```
void FRawTest::CFN(int,const FString &) const
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-545396"></a>

## FRawTest::CFN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 250 · function

```
void FRawTest::CFN2(int,const FString &,float) const
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-545397"></a>

## UMyObject::FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 260 · function

```
void UMyObject::FN(int,const FString &)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-545398"></a>

## UMyObject::FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 261 · function

```
void UMyObject::FN2(int,const FString &,float)
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-545399"></a>

## UMyObject::CFN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 262 · function

```
void UMyObject::CFN(int,const FString &) const
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-545400"></a>

## UMyObject::CFN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 263 · function

```
void UMyObject::CFN2(int,const FString &,float) const
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-545401"></a>

## FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 267 · function

```
void FN(int,const FString &)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-545402"></a>

## FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 268 · function

```
void FN2(int,const FString &,float)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-545403"></a>

## FOnlineServicesTest::FOnlineServicesTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 275 · function

```
FOnlineServicesTest::FOnlineServicesTest(FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 275–275

```
275 Инициализирует — : Super(TEXT("Test"), InInstanceName, InInstanceConfigName)
275 Пустое тело функции.
```

<a id="sym-545404"></a>

## FOnlineServicesTest::GetServicesProvider

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 277 · function

```
UE::Online::EOnlineServices FOnlineServicesTest::GetServicesProvider() const
```

AST · строки 277–277

```
277 Возвращает UE::Online::EOnlineServices::Null
```

<a id="sym-545405"></a>

## FOnlineServicesTest::RegisterComponents

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 279 · prototype

```
void FOnlineServicesTest::RegisterComponents()
```

[Разбор связанной реализации](symbols-0546.md#sym-545411)

<a id="sym-545406"></a>

## FOnlineComponentTest::FOnlineComponentTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 287 · function

```
FOnlineComponentTest::FOnlineComponentTest(FOnlineServicesTest & InOwningSubsystem)
```

AST · строки 287–287

```
287 Инициализирует — : Super(TEXT("Test"), InOwningSubsystem)
287 Пустое тело функции.
```

<a id="sym-545407"></a>

## FOnlineComponentTest::FN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 289 · function

```
void FOnlineComponentTest::FN(int,const FString &)
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-545408"></a>

## FOnlineComponentTest::FN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 290 · function

```
void FOnlineComponentTest::FN2(int,const FString &,float)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-545409"></a>

## FOnlineComponentTest::CFN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 291 · function

```
void FOnlineComponentTest::CFN(int,const FString &) const
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-545410"></a>

## FOnlineComponentTest::CFN2

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 292 · function

```
void FOnlineComponentTest::CFN2(int,const FString &,float) const
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-545411"></a>

## FOnlineServicesTest::RegisterComponents

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 295 · function

```
void FOnlineServicesTest::RegisterComponents()
```

AST · строки 295–298

```
297 Вызывает Components.Register<FOnlineComponentTest>(*this)
```

<a id="sym-545412"></a>

## DelegateTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 300 · function

```
void DelegateTest()
```

AST · строки 300–410

```
302 Объявляет — using UE::Online::Private::ConstructDelegate;
304 Объявляет — TSharedRef<FSPTest, ESPMode::NotThreadSafe> SP = MakeShared<FSPTest, ESPMode::NotThreadSafe>();
305 Объявляет — TSharedRef<const FSPTest, ESPMode::NotThreadSafe> ConstSP = ConstCastSharedRef<const FSPTest>(SP);
306 Объявляет — TSharedRef<FTSSPTest, ESPMode::ThreadSafe> TSSP = MakeShared<FTSSPTest, ESPMode::ThreadSafe>();
307 Объявляет — TSharedRef<const FTSSPTest, ESPMode::ThreadSafe> ConstTSSP = ConstCastSharedRef<const FTSSPTest>(TSSP);
308 Объявляет — TSharedRef<FRawTest, ESPMode::NotThreadSafe> SPRaw = MakeShared<FRawTest, ESPMode::NotThreadSafe>();
309 Объявляет — TSharedRef<const FRawTest, ESPMode::NotThreadSafe> ConstSPRaw = ConstCastSharedRef<const FRawTest>(SPRaw);
310 Объявляет — TSharedRef<FRawTest, ESPMode::ThreadSafe> TSSPRaw = MakeShared<FRawTest, ESPMode::ThreadSafe>();
311 Объявляет — TSharedRef<const FRawTest, ESPMode::ThreadSafe> ConstTSSPRaw = ConstCastSharedRef<const FRawTest>(TSSPRaw);
312 Объявляет — FRawTest* Raw = &SPRaw.Get();
313 Объявляет — const FRawTest* ConstRaw = Raw;
314 Ветка препроцессора — #if TEST_CONSTRUCT_DELEGATE_SYNTAX_UOBJECT
315   Объявляет — UMyObject* UObject = NewObject<UMyObject>();
316   Объявляет — const UMyObject* ConstUObject = UObject;
319 Объявляет — TSharedRef<FOnlineServicesTest> ServicesTest = MakeShared<FOnlineServicesTest>(NAME_None, NAME_None);
320 Объявляет — FOnlineComponentTest* TestComponent = ServicesTest->Get<FOnlineComponentTest>();
321 Объявляет — const FOnlineComponentTest* ConstTestComponent = ServicesTest->Get<FOnlineComponentTest>();
324 Объявляет — TDelegate<void(int, const FString&)> StaticDelegate1 = ConstructDelegate<void(int, const FString&)>(FN);
325 Объявляет — TDelegate<void(int, const FString&)> StaticDelegate2 = ConstructDelegate<void(int, const FString&)>(&FN);
326 Объявляет — TDelegate<void(int, const FString&)> StaticDelegate3 = ConstructDelegate<void(int, const FString&)>(FN2, 1.0f);
327 Объявляет — TDelegate<void(int, const FString&)> StaticDelegate4 = ConstructDelegate<void(int, const FString&)>(&FN2, 1.0f);
329 Объявляет — TDelegate<void(int, const FString&)> LambdaDelegate = ConstructDelegate<void(int, const FString&)>([](int, const FString&) {});
331 Ветка препроцессора — #if TEST_CONSTRUCT_DELEGATE_SYNTAX_UOBJECT
332   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate1 = ConstructDelegate<void(int, const FString&)>(UObject, &UMyObject::FN);
333   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate2 = ConstructDelegate<void(int, const FString&)>(UObject, &UMyObject::FN2, 1.0f);
334   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate3 = ConstructDelegate<void(int, const FString&)>(UObject, &UMyObject::CFN);
335   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate4 = ConstructDelegate<void(int, const FString&)>(UObject, &UMyObject::CFN2, 1.0f);
336   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate5 = ConstructDelegate<void(int, const FString&)>(ConstUObject, &UMyObject::CFN);
337   Объявляет — TDelegate<void(int, const FString&)> UObjectDelegate6 = ConstructDelegate<void(int, const FString&)>(ConstUObject, &UMyObject::CFN2, 1.0f);
339   Объявляет — TDelegate<void(int, const FString&)> UFunctionDelegate1 = ConstructDelegate<void(int, const FString&)>(UObject, FName(TEXT("FN")));
340   Объявляет — TDelegate<void(int, const FString&)> UFunctionDelegate2 = ConstructDelegate<void(int, const FString&)>(UObject, FName(TEXT("FN2")), 1.0f);
343 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate1 = ConstructDelegate<void(int, const FString&)>(TSSP, &FTSSPTest::FN);
344 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate2 = ConstructDelegate<void(int, const FString&)>(TSSP, &FTSSPTest::FN2, 1.0f);
345 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate3 = ConstructDelegate<void(int, const FString&)>(&TSSP.Get(), &FTSSPTest::FN);
346 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate4 = ConstructDelegate<void(int, const FString&)>(&TSSP.Get(), &FTSSPTest::FN2, 1.0f);
347 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate5 = ConstructDelegate<void(int, const FString&)>(TSSP, &FTSSPTest::CFN);
348 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate6 = ConstructDelegate<void(int, const FString&)>(TSSP, &FTSSPTest::CFN2, 1.0f);
349 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate7 = ConstructDelegate<void(int, const FString&)>(&TSSP.Get(), &FTSSPTest::CFN);
350 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate8 = ConstructDelegate<void(int, const FString&)>(&TSSP.Get(), &FTSSPTest::CFN2, 1.0f);
351 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate9 = ConstructDelegate<void(int, const FString&)>(ConstTSSP, &FTSSPTest::CFN);
352 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate10 = ConstructDelegate<void(int, const FString&)>(ConstTSSP, &FTSSPTest::CFN2, 1.0f);
353 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate11 = ConstructDelegate<void(int, const FString&)>(&ConstTSSP.Get(), &FTSSPTest::CFN);
354 Объявляет — TDelegate<void(int, const FString&)> TSSPDelegate12 = ConstructDelegate<void(int, const FString&)>(&ConstTSSP.Get(), &FTSSPTest::CFN2, 1.0f);
355 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate1 = ConstructDelegate<void(int, const FString&)>(TSSPRaw, &FRawTest::FN);
356 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate2 = ConstructDelegate<void(int, const FString&)>(TSSPRaw, &FRawTest::FN2, 1.0f);
357 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate3 = ConstructDelegate<void(int, const FString&)>(TSSPRaw, &FRawTest::CFN);
358 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate4 = ConstructDelegate<void(int, const FString&)>(TSSPRaw, &FRawTest::CFN2, 1.0f);
359 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate5 = ConstructDelegate<void(int, const FString&)>(ConstTSSPRaw, &FRawTest::CFN);
360 Объявляет — TDelegate<void(int, const FString&)> TSSPRawDelegate6 = ConstructDelegate<void(int, const FString&)>(ConstTSSPRaw, &FRawTest::CFN2, 1.0f);
361 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate1 = ConstructDelegate<void(int, const FString&)>(TestComponent, &FOnlineComponentTest::FN);
362 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate2 = ConstructDelegate<void(int, const FString&)>(TestComponent, &FOnlineComponentTest::FN2, 1.0f);
363 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate3 = ConstructDelegate<void(int, const FString&)>(TestComponent, &FOnlineComponentTest::CFN);
364 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate4 = ConstructDelegate<void(int, const FString&)>(TestComponent, &FOnlineComponentTest::CFN2, 1.0f);
365 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate5 = ConstructDelegate<void(int, const FString&)>(ConstTestComponent, &FOnlineComponentTest::CFN);
366 Объявляет — TDelegate<void(int, const FString&)> TComponentDelegate6 = ConstructDelegate<void(int, const FString&)>(ConstTestComponent, &FOnlineComponentTest::CFN2, 1.0f);
368 Объявляет — TDelegate<void(int, const FString&)> SPDelegate1 = ConstructDelegate<void(int, const FString&)>(SP, &FSPTest::FN);
369 Объявляет — TDelegate<void(int, const FString&)> SPDelegate2 = ConstructDelegate<void(int, const FString&)>(SP, &FSPTest::FN2, 1.0f);
370 Объявляет — TDelegate<void(int, const FString&)> SPDelegate3 = ConstructDelegate<void(int, const FString&)>(&SP.Get(), &FSPTest::FN);
371 Объявляет — TDelegate<void(int, const FString&)> SPDelegate4 = ConstructDelegate<void(int, const FString&)>(&SP.Get(), &FSPTest::FN2, 1.0f);
372 Объявляет — TDelegate<void(int, const FString&)> SPDelegate5 = ConstructDelegate<void(int, const FString&)>(SP, &FSPTest::CFN);
373 Объявляет — TDelegate<void(int, const FString&)> SPDelegate6 = ConstructDelegate<void(int, const FString&)>(SP, &FSPTest::CFN2, 1.0f);
374 Объявляет — TDelegate<void(int, const FString&)> SPDelegate7 = ConstructDelegate<void(int, const FString&)>(&SP.Get(), &FSPTest::CFN);
375 Объявляет — TDelegate<void(int, const FString&)> SPDelegate8 = ConstructDelegate<void(int, const FString&)>(&SP.Get(), &FSPTest::CFN2, 1.0f);
376 Объявляет — TDelegate<void(int, const FString&)> SPDelegate9 = ConstructDelegate<void(int, const FString&)>(ConstSP, &FSPTest::CFN);
377 Объявляет — TDelegate<void(int, const FString&)> SPDelegate10 = ConstructDelegate<void(int, const FString&)>(ConstSP, &FSPTest::CFN2, 1.0f);
378 Объявляет — TDelegate<void(int, const FString&)> SPDelegate11 = ConstructDelegate<void(int, const FString&)>(&ConstSP.Get(), &FSPTest::CFN);
379 Объявляет — TDelegate<void(int, const FString&)> SPDelegate12 = ConstructDelegate<void(int, const FString&)>(&ConstSP.Get(), &FSPTest::CFN2, 1.0f);
380 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate1 = ConstructDelegate<void(int, const FString&)>(SPRaw, &FRawTest::FN);
381 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate2 = ConstructDelegate<void(int, const FString&)>(SPRaw, &FRawTest::FN2, 1.0f);
382 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate3 = ConstructDelegate<void(int, const FString&)>(SPRaw, &FRawTest::CFN);
383 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate4 = ConstructDelegate<void(int, const FString&)>(SPRaw, &FRawTest::CFN2, 1.0f);
384 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate5 = ConstructDelegate<void(int, const FString&)>(ConstSPRaw, &FRawTest::CFN);
385 Объявляет — TDelegate<void(int, const FString&)> SPRawDelegate6 = ConstructDelegate<void(int, const FString&)>(ConstSPRaw, &FRawTest::CFN2, 1.0f);
387 Объявляет — TDelegate<void(int, const FString&)> RawDelegate1 = ConstructDelegate<void(int, const FString&)>(Raw, &FRawTest::FN);
388 Объявляет — TDelegate<void(int, const FString&)> RawDelegate2 = ConstructDelegate<void(int, const FString&)>(Raw, &FRawTest::FN2, 1.0f);
389 Объявляет — TDelegate<void(int, const FString&)> RawDelegate3 = ConstructDelegate<void(int, const FString&)>(Raw, &FRawTest::CFN);
390 Объявляет — TDelegate<void(int, const FString&)> RawDelegate4 = ConstructDelegate<void(int, const FString&)>(Raw, &FRawTest::CFN2, 1.0f);
391 Объявляет — TDelegate<void(int, const FString&)> RawDelegate5 = ConstructDelegate<void(int, const FString&)>(ConstRaw, &FRawTest::CFN);
392 Объявляет — TDelegate<void(int, const FString&)> RawDelegate6 = ConstructDelegate<void(int, const FString&)>(ConstRaw, &FRawTest::CFN2, 1.0f);
394 Ветка препроцессора — #if TEST_CONSTRUCT_DELEGATE_SYNTAX_UOBJECT
395   Объявляет — TDelegate<void(int, const FString&)> WeakUObjectDelegate1 = ConstructDelegate<void(int, const FString&)>(UObject, [](int, const FString&) {});
399 Объявляет — TDelegate<void(int, const FString&)> WeakTSSPDelegate1 = ConstructDelegate<void(int, const FString&)>(TSSP, [](int, const FString&) {});
400 Объявляет — TDelegate<void(int, const FString&)> WeakTSSPDelegate2 = ConstructDelegate<void(int, const FString&)>(&TSSP.Get(), [](int, const FString&) {});
401 Объявляет — TDelegate<void(int, const FString&)> WeakSPDelegate1 = ConstructDelegate<void(int, const FString&)>(SP, [](int, const FString&) {});
402 Объявляет — TDelegate<void(int, const FString&)> WeakSPDelegate2 = ConstructDelegate<void(int, const FString&)>(&SP.Get(), [](int, const FString&) {});
403 Объявляет — TDelegate<void(int, const FString&)> WeakTSSPRawDelegate1 = ConstructDelegate<void(int, const FString&)>(TSSPRaw, [](int, const FString&) {});
404 Объявляет — TDelegate<void(int, const FString&)> WeakSPRawDelegate1 = ConstructDelegate<void(int, const FString&)>(SPRaw, [](int, const FString&) {});
405 Объявляет — TDelegate<void(int, const FString&)> WeakTComponentDelegate = ConstructDelegate<void(int, const FString&)>(TestComponent, [](int, const FString&) {});
409 Операция — delete Raw
```

<a id="sym-545413"></a>

## DelegateTest::__anon59ec86312302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 329 · function

```
DelegateTest::__anon59ec86312302(int, const FString&)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Пустое тело функции.
```

<a id="sym-545414"></a>

## DelegateTest::__anon59ec86312402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 395 · function

```
DelegateTest::__anon59ec86312402(int, const FString&)
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — []
395 Пустое тело функции.
```

<a id="sym-545415"></a>

## DelegateTest::__anon59ec86312502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 399 · function

```
DelegateTest::__anon59ec86312502(int, const FString&)
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — []
399 Пустое тело функции.
```

<a id="sym-545416"></a>

## DelegateTest::__anon59ec86312602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 400 · function

```
DelegateTest::__anon59ec86312602(int, const FString&)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Пустое тело функции.
```

<a id="sym-545417"></a>

## DelegateTest::__anon59ec86312702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 401 · function

```
DelegateTest::__anon59ec86312702(int, const FString&)
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — []
401 Пустое тело функции.
```

<a id="sym-545418"></a>

## DelegateTest::__anon59ec86312802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 402 · function

```
DelegateTest::__anon59ec86312802(int, const FString&)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — []
402 Пустое тело функции.
```

<a id="sym-545419"></a>

## DelegateTest::__anon59ec86312902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 403 · function

```
DelegateTest::__anon59ec86312902(int, const FString&)
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — []
403 Пустое тело функции.
```

<a id="sym-545420"></a>

## DelegateTest::__anon59ec86312a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 404 · function

```
DelegateTest::__anon59ec86312a02(int, const FString&)
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — []
404 Пустое тело функции.
```

<a id="sym-545421"></a>

## DelegateTest::__anon59ec86312b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 405 · function

```
DelegateTest::__anon59ec86312b02(int, const FString&)
```

Лямбда AST · строки 405–405

```
405 Захват лямбды — []
405 Пустое тело функции.
```

<a id="sym-545422"></a>

## UE::Online::Test::FTestInterfaceCommon::FTestInterfaceCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 426 · function

```
UE::Online::Test::FTestInterfaceCommon::FTestInterfaceCommon(FOnlineServicesCommon & InServices)
```

AST · строки 426–430

```
427 Инициализирует — : TOnlineComponent(TEXT("Test"), InServices)
428 Пустое тело функции.
```

<a id="sym-545423"></a>

## UE::Online::TestAsyncOpCacheSyntax

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 435 · function

```
void UE::Online::TestAsyncOpCacheSyntax(FOnlineServicesCommon & Services,Test::FTestInterfaceCommon & Interface)
```

AST · строки 435–460

```
437 Объявляет — Test::FTestOp::Params Params;
438 Объявляет — TOnlineAsyncOpRef<Test::FTestOp> Op = Interface.GetOp<Test::FTestOp>(MoveTemp(Params));
439 Объявляет — TOnlineAsyncOpRef<Test::FTestOp> Op2 = Services.GetOp<Test::FTestOp>(MoveTemp(Params));
441 Объявляет — Test::FTestUserOp::Params UserParams;
442 Объявляет — TOnlineAsyncOpRef<Test::FTestUserOp> UserOp = Interface.GetOp<Test::FTestUserOp>(MoveTemp(UserParams));
443 Объявляет — TOnlineAsyncOpRef<Test::FTestUserOp> UserOp2 = Services.GetOp<Test::FTestUserOp>(MoveTemp(UserParams));
445 Объявляет — Test::FJoinableTestOp::Params JoinableParams;
446 Объявляет — TOnlineAsyncOpRef<Test::FJoinableTestOp> JoinableOp = Interface.GetJoinableOp<Test::FJoinableTestOp>(MoveTemp(JoinableParams));
447 Объявляет — TOnlineAsyncOpRef<Test::FJoinableTestOp> JoinableOp2 = Services.GetJoinableOp<Test::FJoinableTestOp>(MoveTemp(JoinableParams));
449 Объявляет — Test::FJoinableTestUserOp::Params JoinableUserParams;
450 Объявляет — TOnlineAsyncOpRef<Test::FJoinableTestUserOp> JoinableUserOp = Interface.GetJoinableOp<Test::FJoinableTestUserOp>(MoveTemp(JoinableUserParams));
451 Объявляет — TOnlineAsyncOpRef<Test::FJoinableTestUserOp> JoinableUserOp2 = Services.GetJoinableOp<Test::FJoinableTestUserOp>(MoveTemp(JoinableUserParams));
453 Объявляет — Test::FMergeableTestOp::Params MergeableParams;
454 Объявляет — TOnlineAsyncOpRef<Test::FMergeableTestOp> MergeableOp = Interface.GetMergeableOp<Test::FMergeableTestOp>(MoveTemp(MergeableParams));
455 Объявляет — TOnlineAsyncOpRef<Test::FMergeableTestOp> MergeableOp2 = Services.GetMergeableOp<Test::FMergeableTestOp>(MoveTemp(MergeableParams));
457 Объявляет — Test::FMergeableTestUserOp::Params MergeableUserParams;
458 Объявляет — TOnlineAsyncOpRef<Test::FMergeableTestUserOp> MergeableUserOp = Interface.GetMergeableOp<Test::FMergeableTestUserOp>(MoveTemp(MergeableUserParams));
459 Объявляет — TOnlineAsyncOpRef<Test::FMergeableTestUserOp> MergeableUserOp2 = Services.GetMergeableOp<Test::FMergeableTestUserOp>(MoveTemp(MergeableUserParams));
```

<a id="sym-545424"></a>

## LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 473 · function

```
void LexFromString(EConfigTestEnum & OutEnum,const TCHAR * InStr)
```

AST · строки 473–483

```
475 Если (FCString::Strcmp(InStr, TEXT("A")) == 0)
477   Записывает в OutEnum значение EConfigTestEnum::A
479 Иначе
479   Если (FCString::Strcmp(InStr, TEXT("B")) == 0)
481     Записывает в OutEnum значение EConfigTestEnum::B
```

<a id="sym-545425"></a>

## TestLoadConfigSyntax

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 540 · function

```
void TestLoadConfigSyntax(UE::Online::IOnlineConfigProvider & ConfigProvider)
```

AST · строки 540–547

```
542 Объявляет — FTestConfig TestConfig;
544 Вызывает UE::Online::LoadConfig(ConfigProvider, TEXT("Test"), TestConfig)
546 Вызывает UE::Online::LoadConfig(ConfigProvider, TEXT("Test"), TEXT("Test"), TestConfig)
```

<a id="sym-545426"></a>

## __anon59ec86312c11::TestToLogStringSyntax

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/OnlineSyntaxTests.cpp, строка 557 · function

```
void __anon59ec86312c11::TestToLogStringSyntax()
```

AST · строки 557–594

```
559 Объявляет — using UE::Online::ToLogString;
561 Вызывает ToLogString(FString())
562 Вызывает ToLogString(UE::Online::FAccountInfo())
563 Вызывает ToLogString(UE::Online::FExternalAuthToken())
564 Вызывает ToLogString(UE::Online::FExternalServerAuthTicket())
565 Вызывает ToLogString(UE::Online::FVerifiedAuthSession())
566 Вызывает ToLogString(UE::Online::FVerifiedAuthTicket())
567 Вызывает ToLogString(UE::Online::FAuthLogin::Params())
568 Вызывает ToLogString(UE::Online::FAuthLogin::Result({MakeShared<UE::Online::FAccountInfo>()}))
569 Вызывает ToLogString(UE::Online::FAuthLogout::Params())
570 Вызывает ToLogString(UE::Online::FAuthLogout::Result())
571 Вызывает ToLogString(UE::Online::FAuthModifyAccountAttributes::Params())
572 Вызывает ToLogString(UE::Online::FAuthModifyAccountAttributes::Result())
573 Вызывает ToLogString(UE::Online::FAuthQueryExternalServerAuthTicket::Params())
574 Вызывает ToLogString(UE::Online::FAuthQueryExternalServerAuthTicket::Result())
575 Вызывает ToLogString(UE::Online::FAuthQueryExternalAuthToken::Params())
576 Вызывает ToLogString(UE::Online::FAuthQueryExternalAuthToken::Result())
577 Вызывает ToLogString(UE::Online::FAuthQueryVerifiedAuthTicket::Params())
578 Вызывает ToLogString(UE::Online::FAuthQueryVerifiedAuthTicket::Result())
579 Вызывает ToLogString(UE::Online::FAuthCancelVerifiedAuthTicket::Params())
580 Вызывает ToLogString(UE::Online::FAuthCancelVerifiedAuthTicket::Result())
581 Вызывает ToLogString(UE::Online::FAuthBeginVerifiedAuthSession::Params())
582 Вызывает ToLogString(UE::Online::FAuthBeginVerifiedAuthSession::Result())
583 Вызывает ToLogString(UE::Online::FAuthEndVerifiedAuthSession::Params())
584 Вызывает ToLogString(UE::Online::FAuthEndVerifiedAuthSession::Result())
585 Вызывает ToLogString(UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId::Params())
586 Вызывает ToLogString(UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId::Result({MakeShared<UE::Online::FAccountInfo>()}))
587 Вызывает ToLogString(UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Params())
588 Вызывает ToLogString(UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Result({MakeShared<UE::Online::FAccountInfo>()}))
589 Вызывает ToLogString(UE::Online::FAuthGetAllLocalOnlineUsers::Params())
590 Вызывает ToLogString(UE::Online::FAuthGetAllLocalOnlineUsers::Result())
591 Вызывает ToLogString(UE::Online::FAuthLoginStatusChanged({MakeShared<UE::Online::FAccountInfo>()}))
592 Вызывает ToLogString(UE::Online::FAuthPendingAuthExpiration({MakeShared<UE::Online::FAccountInfo>()}))
593 Вызывает ToLogString(UE::Online::FAuthAccountAttributesChanged({MakeShared<UE::Online::FAccountInfo>()}))
```

<a id="sym-545427"></a>

## UE::Online::FPresenceCommon::FPresenceCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 8 · function

```
UE::Online::FPresenceCommon::FPresenceCommon(FOnlineServicesCommon & InServices)
```

AST · строки 8–12

```
9 Инициализирует — : TOnlineComponent(TEXT("Presence"), InServices) , Services(InServices)
11 Пустое тело функции.
```

<a id="sym-545428"></a>

## UE::Online::FPresenceCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 14 · function

```
void UE::Online::FPresenceCommon::RegisterCommands()
```

AST · строки 14–21

```
16 Вызывает RegisterCommand(&FPresenceCommon::QueryPresence)
17 Вызывает RegisterCommand(&FPresenceCommon::BatchQueryPresence)
18 Вызывает RegisterCommand(&FPresenceCommon::GetCachedPresence)
19 Вызывает RegisterCommand(&FPresenceCommon::UpdatePresence)
20 Вызывает RegisterCommand(&FPresenceCommon::PartialUpdatePresence)
```

<a id="sym-545429"></a>

## UE::Online::FPresenceCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 23 · function

```
void UE::Online::FPresenceCommon::UpdateConfig()
```

Передаёт управление TOnlineComponent::UpdateConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает TOnlineComponent::UpdateConfig()
```

<a id="sym-545430"></a>

## UE::Online::FPresenceCommon::QueryPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 28 · function

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceCommon::QueryPresence(FQueryPresence::Params && Params)
```

AST · строки 28–33

```
30 Объявляет — TOnlineAsyncOpRef<FQueryPresence> Operation = GetOp<FQueryPresence>(MoveTemp(Params));
31 Вызывает Operation->SetError(Errors::NotImplemented())
32 Возвращает Operation->GetHandle()
```

<a id="sym-545431"></a>

## UE::Online::FBatchQueryPresenceHelper::FBatchQueryPresenceHelper

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 47 · function

```
UE::Online::FBatchQueryPresenceHelper::FBatchQueryPresenceHelper(TOnlineAsyncOpPtr<FBatchQueryPresence> InOp,TSharedPtr<IPresence> InPresence)
```

AST · строки 47–53

```
48 Инициализирует — : Op(InOp) , Presence(InPresence) , ErrorState(Errors::Success())
52 Записывает в NumPresencesRemaining значение InOp->GetParams().TargetAccountIds.Num()
```

<a id="sym-545432"></a>

## UE::Online::FBatchQueryPresenceHelper::GetPromise

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 55 · function

```
TFuture<FBatchQueryPresenceHelperResult> UE::Online::FBatchQueryPresenceHelper::GetPromise()
```

AST · строки 55–92

```
57 Объявляет — TOnlineAsyncOpPtr<FBatchQueryPresence> OpPtr = Op.Pin();
58 Если (OpPtr.IsValid())
60   Перебор — for(FAccountId TargetAccountId : OpPtr->GetParams().TargetAccountIds)
62     Объявляет — FQueryPresence::Params Params;
63     Записывает в Params.LocalAccountId значение OpPtr->GetParams().LocalAccountId
64     Записывает в Params.TargetAccountId значение TargetAccountId
65     Записывает в Params.bListenToChanges значение OpPtr->GetParams().bListenToChanges
67     Вызывает Presence->QueryPresence(MoveTemp(Params)).OnComplete([this](const TOnlineResult<FQueryPresence> NewOp) mutable { if (NewOp.IsOk()) { // push results Result.Presences.Add(NewOp.GetOkValue().Presence); } else { // error // we're only reporting the most recent one, more verbose logging on each individual error can be found in the logs ErrorState = NewOp.GetErrorValue(); } // final calculations if (--NumPresencesRemaining <= 0) { Promise.SetValue(FBatchQueryPresenceHelperResult{ MoveTemp(Result), MoveTemp(ErrorState) }); } })
91 Возвращает Promise.GetFuture()
```

<a id="sym-545433"></a>

## UE::Online::FBatchQueryPresenceHelper::GetPromise::__anonb74406f00102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 68 · function

```
UE::Online::FBatchQueryPresenceHelper::GetPromise::__anonb74406f00102(const TOnlineResult<FQueryPresence> NewOp)
```

Лямбда AST · строки 68–87

```
67 Захват лямбды — [this]
69 Если (NewOp.IsOk())
72   Вызывает Result.Presences.Add(NewOp.GetOkValue().Presence)
74 Иначе
78   Записывает в ErrorState значение NewOp.GetErrorValue()
83 Если (--NumPresencesRemaining <= 0)
85   Вызывает Promise.SetValue(FBatchQueryPresenceHelperResult{ MoveTemp(Result), MoveTemp(ErrorState) })
```

<a id="sym-545434"></a>

## UE::Online::FPresenceCommon::BatchQueryPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 104 · function

```
TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceCommon::BatchQueryPresence(FBatchQueryPresence::Params && Params)
```

AST · строки 104–127

```
106 Объявляет — TOnlineAsyncOpRef<FBatchQueryPresence> Op = GetOp<FBatchQueryPresence>(MoveTemp(Params));
107 Объявляет — TSharedRef<FBatchQueryPresenceHelper> Helper = MakeShared<FBatchQueryPresenceHelper>(Op.ToSharedPtr(), this->AsShared());
109 Вызывает Op->Then([this, Helper](TOnlineAsyncOp<FBatchQueryPresence>& InAsyncOp) mutable { return Helper->GetPromise(); }) .Then([this, Helper](TOnlineAsyncOp<FBatchQueryPresence>& InAsyncOp, FBatchQueryPresenceHelperResult Result) mutable { if (Result.ErrorState == Errors::Success()) { InAsyncOp.SetResult(MoveTemp(Result.Result)); } else { InAsyncOp.SetError(MoveTemp(Result.ErrorState)); } }) .Enqueue(Services.GetParallelQueue())
126 Возвращает Op->GetHandle()
```

<a id="sym-545435"></a>

## UE::Online::FPresenceCommon::BatchQueryPresence::__anonb74406f00202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 110 · function

```
UE::Online::FPresenceCommon::BatchQueryPresence::__anonb74406f00202(TOnlineAsyncOp<FBatchQueryPresence>& InAsyncOp)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, Helper]
111 Возвращает Helper->GetPromise()
```

<a id="sym-545436"></a>

## UE::Online::FPresenceCommon::BatchQueryPresence::__anonb74406f00302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 114 · function

```
UE::Online::FPresenceCommon::BatchQueryPresence::__anonb74406f00302(TOnlineAsyncOp<FBatchQueryPresence>& InAsyncOp, FBatchQueryPresenceHelperResult Result)
```

Лямбда AST · строки 114–123

```
113 Захват лямбды — [this, Helper]
115 Если (Result.ErrorState == Errors::Success())
117   Вызывает InAsyncOp.SetResult(MoveTemp(Result.Result))
119 Иначе
121   Вызывает InAsyncOp.SetError(MoveTemp(Result.ErrorState))
```

<a id="sym-545437"></a>

## UE::Online::FPresenceCommon::GetCachedPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 129 · function

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceCommon::GetCachedPresence(FGetCachedPresence::Params && Params)
```

AST · строки 129–132

```
131 Возвращает TOnlineResult<FGetCachedPresence>(Errors::NotImplemented())
```

<a id="sym-545438"></a>

## UE::Online::FPresenceCommon::UpdatePresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 134 · function

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceCommon::UpdatePresence(FUpdatePresence::Params && Params)
```

AST · строки 134–139

```
136 Объявляет — TOnlineAsyncOpRef<FUpdatePresence> Operation = GetOp<FUpdatePresence>(MoveTemp(Params));
137 Вызывает Operation->SetError(Errors::NotImplemented())
138 Возвращает Operation->GetHandle()
```

<a id="sym-545439"></a>

## UE::Online::FPresenceCommon::PartialUpdatePresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 141 · function

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceCommon::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

AST · строки 141–170

```
143 Объявляет — TOnlineResult<FGetCachedPresence> CachedPresence = GetCachedPresence({Params.LocalAccountId, Params.LocalAccountId});
144 Если (CachedPresence.IsOk())
146   Объявляет — TSharedRef<const FUserPresence> ExistingPresence = CachedPresence.GetOkValue().Presence;
147   Объявляет — TSharedRef<FUserPresence> NewPresence = ApplyPresenceMutations(*ExistingPresence, Params.Mutations);
149   Объявляет — TOnlineAsyncOpRef<FPartialUpdatePresence> Op = GetOp<FPartialUpdatePresence>(MoveTemp(Params));
150   Объявляет — TOnlineAsyncOpHandle<FUpdatePresence> UpdatePresenceResult = UpdatePresence({Op->GetParams().LocalAccountId, NewPresence});
151   Вызывает UpdatePresenceResult.OnComplete([this, Op](const TOnlineResult<FUpdatePresence> Result) { if (Result.IsOk()) { Op->SetResult(FPartialUpdatePresence::Result()); } else { FOnlineError Error = Result.GetErrorValue(); Op->SetError(MoveTemp(Error)); } })
164   Возвращает Op->GetHandle()
167 Объявляет — TOnlineAsyncOpRef<FPartialUpdatePresence> Operation = GetOp<FPartialUpdatePresence>(MoveTemp(Params));
168 Вызывает Operation->SetError(Errors::NotImplemented())
169 Возвращает Operation->GetHandle()
```

<a id="sym-545440"></a>

## UE::Online::FPresenceCommon::PartialUpdatePresence::__anonb74406f00402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 152 · function

```
UE::Online::FPresenceCommon::PartialUpdatePresence::__anonb74406f00402(const TOnlineResult<FUpdatePresence> Result)
```

Лямбда AST · строки 152–162

```
151 Захват лямбды — [this, Op]
153 Если (Result.IsOk())
155   Вызывает Op->SetResult(FPartialUpdatePresence::Result())
157 Иначе
159   Объявляет — FOnlineError Error = Result.GetErrorValue();
160   Вызывает Op->SetError(MoveTemp(Error))
```

<a id="sym-545441"></a>

## UE::Online::FPresenceCommon::OnPresenceUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PresenceCommon.cpp, строка 172 · function

```
TOnlineEvent<void (const FPresenceUpdated &)> UE::Online::FPresenceCommon::OnPresenceUpdated()
```

AST · строки 172–175

```
174 Возвращает OnPresenceUpdatedEvent
```

<a id="sym-545442"></a>

## UE::Online::FPrivilegesCommon::FPrivilegesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PrivilegesCommon.cpp, строка 9 · function

```
UE::Online::FPrivilegesCommon::FPrivilegesCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("Privileges"), InServices)
11 Пустое тело функции.
```

<a id="sym-545443"></a>

## UE::Online::FPrivilegesCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PrivilegesCommon.cpp, строка 14 · function

```
void UE::Online::FPrivilegesCommon::RegisterCommands()
```

Передаёт управление RegisterCommand с аргументами &FPrivilegesCommon::QueryUserPrivilege. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает RegisterCommand(&FPrivilegesCommon::QueryUserPrivilege)
```

<a id="sym-545444"></a>

## UE::Online::FPrivilegesCommon::QueryUserPrivilege

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/PrivilegesCommon.cpp, строка 19 · function

```
TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesCommon::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

AST · строки 19–24

```
21 Объявляет — TOnlineAsyncOpRef<FQueryUserPrivilege> Operation = GetOp<FQueryUserPrivilege>(MoveTemp(Params));
22 Вызывает Operation->SetError(Errors::NotImplemented())
23 Возвращает Operation->GetHandle()
```

<a id="sym-545445"></a>

## UE::Online::FSessionCommon::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 10 · function

```
FSessionCommon & UE::Online::FSessionCommon::operator +=(const FSessionUpdate & SessionUpdate)
```

Границы Ctags · строки 10–32

```
12 Если (SessionUpdate.OwnerAccountId.IsSet())
14   Записывает в OwnerAccountId значение SessionUpdate.OwnerAccountId.GetValue()
17 Если (SessionUpdate.SessionSettingsChanges.IsSet())
19   Обновляет SessionSettings операцией += с SessionUpdate.SessionSettingsChanges.GetValue()
24 Перебор — for (const FAccountId& Key : SessionUpdate.RemovedSessionMembers)
26   Вызывает SessionMembers.Remove(Key)
29 Вызывает SessionMembers.Append(SessionUpdate.AddedSessionMembers)
31 Возвращает *this
```

<a id="sym-545446"></a>

## UE::Online::FSessionCommon::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 34 · function

```
FString UE::Online::FSessionCommon::ToLogString() const
```

AST · строки 34–37

```
36 Возвращает FString::Printf(TEXT("ISession: SessionId [%s]"), *UE::Online::ToLogString(SessionInfo.SessionId))
```

<a id="sym-545447"></a>

## UE::Online::FSessionCommon::DumpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 39 · function

```
void UE::Online::FSessionCommon::DumpState() const
```

AST · строки 39–45

```
41 Вызывает UE_LOGF(LogOnlineServices, Log, "[ISession]")
42 Вызывает DumpMemberData()
43 Вызывает DumpSessionInfo()
44 Вызывает DumpSessionSettings()
```

<a id="sym-545448"></a>

## UE::Online::FSessionCommon::DumpMemberData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 47 · function

```
void UE::Online::FSessionCommon::DumpMemberData() const
```

AST · строки 47–56

```
49 Вызывает UE_LOGF(LogOnlineServices, Log, "OwnerAccountId [%ls]", *UE::Online::ToLogString(OwnerAccountId))
50 Вызывает UE_LOGF(LogOnlineServices, Log, "SessionMemberIdsSet:")
52 Перебор — for (const FAccountId& SessionMemberId : SessionMembers)
54   Вызывает UE_LOGF(LogOnlineServices, Log, "	[%ls]", *UE::Online::ToLogString(SessionMemberId))
```

<a id="sym-545449"></a>

## UE::Online::FSessionCommon::DumpSessionInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 58 · function

```
void UE::Online::FSessionCommon::DumpSessionInfo() const
```

AST · строки 58–67

```
60 Вызывает UE_LOGF(LogOnlineServices, Log, "SessionInfo:")
61 Вызывает UE_LOGF(LogOnlineServices, Log, "	SessionId [%ls]", *UE::Online::ToLogString(SessionInfo.SessionId))
62 Вызывает UE_LOGF(LogOnlineServices, Log, "	bAllowSanctionedPlayers [%d]", SessionInfo.bAllowSanctionedPlayers)
63 Вызывает UE_LOGF(LogOnlineServices, Log, "	bAntiCheatProtected [%d]", SessionInfo.bAntiCheatProtected)
64 Вызывает UE_LOGF(LogOnlineServices, Log, "	bIsDedicatedServerSession [%d]", SessionInfo.bIsDedicatedServerSession)
65 Вызывает UE_LOGF(LogOnlineServices, Log, "	bIsLANSession [%d]", SessionInfo.bIsLANSession)
66 Вызывает UE_LOGF(LogOnlineServices, Log, "	SessionIdOverride [%ls]", *SessionInfo.SessionIdOverride)
```

<a id="sym-545450"></a>

## UE::Online::FSessionCommon::DumpSessionSettings

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 69 · function

```
void UE::Online::FSessionCommon::DumpSessionSettings() const
```

AST · строки 69–85

```
71 Вызывает UE_LOGF(LogOnlineServices, Log, "SessionSettings:")
72 Вызывает UE_LOGF(LogOnlineServices, Log, "	bAllowNewMembers [%d]", SessionSettings.bAllowNewMembers)
73 Вызывает UE_LOGF(LogOnlineServices, Log, "	JoinPolicy [%ls]", LexToString(SessionSettings.JoinPolicy))
74 Вызывает UE_LOGF(LogOnlineServices, Log, "	NumMaxConnections [%d]", SessionSettings.NumMaxConnections)
75 Вызывает UE_LOGF(LogOnlineServices, Log, "	SchemaName [%ls]", *SessionSettings.SchemaName.ToString())
76 Вызывает UE_LOGF(LogOnlineServices, Log, "	CustomSettings:")
78 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : SessionSettings.CustomSettings)
80   Вызывает UE_LOGF(LogOnlineServices, Log, "		Key: [%ls]", *Entry.Key.ToString())
81   Вызывает UE_LOGF(LogOnlineServices, Log, "		Value:	Visibility [%ls]", LexToString(Entry.Value.Visibility))
82   Вызывает UE_LOGF(LogOnlineServices, Log, "				ID [%d]", Entry.Value.ID)
83   Вызывает UE_LOGF(LogOnlineServices, Log, "				Data [%ls]", *LexToString(Entry.Value.Data))
```

<a id="sym-545451"></a>

## UE::Online::FSessionInviteCommon::FSessionInviteCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 89 · function

```
UE::Online::FSessionInviteCommon::FSessionInviteCommon(const FAccountId & InRecipientId,const FAccountId & InSenderId,const FSessionInviteId & InInviteId,const FOnlineSessionId & InSessionId)
```

AST · строки 89–96

```
90 Инициализирует — : RecipientId(InRecipientId) , SenderId(InSenderId) , InviteId(InInviteId) , SessionId(InSessionId)
94 Пустое тело функции.
```

<a id="sym-545452"></a>

## UE::Online::FSessionInviteCommon::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 98 · function

```
FString UE::Online::FSessionInviteCommon::ToLogString() const
```

AST · строки 98–102

```
100 Возвращает FString::Printf(TEXT("ISessionInvite: RecipientId [%s], SenderId [%s], InviteId [%s], SessionId [%s]"), *UE::Online::ToLogString(RecipientId),*UE::Online::ToLogString(SenderId), *UE::Online::ToLogString(InviteId), *UE::Online::ToLogString(SessionId))
```

<a id="sym-545453"></a>

## UE::Online::FSessionsCommon::FSessionsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 106 · function

```
UE::Online::FSessionsCommon::FSessionsCommon(FOnlineServicesCommon & InServices)
```

AST · строки 106–109

```
107 Инициализирует — : TOnlineComponent(TEXT("Sessions"), InServices)
108 Пустое тело функции.
```

<a id="sym-545454"></a>

## UE::Online::FSessionsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 111 · function

```
void UE::Online::FSessionsCommon::Initialize()
```

AST · строки 111–114

```
113 Вызывает TOnlineComponent<ISessions>::Initialize()
```

<a id="sym-545455"></a>

## UE::Online::FSessionsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 116 · function

```
void UE::Online::FSessionsCommon::RegisterCommands()
```

AST · строки 116–140

```
118 Вызывает TOnlineComponent<ISessions>::RegisterCommands()
120 Вызывает RegisterCommand(&FSessionsCommon::GetAllSessions)
121 Вызывает RegisterCommand(&FSessionsCommon::GetSessionByName)
122 Вызывает RegisterCommand(&FSessionsCommon::GetSessionName)
123 Вызывает RegisterCommand(&FSessionsCommon::GetSessionById)
124 Вызывает RegisterCommand(&FSessionsCommon::GetPresenceSession)
125 Вызывает RegisterCommand(&FSessionsCommon::IsPresenceSession)
126 Вызывает RegisterCommand(&FSessionsCommon::SetPresenceSession)
127 Вызывает RegisterCommand(&FSessionsCommon::ClearPresenceSession)
128 Вызывает RegisterCommand(&FSessionsCommon::CreateSession)
129 Вызывает RegisterCommand(&FSessionsCommon::UpdateSessionSettings)
130 Вызывает RegisterCommand(&FSessionsCommon::LeaveSession)
131 Вызывает RegisterCommand(&FSessionsCommon::FindSessions)
132 Вызывает RegisterCommand(&FSessionsCommon::StartMatchmaking)
133 Вызывает RegisterCommand(&FSessionsCommon::JoinSession)
134 Вызывает RegisterCommand(&FSessionsCommon::AddSessionMember)
135 Вызывает RegisterCommand(&FSessionsCommon::RemoveSessionMember)
136 Вызывает RegisterCommand(&FSessionsCommon::SendSessionInvite)
137 Вызывает RegisterCommand(&FSessionsCommon::GetSessionInviteById)
138 Вызывает RegisterCommand(&FSessionsCommon::GetAllSessionInvites)
139 Вызывает RegisterCommand(&FSessionsCommon::RejectSessionInvite)
```

<a id="sym-545456"></a>

## UE::Online::FSessionsCommon::GetAllSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 158 · function

```
TOnlineResult<FGetAllSessions> UE::Online::FSessionsCommon::GetAllSessions(FGetAllSessions::Params && Params) const
```

AST с фрагментами · строки 158–176

```
160 Операция — CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FGetAllSessions) TArray<TSharedRef<const ISession>> Sessions
164 Если (const TArray<FName>* UserSessions = NamedSessionUserMap.Find(Params.LocalAccountId))
166   Перебор — for (const FName& SessionName : *UserSessions)
168     Объявляет — const FOnlineSessionId& SessionId = LocalSessionsByName.FindChecked(SessionName);
169     Объявляет — const TSharedRef<FSessionCommon>& Session = AllSessionsById.FindChecked(SessionId);
171     Вызывает Sessions.Add(Session)
175 Возвращает TOnlineResult<FGetAllSessions>({ MoveTemp(Sessions) })
```

<a id="sym-545457"></a>

## UE::Online::FSessionsCommon::GetSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 178 · function

```
TOnlineResult<FGetSessionByName> UE::Online::FSessionsCommon::GetSessionByName(FGetSessionByName::Params && Params) const
```

AST · строки 178–189

```
180 Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.LocalName });
181 Если (GetMutableSessionByNameResult.IsOk())
183   Возвращает TOnlineResult<FGetSessionByName>({ GetMutableSessionByNameResult.GetOkValue().Session })
185 Иначе
187   Возвращает TOnlineResult<FGetSessionByName>(GetMutableSessionByNameResult.GetErrorValue())
```

<a id="sym-545458"></a>

## UE::Online::FSessionsCommon::GetSessionName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 191 · function

```
TOnlineResult<FGetSessionName> UE::Online::FSessionsCommon::GetSessionName(FGetSessionName::Params && Params) const
```

AST · строки 191–201

```
193 Если (const FName* SessionName = LocalSessionsByName.FindKey(Params.SessionId))
195   Возвращает TOnlineResult<FGetSessionName>({ *SessionName })
197 Иначе
199   Возвращает TOnlineResult<FGetSessionName>(Errors::NotFound())
```

<a id="sym-545459"></a>

## UE::Online::FSessionsCommon::GetSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 204 · function

```
TOnlineResult<FGetSessionById> UE::Online::FSessionsCommon::GetSessionById(FGetSessionById::Params && Params) const
```

AST · строки 204–215

```
206 Объявляет — TOnlineResult<FGetMutableSessionById> GetMutableSessionByIdResult = GetMutableSessionById({ Params.SessionId });
207 Если (GetMutableSessionByIdResult.IsOk())
209   Возвращает TOnlineResult<FGetSessionById>({ GetMutableSessionByIdResult.GetOkValue().Session })
211 Иначе
213   Возвращает TOnlineResult<FGetSessionById>(GetMutableSessionByIdResult.GetErrorValue())
```

<a id="sym-545460"></a>

## UE::Online::FSessionsCommon::GetPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 217 · function

```
TOnlineResult<FGetPresenceSession> UE::Online::FSessionsCommon::GetPresenceSession(FGetPresenceSession::Params && Params) const
```

AST · строки 217–230

```
219 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FGetPresenceSession)
221 Если (const FOnlineSessionId* PresenceSessionId = PresenceSessionsUserMap.Find(Params.LocalAccountId))
223   Возвращает TOnlineResult<FGetPresenceSession>({ AllSessionsById.FindChecked(*PresenceSessionId) })
225 Иначе
227   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No data found for user [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
228   Возвращает TOnlineResult<FGetPresenceSession>({ Errors::InvalidState() })
```

<a id="sym-545461"></a>

## UE::Online::FSessionsCommon::IsPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 232 · function

```
TOnlineResult<FIsPresenceSession> UE::Online::FSessionsCommon::IsPresenceSession(FIsPresenceSession::Params && Params) const
```

AST с фрагментами · строки 232–246

```
234 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FIsPresenceSession)
235 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionId, FIsPresenceSession)
237 Если (const FOnlineSessionId* PresenceSessionId = PresenceSessionsUserMap.Find(Params.LocalAccountId))
239   Возвращает TOnlineResult<FIsPresenceSession>(FIsPresenceSession::Result{ Params.SessionId == (*PresenceSessionId) })
241 Иначе
243   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No data found for user [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
244   Возвращает TOnlineResult<FIsPresenceSession>({ Errors::InvalidState() })
```

<a id="sym-545462"></a>

## UE::Online::FSessionsCommon::SetPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 248 · function

```
TOnlineResult<FSetPresenceSession> UE::Online::FSessionsCommon::SetPresenceSession(FSetPresenceSession::Params && Params)
```

AST · строки 248–251

```
250 Возвращает SetPresenceSessionImpl(MoveTemp(Params))
```

<a id="sym-545463"></a>

## UE::Online::FSessionsCommon::ClearPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 253 · function

```
TOnlineResult<FClearPresenceSession> UE::Online::FSessionsCommon::ClearPresenceSession(FClearPresenceSession::Params && Params)
```

AST · строки 253–256

```
255 Возвращает ClearPresenceSessionImpl(MoveTemp(Params))
```

<a id="sym-545464"></a>

## UE::Online::FSessionsCommon::SetPresenceSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 258 · function

```
TOnlineResult<FSetPresenceSession> UE::Online::FSessionsCommon::SetPresenceSessionImpl(FSetPresenceSession::Params && Params)
```

AST с фрагментами · строки 258–267

```
260 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FSetPresenceSession)
261 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionId, FSetPresenceSession)
263 Объявляет — FOnlineSessionId& PresenceSessionId = PresenceSessionsUserMap.FindOrAdd(Params.LocalAccountId);
264 Записывает в PresenceSessionId значение Params.SessionId
266 Возвращает TOnlineResult<FSetPresenceSession>(FSetPresenceSession::Result{ })
```

<a id="sym-545465"></a>

## UE::Online::FSessionsCommon::ClearPresenceSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 269 · function

```
TOnlineResult<FClearPresenceSession> UE::Online::FSessionsCommon::ClearPresenceSessionImpl(FClearPresenceSession::Params && Params)
```

AST · строки 269–276

```
271 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FClearPresenceSession)
273 Вызывает PresenceSessionsUserMap.Remove(Params.LocalAccountId)
275 Возвращает TOnlineResult<FClearPresenceSession>(FClearPresenceSession::Result{ })
```

<a id="sym-545466"></a>

## UE::Online::FSessionsCommon::GetMutableSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 278 · function

```
TOnlineResult<FGetMutableSessionByName> UE::Online::FSessionsCommon::GetMutableSessionByName(FGetMutableSessionByName::Params && Params) const
```

AST с фрагментами · строки 278–293

```
280 Вызывает CHECK_PARAMS_FNAME(Params.LocalName, FGetMutableSessionByName)
282 Если (const FOnlineSessionId* SessionId = LocalSessionsByName.Find(Params.LocalName))
284   Вызывает check(AllSessionsById.Contains(*SessionId))
286   Возвращает TOnlineResult<FGetMutableSessionByName>({ AllSessionsById.FindChecked(*SessionId) })
288 Иначе
290   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No session found for name [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *Params.LocalName.ToString())
291   Возвращает TOnlineResult<FGetMutableSessionByName>(Errors::NotFound())
```

<a id="sym-545467"></a>

## UE::Online::FSessionsCommon::GetMutableSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 295 · function

```
TOnlineResult<FGetMutableSessionById> UE::Online::FSessionsCommon::GetMutableSessionById(FGetMutableSessionById::Params && Params) const
```

AST с фрагментами · строки 295–307

```
297 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionId, FGetMutableSessionById)
298 Если (const TSharedRef<FSessionCommon>* FoundSession = AllSessionsById.Find(Params.SessionId))
300   Возвращает TOnlineResult<FGetMutableSessionById>({ *FoundSession })
302 Иначе
304   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No session found for id [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
305   Возвращает TOnlineResult<FGetMutableSessionById>(Errors::NotFound())
```

<a id="sym-545468"></a>

## UE::Online::FSessionsCommon::GetSessionInviteById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 309 · function

```
TOnlineResult<FGetSessionInviteById> UE::Online::FSessionsCommon::GetSessionInviteById(FGetSessionInviteById::Params && Params)
```

AST с фрагментами · строки 309–331

```
311 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FGetSessionInviteById)
312 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionInviteId, FGetSessionInviteById)
314 Если (const TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(Params.LocalAccountId))
316   Если (const TSharedRef<FSessionInviteCommon>* SessionInvite = UserMap->Find(Params.SessionInviteId))
318     Возвращает TOnlineResult<FGetSessionInviteById>({ *SessionInvite })
320   Иначе
322     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No invite found for invite id [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionInviteId))
323     Возвращает TOnlineResult<FGetSessionInviteById>(Errors::NotFound())
326 Иначе
328   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No invite data found for account id [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
329   Возвращает TOnlineResult<FGetSessionInviteById>(Errors::InvalidState())
```

<a id="sym-545469"></a>

## UE::Online::FSessionsCommon::GetAllSessionInvites

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 333 · function

```
TOnlineResult<FGetAllSessionInvites> UE::Online::FSessionsCommon::GetAllSessionInvites(FGetAllSessionInvites::Params && Params)
```

AST с фрагментами · строки 333–348

```
335 Операция — CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId, FGetAllSessionInvites) TArray<TSharedRef<const ISessionInvite>> SessionInvites
339 Если (const TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(Params.LocalAccountId))
341   Перебор — for (const TPair<FSessionInviteId, TSharedRef<FSessionInviteCommon>>& Entry : *UserMap)
343     Вызывает SessionInvites.Add(Entry.Value)
347 Возвращает TOnlineResult<FGetAllSessionInvites>({ MoveTemp(SessionInvites) })
```

<a id="sym-545470"></a>

## UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 378 · function

```
TOnlineAsyncOpHandle<MethodStruct> UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod(typename MethodStruct::Params && Params,TFuture<TOnlineResult<MethodStruct>> (FSessionsCommon::* ImplFunc)(const typename MethodStruct::Params & Params),bool bUseParallelQueue)
```

AST с фрагментами · строки 378–421

```
380 Объявляет — TOnlineAsyncOpRef<MethodStruct> Op = GetOp<MethodStruct>(MoveTemp(Params));
381 Объявляет — const typename MethodStruct::Params& OpParams = Op->GetParams();
383 Если (TOptional<FOnlineError> ParamsCheck = CheckParams(OpParams))
385   Вызывает Op->SetError(MoveTemp(ParamsCheck.GetValue()))
386   Возвращает Op->GetHandle()
389 Вызывает Op->Then([this, WeakThis = AsWeak(), ImplFunc](TOnlineAsyncOp<MethodStruct>& Op) { if (TSharedPtr<ISessions> StrongThis = WeakThis.Pin()) { const typename MethodStruct::Params& OpParams = Op.GetParams(); if (TOptional<FOnlineError> StateCheck = CheckState(Op.GetParams())) { Op.SetError(MoveTemp(StateCheck.GetValue())); return; } (this->*ImplFunc)(OpParams) .Next([WeakOp = Op.AsWeak()](const TOnlineResult<MethodStruct>& Result) { if (TOnlineAsyncOpPtr<MethodStruct> StrongOp = WeakOp.Pin()) { if (Result.IsOk()) { StrongOp->SetResult(typename MethodStruct::Result(Result.GetOkValue())); } else { StrongOp->SetError(FOnlineError(Result.GetErrorValue())); } } }); } }) .Enqueue(bUseParallelQueue ? Services.GetParallelQueue() : GetSerialQueue())
420 Возвращает Op->GetHandle()
```

<a id="sym-545471"></a>

## UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod::__anon5944e2520102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 390 · function

```
UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod::__anon5944e2520102(TOnlineAsyncOp<MethodStruct>& Op)
```

Лямбда AST с фрагментами · строки 390–417

```
389 Захват лямбды — [this, WeakThis = AsWeak(), ImplFunc]
391 Если (TSharedPtr<ISessions> StrongThis = WeakThis.Pin())
393   Объявляет — const typename MethodStruct::Params& OpParams = Op.GetParams();
395   Если (TOptional<FOnlineError> StateCheck = CheckState(Op.GetParams()))
397     Вызывает Op.SetError(MoveTemp(StateCheck.GetValue()))
398     Завершает вызов без значения
401   Вызывает (this->*ImplFunc)(OpParams) .Next([WeakOp = Op.AsWeak()](const TOnlineResult<MethodStruct>& Result) { if (TOnlineAsyncOpPtr<MethodStruct> StrongOp = WeakOp.Pin()) { if (Result.IsOk()) { StrongOp->SetResult(typename MethodStruct::Result(Result.GetOkValue())); } else { StrongOp->SetError(FOnlineError(Result.GetErrorValue())); } } })
```

<a id="sym-545472"></a>

## UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod::__anon5944e2520102::__anon5944e2520202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 403 · function

```
UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod::__anon5944e2520102::__anon5944e2520202(const TOnlineResult<MethodStruct>& Result)
```

Лямбда AST с фрагментами · строки 403–415

```
402 Захват лямбды — [WeakOp = Op.AsWeak()]
404 Если (TOnlineAsyncOpPtr<MethodStruct> StrongOp = WeakOp.Pin())
406   Если (Result.IsOk())
408     Вызывает StrongOp->SetResult(typename MethodStruct::Result(Result.GetOkValue()))
410   Иначе
412     Вызывает StrongOp->SetError(FOnlineError(Result.GetErrorValue()))
```

<a id="sym-545473"></a>

## UE::Online::FSessionsCommon::CreateSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 425 · function

```
TOnlineAsyncOpHandle<FCreateSession> UE::Online::FSessionsCommon::CreateSession(FCreateSession::Params && Params)
```

AST · строки 425–428

```
427 Возвращает ExecuteAsyncSessionsMethod<FCreateSession>(MoveTemp(Params), &FSessionsCommon::CreateSessionImpl)
```

<a id="sym-545474"></a>

## UE::Online::FSessionsCommon::CreateSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 430 · function

```
TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsCommon::CreateSessionImpl(const FCreateSession::Params & Params)
```

AST · строки 430–433

```
432 Возвращает MakeFulfilledPromise<TOnlineResult<FCreateSession>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545475"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 435 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FCreateSession::Params & Params) const
```

AST с фрагментами · строки 435–455

```
437 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
438 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
439 Вызывает CHECK_PARAMS_FNAME(Params.SessionSettings.SchemaName)
441 Если (Params.SessionSettings.NumMaxConnections == 0)
443   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] NumMaxConnections invalid, can't be 0.", UTF8_TO_TCHAR(__FUNCTION__))
444   Возвращает Errors::InvalidParams()
447 Объявляет — TArray<FSchemaAttributeId> AttributeIds;
448 Вызывает Params.SessionSettings.CustomSettings.GenerateKeyArray(AttributeIds)
449 Перебор — for (const FSchemaAttributeId& AttributeId : AttributeIds)
451   Вызывает CHECK_PARAMS_FNAME(AttributeId)
454 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545476"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 457 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FCreateSession::Params & Params) const
```

AST · строки 457–480

```
459 Объявляет — TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName });
460 Если (GetSessionByNameResult.IsOk())
462   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Another session with the name [%ls] already exists.", UTF8_TO_TCHAR(__FUNCTION__), *Params.SessionName.ToString())
463   Возвращает TOptional<FOnlineError>(Errors::InvalidState())
466 Если (Params.bPresenceEnabled)
468   Перебор — for (const TPair<FName, FOnlineSessionId>& Entry : LocalSessionsByName)
470     Объявляет — TOnlineResult<FGetPresenceSession> GetPresenceSessionResult = GetPresenceSession({ Params.LocalAccountId });
471     Если (GetPresenceSessionResult.IsOk())
473       Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Could not create session with bPresenceEnabled set to true when another already exists [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *Entry.Key.ToString())
474       Возвращает Errors::InvalidState()
479 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545477"></a>

## UE::Online::FSessionsCommon::UpdateSessionSettings

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 484 · function

```
TOnlineAsyncOpHandle<FUpdateSessionSettings> UE::Online::FSessionsCommon::UpdateSessionSettings(FUpdateSessionSettings::Params && Params)
```

AST · строки 484–487

```
486 Возвращает ExecuteAsyncSessionsMethod<FUpdateSessionSettings>(MoveTemp(Params), &FSessionsCommon::UpdateSessionSettingsImpl)
```

<a id="sym-545478"></a>

## UE::Online::FSessionsCommon::UpdateSessionSettingsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 489 · function

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsCommon::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

AST · строки 489–492

```
491 Возвращает MakeFulfilledPromise<TOnlineResult<FUpdateSessionSettings>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545479"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 494 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FUpdateSessionSettings::Params & Params) const
```

AST с фрагментами · строки 494–526

```
496 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
497 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
499 Если (Params.Mutations.SchemaName.IsSet())
501   Вызывает CHECK_PARAMS_FNAME(Params.Mutations.SchemaName.GetValue())
504 Если (Params.Mutations.NumMaxConnections.IsSet())
506   Если (Params.Mutations.NumMaxConnections.GetValue() == 0)
508     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] NumMaxConnections invalid, can't be 0.", UTF8_TO_TCHAR(__FUNCTION__))
509     Возвращает Errors::InvalidParams()
513 Объявляет — TArray<FSchemaAttributeId> UpdatedAttributeIds;
514 Вызывает Params.Mutations.UpdatedCustomSettings.GenerateKeyArray(UpdatedAttributeIds)
515 Перебор — for (const FSchemaAttributeId& UpdatedAttributeId : UpdatedAttributeIds)
517   Вызывает CHECK_PARAMS_FNAME(UpdatedAttributeId)
520 Перебор — for (const FSchemaAttributeId& RemovedAttributeId : Params.Mutations.RemovedCustomSettings)
522   Вызывает CHECK_PARAMS_FNAME(RemovedAttributeId)
525 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545480"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 528 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FUpdateSessionSettings::Params & Params) const
```

AST с фрагментами · строки 528–533

```
530 Вызывает CHECK_STATE_EXISTING_SESSION_NAME(Params.SessionName)
532 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545481"></a>

## UE::Online::FSessionsCommon::LeaveSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 537 · function

```
TOnlineAsyncOpHandle<FLeaveSession> UE::Online::FSessionsCommon::LeaveSession(FLeaveSession::Params && Params)
```

AST · строки 537–540

```
539 Возвращает ExecuteAsyncSessionsMethod<FLeaveSession>(MoveTemp(Params), &FSessionsCommon::LeaveSessionImpl)
```

<a id="sym-545482"></a>

## UE::Online::FSessionsCommon::LeaveSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 542 · function

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsCommon::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

AST · строки 542–545

```
544 Возвращает MakeFulfilledPromise<TOnlineResult<FLeaveSession>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545483"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 547 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FLeaveSession::Params & Params) const
```

AST с фрагментами · строки 547–553

```
549 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
550 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
552 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545484"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 555 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FLeaveSession::Params & Params) const
```

AST с фрагментами · строки 555–560

```
557 Вызывает CHECK_STATE_EXISTING_SESSION_NAME(Params.SessionName)
559 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545485"></a>

## UE::Online::FSessionsCommon::FindSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 564 · function

```
TOnlineAsyncOpHandle<FFindSessions> UE::Online::FSessionsCommon::FindSessions(FFindSessions::Params && Params)
```

AST · строки 564–567

```
566 Возвращает ExecuteAsyncSessionsMethod<FFindSessions>(MoveTemp(Params), &FSessionsCommon::FindSessionsImpl, true)
```

<a id="sym-545486"></a>

## UE::Online::FSessionsCommon::FindSessionsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 569 · function

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsCommon::FindSessionsImpl(const FFindSessions::Params & Params)
```

AST · строки 569–572

```
571 Возвращает MakeFulfilledPromise<TOnlineResult<FFindSessions>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545487"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 574 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FFindSessions::Params & Params) const
```

AST с фрагментами · строки 574–600

```
576 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
578 Если (Params.MaxResults == 0)
580   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] MaxResults can't be 0", UTF8_TO_TCHAR(__FUNCTION__))
581   Возвращает TOptional<FOnlineError>(Errors::InvalidParams())
584 Перебор — for (const FFindSessionsSearchFilter& Filter : Params.Filters)
586   Вызывает CHECK_PARAMS_FNAME(Filter.Key)
589 Если (Params.SessionId.IsSet())
591   Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionId.GetValue())
594 Если (Params.TargetUser.IsSet())
596   Вызывает CHECK_PARAMS_ID_HANDLE(Params.TargetUser.GetValue())
599 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545488"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 602 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FFindSessions::Params & Params) const
```

AST · строки 602–611

```
604 Если (CurrentSessionSearchPromisesUserMap.Contains(Params.LocalAccountId))
606   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Search already in progress", UTF8_TO_TCHAR(__FUNCTION__))
607   Возвращает Errors::AlreadyPending()
610 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545489"></a>

## UE::Online::FSessionsCommon::StartMatchmaking

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 615 · function

```
TOnlineAsyncOpHandle<FStartMatchmaking> UE::Online::FSessionsCommon::StartMatchmaking(FStartMatchmaking::Params && Params)
```

AST · строки 615–618

```
617 Возвращает ExecuteAsyncSessionsMethod<FStartMatchmaking>(MoveTemp(Params), &FSessionsCommon::StartMatchmakingImpl)
```

<a id="sym-545490"></a>

## UE::Online::FSessionsCommon::StartMatchmakingImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 620 · function

```
TFuture<TOnlineResult<FStartMatchmaking>> UE::Online::FSessionsCommon::StartMatchmakingImpl(const FStartMatchmaking::Params & Params)
```

AST · строки 620–623

```
622 Возвращает MakeFulfilledPromise<TOnlineResult<FStartMatchmaking>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545491"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 625 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FStartMatchmaking::Params & Params) const
```

AST с фрагментами · строки 625–638

```
627 Если (TOptional<FOnlineError> Result = CheckParams(Params.SessionCreationParameters))
629   Возвращает Result
632 Перебор — for (const FFindSessionsSearchFilter& Filter : Params.SessionSearchFilters)
634   Вызывает CHECK_PARAMS_FNAME(Filter.Key)
637 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545492"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 640 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FStartMatchmaking::Params & Params) const
```

AST · строки 640–648

```
642 Если (TOptional<FOnlineError> Result = CheckState(Params.SessionCreationParameters))
644   Возвращает Result
647 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545493"></a>

## UE::Online::FSessionsCommon::JoinSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 652 · function

```
TOnlineAsyncOpHandle<FJoinSession> UE::Online::FSessionsCommon::JoinSession(FJoinSession::Params && Params)
```

AST · строки 652–655

```
654 Возвращает ExecuteAsyncSessionsMethod<FJoinSession>(MoveTemp(Params), &FSessionsCommon::JoinSessionImpl)
```

<a id="sym-545494"></a>

## UE::Online::FSessionsCommon::JoinSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 657 · function

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsCommon::JoinSessionImpl(const FJoinSession::Params & Params)
```

AST · строки 657–660

```
659 Возвращает MakeFulfilledPromise<TOnlineResult<FJoinSession>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545495"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 662 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FJoinSession::Params & Params) const
```

AST с фрагментами · строки 662–669

```
664 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
665 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionId)
666 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
668 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545496"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 671 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FJoinSession::Params & Params) const
```

AST · строки 671–720

```
673 Объявляет — TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName });
674 Если (GetSessionByNameResult.IsOk())
676   Если (GetSessionByNameResult.GetOkValue().Session->GetSessionId() != Params.SessionId)
678     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Another session with the name [%ls] already exists.", UTF8_TO_TCHAR(__FUNCTION__), *Params.SessionName.ToString())
679     Возвращает TOptional<FOnlineError>(Errors::InvalidState())
683 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
684 Если (GetSessionByIdResult.IsError())
686   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Session [%ls] not found. Please call FindSessions to get an updated list of available sessions. Invites should be cached before joining ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
687   Возвращает TOptional<FOnlineError>(GetSessionByIdResult.GetErrorValue())
690 Объявляет — TSharedRef<const ISession> FoundSession = GetSessionByIdResult.GetOkValue().Session;
692 Объявляет — const FSessionSettings& SessionSettings = FoundSession->GetSessionSettings();
694 Если (FoundSession->GetSessionMembers().Contains(Params.LocalAccountId))
696   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] User [%ls] already in session [%ls]", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId), *ToLogString(Params.SessionId))
697   Возвращает TOptional<FOnlineError>(Errors::AccessDenied())
700 Если (!FoundSession->IsJoinable())
702   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Session [%ls] not joinable ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
703   Возвращает TOptional<FOnlineError>(Errors::AccessDenied())
706 Если (Params.bPresenceEnabled)
708   Перебор — for (const TPair<FName, FOnlineSessionId>& Entry : LocalSessionsByName)
710     Объявляет — TOnlineResult<FGetPresenceSession> GetPresenceSessionResult = GetPresenceSession({ Params.LocalAccountId });
711     Если (GetPresenceSessionResult.IsOk())
713       Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] Could not join session with bPresenceEnabled set to true when another presence session already exists [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *Entry.Key.ToString())
714       Возвращает TOptional<FOnlineError>(Errors::InvalidState())
719 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545497"></a>

## UE::Online::FSessionsCommon::AddSessionMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 724 · function

```
TOnlineAsyncOpHandle<FAddSessionMember> UE::Online::FSessionsCommon::AddSessionMember(FAddSessionMember::Params && Params)
```

AST · строки 724–727

```
726 Возвращает ExecuteAsyncSessionsMethod<FAddSessionMember>(MoveTemp(Params), &FSessionsCommon::AddSessionMemberImpl)
```

<a id="sym-545498"></a>

## UE::Online::FSessionsCommon::AddSessionMemberImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 729 · function

```
TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsCommon::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

AST · строки 729–737

```
731 Объявляет — TPromise<TOnlineResult<FAddSessionMember>> Promise;
732 Объявляет — TFuture<TOnlineResult<FAddSessionMember>> Future = Promise.GetFuture();
734 Вызывает Promise.EmplaceValue(AddSessionMemberInternal(Params))
736 Возвращает Future
```

<a id="sym-545499"></a>

## UE::Online::FSessionsCommon::AddSessionMemberInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 739 · function

```
TOnlineResult<FAddSessionMember> UE::Online::FSessionsCommon::AddSessionMemberInternal(const FAddSessionMember::Params & Params)
```

AST · строки 739–754

```
741 Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName });
742 Если (GetMutableSessionByNameResult.IsError())
744   Возвращает TOnlineResult<FAddSessionMember>(GetMutableSessionByNameResult.GetErrorValue())
747 Объявляет — TSharedRef<FSessionCommon> FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
749 Объявляет — FSessionSettings& SessionSettings = FoundSession->SessionSettings;
751 Вызывает FoundSession->SessionMembers.Emplace(Params.LocalAccountId)
753 Возвращает TOnlineResult<FAddSessionMember>()
```

<a id="sym-545500"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 756 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FAddSessionMember::Params & Params) const
```

AST с фрагментами · строки 756–762

```
758 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
759 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
761 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545501"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 764 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FAddSessionMember::Params & Params) const
```

AST с фрагментами · строки 764–769

```
766 Вызывает CHECK_STATE_EXISTING_SESSION_NAME(Params.SessionName)
768 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545502"></a>

## UE::Online::FSessionsCommon::RemoveSessionMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 773 · function

```
TOnlineAsyncOpHandle<FRemoveSessionMember> UE::Online::FSessionsCommon::RemoveSessionMember(FRemoveSessionMember::Params && Params)
```

AST · строки 773–776

```
775 Возвращает ExecuteAsyncSessionsMethod<FRemoveSessionMember>(MoveTemp(Params), &FSessionsCommon::RemoveSessionMemberImpl)
```

<a id="sym-545503"></a>

## UE::Online::FSessionsCommon::RemoveSessionMemberImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 778 · function

```
TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsCommon::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

AST · строки 778–786

```
780 Объявляет — TPromise<TOnlineResult<FRemoveSessionMember>> Promise;
781 Объявляет — TFuture<TOnlineResult<FRemoveSessionMember>> Future = Promise.GetFuture();
783 Вызывает Promise.EmplaceValue(RemoveSessionMemberInternal(Params))
785 Возвращает Future
```

<a id="sym-545504"></a>

## UE::Online::FSessionsCommon::RemoveSessionMemberInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 788 · function

```
TOnlineResult<FRemoveSessionMember> UE::Online::FSessionsCommon::RemoveSessionMemberInternal(const FRemoveSessionMember::Params & Params)
```

AST · строки 788–803

```
790 Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName });
791 Если (GetMutableSessionByNameResult.IsError())
793   Возвращает TOnlineResult<FRemoveSessionMember>(GetMutableSessionByNameResult.GetErrorValue())
796 Объявляет — TSharedRef<FSessionCommon> FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
798 Объявляет — FSessionSettings& SessionSettings = FoundSession->SessionSettings;
800 Вызывает FoundSession->SessionMembers.Remove(Params.LocalAccountId)
802 Возвращает TOnlineResult<FRemoveSessionMember>()
```

<a id="sym-545505"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 805 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FRemoveSessionMember::Params & Params) const
```

AST с фрагментами · строки 805–811

```
807 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
808 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
810 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545506"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 813 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FRemoveSessionMember::Params & Params) const
```

AST с фрагментами · строки 813–818

```
815 Вызывает CHECK_STATE_EXISTING_SESSION_NAME(Params.SessionName)
817 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545507"></a>

## UE::Online::FSessionsCommon::SendSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 822 · function

```
TOnlineAsyncOpHandle<FSendSessionInvite> UE::Online::FSessionsCommon::SendSessionInvite(FSendSessionInvite::Params && Params)
```

AST · строки 822–825

```
824 Возвращает ExecuteAsyncSessionsMethod<FSendSessionInvite>(MoveTemp(Params), &FSessionsCommon::SendSessionInviteImpl)
```

<a id="sym-545508"></a>

## UE::Online::FSessionsCommon::SendSessionInviteImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 827 · function

```
TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsCommon::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

AST · строки 827–830

```
829 Возвращает MakeFulfilledPromise<TOnlineResult<FSendSessionInvite>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545509"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 832 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FSendSessionInvite::Params & Params) const
```

AST с фрагментами · строки 832–849

```
834 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
835 Вызывает CHECK_PARAMS_FNAME(Params.SessionName)
837 Если (Params.TargetUsers.IsEmpty())
839   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] TargetUsers array is empty", UTF8_TO_TCHAR(__FUNCTION__))
840   Возвращает TOptional<FOnlineError>(Errors::InvalidParams())
843 Перебор — for (const FAccountId& TargetUser : Params.TargetUsers)
845   Вызывает CHECK_PARAMS_ID_HANDLE(TargetUser)
848 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545510"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 851 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FSendSessionInvite::Params & Params) const
```

AST с фрагментами · строки 851–856

```
853 Вызывает CHECK_STATE_EXISTING_SESSION_NAME(Params.SessionName)
855 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545511"></a>

## UE::Online::FSessionsCommon::RejectSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 860 · function

```
TOnlineAsyncOpHandle<FRejectSessionInvite> UE::Online::FSessionsCommon::RejectSessionInvite(FRejectSessionInvite::Params && Params)
```

AST · строки 860–863

```
862 Возвращает ExecuteAsyncSessionsMethod<FRejectSessionInvite>(MoveTemp(Params), &FSessionsCommon::RejectSessionInviteImpl)
```

<a id="sym-545512"></a>

## UE::Online::FSessionsCommon::RejectSessionInviteImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 865 · function

```
TFuture<TOnlineResult<FRejectSessionInvite>> UE::Online::FSessionsCommon::RejectSessionInviteImpl(const FRejectSessionInvite::Params & Params)
```

AST · строки 865–868

```
867 Возвращает MakeFulfilledPromise<TOnlineResult<FRejectSessionInvite>>(Errors::NotImplemented()).GetFuture()
```

<a id="sym-545513"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 870 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FRejectSessionInvite::Params & Params) const
```

AST с фрагментами · строки 870–876

```
872 Вызывает CHECK_PARAMS_ID_HANDLE(Params.LocalAccountId)
873 Вызывает CHECK_PARAMS_ID_HANDLE(Params.SessionInviteId)
875 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545514"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 878 · function

```
TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FRejectSessionInvite::Params & Params) const
```

AST · строки 878–895

```
880 Если (const TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(Params.LocalAccountId))
882   Если (!UserMap->Contains(Params.SessionInviteId))
884     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No invite found for invite id [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionInviteId))
885     Возвращает TOptional<FOnlineError>(Errors::NotFound())
888 Иначе
890   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] No invite data found for account id [%ls].", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
891   Возвращает TOptional<FOnlineError>(Errors::InvalidState())
894 Возвращает TOptional<FOnlineError>()
```

<a id="sym-545515"></a>

## UE::Online::FSessionsCommon::OnSessionCreated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 902 · function

```
TOnlineEvent<void (const FSessionCreated &)> UE::Online::FSessionsCommon::OnSessionCreated()
```

AST · строки 902–905

```
904 Возвращает SessionEvents.OnSessionCreated
```

<a id="sym-545516"></a>

## UE::Online::FSessionsCommon::OnSessionJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 907 · function

```
TOnlineEvent<void (const FSessionJoined &)> UE::Online::FSessionsCommon::OnSessionJoined()
```

AST · строки 907–910

```
909 Возвращает SessionEvents.OnSessionJoined
```

<a id="sym-545517"></a>

## UE::Online::FSessionsCommon::OnSessionLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 912 · function

```
TOnlineEvent<void (const FSessionLeft &)> UE::Online::FSessionsCommon::OnSessionLeft()
```

AST · строки 912–915

```
914 Возвращает SessionEvents.OnSessionLeft
```

<a id="sym-545518"></a>

## UE::Online::FSessionsCommon::OnSessionUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 917 · function

```
TOnlineEvent<void (const FSessionUpdated &)> UE::Online::FSessionsCommon::OnSessionUpdated()
```

AST · строки 917–920

```
919 Возвращает SessionEvents.OnSessionUpdated
```

<a id="sym-545519"></a>

## UE::Online::FSessionsCommon::OnSessionInviteReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 922 · function

```
TOnlineEvent<void (const FSessionInviteReceived &)> UE::Online::FSessionsCommon::OnSessionInviteReceived()
```

AST · строки 922–925

```
924 Возвращает SessionEvents.OnSessionInviteReceived
```

<a id="sym-545520"></a>

## UE::Online::FSessionsCommon::OnUISessionJoinRequested

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 927 · function

```
TOnlineEvent<void (const FUISessionJoinRequested &)> UE::Online::FSessionsCommon::OnUISessionJoinRequested()
```

AST · строки 927–930

```
929 Возвращает SessionEvents.OnUISessionJoinRequested
```

<a id="sym-545521"></a>

## UE::Online::FSessionsCommon::AddSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 934 · function

```
void UE::Online::FSessionsCommon::AddSessionInvite(const TSharedRef<FSessionInviteCommon> SessionInvite,const TSharedRef<FSessionCommon> Session,const FAccountId & LocalAccountId)
```

AST · строки 934–940

```
936 Вызывает AllSessionsById.Emplace(Session->GetSessionId(), Session)
938 Объявляет — TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>& SessionInvitesMap = SessionInvitesUserMap.FindOrAdd(LocalAccountId);
939 Вызывает SessionInvitesMap.Emplace(SessionInvite->InviteId, SessionInvite)
```

<a id="sym-545522"></a>

## UE::Online::FSessionsCommon::AddSearchResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 942 · function

```
void UE::Online::FSessionsCommon::AddSearchResult(const TSharedRef<FSessionCommon> Session,const FAccountId & LocalAccountId)
```

AST · строки 942–948

```
944 Вызывает AllSessionsById.Emplace(Session->GetSessionId(), Session)
946 Объявляет — TArray<FOnlineSessionId>& SearchResults = SearchResultsUserMap.FindOrAdd(LocalAccountId);
947 Вызывает SearchResults.Add(Session->GetSessionId())
```

<a id="sym-545523"></a>

## UE::Online::FSessionsCommon::AddSessionWithReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 950 · function

```
void UE::Online::FSessionsCommon::AddSessionWithReferences(const TSharedRef<FSessionCommon> Session,const FName & SessionName,const FAccountId & LocalAccountId,bool bIsPresenceSession)
```

AST · строки 950–955

```
952 Вызывает AllSessionsById.Emplace(Session->GetSessionId(), Session)
954 Вызывает AddSessionReferences(Session->GetSessionId(), SessionName, LocalAccountId, bIsPresenceSession)
```

<a id="sym-545524"></a>

## UE::Online::FSessionsCommon::AddSessionReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 957 · function

```
void UE::Online::FSessionsCommon::AddSessionReferences(const FOnlineSessionId SessionId,const FName & SessionName,const FAccountId & LocalAccountId,bool bIsPresenceSession)
```

AST · строки 957–967

```
959 Вызывает LocalSessionsByName.Emplace(SessionName, SessionId)
961 Вызывает NamedSessionUserMap.FindOrAdd(LocalAccountId).AddUnique(SessionName)
963 Если (bIsPresenceSession)
965   Вызывает SetPresenceSessionImpl({ LocalAccountId, SessionId })
```

<a id="sym-545525"></a>

## UE::Online::FSessionsCommon::ClearSessionInvitesForSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 969 · function

```
void UE::Online::FSessionsCommon::ClearSessionInvitesForSession(const FAccountId & LocalAccountId,const FOnlineSessionId SessionId)
```

AST · строки 969–987

```
971 Если (TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(LocalAccountId))
973   Объявляет — TArray<FSessionInviteId> InviteIdsToRemove;
974   Перебор — for (const TPair<FSessionInviteId, TSharedRef<FSessionInviteCommon>>& Entry : *UserMap)
976     Если (Entry.Value->SessionId == SessionId)
978       Вызывает InviteIdsToRemove.Add(Entry.Key)
982   Перебор — for (const FSessionInviteId& InviteId : InviteIdsToRemove)
984     Вызывает UserMap->Remove(InviteId)
```

<a id="sym-545526"></a>

## UE::Online::FSessionsCommon::ClearSessionReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 989 · function

```
void UE::Online::FSessionsCommon::ClearSessionReferences(const FOnlineSessionId SessionId,const FName & SessionName,const FAccountId & LocalAccountId)
```

AST · строки 989–1004

```
991 Вызывает NamedSessionUserMap.FindChecked(LocalAccountId).Remove(SessionName)
993 Объявляет — TOnlineResult<FIsPresenceSession> IsPresenceSessionResult = IsPresenceSession({ LocalAccountId, SessionId });
994 Если (IsPresenceSessionResult.IsOk())
996   Если (IsPresenceSessionResult.GetOkValue().bIsPresenceSession)
998     Вызывает ClearPresenceSessionImpl({ LocalAccountId })
1002 Вызывает ClearSessionByName(SessionName)
1003 Вызывает ClearSessionById(SessionId)
```

<a id="sym-545527"></a>

## UE::Online::FSessionsCommon::ClearSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 1006 · function

```
void UE::Online::FSessionsCommon::ClearSessionByName(const FName & SessionName)
```

AST · строки 1006–1018

```
1008 Перебор — for (const TPair<FAccountId, TArray<FName>>& Entry : NamedSessionUserMap)
1010   Если (Entry.Value.Contains(SessionName))
1012     Завершает вызов без значения
1017 Вызывает LocalSessionsByName.Remove(SessionName)
```

<a id="sym-545528"></a>

## UE::Online::FSessionsCommon::ClearSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 1020 · function

```
void UE::Online::FSessionsCommon::ClearSessionById(const FOnlineSessionId & SessionId)
```

AST · строки 1020–1052

```
1023 Перебор — for (const TPair<FName, FOnlineSessionId>& Entry : LocalSessionsByName)
1025   Если (Entry.Value == SessionId)
1027     Завершает вызов без значения
1031 Перебор — for (const TPair<FAccountId, TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>>& Entry : SessionInvitesUserMap)
1033   Перебор — for (const TPair<FSessionInviteId, TSharedRef<FSessionInviteCommon>>& InviteMap : Entry.Value)
1035     Если (InviteMap.Value->SessionId == SessionId)
1037       Завершает вызов без значения
1042 Перебор — for (const TPair<FAccountId, TArray<FOnlineSessionId>>& Entry : SearchResultsUserMap)
1044   Если (Entry.Value.Contains(SessionId))
1046     Завершает вызов без значения
1051 Вызывает AllSessionsById.Remove(SessionId)
```

<a id="sym-545529"></a>

## UE::Online::FSessionsCommon::BuildSessionUpdate

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SessionsCommon.cpp, строка 1060 · function

```
FSessionUpdate UE::Online::FSessionsCommon::BuildSessionUpdate(const TSharedRef<FSessionCommon> & Session,const FSessionSettingsUpdate & UpdatedValues) const
```

AST с фрагментами · строки 1060–1090

```
1062 Объявляет — FSessionUpdate Result;
1064 Объявляет — FSessionSettingsChanges SessionSettingsChanges;
1066 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(SchemaName)
1067 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(NumMaxConnections)
1068 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(JoinPolicy)
1069 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(bAllowNewMembers)
1071 Вызывает SessionSettingsChanges.RemovedCustomSettings.Append(UpdatedValues.RemovedCustomSettings)
1073 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : UpdatedValues.UpdatedCustomSettings)
1075   Если (const FCustomSessionSetting* CustomSetting = Session->GetSessionSettings().CustomSettings.Find(Entry.Key))
1077     Объявляет — FCustomSessionSettingUpdate SettingUpdate = { *CustomSetting, Entry.Value };
1079     Вызывает SessionSettingsChanges.ChangedCustomSettings.Emplace(Entry.Key, SettingUpdate)
1081   Иначе
1083     Вызывает SessionSettingsChanges.AddedCustomSettings.Add(Entry)
1087 Записывает в Result.SessionSettingsChanges значение SessionSettingsChanges
1089 Возвращает Result
```

<a id="sym-545530"></a>

## UE::Online::FSocialCommon::FSocialCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 9 · function

```
UE::Online::FSocialCommon::FSocialCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("Social"), InServices)
11 Пустое тело функции.
```

<a id="sym-545531"></a>

## UE::Online::FSocialCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 14 · function

```
void UE::Online::FSocialCommon::RegisterCommands()
```

AST · строки 14–24

```
16 Вызывает RegisterCommand(&FSocialCommon::QueryFriends)
17 Вызывает RegisterCommand(&FSocialCommon::GetFriends)
18 Вызывает RegisterCommand(&FSocialCommon::SendFriendInvite)
19 Вызывает RegisterCommand(&FSocialCommon::AcceptFriendInvite)
20 Вызывает RegisterCommand(&FSocialCommon::RejectFriendInvite)
21 Вызывает RegisterCommand(&FSocialCommon::QueryBlockedUsers)
22 Вызывает RegisterCommand(&FSocialCommon::GetBlockedUsers)
23 Вызывает RegisterCommand(&FSocialCommon::BlockUser)
```

<a id="sym-545532"></a>

## UE::Online::FSocialCommon::QueryFriends

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 26 · function

```
TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialCommon::QueryFriends(FQueryFriends::Params && Params)
```

AST · строки 26–31

```
28 Объявляет — TOnlineAsyncOpRef<FQueryFriends> Operation = GetOp<FQueryFriends>(MoveTemp(Params));
29 Вызывает Operation->SetError(Errors::NotImplemented())
30 Возвращает Operation->GetHandle()
```

<a id="sym-545533"></a>

## UE::Online::FSocialCommon::GetFriends

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 33 · function

```
TOnlineResult<FGetFriends> UE::Online::FSocialCommon::GetFriends(FGetFriends::Params && Params)
```

AST · строки 33–36

```
35 Возвращает TOnlineResult<FGetFriends>(Errors::NotImplemented())
```

<a id="sym-545534"></a>

## UE::Online::FSocialCommon::SendFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 38 · function

```
TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialCommon::SendFriendInvite(FSendFriendInvite::Params && Params)
```

AST · строки 38–43

```
40 Объявляет — TOnlineAsyncOpRef<FSendFriendInvite> Operation = GetOp<FSendFriendInvite>(MoveTemp(Params));
41 Вызывает Operation->SetError(Errors::NotImplemented())
42 Возвращает Operation->GetHandle()
```

<a id="sym-545535"></a>

## UE::Online::FSocialCommon::AcceptFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 45 · function

```
TOnlineAsyncOpHandle<FAcceptFriendInvite> UE::Online::FSocialCommon::AcceptFriendInvite(FAcceptFriendInvite::Params && Params)
```

AST · строки 45–50

```
47 Объявляет — TOnlineAsyncOpRef<FAcceptFriendInvite> Operation = GetOp<FAcceptFriendInvite>(MoveTemp(Params));
48 Вызывает Operation->SetError(Errors::NotImplemented())
49 Возвращает Operation->GetHandle()
```

<a id="sym-545536"></a>

## UE::Online::FSocialCommon::RejectFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 52 · function

```
TOnlineAsyncOpHandle<FRejectFriendInvite> UE::Online::FSocialCommon::RejectFriendInvite(FRejectFriendInvite::Params && Params)
```

AST · строки 52–57

```
54 Объявляет — TOnlineAsyncOpRef<FRejectFriendInvite> Operation = GetOp<FRejectFriendInvite>(MoveTemp(Params));
55 Вызывает Operation->SetError(Errors::NotImplemented())
56 Возвращает Operation->GetHandle()
```

<a id="sym-545537"></a>

## UE::Online::FSocialCommon::OnRelationshipUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 59 · function

```
TOnlineEvent<void (const FRelationshipUpdated &)> UE::Online::FSocialCommon::OnRelationshipUpdated()
```

AST · строки 59–62

```
61 Возвращает OnRelationshipUpdatedEvent
```

<a id="sym-545538"></a>

## UE::Online::FSocialCommon::QueryBlockedUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 64 · function

```
TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialCommon::QueryBlockedUsers(FQueryBlockedUsers::Params && Params)
```

AST · строки 64–69

```
66 Объявляет — TOnlineAsyncOpRef<FQueryBlockedUsers> Operation = GetOp<FQueryBlockedUsers>(MoveTemp(Params));
67 Вызывает Operation->SetError(Errors::NotImplemented())
68 Возвращает Operation->GetHandle()
```

<a id="sym-545539"></a>

## UE::Online::FSocialCommon::GetBlockedUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 71 · function

```
TOnlineResult<FGetBlockedUsers> UE::Online::FSocialCommon::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

AST · строки 71–74

```
73 Возвращает TOnlineResult<FGetBlockedUsers>(Errors::NotImplemented())
```

<a id="sym-545540"></a>

## UE::Online::FSocialCommon::BlockUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 76 · function

```
TOnlineAsyncOpHandle<FBlockUser> UE::Online::FSocialCommon::BlockUser(FBlockUser::Params && Params)
```

AST · строки 76–81

```
78 Объявляет — TOnlineAsyncOpRef<FBlockUser> Operation = GetOp<FBlockUser>(MoveTemp(Params));
79 Вызывает Operation->SetError(Errors::NotImplemented())
80 Возвращает Operation->GetHandle()
```

<a id="sym-545541"></a>

## UE::Online::FSocialCommon::BroadcastRelationshipUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/SocialCommon.cpp, строка 83 · function

```
void UE::Online::FSocialCommon::BroadcastRelationshipUpdated(FAccountId LocalAccountId,FAccountId RemoteAccountId,ERelationship OldRelationship,ERelationship NewRelationship)
```

AST · строки 83–92

```
85 Объявляет — FRelationshipUpdated Event;
86 Записывает в Event.LocalAccountId значение LocalAccountId
87 Записывает в Event.RemoteAccountId значение RemoteAccountId
88 Записывает в Event.OldRelationship значение OldRelationship
89 Записывает в Event.NewRelationship значение NewRelationship
91 Вызывает OnRelationshipUpdatedEvent.Broadcast(Event)
```

<a id="sym-545542"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 9 · function

```
const TCHAR * UE::Online::LexToString(EStatModifyMethod Value)
```

AST · строки 9–23

```
11 Выбор ветви — switch (Value)
13   Ветка EStatModifyMethod::Sum
14     Возвращает TEXT("Sum")
15   Ветка EStatModifyMethod::Largest
16     Возвращает TEXT("Largest")
17   Ветка EStatModifyMethod::Smallest
18     Возвращает TEXT("Smallest")
19   Ветка default
19     Вызывает checkNoEntry()
20   Ветка EStatModifyMethod::Set
21     Возвращает TEXT("Set")
```

<a id="sym-545543"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 25 · function

```
void UE::Online::LexFromString(EStatModifyMethod & OutValue,const TCHAR * InStr)
```

AST · строки 25–48

```
27 Если (FCString::Stricmp(InStr, TEXT("Sum")) == 0)
29   Записывает в OutValue значение EStatModifyMethod::Sum
31 Иначе
31   Если (FCString::Stricmp(InStr, TEXT("Set")) == 0)
33     Записывает в OutValue значение EStatModifyMethod::Set
35   Иначе
35     Если (FCString::Stricmp(InStr, TEXT("Largest")) == 0)
37       Записывает в OutValue значение EStatModifyMethod::Largest
39     Иначе
39       Если (FCString::Stricmp(InStr, TEXT("Smallest")) == 0)
41         Записывает в OutValue значение EStatModifyMethod::Smallest
43       Иначе
45         Вызывает ensureMsgf(false, TEXT("Can't convert %s to EStatModifyMethod"), InStr)
46         Записывает в OutValue значение EStatModifyMethod::Set
```

<a id="sym-545544"></a>

## UE::Online::FStatsCommon::FStatsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 50 · function

```
UE::Online::FStatsCommon::FStatsCommon(FOnlineServicesCommon & InServices)
```

AST · строки 50–53

```
51 Инициализирует — : TOnlineComponent(TEXT("Stats"), InServices)
52 Пустое тело функции.
```

<a id="sym-545545"></a>

## UE::Online::FStatsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 55 · function

```
void UE::Online::FStatsCommon::UpdateConfig()
```

AST · строки 55–65

```
57 Объявляет — FStatsCommonConfig Config;
58 Вызывает TOnlineComponent::LoadConfig(Config)
60 Перебор — for (FStatDefinition& StatDefinition : Config.StatDefinitions)
62   Объявляет — FString StatName = StatDefinition.Name;
63   Вызывает StatDefinitions.Emplace(MoveTemp(StatName), MoveTemp(StatDefinition))
```

<a id="sym-545546"></a>

## UE::Online::FStatsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 67 · function

```
void UE::Online::FStatsCommon::RegisterCommands()
```

AST · строки 67–78

```
69 Вызывает TOnlineComponent<IStats>::RegisterCommands()
71 Вызывает RegisterCommand(&FStatsCommon::UpdateStats)
72 Вызывает RegisterCommand(&FStatsCommon::QueryStats)
73 Вызывает RegisterCommand(&FStatsCommon::BatchQueryStats)
74 Вызывает RegisterCommand(&FStatsCommon::TriggerEvent)
75 Ветка препроцессора — #if !UE_BUILD_SHIPPING
76   Вызывает RegisterCommand(&FStatsCommon::ResetStats)
```

<a id="sym-545547"></a>

## UE::Online::FStatsCommon::UpdateStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 80 · function

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsCommon::UpdateStats(FUpdateStats::Params && Params)
```

AST · строки 80–83

```
82 Возвращает UpdateStats_Implementation(MoveTemp(Params))->GetHandle()
```

<a id="sym-545548"></a>

## UE::Online::FStatsCommon::QueryStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 85 · function

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsCommon::QueryStats(FQueryStats::Params && Params)
```

AST · строки 85–107

```
87 Объявляет — TOnlineAsyncOpRef<FQueryStats> Op = GetJoinableOp<FQueryStats>(MoveTemp(Params));
88 Объявляет — FAuthCommon* AuthPtr = Services.Get<FAuthCommon>();
89 Если (AuthPtr == nullptr || !AuthPtr->IsLoggedIn(Op->GetParams().LocalAccountId))
91   Вызывает Op->SetError(Errors::InvalidUser())
92   Возвращает Op->GetHandle()
95 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryStats>& InAsyncOp) { FQueryStats::Result Result; FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(InAsyncOp.GetParams().TargetAccountId)); ReadStatsFromCache(ExistingUserStats, InAsyncOp.GetParams().StatNames, Result.Stats); InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
106 Возвращает Op->GetHandle()
```

<a id="sym-545549"></a>

## UE::Online::FStatsCommon::QueryStats::__anonddb333ca0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 96 · function

```
UE::Online::FStatsCommon::QueryStats::__anonddb333ca0102(TOnlineAsyncOp<FQueryStats>& InAsyncOp)
```

Лямбда AST · строки 96–103

```
95 Захват лямбды — [this]
97 Объявляет — FQueryStats::Result Result;
99 Объявляет — FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(InAsyncOp.GetParams().TargetAccountId));
100 Вызывает ReadStatsFromCache(ExistingUserStats, InAsyncOp.GetParams().StatNames, Result.Stats)
102 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-545550"></a>

## UE::Online::FStatsCommon::TriggerEvent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 109 · function

```
TOnlineAsyncOpHandle<FTriggerEvent> UE::Online::FStatsCommon::TriggerEvent(FTriggerEvent::Params && Params)
```

AST · строки 109–130

```
111 Объявляет — FUserStats UserStats;
112 Записывает в UserStats.AccountId значение Params.LocalAccountId
113 Перебор — for (const TPair<FString, FSchemaVariant>& EventPair : Params.EventParams)
116   Вызывает UserStats.Stats.Emplace(EventPair.Key, FStatValue(EventPair.Value))
119 Возвращает UpdateStats_Implementation({ Params.LocalAccountId, { MoveTemp(UserStats) } })->GetWrappedHandle<FTriggerEvent>( [this](TOnlineResult<FUpdateStats> UpdateResult) -> TOnlineResult<FTriggerEvent> { if (UpdateResult.IsOk()) { // TODO: additional processing here return TOnlineResult<FTriggerEvent>(); } return TOnlineResult<FTriggerEvent>(MoveTemp(UpdateResult.GetErrorValue())); })
```

<a id="sym-545551"></a>

## UE::Online::FStatsCommon::TriggerEvent::__anonddb333ca0202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 121 · function

```
TOnlineResult<FTriggerEvent> UE::Online::FStatsCommon::TriggerEvent::__anonddb333ca0202(TOnlineResult<FUpdateStats> UpdateResult)
```

Лямбда AST · строки 121–129

```
120 Захват лямбды — [this]
122 Если (UpdateResult.IsOk())
125   Возвращает TOnlineResult<FTriggerEvent>()
128 Возвращает TOnlineResult<FTriggerEvent>(MoveTemp(UpdateResult.GetErrorValue()))
```

<a id="sym-545552"></a>

## UE::Online::FStatsCommon::BatchQueryStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 132 · function

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsCommon::BatchQueryStats(FBatchQueryStats::Params && Params)
```

AST · строки 132–159

```
134 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = GetOp<FBatchQueryStats>(MoveTemp(Params));
135 Объявляет — FAuthCommon* AuthPtr = Services.Get<FAuthCommon>();
136 Если (AuthPtr == nullptr || !AuthPtr->IsLoggedIn(Op->GetParams().LocalAccountId))
138   Вызывает Op->SetError(Errors::InvalidUser())
139   Возвращает Op->GetHandle()
142 Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp) { FBatchQueryStats::Result Result; for (const FAccountId& TargetAccountId : InAsyncOp.GetParams().TargetAccountIds) { FUserStats& UserStats = Result.UsersStats.Emplace_GetRef(); UserStats.AccountId = TargetAccountId; FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(TargetAccountId)); ReadStatsFromCache(ExistingUserStats, InAsyncOp.GetParams().StatNames, UserStats.Stats); } InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
158 Возвращает Op->GetHandle()
```

<a id="sym-545553"></a>

## UE::Online::FStatsCommon::BatchQueryStats::__anonddb333ca0302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 143 · function

```
UE::Online::FStatsCommon::BatchQueryStats::__anonddb333ca0302(TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp)
```

Лямбда AST · строки 143–155

```
142 Захват лямбды — [this]
144 Объявляет — FBatchQueryStats::Result Result;
146 Перебор — for (const FAccountId& TargetAccountId : InAsyncOp.GetParams().TargetAccountIds)
148   Объявляет — FUserStats& UserStats = Result.UsersStats.Emplace_GetRef();
149   Записывает в UserStats.AccountId значение TargetAccountId
150   Объявляет — FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(TargetAccountId));
151   Вызывает ReadStatsFromCache(ExistingUserStats, InAsyncOp.GetParams().StatNames, UserStats.Stats)
154 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-545554"></a>

## UE::Online::FStatsCommon::ResetStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 162 · function

```
TOnlineAsyncOpHandle<FResetStats> UE::Online::FStatsCommon::ResetStats(FResetStats::Params && Params)
```

AST · строки 162–188

```
164 Объявляет — TOnlineAsyncOpRef<FResetStats> Op = GetOp<FResetStats>(MoveTemp(Params));
165 Объявляет — FAuthCommon* AuthPtr = Services.Get<FAuthCommon>();
166 Если (AuthPtr == nullptr || !AuthPtr->IsLoggedIn(Op->GetParams().LocalAccountId))
168   Вызывает Op->SetError(Errors::InvalidUser())
169   Возвращает Op->GetHandle()
172 Вызывает Op->Then([this](TOnlineAsyncOp<FResetStats>& InAsyncOp) { const uint32 Index = CachedUsersStats.IndexOfByPredicate(FFindUserStatsByAccountId(InAsyncOp.GetParams().LocalAccountId)); if (Index != INDEX_NONE) { CachedUsersStats.RemoveAt(Index); } FFindUserStatsByAccountId FindUserStatsByAccountId(InAsyncOp.GetParams().LocalAccountId); CachedUsersStats.RemoveAll(FindUserStatsByAccountId); InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
187 Возвращает Op->GetHandle()
```

<a id="sym-545555"></a>

## UE::Online::FStatsCommon::ResetStats::__anonddb333ca0402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 173 · function

```
UE::Online::FStatsCommon::ResetStats::__anonddb333ca0402(TOnlineAsyncOp<FResetStats>& InAsyncOp)
```

Лямбда AST · строки 173–184

```
172 Захват лямбды — [this]
174 Объявляет — const uint32 Index = CachedUsersStats.IndexOfByPredicate(FFindUserStatsByAccountId(InAsyncOp.GetParams().LocalAccountId));
175 Если (Index != INDEX_NONE)
177   Вызывает CachedUsersStats.RemoveAt(Index)
180 Объявляет — FFindUserStatsByAccountId FindUserStatsByAccountId(InAsyncOp.GetParams().LocalAccountId);
181 Вызывает CachedUsersStats.RemoveAll(FindUserStatsByAccountId)
183 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-545556"></a>

## UE::Online::FStatsCommon::GetCachedStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 191 · function

```
TOnlineResult<FGetCachedStats> UE::Online::FStatsCommon::GetCachedStats(FGetCachedStats::Params && Params) const
```

AST · строки 191–194

```
193 Возвращает TOnlineResult<FGetCachedStats>({ CachedUsersStats })
```

<a id="sym-545557"></a>

## UE::Online::FStatsCommon::CacheUserStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 196 · function

```
void UE::Online::FStatsCommon::CacheUserStats(const FUserStats & UserStats)
```

AST · строки 196–216

```
198 Если (FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(UserStats.AccountId)))
200   Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
202     Если (FStatValue* StatValue = ExistingUserStats->Stats.Find(StatPair.Key))
204       Записывает в *StatValue значение StatPair.Value
206     Иначе
208       Вызывает ExistingUserStats->Stats.Add(StatPair)
212 Иначе
214   Вызывает CachedUsersStats.Emplace(UserStats)
```

<a id="sym-545558"></a>

## UE::Online::FStatsCommon::OnStatsUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 218 · function

```
TOnlineEvent<void (const FStatsUpdated &)> UE::Online::FStatsCommon::OnStatsUpdated()
```

AST · строки 218–221

```
220 Возвращает OnStatsUpdatedEvent
```

<a id="sym-545559"></a>

## UE::Online::FStatsCommon::GetStatDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 223 · function

```
const FStatDefinition * UE::Online::FStatsCommon::GetStatDefinition(const FString & StatName) const
```

Возвращает результат StatDefinitions.Find с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает StatDefinitions.Find(StatName)
```

<a id="sym-545560"></a>

## UE::Online::FStatsCommon::UpdateStats_Implementation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 228 · function

```
TOnlineAsyncOpRef<FUpdateStats> UE::Online::FStatsCommon::UpdateStats_Implementation(FUpdateStats::Params && Params)
```

AST · строки 228–309

```
230 Объявляет — TOnlineAsyncOpRef<FUpdateStats> Op = GetOp<FUpdateStats>(MoveTemp(Params));
231 Объявляет — FAuthCommon* AuthPtr = Services.Get<FAuthCommon>();
232 Если (AuthPtr == nullptr || !AuthPtr->IsLoggedIn(Op->GetParams().LocalAccountId))
234   Вызывает Op->SetError(Errors::InvalidUser())
235   Возвращает Op
238 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdateStats>& InAsyncOp) mutable { for (const FUserStats& UpdateUserStats : InAsyncOp.GetParams().UpdateUsersStats) { FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(UpdateUserStats.AccountId)); if (!ExistingUserStats) { ExistingUserStats = &CachedUsersStats.Emplace_GetRef(); ExistingUserStats->AccountId = UpdateUserStats.AccountId; } TMap<FString, FStatValue>& UserStats = ExistingUserStats->Stats; for (const TPair<FString, FSchemaVariant>& UpdateUserStatPair : UpdateUserStats.Stats) { if (const FStatDefinition* StatDefinition = GetStatDefinition(UpdateUserStatPair.Key)) { if (FStatValue* StatValue = UserStats.Find(UpdateUserStatPair.Key)) { switch (StatDefinition->ModifyMethod) { case EStatModifyMethod::Set: *StatValue = UpdateUserStatPair.Value; break; case EStatModifyMethod::Sum: if (StatValue->VariantData.IsType<double>()) { StatValue->Set(StatValue->GetDouble() + UpdateUserStatPair.Value.GetDouble()); } else if (StatValue->VariantData.IsType<int64>()) { StatValue->Set(StatValue->GetInt64() + UpdateUserStatPair.Value.GetInt64()); } break; case EStatModifyMethod::Largest: if (StatValue->VariantData.IsType<double>()) { StatValue->Set(FMath::Max(StatValue->GetDouble(), UpdateUserStatPair.Value.GetDouble())); } else if (StatValue->VariantData.IsType<int64>()) { StatValue->Set(FMath::Max(StatValue->GetInt64(), UpdateUserStatPair.Value.GetInt64())); } break; case EStatModifyMethod::Smallest: if (StatValue->VariantData.IsType<double>()) { StatValue->Set(FMath::Min(StatValue->GetDouble(), UpdateUserStatPair.Value.GetDouble())); } else if (StatValue->VariantData.IsType<int64>()) { StatValue->Set(FMath::Min(StatValue->GetInt64(), UpdateUserStatPair.Value.GetInt64())); } break; } } else { UserStats.Emplace(UpdateUserStatPair.Key, UpdateUserStatPair.Value); } } } CacheUserStats(*ExistingUserStats); } InAsyncOp.SetResult({}); OnStatsUpdatedEvent.Broadcast(InAsyncOp.GetParams()); }) .Enqueue(GetSerialQueue())
308 Возвращает Op
```

<a id="sym-545561"></a>

## UE::Online::FStatsCommon::UpdateStats_Implementation::__anonddb333ca0502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 239 · function

```
UE::Online::FStatsCommon::UpdateStats_Implementation::__anonddb333ca0502(TOnlineAsyncOp<FUpdateStats>& InAsyncOp)
```

Лямбда AST · строки 239–305

```
238 Захват лямбды — [this]
240 Перебор — for (const FUserStats& UpdateUserStats : InAsyncOp.GetParams().UpdateUsersStats)
242   Объявляет — FUserStats* ExistingUserStats = CachedUsersStats.FindByPredicate(FFindUserStatsByAccountId(UpdateUserStats.AccountId));
243   Если (!ExistingUserStats)
245     Записывает в ExistingUserStats значение &CachedUsersStats.Emplace_GetRef()
246     Записывает в ExistingUserStats->AccountId значение UpdateUserStats.AccountId
249   Объявляет — TMap<FString, FStatValue>& UserStats = ExistingUserStats->Stats;
250   Перебор — for (const TPair<FString, FSchemaVariant>& UpdateUserStatPair : UpdateUserStats.Stats)
252     Если (const FStatDefinition* StatDefinition = GetStatDefinition(UpdateUserStatPair.Key))
254       Если (FStatValue* StatValue = UserStats.Find(UpdateUserStatPair.Key))
256         Выбор ветви — switch (StatDefinition->ModifyMethod)
258           Ветка EStatModifyMethod::Set
259             Записывает в *StatValue значение UpdateUserStatPair.Value
260             Выходит из ближайшего цикла или switch — break;
261           Ветка EStatModifyMethod::Sum
262             Если (StatValue->VariantData.IsType<double>())
264               Вызывает StatValue->Set(StatValue->GetDouble() + UpdateUserStatPair.Value.GetDouble())
266             Иначе
266               Если (StatValue->VariantData.IsType<int64>())
268                 Вызывает StatValue->Set(StatValue->GetInt64() + UpdateUserStatPair.Value.GetInt64())
270             Выходит из ближайшего цикла или switch — break;
271           Ветка EStatModifyMethod::Largest
272             Если (StatValue->VariantData.IsType<double>())
274               Вызывает StatValue->Set(FMath::Max(StatValue->GetDouble(), UpdateUserStatPair.Value.GetDouble()))
276             Иначе
276               Если (StatValue->VariantData.IsType<int64>())
278                 Вызывает StatValue->Set(FMath::Max(StatValue->GetInt64(), UpdateUserStatPair.Value.GetInt64()))
280             Выходит из ближайшего цикла или switch — break;
281           Ветка EStatModifyMethod::Smallest
282             Если (StatValue->VariantData.IsType<double>())
284               Вызывает StatValue->Set(FMath::Min(StatValue->GetDouble(), UpdateUserStatPair.Value.GetDouble()))
286             Иначе
286               Если (StatValue->VariantData.IsType<int64>())
288                 Вызывает StatValue->Set(FMath::Min(StatValue->GetInt64(), UpdateUserStatPair.Value.GetInt64()))
290             Выходит из ближайшего цикла или switch — break;
293       Иначе
295         Вызывает UserStats.Emplace(UpdateUserStatPair.Key, UpdateUserStatPair.Value)
300   Вызывает CacheUserStats(*ExistingUserStats)
303 Вызывает InAsyncOp.SetResult({})
304 Вызывает OnStatsUpdatedEvent.Broadcast(InAsyncOp.GetParams())
```

<a id="sym-545562"></a>

## UE::Online::FStatsCommon::ReadStatsFromCache

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/StatsCommon.cpp, строка 311 · function

```
void UE::Online::FStatsCommon::ReadStatsFromCache(const FUserStats * ExistingUserStats,const TArray<FString> & StatNames,TMap<FString,FStatValue> & OutStats) const
```

AST · строки 311–337

```
313 Перебор — for (const FString& StatName : StatNames)
315   Если (ExistingUserStats)
317     Если (const FStatValue* StatValue = ExistingUserStats->Stats.Find(StatName))
319       Вызывает OutStats.Add(StatName, *StatValue)
320       Переходит к следующей итерации — continue;
324   Если (const FStatDefinition* StatDefinition = StatDefinitions.Find(StatName))
326     Объявляет — const FStatValue& StatValue = OutStats.FindOrAdd(StatName, StatDefinition->DefaultValue);
327     Если (StatValue.GetType() == ESchemaAttributeType::None)
329       Вызывает UE_LOGF(LogOnlineServices, Warning, "Stat Value in config definitions %ls has no valid type", *StatName)
332   Иначе
334     Вызывает UE_LOGF(LogOnlineServices, Warning, "Make sure to add the Config.StatDefinitions array")
```

<a id="sym-545563"></a>

## UE::Online::FTitleFileCommon::FTitleFileCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/TitleFileCommon.cpp, строка 9 · function

```
UE::Online::FTitleFileCommon::FTitleFileCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("TitleFile"), InServices)
11 Пустое тело функции.
```

<a id="sym-545564"></a>

## UE::Online::FTitleFileCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/TitleFileCommon.cpp, строка 14 · function

```
void UE::Online::FTitleFileCommon::RegisterCommands()
```

AST · строки 14–19

```
16 Вызывает RegisterCommand(&FTitleFileCommon::EnumerateFiles)
17 Вызывает RegisterCommand(&FTitleFileCommon::GetEnumeratedFiles)
18 Вызывает RegisterCommand(&FTitleFileCommon::ReadFile)
```

<a id="sym-545565"></a>

## UE::Online::FTitleFileCommon::EnumerateFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/TitleFileCommon.cpp, строка 21 · function

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileCommon::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

AST · строки 21–26

```
23 Объявляет — TOnlineAsyncOpRef<FTitleFileEnumerateFiles> Operation = GetOp<FTitleFileEnumerateFiles>(MoveTemp(Params));
24 Вызывает Operation->SetError(Errors::NotImplemented())
25 Возвращает Operation->GetHandle()
```

<a id="sym-545566"></a>

## UE::Online::FTitleFileCommon::GetEnumeratedFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/TitleFileCommon.cpp, строка 28 · function

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileCommon::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

AST · строки 28–31

```
30 Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::NotImplemented())
```

<a id="sym-545567"></a>

## UE::Online::FTitleFileCommon::ReadFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/TitleFileCommon.cpp, строка 33 · function

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileCommon::ReadFile(FTitleFileReadFile::Params && Params)
```

AST · строки 33–38

```
35 Объявляет — TOnlineAsyncOpRef<FTitleFileReadFile> Operation = GetOp<FTitleFileReadFile>(MoveTemp(Params));
36 Вызывает Operation->SetError(Errors::NotImplemented())
37 Возвращает Operation->GetHandle()
```

<a id="sym-545568"></a>

## UE::Online::FUserFileCommon::FUserFileCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 9 · function

```
UE::Online::FUserFileCommon::FUserFileCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("UserFile"), InServices)
11 Пустое тело функции.
```

<a id="sym-545569"></a>

## UE::Online::FUserFileCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 14 · function

```
void UE::Online::FUserFileCommon::RegisterCommands()
```

AST · строки 14–22

```
16 Вызывает RegisterCommand(&FUserFileCommon::EnumerateFiles)
17 Вызывает RegisterCommand(&FUserFileCommon::GetEnumeratedFiles)
18 Вызывает RegisterCommand(&FUserFileCommon::ReadFile)
19 Вызывает RegisterCommand(&FUserFileCommon::WriteFile)
20 Вызывает RegisterCommand(&FUserFileCommon::CopyFile)
21 Вызывает RegisterCommand(&FUserFileCommon::DeleteFile)
```

<a id="sym-545570"></a>

## UE::Online::FUserFileCommon::EnumerateFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 24 · function

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileCommon::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

AST · строки 24–29

```
26 Объявляет — TOnlineAsyncOpRef<FUserFileEnumerateFiles> Operation = GetOp<FUserFileEnumerateFiles>(MoveTemp(Params));
27 Вызывает Operation->SetError(Errors::NotImplemented())
28 Возвращает Operation->GetHandle()
```

<a id="sym-545571"></a>

## UE::Online::FUserFileCommon::GetEnumeratedFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 31 · function

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileCommon::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

AST · строки 31–34

```
33 Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::NotImplemented())
```

<a id="sym-545572"></a>

## UE::Online::FUserFileCommon::ReadFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 36 · function

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileCommon::ReadFile(FUserFileReadFile::Params && Params)
```

AST · строки 36–41

```
38 Объявляет — TOnlineAsyncOpRef<FUserFileReadFile> Operation = GetOp<FUserFileReadFile>(MoveTemp(Params));
39 Вызывает Operation->SetError(Errors::NotImplemented())
40 Возвращает Operation->GetHandle()
```

<a id="sym-545573"></a>

## UE::Online::FUserFileCommon::WriteFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 43 · function

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileCommon::WriteFile(FUserFileWriteFile::Params && Params)
```

AST · строки 43–48

```
45 Объявляет — TOnlineAsyncOpRef<FUserFileWriteFile> Operation = GetOp<FUserFileWriteFile>(MoveTemp(Params));
46 Вызывает Operation->SetError(Errors::NotImplemented())
47 Возвращает Operation->GetHandle()
```

<a id="sym-545574"></a>

## UE::Online::FUserFileCommon::CopyFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 50 · function

```
TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileCommon::CopyFile(FUserFileCopyFile::Params && Params)
```

AST · строки 50–55

```
52 Объявляет — TOnlineAsyncOpRef<FUserFileCopyFile> Operation = GetOp<FUserFileCopyFile>(MoveTemp(Params));
53 Вызывает Operation->SetError(Errors::NotImplemented())
54 Возвращает Operation->GetHandle()
```

<a id="sym-545575"></a>

## UE::Online::FUserFileCommon::DeleteFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserFileCommon.cpp, строка 57 · function

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileCommon::DeleteFile(FUserFileDeleteFile::Params && Params)
```

AST · строки 57–62

```
59 Объявляет — TOnlineAsyncOpRef<FUserFileDeleteFile> Operation = GetOp<FUserFileDeleteFile>(MoveTemp(Params));
60 Вызывает Operation->SetError(Errors::NotImplemented())
61 Возвращает Operation->GetHandle()
```

<a id="sym-545576"></a>

## UE::Online::FUserInfoCommon::FUserInfoCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 9 · function

```
UE::Online::FUserInfoCommon::FUserInfoCommon(FOnlineServicesCommon & InServices)
```

AST · строки 9–12

```
10 Инициализирует — : TOnlineComponent(TEXT("UserInfo"), InServices)
11 Пустое тело функции.
```

<a id="sym-545577"></a>

## UE::Online::FUserInfoCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 14 · function

```
void UE::Online::FUserInfoCommon::RegisterCommands()
```

AST · строки 14–21

```
16 Вызывает RegisterCommand(&FUserInfoCommon::QueryUserInfo)
17 Вызывает RegisterCommand(&FUserInfoCommon::GetUserInfo)
18 Вызывает RegisterCommand(&FUserInfoCommon::QueryUserAvatar)
19 Вызывает RegisterCommand(&FUserInfoCommon::GetUserAvatar)
20 Вызывает RegisterCommand(&FUserInfoCommon::ShowUserProfile)
```

<a id="sym-545578"></a>

## UE::Online::FUserInfoCommon::QueryUserInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 23 · function

```
TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoCommon::QueryUserInfo(FQueryUserInfo::Params && Params)
```

AST · строки 23–28

```
25 Объявляет — TOnlineAsyncOpRef<FQueryUserInfo> Operation = GetOp<FQueryUserInfo>(MoveTemp(Params));
26 Вызывает Operation->SetError(Errors::NotImplemented())
27 Возвращает Operation->GetHandle()
```

<a id="sym-545579"></a>

## UE::Online::FUserInfoCommon::GetUserInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 30 · function

```
TOnlineResult<FGetUserInfo> UE::Online::FUserInfoCommon::GetUserInfo(FGetUserInfo::Params && Params)
```

AST · строки 30–33

```
32 Возвращает TOnlineResult<FGetUserInfo>(Errors::NotImplemented())
```

<a id="sym-545580"></a>

## UE::Online::FUserInfoCommon::QueryUserAvatar

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 35 · function

```
TOnlineAsyncOpHandle<FQueryUserAvatar> UE::Online::FUserInfoCommon::QueryUserAvatar(FQueryUserAvatar::Params && Params)
```

AST · строки 35–40

```
37 Объявляет — TOnlineAsyncOpRef<FQueryUserAvatar> Operation = GetOp<FQueryUserAvatar>(MoveTemp(Params));
38 Вызывает Operation->SetError(Errors::NotImplemented())
39 Возвращает Operation->GetHandle()
```

<a id="sym-545581"></a>

## UE::Online::FUserInfoCommon::GetUserAvatar

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 42 · function

```
TOnlineResult<FGetUserAvatar> UE::Online::FUserInfoCommon::GetUserAvatar(FGetUserAvatar::Params && Params)
```

AST · строки 42–45

```
44 Возвращает TOnlineResult<FGetUserAvatar>(Errors::NotImplemented())
```

<a id="sym-545582"></a>

## UE::Online::FUserInfoCommon::ShowUserProfile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/Online/UserInfoCommon.cpp, строка 47 · function

```
TOnlineAsyncOpHandle<FShowUserProfile> UE::Online::FUserInfoCommon::ShowUserProfile(FShowUserProfile::Params && Params)
```

AST · строки 47–52

```
49 Объявляет — TOnlineAsyncOpRef<FShowUserProfile> Operation = GetOp<FShowUserProfile>(MoveTemp(Params));
50 Вызывает Operation->SetError(Errors::NotImplemented())
51 Возвращает Operation->GetHandle()
```

<a id="sym-545583"></a>

## FOnlineServicesCommonModule::StartupModule

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/OnlineServicesCommonModule.cpp, строка 8 · function

```
void FOnlineServicesCommonModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-545584"></a>

## FOnlineServicesCommonModule::ShutdownModule

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/OnlineServicesCommonModule.cpp, строка 13 · function

```
void FOnlineServicesCommonModule::ShutdownModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-545585"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Private/OnlineServicesCommonModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FOnlineServicesCommonModule,OnlineServicesCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-545586"></a>

## UE::Online::FAchievementUnlockRule::ContainsStat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 26 · prototype

```
bool UE::Online::FAchievementUnlockRule::ContainsStat(const FString & StatName) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545048)

<a id="sym-545587"></a>

## UE::Online::FAchievementsCommon::FAchievementsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 60 · prototype

```
UE_API UE::Online::FAchievementsCommon::FAchievementsCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545050)

<a id="sym-545588"></a>

## UE::Online::FAchievementsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 63 · prototype

```
UE_API void UE::Online::FAchievementsCommon::Initialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545051)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-545589"></a>

## UE::Online::FAchievementsCommon::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 64 · prototype

```
UE_API void UE::Online::FAchievementsCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0546.md#sym-545053)

<a id="sym-545590"></a>

## UE::Online::FAchievementsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 65 · prototype

```
UE_API void UE::Online::FAchievementsCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545054)

<a id="sym-545591"></a>

## UE::Online::FAchievementsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 66 · prototype

```
UE_API void UE::Online::FAchievementsCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545055)

<a id="sym-545592"></a>

## UE::Online::FAchievementsCommon::QueryAchievementDefinitions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 69 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsCommon::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545056)

Комментарий исходника

```
IAchievements
```

<a id="sym-545593"></a>

## UE::Online::FAchievementsCommon::GetAchievementIds

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 70 · prototype

```
UE_API TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsCommon::GetAchievementIds(FGetAchievementIds::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545058)

<a id="sym-545594"></a>

## UE::Online::FAchievementsCommon::GetAchievementDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 71 · prototype

```
UE_API TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsCommon::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545059)

<a id="sym-545595"></a>

## UE::Online::FAchievementsCommon::QueryAchievementStates

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 72 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsCommon::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545060)

<a id="sym-545596"></a>

## UE::Online::FAchievementsCommon::GetAchievementState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 73 · prototype

```
UE_API TOnlineResult<FGetAchievementState> UE::Online::FAchievementsCommon::GetAchievementState(FGetAchievementState::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545061)

<a id="sym-545597"></a>

## UE::Online::FAchievementsCommon::UnlockAchievements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 74 · prototype

```
UE_API TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsCommon::UnlockAchievements(FUnlockAchievements::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545062)

<a id="sym-545598"></a>

## UE::Online::FAchievementsCommon::DisplayAchievementUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 75 · prototype

```
UE_API TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsCommon::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545063)

<a id="sym-545599"></a>

## UE::Online::FAchievementsCommon::OnAchievementStateUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 76 · prototype

```
UE_API TOnlineEvent<void (const FAchievementStateUpdated &)> UE::Online::FAchievementsCommon::OnAchievementStateUpdated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545064)

<a id="sym-545600"></a>

## UE::Online::FAchievementsCommon::OnAchievementStatesQueried

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 81 · prototype

```
UE_API void UE::Online::FAchievementsCommon::OnAchievementStatesQueried(const FAccountId & AccountId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545057)

<a id="sym-545601"></a>

## UE::Online::FAchievementsCommon::UnlockAchievementsByStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 83 · prototype

```
UE_API void UE::Online::FAchievementsCommon::UnlockAchievementsByStats(const FStatsUpdated & StatsUpdated)
```

[Разбор связанной реализации](symbols-0546.md#sym-545065)

<a id="sym-545602"></a>

## UE::Online::FAchievementsCommon::ExecuteUnlockRulesRelatedToStat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 84 · prototype

```
UE_API void UE::Online::FAchievementsCommon::ExecuteUnlockRulesRelatedToStat(const FAccountId & AccountId,const FString & StatName,const TMap<FString,FStatValue> & Stats,TArray<FString> & OutAchievementsToUnlock)
```

[Разбор связанной реализации](symbols-0546.md#sym-545067)

<a id="sym-545603"></a>

## UE::Online::FAchievementsCommon::MeetUnlockCondition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 85 · prototype

```
UE_API bool UE::Online::FAchievementsCommon::MeetUnlockCondition(const FAchievementUnlockRule & AchievementUnlockRule,const TMap<FString,FStatValue> & Stats)
```

[Разбор связанной реализации](symbols-0546.md#sym-545068)

<a id="sym-545604"></a>

## UE::Online::FAchievementsCommon::IsUnlocked

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AchievementsCommon.h, строка 86 · prototype

```
UE_API bool UE::Online::FAchievementsCommon::IsUnlocked(const FAccountId & AccountId,const FString & AchievementName) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545069)

<a id="sym-545605"></a>

## UE::Online::FAccountInfoRegistry::~FAccountInfoRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 16 · prototype

```
UE::Online::FAccountInfoRegistry::~FAccountInfoRegistry()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545606"></a>

## UE::Online::FAccountInfoRegistry::Find

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 18 · prototype

```
UE_API TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::Find(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545070)

<a id="sym-545607"></a>

## UE::Online::FAccountInfoRegistry::Find

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 19 · prototype

```
UE_API TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::Find(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545071)

<a id="sym-545608"></a>

## UE::Online::FAccountInfoRegistry::GetAllAccountInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 21 · prototype

```
UE_API TArray<TSharedRef<FAccountInfo>> UE::Online::FAccountInfoRegistry::GetAllAccountInfo(TFunction<bool (const TSharedRef<FAccountInfo> &)> Predicate) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545072)

<a id="sym-545609"></a>

## UE::Online::FAccountInfoRegistry::FindNoLock

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 24 · prototype

```
UE_API TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::FindNoLock(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545075)

<a id="sym-545610"></a>

## UE::Online::FAccountInfoRegistry::FindNoLock

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 25 · prototype

```
UE_API TSharedPtr<FAccountInfo> UE::Online::FAccountInfoRegistry::FindNoLock(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545076)

<a id="sym-545611"></a>

## UE::Online::FAccountInfoRegistry::DoRegister

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 27 · prototype

```
UE_API void UE::Online::FAccountInfoRegistry::DoRegister(const TSharedRef<FAccountInfo> & AccountInfo)
```

[Разбор связанной реализации](symbols-0546.md#sym-545077)

<a id="sym-545612"></a>

## UE::Online::FAccountInfoRegistry::DoUnregister

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 28 · prototype

```
UE_API void UE::Online::FAccountInfoRegistry::DoUnregister(const TSharedRef<FAccountInfo> & AccountInfo)
```

[Разбор связанной реализации](symbols-0546.md#sym-545078)

<a id="sym-545613"></a>

## UE::Online::FAuthCommon::FAuthCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 42 · prototype

```
UE_API UE::Online::FAuthCommon::FAuthCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545079)

<a id="sym-545614"></a>

## UE::Online::FAuthCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 45 · prototype

```
UE_API void UE::Online::FAuthCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545080)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-545615"></a>

## UE::Online::FAuthCommon::Login

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 48 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthCommon::Login(FAuthLogin::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545081)

Комментарий исходника

```
IAuth
```

<a id="sym-545616"></a>

## UE::Online::FAuthCommon::Logout

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 49 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthLogout> UE::Online::FAuthCommon::Logout(FAuthLogout::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545082)

<a id="sym-545617"></a>

## UE::Online::FAuthCommon::CreateAccount

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 50 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthCreateAccount> UE::Online::FAuthCommon::CreateAccount(FAuthCreateAccount::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545083)

<a id="sym-545618"></a>

## UE::Online::FAuthCommon::LinkAccount

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 51 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthLinkAccount> UE::Online::FAuthCommon::LinkAccount(FAuthLinkAccount::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545084)

<a id="sym-545619"></a>

## UE::Online::FAuthCommon::ModifyAccountAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 52 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthModifyAccountAttributes> UE::Online::FAuthCommon::ModifyAccountAttributes(FAuthModifyAccountAttributes::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545085)

<a id="sym-545620"></a>

## UE::Online::FAuthCommon::QueryExternalServerAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 53 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthQueryExternalServerAuthTicket> UE::Online::FAuthCommon::QueryExternalServerAuthTicket(FAuthQueryExternalServerAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545086)

<a id="sym-545621"></a>

## UE::Online::FAuthCommon::QueryExternalAuthToken

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 54 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthCommon::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545087)

<a id="sym-545622"></a>

## UE::Online::FAuthCommon::QueryVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 55 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthQueryVerifiedAuthTicket> UE::Online::FAuthCommon::QueryVerifiedAuthTicket(FAuthQueryVerifiedAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545088)

<a id="sym-545623"></a>

## UE::Online::FAuthCommon::CancelVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 56 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthCancelVerifiedAuthTicket> UE::Online::FAuthCommon::CancelVerifiedAuthTicket(FAuthCancelVerifiedAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545089)

<a id="sym-545624"></a>

## UE::Online::FAuthCommon::BeginVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 57 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthBeginVerifiedAuthSession> UE::Online::FAuthCommon::BeginVerifiedAuthSession(FAuthBeginVerifiedAuthSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545090)

<a id="sym-545625"></a>

## UE::Online::FAuthCommon::EndVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 58 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthEndVerifiedAuthSession> UE::Online::FAuthCommon::EndVerifiedAuthSession(FAuthEndVerifiedAuthSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545091)

<a id="sym-545626"></a>

## UE::Online::FAuthCommon::GetLocalOnlineUserByOnlineAccountId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 59 · prototype

```
UE_API TOnlineResult<FAuthGetLocalOnlineUserByOnlineAccountId> UE::Online::FAuthCommon::GetLocalOnlineUserByOnlineAccountId(FAuthGetLocalOnlineUserByOnlineAccountId::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545093)

<a id="sym-545627"></a>

## UE::Online::FAuthCommon::GetLocalOnlineUserByPlatformUserId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 60 · prototype

```
UE_API TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> UE::Online::FAuthCommon::GetLocalOnlineUserByPlatformUserId(FAuthGetLocalOnlineUserByPlatformUserId::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545092)

<a id="sym-545628"></a>

## UE::Online::FAuthCommon::GetAllLocalOnlineUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 61 · prototype

```
UE_API TOnlineResult<FAuthGetAllLocalOnlineUsers> UE::Online::FAuthCommon::GetAllLocalOnlineUsers(FAuthGetAllLocalOnlineUsers::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545094)

<a id="sym-545629"></a>

## UE::Online::FAuthCommon::GetLinkAccountContinuationId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 62 · prototype

```
UE_API TOnlineResult<FAuthGetLinkAccountContinuationId> UE::Online::FAuthCommon::GetLinkAccountContinuationId(FAuthGetLinkAccountContinuationId::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545096)

<a id="sym-545630"></a>

## UE::Online::FAuthCommon::GetRelyingParty

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 63 · prototype

```
UE_API TOnlineResult<FAuthGetRelyingParty> UE::Online::FAuthCommon::GetRelyingParty(FAuthGetRelyingParty::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545097)

<a id="sym-545631"></a>

## UE::Online::FAuthCommon::OnLoginStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 64 · prototype

```
UE_API TOnlineEvent<void (const FAuthLoginStatusChanged &)> UE::Online::FAuthCommon::OnLoginStatusChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545098)

<a id="sym-545632"></a>

## UE::Online::FAuthCommon::OnPendingAuthExpiration

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 65 · prototype

```
UE_API TOnlineEvent<void (const FAuthPendingAuthExpiration &)> UE::Online::FAuthCommon::OnPendingAuthExpiration()
```

[Разбор связанной реализации](symbols-0546.md#sym-545099)

<a id="sym-545633"></a>

## UE::Online::FAuthCommon::OnAccountAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 66 · prototype

```
UE_API TOnlineEvent<void (const FAuthAccountAttributesChanged &)> UE::Online::FAuthCommon::OnAccountAttributesChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545100)

<a id="sym-545634"></a>

## UE::Online::FAuthCommon::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 67 · prototype

```
UE_API bool UE::Online::FAuthCommon::IsLoggedIn(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545101)

<a id="sym-545635"></a>

## UE::Online::FAuthCommon::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 68 · prototype

```
UE_API bool UE::Online::FAuthCommon::IsLoggedIn(const FPlatformUserId & PlatformUserId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545102)

<a id="sym-545636"></a>

## UE::Online::FAuthCommon::GetAccountInfoRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/AuthCommon.h, строка 71 · prototype

```
const FAccountInfoRegistry & UE::Online::FAuthCommon::GetAccountInfoRegistry() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545637"></a>

## UE::Online::FCommerceCommon::FCommerceCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 19 · prototype

```
UE_API UE::Online::FCommerceCommon::FCommerceCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545103)

<a id="sym-545638"></a>

## UE::Online::FCommerceCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FCommerceCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545104)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-545639"></a>

## UE::Online::FCommerceCommon::QueryOffers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceCommon::QueryOffers(FCommerceQueryOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545105)

Комментарий исходника

```
ICommerce
```

<a id="sym-545640"></a>

## UE::Online::FCommerceCommon::QueryOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 26 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceCommon::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545106)

<a id="sym-545641"></a>

## UE::Online::FCommerceCommon::GetOffers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 27 · prototype

```
UE_API TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceCommon::GetOffers(FCommerceGetOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545107)

<a id="sym-545642"></a>

## UE::Online::FCommerceCommon::GetOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 28 · prototype

```
UE_API TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceCommon::GetOffersById(FCommerceGetOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545108)

<a id="sym-545643"></a>

## UE::Online::FCommerceCommon::ShowStoreUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceCommon::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545109)

<a id="sym-545644"></a>

## UE::Online::FCommerceCommon::Checkout

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 30 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceCommon::Checkout(FCommerceCheckout::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545110)

<a id="sym-545645"></a>

## UE::Online::FCommerceCommon::QueryTransactionEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 31 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceQueryTransactionEntitlements> UE::Online::FCommerceCommon::QueryTransactionEntitlements(FCommerceQueryTransactionEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545111)

<a id="sym-545646"></a>

## UE::Online::FCommerceCommon::QueryEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 32 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceCommon::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545112)

<a id="sym-545647"></a>

## UE::Online::FCommerceCommon::GetEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 33 · prototype

```
UE_API TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceCommon::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545113)

<a id="sym-545648"></a>

## UE::Online::FCommerceCommon::RedeemEntitlement

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 34 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceCommon::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545114)

<a id="sym-545649"></a>

## UE::Online::FCommerceCommon::RetrieveS2SToken

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 35 · prototype

```
UE_API TOnlineAsyncOpHandle<FCommerceRetrieveS2SToken> UE::Online::FCommerceCommon::RetrieveS2SToken(FCommerceRetrieveS2SToken::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545115)

<a id="sym-545650"></a>

## UE::Online::FCommerceCommon::OnPurchaseCompleted

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 36 · prototype

```
UE_API TOnlineEvent<void (const FCommerceOnPurchaseComplete &)> UE::Online::FCommerceCommon::OnPurchaseCompleted()
```

[Разбор связанной реализации](symbols-0546.md#sym-545116)

<a id="sym-545651"></a>

## UE::Online::FCommerceCommon::GetFormattedPrice

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/CommerceCommon.h, строка 39 · prototype

```
UE_API FText UE::Online::FCommerceCommon::GetFormattedPrice(uint64 Price,int32 DecimalPoint,FString CurrencyCode)
```

[Разбор связанной реализации](symbols-0546.md#sym-545117)

Комментарий исходника

```
CommerceCommon
```

<a id="sym-545652"></a>

## UE::Online::FConnectivityCommon::FConnectivityCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ConnectivityCommon.h, строка 19 · prototype

```
UE_API UE::Online::FConnectivityCommon::FConnectivityCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545118)

<a id="sym-545653"></a>

## UE::Online::FConnectivityCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ConnectivityCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FConnectivityCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545119)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-545654"></a>

## UE::Online::FConnectivityCommon::GetConnectionStatus

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ConnectivityCommon.h, строка 25 · prototype

```
UE_API TOnlineResult<FGetConnectionStatus> UE::Online::FConnectivityCommon::GetConnectionStatus(FGetConnectionStatus::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545120)

Комментарий исходника

```
IConnectivity
```

<a id="sym-545655"></a>

## UE::Online::FConnectivityCommon::OnConnectionStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ConnectivityCommon.h, строка 26 · prototype

```
UE_API TOnlineEvent<void (const FConnectionStatusChanged &)> UE::Online::FConnectivityCommon::OnConnectionStatusChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545121)

<a id="sym-545656"></a>

## UE::Online::FExternalUICommon::FExternalUICommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ExternalUICommon.h, строка 19 · prototype

```
UE_API UE::Online::FExternalUICommon::FExternalUICommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545122)

<a id="sym-545657"></a>

## UE::Online::FExternalUICommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ExternalUICommon.h, строка 22 · prototype

```
UE_API void UE::Online::FExternalUICommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545123)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-545658"></a>

## UE::Online::FExternalUICommon::ShowLoginUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ExternalUICommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FExternalUIShowLoginUI> UE::Online::FExternalUICommon::ShowLoginUI(FExternalUIShowLoginUI::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545124)

Комментарий исходника

```
IExternalUI
```

<a id="sym-545659"></a>

## UE::Online::FExternalUICommon::ShowFriendsUI

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ExternalUICommon.h, строка 26 · prototype

```
UE_API TOnlineAsyncOpHandle<FExternalUIShowFriendsUI> UE::Online::FExternalUICommon::ShowFriendsUI(FExternalUIShowFriendsUI::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545125)

<a id="sym-545660"></a>

## UE::Online::FExternalUICommon::OnExternalUIStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/ExternalUICommon.h, строка 28 · prototype

```
UE_API TOnlineEvent<void (const FExternalUIStatusChanged &)> UE::Online::FExternalUICommon::OnExternalUIStatusChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545126)

<a id="sym-545661"></a>

## UE::Online::IOnlineComponent::~IOnlineComponent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 11 · prototype

```
UE::Online::IOnlineComponent::~IOnlineComponent()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545662"></a>

## UE::Online::IOnlineComponent::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 13 · prototype

```
void UE::Online::IOnlineComponent::Initialize()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545663"></a>

## UE::Online::IOnlineComponent::PostInitialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 15 · prototype

```
void UE::Online::IOnlineComponent::PostInitialize()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545664"></a>

## UE::Online::IOnlineComponent::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 17 · prototype

```
void UE::Online::IOnlineComponent::UpdateConfig()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545665"></a>

## UE::Online::IOnlineComponent::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 19 · prototype

```
void UE::Online::IOnlineComponent::Tick(float DeltaSeconds)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545666"></a>

## UE::Online::IOnlineComponent::PreShutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 21 · prototype

```
void UE::Online::IOnlineComponent::PreShutdown()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545667"></a>

## UE::Online::IOnlineComponent::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/IOnlineComponent.h, строка 23 · prototype

```
void UE::Online::IOnlineComponent::Shutdown()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545668"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 21 · prototype

```
const TCHAR * UE::Online::LexToString(ELeaderboardUpdateMethod Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545127)

<a id="sym-545669"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 22 · prototype

```
void UE::Online::LexFromString(ELeaderboardUpdateMethod & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0546.md#sym-545128)

<a id="sym-545670"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 30 · prototype

```
const TCHAR * UE::Online::LexToString(ELeaderboardOrderMethod Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545129)

<a id="sym-545671"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 31 · prototype

```
void UE::Online::LexFromString(ELeaderboardOrderMethod & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0546.md#sym-545130)

<a id="sym-545672"></a>

## UE::Online::FLeaderboardsCommon::FLeaderboardsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 89 · prototype

```
UE_API UE::Online::FLeaderboardsCommon::FLeaderboardsCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545131)

<a id="sym-545673"></a>

## UE::Online::FLeaderboardsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 92 · prototype

```
UE_API void UE::Online::FLeaderboardsCommon::Initialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545132)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-545674"></a>

## UE::Online::FLeaderboardsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 93 · prototype

```
UE_API void UE::Online::FLeaderboardsCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545134)

<a id="sym-545675"></a>

## UE::Online::FLeaderboardsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 94 · prototype

```
UE_API void UE::Online::FLeaderboardsCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545135)

<a id="sym-545676"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesForUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 97 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsCommon::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545136)

Комментарий исходника

```
ILeaderboards
```

<a id="sym-545677"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesAroundRank

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 98 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsCommon::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545137)

<a id="sym-545678"></a>

## UE::Online::FLeaderboardsCommon::ReadEntriesAroundUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 99 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsCommon::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545138)

<a id="sym-545679"></a>

## UE::Online::FLeaderboardsCommon::WriteLeaderboardScores

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 102 · prototype

```
UE_API TOnlineAsyncOpHandle<FWriteLeaderboardScores> UE::Online::FLeaderboardsCommon::WriteLeaderboardScores(FWriteLeaderboardScores::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545139)

Комментарий исходника

```
Internal use only, for stats common implementation
```

<a id="sym-545680"></a>

## UE::Online::FLeaderboardsCommon::WriteLeaderboardsByStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LeaderboardsCommon.h, строка 105 · prototype

```
UE_API void UE::Online::FLeaderboardsCommon::WriteLeaderboardsByStats(const FStatsUpdated & StatsUpdated)
```

[Разбор связанной реализации](symbols-0546.md#sym-545140)

<a id="sym-545681"></a>

## UE::Online::FLobbiesCommon::FLobbiesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 19 · prototype

```
UE_API UE::Online::FLobbiesCommon::FLobbiesCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545141)

<a id="sym-545682"></a>

## UE::Online::FLobbiesCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FLobbiesCommon::Initialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545142)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-545683"></a>

## UE::Online::FLobbiesCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 23 · prototype

```
UE_API void UE::Online::FLobbiesCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545143)

<a id="sym-545684"></a>

## UE::Online::FLobbiesCommon::CreateLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 26 · prototype

```
UE_API TOnlineAsyncOpHandle<FCreateLobby> UE::Online::FLobbiesCommon::CreateLobby(FCreateLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545144)

Комментарий исходника

```
ILobbies
```

<a id="sym-545685"></a>

## UE::Online::FLobbiesCommon::FindLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FFindLobbies> UE::Online::FLobbiesCommon::FindLobbies(FFindLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545145)

<a id="sym-545686"></a>

## UE::Online::FLobbiesCommon::RestoreLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 28 · prototype

```
UE_API TOnlineAsyncOpHandle<FRestoreLobbies> UE::Online::FLobbiesCommon::RestoreLobbies(FRestoreLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545146)

<a id="sym-545687"></a>

## UE::Online::FLobbiesCommon::JoinLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FJoinLobby> UE::Online::FLobbiesCommon::JoinLobby(FJoinLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545147)

<a id="sym-545688"></a>

## UE::Online::FLobbiesCommon::LeaveLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 30 · prototype

```
UE_API TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::FLobbiesCommon::LeaveLobby(FLeaveLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545148)

<a id="sym-545689"></a>

## UE::Online::FLobbiesCommon::InviteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 31 · prototype

```
UE_API TOnlineAsyncOpHandle<FInviteLobbyMember> UE::Online::FLobbiesCommon::InviteLobbyMember(FInviteLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545149)

<a id="sym-545690"></a>

## UE::Online::FLobbiesCommon::DeclineLobbyInvitation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 32 · prototype

```
UE_API TOnlineAsyncOpHandle<FDeclineLobbyInvitation> UE::Online::FLobbiesCommon::DeclineLobbyInvitation(FDeclineLobbyInvitation::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545150)

<a id="sym-545691"></a>

## UE::Online::FLobbiesCommon::KickLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 33 · prototype

```
UE_API TOnlineAsyncOpHandle<FKickLobbyMember> UE::Online::FLobbiesCommon::KickLobbyMember(FKickLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545151)

<a id="sym-545692"></a>

## UE::Online::FLobbiesCommon::PromoteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 34 · prototype

```
UE_API TOnlineAsyncOpHandle<FPromoteLobbyMember> UE::Online::FLobbiesCommon::PromoteLobbyMember(FPromoteLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545152)

<a id="sym-545693"></a>

## UE::Online::FLobbiesCommon::ModifyLobbySchema

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 35 · prototype

```
UE_API TOnlineAsyncOpHandle<FModifyLobbySchema> UE::Online::FLobbiesCommon::ModifyLobbySchema(FModifyLobbySchema::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545153)

<a id="sym-545694"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyJoinPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 36 · prototype

```
UE_API TOnlineAsyncOpHandle<FModifyLobbyJoinPolicy> UE::Online::FLobbiesCommon::ModifyLobbyJoinPolicy(FModifyLobbyJoinPolicy::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545154)

<a id="sym-545695"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 37 · prototype

```
UE_API TOnlineAsyncOpHandle<FModifyLobbyAttributes> UE::Online::FLobbiesCommon::ModifyLobbyAttributes(FModifyLobbyAttributes::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545155)

<a id="sym-545696"></a>

## UE::Online::FLobbiesCommon::ModifyLobbyMemberAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 38 · prototype

```
UE_API TOnlineAsyncOpHandle<FModifyLobbyMemberAttributes> UE::Online::FLobbiesCommon::ModifyLobbyMemberAttributes(FModifyLobbyMemberAttributes::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545156)

<a id="sym-545697"></a>

## UE::Online::FLobbiesCommon::GetPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 39 · prototype

```
UE_API TOnlineResult<FGetPresenceLobby> UE::Online::FLobbiesCommon::GetPresenceLobby(FGetPresenceLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545157)

<a id="sym-545698"></a>

## UE::Online::FLobbiesCommon::IsPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 40 · prototype

```
UE_API TOnlineResult<FIsPresenceLobby> UE::Online::FLobbiesCommon::IsPresenceLobby(FIsPresenceLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545158)

<a id="sym-545699"></a>

## UE::Online::FLobbiesCommon::GetJoinedLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 41 · prototype

```
UE_API TOnlineResult<FGetJoinedLobbies> UE::Online::FLobbiesCommon::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545159)

<a id="sym-545700"></a>

## UE::Online::FLobbiesCommon::GetReceivedInvitations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 42 · prototype

```
UE_API TOnlineResult<FGetReceivedInvitations> UE::Online::FLobbiesCommon::GetReceivedInvitations(FGetReceivedInvitations::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545160)

<a id="sym-545701"></a>

## UE::Online::FLobbiesCommon::OnLobbyJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 44 · prototype

```
UE_API TOnlineEvent<void (const FLobbyJoined &)> UE::Online::FLobbiesCommon::OnLobbyJoined()
```

[Разбор связанной реализации](symbols-0546.md#sym-545161)

<a id="sym-545702"></a>

## UE::Online::FLobbiesCommon::OnLobbyLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 45 · prototype

```
UE_API TOnlineEvent<void (const FLobbyLeft &)> UE::Online::FLobbiesCommon::OnLobbyLeft()
```

[Разбор связанной реализации](symbols-0546.md#sym-545162)

<a id="sym-545703"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 46 · prototype

```
UE_API TOnlineEvent<void (const FLobbyMemberJoined &)> UE::Online::FLobbiesCommon::OnLobbyMemberJoined()
```

[Разбор связанной реализации](symbols-0546.md#sym-545163)

<a id="sym-545704"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 47 · prototype

```
UE_API TOnlineEvent<void (const FLobbyMemberLeft &)> UE::Online::FLobbiesCommon::OnLobbyMemberLeft()
```

[Разбор связанной реализации](symbols-0546.md#sym-545164)

<a id="sym-545705"></a>

## UE::Online::FLobbiesCommon::OnLobbyLeaderChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 48 · prototype

```
UE_API TOnlineEvent<void (const FLobbyLeaderChanged &)> UE::Online::FLobbiesCommon::OnLobbyLeaderChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545165)

<a id="sym-545706"></a>

## UE::Online::FLobbiesCommon::OnLobbySchemaChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 49 · prototype

```
UE_API TOnlineEvent<void (const FLobbySchemaChanged &)> UE::Online::FLobbiesCommon::OnLobbySchemaChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545166)

<a id="sym-545707"></a>

## UE::Online::FLobbiesCommon::OnLobbyAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 50 · prototype

```
UE_API TOnlineEvent<void (const FLobbyAttributesChanged &)> UE::Online::FLobbiesCommon::OnLobbyAttributesChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545167)

<a id="sym-545708"></a>

## UE::Online::FLobbiesCommon::OnLobbyMemberAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 51 · prototype

```
UE_API TOnlineEvent<void (const FLobbyMemberAttributesChanged &)> UE::Online::FLobbiesCommon::OnLobbyMemberAttributesChanged()
```

[Разбор связанной реализации](symbols-0546.md#sym-545168)

<a id="sym-545709"></a>

## UE::Online::FLobbiesCommon::OnLobbyInvitationAdded

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 52 · prototype

```
UE_API TOnlineEvent<void (const FLobbyInvitationAdded &)> UE::Online::FLobbiesCommon::OnLobbyInvitationAdded()
```

[Разбор связанной реализации](symbols-0546.md#sym-545169)

<a id="sym-545710"></a>

## UE::Online::FLobbiesCommon::OnLobbyInvitationRemoved

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 53 · prototype

```
UE_API TOnlineEvent<void (const FLobbyInvitationRemoved &)> UE::Online::FLobbiesCommon::OnLobbyInvitationRemoved()
```

[Разбор связанной реализации](symbols-0546.md#sym-545170)

<a id="sym-545711"></a>

## UE::Online::FLobbiesCommon::OnUILobbyJoinRequested

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 54 · prototype

```
UE_API TOnlineEvent<void (const FUILobbyJoinRequested &)> UE::Online::FLobbiesCommon::OnUILobbyJoinRequested()
```

[Разбор связанной реализации](symbols-0546.md#sym-545171)

<a id="sym-545712"></a>

## UE::Online::FLobbiesCommon::FunctionalTest

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommon.h, строка 58 · prototype

```
UE_API TOnlineAsyncOpHandle<FFunctionalTestLobbies> UE::Online::FLobbiesCommon::FunctionalTest(FFunctionalTestLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545172)

<a id="sym-545713"></a>

## UE::Online::WhenAll

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 39 · function

```
TFuture<TArray<AwaitedType>> UE::Online::WhenAll(TArray<TFuture<AwaitedType>> && Futures)
```

AST · строки 39–72

```
41 Операция — struct FWhenAllState { TArray<TFuture<AwaitedType>> Futures; TArray<AwaitedType> Results; TPromise<TArray<AwaitedType>> FinalPromise; }
48 Если (Futures.IsEmpty())
50   Возвращает MakeFulfilledPromise<TArray<AwaitedType>>().GetFuture()
52 Иначе
54   Объявляет — TSharedRef<FWhenAllState> WhenAllState = MakeShared<FWhenAllState>();
55   Записывает в WhenAllState->Futures значение MoveTemp(Futures)
57   Перебор — for (TFuture<AwaitedType>& Future : WhenAllState->Futures)
59     Вызывает Future.Then([WhenAllState](TFuture<AwaitedType>&& AwaitedResult) { WhenAllState->Results.Emplace(MoveTempIfPossible(AwaitedResult.Get())); if (WhenAllState->Futures.Num() == WhenAllState->Results.Num()) { WhenAllState->FinalPromise.EmplaceValue(MoveTemp(WhenAllState->Results)); } })
70   Возвращает WhenAllState->FinalPromise.GetFuture()
```

<a id="sym-545714"></a>

## UE::Online::WhenAll::__anon88e334f90102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 60 · function

```
UE::Online::WhenAll::__anon88e334f90102(TFuture<AwaitedType>&& AwaitedResult)
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [WhenAllState]
61 Вызывает WhenAllState->Results.Emplace(MoveTempIfPossible(AwaitedResult.Get()))
63 Если (WhenAllState->Futures.Num() == WhenAllState->Results.Num())
65   Вызывает WhenAllState->FinalPromise.EmplaceValue(MoveTemp(WhenAllState->Results))
```

<a id="sym-545715"></a>

## UE::Online::FSchemaCategoryInstanceLobbySnapshotAccessor::FSchemaCategoryInstanceLobbySnapshotAccessor

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 80 · function

```
UE::Online::FSchemaCategoryInstanceLobbySnapshotAccessor::FSchemaCategoryInstanceLobbySnapshotAccessor(TMap<FSchemaAttributeId,FSchemaVariant> & InClientSnapshot)
```

AST · строки 80–83

```
81 Инициализирует — : ClientSnapshot(InClientSnapshot)
82 Пустое тело функции.
```

<a id="sym-545716"></a>

## UE::Online::FSchemaCategoryInstanceLobbySnapshotAccessor::GetMutableClientSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 85 · function

```
TMap<FSchemaAttributeId,FSchemaVariant> & UE::Online::FSchemaCategoryInstanceLobbySnapshotAccessor::GetMutableClientSnapshot()
```

Границы Ctags · строки 85–88

```
87 Возвращает ClientSnapshot
```

<a id="sym-545717"></a>

## UE::Online::FLobbyInternal::FLobbyInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 104 · function

```
UE::Online::FLobbyInternal::FLobbyInternal(const TSharedRef<const FSchemaRegistry> & SchemaRegistry)
```

AST · строки 104–108

```
105 Инициализирует — : FLobby() , SchemaData(FSchemaId(), LobbyBaseSchemaId, LobbySchemaCategoryId, SchemaRegistry, Attributes)
107 Пустое тело функции.
```

<a id="sym-545718"></a>

## UE::Online::FLobbyMemberInternal::FLobbyMemberInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 118 · function

```
UE::Online::FLobbyMemberInternal::FLobbyMemberInternal(const TSharedRef<const FSchemaRegistry> & SchemaRegistry,const FSchemaId & DerivedSchemaId=FSchemaId ())
```

AST · строки 118–122

```
119 Инициализирует — : FLobbyMember() , SchemaData(DerivedSchemaId, LobbyBaseSchemaId, LobbyMemberSchemaCategoryId, SchemaRegistry, Attributes)
121 Пустое тело функции.
```

<a id="sym-545719"></a>

## UE::Online::FLobbyClientData::FLobbyClientData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 276 · prototype

```
UE_API UE::Online::FLobbyClientData::FLobbyClientData(FLobbyId LobbyId,const TSharedRef<const FSchemaRegistry> & InSchemaRegistry)
```

[Разбор связанной реализации](symbols-0546.md#sym-545265)

<a id="sym-545720"></a>

## UE::Online::FLobbyClientData::GetPublicDataPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 278 · function

```
TSharedRef<const FLobby> UE::Online::FLobbyClientData::GetPublicDataPtr() const
```

AST · строки 278–278

```
278 Возвращает InternalPublicData
```

<a id="sym-545721"></a>

## UE::Online::FLobbyClientData::GetPublicData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 279 · function

```
const FLobby & UE::Online::FLobbyClientData::GetPublicData() const
```

Границы Ctags · строки 279–279

```
279 Возвращает *InternalPublicData
```

<a id="sym-545722"></a>

## UE::Online::FLobbyClientData::GetMemberData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 281 · prototype

```
UE_API TSharedPtr<const FLobbyMemberInternal> UE::Online::FLobbyClientData::GetMemberData(FAccountId MemberAccountId) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545266)

<a id="sym-545723"></a>

## UE::Online::FLobbyClientData::PrepareServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 288 · prototype

```
UE_API TOnlineResult<FLobbyClientDataPrepareServiceSnapshot> UE::Online::FLobbyClientData::PrepareServiceSnapshot(FLobbyClientDataPrepareServiceSnapshot::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545267)

Комментарий исходника

```
Apply updated lobby data and generate changes.
The LeaveReason provides context for members who have left since the most recent snapshot.
Changing a lobby generates events for the local client.
```

<a id="sym-545724"></a>

## UE::Online::FLobbyClientData::CommitServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 289 · prototype

```
UE_API FLobbyClientDataCommitServiceSnapshot::Result UE::Online::FLobbyClientData::CommitServiceSnapshot(FLobbyClientDataCommitServiceSnapshot::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545268)

<a id="sym-545725"></a>

## UE::Online::FLobbyClientData::PrepareClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 291 · prototype

```
UE_API TOnlineResult<FLobbyClientDataPrepareClientChanges> UE::Online::FLobbyClientData::PrepareClientChanges(FLobbyClientDataPrepareClientChanges::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545269)

<a id="sym-545726"></a>

## UE::Online::FLobbyClientData::CommitClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 292 · prototype

```
UE_API FLobbyClientDataCommitClientChanges::Result UE::Online::FLobbyClientData::CommitClientChanges(FLobbyClientDataCommitClientChanges::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545270)

<a id="sym-545727"></a>

## UE::Online::FLobbyClientData::ResetPreparedChanges

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 295 · prototype

```
UE_API void UE::Online::FLobbyClientData::ResetPreparedChanges() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545271)

<a id="sym-545728"></a>

## UE::Online::FLobbyClientData::AddMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 296 · prototype

```
UE_API void UE::Online::FLobbyClientData::AddMember(const TSharedRef<FLobbyMemberInternal> & Member)
```

[Разбор связанной реализации](symbols-0546.md#sym-545272)

<a id="sym-545729"></a>

## UE::Online::FLobbyClientData::RemoveMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/LobbiesCommonTypes.h, строка 297 · prototype

```
UE_API void UE::Online::FLobbyClientData::RemoveMember(const TSharedRef<FLobbyMemberInternal> & Member)
```

[Разбор связанной реализации](symbols-0546.md#sym-545273)

<a id="sym-545730"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 22 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSchemaVariant & Data)
```

[Разбор связанной реализации](symbols-0546.md#sym-545274)

<a id="sym-545731"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 23 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FCustomSessionSetting & CustomSessionSetting)
```

[Разбор связанной реализации](symbols-0546.md#sym-545275)

<a id="sym-545732"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 24 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FCustomSessionSettingsMap & CustomSessionSettingsMap)
```

[Разбор связанной реализации](symbols-0546.md#sym-545276)

<a id="sym-545733"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 25 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0546.md#sym-545278)

<a id="sym-545734"></a>

## UE::Online::NboSerializerCommonSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 26 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionCommon & Session)
```

[Разбор связанной реализации](symbols-0546.md#sym-545279)

<a id="sym-545735"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 30 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSchemaVariant & Data)
```

[Разбор связанной реализации](symbols-0546.md#sym-545280)

<a id="sym-545736"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 31 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FCustomSessionSetting & CustomSessionSetting)
```

[Разбор связанной реализации](symbols-0546.md#sym-545281)

<a id="sym-545737"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 32 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FCustomSessionSettingsMap & CustomSessionSettingsMap)
```

[Разбор связанной реализации](symbols-0546.md#sym-545282)

<a id="sym-545738"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 33 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0546.md#sym-545284)

<a id="sym-545739"></a>

## UE::Online::NboSerializerCommonSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/NboSerializerCommonSvc.h, строка 34 · prototype

```
void UE::Online::NboSerializerCommonSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionCommon & Session)
```

[Разбор связанной реализации](symbols-0546.md#sym-545285)

<a id="sym-545740"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::FOnlineAsyncExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 37 · function

```
UE::Online::FOnlineAsyncExecutionPolicy::FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy InExecutionPolicy)
```

AST · строки 37–40

```
38 Инициализирует — : ExecutionPolicy(InExecutionPolicy)
39 Пустое тело функции.
```

<a id="sym-545741"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::RunOnGameThread

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 42 · function

```
FOnlineAsyncExecutionPolicy UE::Online::FOnlineAsyncExecutionPolicy::RunOnGameThread()
```

Возвращает результат FOnlineAsyncExecutionPolicy с аргументами EOnlineAsyncExecutionPolicy::RunOnGameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy::RunOnGameThread)
```

<a id="sym-545742"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::RunOnNextTick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 43 · function

```
FOnlineAsyncExecutionPolicy UE::Online::FOnlineAsyncExecutionPolicy::RunOnNextTick()
```

Возвращает результат FOnlineAsyncExecutionPolicy с аргументами EOnlineAsyncExecutionPolicy::RunOnNextTick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy::RunOnNextTick)
```

<a id="sym-545743"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::RunOnThreadPool

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 44 · function

```
FOnlineAsyncExecutionPolicy UE::Online::FOnlineAsyncExecutionPolicy::RunOnThreadPool()
```

Возвращает результат FOnlineAsyncExecutionPolicy с аргументами EOnlineAsyncExecutionPolicy::RunOnThreadPool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy::RunOnThreadPool)
```

<a id="sym-545744"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::RunOnTaskGraph

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 45 · function

```
FOnlineAsyncExecutionPolicy UE::Online::FOnlineAsyncExecutionPolicy::RunOnTaskGraph()
```

Возвращает результат FOnlineAsyncExecutionPolicy с аргументами EOnlineAsyncExecutionPolicy::RunOnTaskGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy::RunOnTaskGraph)
```

<a id="sym-545745"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::RunImmediately

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 46 · function

```
FOnlineAsyncExecutionPolicy UE::Online::FOnlineAsyncExecutionPolicy::RunImmediately()
```

Возвращает результат FOnlineAsyncExecutionPolicy с аргументами EOnlineAsyncExecutionPolicy::RunImmediately. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FOnlineAsyncExecutionPolicy(EOnlineAsyncExecutionPolicy::RunImmediately)
```

<a id="sym-545746"></a>

## UE::Online::FOnlineAsyncExecutionPolicy::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 48 · function

```
const EOnlineAsyncExecutionPolicy & UE::Online::FOnlineAsyncExecutionPolicy::GetExecutionPolicy() const
```

Границы Ctags · строки 48–48

```
48 Возвращает ExecutionPolicy
```

<a id="sym-545747"></a>

## UE::Online::TDefaultErrorResultInternal::TDefaultErrorResultInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 61 · function

```
UE::Online::TDefaultErrorResultInternal::TDefaultErrorResultInternal()
```

AST · строки 61–64

```
62 Инициализирует — : TResult<Result, FOnlineError>(Errors::Unknown())
63 Пустое тело функции.
```

<a id="sym-545748"></a>

## UE::Online::TDefaultErrorResult::TDefaultErrorResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 73 · function

```
UE::Online::TDefaultErrorResult::TDefaultErrorResult()
```

AST · строки 73–76

```
74 Инициализирует — : TOnlineResult<OpType>(Errors::Unknown())
75 Пустое тело функции.
```

<a id="sym-545749"></a>

## UE::Online::TContinuationResult::Repeat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 83 · function

```
TContinuationResult UE::Online::TContinuationResult::Repeat()
```

AST · строки 83–83

```
83 Возвращает TContinuationResult<TResultType>()
```

<a id="sym-545750"></a>

## UE::Online::TContinuationResult::Complete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 84 · function

```
TContinuationResult UE::Online::TContinuationResult::Complete(TResultType && InResult)
```

AST · строки 84–84

```
84 Возвращает TContinuationResult(MoveTempIfPossible(InResult))
```

<a id="sym-545751"></a>

## UE::Online::TContinuationResult::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 85 · function

```
bool UE::Online::TContinuationResult::IsComplete() const
```

Возвращает результат Result.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает Result.IsSet()
```

<a id="sym-545752"></a>

## UE::Online::TContinuationResult::GetResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 86 · function

```
TResultType & UE::Online::TContinuationResult::GetResult()
```

Возвращает результат Result.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает Result.GetValue()
```

<a id="sym-545753"></a>

## UE::Online::TContinuationResult::GetResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 87 · function

```
const TResultType & UE::Online::TContinuationResult::GetResult() const
```

Возвращает результат Result.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает Result.GetValue()
```

<a id="sym-545754"></a>

## UE::Online::TContinuationResult::TContinuationResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 90 · function

```
UE::Online::TContinuationResult::TContinuationResult()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-545755"></a>

## UE::Online::TContinuationResult::TContinuationResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 93 · function

```
UE::Online::TContinuationResult::TContinuationResult(TResultType && InResult)
```

AST · строки 93–95

```
93 Инициализирует — : Result(InResult)
94 Пустое тело функции.
```

<a id="sym-545756"></a>

## UE::Online::TContinuationResult::Repeat

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 103 · function

```
TContinuationResult UE::Online::TContinuationResult::Repeat()
```

AST · строки 103–103

```
103 Возвращает TContinuationResult<void>()
```

<a id="sym-545757"></a>

## UE::Online::TContinuationResult::Complete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 104 · function

```
TContinuationResult UE::Online::TContinuationResult::Complete()
```

AST · строки 104–104

```
104 Возвращает TContinuationResult(FIsCompleteTag())
```

<a id="sym-545758"></a>

## UE::Online::TContinuationResult::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 105 · function

```
bool UE::Online::TContinuationResult::IsComplete() const
```

AST · строки 105–105

```
105 Возвращает bIsComplete
```

<a id="sym-545759"></a>

## UE::Online::TContinuationResult::TContinuationResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 109 · function

```
UE::Online::TContinuationResult::TContinuationResult()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-545760"></a>

## UE::Online::TContinuationResult::TContinuationResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 112 · function

```
UE::Online::TContinuationResult::TContinuationResult(const FIsCompleteTag &)
```

AST · строки 112–114

```
112 Инициализирует — : bIsComplete(true)
113 Пустое тело функции.
```

<a id="sym-545761"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 134 · function

```
FString UE::Online::ToLogString(const TDefaultErrorResultInternal<T> & Result)
```

AST · строки 134–144

```
136 Если (Result.IsOk())
138   Возвращает ToLogString(Result.GetOkValue())
140 Иначе
142   Возвращает ToLogString(Result.GetErrorValue())
```

<a id="sym-545762"></a>

## UE::Online::Private::FOnlineOperationData::Set

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 153 · function

```
void UE::Online::Private::FOnlineOperationData::Set(const FString & Key,T && InData)
```

AST · строки 153–156

```
155 Вызывает Data.Add(FOperationDataKey{ TOnlineTypeInfo<T>::GetTypeName(), Key }, MakeUnique<TData<T>>(MoveTemp(InData)))
```

<a id="sym-545763"></a>

## UE::Online::Private::FOnlineOperationData::Set

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 159 · function

```
void UE::Online::Private::FOnlineOperationData::Set(const FString & Key,const T & InData)
```

AST · строки 159–162

```
161 Вызывает Data.Add(FOperationDataKey{ TOnlineTypeInfo<T>::GetTypeName(), Key }, MakeUnique<TData<T>>(InData))
```

<a id="sym-545764"></a>

## UE::Online::Private::FOnlineOperationData::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 165 · function

```
const T * UE::Online::Private::FOnlineOperationData::Get(const FString & Key) const
```

AST · строки 165–173

```
167 Если (auto Value = Data.Find(FOperationDataKey{ TOnlineTypeInfo<T>::GetTypeName(), Key }))
169   Возвращает static_cast<const T*>((*Value)->GetData())
172 Возвращает nullptr
```

<a id="sym-545765"></a>

## UE::Online::Private::FOnlineOperationData::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 176 · function

```
T * UE::Online::Private::FOnlineOperationData::Get(const FString & Key)
```

AST · строки 176–184

```
178 Если (auto Value = Data.Find(FOperationDataKey{ TOnlineTypeInfo<T>::GetTypeName(), Key }))
180   Возвращает static_cast<T*>((*Value)->GetData())
183 Возвращает nullptr
```

<a id="sym-545766"></a>

## UE::Online::Private::FOnlineOperationData::FOperationDataKey::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 191 · function

```
bool UE::Online::Private::FOnlineOperationData::FOperationDataKey::operator ==(const FOperationDataKey & Other) const
```

AST · строки 191–194

```
193 Возвращает TypeName == Other.TypeName && Key == Other.Key
```

<a id="sym-545767"></a>

## UE::Online::Private::FOnlineOperationData::IData::~IData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 201 · prototype

```
UE::Online::Private::FOnlineOperationData::IData::~IData()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545768"></a>

## UE::Online::Private::FOnlineOperationData::IData::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 202 · prototype

```
FOnlineTypeName UE::Online::Private::FOnlineOperationData::IData::GetTypeName()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545769"></a>

## UE::Online::Private::FOnlineOperationData::IData::GetData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 203 · prototype

```
void * UE::Online::Private::FOnlineOperationData::IData::GetData()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545770"></a>

## UE::Online::Private::FOnlineOperationData::IData::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 206 · function

```
const T * UE::Online::Private::FOnlineOperationData::IData::Get()
```

AST · строки 206–214

```
208 Если (GetTypeName() == TOnlineTypeInfo<T>::GetTypeName())
210   Возвращает static_cast<T*>(GetData())
213 Возвращает nullptr
```

<a id="sym-545771"></a>

## UE::Online::Private::FOnlineOperationData::TData::TData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 221 · function

```
UE::Online::Private::FOnlineOperationData::TData::TData(const T & InData)
```

AST · строки 221–224

```
222 Инициализирует — : Data(InData)
223 Пустое тело функции.
```

<a id="sym-545772"></a>

## UE::Online::Private::FOnlineOperationData::TData::TData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 226 · function

```
UE::Online::Private::FOnlineOperationData::TData::TData(T && InData)
```

AST · строки 226–229

```
227 Инициализирует — : Data(MoveTemp(InData))
228 Пустое тело функции.
```

<a id="sym-545773"></a>

## UE::Online::Private::FOnlineOperationData::TData::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 231 · function

```
FOnlineTypeName UE::Online::Private::FOnlineOperationData::TData::GetTypeName()
```

AST · строки 231–234

```
233 Возвращает TOnlineTypeInfo<T>::GetTypeName()
```

<a id="sym-545774"></a>

## UE::Online::Private::FOnlineOperationData::TData::GetData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 236 · function

```
void * UE::Online::Private::FOnlineOperationData::TData::GetData()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 236–239

```
238 Возвращает &Data
```

<a id="sym-545775"></a>

## UE::Online::Private::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 250 · function

```
uint32 UE::Online::Private::GetTypeHash(const FOnlineOperationData::FOperationDataKey & Key)
```

AST · строки 250–254

```
252 Объявляет — using ::GetTypeHash;
253 Возвращает HashCombine(GetTypeHash(Key.TypeName), GetTypeHash(Key.Key))
```

<a id="sym-545776"></a>

## UE::Online::Private::IStep::~IStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 361 · prototype

```
UE::Online::Private::IStep::~IStep()
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545777"></a>

## UE::Online::Private::IStep::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 362 · prototype

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::IStep::GetExecutionPolicy() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545778"></a>

## UE::Online::Private::IStep::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 363 · prototype

```
void UE::Online::Private::IStep::Execute()
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545779"></a>

## UE::Online::Private::TStep::TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 370 · function

```
UE::Online::Private::TStep::TStep(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 370–373

```
371 Инициализирует — : ExecutionPolicy(MoveTemp(InExecutionPolicy))
372 Пустое тело функции.
```

<a id="sym-545780"></a>

## UE::Online::Private::TStep::~TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 375 · function

```
UE::Online::Private::TStep::~TStep()
```

AST · строки 375–381

```
377 Если (bResultSet)
379   Вызывает DestructItem(Result.GetTypedPtr())
```

<a id="sym-545781"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 384 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 384–426

```
386 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { TPromise<ResultType> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation](const ResultType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } }); Callable(*PinnedOperation, MoveTempIfPossible(LastResult), MoveTemp(Promise)); } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation, MoveTempIfPossible(LastResult)) .Next([this, WeakOperation](const ResultType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } }); } else { EmplaceResult(Callable(*PinnedOperation, MoveTempIfPossible(LastResult))); PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545782"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 387 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102()
```

Лямбда AST · строки 387–425

```
386 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
388 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
389 Если (PinnedOperation)
391   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
393     Объявляет — TPromise<ResultType> Promise;
395     Вызывает Promise.GetFuture() .Next([this, WeakOperation](const ResultType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } })
405     Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResult), MoveTemp(Promise))
407   Иначе
407     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
409       Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResult)) .Next([this, WeakOperation](const ResultType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } })
419     Иначе
421       Вызывает EmplaceResult(Callable(*PinnedOperation, MoveTempIfPossible(LastResult)))
422       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545783"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102::__anon12c232fd0202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 397 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102::__anon12c232fd0202(const ResultType& Value)
```

Лямбда AST · строки 397–403

```
396 Захват лямбды — [this, WeakOperation]
398 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
400   Вызывает EmplaceResult(Value)
401   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545784"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102::__anon12c232fd0302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 411 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0102::__anon12c232fd0302(const ResultType& Value)
```

Лямбда AST · строки 411–417

```
410 Захват лямбды — [this, WeakOperation]
412 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
414   Вызывает EmplaceResult(Value)
415   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545785"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 429 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,CallableType && InCallable)
```

AST · строки 429–471

```
431 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { TPromise<ResultType> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation](ResultType&& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Forward<ResultType>(Value)); PinnedOperation2->ExecuteNextStep(); } }); Callable(*PinnedOperation, MoveTemp(Promise)); } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation) .Next([this, WeakOperation](ResultType&& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Forward<ResultType>(Value)); PinnedOperation2->ExecuteNextStep(); } }); } else { EmplaceResult(Callable(*PinnedOperation)); PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545786"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 432 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402()
```

Лямбда AST · строки 432–470

```
431 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]
433 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
434 Если (PinnedOperation)
436   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
438     Объявляет — TPromise<ResultType> Promise;
440     Вызывает Promise.GetFuture() .Next([this, WeakOperation](ResultType&& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Forward<ResultType>(Value)); PinnedOperation2->ExecuteNextStep(); } })
450     Вызывает Callable(*PinnedOperation, MoveTemp(Promise))
452   Иначе
452     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
454       Вызывает Callable(*PinnedOperation) .Next([this, WeakOperation](ResultType&& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { EmplaceResult(Forward<ResultType>(Value)); PinnedOperation2->ExecuteNextStep(); } })
464     Иначе
466       Вызывает EmplaceResult(Callable(*PinnedOperation))
467       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545787"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402::__anon12c232fd0502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 442 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402::__anon12c232fd0502(ResultType&& Value)
```

Лямбда AST · строки 442–448

```
441 Захват лямбды — [this, WeakOperation]
443 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
445   Вызывает EmplaceResult(Forward<ResultType>(Value))
446   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545788"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402::__anon12c232fd0602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 456 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0402::__anon12c232fd0602(ResultType&& Value)
```

Лямбда AST · строки 456–462

```
455 Захват лямбды — [this, WeakOperation]
457 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
459   Вызывает EmplaceResult(Forward<ResultType>(Value))
460   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545789"></a>

## UE::Online::Private::TStep::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 473 · function

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::TStep::GetExecutionPolicy() const
```

Границы Ctags · строки 473–476

```
475 Возвращает ExecutionPolicy
```

<a id="sym-545790"></a>

## UE::Online::Private::TStep::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 478 · function

```
void UE::Online::Private::TStep::Execute()
```

AST с фрагментами · строки 478–482

```
480 Вызывает check(ExecFunction)
481 Вызывает ExecFunction()
```

<a id="sym-545791"></a>

## UE::Online::Private::TStep::GetResultRef

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 485 · function

```
ResultType & UE::Online::Private::TStep::GetResultRef()
```

Границы Ctags · строки 485–488

```
487 Возвращает *Result.GetTypedPtr()
```

<a id="sym-545792"></a>

## UE::Online::Private::TStep::EmplaceResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 492 · function

```
void UE::Online::Private::TStep::EmplaceResult(ArgTypes &&...Args)
```

AST с фрагментами · строки 492–497

```
494 Вызывает check(!bResultSet)
495 Операция — new(Result.GetTypedPtr()) ResultType(Forward<ArgTypes>(Args)...)
496 Записывает в bResultSet значение true
```

<a id="sym-545793"></a>

## UE::Online::Private::TStep::TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 510 · function

```
UE::Online::Private::TStep::TStep(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 510–513

```
511 Инициализирует — : ExecutionPolicy(MoveTemp(InExecutionPolicy))
512 Пустое тело функции.
```

<a id="sym-545794"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 516 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 516–541

```
518 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation, MoveTempIfPossible(LastResult)) .Next([this, WeakOperation]() { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { PinnedOperation2->ExecuteNextStep(); } }); } else { Callable(*PinnedOperation, MoveTempIfPossible(LastResult)); PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545795"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 519 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0702()
```

Лямбда AST · строки 519–540

```
518 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
520 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
521 Если (PinnedOperation)
523   Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
525     Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResult)) .Next([this, WeakOperation]() { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { PinnedOperation2->ExecuteNextStep(); } })
534   Иначе
536     Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResult))
537     Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545796"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0702::__anon12c232fd0802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 527 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0702::__anon12c232fd0802()
```

Лямбда AST · строки 527–532

```
526 Захват лямбды — [this, WeakOperation]
528 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
530   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545797"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 544 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,CallableType && InCallable)
```

AST · строки 544–569

```
546 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation) .Next([this, WeakOperation]() { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { PinnedOperation2->ExecuteNextStep(); } }); } else { Callable(*PinnedOperation); PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545798"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 547 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0902()
```

Лямбда AST · строки 547–568

```
546 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]
548 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
549 Если (PinnedOperation)
551   Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
553     Вызывает Callable(*PinnedOperation) .Next([this, WeakOperation]() { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { PinnedOperation2->ExecuteNextStep(); } })
562   Иначе
564     Вызывает Callable(*PinnedOperation)
565     Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545799"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0902::__anon12c232fd0a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 555 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0902::__anon12c232fd0a02()
```

Лямбда AST · строки 555–560

```
554 Захват лямбды — [this, WeakOperation]
556 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
558   Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545800"></a>

## UE::Online::Private::TStep::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 571 · function

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::TStep::GetExecutionPolicy() const
```

Границы Ctags · строки 571–574

```
573 Возвращает ExecutionPolicy
```

<a id="sym-545801"></a>

## UE::Online::Private::TStep::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 576 · function

```
void UE::Online::Private::TStep::Execute()
```

AST с фрагментами · строки 576–580

```
578 Вызывает check(ExecFunction)
579 Вызывает ExecFunction()
```

<a id="sym-545802"></a>

## UE::Online::Private::TStep::TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 591 · function

```
UE::Online::Private::TStep::TStep(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 591–594

```
592 Инициализирует — : ExecutionPolicy(MoveTemp(InExecutionPolicy))
593 Пустое тело функции.
```

<a id="sym-545803"></a>

## UE::Online::Private::TStep::~TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 596 · function

```
UE::Online::Private::TStep::~TStep()
```

AST · строки 596–602

```
598 Если (bResultSet)
600   Вызывает DestructItem(Result.GetTypedPtr())
```

<a id="sym-545804"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 605 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 605–668

```
607 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { TPromise<TContinuationResult<ResultType>> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } }); Callable(*PinnedOperation, MoveTempIfPossible(LastResult), MoveTemp(Promise)); } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation, LastResult) .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value.GetResult()); PinnedOperation2->ExecuteNextStep(); } } }); } else { const TContinuationResult<ResultType>& Value = Callable(*PinnedOperation, LastResult); if (!Value.IsComplete()) { PinnedOperation->ExecuteRepeatStep(); } else { EmplaceResult(Value.GetResult()); PinnedOperation->ExecuteNextStep(); } } } }
```

<a id="sym-545805"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 608 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02()
```

Лямбда AST · строки 608–667

```
607 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
609 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
610 Если (PinnedOperation)
612   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
614     Объявляет — TPromise<TContinuationResult<ResultType>> Promise;
616     Вызывает Promise.GetFuture() .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } })
632     Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResult), MoveTemp(Promise))
634   Иначе
634     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
636       Вызывает Callable(*PinnedOperation, LastResult) .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value.GetResult()); PinnedOperation2->ExecuteNextStep(); } } })
653     Иначе
655       Объявляет — const TContinuationResult<ResultType>& Value = Callable(*PinnedOperation, LastResult);
656       Если (!Value.IsComplete())
658         Вызывает PinnedOperation->ExecuteRepeatStep()
660       Иначе
662         Вызывает EmplaceResult(Value.GetResult())
663         Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545806"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02::__anon12c232fd0c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 618 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02::__anon12c232fd0c02(const TContinuationResult<ResultType>& Value)
```

Лямбда AST · строки 618–631

```
617 Захват лямбды — [this, WeakOperation]
619 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
621   Если (!Value.IsComplete())
623     Вызывает PinnedOperation2->ExecuteRepeatStep()
625   Иначе
627     Вызывает EmplaceResult(Value)
628     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545807"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02::__anon12c232fd0d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 638 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0b02::__anon12c232fd0d02(const TContinuationResult<ResultType>& Value)
```

Лямбда AST · строки 638–651

```
637 Захват лямбды — [this, WeakOperation]
639 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
641   Если (!Value.IsComplete())
643     Вызывает PinnedOperation2->ExecuteRepeatStep()
645   Иначе
647     Вызывает EmplaceResult(Value.GetResult())
648     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545808"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 671 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,CallableType && InCallable)
```

AST · строки 671–734

```
673 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { TPromise<TContinuationResult<ResultType>> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } }); Callable(*PinnedOperation, MoveTemp(Promise)); } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation) .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } }); } else { const TContinuationResult<ResultType>& Value = Callable(*PinnedOperation); if (!Value.IsComplete()) { PinnedOperation->ExecuteRepeatStep(); } else { EmplaceResult(Value.GetResult()); PinnedOperation->ExecuteNextStep(); } } } }
```

<a id="sym-545809"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 674 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02()
```

Лямбда AST · строки 674–733

```
673 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]
675 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
676 Если (PinnedOperation)
678   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
680     Объявляет — TPromise<TContinuationResult<ResultType>> Promise;
682     Вызывает Promise.GetFuture() .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } })
698     Вызывает Callable(*PinnedOperation, MoveTemp(Promise))
700   Иначе
700     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
702       Вызывает Callable(*PinnedOperation) .Next([this, WeakOperation](const TContinuationResult<ResultType>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { EmplaceResult(Value); PinnedOperation2->ExecuteNextStep(); } } })
719     Иначе
721       Объявляет — const TContinuationResult<ResultType>& Value = Callable(*PinnedOperation);
722       Если (!Value.IsComplete())
724         Вызывает PinnedOperation->ExecuteRepeatStep()
726       Иначе
728         Вызывает EmplaceResult(Value.GetResult())
729         Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545810"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02::__anon12c232fd0f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 684 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02::__anon12c232fd0f02(const TContinuationResult<ResultType>& Value)
```

Лямбда AST · строки 684–697

```
683 Захват лямбды — [this, WeakOperation]
685 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
687   Если (!Value.IsComplete())
689     Вызывает PinnedOperation2->ExecuteRepeatStep()
691   Иначе
693     Вызывает EmplaceResult(Value)
694     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545811"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02::__anon12c232fd1002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 704 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd0e02::__anon12c232fd1002(const TContinuationResult<ResultType>& Value)
```

Лямбда AST · строки 704–717

```
703 Захват лямбды — [this, WeakOperation]
705 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
707   Если (!Value.IsComplete())
709     Вызывает PinnedOperation2->ExecuteRepeatStep()
711   Иначе
713     Вызывает EmplaceResult(Value)
714     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545812"></a>

## UE::Online::Private::TStep::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 736 · function

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::TStep::GetExecutionPolicy() const
```

Границы Ctags · строки 736–739

```
738 Возвращает ExecutionPolicy
```

<a id="sym-545813"></a>

## UE::Online::Private::TStep::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 741 · function

```
void UE::Online::Private::TStep::Execute()
```

AST с фрагментами · строки 741–747

```
744 Вызывает check(ExecutionPolicy.GetExecutionPolicy() != EOnlineAsyncExecutionPolicy::RunOnGameThread)
745 Вызывает check(ExecFunction)
746 Вызывает ExecFunction()
```

<a id="sym-545814"></a>

## UE::Online::Private::TStep::GetResultRef

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 750 · function

```
ResultType & UE::Online::Private::TStep::GetResultRef()
```

Границы Ctags · строки 750–753

```
752 Возвращает *Result.GetTypedPtr()
```

<a id="sym-545815"></a>

## UE::Online::Private::TStep::EmplaceResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 757 · function

```
void UE::Online::Private::TStep::EmplaceResult(ArgTypes &&...Args)
```

AST с фрагментами · строки 757–762

```
759 Вызывает check(!bResultSet)
760 Операция — new(Result.GetTypedPtr()) ResultType(Forward<ArgTypes>(Args)...)
761 Записывает в bResultSet значение true
```

<a id="sym-545816"></a>

## UE::Online::Private::TStep::TStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 774 · function

```
UE::Online::Private::TStep::TStep(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 774–777

```
775 Инициализирует — : ExecutionPolicy(MoveTemp(InExecutionPolicy))
776 Пустое тело функции.
```

<a id="sym-545817"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 780 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 780–819

```
782 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation, LastResult) .Next([this, WeakOperation](const TContinuationResult<void>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { PinnedOperation2->ExecuteNextStep(); } } }); } else { const TContinuationResult<void>& Value = Callable(*PinnedOperation, LastResult); if (!Value.IsComplete()) { PinnedOperation->ExecuteRepeatStep(); } else { PinnedOperation->ExecuteNextStep(); } } } }
```

<a id="sym-545818"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 783 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1102()
```

Лямбда AST · строки 783–818

```
782 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
784 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
785 Если (PinnedOperation)
787   Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
789     Вызывает Callable(*PinnedOperation, LastResult) .Next([this, WeakOperation](const TContinuationResult<void>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { PinnedOperation2->ExecuteNextStep(); } } })
805   Иначе
807     Объявляет — const TContinuationResult<void>& Value = Callable(*PinnedOperation, LastResult);
808     Если (!Value.IsComplete())
810       Вызывает PinnedOperation->ExecuteRepeatStep()
812     Иначе
814       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545819"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1102::__anon12c232fd1202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 791 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1102::__anon12c232fd1202(const TContinuationResult<void>& Value)
```

Лямбда AST · строки 791–803

```
790 Захват лямбды — [this, WeakOperation]
792 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
794   Если (!Value.IsComplete())
796     Вызывает PinnedOperation2->ExecuteRepeatStep()
798   Иначе
800     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545820"></a>

## UE::Online::Private::TStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 822 · function

```
void UE::Online::Private::TStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,CallableType && InCallable)
```

AST · строки 822–862

```
824 Записывает в ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { Callable(*PinnedOperation) .Next([this, WeakOperation](const TContinuationResult<void>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { PinnedOperation2->ExecuteNextStep(); } } }); } else { const TContinuationResult<void>& Value = Callable(*PinnedOperation); if (!Value.IsComplete()) { PinnedOperation->ExecuteRepeatStep(); } else { PinnedOperation->ExecuteNextStep(); } } } }
```

<a id="sym-545821"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 825 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1302()
```

Лямбда AST · строки 825–861

```
824 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), Callable = MoveTemp(InCallable)]
826 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
827 Если (PinnedOperation)
829   Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
831     Вызывает Callable(*PinnedOperation) .Next([this, WeakOperation](const TContinuationResult<void>& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if (!Value.IsComplete()) { PinnedOperation2->ExecuteRepeatStep(); } else { PinnedOperation2->ExecuteNextStep(); } } })
848   Иначе
850     Объявляет — const TContinuationResult<void>& Value = Callable(*PinnedOperation);
851     Если (!Value.IsComplete())
853       Вызывает PinnedOperation->ExecuteRepeatStep()
855     Иначе
857       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545822"></a>

## UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1302::__anon12c232fd1402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 833 · function

```
UE::Online::Private::TStep::SetExecFunction::__anon12c232fd1302::__anon12c232fd1402(const TContinuationResult<void>& Value)
```

Лямбда AST · строки 833–846

```
832 Захват лямбды — [this, WeakOperation]
834 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
836   Если (!Value.IsComplete())
838     Вызывает PinnedOperation2->ExecuteRepeatStep()
840   Иначе
842     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545823"></a>

## UE::Online::Private::TStep::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 864 · function

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::TStep::GetExecutionPolicy() const
```

Границы Ctags · строки 864–867

```
866 Возвращает ExecutionPolicy
```

<a id="sym-545824"></a>

## UE::Online::Private::TStep::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 869 · function

```
void UE::Online::Private::TStep::Execute()
```

AST с фрагментами · строки 869–875

```
872 Вызывает check(ExecutionPolicy.GetExecutionPolicy() != EOnlineAsyncExecutionPolicy::RunOnGameThread)
873 Вызывает check(ExecFunction)
874 Вызывает ExecFunction()
```

<a id="sym-545825"></a>

## UE::Online::Private::TForEachStepBase::TForEachStepBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 890 · function

```
UE::Online::Private::TForEachStepBase::TForEachStepBase(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 890–893

```
891 Инициализирует — : ExecutionPolicy(MoveTemp(InExecutionPolicy))
892 Пустое тело функции.
```

<a id="sym-545826"></a>

## UE::Online::Private::TForEachStepBase::~TForEachStepBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 895 · function

```
UE::Online::Private::TForEachStepBase::~TForEachStepBase()
```

AST · строки 895–901

```
897 Если (bResultConstructed)
899   Вызывает DestructItem(Result.GetTypedPtr())
```

<a id="sym-545827"></a>

## UE::Online::Private::TForEachStepBase::GetExecutionPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 903 · function

```
const FOnlineAsyncExecutionPolicy & UE::Online::Private::TForEachStepBase::GetExecutionPolicy() const
```

Границы Ctags · строки 903–906

```
905 Возвращает ExecutionPolicy
```

<a id="sym-545828"></a>

## UE::Online::Private::TForEachStepBase::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 908 · function

```
void UE::Online::Private::TForEachStepBase::Execute()
```

AST с фрагментами · строки 908–912

```
910 Вызывает check(ExecFunction)
911 Вызывает ExecFunction()
```

<a id="sym-545829"></a>

## UE::Online::Private::TForEachStepBase::GetResultRef

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 914 · function

```
ResultType & UE::Online::Private::TForEachStepBase::GetResultRef()
```

Границы Ctags · строки 914–917

```
916 Возвращает *Result.GetTypedPtr()
```

<a id="sym-545830"></a>

## UE::Online::Private::TForEachStep::TForEachStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 933 · function

```
UE::Online::Private::TForEachStep::TForEachStep(FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 933–936

```
934 Инициализирует — : TForEachStepBase<ResultElementType>(MoveTemp(InExecutionPolicy))
935 Пустое тело функции.
```

<a id="sym-545831"></a>

## UE::Online::Private::TForEachStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 939 · function

```
void UE::Online::Private::TForEachStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 939–1001

```
941 Записывает в this->ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin(); if (PinnedOperation) { int32 ResultIndex = 0; new(this->Result.GetTypedPtr()) ResultType(); this->GetResultRef().SetNum(LastResult.Num()); this->bResultConstructed = true; if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { for (auto&& LastResultElement : LastResult) { TPromise<ResultElementType> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation, ThisResultIndex = ResultIndex++](const ResultElementType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { this->GetResultRef()[ThisResultIndex] = Value; if (++this->NumResultsSet == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } }); Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement), MoveTemp(Promise)); } } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { for (auto&& LastResultElement : LastResult) { Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement)) .Next([this, WeakOperation, ThisResultIndex = ResultIndex++](const ResultElementType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { this->GetResultRef()[ThisResultIndex] = Value; if (++this->NumResultsSet == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } }); } } else { for (auto&& LastResultElement : LastResult) { this->GetResultRef()[ResultIndex++] = Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement)); } PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545832"></a>

## UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 942 · function

```
UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502()
```

Лямбда AST · строки 942–1000

```
941 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
943 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin();
944 Если (PinnedOperation)
946   Объявляет — int32 ResultIndex = 0;
947   Операция — new(this->Result.GetTypedPtr()) ResultType()
948   Вызывает this->GetResultRef().SetNum(LastResult.Num())
949   Записывает в this->bResultConstructed значение true
951   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
953     Перебор — for (auto&& LastResultElement : LastResult)
955       Объявляет — TPromise<ResultElementType> Promise;
957       Вызывает Promise.GetFuture() .Next([this, WeakOperation, ThisResultIndex = ResultIndex++](const ResultElementType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { this->GetResultRef()[ThisResultIndex] = Value; if (++this->NumResultsSet == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } })
970       Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement), MoveTemp(Promise))
973   Иначе
973     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
975       Перебор — for (auto&& LastResultElement : LastResult)
977         Вызывает Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement)) .Next([this, WeakOperation, ThisResultIndex = ResultIndex++](const ResultElementType& Value) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { this->GetResultRef()[ThisResultIndex] = Value; if (++this->NumResultsSet == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } })
991     Иначе
993       Перебор — for (auto&& LastResultElement : LastResult)
995         Записывает в this->GetResultRef()[ResultIndex++] значение Callable(*PinnedOperation, MoveTempIfPossible(LastResultElement))
997       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545833"></a>

## UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502::__anon12c232fd1602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 959 · function

```
UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502::__anon12c232fd1602(const ResultElementType& Value)
```

Лямбда AST · строки 959–968

```
958 Захват лямбды — [this, WeakOperation, ThisResultIndex = ResultIndex++]
960 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
962   Записывает в this->GetResultRef()[ThisResultIndex] значение Value
963   Если (++this->NumResultsSet == this->GetResultRef().Num())
965     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545834"></a>

## UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502::__anon12c232fd1702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 979 · function

```
UE::Online::Private::TForEachStep::SetExecFunction::__anon12c232fd1502::__anon12c232fd1702(const ResultElementType& Value)
```

Лямбда AST · строки 979–988

```
978 Захват лямбды — [this, WeakOperation, ThisResultIndex = ResultIndex++]
980 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
982   Записывает в this->GetResultRef()[ThisResultIndex] значение Value
983   Если (++this->NumResultsSet == this->GetResultRef().Num())
985     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545835"></a>

## UE::Online::Private::TForEachNStep::TForEachNStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1037 · function

```
UE::Online::Private::TForEachNStep::TForEachNStep(int32 InBatchSize,FOnlineAsyncExecutionPolicy && InExecutionPolicy)
```

AST · строки 1037–1041

```
1038 Инициализирует — : TForEachStepBase<ResultElementType>(MoveTemp(InExecutionPolicy)) , BatchSize(InBatchSize)
1040 Пустое тело функции.
```

<a id="sym-545836"></a>

## UE::Online::Private::TForEachNStep::SetExecFunction

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1044 · function

```
void UE::Online::Private::TForEachNStep::SetExecFunction(TOnlineAsyncOp<OpType> & InOperation,LastResultType && InLastResult,CallableType && InCallable)
```

AST · строки 1044–1176

```
1046 Записывает в this->ExecFunction значение [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]() mutable { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin()) { new(this->Result.GetTypedPtr()) ResultType(); const int32 ResultArraySize = TIsContiguousContainer<CallableResultType>::Value ? LastResult.Num() : (LastResult.Num() + BatchSize - 1) / BatchSize; const int32 OutputBatchSize = TIsContiguousContainer<CallableResultType>::Value ? BatchSize : 1; this->GetResultRef().SetNumUninitialized(ResultArraySize); this->bResultConstructed = true; if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise) { for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize) { int32 NumElementsInBatch = BatchSize; int32 NumOutputElementsInBatch = BatchSize; if (Index + BatchSize > LastResult.Num()) { NumElementsInBatch = LastResult.Num() - Index; if constexpr (TIsContiguousContainer<CallableResultType>::Value) { NumOutputElementsInBatch = NumElementsInBatch; } } TPromise<CallableResultType> Promise; // set promise continuation before calling the callable so that we will complete the step as soon as the value is set Promise.GetFuture() .Next([this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch](CallableResultType&& BatchResult) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if constexpr (TIsContiguousContainer<CallableResultType>::Value) { if (NumElementsInBatch != GetNum(BatchResult)) { PinnedOperation2->SetError(Online::Errors::InvalidResults()); return; } MoveConstructItems(&this->GetResultRef()[Index], GetData(BatchResult), GetNum(BatchResult)); } else { ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult)); } if ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } }); Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch), MoveTemp(Promise)); } } else if constexpr (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult) { for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize) { int32 NumElementsInBatch = BatchSize; int32 NumOutputElementsInBatch = OutputBatchSize; if (Index + BatchSize > LastResult.Num()) { NumElementsInBatch = LastResult.Num() - Index; if constexpr (TIsContiguousContainer<CallableResultType>::Value) { NumOutputElementsInBatch = NumElementsInBatch; } } Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch)) .Next([this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch](CallableResultType&& BatchResult) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if constexpr (TIsContiguousContainer<CallableResultType>::Value) { if (NumElementsInBatch != GetNum(BatchResult)) { PinnedOperation2->SetError(Online::Errors::InvalidResults()); return; } MoveConstructItems(&this->GetResultRef()[OutputIndex], GetData(BatchResult), GetNum(BatchResult)); } else { ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult)); } if ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } }); } } else { for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize) { int32 NumElementsInBatch = BatchSize; if (Index + BatchSize > LastResult.Num()) { NumElementsInBatch = LastResult.Num() - Index; } if constexpr (TIsContiguousContainer<CallableResultType>::Value) { CallableResultType BatchResult = Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch)); if (NumElementsInBatch != GetNum(BatchResult)) { PinnedOperation->SetError(Online::Errors::InvalidResults()); break; } MoveConstructItems(&this->GetResultRef()[OutputIndex], GetData(BatchResult), GetNum(BatchResult)); } else { ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch))); } } PinnedOperation->ExecuteNextStep(); } } }
```

<a id="sym-545837"></a>

## UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1047 · function

```
UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802()
```

Лямбда AST · строки 1047–1175

```
1046 Захват лямбды — [this, WeakOperation = TWeakPtr<TOnlineAsyncOp<OpType>>(InOperation.AsShared()), &LastResult = InLastResult, Callable = MoveTemp(InCallable)]
1048 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation = WeakOperation.Pin())
1050   Операция — new(this->Result.GetTypedPtr()) ResultType()
1051   Объявляет — const int32 ResultArraySize = TIsContiguousContainer<CallableResultType>::Value ? LastResult.Num() : (LastResult.Num() + BatchSize - 1) / BatchSize;
1053   Объявляет — const int32 OutputBatchSize = TIsContiguousContainer<CallableResultType>::Value ? BatchSize : 1;
1054   Вызывает this->GetResultRef().SetNumUninitialized(ResultArraySize)
1055   Записывает в this->bResultConstructed значение true
1057   Если (TOnlineAsyncOpCallableTraits<CallableType>::bRequiresPromise)
1059     Цикл — for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize)
1061       Объявляет — int32 NumElementsInBatch = BatchSize;
1062       Объявляет — int32 NumOutputElementsInBatch = BatchSize;
1063       Если (Index + BatchSize > LastResult.Num())
1065         Записывает в NumElementsInBatch значение LastResult.Num() - Index
1066         Если (TIsContiguousContainer<CallableResultType>::Value)
1068           Записывает в NumOutputElementsInBatch значение NumElementsInBatch
1072       Объявляет — TPromise<CallableResultType> Promise;
1074       Вызывает Promise.GetFuture() .Next([this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch](CallableResultType&& BatchResult) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if constexpr (TIsContiguousContainer<CallableResultType>::Value) { if (NumElementsInBatch != GetNum(BatchResult)) { PinnedOperation2->SetError(Online::Errors::InvalidResults()); return; } MoveConstructItems(&this->GetResultRef()[Index], GetData(BatchResult), GetNum(BatchResult)); } else { ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult)); } if ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } })
1101       Вызывает Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch), MoveTemp(Promise))
1104   Иначе
1104     Если (TOnlineAsyncOpCallableTraits<CallableType>::bAsyncResult)
1106       Цикл — for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize)
1108         Объявляет — int32 NumElementsInBatch = BatchSize;
1109         Объявляет — int32 NumOutputElementsInBatch = OutputBatchSize;
1110         Если (Index + BatchSize > LastResult.Num())
1112           Записывает в NumElementsInBatch значение LastResult.Num() - Index
1113           Если (TIsContiguousContainer<CallableResultType>::Value)
1115             Записывает в NumOutputElementsInBatch значение NumElementsInBatch
1119         Вызывает Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch)) .Next([this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch](CallableResultType&& BatchResult) { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin()) { if constexpr (TIsContiguousContainer<CallableResultType>::Value) { if (NumElementsInBatch != GetNum(BatchResult)) { PinnedOperation2->SetError(Online::Errors::InvalidResults()); return; } MoveConstructItems(&this->GetResultRef()[OutputIndex], GetData(BatchResult), GetNum(BatchResult)); } else { ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult)); } if ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num()) { PinnedOperation2->ExecuteNextStep(); } } })
1147     Иначе
1149       Цикл — for (int32 Index = 0, OutputIndex = 0; Index < LastResult.Num(); Index += BatchSize, OutputIndex += OutputBatchSize)
1151         Объявляет — int32 NumElementsInBatch = BatchSize;
1152         Если (Index + BatchSize > LastResult.Num())
1154           Записывает в NumElementsInBatch значение LastResult.Num() - Index
1157         Если (TIsContiguousContainer<CallableResultType>::Value)
1159           Объявляет — CallableResultType BatchResult = Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch));
1160           Если (NumElementsInBatch != GetNum(BatchResult))
1162             Вызывает PinnedOperation->SetError(Online::Errors::InvalidResults())
1163             Выходит из ближайшего цикла или switch — break;
1165           Вызывает MoveConstructItems(&this->GetResultRef()[OutputIndex], GetData(BatchResult), GetNum(BatchResult))
1167         Иначе
1169           Операция — ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(Callable(*PinnedOperation, MakeArrayView(&LastResult[Index], NumElementsInBatch)))
1172       Вызывает PinnedOperation->ExecuteNextStep()
```

<a id="sym-545838"></a>

## UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802::__anon12c232fd1902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1076 · function

```
UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802::__anon12c232fd1902(CallableResultType&& BatchResult)
```

Лямбда AST · строки 1076–1099

```
1075 Захват лямбды — [this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch]
1077 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
1079   Если (TIsContiguousContainer<CallableResultType>::Value)
1081     Если (NumElementsInBatch != GetNum(BatchResult))
1083       Вызывает PinnedOperation2->SetError(Online::Errors::InvalidResults())
1084       Завершает вызов без значения
1087     Вызывает MoveConstructItems(&this->GetResultRef()[Index], GetData(BatchResult), GetNum(BatchResult))
1089   Иначе
1091     Операция — ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult))
1094   Если ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num())
1096     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545839"></a>

## UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802::__anon12c232fd1a02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1121 · function

```
UE::Online::Private::TForEachNStep::SetExecFunction::__anon12c232fd1802::__anon12c232fd1a02(CallableResultType&& BatchResult)
```

Лямбда AST · строки 1121–1144

```
1120 Захват лямбды — [this, WeakOperation, Index, OutputIndex, NumElementsInBatch, NumOutputElementsInBatch]
1122 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOperation2 = WeakOperation.Pin())
1124   Если (TIsContiguousContainer<CallableResultType>::Value)
1126     Если (NumElementsInBatch != GetNum(BatchResult))
1128       Вызывает PinnedOperation2->SetError(Online::Errors::InvalidResults())
1129       Завершает вызов без значения
1132     Вызывает MoveConstructItems(&this->GetResultRef()[OutputIndex], GetData(BatchResult), GetNum(BatchResult))
1134   Иначе
1136     Операция — ::new (&this->GetResultRef()[OutputIndex]) CallableResultType(MoveTemp(BatchResult))
1139   Если ((this->NumResultsSet += NumOutputElementsInBatch) == this->GetResultRef().Num())
1141     Вызывает PinnedOperation2->ExecuteNextStep()
```

<a id="sym-545840"></a>

## UE::Online::Private::TOnlineAsyncOpBase::TOnlineAsyncOpBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1187 · function

```
UE::Online::Private::TOnlineAsyncOpBase::TOnlineAsyncOpBase(LastResultType & InLastResult)
```

AST · строки 1187–1190

```
1188 Инициализирует — : LastResult(InLastResult)
1189 Пустое тело функции.
```

<a id="sym-545841"></a>

## UE::Online::Private::TOnlineAsyncOpBase::Then

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1207 · prototype

```
auto UE::Online::Private::TOnlineAsyncOpBase::Then(CallableType && Callable,FOnlineAsyncExecutionPolicy ExecutionPolicy=FOnlineAsyncExecutionPolicy::RunOnGameThread ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0546.md#sym-545928) · [вариант 2](symbols-0546.md#sym-545931)

Комментарий исходника

```
Callable can take one of the following forms, where the second form is used when an asynchronous
call can set the promise with a value that is only valid for the duration of the Callable call
ResultType(AsyncOp, LastResult)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
LastResult is a LastResultType or const LastResultType&
ResultType is any type, or a TFuture to allow for an asynchronous result
void(AsyncOp, LastResult, TPromise<ResultType>&&)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
LastResult is a LastResultType or const LastResultType&
ResultType is any non-void type
For either ResultType can be TContinuationResult<T>.
Retuning TContinuationResult<T>::Repeat() will cause the step to repeat.
Returning TContinuationResult<T>::Complete(T) will complete the step and allow the task to proceed to the next.
The type T in TContinuationResult<T>::Complete(T) will be the LastResult type for a subsequent step.
```

<a id="sym-545842"></a>

## UE::Online::Private::TOnlineAsyncOpBase::ForEach

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1224 · prototype

```
auto UE::Online::Private::TOnlineAsyncOpBase::ForEach(CallableType && Callable,FOnlineAsyncExecutionPolicy ExecutionPolicy=FOnlineAsyncExecutionPolicy::RunOnGameThread ())
```

[Разбор связанной реализации](symbols-0546.md#sym-545929)

<a id="sym-545843"></a>

## UE::Online::Private::TOnlineAsyncOpBase::ForEachN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1239 · prototype

```
auto UE::Online::Private::TOnlineAsyncOpBase::ForEachN(int32 BatchSize,CallableType && Callable,FOnlineAsyncExecutionPolicy ExecutionPolicy=FOnlineAsyncExecutionPolicy::RunOnGameThread ())
```

[Разбор связанной реализации](symbols-0546.md#sym-545930)

Комментарий исходника

```
Callable can take one of the following forms, where the second form is used when an asynchronous
call can set the promise with a value that is only valid for the duration of the Callable call.
This can be used when the previous continuation returned a TArray. The Callable will be called
once per BatchSize elements in the previous result. The results will be combined into a TArray
ResultType(AsyncOp, LastResultElements)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
LastResultElements is a TArray<LastResultElementType> or const TArray<LastResultElementType>&
ResultType is any type, or a TFuture to allow for an asynchronous result
void(AsyncOp, LastResultElements, TPromise<ResultType>&&)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
LastResultElements is a TArray<LastResultElementType> or const TArray<LastResultElementType>&
ResultType is any non-void type
```

<a id="sym-545844"></a>

## UE::Online::Private::TOnlineAsyncOpBase::TOnlineAsyncOpBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1249 · function

```
UE::Online::Private::TOnlineAsyncOpBase::TOnlineAsyncOpBase()
```

AST · строки 1249–1249

```
1249 Пустое тело функции.
```

<a id="sym-545845"></a>

## UE::Online::Private::TOnlineAsyncOpBase::Then

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1260 · prototype

```
auto UE::Online::Private::TOnlineAsyncOpBase::Then(CallableType && Callable,FOnlineAsyncExecutionPolicy ExecutionPolicy=FOnlineAsyncExecutionPolicy::RunOnGameThread ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0546.md#sym-545928) · [вариант 2](symbols-0546.md#sym-545931)

Комментарий исходника

```
Callable can take one of the following forms, where the second form is used when an asynchronous
call can set the promise with a value that is only valid for the duration of the Callable call
ResultType(AsyncOp)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
ResultType is any type, or a TFuture to allow for an asynchronous result
void(AsyncOp, TPromise<ResultType>&&)
AsyncOp is a FOnlineAsyncOp& or TOnlineAsyncOp<OpType>&
ResultType is any non-void type
```

<a id="sym-545846"></a>

## UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1273 · function

```
UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp(TOnlineAsyncOp<OpType> & InOwningOperation,std::enable_if_t<!std::is_same_v<TContinuationResultType_T<T>,void>,TContinuationResultType_T<T>> & InLastResult)
```

AST · строки 1273–1277

```
1274 Инициализирует — : Super(InLastResult) , OwningOperation(InOwningOperation)
1276 Пустое тело функции.
```

<a id="sym-545847"></a>

## UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1279 · function

```
UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp(TOnlineChainableAsyncOp && Other)
```

AST · строки 1279–1282

```
1280 Инициализирует — : OwningOperation(Other.OwningOperation)
1281 Пустое тело функции.
```

<a id="sym-545848"></a>

## UE::Online::TOnlineChainableAsyncOp::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1284 · function

```
TOnlineChainableAsyncOp & UE::Online::TOnlineChainableAsyncOp::operator =(TOnlineChainableAsyncOp && Other)
```

Границы Ctags · строки 1284–1289

```
1286 Вызывает check(&OwningOperation == &Other.OwningOperation)
1287 Вызывает Super::operator=(MoveTemp(Other))
1288 Возвращает *this
```

<a id="sym-545849"></a>

## UE::Online::TOnlineChainableAsyncOp::Enqueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1292 · function

```
void UE::Online::TOnlineChainableAsyncOp::Enqueue(QueueType & Queue,double DelayInSeconds=0.0)
```

AST · строки 1292–1296

```
1294 Операция — static_assert(std::is_same_v<T, void>, "Continuation result discarded. Continuation prior to calling Enqueue must have a void or TFuture<void> return type.");
1295 Вызывает OwningOperation.Enqueue(Queue, DelayInSeconds)
```

<a id="sym-545850"></a>

## UE::Online::TOnlineChainableAsyncOp::GetOwningOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1298 · function

```
TOnlineAsyncOp<OpType> & UE::Online::TOnlineChainableAsyncOp::GetOwningOperation()
```

Границы Ctags · строки 1298–1301

```
1300 Возвращает OwningOperation
```

<a id="sym-545851"></a>

## UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1313 · function

```
UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp(TOnlineAsyncOp<OpType> & InOwningOperation)
```

AST · строки 1313–1317

```
1314 Инициализирует — : Super() , OwningOperation(InOwningOperation)
1316 Пустое тело функции.
```

<a id="sym-545852"></a>

## UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1319 · function

```
UE::Online::TOnlineChainableAsyncOp::TOnlineChainableAsyncOp(TOnlineChainableAsyncOp && Other)
```

AST · строки 1319–1322

```
1320 Инициализирует — : OwningOperation(Other.OwningOperation)
1321 Пустое тело функции.
```

<a id="sym-545853"></a>

## UE::Online::TOnlineChainableAsyncOp::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1324 · function

```
TOnlineChainableAsyncOp & UE::Online::TOnlineChainableAsyncOp::operator =(TOnlineChainableAsyncOp && Other)
```

Границы Ctags · строки 1324–1329

```
1326 Вызывает check(&OwningOperation == &Other.OwningOperation)
1327 Вызывает Super::operator=(MoveTemp(Other))
1328 Возвращает *this
```

<a id="sym-545854"></a>

## UE::Online::TOnlineChainableAsyncOp::Enqueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1332 · function

```
void UE::Online::TOnlineChainableAsyncOp::Enqueue(QueueType & Queue,double DelayInSeconds=0.0)
```

Передаёт управление OwningOperation.Enqueue с аргументами Queue, DelayInSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 1332–1335

```
1334 Вызывает OwningOperation.Enqueue(Queue, DelayInSeconds)
```

<a id="sym-545855"></a>

## UE::Online::TOnlineChainableAsyncOp::GetOwningOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1337 · function

```
TOnlineAsyncOp<OpType> & UE::Online::TOnlineChainableAsyncOp::GetOwningOperation()
```

Границы Ctags · строки 1337–1340

```
1339 Возвращает OwningOperation
```

<a id="sym-545856"></a>

## UE::Online::FOnlineAsyncOp::~FOnlineAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1349 · prototype

```
UE::Online::FOnlineAsyncOp::~FOnlineAsyncOp()
```

Явное объявление · строки 1349–1349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545857"></a>

## UE::Online::FOnlineAsyncOp::SetError

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1353 · prototype

```
void UE::Online::FOnlineAsyncOp::SetError(FOnlineError && Error)
```

Явное объявление · строки 1353–1353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545858"></a>

## UE::Online::FOnlineAsyncOp::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1354 · prototype

```
void UE::Online::FOnlineAsyncOp::Cancel(const FOnlineError & Reason)
```

Явное объявление · строки 1354–1354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545859"></a>

## UE::Online::FOnlineAsyncOp::ClearCallback

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1355 · prototype

```
void UE::Online::FOnlineAsyncOp::ClearCallback()
```

Явное объявление · строки 1355–1355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545860"></a>

## UE::Online::FOnlineAsyncOp::AddStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1357 · function

```
void UE::Online::FOnlineAsyncOp::AddStep(TUniquePtr<Private::IStep> && Step)
```

AST · строки 1357–1360

```
1359 Вызывает Steps.Add(MoveTemp(Step))
```

<a id="sym-545861"></a>

## UE::Online::FOnlineAsyncOp::ExecuteImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1364 · function

```
void UE::Online::FOnlineAsyncOp::ExecuteImpl(const TCHAR * DebugName,FOnlineAsyncExecutionPolicy ExecutionPolicy,CallableType && Callable)
```

AST · строки 1364–1399

```
1366 Выбор ветви — switch (ExecutionPolicy.GetExecutionPolicy())
1368   Ветка EOnlineAsyncExecutionPolicy::RunOnGameThread
1369     Если (IsInGameThread())
1371       Вызывает Callable()
1373     Иначе
1375       Вызывает ExecuteOnGameThread(DebugName, MoveTemp(Callable))
1377     Выходит из ближайшего цикла или switch — break;
1379   Ветка EOnlineAsyncExecutionPolicy::RunOnNextTick
1380     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([DebugName, LambdaCallable = Callable](float dt) mutable { ExecuteOnGameThread(DebugName, MoveTemp(LambdaCallable)); return false; }))
1385     Выходит из ближайшего цикла или switch — break;
1387   Ветка EOnlineAsyncExecutionPolicy::RunOnThreadPool
1388     Вызывает Async(EAsyncExecution::ThreadPool, MoveTemp(Callable))
1389     Выходит из ближайшего цикла или switch — break;
1391   Ветка EOnlineAsyncExecutionPolicy::RunOnTaskGraph
1392     Вызывает Async(EAsyncExecution::TaskGraph, MoveTemp(Callable))
1393     Выходит из ближайшего цикла или switch — break;
1395   Ветка EOnlineAsyncExecutionPolicy::RunImmediately
1396     Вызывает Callable()
1397     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-545862"></a>

## UE::Online::FOnlineAsyncOp::ExecuteImpl::__anon12c232fd1b02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1381 · function

```
UE::Online::FOnlineAsyncOp::ExecuteImpl::__anon12c232fd1b02(float dt)
```

Лямбда AST · строки 1381–1384

```
1380 Захват лямбды — [DebugName, LambdaCallable = Callable]
1382 Вызывает ExecuteOnGameThread(DebugName, MoveTemp(LambdaCallable))
1383 Возвращает false
```

<a id="sym-545863"></a>

## UE::Online::FOnlineAsyncOp::ExecuteNextStepImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1401 · function

```
void UE::Online::FOnlineAsyncOp::ExecuteNextStepImpl(const TCHAR * DebugName,const TSharedRef<FOnlineAsyncOp> & SharedThis)
```

AST · строки 1401–1416

```
1403 Объявляет — const int32 StepToExecute = NextStep;
1404 Операция — ++NextStep
1405 Если (StepToExecute < Steps.Num())
1407   Вызывает ExecuteImpl(DebugName, Steps[StepToExecute]->GetExecutionPolicy(), [this, StepToExecute, WeakThis = TWeakPtr<FOnlineAsyncOp>(SharedThis)]() { if (TSharedPtr<FOnlineAsyncOp> PinnedThis = WeakThis.Pin()) { Steps[StepToExecute]->Execute(); } })
```

<a id="sym-545864"></a>

## UE::Online::FOnlineAsyncOp::ExecuteNextStepImpl::__anon12c232fd1c02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1409 · function

```
UE::Online::FOnlineAsyncOp::ExecuteNextStepImpl::__anon12c232fd1c02()
```

Лямбда AST · строки 1409–1414

```
1408 Захват лямбды — [this, StepToExecute, WeakThis = TWeakPtr<FOnlineAsyncOp>(SharedThis)]
1410 Если (TSharedPtr<FOnlineAsyncOp> PinnedThis = WeakThis.Pin())
1412   Вызывает Steps[StepToExecute]->Execute()
```

<a id="sym-545865"></a>

## UE::Online::FOnlineAsyncOp::ExecuteRepeatStepImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1418 · function

```
void UE::Online::FOnlineAsyncOp::ExecuteRepeatStepImpl(const TCHAR * DebugName,const TSharedRef<FOnlineAsyncOp> & SharedThis)
```

AST · строки 1418–1432

```
1420 Объявляет — const int32 StepToExecute = NextStep == 0 ? 0 : NextStep - 1;
1421 Если (StepToExecute < Steps.Num())
1423   Вызывает ExecuteImpl(DebugName, Steps[StepToExecute]->GetExecutionPolicy(), [this, StepToExecute, WeakThis = TWeakPtr<FOnlineAsyncOp>(SharedThis)]() { if (TSharedPtr<FOnlineAsyncOp> PinnedThis = WeakThis.Pin()) { Steps[StepToExecute]->Execute(); } })
```

<a id="sym-545866"></a>

## UE::Online::FOnlineAsyncOp::ExecuteRepeatStepImpl::__anon12c232fd1d02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1425 · function

```
UE::Online::FOnlineAsyncOp::ExecuteRepeatStepImpl::__anon12c232fd1d02()
```

Лямбда AST · строки 1425–1430

```
1424 Захват лямбды — [this, StepToExecute, WeakThis = TWeakPtr<FOnlineAsyncOp>(SharedThis)]
1426 Если (TSharedPtr<FOnlineAsyncOp> PinnedThis = WeakThis.Pin())
1428   Вызывает Steps[StepToExecute]->Execute()
```

<a id="sym-545867"></a>

## UE::Online::TOnlineAsyncOp::TOnlineAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1450 · function

```
UE::Online::TOnlineAsyncOp::TOnlineAsyncOp(IOnlineServices & InServices,ParamsType && Params)
```

AST · строки 1450–1455

```
1451 Инициализирует — : Services(InServices) , SharedState(MakeShared<FAsyncOpSharedState>(MoveTemp(Params))) , OpStartTimeAbsoluteSeconds(FPlatformTime::Seconds())
1454 Пустое тело функции.
```

<a id="sym-545868"></a>

## UE::Online::TOnlineAsyncOp::~TOnlineAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1457 · prototype

```
UE::Online::TOnlineAsyncOp::~TOnlineAsyncOp()
```

Явное объявление · строки 1457–1457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545869"></a>

## UE::Online::TOnlineAsyncOp::IsReady

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1459 · function

```
bool UE::Online::TOnlineAsyncOp::IsReady() const
```

Результат определяет оператор != для левого операнда SharedState->State и правого операнда EAsyncOpState::Invalid.

AST · строки 1459–1462

```
1461 Возвращает SharedState->State != EAsyncOpState::Invalid
```

<a id="sym-545870"></a>

## UE::Online::TOnlineAsyncOp::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1464 · function

```
bool UE::Online::TOnlineAsyncOp::IsComplete() const
```

Результат определяет оператор >= для левого операнда SharedState->State и правого операнда EAsyncOpState::Complete.

AST · строки 1464–1467

```
1466 Возвращает SharedState->State >= EAsyncOpState::Complete
```

<a id="sym-545871"></a>

## UE::Online::TOnlineAsyncOp::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1469 · function

```
EAsyncOpState UE::Online::TOnlineAsyncOp::GetState() const
```

AST · строки 1469–1472

```
1471 Возвращает SharedState->State
```

<a id="sym-545872"></a>

## UE::Online::TOnlineAsyncOp::GetParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1474 · function

```
const ParamsType & UE::Online::TOnlineAsyncOp::GetParams() const
```

Границы Ctags · строки 1474–1477

```
1476 Возвращает SharedState->Params
```

<a id="sym-545873"></a>

## UE::Online::TOnlineAsyncOp::GetOwningOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1479 · function

```
TOnlineAsyncOp<OpType> & UE::Online::TOnlineAsyncOp::GetOwningOperation()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1479–1482

```
1481 Возвращает *this
```

<a id="sym-545874"></a>

## UE::Online::TOnlineAsyncOp::CreateError

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1484 · function

```
TOnlineAsyncOp<OpType> UE::Online::TOnlineAsyncOp::CreateError(const FOnlineError & Error)
```

AST · строки 1484–1484

```
1484 Возвращает TOnlineAsyncOp<OpType>()
```

<a id="sym-545875"></a>

## UE::Online::TOnlineAsyncOp::GetHandle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1486 · function

```
TOnlineAsyncOpHandle<OpType> UE::Online::TOnlineAsyncOp::GetHandle()
```

AST · строки 1486–1489

```
1488 Возвращает TOnlineAsyncOpHandle<OpType>(CreateSharedState())
```

<a id="sym-545876"></a>

## UE::Online::TOnlineAsyncOp::GetWrappedHandle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1492 · function

```
TOnlineAsyncOpHandle<OtherOpType> UE::Online::TOnlineAsyncOp::GetWrappedHandle(TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> ResultConversionFunction)
```

AST · строки 1492–1495

```
1494 Возвращает TOnlineAsyncOpHandle<OtherOpType>(WrapSharedState<OtherOpType>(MoveTemp(ResultConversionFunction)))
```

<a id="sym-545877"></a>

## UE::Online::TOnlineAsyncOp::ClearCallback

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1497 · function

```
void UE::Online::TOnlineAsyncOp::ClearCallback()
```

AST · строки 1497–1508

```
1499 Вызывает UE_LOGF(LogOnlineServices, Log, "%p %ls clear complete callbacks while in state %ls", this, OpType::Name, LexToString(SharedState->State))
1500 Объявляет — TArray<TSharedRef<FAsyncOpSharedHandleState>> SharedHandleStatesCopy(SharedHandleStates);
1501 Перебор — for (TSharedRef<FAsyncOpSharedHandleState>& SharedHandleState : SharedHandleStatesCopy)
1503   Вызывает SharedHandleState->SetOnComplete(TDelegate<void(const TOnlineResult<OpType>&)>())
1504   Вызывает SharedHandleState->SetOnWillRetry(TDelegate<void(TOnlineAsyncOpHandle<OpType>& Handle, const FWillRetry&)>())
1505   Вызывает SharedHandleState->SetOnProgress(TDelegate<void(const FAsyncProgress&)>())
1507 Вызывает OnCompleteEvent.Clear()
```

<a id="sym-545878"></a>

## UE::Online::TOnlineAsyncOp::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1510 · function

```
void UE::Online::TOnlineAsyncOp::Cancel(const FOnlineError & Reason)
```

AST · строки 1510–1516

```
1512 Если (SharedState->State < EAsyncOpState::Complete)
1514   Вызывает SetResultAndState(TOnlineResult<OpType>(Reason), EAsyncOpState::Cancelled)
```

<a id="sym-545879"></a>

## UE::Online::TOnlineAsyncOp::SetResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1518 · function

```
void UE::Online::TOnlineAsyncOp::SetResult(ResultType && InResult)
```

AST · строки 1518–1524

```
1520 Если (SharedState->State < EAsyncOpState::Complete)
1522   Вызывает SetResultAndState(TOnlineResult<OpType>(MoveTemp(InResult)), EAsyncOpState::Complete)
```

<a id="sym-545880"></a>

## UE::Online::TOnlineAsyncOp::SetError

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1526 · function

```
void UE::Online::TOnlineAsyncOp::SetError(FOnlineError && Error)
```

AST · строки 1526–1532

```
1528 Если (SharedState->State < EAsyncOpState::Complete)
1530   Вызывает SetResultAndState(TOnlineResult<OpType>(MoveTemp(Error)), EAsyncOpState::Complete)
```

<a id="sym-545881"></a>

## UE::Online::TOnlineAsyncOp::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1535 · function

```
FOnlineServicesCommon & UE::Online::TOnlineAsyncOp::GetServices() const
```

Границы Ctags · строки 1535–1538

```
1537 Возвращает *reinterpret_cast<FOnlineServicesCommon*>(&Services)
```

<a id="sym-545882"></a>

## UE::Online::TOnlineAsyncOp::GetOnlineServices

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1540 · function

```
IOnlineServices & UE::Online::TOnlineAsyncOp::GetOnlineServices() const
```

Границы Ctags · строки 1540–1540

```
1540 Возвращает Services
```

<a id="sym-545883"></a>

## UE::Online::TOnlineAsyncOp::Enqueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1543 · function

```
void UE::Online::TOnlineAsyncOp::Enqueue(QueueType & Queue,double DelayInSeconds=0.0)
```

AST · строки 1543–1549

```
1545 Вызывает check(SharedState->State < EAsyncOpState::Queued)
1546 Записывает в SharedState->State значение EAsyncOpState::Queued
1547 Вызывает UE_LOGF(LogOnlineServices, Verbose, "%p %ls op state set to: %ls", this, OpType::Name, LexToString(SharedState->State))
1548 Вызывает Queue.Enqueue(*this, DelayInSeconds)
```

<a id="sym-545884"></a>

## UE::Online::TOnlineAsyncOp::Start

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1551 · function

```
void UE::Online::TOnlineAsyncOp::Start()
```

AST · строки 1551–1557

```
1553 Записывает в SharedState->State значение EAsyncOpState::Running
1554 Вызывает UE_LOGF(LogOnlineServices, Verbose, "%p %ls op state set to: %ls", this, OpType::Name, LexToString(SharedState->State))
1555 Вызывает OnStartEvent.Broadcast(*this)
1556 Вызывает ExecuteNextStep()
```

<a id="sym-545885"></a>

## UE::Online::TOnlineAsyncOp::ExecuteNextStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1559 · function

```
void UE::Online::TOnlineAsyncOp::ExecuteNextStep()
```

AST · строки 1559–1565

```
1561 Если (!IsComplete())
1563   Вызывает ExecuteNextStepImpl(OpType::Name, this->AsShared())
```

<a id="sym-545886"></a>

## UE::Online::TOnlineAsyncOp::ExecuteRepeatStep

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1567 · function

```
void UE::Online::TOnlineAsyncOp::ExecuteRepeatStep()
```

AST · строки 1567–1573

```
1569 Если (!IsComplete())
1571   Вызывает ExecuteRepeatStepImpl(OpType::Name, this->AsShared())
```

<a id="sym-545887"></a>

## UE::Online::TOnlineAsyncOp::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1576 · function

```
void UE::Online::TOnlineAsyncOp::Execute(FOnlineAsyncExecutionPolicy ExecutionPolicy,CallableType && Callable)
```

Передаёт управление ExecuteImpl с аргументами OpType::Name, ExecutionPolicy, Callable. Сам вызов записан как отдельная инструкция.

AST · строки 1576–1579

```
1578 Вызывает ExecuteImpl(OpType::Name, ExecutionPolicy, Callable)
```

<a id="sym-545888"></a>

## UE::Online::TOnlineAsyncOp::OnStart

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1581 · function

```
TOnlineEvent<void (const TOnlineAsyncOp<OpType> &)> UE::Online::TOnlineAsyncOp::OnStart()
```

AST · строки 1581–1581

```
1581 Возвращает OnStartEvent
```

<a id="sym-545889"></a>

## UE::Online::TOnlineAsyncOp::OnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1582 · function

```
TOnlineEvent<void (const TOnlineAsyncOp<OpType> &,const TOnlineResult<OpType> &)> UE::Online::TOnlineAsyncOp::OnComplete()
```

AST · строки 1582–1582

```
1582 Возвращает OnCompleteEvent
```

<a id="sym-545890"></a>

## UE::Online::TOnlineAsyncOp::GetInterfaceName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1584 · function

```
const FString & UE::Online::TOnlineAsyncOp::GetInterfaceName()
```

Границы Ctags · строки 1584–1584

```
1584 Возвращает InterfaceName
```

<a id="sym-545891"></a>

## UE::Online::TOnlineAsyncOp::SetInterfaceName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1585 · function

```
void UE::Online::TOnlineAsyncOp::SetInterfaceName(FStringView InName)
```

Выполняет присваивание InterfaceName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1585–1585

```
1585 Записывает в InterfaceName значение InName
```

<a id="sym-545892"></a>

## UE::Online::TOnlineAsyncOp::SetResultAndState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1590 · function

```
void UE::Online::TOnlineAsyncOp::SetResultAndState(TOnlineResult<OpType> && Result,EAsyncOpState State)
```

AST · строки 1590–1616

```
1592 Если (IsInGameThread())
1594   Если (SharedState->State <= EAsyncOpState::Queued)
1596     Вызывает OnStartEvent.Broadcast(*this)
1599   Записывает в SharedState->Result значение MoveTemp(Result)
1600   Записывает в SharedState->State значение State
1601   Вызывает UE_LOGF(LogOnlineServices, Verbose, "%p %ls op state set to: %ls", this, OpType::Name, LexToString(State))
1603   Вызывает TriggerOnComplete(SharedState->Result)
1605 Иначе
1607   Вызывает Execute(FOnlineAsyncExecutionPolicy::RunOnGameThread(), [State, LambdaResult = MoveTemp(Result), WeakThis = TWeakPtr<TOnlineAsyncOp<OpType>>(this->AsShared())]() mutable { if (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedThis = WeakThis.Pin()) { PinnedThis->SetResultAndState(MoveTemp(LambdaResult), State); } })
```

<a id="sym-545893"></a>

## UE::Online::TOnlineAsyncOp::SetResultAndState::__anon12c232fd1e02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1609 · function

```
UE::Online::TOnlineAsyncOp::SetResultAndState::__anon12c232fd1e02()
```

Лямбда AST · строки 1609–1614

```
1608 Захват лямбды — [State, LambdaResult = MoveTemp(Result), WeakThis = TWeakPtr<TOnlineAsyncOp<OpType>>(this->AsShared())]
1610 Если (TSharedPtr<TOnlineAsyncOp<OpType>> PinnedThis = WeakThis.Pin())
1612   Вызывает PinnedThis->SetResultAndState(MoveTemp(LambdaResult), State)
```

<a id="sym-545894"></a>

## UE::Online::TOnlineAsyncOp::TriggerOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1618 · function

```
void UE::Online::TOnlineAsyncOp::TriggerOnComplete(const TOnlineResult<OpType> & Result)
```

AST с фрагментами · строки 1618–1653

```
1620 Объявляет — TArray<TSharedRef<FAsyncOpSharedHandleState>> SharedHandleStatesCopy(SharedHandleStates);
1621 Перебор — for (TSharedRef<FAsyncOpSharedHandleState>& SharedHandleState : SharedHandleStatesCopy)
1623   Вызывает SharedHandleState->TriggerOnComplete(Result)
1629 Объявляет — double DurationInSeconds = FPlatformTime::Seconds() - OpStartTimeAbsoluteSeconds;
1630 Объявляет — TOptional<FOnlineError> ErrorValue;
1631 Если (Result.IsError())
1633   Записывает в ErrorValue значение Result.GetErrorValue()
1636 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnOnlineAsyncOpCompletedParams Params(GetServices(), ErrorValue);
1638 Записывает в Params.DurationInSeconds значение DurationInSeconds
1639 Записывает в Params.InterfaceName значение InterfaceName
1640 Записывает в Params.OpName значение OpType::Name
1641 Вызывает OnOnlineAsyncOpCompletedV2.Broadcast(Params)
1642 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnAsyncOpCompletedParams OnAsyncOpCompletedParams;
1645 Записывает в OnAsyncOpCompletedParams.OnlineServices значение Services.AsWeak()
1646 Записывает в OnAsyncOpCompletedParams.OnlineError значение ErrorValue
1647 Записывает в OnAsyncOpCompletedParams.DurationInSeconds значение DurationInSeconds
1648 Записывает в OnAsyncOpCompletedParams.InterfaceName значение InterfaceName
1649 Записывает в OnAsyncOpCompletedParams.OpName значение OpType::Name
1650 Вызывает OnAsyncOpCompleted.Broadcast(OnAsyncOpCompletedParams)
1652 Вызывает OnCompleteEvent.Broadcast(*this, Result)
```

<a id="sym-545895"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedState::FAsyncOpSharedState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1658 · function

```
UE::Online::TOnlineAsyncOp::FAsyncOpSharedState::FAsyncOpSharedState(ParamsType && InParams)
```

AST · строки 1658–1661

```
1659 Инициализирует — : Params(MoveTemp(InParams))
1660 Пустое тело функции.
```

<a id="sym-545896"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedState::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1668 · function

```
bool UE::Online::TOnlineAsyncOp::FAsyncOpSharedState::IsComplete() const
```

Результат определяет оператор >= для левого операнда State и правого операнда EAsyncOpState::Complete.

AST · строки 1668–1671

```
1670 Возвращает State >= EAsyncOpState::Complete
```

<a id="sym-545897"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::FAsyncOpSharedHandleState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1677 · function

```
UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::FAsyncOpSharedHandleState(const TSharedRef<TOnlineAsyncOp<OpType>> & InAsyncOp)
```

AST · строки 1677–1681

```
1678 Инициализирует — : SharedState(InAsyncOp->SharedState) , AsyncOp(InAsyncOp)
1680 Пустое тело функции.
```

<a id="sym-545898"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::~FAsyncOpSharedHandleState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1683 · function

```
UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::~FAsyncOpSharedHandleState()
```

Передаёт управление Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1683–1686

```
1685 Вызывает Detach()
```

<a id="sym-545899"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1688 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::Cancel(const FOnlineError & Reason)
```

AST · строки 1688–1705

```
1690 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOP = AsyncOp.Pin();
1691 Если (PinnedOP.IsValid())
1693   Записывает в bCancelled значение true
1696   Если (Reason.GetErrorCode() == Errors::ErrorCode::Common::Cancelled)
1698     Вызывает PinnedOP->Cancel(Reason)
1700   Иначе
1702     Вызывает PinnedOP->Cancel(Errors::Cancelled(Reason))
```

<a id="sym-545900"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1707 · function

```
EAsyncOpState UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::GetState() const
```

Выбирает возвращаемое выражение по условию bCancelled. При истинном условии вычисляется EAsyncOpState::Cancelled, при ложном — SharedState->State.

AST · строки 1707–1710

```
1709 Возвращает bCancelled ? EAsyncOpState::Cancelled : SharedState->State
```

<a id="sym-545901"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1712 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnProgress(TDelegate<void (const FAsyncProgress &)> && Function)
```

AST · строки 1712–1715

```
1714 Записывает в OnProgressFn значение MoveTemp(Function)
```

<a id="sym-545902"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1717 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnWillRetry(TDelegate<void (TOnlineAsyncOpHandle<OpType> & Handle,const FWillRetry &)> && Function)
```

AST · строки 1717–1720

```
1719 Записывает в OnWillRetryFn значение MoveTemp(Function)
```

<a id="sym-545903"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1722 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::SetOnComplete(TDelegate<void (const TOnlineResult<OpType> &)> && Function)
```

AST · строки 1722–1729

```
1724 Записывает в OnCompleteFn значение MoveTemp(Function)
1725 Если (SharedState->IsComplete())
1727   Вызывает TriggerOnComplete(SharedState->Result)
```

<a id="sym-545904"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1731 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnProgress(const FAsyncProgress & Progress)
```

Передаёт управление OnProgressFn.ExecuteIfBound с аргументами Progress. Сам вызов записан как отдельная инструкция.

AST · строки 1731–1734

```
1733 Вызывает OnProgressFn.ExecuteIfBound(Progress)
```

<a id="sym-545905"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1736 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnWillRetry(const FWillRetry & RetryDetails)
```

AST · строки 1736–1743

```
1738 Если (OnWillRetryFn.IsBound())
1740   Объявляет — TSharedRef<TOnlineAsyncOpHandle<OpType>> Handle = TOnlineAsyncOpHandle<OpType>(StaticCastSharedRef<Private::IOnlineAsyncOpSharedState<OpType>>(this->AsShared()));
1741   Вызывает OnWillRetryFn.ExecuteIfBound(Handle, RetryDetails)
```

<a id="sym-545906"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1745 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::TriggerOnComplete(const TOnlineResult<OpType> & Result)
```

AST · строки 1745–1754

```
1748 Если (OnCompleteFn.IsBound())
1750   Вызывает OnCompleteFn.ExecuteIfBound(Result)
1751   Вызывает OnCompleteFn.Unbind()
1752   Вызывает Detach()
```

<a id="sym-545907"></a>

## UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::Detach

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1757 · function

```
void UE::Online::TOnlineAsyncOp::FAsyncOpSharedHandleState::Detach()
```

AST · строки 1757–1765

```
1759 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOp = AsyncOp.Pin();
1760 Вызывает AsyncOp.Reset()
1761 Если (PinnedOp.IsValid())
1763   Вызывает PinnedOp->Detach(this->AsShared())
```

<a id="sym-545908"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::TWrappedAsyncOpSharedHandleState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1782 · prototype

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::TWrappedAsyncOpSharedHandleState(TWrappedAsyncOpSharedHandleStateContainer<OtherOpType> & InSharedHandleState,TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> && InResultConversionFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-545909"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1783 · prototype

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::Cancel(const FOnlineError & Reason)
```

[Разбор связанной реализации](symbols-0546.md#sym-545920)

<a id="sym-545910"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1784 · prototype

```
EAsyncOpState UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::GetState() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545921)

<a id="sym-545911"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1785 · prototype

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnProgress(TDelegate<void (const FAsyncProgress &)> && Function)
```

[Разбор связанной реализации](symbols-0546.md#sym-545922)

<a id="sym-545912"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1786 · prototype

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry(TDelegate<void (TOnlineAsyncOpHandle<OtherOpType> &,const FWillRetry &)> && WillRetryFunction)
```

[Разбор связанной реализации](symbols-0546.md#sym-545923)

<a id="sym-545913"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1787 · prototype

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete(TDelegate<void (const TOnlineResult<OtherOpType> &)> && OnCompleteFunction)
```

[Разбор связанной реализации](symbols-0546.md#sym-545925)

<a id="sym-545914"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::TWrappedAsyncOpSharedHandleStateContainer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1798 · prototype

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::TWrappedAsyncOpSharedHandleStateContainer(const TSharedRef<TOnlineAsyncOp<OpType>> & InAsyncOp,TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> && InResultConversionFunction)
```

[Разбор связанной реализации](symbols-0546.md#sym-545927)

<a id="sym-545915"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::GetWrappedState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1799 · prototype

```
TSharedRef<TWrappedAsyncOpSharedHandleState<OtherOpType>> UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::GetWrappedState()
```

Реализация для этой записи пока не установлена.

<a id="sym-545916"></a>

## UE::Online::TOnlineAsyncOp::Detach

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1805 · function

```
void UE::Online::TOnlineAsyncOp::Detach(const TSharedRef<FAsyncOpSharedHandleState> & SharedHandleState)
```

Передаёт управление SharedHandleStates.Remove с аргументами SharedHandleState. Сам вызов записан как отдельная инструкция.

AST · строки 1805–1808

```
1807 Вызывает SharedHandleStates.Remove(SharedHandleState)
```

<a id="sym-545917"></a>

## UE::Online::TOnlineAsyncOp::CreateSharedState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1810 · function

```
TSharedRef<Private::IOnlineAsyncOpSharedState<OpType>> UE::Online::TOnlineAsyncOp::CreateSharedState()
```

AST · строки 1810–1815

```
1812 Объявляет — TSharedRef<FAsyncOpSharedHandleState> SharedHandleState = MakeShared<FAsyncOpSharedHandleState>(this->AsShared());
1813 Вызывает SharedHandleStates.Add(SharedHandleState)
1814 Возвращает StaticCastSharedRef<Private::IOnlineAsyncOpSharedState<OpType>>(SharedHandleState)
```

<a id="sym-545918"></a>

## UE::Online::TOnlineAsyncOp::WrapSharedState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1818 · function

```
TSharedRef<Private::IOnlineAsyncOpSharedState<OtherOpType>> UE::Online::TOnlineAsyncOp::WrapSharedState(TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> && ResultConversionFunction)
```

AST · строки 1818–1823

```
1820 Объявляет — TSharedRef<TWrappedAsyncOpSharedHandleStateContainer<OtherOpType>> SharedHandleState = MakeShared<TWrappedAsyncOpSharedHandleStateContainer<OtherOpType>>(this->AsShared(), MoveTemp(ResultConversionFunction));
1821 Вызывает SharedHandleStates.Add(SharedHandleState)
1822 Возвращает SharedHandleState->GetWrappedState()
```

<a id="sym-545919"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::TWrappedAsyncOpSharedHandleState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1838 · function

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::TWrappedAsyncOpSharedHandleState(TOnlineAsyncOp<OpType>::TWrappedAsyncOpSharedHandleStateContainer<OtherOpType> & InSharedHandleState,TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> && InResultConversionFunction)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-545919)

<a id="sym-545920"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1847 · function

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::Cancel(const FOnlineError & Reason)
```

Передаёт управление SharedHandleState.Cancel с аргументами Reason. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1847–1850

```
1849 Вызывает SharedHandleState.Cancel(Reason)
```

<a id="sym-545921"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1854 · function

```
EAsyncOpState UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::GetState() const
```

Возвращает результат SharedHandleState.GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1854–1857

```
1856 Возвращает SharedHandleState.GetState()
```

<a id="sym-545922"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1861 · function

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnProgress(TDelegate<void (const FAsyncProgress &)> && Function)
```

Границы Ctags · строки 1861–1864

```
1863 Вызывает SharedHandleState.SetOnProgress(MoveTemp(Function))
```

<a id="sym-545923"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1868 · function

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry(TDelegate<void (TOnlineAsyncOpHandle<OtherOpType> &,const FWillRetry &)> && WillRetryFunction)
```

Границы Ctags · строки 1868–1879

```
1870 Вызывает SharedHandleState.SetOnWillRetry(TDelegate<void(TOnlineAsyncOpHandle<OpType>&, const FWillRetry&)>::CreateLambda( [this, WillRetryFunction](TOnlineAsyncOpHandle<OpType>& Handle, const FWillRetry& RetryDetails) { if (WillRetryFunction.IsBound()) { TOnlineAsyncOpHandle<OtherOpType> WrappedHandle = TOnlineAsyncOpHandle<OtherOpType>(StaticCastSharedRef<Private::IOnlineAsyncOpSharedState<OtherOpType>>(SharedHandleState.GetWrappedState())); WillRetryFunction.Execute(WrappedHandle, RetryDetails); } }))
```

<a id="sym-545924"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry::__anon12c232fd1f02

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1872 · function

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnWillRetry::__anon12c232fd1f02(TOnlineAsyncOpHandle<OpType>& Handle, const FWillRetry& RetryDetails)
```

Лямбда AST · строки 1872–1878

```
1871 Захват лямбды — [this, WillRetryFunction]
1873 Если (WillRetryFunction.IsBound())
1875   Объявляет — TOnlineAsyncOpHandle<OtherOpType> WrappedHandle = TOnlineAsyncOpHandle<OtherOpType>(StaticCastSharedRef<Private::IOnlineAsyncOpSharedState<OtherOpType>>(SharedHandleState.GetWrappedState()));
1876   Вызывает WillRetryFunction.Execute(WrappedHandle, RetryDetails)
```

<a id="sym-545925"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1883 · function

```
void UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete(TDelegate<void (const TOnlineResult<OtherOpType> &)> && OnCompleteFunction)
```

Границы Ctags · строки 1883–1894

```
1885 Вызывает SharedHandleState.SetOnComplete(TDelegate<void(const TOnlineResult<OpType>&)>::CreateLambda( [this, OnCompleteFunction](const TOnlineResult<OpType>& Result) { if (OnCompleteFunction.IsBound()) { TOnlineResult<OtherOpType> ConvertedResult = ResultConversionFunction(Result); OnCompleteFunction.Execute(ConvertedResult); } }))
```

<a id="sym-545926"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete::__anon12c232fd2002

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1887 · function

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleState::SetOnComplete::__anon12c232fd2002(const TOnlineResult<OpType>& Result)
```

Лямбда AST · строки 1887–1893

```
1886 Захват лямбды — [this, OnCompleteFunction]
1888 Если (OnCompleteFunction.IsBound())
1890   Объявляет — TOnlineResult<OtherOpType> ConvertedResult = ResultConversionFunction(Result);
1891   Вызывает OnCompleteFunction.Execute(ConvertedResult)
```

<a id="sym-545927"></a>

## UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::TWrappedAsyncOpSharedHandleStateContainer

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1898 · function

```
UE::Online::TOnlineAsyncOp::TWrappedAsyncOpSharedHandleStateContainer::TWrappedAsyncOpSharedHandleStateContainer(const TSharedRef<TOnlineAsyncOp<OpType>> & InAsyncOp,TFunction<TOnlineResult<OtherOpType> (const TOnlineResult<OpType> &)> && InResultConversionFunction)
```

Границы Ctags · строки 1898–1902

```
1901 Пустое тело функции.
```

<a id="sym-545928"></a>

## UE::Online::Private::TOnlineAsyncOpBase::Then

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1921 · function

```
auto UE::Online::Private::TOnlineAsyncOpBase::Then(CallableType && InCallable,FOnlineAsyncExecutionPolicy ExecutionPolicy)
```

AST · строки 1921–1941

```
1923 Операция — using ResultType = typename TOnlineAsyncOpCallableTraits<CallableType>::ResultType;
1925 Объявляет — TOnlineAsyncOp<OpType>& Op = static_cast<Outer*>(this)->GetOwningOperation();
1927 Объявляет — TStep<ResultType>* Step = new TStep<ResultType>(MoveTemp(ExecutionPolicy));
1928 Объявляет — TUniquePtr<IStep> StepPtr(Step);
1929 Вызывает Step->SetExecFunction(Op, LastResult, MoveTemp(InCallable))
1931 Вызывает Op.AddStep(MoveTemp(StepPtr))
1933 Если (std::is_same_v<TContinuationResultType_T<ResultType>, void>)
1935   Возвращает TOnlineChainableAsyncOp<OpType, void>(Op)
1937 Иначе
1939   Возвращает TOnlineChainableAsyncOp<OpType, ResultType>(Op, Step->GetResultRef())
```

<a id="sym-545929"></a>

## UE::Online::Private::TOnlineAsyncOpBase::ForEach

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1945 · function

```
auto UE::Online::Private::TOnlineAsyncOpBase::ForEach(CallableType && InCallable,FOnlineAsyncExecutionPolicy ExecutionPolicy)
```

AST · строки 1945–1958

```
1947 Операция — using ResultType = typename TOnlineAsyncOpCallableTraits<CallableType>::ResultType;
1949 Объявляет — TOnlineAsyncOp<OpType>& Op = static_cast<Outer*>(this)->GetOwningOperation();
1951 Объявляет — TForEachStep<ResultType>* Step = new TForEachStep<ResultType>(MoveTemp(ExecutionPolicy));
1952 Объявляет — TUniquePtr<IStep> StepPtr(Step);
1953 Вызывает Step->SetExecFunction(Op, LastResult, MoveTemp(InCallable))
1955 Вызывает Op.AddStep(MoveTemp(StepPtr))
1957 Возвращает TOnlineChainableAsyncOp<OpType, TArray<ResultType>>(Op, Step->GetResultRef())
```

<a id="sym-545930"></a>

## UE::Online::Private::TOnlineAsyncOpBase::ForEachN

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1962 · function

```
auto UE::Online::Private::TOnlineAsyncOpBase::ForEachN(int32 BatchSize,CallableType && InCallable,FOnlineAsyncExecutionPolicy ExecutionPolicy)
```

AST · строки 1962–1975

```
1964 Операция — using CallableResultType = typename TOnlineAsyncOpCallableTraits<CallableType>::ResultType;
1966 Объявляет — TOnlineAsyncOp<OpType>& Op = static_cast<Outer*>(this)->GetOwningOperation();
1968 Объявляет — TForEachNStep<CallableResultType>* Step = new TForEachNStep<CallableResultType>(BatchSize, MoveTemp(ExecutionPolicy));
1969 Объявляет — TUniquePtr<IStep> StepPtr(Step);
1970 Вызывает Step->SetExecFunction(Op, LastResult, MoveTemp(InCallable))
1972 Вызывает Op.AddStep(MoveTemp(StepPtr))
1974 Возвращает TOnlineChainableAsyncOp<OpType, typename TForEachNStep<CallableResultType>::ResultType>(Op, Step->GetResultRef())
```

<a id="sym-545931"></a>

## UE::Online::Private::TOnlineAsyncOpBase::Then

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOp.h, строка 1980 · function

```
auto UE::Online::Private::TOnlineAsyncOpBase::Then(CallableType && InCallable,FOnlineAsyncExecutionPolicy ExecutionPolicy)
```

AST · строки 1980–1999

```
1982 Операция — using ResultType = typename TOnlineAsyncOpCallableTraits<CallableType>::ResultType;
1984 Объявляет — TOnlineAsyncOp<OpType>& Op = static_cast<Outer*>(this)->GetOwningOperation();
1986 Объявляет — TStep<ResultType>* Step = new TStep<ResultType>(MoveTemp(ExecutionPolicy));
1987 Объявляет — TUniquePtr<IStep> StepPtr(Step);
1988 Вызывает Step->SetExecFunction(Op, MoveTemp(InCallable))
1990 Вызывает Op.AddStep(MoveTemp(StepPtr))
1991 Если (std::is_same_v<TContinuationResultType_T<ResultType>, void>)
1993   Возвращает TOnlineChainableAsyncOp<OpType, void>(Op)
1995 Иначе
1997   Возвращает TOnlineChainableAsyncOp<OpType, ResultType>(Op, Step->GetResultRef())
```

<a id="sym-545932"></a>

## UE::Online::CLocalAccountIdDefined::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 15 · prototype

```
decltype(T::LocalAccountId) UE::Online::CLocalAccountIdDefined::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-545933"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 28 · function

```
void UE::Online::LexFromString(EOperationCacheExpirationPolicy & Value,const TCHAR * const String)
```

AST · строки 28–42

```
30 Если (FCString::Stricmp(String, TEXT("Duration")) == 0)
32   Записывает в Value значение EOperationCacheExpirationPolicy::Duration
34 Иначе
34   Если (FCString::Stricmp(String, TEXT("Never")) == 0)
36     Записывает в Value значение EOperationCacheExpirationPolicy::Never
38   Иначе
40     Записывает в Value значение EOperationCacheExpirationPolicy::UponCompletion
```

<a id="sym-545934"></a>

## UE::Online::IOnlineAnyData::~IOnlineAnyData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 54 · prototype

```
UE::Online::IOnlineAnyData::~IOnlineAnyData()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-545935"></a>

## UE::Online::IOnlineAnyData::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 55 · prototype

```
FOnlineTypeName UE::Online::IOnlineAnyData::GetTypeName() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545936"></a>

## UE::Online::IOnlineAnyData::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 58 · function

```
const T * UE::Online::IOnlineAnyData::Get() const
```

AST · строки 58–66

```
60 Если (GetTypeName() == TOnlineTypeInfo<T>::GetTypeName())
62   Возвращает static_cast<const T*>(GetData())
65 Возвращает nullptr
```

<a id="sym-545937"></a>

## UE::Online::IOnlineAnyData::GetRef

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 69 · function

```
const T & UE::Online::IOnlineAnyData::GetRef() const
```

Границы Ctags · строки 69–74

```
71 Объявляет — const T* Value = Get<T>();
72 Вызывает check(Value != nullptr)
73 Возвращает *Value
```

<a id="sym-545938"></a>

## UE::Online::IOnlineAnyData::GetData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 77 · prototype

```
const void * UE::Online::IOnlineAnyData::GetData() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545939"></a>

## UE::Online::TOnlineAnyData::TOnlineAnyData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 86 · function

```
UE::Online::TOnlineAnyData::TOnlineAnyData(const ValueType & InData)
```

AST · строки 86–89

```
87 Инициализирует — : Data(InData)
88 Пустое тело функции.
```

<a id="sym-545940"></a>

## UE::Online::TOnlineAnyData::TOnlineAnyData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 91 · function

```
UE::Online::TOnlineAnyData::TOnlineAnyData(ValueType && InData)
```

AST · строки 91–94

```
92 Инициализирует — : Data(MoveTemp(InData))
93 Пустое тело функции.
```

<a id="sym-545941"></a>

## UE::Online::TOnlineAnyData::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 96 · function

```
FOnlineTypeName UE::Online::TOnlineAnyData::GetTypeName() const
```

AST · строки 96–99

```
98 Возвращает TOnlineTypeInfo<ValueType>::GetTypeName()
```

<a id="sym-545942"></a>

## UE::Online::TOnlineAnyData::GetDataRef

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 101 · function

```
const T & UE::Online::TOnlineAnyData::GetDataRef() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Data
```

<a id="sym-545943"></a>

## UE::Online::TOnlineAnyData::GetData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 107 · function

```
const void * UE::Online::TOnlineAnyData::GetData() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 107–110

```
109 Возвращает &Data
```

<a id="sym-545944"></a>

## UE::Online::Private::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 121 · function

```
uint32 UE::Online::Private::GetTypeHash(const TArray<T> & Array)
```

AST · строки 121–130

```
123 Объявляет — using ::GetTypeHash;
124 Объявляет — uint32 TypeHash = 0;
125 Перебор — for (const T& Value : Array)
127   Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(Value))
129 Возвращает TypeHash
```

<a id="sym-545945"></a>

## UE::Online::Private::COnlineGetTypeHashable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 136 · prototype

```
decltype(Result=GetTypeHash (Val)) UE::Online::Private::COnlineGetTypeHashable::Requires(uint32 & Result,const T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-545946"></a>

## UE::Online::Private::COnlineGetTypeHashable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 141 · prototype

```
decltype(Result=::GetTypeHash (Val)) UE::Online::Private::COnlineGetTypeHashable::Requires(uint32 & Result,const T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-545947"></a>

## UE::Online::Private::COnlineGetTypeHashable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 146 · prototype

```
decltype(Result=::UE::Online::GetTypeHash (Val)) UE::Online::Private::COnlineGetTypeHashable::Requires(uint32 & Result,const T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-545948"></a>

## UE::Online::Private::COnlineGetTypeHashable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 151 · prototype

```
decltype(Result=::UE::Online::Private::GetTypeHash (Val)) UE::Online::Private::COnlineGetTypeHashable::Requires(uint32 & Result,const T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-545949"></a>

## UE::Online::TJoinableOpParamsFuncs::Compare

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 161 · function

```
bool UE::Online::TJoinableOpParamsFuncs::Compare(const typename OpType::Params & First,const typename OpType::Params & Second)
```

AST · строки 161–169

```
163 Объявляет — bool bResult = true;
164 Вызывает Meta::VisitFields<typename OpType::Params>([&bResult, &First, &Second](const auto& Field) { bResult = bResult && (First.*Field.Pointer) == (Second.*Field.Pointer); })
168 Возвращает bResult
```

<a id="sym-545950"></a>

## UE::Online::TJoinableOpParamsFuncs::Compare::__anon5387add10102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 165 · function

```
UE::Online::TJoinableOpParamsFuncs::Compare::__anon5387add10102(const auto& Field)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [&bResult, &First, &Second]
166 Записывает в bResult значение bResult && (First.*Field.Pointer) == (Second.*Field.Pointer)
```

<a id="sym-545951"></a>

## UE::Online::TJoinableOpParamsFuncs::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 171 · function

```
uint32 UE::Online::TJoinableOpParamsFuncs::GetTypeHash(const typename OpType::Params & Params)
```

AST · строки 171–182

```
173 Объявляет — using ::GetTypeHash;
174 Объявляет — using Private::GetTypeHash;
175 Объявляет — uint32 CombinedHash = 0;
176 Вызывает Meta::VisitFields(Params, [&CombinedHash](const TCHAR* FieldName, const auto& Field) { CombinedHash = HashCombine(CombinedHash, GetTypeHash(Field)); })
181 Возвращает CombinedHash
```

<a id="sym-545952"></a>

## UE::Online::TJoinableOpParamsFuncs::GetTypeHash::__anon5387add10202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 178 · function

```
UE::Online::TJoinableOpParamsFuncs::GetTypeHash::__anon5387add10202(const TCHAR* FieldName, const auto& Field)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [&CombinedHash]
179 Записывает в CombinedHash значение HashCombine(CombinedHash, GetTypeHash(Field))
```

<a id="sym-545953"></a>

## UE::Online::TMergeableOpParamsFuncs::Compare

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 189 · function

```
bool UE::Online::TMergeableOpParamsFuncs::Compare(const typename OpType::Params & First,const typename OpType::Params & Second)
```

AST · строки 189–208

```
191 Объявляет — bool bResult = true;
192 Вызывает Meta::VisitFields<typename OpType::Params>([&bResult, &First, &Second](const auto& Field) { constexpr bool bIsMutationFieldType = std::is_same_v<decltype(Field.Pointer), decltype(&OpType::Params::Mutations)>; if constexpr (TModels_V<Private::COnlineGetTypeHashable, decltype(First.*Field.Pointer)> || !bIsMutationFieldType) { if constexpr (bIsMutationFieldType) { if (&OpType::Params::Mutations == Field.Pointer) { return; } } bResult = bResult && (First.*Field.Pointer) == (Second.*Field.Pointer); } })
207 Возвращает bResult
```

<a id="sym-545954"></a>

## UE::Online::TMergeableOpParamsFuncs::Compare::__anon5387add10302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 193 · function

```
UE::Online::TMergeableOpParamsFuncs::Compare::__anon5387add10302(const auto& Field)
```

Лямбда AST · строки 193–206

```
192 Захват лямбды — [&bResult, &First, &Second]
194 Объявляет — constexpr bool bIsMutationFieldType = std::is_same_v<decltype(Field.Pointer), decltype(&OpType::Params::Mutations)>;
195 Если (TModels_V<Private::COnlineGetTypeHashable, decltype(First.*Field.Pointer)> || !bIsMutationFieldType)
197   Если (bIsMutationFieldType)
199     Если (&OpType::Params::Mutations == Field.Pointer)
201       Завершает вызов без значения
204   Записывает в bResult значение bResult && (First.*Field.Pointer) == (Second.*Field.Pointer)
```

<a id="sym-545955"></a>

## UE::Online::TMergeableOpParamsFuncs::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 210 · function

```
uint32 UE::Online::TMergeableOpParamsFuncs::GetTypeHash(const typename OpType::Params & Params)
```

AST · строки 210–231

```
212 Объявляет — using ::GetTypeHash;
213 Объявляет — using Private::GetTypeHash;
214 Объявляет — uint32 CombinedHash = 0;
215 Вызывает Meta::VisitFields<typename OpType::Params>([&Params, &CombinedHash](const auto& Field) { constexpr bool bIsMutationFieldType = std::is_same_v<decltype(Field.Pointer), decltype(&OpType::Params::Mutations)>; if constexpr (TModels_V<Private::COnlineGetTypeHashable, decltype(Params.*Field.Pointer)> || !bIsMutationFieldType) { if constexpr (bIsMutationFieldType) { if (&OpType::Params::Mutations == Field.Pointer) { return; } } CombinedHash = HashCombine(CombinedHash, GetTypeHash(Params.*Field.Pointer)); } })
230 Возвращает CombinedHash
```

<a id="sym-545956"></a>

## UE::Online::TMergeableOpParamsFuncs::GetTypeHash::__anon5387add10402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 216 · function

```
UE::Online::TMergeableOpParamsFuncs::GetTypeHash::__anon5387add10402(const auto& Field)
```

Лямбда AST · строки 216–229

```
215 Захват лямбды — [&Params, &CombinedHash]
217 Объявляет — constexpr bool bIsMutationFieldType = std::is_same_v<decltype(Field.Pointer), decltype(&OpType::Params::Mutations)>;
218 Если (TModels_V<Private::COnlineGetTypeHashable, decltype(Params.*Field.Pointer)> || !bIsMutationFieldType)
220   Если (bIsMutationFieldType)
222     Если (&OpType::Params::Mutations == Field.Pointer)
224       Завершает вызов без значения
227   Записывает в CombinedHash значение HashCombine(CombinedHash, GetTypeHash(Params.*Field.Pointer))
```

<a id="sym-545957"></a>

## UE::Online::TMergeableOpParamsFuncs::Merge

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 233 · function

```
void UE::Online::TMergeableOpParamsFuncs::Merge(typename OpType::Params & CurrentParams,typename OpType::Params && NewParams)
```

AST · строки 233–236

```
235 Обновляет CurrentParams.Mutations операцией += с MoveTemp(NewParams.Mutations)
```

<a id="sym-545958"></a>

## UE::Online::FOnlineAsyncOpCache::FOnlineAsyncOpCache

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 242 · function

```
UE::Online::FOnlineAsyncOpCache::FOnlineAsyncOpCache(const FString & ConfigPath,class FOnlineServicesCommon & InServices)
```

AST · строки 242–245

```
243 Инициализирует — : Services(InServices)
244 Пустое тело функции.
```

<a id="sym-545959"></a>

## UE::Online::FOnlineAsyncOpCache::GetOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 249 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineAsyncOpCache::GetOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 249–275

```
251 Объявляет — TUniquePtr<TWrappedOperation<OpType>> WrappedOp = MakeUnique<TWrappedOperation<OpType>>(Services, MoveTemp(Params));
252 Объявляет — TSharedRef<TOnlineAsyncOp<OpType>> Op = WrappedOp->GetDataRef();
254 Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
257   Вызывает Op->Data.template Set<decltype(Params.LocalAccountId)>(TEXT("LocalAccountId"), Op->GetParams().LocalAccountId)
260 Записывает в Op->OpCacheHandle значение Op->OnComplete().Add(GetSharedThis(), [this](const TOnlineAsyncOp<OpType>& ThisOp, const TOnlineResult<OpType>& Result) { const TOnlineAsyncOp<OpType>* ThisOpPtr = &ThisOp; IndependentOperations.RemoveAll([ThisOpPtr](const TUniquePtr<IWrappedOperation>& WrappedOp) { const TSharedRef<TOnlineAsyncOp<OpType>>* Op = WrappedOp->Get<TSharedRef<TOnlineAsyncOp<OpType>>>(); if (Op) { return ThisOpPtr == &(*Op).Get(); } return false; }); })
272 Вызывает IndependentOperations.Add(MoveTemp(WrappedOp))
274 Возвращает Op
```

<a id="sym-545960"></a>

## UE::Online::FOnlineAsyncOpCache::GetOp::__anon5387add10502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 260 · function

```
UE::Online::FOnlineAsyncOpCache::GetOp::__anon5387add10502(const TOnlineAsyncOp<OpType>& ThisOp, const TOnlineResult<OpType>& Result)
```

Лямбда AST · строки 260–270

```
260 Захват лямбды — [this]
261 Объявляет — const TOnlineAsyncOp<OpType>* ThisOpPtr = &ThisOp;
262 Вызывает IndependentOperations.RemoveAll([ThisOpPtr](const TUniquePtr<IWrappedOperation>& WrappedOp) { const TSharedRef<TOnlineAsyncOp<OpType>>* Op = WrappedOp->Get<TSharedRef<TOnlineAsyncOp<OpType>>>(); if (Op) { return ThisOpPtr == &(*Op).Get(); } return false; })
```

<a id="sym-545961"></a>

## UE::Online::FOnlineAsyncOpCache::GetOp::__anon5387add10502::__anon5387add10602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 262 · function

```
UE::Online::FOnlineAsyncOpCache::GetOp::__anon5387add10502::__anon5387add10602(const TUniquePtr<IWrappedOperation>& WrappedOp)
```

Лямбда AST · строки 262–269

```
262 Захват лямбды — [ThisOpPtr]
263 Объявляет — const TSharedRef<TOnlineAsyncOp<OpType>>* Op = WrappedOp->Get<TSharedRef<TOnlineAsyncOp<OpType>>>();
264 Если (Op)
266   Возвращает ThisOpPtr == &(*Op).Get()
268 Возвращает false
```

<a id="sym-545962"></a>

## UE::Online::FOnlineAsyncOpCache::GetJoinableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 279 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineAsyncOpCache::GetJoinableOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 279–351

```
281 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> Op;
284 Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
286   Если (TUniquePtr<IWrappedOperation>* OpPtr = UserOperations.FindOrAdd(Params.LocalAccountId).Find(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Params)))
288     Если (!(*OpPtr)->IsExpired())
290       Записывает в Op значение (*OpPtr)->GetRef<TSharedRef<TOnlineAsyncOp<OpType>>>()
294 Иначе
296   Если (TUniquePtr<IWrappedOperation>* OpPtr = Operations.Find(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Params)))
298     Если (!(*OpPtr)->IsExpired())
300       Записывает в Op значение (*OpPtr)->GetRef<TSharedRef<TOnlineAsyncOp<OpType>>>()
305 Если (!Op)
307   Объявляет — FOperationConfig Config;
308   Вызывает check(LoadConfigFn)
309   Вызывает LoadConfigFn(Config, ConfigSectionHierarchy)
311   Записывает в Op значение CreateOp<OpType, ParamsFuncsType>(MoveTemp(Params))
312   Записывает в Op->OpCacheHandle значение Op->OnComplete().Add(GetSharedThis(), [this, Config](const TOnlineAsyncOp<OpType>& ThisOp, const TOnlineResult<OpType>& Result) { if ((ThisOp.GetState() == EAsyncOpState::Cancelled && !Config.bCacheError) || (Result.IsError() && !Config.bCacheError) || (Config.CacheExpiration == EOperationCacheExpirationPolicy::UponCompletion)) { if constexpr (TModels_V<CLocalAccountIdDefined, typename OpType::Params>) { UserOperations.FindOrAdd(ThisOp.GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams())); } else { Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams())); } } else if (Config.CacheExpiration == EOperationCacheExpirationPolicy::Duration) { // Set timer with duration to remove cached operation FTSTicker::GetCoreTicker().AddTicker(TEXT("OnlineAsyncOpCacheExpiry"), Config.CacheExpirySeconds, [this, WeakOp = ThisOp.AsWeak()](float) { TSharedPtr<const TOnlineAsyncOp<OpType>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { if constexpr (TModels_V<CLocalAccountIdDefined, typename OpType::Params>) { UserOperations.FindOrAdd(PinnedOp->GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams())); } else { Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams())); } } return false; }); } })
350 Возвращает Op.ToSharedRef()
```

<a id="sym-545963"></a>

## UE::Online::FOnlineAsyncOpCache::GetJoinableOp::__anon5387add10702

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 313 · function

```
UE::Online::FOnlineAsyncOpCache::GetJoinableOp::__anon5387add10702(const TOnlineAsyncOp<OpType>& ThisOp, const TOnlineResult<OpType>& Result)
```

Лямбда AST · строки 313–347

```
312 Захват лямбды — [this, Config]
314 Если ((ThisOp.GetState() == EAsyncOpState::Cancelled && !Config.bCacheError) || (Result.IsError() && !Config.bCacheError) || (Config.CacheExpiration == EOperationCacheExpirationPolicy::UponCompletion))
318   Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
320     Вызывает UserOperations.FindOrAdd(ThisOp.GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams()))
322   Иначе
324     Вызывает Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams()))
327 Иначе
327   Если (Config.CacheExpiration == EOperationCacheExpirationPolicy::Duration)
330     Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("OnlineAsyncOpCacheExpiry"), Config.CacheExpirySeconds, [this, WeakOp = ThisOp.AsWeak()](float) { TSharedPtr<const TOnlineAsyncOp<OpType>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { if constexpr (TModels_V<CLocalAccountIdDefined, typename OpType::Params>) { UserOperations.FindOrAdd(PinnedOp->GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams())); } else { Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams())); } } return false; })
```

<a id="sym-545964"></a>

## UE::Online::FOnlineAsyncOpCache::GetJoinableOp::__anon5387add10702::__anon5387add10802

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 331 · function

```
UE::Online::FOnlineAsyncOpCache::GetJoinableOp::__anon5387add10702::__anon5387add10802(float)
```

Лямбда AST · строки 331–345

```
331 Захват лямбды — [this, WeakOp = ThisOp.AsWeak()]
332 Объявляет — TSharedPtr<const TOnlineAsyncOp<OpType>> PinnedOp = WeakOp.Pin();
333 Если (PinnedOp.IsValid())
335   Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
337     Вызывает UserOperations.FindOrAdd(PinnedOp->GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams()))
339   Иначе
341     Вызывает Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(PinnedOp->GetParams()))
344 Возвращает false
```

<a id="sym-545965"></a>

## UE::Online::FOnlineAsyncOpCache::GetMergeableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 355 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineAsyncOpCache::GetMergeableOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 355–401

```
357 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> Op;
360 Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
362   Если (TUniquePtr<IWrappedOperation>* OpPtr = UserOperations.FindOrAdd(Params.LocalAccountId).Find(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Params)))
364     Записывает в Op значение (*OpPtr)->GetRef<TSharedRef<TOnlineAsyncOp<OpType>>>()
367 Иначе
369   Если (TUniquePtr<IWrappedOperation>* OpPtr = Operations.Find(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Params)))
371     Записывает в Op значение (*OpPtr)->GetRef<TSharedRef<TOnlineAsyncOp<OpType>>>()
375 Если (Op)
377   Вызывает ParamsFuncsType::Merge(Op->SharedState->Params, MoveTemp(Params))
379 Иначе
381   Объявляет — FOperationConfig Config;
382   Вызывает check(LoadConfigFn)
383   Вызывает LoadConfigFn(Config, ConfigSectionHierarchy)
385   Записывает в Op значение CreateOp<OpType, ParamsFuncsType>(MoveTemp(Params))
387   Записывает в Op->OpCacheHandle значение Op->OnStart().Add(GetSharedThis(), [this](const TOnlineAsyncOp<OpType>& ThisOp) { if constexpr (TModels_V<CLocalAccountIdDefined, typename OpType::Params>) { UserOperations.FindOrAdd(ThisOp.GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams())); } else { Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams())); } })
400 Возвращает Op.ToSharedRef()
```

<a id="sym-545966"></a>

## UE::Online::FOnlineAsyncOpCache::GetMergeableOp::__anon5387add10902

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 388 · function

```
UE::Online::FOnlineAsyncOpCache::GetMergeableOp::__anon5387add10902(const TOnlineAsyncOp<OpType>& ThisOp)
```

Лямбда AST · строки 388–397

```
387 Захват лямбды — [this]
389 Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
391   Вызывает UserOperations.FindOrAdd(ThisOp.GetParams().LocalAccountId).Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams()))
393 Иначе
395   Вызывает Operations.Remove(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(ThisOp.GetParams()))
```

<a id="sym-545967"></a>

## UE::Online::FOnlineAsyncOpCache::SetLoadConfigFn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 403 · function

```
void UE::Online::FOnlineAsyncOpCache::SetLoadConfigFn(TUniqueFunction<bool (FOperationConfig &,const TArray<FString> &)> && InLoadConfigFn)
```

AST · строки 403–406

```
405 Записывает в LoadConfigFn значение MoveTemp(InLoadConfigFn)
```

<a id="sym-545968"></a>

## UE::Online::FOnlineAsyncOpCache::ClearAllCallbacks

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 412 · prototype

```
void UE::Online::FOnlineAsyncOpCache::ClearAllCallbacks()
```

[Разбор связанной реализации](symbols-0546.md#sym-545287)

Комментарий исходника

```
Internal use only {
TODO: Move into package scope instead
```

<a id="sym-545969"></a>

## UE::Online::FOnlineAsyncOpCache::CancelAll

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 413 · prototype

```
void UE::Online::FOnlineAsyncOpCache::CancelAll()
```

[Разбор связанной реализации](symbols-0546.md#sym-545288)

<a id="sym-545970"></a>

## UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 414 · prototype

```
bool UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperation() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545289)

<a id="sym-545971"></a>

## UE::Online::FOnlineAsyncOpCache::GetSharedThis

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 418 · prototype

```
TSharedRef<FOnlineAsyncOpCache> UE::Online::FOnlineAsyncOpCache::GetSharedThis()
```

[Разбор связанной реализации](symbols-0546.md#sym-545286)

<a id="sym-545972"></a>

## UE::Online::FOnlineAsyncOpCache::CreateOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 423 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineAsyncOpCache::CreateOp(typename OpType::Params && Params)
```

AST · строки 423–442

```
425 Объявляет — TUniquePtr<TWrappedOperation<OpType>> WrappedOp = MakeUnique<TWrappedOperation<OpType>>(Services, MoveTemp(Params));
427 Объявляет — TSharedRef<TOnlineAsyncOp<OpType>> Op = WrappedOp->GetDataRef();
429 Если (TModels_V<CLocalAccountIdDefined, typename OpType::Params>)
432   Вызывает Op->Data.template Set<decltype(Params.LocalAccountId)>(TEXT("LocalAccountId"), Op->GetParams().LocalAccountId)
434   Вызывает UserOperations.FindOrAdd(Op->GetParams().LocalAccountId).Add(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Op->GetParams()), MoveTemp(WrappedOp))
436 Иначе
438   Вызывает Operations.Add(FWrappedOperationKey::Create<OpType, ParamsFuncsType>(Op->GetParams()), MoveTemp(WrappedOp))
441 Возвращает MoveTemp(Op)
```

<a id="sym-545973"></a>

## UE::Online::FOnlineAsyncOpCache::IWrappedOperation::IsExpired

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 447 · prototype

```
bool UE::Online::FOnlineAsyncOpCache::IWrappedOperation::IsExpired()
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545974"></a>

## UE::Online::FOnlineAsyncOpCache::IWrappedOperation::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 448 · prototype

```
void UE::Online::FOnlineAsyncOpCache::IWrappedOperation::Cancel()
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545975"></a>

## UE::Online::FOnlineAsyncOpCache::IWrappedOperation::ClearCallback

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 449 · prototype

```
void UE::Online::FOnlineAsyncOpCache::IWrappedOperation::ClearCallback()
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545976"></a>

## UE::Online::FOnlineAsyncOpCache::IWrappedOperation::GetAsyncOpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 450 · prototype

```
EAsyncOpState UE::Online::FOnlineAsyncOpCache::IWrappedOperation::GetAsyncOpState() const
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545977"></a>

## UE::Online::FOnlineAsyncOpCache::TWrappedOperation::TWrappedOperation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 458 · function

```
UE::Online::FOnlineAsyncOpCache::TWrappedOperation::TWrappedOperation(ParamTypes &&...Params)
```

AST · строки 458–461

```
459 Инициализирует — : TOnlineAnyData<TSharedRef<TOnlineAsyncOp<OpType>>, IWrappedOperation>(MakeShared<TOnlineAsyncOp<OpType>>(Forward<ParamTypes>(Params)...))
460 Пустое тело функции.
```

<a id="sym-545978"></a>

## UE::Online::FOnlineAsyncOpCache::TWrappedOperation::GetAsyncOpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 463 · function

```
EAsyncOpState UE::Online::FOnlineAsyncOpCache::TWrappedOperation::GetAsyncOpState() const
```

AST · строки 463–466

```
465 Возвращает this->GetDataRef()->GetState()
```

<a id="sym-545979"></a>

## UE::Online::FOnlineAsyncOpCache::TWrappedOperation::IsExpired

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 468 · function

```
bool UE::Online::FOnlineAsyncOpCache::TWrappedOperation::IsExpired()
```

AST · строки 468–478

```
470 Если (this->GetDataRef()->GetState() == EAsyncOpState::Cancelled)
472   Возвращает true
477 Возвращает false
```

<a id="sym-545980"></a>

## UE::Online::FOnlineAsyncOpCache::TWrappedOperation::ClearCallback

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 480 · function

```
void UE::Online::FOnlineAsyncOpCache::TWrappedOperation::ClearCallback()
```

AST · строки 480–483

```
482 Вызывает this->GetDataRef()->ClearCallback()
```

<a id="sym-545981"></a>

## UE::Online::FOnlineAsyncOpCache::TWrappedOperation::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 485 · function

```
void UE::Online::FOnlineAsyncOpCache::TWrappedOperation::Cancel()
```

AST · строки 485–488

```
487 Вызывает this->GetDataRef()->Cancel(UE::Online::FOnlineError(Errors::ErrorCode::Common::Cancelled))
```

<a id="sym-545982"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::Create

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 495 · function

```
FWrappedOperationKey UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::Create(const typename OpType::Params & Params)
```

AST · строки 495–498

```
497 Возвращает FWrappedOperationKey(TUniquePtr<IWrappedOperationKeyImpl>(new TWrappedOperationKeyImpl<OpType, ParamsFuncsType>(Params)))
```

<a id="sym-545983"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 500 · function

```
bool UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::operator ==(const FWrappedOperationKey & Other) const
```

Возвращает результат Impl->Compare с аргументами *Other.Impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает Impl->Compare(*Other.Impl)
```

<a id="sym-545984"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 505 · function

```
uint32 UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::GetTypeHash() const
```

Возвращает результат Impl->GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает Impl->GetTypeHash()
```

<a id="sym-545985"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::IWrappedOperationKeyImpl::Compare

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 514 · prototype

```
bool UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::IWrappedOperationKeyImpl::Compare(const IWrappedOperationKeyImpl & Other) const
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545986"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::IWrappedOperationKeyImpl::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 515 · prototype

```
uint32 UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::IWrappedOperationKeyImpl::GetTypeHash() const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545987"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::FWrappedOperationKey

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 518 · function

```
UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::FWrappedOperationKey(TUniquePtr<IWrappedOperationKeyImpl> && InImpl)
```

AST · строки 518–521

```
519 Инициализирует — : Impl(MoveTemp(InImpl))
520 Пустое тело функции.
```

<a id="sym-545988"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::TWrappedOperationKeyImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 530 · function

```
UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::TWrappedOperationKeyImpl(DataType & ParamsRef)
```

AST · строки 530–533

```
531 Инициализирует — : TOnlineAnyData<DataType&, IWrappedOperationKeyImpl>(ParamsRef)
532 Пустое тело функции.
```

<a id="sym-545989"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::Compare

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 535 · function

```
bool UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::Compare(const IWrappedOperationKeyImpl & Other) const
```

AST · строки 535–543

```
537 Если (Other.GetTypeName() == this->GetTypeName())
539   Возвращает ParamsFuncsType::Compare(this->template GetRef<ValueType>(), Other.template GetRef<ValueType>())
542 Возвращает false
```

<a id="sym-545990"></a>

## UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 545 · function

```
uint32 UE::Online::FOnlineAsyncOpCache::FWrappedOperationKey::TWrappedOperationKeyImpl::GetTypeHash() const
```

AST · строки 545–549

```
547 Объявляет — const uint32 Hash = ParamsFuncsType::GetTypeHash(this->template GetRef<ValueType>());
548 Возвращает HashCombine(::UE::Online::GetTypeHash(this->GetTypeName()), Hash)
```

<a id="sym-545991"></a>

## UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperationIn

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 557 · prototype

```
bool UE::Online::FOnlineAsyncOpCache::HasAnyRunningOperationIn(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545290)

<a id="sym-545992"></a>

## UE::Online::FOnlineAsyncOpCache::ClearCallbacks

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 558 · prototype

```
void UE::Online::FOnlineAsyncOpCache::ClearCallbacks(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations)
```

[Разбор связанной реализации](symbols-0546.md#sym-545291)

<a id="sym-545993"></a>

## UE::Online::FOnlineAsyncOpCache::CancelOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 559 · prototype

```
void UE::Online::FOnlineAsyncOpCache::CancelOperations(const TMap<FWrappedOperationKey,TUniquePtr<IWrappedOperation>> & InOperations)
```

[Разбор связанной реализации](symbols-0546.md#sym-545292)

<a id="sym-545994"></a>

## UE::Online::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpCache.h, строка 566 · function

```
uint32 UE::Online::GetTypeHash(const FOnlineAsyncOpCache::FWrappedOperationKey & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает Key.GetTypeHash()
```

<a id="sym-545995"></a>

## UE::Online::FOnlineAsyncOpQueue::FOnlineAsyncOpQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 18 · function

```
UE::Online::FOnlineAsyncOpQueue::FOnlineAsyncOpQueue()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-545996"></a>

## UE::Online::FOnlineAsyncOpQueue::~FOnlineAsyncOpQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 22 · function

```
UE::Online::FOnlineAsyncOpQueue::~FOnlineAsyncOpQueue()
```

AST · строки 22–28

```
24 Цикл — for (TOptional<TSharedRef<IWrappedOp>> Operation = QueuedOperations.Dequeue(); Operation.IsSet(); Operation = QueuedOperations.Dequeue())
26   Вызывает Operation.GetValue()->Cancel(Errors::Cancelled())
```

<a id="sym-545997"></a>

## UE::Online::FOnlineAsyncOpQueue::Enqueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 31 · function

```
void UE::Online::FOnlineAsyncOpQueue::Enqueue(TOnlineAsyncOp<OpType> & Op,double DelayInSeconds=0.0)
```

AST · строки 31–35

```
33 Вызывает QueuedOperations.Enqueue(MakeShared<TWrappedOp<OpType>>(Op, DelayInSeconds))
34 Вызывает TryStartOperations()
```

<a id="sym-545998"></a>

## UE::Online::FOnlineAsyncOpQueue::IsIdle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 37 · prototype

```
bool UE::Online::FOnlineAsyncOpQueue::IsIdle() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-545999"></a>

## UE::Online::FOnlineAsyncOpQueue::TryStartOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 39 · prototype

```
void UE::Online::FOnlineAsyncOpQueue::TryStartOperations()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546000"></a>

## UE::Online::FOnlineAsyncOpQueue::IWrappedOp::~IWrappedOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 45 · prototype

```
UE::Online::FOnlineAsyncOpQueue::IWrappedOp::~IWrappedOp()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

