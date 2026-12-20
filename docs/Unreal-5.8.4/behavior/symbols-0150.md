# Записи 149001–150000

[По модулям](README.md) · [Предыдущий том](symbols-0149.md) · [Следующий том](symbols-0151.md)

<a id="sym-149001"></a>

## UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ConcertSyncCoreReplicatedPropertySource.h, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::ConcertClientSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FSelectablePropertyInfo & SelectableOption)> Delegate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-149002"></a>

## UE::ConcertClientSharedSlate::FReplicatablePropertySource::FReplicatablePropertySource

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ReplicatablePropertySource.h, строка 15 · function

```
UE::ConcertClientSharedSlate::FReplicatablePropertySource::FReplicatablePropertySource(UClass * Class)
```

AST · строки 15–17

```
16 Инициализирует — : Class(Class)
17 Пустое тело функции.
```

<a id="sym-149003"></a>

## UE::ConcertClientSharedSlate::FReplicatablePropertySource::EnumerateProperties

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ReplicatablePropertySource.h, строка 20 · function

```
void UE::ConcertClientSharedSlate::FReplicatablePropertySource::EnumerateProperties(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FPropertyInfo & Property)> Delegate) const
```

AST · строки 20–31

```
22 Если (!Class.IsValid())
24   Завершает вызов без значения
27 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*Class.Get(), [this, &Delegate](FConcertPropertyChain&& Property) { return Delegate(ConcertSharedSlate::FPropertyInfo(Property)); })
```

<a id="sym-149004"></a>

## UE::ConcertClientSharedSlate::FReplicatablePropertySource::EnumerateProperties::__anonbad1c5410102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/ReplicatablePropertySource.h, строка 28 · function

```
UE::ConcertClientSharedSlate::FReplicatablePropertySource::EnumerateProperties::__anonbad1c5410102(FConcertPropertyChain&& Property)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this, &Delegate]
29 Возвращает Delegate(ConcertSharedSlate::FPropertyInfo(Property))
```

<a id="sym-149005"></a>

## UE::ConcertClientSharedSlate::FSelectPropertyFromUClassModel::ProcessPropertySource

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertySource/SelectPropertyFromUClassModel.h, строка 22 · prototype

```
void UE::ConcertClientSharedSlate::FSelectPropertyFromUClassModel::ProcessPropertySource(const ConcertSharedSlate::FPropertySourceContext & Context,TFunctionRef<void (const ConcertSharedSlate::IPropertySource & Model)> Processor) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148872)

Комментарий исходника

```
~ Begin IPropertySelectionProcessor Interface
```

<a id="sym-149006"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertyUtils.h, строка 26 · prototype

```
void UE::ConcertClientSharedSlate::PropertyUtils::EnumerateAdditionalPropertiesToAdd(const UClass & ObjectClass,TConstArrayView<FConcertPropertyChain> PropertiesToAdd,TFunctionRef<void (FConcertPropertyChain && AdditionalProperty)> Callback)
```

[Разбор связанной реализации](symbols-0149.md#sym-148873)

Комментарий исходника

```
Called when the user adds a property in the property tree view.
This finds additional properties that should also be added.

Examples:
- User adds a struct property: Add all child properties automatically
- User adds a container property: All all child properties automatically if it is a struct

@param ObjectClass The class the properties belong to
@param PropertiesToAdd The properties about to be added a replication stream model
@param Callback Callback to receive the additional properties
```

<a id="sym-149007"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertyUtils.h, строка 33 · function

```
void UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd(const UClass & ObjectClass,TArray<FConcertPropertyChain> & InOutPropertiesToAdd)
```

AST · строки 33–39

```
36 Объявляет — TArray<FConcertPropertyChain> AdditionalProperties;
37 Вызывает EnumerateAdditionalPropertiesToAdd(ObjectClass, InOutPropertiesToAdd, [&AdditionalProperties](FConcertPropertyChain&& Chain){ AdditionalProperties.Emplace(MoveTemp(Chain)); })
38 Вызывает InOutPropertiesToAdd.Append(AdditionalProperties)
```

<a id="sym-149008"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd::__anon8244a1140102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertyUtils.h, строка 37 · function

```
UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd::__anon8244a1140102(FConcertPropertyChain&& Chain)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [&AdditionalProperties]
37 Вызывает AdditionalProperties.Emplace(MoveTemp(Chain))
```

<a id="sym-149009"></a>

## UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/Model/PropertyUtils.h, строка 41 · function

```
void UE::ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd(const FSoftClassPath & ObjectClass,TArray<FConcertPropertyChain> & InOutPropertiesToAdd)
```

AST · строки 41–48

```
43 Объявляет — const UClass* Class = ObjectClass.TryLoadClass<UObject>();
44 Если (ensureAlwaysMsgf(Class, TEXT("Unresolved class %s"), *ObjectClass.ToString()))
46   Вызывает AppendAdditionalPropertiesToAdd(*Class, InOutPropertiesToAdd)
```

<a id="sym-149010"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::FHideObjectsNotInWorldLogic

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 21 · prototype

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::FHideObjectsNotInWorldLogic()
```

[Разбор связанной реализации](symbols-0149.md#sym-148895)

<a id="sym-149011"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::~FHideObjectsNotInWorldLogic

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 22 · prototype

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::~FHideObjectsNotInWorldLogic()
```

[Разбор связанной реализации](symbols-0149.md#sym-148896)

<a id="sym-149012"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 25 · prototype

```
bool UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::ShouldShowObject(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148897)

Комментарий исходника

```
@return Whether this object should be shown to the user.
```

<a id="sym-149013"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 27 · prototype

```
UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::DECLARE_MULTICAST_DELEGATE(FOnRefreshObjects)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefreshObjects). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-149014"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnRefreshObjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 28 · function

```
FOnRefreshObjects & UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnRefreshObjects()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnRefreshObjectsDelegate
```

<a id="sym-149015"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnWorldAdded

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 35 · function

```
void UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnWorldAdded(UWorld * World) const
```

Передаёт управление OnRefreshObjectsDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает OnRefreshObjectsDelegate.Broadcast()
```

<a id="sym-149016"></a>

## UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnWorldDestroyed

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/HideObjectsNotInWorldLogic.h, строка 36 · function

```
void UE::ConcertClientSharedSlate::FHideObjectsNotInWorldLogic::OnWorldDestroyed(UWorld * World) const
```

Передаёт управление OnRefreshObjectsDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает OnRefreshObjectsDelegate.Broadcast()
```

<a id="sym-149017"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::FModifyObjectInLevelHandler

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 33 · prototype

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::FModifyObjectInLevelHandler(ConcertSharedSlate::IEditableReplicationStreamModel & UpdatedModel UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param UpdatedModel The model to modified when an object is modified. The caller ensures it outlives the constructed object.
```

<a id="sym-149018"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::~FModifyObjectInLevelHandler

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 36 · prototype

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::~FModifyObjectInLevelHandler()
```

[Разбор связанной реализации](symbols-0149.md#sym-148900)

<a id="sym-149019"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 38 · prototype

```
UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::DECLARE_MULTICAST_DELEGATE(FOnHierarchyNeedsRefresh)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHierarchyNeedsRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-149020"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnHierarchyNeedsRefresh

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 40 · function

```
FOnHierarchyNeedsRefresh & UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnHierarchyNeedsRefresh()
```

Границы Ctags · строки 40–40

```
40 Возвращает OnHierarchyNeedsRefreshDelegate
```

<a id="sym-149021"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 50 · prototype

```
void UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnActorDeleted(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148901)

<a id="sym-149022"></a>

## UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Editor/UnrealEditor/ModifyObjectInLevelHandler.h, строка 51 · prototype

```
void UE::ConcertClientSharedSlate::FModifyObjectInLevelHandler::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148903)

<a id="sym-149023"></a>

## UE::ConcertClientSharedSlate::GetObjectDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/ObjectNameUtils.h, строка 12 · prototype

```
FText UE::ConcertClientSharedSlate::GetObjectDisplayName(const TSoftObjectPtr<> & ObjectPath)
```

[Разбор связанной реализации](symbols-0149.md#sym-148958)

Комментарий исходника

```
@return The display name of ObjectPath to use for Concert replication UI.
```

<a id="sym-149024"></a>

## FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursivelyBreakable

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertPerClassSubobjectMatchingRules.h, строка 41 · prototype

```
void FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursivelyBreakable(const UObject & Object,TFunctionRef<EBreakBehavior (UObject &)> OnSubobjectMatched) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148961)

Комментарий исходника

```
Recursively walks up Object class hierarchy and tries to find subobjects
```

<a id="sym-149025"></a>

## FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursively

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertPerClassSubobjectMatchingRules.h, строка 42 · function

```
void FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursively(const UObject & Object,TFunctionRef<void (UObject &)> OnSubobjectMatched) const
```

AST · строки 42–49

```
44 Возвращает MatchSubobjectsRecursivelyBreakable(Object, [&OnSubobjectMatched](UObject& Object) { OnSubobjectMatched(Object); return EBreakBehavior::Continue; })
```

<a id="sym-149026"></a>

## FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursively::__anon427bcf4a0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertPerClassSubobjectMatchingRules.h, строка 45 · function

```
FConcertPerClassSubobjectMatchingRules::MatchSubobjectsRecursively::__anon427bcf4a0102(UObject& Object)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [&OnSubobjectMatched]
46 Вызывает OnSubobjectMatched(Object)
47 Возвращает EBreakBehavior::Continue
```

<a id="sym-149027"></a>

## FConcertStreamObjectAutoBindingRules::AddDefaultPropertiesFromSettings

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertStreamObjectAutoBindingRules.h, строка 53 · prototype

```
void FConcertStreamObjectAutoBindingRules::AddDefaultPropertiesFromSettings(UClass & Class,TFunctionRef<void (FConcertPropertyChain && Chain)> Callback) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148967)

Комментарий исходника

```
Reads DefaultPropertySelection and calls Callback for any default property selections based on the Class just added.
```

<a id="sym-149028"></a>

## FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertSubobjectMatchingRules.h, строка 62 · prototype

```
void FConcertSubobjectMatchingRules::MatchToSubobjectsBreakable(const UObject & AddedObject,TFunctionRef<EBreakBehavior (UObject &)> OnSubobjectMatched) const
```

[Разбор связанной реализации](symbols-0149.md#sym-148969)

Комментарий исходника

```
Looks for subobjects in AddedObject that match these rules.
This looks for direct subobjects only though you can call MatchToSubobjectsIn recursively on what you received through OnSubobjectMatched.
```

<a id="sym-149029"></a>

## FConcertSubobjectMatchingRules::MatchToSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertSubobjectMatchingRules.h, строка 63 · function

```
void FConcertSubobjectMatchingRules::MatchToSubobjects(const UObject & AddedObject,TFunctionRef<void (UObject &)> OnSubobjectMatched) const
```

AST · строки 63–70

```
65 Возвращает MatchToSubobjectsBreakable(AddedObject, [&OnSubobjectMatched](UObject& Object) { OnSubobjectMatched(Object); return EBreakBehavior::Continue; })
```

<a id="sym-149030"></a>

## FConcertSubobjectMatchingRules::MatchToSubobjects::__anon478cc38d0102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Replication/Settings/ConcertSubobjectMatchingRules.h, строка 66 · function

```
FConcertSubobjectMatchingRules::MatchToSubobjects::__anon478cc38d0102(UObject& Object)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&OnSubobjectMatched]
67 Вызывает OnSubobjectMatched(Object)
68 Возвращает EBreakBehavior::Continue
```

<a id="sym-149031"></a>

## UE::ConcertClientSharedSlate::MakeClientInfoGetter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 17 · function

```
ConcertSharedSlate::FGetOptionalClientInfo UE::ConcertClientSharedSlate::MakeClientInfoGetter(const TSharedRef<IConcertClient> & Client)
```

AST · строки 17–43

```
19 Возвращает ConcertSharedSlate::FGetOptionalClientInfo::CreateLambda([WeakClient = Client.ToWeakPtr()](const FGuid& ClientEndpointId) -> TOptional<FConcertClientInfo> { TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin(); if (!ClientPin) { return {}; } const TSharedPtr<IConcertClientSession> Session = ClientPin->GetCurrentSession(); if (!Session) { return {}; } // FindSessionClient does not work for the local client if (ClientEndpointId == Session->GetSessionClientEndpointId()) { return ClientPin->GetClientInfo(); } FConcertSessionClientInfo ClientInfo; Session->FindSessionClient(ClientEndpointId, ClientInfo); return ClientInfo.ClientInfo; })
```

<a id="sym-149032"></a>

## UE::ConcertClientSharedSlate::MakeClientInfoGetter::__anoneca4b7d10102

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 20 · function

```
TOptional<FConcertClientInfo> UE::ConcertClientSharedSlate::MakeClientInfoGetter::__anoneca4b7d10102(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 20–42

```
19 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
21 Объявляет — TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin();
22 Если (!ClientPin)
24   Возвращает {}
27 Объявляет — const TSharedPtr<IConcertClientSession> Session = ClientPin->GetCurrentSession();
28 Если (!Session)
30   Возвращает {}
34 Если (ClientEndpointId == Session->GetSessionClientEndpointId())
36   Возвращает ClientPin->GetClientInfo()
39 Объявляет — FConcertSessionClientInfo ClientInfo;
40 Вызывает Session->FindSessionClient(ClientEndpointId, ClientInfo)
41 Возвращает ClientInfo.ClientInfo
```

<a id="sym-149033"></a>

## UE::ConcertClientSharedSlate::MakeIsLocalClientGetter

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 45 · function

```
ConcertSharedSlate::FIsLocalClient UE::ConcertClientSharedSlate::MakeIsLocalClientGetter(const TSharedRef<IConcertClient> & Client)
```

AST · строки 45–52

```
47 Возвращает ConcertSharedSlate::FIsLocalClient::CreateLambda([WeakClient = Client.ToWeakPtr()](const FGuid& ClientEndpointId) { const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin(); return ClientPin && ClientPin->GetCurrentSession() && ClientPin->GetCurrentSession()->GetSessionClientEndpointId() == ClientEndpointId; })
```

<a id="sym-149034"></a>

## UE::ConcertClientSharedSlate::MakeIsLocalClientGetter::__anoneca4b7d10202

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 48 · function

```
UE::ConcertClientSharedSlate::MakeIsLocalClientGetter::__anoneca4b7d10202(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
49 Объявляет — const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin();
50 Возвращает ClientPin && ClientPin->GetCurrentSession() && ClientPin->GetCurrentSession()->GetSessionClientEndpointId() == ClientEndpointId
```

<a id="sym-149035"></a>

## UE::ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 55 · function

```
ConcertSharedSlate::FGetClientParenthesesContent UE::ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent(const TSharedRef<IConcertClient> & Client)
```

AST · строки 55–65

```
57 Возвращает ConcertSharedSlate::FGetClientParenthesesContent::CreateLambda([WeakClient = Client.ToWeakPtr()](const FGuid& ClientEndpointId) { const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin(); const bool bIsLocalClient = ClientPin && ClientPin->GetCurrentSession() && ClientPin->GetCurrentSession()->GetSessionClientEndpointId() == ClientEndpointId; return bIsLocalClient ? ConcertSharedSlate::ParenthesesClientNameContent::LocalClient : FText::GetEmpty(); })
```

<a id="sym-149036"></a>

## UE::ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent::__anoneca4b7d10302

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 58 · function

```
UE::ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent::__anoneca4b7d10302(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 58–64

```
57 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
59 Объявляет — const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin();
60 Объявляет — const bool bIsLocalClient = ClientPin && ClientPin->GetCurrentSession() && ClientPin->GetCurrentSession()->GetSessionClientEndpointId() == ClientEndpointId;
63 Возвращает bIsLocalClient ? ConcertSharedSlate::ParenthesesClientNameContent::LocalClient : FText::GetEmpty()
```

<a id="sym-149037"></a>

## UE::ConcertClientSharedSlate::MakeLocalClientInfoAttribute

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 67 · function

```
TAttribute<TOptional<FConcertClientInfo>> UE::ConcertClientSharedSlate::MakeLocalClientInfoAttribute(const TSharedRef<IConcertClient> & Client)
```

AST · строки 67–74

```
69 Возвращает TAttribute<TOptional<FConcertClientInfo>>::CreateLambda([WeakClient = Client.ToWeakPtr()]() { const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin(); return ClientPin ? ClientPin->GetClientInfo() : TOptional<FConcertClientInfo>{}; })
```

<a id="sym-149038"></a>

## UE::ConcertClientSharedSlate::MakeLocalClientInfoAttribute::__anoneca4b7d10402

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 70 · function

```
UE::ConcertClientSharedSlate::MakeLocalClientInfoAttribute::__anoneca4b7d10402()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
71 Объявляет — const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin();
72 Возвращает ClientPin ? ClientPin->GetClientInfo() : TOptional<FConcertClientInfo>{}
```

<a id="sym-149039"></a>

## UE::ConcertClientSharedSlate::MakeClientInfoAttribute

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 76 · function

```
TAttribute<TOptional<FConcertClientInfo>> UE::ConcertClientSharedSlate::MakeClientInfoAttribute(const TSharedRef<IConcertClient> & Client,const FGuid & ClientId)
```

AST · строки 76–102

```
78 Возвращает TAttribute<TOptional<FConcertClientInfo>>::CreateLambda([WeakClient = Client.ToWeakPtr(), ClientId]() -> TOptional<FConcertClientInfo> { const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin(); if (!ClientPin) { return {}; } const TSharedPtr<IConcertClientSession> Session = ClientPin->GetCurrentSession(); if (!Session) { return {}; } // FindSessionClient does not work for the local client if (ClientId == Session->GetSessionClientEndpointId()) { return ClientPin->GetClientInfo(); } FConcertSessionClientInfo Info; Session->FindSessionClient(ClientId, Info); return Info.ClientInfo; })
```

<a id="sym-149040"></a>

## UE::ConcertClientSharedSlate::MakeClientInfoAttribute::__anoneca4b7d10502

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/Public/Widgets/Client/ClientInfoHelpers.h, строка 79 · function

```
TOptional<FConcertClientInfo> UE::ConcertClientSharedSlate::MakeClientInfoAttribute::__anoneca4b7d10502()
```

Лямбда AST · строки 79–101

```
78 Захват лямбды — [WeakClient = Client.ToWeakPtr(), ClientId]
80 Объявляет — const TSharedPtr<IConcertClient> ClientPin = WeakClient.Pin();
81 Если (!ClientPin)
83   Возвращает {}
86 Объявляет — const TSharedPtr<IConcertClientSession> Session = ClientPin->GetCurrentSession();
87 Если (!Session)
89   Возвращает {}
93 Если (ClientId == Session->GetSessionClientEndpointId())
95   Возвращает ClientPin->GetClientInfo()
98 Объявляет — FConcertSessionClientInfo Info;
99 Вызывает Session->FindSessionClient(ClientId, Info)
100 Возвращает Info.ClientInfo
```

<a id="sym-149041"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 16 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertFrontendStyle)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-149042"></a>

## FConcertFrontendStyle::InContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 23 · function

```
FString FConcertFrontendStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 23–27

```
25 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ConcertSharedSlate"))->GetContentDir();
26 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-149043"></a>

## FConcertFrontendStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 31 · function

```
FName FConcertFrontendStyle::GetStyleSetName()
```

AST · строки 31–34

```
33 Возвращает FName(TEXT("ConcertFrontendStyle"))
```

<a id="sym-149044"></a>

## FConcertFrontendStyle::Initialize

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 36 · function

```
void FConcertFrontendStyle::Initialize()
```

AST · строки 36–171

```
38 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertFrontendStyle)
40 Если (StyleSet.IsValid())
42   Завершает вызов без значения
45 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
46 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
47 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
50 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
51 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
52 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
53 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
54 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
57 Объявляет — const FLinearColor IconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
58 Объявляет — const FLinearColor ActiveIconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
59 Объявляет — const FLinearColor ArchivedIconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
62 Вызывает StyleSet->Set("Concert.ActiveSession.Color", ActiveIconColorAndOpacity)
63 Вызывает StyleSet->Set("Concert.ArchivedSession.Color", ArchivedIconColorAndOpacity)
66 Вызывает StyleSet->Set("DetailsView.CollapsedCategory", new BOX_BRUSH( "Common/GroupBorder", FMargin(4.0f/16.0f) ) )
67 Вызывает StyleSet->Set("DetailsView.CategoryTop", new BOX_BRUSH( "PropertyView/DetailCategoryTop", FMargin( 4/16.0f, 8.0f/16.0f, 4/16.0f, 4/16.0f ) ) )
68 Вызывает StyleSet->Set("DetailsView.CollapsedCategory_Hovered", new BOX_BRUSH( "Common/GroupBorder", FMargin(4.0f/16.0f), FLinearColor(0.5f,0.5f,0.5f,1.0f) ) )
69 Вызывает StyleSet->Set("DetailsView.CategoryTop_Hovered", new BOX_BRUSH( "PropertyView/DetailCategoryTop", FMargin( 4/16.0f, 8.0f/16.0f, 4/16.0f, 4/16.0f ), FLinearColor(0.5f,0.5f,0.5f,1.0f) ) )
72 Вызывает StyleSet->Set("Concert.Persist", new IMAGE_PLUGIN_BRUSH("Icons/icon_ConcertPersist_16x", Icon16x16))
73 Вызывает StyleSet->Set("Concert.LockBackground", new IMAGE_PLUGIN_BRUSH("Icons/icon_ConcertLockBackground_16x", Icon16x16))
74 Вызывает StyleSet->Set("Concert.MyLock", new IMAGE_PLUGIN_BRUSH("Icons/icon_ConcertMyLock_16x", Icon16x16))
75 Вызывает StyleSet->Set("Concert.OtherLock", new IMAGE_PLUGIN_BRUSH("Icons/icon_ConcertOtherLock_16x", Icon16x16))
76 Вызывает StyleSet->Set("Concert.ModifiedByOther", new IMAGE_PLUGIN_BRUSH("Icons/icon_ConcertModifiedByOther_16x", Icon16x16))
79 Вызывает StyleSet->Set("Concert.MultiUser", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_MultiUser", Icon16x16))
82 Вызывает StyleSet->Set("Concert.OpenBrowser", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUser_32x", Icon16x16))
83 Вызывает StyleSet->Set("Concert.OpenSettings", new IMAGE_PLUGIN_BRUSH("Icons/icon_Settings_32x", Icon16x16, IconColorAndOpacity))
84 Вызывает StyleSet->Set("Concert.LaunchServer", new IMAGE_PLUGIN_BRUSH("Icons/icon_NewServer_32x", Icon16x16, IconColorAndOpacity))
87 Вызывает StyleSet->Set("Concert.ArchiveSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_ArchiveSession_48x", Icon24x24, IconColorAndOpacity))
88 Вызывает StyleSet->Set("Concert.CancelAutoJoin", new IMAGE_PLUGIN_BRUSH("Icons/icon_CancelAutoJoin_48x", Icon24x24, IconColorAndOpacity))
89 Вызывает StyleSet->Set("Concert.CloseServer", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_CloseServer_24", Icon24x24, IconColorAndOpacity))
90 Вызывает StyleSet->Set("Concert.DeleteSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_DeleteSession_48x", Icon24x24, IconColorAndOpacity))
91 Вызывает StyleSet->Set("Concert.JoinDefaultSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_JoinDefaultSession_48x", Icon24x24, IconColorAndOpacity))
92 Вызывает StyleSet->Set("Concert.JoinSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_JoinSelectedSession_48x", Icon24x24, IconColorAndOpacity))
93 Вызывает StyleSet->Set("Concert.LeaveSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_LeaveSession_48x", Icon24x24, IconColorAndOpacity))
94 Вызывает StyleSet->Set("Concert.NewServer", new IMAGE_PLUGIN_BRUSH("Icons/icon_NewServer_48x", Icon24x24, IconColorAndOpacity))
95 Вызывает StyleSet->Set("Concert.NewSession", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_CreateMultiUser_24", Icon24x24, IconColorAndOpacity))
96 Вызывает StyleSet->Set("Concert.PauseSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_PauseSession_48x", Icon24x24, IconColorAndOpacity))
97 Вызывает StyleSet->Set("Concert.RestoreSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_RestoreSession_48x", Icon24x24, IconColorAndOpacity))
98 Вызывает StyleSet->Set("Concert.ResumeSession", new IMAGE_PLUGIN_BRUSH("Icons/icon_ResumeSession_48x", Icon24x24, IconColorAndOpacity))
99 Вызывает StyleSet->Set("Concert.Settings", new IMAGE_PLUGIN_BRUSH("Icons/icon_Settings_48x", Icon24x24, IconColorAndOpacity))
100 Вызывает StyleSet->Set("Concert.NewServer.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_NewServer_32x", Icon16x16, IconColorAndOpacity))
101 Вызывает StyleSet->Set("Concert.NewSession.Small", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_CreateMultiUser_16", Icon16x16, IconColorAndOpacity))
102 Вызывает StyleSet->Set("Concert.ActiveSession.Icon", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_SessionActive_16", Icon16x16, ActiveIconColorAndOpacity))
103 Вызывает StyleSet->Set("Concert.ArchivedSession.Icon", new IMAGE_PLUGIN_BRUSH_SVG("Icons/icon_SessionArchived_16", Icon16x16, ArchivedIconColorAndOpacity))
104 Вызывает StyleSet->Set("Concert.SessionBrowser.FontSize", 11.f)
105 Вызывает StyleSet->Set("Concert.SessionRowPadding", FMargin(0.f, 4.f))
108 Вызывает StyleSet->Set("Concert.JumpToLocation", new IMAGE_PLUGIN_BRUSH("Icons/icon_PresenceLocation_32x", Icon16x16, IconColorAndOpacity))
109 Вызывает StyleSet->Set("Concert.HidePresence", new IMAGE_PLUGIN_BRUSH("Icons/icon_PresenceEyeOff_32x", Icon16x16, IconColorAndOpacity))
110 Вызывает StyleSet->Set("Concert.ShowPresence", new IMAGE_PLUGIN_BRUSH("Icons/icon_PresenceEyeOn_32x", Icon16x16, IconColorAndOpacity))
112 Объявляет — FCheckBoxStyle BaseCheckBoxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
113 Вызывает StyleSet->Set( "Concert.TabButton", BaseCheckBoxStyle .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f, FStyleColors::Primary, 1.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f, FStyleColors::PrimaryHover, 1.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f, FStyleColors::PrimaryHover, 1.0f)) .SetPadding(FMargin(16, 6)) )
121 Вызывает StyleSet->Set("Concert.MuteActivities", new IMAGE_PLUGIN_BRUSH("Icons/icon_PresenceEyeOff_32x", Icon16x16, IconColorAndOpacity))
122 Вызывает StyleSet->Set("Concert.UnmuteActivities", new IMAGE_PLUGIN_BRUSH("Icons/icon_PresenceEyeOn_32x", Icon16x16, IconColorAndOpacity))
125 Вызывает StyleSet->Set("Concert.Sequencer.SyncTimeline", new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncTimeline_48x", Icon48x48, IconColorAndOpacity))
126 Вызывает StyleSet->Set("Concert.Sequencer.SyncTimeline.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncTimeline_48x", Icon24x24, IconColorAndOpacity))
127 Вызывает StyleSet->Set("Concert.Sequencer.SyncSequence", new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncSequence_48x", Icon48x48, IconColorAndOpacity))
128 Вызывает StyleSet->Set("Concert.Sequencer.SyncSequence.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncSequence_48x", Icon24x24, IconColorAndOpacity))
129 Вызывает StyleSet->Set("Concert.Sequencer.SyncUnrelated", new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncUnrelated_48x", Icon48x48, IconColorAndOpacity))
130 Вызывает StyleSet->Set("Concert.Sequencer.SyncUnrelated.Small",new IMAGE_PLUGIN_BRUSH("Icons/icon_SequencerSyncUnrelated_48x", Icon24x24, IconColorAndOpacity))
133 Вызывает StyleSet->Set("Concert.Browse", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuBrowse_40x", Icon40x40))
134 Вызывает StyleSet->Set("Concert.Join", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuJoin_40x", Icon40x40))
135 Вызывает StyleSet->Set("Concert.Leave", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuLeave_40x", Icon40x40))
136 Вызывает StyleSet->Set("Concert.Cancel", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuCancel_40x", Icon40x40))
139 Вызывает StyleSet->Set("Concert.Browse.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuBrowse_40x", Icon20x20))
140 Вызывает StyleSet->Set("Concert.Leave.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuLeave_40x", Icon20x20))
141 Вызывает StyleSet->Set("Concert.Join.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuJoin_40x", Icon20x20))
142 Вызывает StyleSet->Set("Concert.Cancel.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUserMenuCancel_40x", Icon20x20))
145 Вызывает StyleSet->Set("Concert.RecoveryHub", new IMAGE_PLUGIN_BRUSH("Icons/icon_RecoveryHub_16x", Icon16x16))
149 Объявляет — FTextBlockStyle BoldText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
150 Вызывает StyleSet->Set("ActivityText.Bold", FTextBlockStyle(BoldText).SetFont(FStyleFonts::Get().NormalBold))
155 Вызывает StyleSet->Set("Concert.Color.LocalUser", FLinearColor(0.31f, 0.749f, 0.333f))
156 Вызывает StyleSet->Set("Concert.Color.OtherUser", FLinearColor(0.93f, 0.608f, 0.169f))
160 Вызывает StyleSet->Set("Concert.DisconnectedColor", FLinearColor(0.672f, 0.672f, 0.672f))
163 Вызывает StyleSet->Set("Concert.Replication.Tree.RowHeight", 22.f)
164 Вызывает StyleSet->Set("Concert.Replication.Object.LabelSize", 1.5f)
165 Вызывает StyleSet->Set("Concert.Replication.Object.TypeWidth", 1.f)
166 Вызывает StyleSet->Set("Concert.Replication.Object.NumPropertiesSize", 1.f)
167 Вызывает StyleSet->Set("Concert.Replication.Property.LabelSize", 1.35f)
168 Вызывает StyleSet->Set("Concert.Replication.Property.TypeSize", 1.f)
170 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-149045"></a>

## FConcertFrontendStyle::Shutdown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 173 · function

```
void FConcertFrontendStyle::Shutdown()
```

AST · строки 173–181

```
175 Если (StyleSet.IsValid())
177   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
178   Вызывает ensure(StyleSet.IsUnique())
179   Вызывает StyleSet.Reset()
```

<a id="sym-149046"></a>

## FConcertFrontendStyle::Get

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertFrontendStyle.cpp, строка 183 · function

```
TSharedPtr<class ISlateStyle> FConcertFrontendStyle::Get()
```

AST · строки 183–186

```
185 Возвращает StyleSet
```

<a id="sym-149047"></a>

## UE::ConcertSharedSlate::MakeTableContextMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 21 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::MakeTableContextMenu(const TSharedRef<SHeaderRow> & HeaderRow,TMap<FName,bool> ColumnsVisibleByDefault,bool bDefaultVisibility)
```

AST · строки 21–28

```
23 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
24 Вызывает AddDefaultControlEntries(HeaderRow, MenuBuilder, ColumnsVisibleByDefault, bDefaultVisibility)
25 Вызывает MenuBuilder.AddSeparator()
26 Вызывает AddEntriesForShowingHiddenRows(HeaderRow, MenuBuilder)
27 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149048"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 30 · function

```
void UE::ConcertSharedSlate::AddDefaultControlEntries(const TSharedRef<SHeaderRow> & HeaderRow,FMenuBuilder & MenuBuilder,TMap<FName,bool> ColumnsVisibleByDefault,bool bDefaultVisibility)
```

AST · строки 30–99

```
32 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectAll", "Show all"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow)]() { const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin(); if (!ensure(HeaderRowPin)) { return; } for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns()) { HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, true); } }), FCanExecuteAction::CreateLambda([] { return true; })), NAME_None, EUserInterfaceActionType::Button )
54 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideAll", "Hide all"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow)]() { const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin(); if (!ensure(HeaderRowPin)) { return; } for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns()) { HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, false); } }), FCanExecuteAction::CreateLambda([] { return true; })), NAME_None, EUserInterfaceActionType::Button )
76 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RestoreDefaultColumnVisibility", "Restore column visibility"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow), ColumnsVisibleByDefault, bDefaultVisibility] { const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin(); if (!ensure(HeaderRowPin)) { return; } for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns()) { const bool* IsVisible = ColumnsVisibleByDefault.Find(Column.ColumnId); HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, IsVisible ? *IsVisible : bDefaultVisibility); } }), FCanExecuteAction::CreateLambda([] { return true; })), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-149049"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 38 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180102()
```

Лямбда AST · строки 38–49

```
37 Захват лямбды — [WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow)]
39 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin();
40 Если (!ensure(HeaderRowPin))
42   Завершает вызов без значения
45 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns())
47   Вызывает HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, true)
```

<a id="sym-149050"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 50 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180202
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает true
```

<a id="sym-149051"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 60 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180302()
```

Лямбда AST · строки 60–71

```
59 Захват лямбды — [WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow)]
61 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin();
62 Если (!ensure(HeaderRowPin))
64   Завершает вызов без значения
67 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns())
69   Вызывает HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, false)
```

<a id="sym-149052"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 72 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180402
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — []
72 Возвращает true
```

<a id="sym-149053"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 82 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180502
```

Лямбда AST · строки 82–94

```
81 Захват лямбды — [WeakHeaderRow = TWeakPtr<SHeaderRow>(HeaderRow), ColumnsVisibleByDefault, bDefaultVisibility]
83 Объявляет — const TSharedPtr<SHeaderRow> HeaderRowPin = WeakHeaderRow.Pin();
84 Если (!ensure(HeaderRowPin))
86   Завершает вызов без значения
89 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowPin->GetColumns())
91   Объявляет — const bool* IsVisible = ColumnsVisibleByDefault.Find(Column.ColumnId);
92   Вызывает HeaderRowPin->SetShowGeneratedColumn(Column.ColumnId, IsVisible ? *IsVisible : bDefaultVisibility)
```

<a id="sym-149054"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 95 · function

```
UE::ConcertSharedSlate::AddDefaultControlEntries::__anon86acf1180602
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает true
```

<a id="sym-149055"></a>

## UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 101 · function

```
void UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows(const TSharedRef<SHeaderRow> & HeaderRow,FMenuBuilder & MenuBuilder)
```

AST · строки 101–123

```
103 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < HeaderRow->GetColumns().Num(); ++ColumnIndex)
105   Объявляет — const SHeaderRow::FColumn& Column = HeaderRow->GetColumns()[ColumnIndex];
106   Объявляет — TWeakPtr<SHeaderRow> WeakHeaderRow = HeaderRow;
107   Если (!Column.ShouldGenerateWidget.IsSet())
109     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("UnhideColumn", "Show \"{0}\" column"), Column.DefaultText.Get()), FText::Format(LOCTEXT("UnhideColumn_Tooltip", "Show the {0} column."), Column.DefaultText.Get()), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeaderRow, ColumnID = Column.ColumnId, ColumnIndex](){ WeakHeaderRow.Pin()->SetShowGeneratedColumn(ColumnID, !WeakHeaderRow.Pin()->GetColumns()[ColumnIndex].bIsVisible); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([WeakHeaderRow, ColumnIndex] { return WeakHeaderRow.Pin()->GetColumns()[ColumnIndex].bIsVisible; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-149056"></a>

## UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 114 · function

```
UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180702()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [WeakHeaderRow, ColumnID = Column.ColumnId, ColumnIndex]
114 Вызывает WeakHeaderRow.Pin()->SetShowGeneratedColumn(ColumnID, !WeakHeaderRow.Pin()->GetColumns()[ColumnIndex].bIsVisible)
```

<a id="sym-149057"></a>

## UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 115 · function

```
UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180802
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает true
```

<a id="sym-149058"></a>

## UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 116 · function

```
UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows::__anon86acf1180902
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [WeakHeaderRow, ColumnIndex]
116 Возвращает WeakHeaderRow.Pin()->GetColumns()[ColumnIndex].bIsVisible
```

<a id="sym-149059"></a>

## UE::ConcertSharedSlate::SnapshotColumnVisibilityState

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 129 · function

```
FColumnVisibilitySnapshot UE::ConcertSharedSlate::SnapshotColumnVisibilityState(const TSharedRef<SHeaderRow> & HeaderRow)
```

AST · строки 129–147

```
131 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
133 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
134 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
136   Объявляет — TSharedPtr<FJsonObject> ColumnObject = MakeShared<FJsonObject>();
137   Вызывает ColumnObject->SetStringField(JsonField_ColumnId, Column.ColumnId.ToString())
138   Вызывает ColumnObject->SetBoolField(JsonField_IsVisible, Column.bIsVisible)
139   Вызывает Array.Add(MakeShared<FJsonValueObject>(ColumnObject))
141 Вызывает JsonObject->SetArrayField(JsonField_Values, Array)
143 Объявляет — FString Snapshot;
144 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Snapshot);
145 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
146 Возвращает { Snapshot }
```

<a id="sym-149060"></a>

## UE::ConcertSharedSlate::RestoreColumnVisibilityState

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 149 · function

```
void UE::ConcertSharedSlate::RestoreColumnVisibilityState(const TSharedRef<SHeaderRow> & HeaderRow,const FColumnVisibilitySnapshot & Snapshot)
```

AST · строки 149–179

```
151 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
152 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Snapshot.Snapshot);
153 Объявляет — const bool bIsValid = FJsonSerializer::Deserialize(Reader, JsonObject);
155 Если (!bIsValid)
157   Завершает вызов без значения
160 Объявляет — const TArray<TSharedPtr<FJsonValue>> ColumnObjects = JsonObject->GetArrayField(JsonField_Values);
161 Перебор — for (const TSharedPtr<FJsonValue>& ColumnValue : ColumnObjects)
163   Объявляет — TSharedPtr<FJsonObject>* PossibleColumnObject;
164   Если (!ColumnValue->TryGetObject(PossibleColumnObject))
166     Переходит к следующей итерации — continue;
168   Объявляет — const TSharedPtr<FJsonObject>& ColumnObject = *PossibleColumnObject;
170   Объявляет — FString ColumnId;
171   Объявляет — bool bIsVisible;
172   Если (!ColumnObject->TryGetStringField(JsonField_ColumnId, ColumnId) || !ColumnObject->TryGetBoolField(JsonField_IsVisible, bIsVisible))
174     Переходит к следующей итерации — continue;
177   Вызывает HeaderRow->SetShowGeneratedColumn(*ColumnId, bIsVisible)
```

<a id="sym-149061"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::FColumnVisibilityTransaction

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 181 · function

```
UE::ConcertSharedSlate::FColumnVisibilityTransaction::FColumnVisibilityTransaction(TWeakPtr<SHeaderRow> HeaderRow)
```

AST · строки 181–183

```
182 Инициализирует — : HeaderRow(HeaderRow)
183 Пустое тело функции.
```

<a id="sym-149062"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::SetHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 185 · function

```
FColumnVisibilityTransaction & UE::ConcertSharedSlate::FColumnVisibilityTransaction::SetHeaderRow(TWeakPtr<SHeaderRow> InHeaderRow)
```

Границы Ctags · строки 185–189

```
187 Записывает в HeaderRow значение InHeaderRow
188 Возвращает *this
```

<a id="sym-149063"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::SaveVisibilityAndSet

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 191 · function

```
FColumnVisibilityTransaction & UE::ConcertSharedSlate::FColumnVisibilityTransaction::SaveVisibilityAndSet(FName ColumnId,bool bShouldBeVisible)
```

Границы Ctags · строки 191–200

```
193 Если (const TSharedPtr<SHeaderRow> Pinned = HeaderRow.Pin())
195   Вызывает SavedColumnVisibilities.Add(ColumnId, Pinned->IsColumnVisible(ColumnId))
196   Вызывает OverridenColumnVisibilities.Add(ColumnId, bShouldBeVisible)
197   Вызывает Pinned->SetShowGeneratedColumn(ColumnId, bShouldBeVisible)
199 Возвращает *this
```

<a id="sym-149064"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 202 · function

```
void UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities(bool bOnlyResetIfNotOverriden)
```

AST · строки 202–222

```
204 Объявляет — const TSharedPtr<SHeaderRow> Pinned = HeaderRow.Pin();
205 Если (!Pinned)
207   Завершает вызов без значения
210 Объявляет — const bool bSkipUpdate = bOnlyResetIfNotOverriden && Algo::AnyOf(OverridenColumnVisibilities, [this, &Pinned](const TPair<FName, bool>& SavedColumnEntry) { return Pinned->IsColumnVisible(SavedColumnEntry.Key) != SavedColumnEntry.Value; });
215 Если (!bSkipUpdate)
217   Вызывает Algo::ForEach(SavedColumnVisibilities, [this, &Pinned](const TPair<FName, bool>& SavedColumnEntry) { Pinned->SetShowGeneratedColumn(SavedColumnEntry.Key, SavedColumnEntry.Value); })
```

<a id="sym-149065"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities::__anon86acf1180a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 212 · function

```
UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities::__anon86acf1180a02(const TPair<FName, bool>& SavedColumnEntry)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this, &Pinned]
213 Возвращает Pinned->IsColumnVisible(SavedColumnEntry.Key) != SavedColumnEntry.Value
```

<a id="sym-149066"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities::__anon86acf1180b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertHeaderRowUtils.cpp, строка 218 · function

```
UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities::__anon86acf1180b02(const TPair<FName, bool>& SavedColumnEntry)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this, &Pinned]
219 Вызывает Pinned->SetShowGeneratedColumn(SavedColumnEntry.Key, SavedColumnEntry.Value)
```

<a id="sym-149067"></a>

## FConcertSharedSlateModule::FConcertSharedSlateModule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertSharedSlateModule.cpp, строка 8 · prototype

```
FConcertSharedSlateModule::FConcertSharedSlateModule()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-149068"></a>

## FConcertSharedSlateModule::~FConcertSharedSlateModule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertSharedSlateModule.cpp, строка 9 · function

```
FConcertSharedSlateModule::~FConcertSharedSlateModule()
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-149069"></a>

## FConcertSharedSlateModule::StartupModule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertSharedSlateModule.cpp, строка 11 · function

```
void FConcertSharedSlateModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-149070"></a>

## FConcertSharedSlateModule::ShutdownModule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertSharedSlateModule.cpp, строка 15 · function

```
void FConcertSharedSlateModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-149071"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/ConcertSharedSlateModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FConcertSharedSlateModule,ConcertSharedSlate)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-149072"></a>

## UE::ConcertSharedSlate::FCategoryData::FCategoryData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 18 · function

```
UE::ConcertSharedSlate::FCategoryData::FCategoryData(TArray<TSoftObjectPtr<>> InContextObjects)
```

AST · строки 18–18

```
18 Инициализирует — : ContextObjects(MoveTemp(InContextObjects))
18 Пустое тело функции.
```

<a id="sym-149073"></a>

## UE::ConcertSharedSlate::FCategoryData::GetContextObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 20 · function

```
const TArray<TSoftObjectPtr<>> & UE::ConcertSharedSlate::FCategoryData::GetContextObjects() const
```

Границы Ctags · строки 20–20

```
20 Возвращает ContextObjects
```

<a id="sym-149074"></a>

## UE::ConcertSharedSlate::FPropertyNodeData::FPropertyNodeData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 33 · function

```
UE::ConcertSharedSlate::FPropertyNodeData::FPropertyNodeData(FPropertyData PropertyData)
```

AST · строки 33–35

```
34 Инициализирует — : PropertyData(MoveTemp(PropertyData))
35 Пустое тело функции.
```

<a id="sym-149075"></a>

## UE::ConcertSharedSlate::FPropertyNodeData::FPropertyNodeData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 36 · function

```
UE::ConcertSharedSlate::FPropertyNodeData::FPropertyNodeData(FCategoryData CategoryData)
```

AST · строки 36–38

```
37 Инициализирует — : CategoryData(MoveTemp(CategoryData))
38 Пустое тело функции.
```

<a id="sym-149076"></a>

## UE::ConcertSharedSlate::FPropertyNodeData::IsCategoryNode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 40 · function

```
bool UE::ConcertSharedSlate::FPropertyNodeData::IsCategoryNode() const
```

AST · строки 40–40

```
40 Возвращает CategoryData.IsSet() && ensure(!PropertyData)
```

<a id="sym-149077"></a>

## UE::ConcertSharedSlate::FPropertyNodeData::GetPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 42 · function

```
const TOptional<FPropertyData> & UE::ConcertSharedSlate::FPropertyNodeData::GetPropertyData() const
```

Границы Ctags · строки 42–42

```
42 Возвращает PropertyData
```

<a id="sym-149078"></a>

## UE::ConcertSharedSlate::FPropertyNodeData::GetCategoryData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Data/PropertyNodeData.h, строка 43 · function

```
const TOptional<FCategoryData> & UE::ConcertSharedSlate::FPropertyNodeData::GetCategoryData() const
```

Границы Ctags · строки 43–43

```
43 Возвращает CategoryData
```

<a id="sym-149079"></a>

## UE::ConcertSharedSlate::Private::AddParentProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 20 · function

```
bool UE::ConcertSharedSlate::Private::AddParentProperties(const UStruct & Class,const FConcertPropertyChain & PropertyToAdd,TSet<FConcertPropertyChain> & ReplicatedProperties)
```

AST · строки 20–34

```
22 Объявляет — bool bAddedAtLeastOne = false;
23 Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(Class, [&bAddedAtLeastOne, &ReplicatedProperties, &PropertyToAdd](FConcertPropertyChain&& Property) { if (Property.IsParentOf(PropertyToAdd)) { bool bWasAlreadyInSet = false; ReplicatedProperties.Add(Property, &bWasAlreadyInSet); bAddedAtLeastOne |= !bWasAlreadyInSet; } return EBreakBehavior::Continue; })
33 Возвращает bAddedAtLeastOne
```

<a id="sym-149080"></a>

## UE::ConcertSharedSlate::Private::AddParentProperties::__anon176361eb0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 24 · function

```
UE::ConcertSharedSlate::Private::AddParentProperties::__anon176361eb0102(FConcertPropertyChain&& Property)
```

Лямбда AST · строки 24–32

```
23 Захват лямбды — [&bAddedAtLeastOne, &ReplicatedProperties, &PropertyToAdd]
25 Если (Property.IsParentOf(PropertyToAdd))
27   Объявляет — bool bWasAlreadyInSet = false;
28   Вызывает ReplicatedProperties.Add(Property, &bWasAlreadyInSet)
29   Обновляет bAddedAtLeastOne операцией |= с !bWasAlreadyInSet
31 Возвращает EBreakBehavior::Continue
```

<a id="sym-149081"></a>

## UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 37 · function

```
int32 UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren(const FConcertPropertyChain & RemovedProperty,FConcertPropertySelection & Selection)
```

AST · строки 37–67

```
39 Объявляет — const auto HasNoChildren = [&Selection](const FConcertPropertyChain& CheckedProperty) { const bool bHasNoChildren = Algo::AllOf(Selection.ReplicatedProperties, [&CheckedProperty](const FConcertPropertyChain& SelectedProperty) { return !SelectedProperty.IsChildOf(CheckedProperty) || CheckedProperty == SelectedProperty; }); return bHasNoChildren; };
48 Объявляет — int32 NumRemoved = 0;
49 Объявляет — bool bFollowChain = true;
50 Объявляет — FConcertPropertyChain ParentProperty = RemovedProperty;
51 Цикл с условием — while (!ParentProperty.IsEmpty() && bFollowChain)
53   Записывает в ParentProperty значение ParentProperty.GetParent()
55   Объявляет — const bool bHasNoChildren = HasNoChildren(ParentProperty);
56   Если (bHasNoChildren)
58     Операция — ++NumRemoved
59     Вызывает Selection.ReplicatedProperties.Remove(ParentProperty)
63   Записывает в bFollowChain значение bHasNoChildren
66 Возвращает NumRemoved
```

<a id="sym-149082"></a>

## UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren::__anon176361eb0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 40 · function

```
UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren::__anon176361eb0202(const FConcertPropertyChain& CheckedProperty)
```

Лямбда AST · строки 40–46

```
39 Захват лямбды — [&Selection]
41 Объявляет — const bool bHasNoChildren = Algo::AllOf(Selection.ReplicatedProperties, [&CheckedProperty](const FConcertPropertyChain& SelectedProperty) { return !SelectedProperty.IsChildOf(CheckedProperty) || CheckedProperty == SelectedProperty; });
45 Возвращает bHasNoChildren
```

<a id="sym-149083"></a>

## UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren::__anon176361eb0202::__anon176361eb0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 42 · function

```
UE::ConcertSharedSlate::Private::RemoveParentPropertiesWithoutChildren::__anon176361eb0202::__anon176361eb0302(const FConcertPropertyChain& SelectedProperty)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&CheckedProperty]
43 Возвращает !SelectedProperty.IsChildOf(CheckedProperty) || CheckedProperty == SelectedProperty
```

<a id="sym-149084"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::FGenericReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 70 · function

```
UE::ConcertSharedSlate::FGenericReplicationStreamModel::FGenericReplicationStreamModel(TAttribute<FConcertObjectReplicationMap * > InReplicationMapAttribute,TSharedPtr<IStreamExtender> InExtender)
```

AST · строки 70–76

```
74 Инициализирует — : ReplicationMapAttribute(MoveTemp(InReplicationMapAttribute)) , Extender(MoveTemp(InExtender))
76 Пустое тело функции.
```

<a id="sym-149085"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 78 · function

```
FSoftClassPath UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

AST · строки 78–81

```
80 Возвращает SharedStreamGetters::GetObjectClass(ReplicationMapAttribute.Get(), Object)
```

<a id="sym-149086"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 83 · function

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

AST · строки 83–86

```
85 Возвращает SharedStreamGetters::ContainsObjects(ReplicationMapAttribute.Get(), Objects)
```

<a id="sym-149087"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 88 · function

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

AST · строки 88–91

```
90 Возвращает SharedStreamGetters::ContainsProperties(ReplicationMapAttribute.Get(), Object, Properties)
```

<a id="sym-149088"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 93 · function

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

AST · строки 93–96

```
95 Возвращает SharedStreamGetters::ForEachReplicatedObject(ReplicationMapAttribute.Get(), Delegate)
```

<a id="sym-149089"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 98 · function

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate) const
```

AST · строки 98–101

```
100 Возвращает SharedStreamGetters::ForEachProperty(ReplicationMapAttribute.Get(), Object, Delegate)
```

<a id="sym-149090"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 103 · function

```
uint32 UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

AST · строки 103–106

```
105 Возвращает SharedStreamGetters::GetNumProperties(ReplicationMapAttribute.Get(), Object)
```

<a id="sym-149091"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 108 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

AST · строки 108–134

```
110 Объявляет — FConcertObjectReplicationMap* ReplicationMap = ReplicationMapAttribute.Get();
111 Если (!ensure(ReplicationMap) || Objects.IsEmpty())
113   Завершает вызов без значения
116 Объявляет — TArray<UObject*> AddedObjects;
117 Перебор — for (UObject* Object : Objects)
119   Объявляет — const FSoftObjectPath ObjectPath = Object;
120   Если (ensureAlways(Object) && !ReplicationMap->ReplicatedObjects.Contains(ObjectPath))
122     Объявляет — FConcertReplicatedObjectInfo& ObjectInfo = ReplicationMap->ReplicatedObjects.Add(ObjectPath);
123     Записывает в ObjectInfo.ClassPath значение Object->GetClass()
124     Вызывает AddedObjects.AddUnique(Object)
126     Вызывает ExtendObjects(*ReplicationMap, *Object, AddedObjects)
130 Если (!AddedObjects.IsEmpty())
132   Вызывает OnObjectsChangedDelegate.Broadcast(AddedObjects, {}, EReplicatedObjectChangeReason::ChangedDirectly)
```

<a id="sym-149092"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 136 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

AST · строки 136–171

```
138 Объявляет — FConcertObjectReplicationMap* ReplicationMap = ReplicationMapAttribute.Get();
139 Если (!ensure(ReplicationMap) || Objects.IsEmpty())
141   Завершает вызов без значения
144 Объявляет — TSet<FSoftObjectPath> ObjectsNotRemoved;
145 Перебор — for (const FSoftObjectPath& Object : Objects)
147   Объявляет — const bool bRemoved = ReplicationMap->ReplicatedObjects.Remove(Object) != 0;
148   Если (!bRemoved)
150     Вызывает ObjectsNotRemoved.Add(Object)
154 Если (LIKELY(ObjectsNotRemoved.IsEmpty()))
156   Вызывает OnObjectsChangedDelegate.Broadcast({}, Objects, EReplicatedObjectChangeReason::ChangedDirectly)
158 Иначе
158   Если (ObjectsNotRemoved.Num() < Objects.Num())
161     Объявляет — TArray<FSoftObjectPath> Removed;
162     Перебор — for (const FSoftObjectPath& Object : Objects)
164       Если (!ObjectsNotRemoved.Contains(Object))
166         Вызывает Removed.Add(Object)
169     Вызывает OnObjectsChangedDelegate.Broadcast({}, Removed, EReplicatedObjectChangeReason::ChangedDirectly)
```

<a id="sym-149093"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 173 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 173–212

```
175 Объявляет — FConcertObjectReplicationMap* ReplicationMap = ReplicationMapAttribute.Get();
176 Если (!ensure(ReplicationMap))
178   Завершает вызов без значения
181 Объявляет — FConcertReplicatedObjectInfo* AssignedProperties = ReplicationMap->ReplicatedObjects.Find(Object);
182 Если (!AssignedProperties)
184   Завершает вызов без значения
187 Объявляет — UClass* Class = AssignedProperties->ClassPath.TryLoadClass<UObject>();
188 Если (!Class)
190   Вызывает UE_LOGF(LogConcert, Warning, "FGenericReplicationStreamModel::AddProperties: Failed to resolve class %ls", *AssignedProperties->ClassPath.ToString())
191   Завершает вызов без значения
194 Объявляет — bool bAddedAtLeastOne = false;
195 Объявляет — TSet<FConcertPropertyChain>& ReplicatedProperties = AssignedProperties->PropertySelection.ReplicatedProperties;
196 Вызывает ReplicatedProperties.Reserve(ReplicatedProperties.Num() + Properties.Num())
197 Перебор — for (const FConcertPropertyChain& AddedProperty : Properties)
199   Объявляет — bool bWasAlreadyInSet = false;
200   Вызывает ReplicatedProperties.Add(AddedProperty, &bWasAlreadyInSet)
202   Обновляет bAddedAtLeastOne операцией |= с !bWasAlreadyInSet
205   Обновляет bAddedAtLeastOne операцией |= с Private::AddParentProperties(*Class, AddedProperty, ReplicatedProperties)
208 Если (bAddedAtLeastOne)
210   Вызывает OnPropertiesChangedDelegate.Broadcast()
```

<a id="sym-149094"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 214 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 214–261

```
216 Объявляет — FConcertObjectReplicationMap* ReplicationMap = ReplicationMapAttribute.Get();
217 Если (!ensure(ReplicationMap))
219   Завершает вызов без значения
222 Объявляет — FConcertReplicatedObjectInfo* AssignedProperties = ReplicationMap->ReplicatedObjects.Find(Object);
223 Если (!AssignedProperties)
225   Завершает вызов без значения
228 Объявляет — bool bLoggedWarning = false;
229 Объявляет — UClass* Class = AssignedProperties->ClassPath.TryLoadClass<UObject>();
230 Объявляет — int32 NumRemoved = 0;
231 Перебор — for (const FConcertPropertyChain& RemovedProperty : Properties)
233   Обновляет NumRemoved операцией += с AssignedProperties->PropertySelection.ReplicatedProperties.Remove(RemovedProperty)
236   Если (!Class)
238     Вызывает UE_CLOGF(!bLoggedWarning, LogConcert, Warning, "FGenericReplicationStreamModel::RemoveProperties: Failed to resolve class %ls", *AssignedProperties->ClassPath.ToString())
239     Записывает в bLoggedWarning значение true
240     Переходит к следующей итерации — continue;
245   Вызывает ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(*Class, [&NumRemoved, &AssignedProperties, &RemovedProperty](FConcertPropertyChain&& Property) { if (Property.IsChildOf(RemovedProperty)) { NumRemoved += AssignedProperties->PropertySelection.ReplicatedProperties.Remove(Property); } return EBreakBehavior::Continue; })
254   Обновляет NumRemoved операцией += с Private::RemoveParentPropertiesWithoutChildren(RemovedProperty, AssignedProperties->PropertySelection)
257 Если (NumRemoved > 0)
259   Вызывает OnPropertiesChangedDelegate.Broadcast()
```

<a id="sym-149095"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties::__anon176361eb0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 246 · function

```
UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties::__anon176361eb0402(FConcertPropertyChain&& Property)
```

Лямбда AST · строки 246–252

```
245 Захват лямбды — [&NumRemoved, &AssignedProperties, &RemovedProperty]
247 Если (Property.IsChildOf(RemovedProperty))
249   Обновляет NumRemoved операцией += с AssignedProperties->PropertySelection.ReplicatedProperties.Remove(Property)
251 Возвращает EBreakBehavior::Continue
```

<a id="sym-149096"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 263 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects(FConcertObjectReplicationMap & ReplicationMap,UObject & AddedObject,TArray<UObject * > & ObjectsAddedSoFar)
```

AST · строки 263–330

```
265 Если (!Extender)
267   Завершает вызов без значения
270 Операция — class FExtensionContext : public IStreamExtensionContext { public: TQueue<UObject*> ObjectsToProcess; FConcertObjectReplicationMap& ReplicationMap; TArray<UObject*>& ObjectsAddedSoFar; explicit FExtensionContext(FConcertObjectReplicationMap& ReplicationMap, TArray<UObject*>& ObjectsAddedSoFar) : ReplicationMap(ReplicationMap) , ObjectsAddedSoFar(ObjectsAddedSoFar) {} virtual void AddPropertyTo(UObject& Object, FConcertPropertyChain PropertyChain) override { UClass* ObjectClass = Object.GetClass(); if (!ensure(ObjectClass)) { return; } AddAdditionalObject(Object); FConcertReplicatedObjectInfo& ObjectInfo = ReplicationMap.ReplicatedObjects[&Object]; constexpr bool bLog = false; const FProperty* ResolvedProperty = PropertyChain.ResolveProperty(*ObjectClass, bLog); if (!ResolvedProperty || !ConcertSyncCore::PropertyChain::IsReplicatableProperty(*ResolvedProperty)) { UE_LOGF(LogConcert, Warning, "Property \"%ls\" is not a valid property to assign to object \"%ls\".", *PropertyChain.ToString(), *Object.GetPathName()); return; } if (!ObjectInfo.PropertySelection.ReplicatedProperties.Contains(PropertyChain)) { TSet<FConcertPropertyChain>& Properties = ObjectInfo.PropertySelection.ReplicatedProperties; Private::AddParentProperties(*ObjectClass, PropertyChain, Properties); Properties.Emplace(MoveTemp(PropertyChain)); } } virtual void AddAdditionalObject(UObject& Object) override { if (!ObjectsAddedSoFar.Contains(&Object)) { ObjectsAddedSoFar.AddUnique(&Object); ReplicationMap.ReplicatedObjects.FindOrAdd(&Object) .ClassPath = Object.GetClass(); ObjectsToProcess.Enqueue(&Object); } } }
322 Объявляет — FExtensionContext Context(ReplicationMap, ObjectsAddedSoFar);
323 Вызывает Context.ObjectsToProcess.Enqueue(&AddedObject)
325 Объявляет — UObject* CurrentObject;
326 Цикл с условием — while (Context.ObjectsToProcess.Dequeue(CurrentObject))
328   Вызывает Extender->ExtendStream(*CurrentObject, Context)
```

<a id="sym-149097"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::FExtensionContext

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 278 · function

```
UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::FExtensionContext(FConcertObjectReplicationMap & ReplicationMap,TArray<UObject * > & ObjectsAddedSoFar)
```

AST · строки 278–281

```
279 Инициализирует — : ReplicationMap(ReplicationMap) , ObjectsAddedSoFar(ObjectsAddedSoFar)
281 Пустое тело функции.
```

<a id="sym-149098"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::AddPropertyTo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 283 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::AddPropertyTo(UObject & Object,FConcertPropertyChain PropertyChain)
```

AST · строки 283–308

```
285 Объявляет — UClass* ObjectClass = Object.GetClass();
286 Если (!ensure(ObjectClass))
288   Завершает вызов без значения
291 Вызывает AddAdditionalObject(Object)
292 Объявляет — FConcertReplicatedObjectInfo& ObjectInfo = ReplicationMap.ReplicatedObjects[&Object];
294 Объявляет — constexpr bool bLog = false;
295 Объявляет — const FProperty* ResolvedProperty = PropertyChain.ResolveProperty(*ObjectClass, bLog);
296 Если (!ResolvedProperty || !ConcertSyncCore::PropertyChain::IsReplicatableProperty(*ResolvedProperty))
298   Вызывает UE_LOGF(LogConcert, Warning, "Property \"%ls\" is not a valid property to assign to object \"%ls\".", *PropertyChain.ToString(), *Object.GetPathName())
299   Завершает вызов без значения
302 Если (!ObjectInfo.PropertySelection.ReplicatedProperties.Contains(PropertyChain))
304   Объявляет — TSet<FConcertPropertyChain>& Properties = ObjectInfo.PropertySelection.ReplicatedProperties;
305   Вызывает Private::AddParentProperties(*ObjectClass, PropertyChain, Properties)
306   Вызывает Properties.Emplace(MoveTemp(PropertyChain))
```

<a id="sym-149099"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::AddAdditionalObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.cpp, строка 310 · function

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects::FExtensionContext::AddAdditionalObject(UObject & Object)
```

AST · строки 310–319

```
312 Если (!ObjectsAddedSoFar.Contains(&Object))
314   Вызывает ObjectsAddedSoFar.AddUnique(&Object)
315   Записывает в ReplicationMap.ReplicatedObjects.FindOrAdd(&Object) .ClassPath значение Object.GetClass()
317   Вызывает ObjectsToProcess.Enqueue(&Object)
```

<a id="sym-149100"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::FGenericReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 22 · prototype

```
UE::ConcertSharedSlate::FGenericReplicationStreamModel::FGenericReplicationStreamModel(TAttribute<FConcertObjectReplicationMap * > InReplicationMapAttribute,TSharedPtr<IStreamExtender> InExtender=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149084)

<a id="sym-149101"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 28 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149085)

Комментарий исходника

```
~ Begin IReplicationStreamModel Interface
```

<a id="sym-149102"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 29 · prototype

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149086)

<a id="sym-149103"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 30 · prototype

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149087)

<a id="sym-149104"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 31 · prototype

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149088)

<a id="sym-149105"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 32 · prototype

```
bool UE::ConcertSharedSlate::FGenericReplicationStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149089)

<a id="sym-149106"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 33 · prototype

```
uint32 UE::ConcertSharedSlate::FGenericReplicationStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149090)

<a id="sym-149107"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 37 · prototype

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149091)

Комментарий исходника

```
~ Begin IEditableReplicationStreamModel Interface
```

<a id="sym-149108"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 38 · prototype

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149092)

<a id="sym-149109"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 39 · prototype

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::AddProperties(const FSoftObjectPath &,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0150.md#sym-149093)

<a id="sym-149110"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 40 · prototype

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::RemoveProperties(const FSoftObjectPath &,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0150.md#sym-149094)

<a id="sym-149111"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 41 · function

```
FOnObjectsChanged & UE::ConcertSharedSlate::FGenericReplicationStreamModel::OnObjectsChanged()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnObjectsChangedDelegate
```

<a id="sym-149112"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 42 · function

```
FOnPropertiesChanged & UE::ConcertSharedSlate::FGenericReplicationStreamModel::OnPropertiesChanged()
```

Границы Ctags · строки 42–42

```
42 Возвращает OnPropertiesChangedDelegate
```

<a id="sym-149113"></a>

## UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/GenericReplicationStreamModel.h, строка 57 · prototype

```
void UE::ConcertSharedSlate::FGenericReplicationStreamModel::ExtendObjects(FConcertObjectReplicationMap & ReplicationMap,UObject & AddedObject,TArray<UObject * > & ObjectsAddedSoFar)
```

[Разбор связанной реализации](symbols-0150.md#sym-149096)

Комментарий исходника

```
Applies Extender to AddedObject whilst adding any additionally added UObjects to ObjectsAddedSoFar and avoiding adding objects already added to ObjectsAddedSoFar.
```

<a id="sym-149114"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Object/IObjectHierarchyModel.cpp, строка 9 · function

```
void UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive(const TSoftObjectPtr<> & Root,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Parent,const TSoftObjectPtr<> & ChildObject,EChildRelationship Relationship)> Callback,EChildRelationshipFlags InclusionFlags) const
```

AST · строки 9–45

```
15 Операция — struct FHelper { static EBreakBehavior Visit( const IObjectHierarchyModel& Model, const TSoftObjectPtr<>& Parent, const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship, TFunctionRef<EBreakBehavior(const TSoftObjectPtr<>&, const TSoftObjectPtr<>&, EChildRelationship)> Callback, EChildRelationshipFlags InclusionFlags ) { if (Callback(Parent, ChildObject, Relationship) == EBreakBehavior::Break) { return EBreakBehavior::Break; } EBreakBehavior Result = EBreakBehavior::Continue; Model.ForEachDirectChild(ChildObject, [&Model, &ChildObject, &Callback, &InclusionFlags, &Result](const TSoftObjectPtr<>& ChildOfChild, EChildRelationship Relationship) { Result = Visit(Model, ChildObject, ChildOfChild, Relationship, Callback, InclusionFlags); return Result; }, InclusionFlags); return Result; } }
41 Вызывает ForEachDirectChild(Root, [this, &Root, &Callback, &InclusionFlags](const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship) { return FHelper::Visit(*this, Root, ChildObject, Relationship, Callback, InclusionFlags); }, InclusionFlags)
```

<a id="sym-149115"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::FHelper::Visit

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Object/IObjectHierarchyModel.cpp, строка 17 · function

```
EBreakBehavior UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::FHelper::Visit(const IObjectHierarchyModel & Model,const TSoftObjectPtr<> & Parent,const TSoftObjectPtr<> & ChildObject,EChildRelationship Relationship,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> &,const TSoftObjectPtr<> &,EChildRelationship)> Callback,EChildRelationshipFlags InclusionFlags)
```

AST · строки 17–38

```
26 Если (Callback(Parent, ChildObject, Relationship) == EBreakBehavior::Break)
28   Возвращает EBreakBehavior::Break
31 Объявляет — EBreakBehavior Result = EBreakBehavior::Continue;
32 Вызывает Model.ForEachDirectChild(ChildObject, [&Model, &ChildObject, &Callback, &InclusionFlags, &Result](const TSoftObjectPtr<>& ChildOfChild, EChildRelationship Relationship) { Result = Visit(Model, ChildObject, ChildOfChild, Relationship, Callback, InclusionFlags); return Result; }, InclusionFlags)
37 Возвращает Result
```

<a id="sym-149116"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::FHelper::Visit::__anon7079e22d0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Object/IObjectHierarchyModel.cpp, строка 33 · function

```
UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::FHelper::Visit::__anon7079e22d0102(const TSoftObjectPtr<>& ChildOfChild, EChildRelationship Relationship)
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [&Model, &ChildObject, &Callback, &InclusionFlags, &Result]
34 Записывает в Result значение Visit(Model, ChildObject, ChildOfChild, Relationship, Callback, InclusionFlags)
35 Возвращает Result
```

<a id="sym-149117"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::__anon7079e22d0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/Object/IObjectHierarchyModel.cpp, строка 42 · function

```
UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive::__anon7079e22d0202(const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this, &Root, &Callback, &InclusionFlags]
43 Возвращает FHelper::Visit(*this, Root, ChildObject, Relationship, Callback, InclusionFlags)
```

<a id="sym-149118"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::FReadableReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 9 · function

```
UE::ConcertSharedSlate::FReadableReplicationStreamModel::FReadableReplicationStreamModel(TAttribute<const FConcertObjectReplicationMap * > InReplicationMapAttribute)
```

AST · строки 9–13

```
10 Инициализирует — : ReplicationMapAttribute(MoveTemp(InReplicationMapAttribute))
12 Вызывает check(ReplicationMapAttribute.IsBound())
```

<a id="sym-149119"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 15 · function

```
FSoftClassPath UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

AST · строки 15–18

```
17 Возвращает SharedStreamGetters::GetObjectClass(ReplicationMapAttribute.Get(), Object)
```

<a id="sym-149120"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 20 · function

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

AST · строки 20–23

```
22 Возвращает SharedStreamGetters::ContainsObjects(ReplicationMapAttribute.Get(), Objects)
```

<a id="sym-149121"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 25 · function

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

AST · строки 25–28

```
27 Возвращает SharedStreamGetters::ContainsProperties(ReplicationMapAttribute.Get(), Object, Properties)
```

<a id="sym-149122"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 30 · function

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

AST · строки 30–33

```
32 Возвращает SharedStreamGetters::ForEachReplicatedObject(ReplicationMapAttribute.Get(), Delegate)
```

<a id="sym-149123"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 35 · function

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate) const
```

AST · строки 35–38

```
37 Возвращает SharedStreamGetters::ForEachProperty(ReplicationMapAttribute.Get(), Object, Delegate)
```

<a id="sym-149124"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.cpp, строка 40 · function

```
uint32 UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

AST · строки 40–43

```
42 Возвращает SharedStreamGetters::GetNumProperties(ReplicationMapAttribute.Get(), Object)
```

<a id="sym-149125"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::FReadableReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 22 · prototype

```
UE::ConcertSharedSlate::FReadableReplicationStreamModel::FReadableReplicationStreamModel(TAttribute<const FConcertObjectReplicationMap * > InReplicationMapAttribute)
```

[Разбор связанной реализации](symbols-0150.md#sym-149118)

<a id="sym-149126"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 25 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149119)

Комментарий исходника

```
~ Begin IReplicationStreamModel Interface
```

<a id="sym-149127"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 26 · prototype

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149120)

<a id="sym-149128"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 27 · prototype

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149121)

<a id="sym-149129"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 28 · prototype

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149122)

<a id="sym-149130"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 29 · prototype

```
bool UE::ConcertSharedSlate::FReadableReplicationStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149123)

<a id="sym-149131"></a>

## UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/ReadableReplicationStreamModel.h, строка 30 · prototype

```
uint32 UE::ConcertSharedSlate::FReadableReplicationStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149124)

<a id="sym-149132"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 11 · function

```
FSoftClassPath UE::ConcertSharedSlate::SharedStreamGetters::GetObjectClass(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object)
```

AST · строки 11–22

```
13 Если (!ensure(ReplicationMap))
15   Возвращает {}
18 Объявляет — const FConcertReplicatedObjectInfo* AssignedProperties = ReplicationMap->ReplicatedObjects.Find(Object);
19 Возвращает AssignedProperties ? AssignedProperties->ClassPath : FSoftClassPath{}
```

<a id="sym-149133"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 24 · function

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects(const FConcertObjectReplicationMap * ReplicationMap,const TSet<FSoftObjectPath> & Objects)
```

AST · строки 24–28

```
26 Возвращает ensure(ReplicationMap) && Algo::AllOf(Objects, [ReplicationMap](const FSoftObjectPath& ObjectPath){ return ReplicationMap->ReplicatedObjects.Contains(ObjectPath); })
```

<a id="sym-149134"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects::__anon9b117c830102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 27 · function

```
UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects::__anon9b117c830102(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [ReplicationMap]
27 Возвращает ReplicationMap->ReplicatedObjects.Contains(ObjectPath)
```

<a id="sym-149135"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 30 · function

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties)
```

AST · строки 30–40

```
32 Если (!ensure(ReplicationMap))
34   Возвращает false
37 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = ReplicationMap->ReplicatedObjects.Find(Object);
38 Возвращает ObjectInfo && Algo::AllOf(Properties, [ObjectInfo](const FConcertPropertyChain& Property){ return ObjectInfo->PropertySelection.ReplicatedProperties.Contains(Property); })
```

<a id="sym-149136"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties::__anon9b117c830202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 39 · function

```
UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties::__anon9b117c830202(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [ObjectInfo]
39 Возвращает ObjectInfo->PropertySelection.ReplicatedProperties.Contains(Property)
```

<a id="sym-149137"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 42 · function

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ForEachReplicatedObject(const FConcertObjectReplicationMap * ReplicationMap,TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate)
```

AST · строки 42–58

```
44 Если (!ensure(ReplicationMap))
46   Возвращает false
49 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ObjectMap: ReplicationMap->ReplicatedObjects)
51   Если (Delegate(ObjectMap.Key) == EBreakBehavior::Break)
53     Возвращает true
57 Возвращает !ReplicationMap->ReplicatedObjects.IsEmpty()
```

<a id="sym-149138"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 60 · function

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ForEachProperty(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate)
```

AST · строки 60–81

```
62 Если (!ensure(ReplicationMap))
64   Возвращает false
67 Объявляет — const FConcertReplicatedObjectInfo* AssignedProperties = ReplicationMap->ReplicatedObjects.Find(Object);
68 Если (!AssignedProperties)
70   Возвращает false
73 Перебор — for (const FConcertPropertyChain& ReplicatedPropertyInfo : AssignedProperties->PropertySelection.ReplicatedProperties)
75   Если (Delegate(ReplicatedPropertyInfo) == EBreakBehavior::Break)
77     Возвращает true
80 Возвращает !AssignedProperties->PropertySelection.ReplicatedProperties.IsEmpty()
```

<a id="sym-149139"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.cpp, строка 83 · function

```
uint32 UE::ConcertSharedSlate::SharedStreamGetters::GetNumProperties(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object)
```

AST · строки 83–92

```
85 Если (!ensure(ReplicationMap))
87   Возвращает 0
90 Объявляет — const FConcertReplicatedObjectInfo* AssignedProperties = ReplicationMap->ReplicatedObjects.Find(Object);
91 Возвращает AssignedProperties ? AssignedProperties->PropertySelection.ReplicatedProperties.Num() : 0
```

<a id="sym-149140"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 20 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::SharedStreamGetters::GetObjectClass(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0150.md#sym-149132)

Комментарий исходника

```
@return Gets the object class from ReplicationMap for Object.
```

<a id="sym-149141"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 22 · prototype

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ContainsObjects(const FConcertObjectReplicationMap * ReplicationMap,const TSet<FSoftObjectPath> & Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149133)

Комментарий исходника

```
@return Whether all the objects are contained in ReplicationMap.
```

<a id="sym-149142"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 24 · prototype

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ContainsProperties(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties)
```

[Разбор связанной реализации](symbols-0150.md#sym-149135)

Комментарий исходника

```
@return Whether Object has the given properties assigned.
```

<a id="sym-149143"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 26 · prototype

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ForEachReplicatedObject(const FConcertObjectReplicationMap * ReplicationMap,TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate)
```

[Разбор связанной реализации](symbols-0150.md#sym-149137)

Комментарий исходника

```
@return Whether Delegate was invokes at least once.
```

<a id="sym-149144"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 28 · prototype

```
bool UE::ConcertSharedSlate::SharedStreamGetters::ForEachProperty(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Parent)> Delegate)
```

[Разбор связанной реализации](symbols-0150.md#sym-149138)

Комментарий исходника

```
@return Whether Delegate was invokes at least once.
```

<a id="sym-149145"></a>

## UE::ConcertSharedSlate::SharedStreamGetters::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Model/SharedReplicationStreamModelGetters.h, строка 30 · prototype

```
uint32 UE::ConcertSharedSlate::SharedStreamGetters::GetNumProperties(const FConcertObjectReplicationMap * ReplicationMap,const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0150.md#sym-149139)

Комментарий исходника

```
@return Number of properties assigned to Object
```

<a id="sym-149146"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 27 · function

```
FText UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText(const TSoftObjectPtr<> & Object,IObjectNameModel * Model)
```

AST · строки 27–41

```
29 Если (Model)
31   Возвращает Model->GetObjectDisplayName(Object)
35 Если (const UObject* LoadedObject = Object.Get())
37   Возвращает FText::FromString(GetObjectDisplayString(*LoadedObject))
40 Возвращает ExtractObjectDisplayTextFromPath(Object.GetUniqueID())
```

<a id="sym-149147"></a>

## UE::ConcertSharedSlate::DisplayUtils::ExtractObjectDisplayTextFromPath

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 43 · function

```
FText UE::ConcertSharedSlate::DisplayUtils::ExtractObjectDisplayTextFromPath(const FSoftObjectPath & Object)
```

AST · строки 43–46

```
45 Возвращает FText::FromString(ConcertSyncCore::ExtractObjectNameFromPath(Object))
```

<a id="sym-149148"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 48 · function

```
FString UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayString(const UObject & Object)
```

AST · строки 48–59

```
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (const AActor* AsActor = Cast<AActor>(&Object))
54     Возвращает AsActor->GetActorLabel()
58 Возвращает Object.GetName()
```

<a id="sym-149149"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectTypeText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 61 · function

```
FText UE::ConcertSharedSlate::DisplayUtils::GetObjectTypeText(const FSoftClassPath & ClassPath)
```

AST · строки 61–96

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (ClassPath.IsValid())
67     Если (UClass* Class = ClassPath.ResolveClass())
69       Возвращает Class->GetDisplayNameText()
73     Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
74     Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
76     Объявляет — const FAssetData BlueprintData = AssetRegistry.GetAssetByObjectPath(ClassPath);
77     Если (BlueprintData.IsValid())
79       Объявляет — FString DisplayName;
80       Возвращает BlueprintData.GetTagValue(FBlueprintTags::BlueprintDisplayName, DisplayName) ? FText::FromString(DisplayName) : FText::GetEmpty()
87     Вызывает UE_LOGF(LogConcert, Error, "Failed to get display name for unknown class \"%ls\"", *ClassPath.ToString())
90   Возвращает FText::FromName(NAME_None)
91   Ветка препроцессора — #else
93     Возвращает FText::FromString(ClassPath.GetAssetName())
```

<a id="sym-149150"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 98 · function

```
FSlateIcon UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon(const FSoftClassPath & ClassPath)
```

AST · строки 98–108

```
100 Если (ClassPath.IsValid())
102   Объявляет — UClass* Class = ClassPath.ResolveClass();
103   Возвращает Class ? FSlateIconFinder::FindIconForClass(Class) : FSlateIcon()
107 Возвращает FSlateIcon()
```

<a id="sym-149151"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 110 · function

```
FSlateIcon UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon(UObject & Object)
```

AST · строки 110–113

```
112 Возвращает FSlateIconFinder::FindIconForClass(Object.GetClass())
```

<a id="sym-149152"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 115 · function

```
FText UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayText(ConcertSyncCore::PropertyChain::FPropertyResolutionCache & Cache,const FConcertPropertyChain & Property,UStruct * Class)
```

AST с фрагментами · строки 115–127

```
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA
119   Объявляет — const FProperty* ResolvedProperty = Class ? Cache.ResolveAndCache(*Class, Property) : nullptr;
120   Возвращает ResolvedProperty ? ResolvedProperty->GetDisplayNameText() : #else return #endif FText::FromString(GetPropertyDisplayString(Cache, Property, Class))
```

<a id="sym-149153"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.cpp, строка 129 · function

```
FString UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayString(ConcertSyncCore::PropertyChain::FPropertyResolutionCache & Cache,const FConcertPropertyChain & Property,UStruct * Class)
```

AST с фрагментами · строки 129–143

```
131 Вызывает SCOPED_CONCERT_TRACE(GetPropertyDisplayString)
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Объявляет — const FProperty* ResolvedProperty = Class ? Cache.ResolveAndCache(*Class, Property) : nullptr;
136   Возвращает ResolvedProperty ? ResolvedProperty->GetDisplayNameText().ToString() : #else return #endif Property.ToString(FConcertPropertyChain::EToStringMethod::LeafProperty)
```

<a id="sym-149154"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 28 · prototype

```
FText UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText(const TSoftObjectPtr<> & Object,IObjectNameModel * Model=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149146)

Комментарий исходника

```
Unified version that reads from IObjectNameModel or defaults to extracting the name from the path.
```

<a id="sym-149155"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 29 · function

```
FText UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayText(const TSoftObjectPtr<> & Object,const TSharedPtr<IObjectNameModel> & Model=nullptr)
```

AST · строки 29–29

```
29 Возвращает GetObjectDisplayText(Object, Model.Get())
```

<a id="sym-149156"></a>

## UE::ConcertSharedSlate::DisplayUtils::ExtractObjectDisplayTextFromPath

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 32 · prototype

```
FText UE::ConcertSharedSlate::DisplayUtils::ExtractObjectDisplayTextFromPath(const FSoftObjectPath & Object)
```

[Разбор связанной реализации](symbols-0150.md#sym-149147)

Комментарий исходника

```
@return The text to use for displaying this object's name
```

<a id="sym-149157"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 35 · prototype

```
FString UE::ConcertSharedSlate::DisplayUtils::GetObjectDisplayString(const UObject & Object)
```

[Разбор связанной реализации](symbols-0150.md#sym-149148)

Комментарий исходника

```
@return More lightweight version of GetObjectDisplayText which does not construct any FText.
```

<a id="sym-149158"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectTypeText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 38 · prototype

```
FText UE::ConcertSharedSlate::DisplayUtils::GetObjectTypeText(const FSoftClassPath & ClassPath)
```

[Разбор связанной реализации](symbols-0150.md#sym-149149)

Комментарий исходника

```
@return The text to use for displaying this object's type
```

<a id="sym-149159"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 41 · prototype

```
FSlateIcon UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon(const FSoftClassPath & ClassPath)
```

[Разбор связанной реализации](symbols-0150.md#sym-149150)

Комментарий исходника

```
@return The icon to use for this object
```

<a id="sym-149160"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 43 · prototype

```
FSlateIcon UE::ConcertSharedSlate::DisplayUtils::GetObjectIcon(UObject & Object)
```

[Разбор связанной реализации](symbols-0150.md#sym-149151)

Комментарий исходника

```
@return The icon to use for this object
```

<a id="sym-149161"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 46 · prototype

```
FText UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayText(ConcertSyncCore::PropertyChain::FPropertyResolutionCache & Cache,const FConcertPropertyChain & Property,UStruct * Class=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149152)

Комментарий исходника

```
@return The text to use for displaying this property's name. Uses Class to determine class name if available.
```

<a id="sym-149162"></a>

## UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/DisplayUtils.h, строка 48 · prototype

```
FString UE::ConcertSharedSlate::DisplayUtils::GetPropertyDisplayString(ConcertSyncCore::PropertyChain::FPropertyResolutionCache & Cache,const FConcertPropertyChain & Property,UStruct * Class=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149153)

Комментарий исходника

```
@return More lightweight version of GetPropertyDisplayString which does not construct any FText. Uses Class to determine class name if available.
```

<a id="sym-149163"></a>

## UE::ConcertSharedSlate::GetObjectClassFromModelOrLoad

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 16 · function

```
FSoftClassPath UE::ConcertSharedSlate::GetObjectClassFromModelOrLoad(const TSoftObjectPtr<> & Object,const IReplicationStreamModel & Model)
```

AST · строки 16–31

```
18 Объявляет — const FSoftClassPath ResolvedClass = Model.GetObjectClass(Object.GetUniqueID());
19 Если (ResolvedClass.IsValid())
21   Возвращает ResolvedClass
24 Ветка препроцессора — #if WITH_EDITOR
26   Объявляет — const UObject* LoadedObject = Object.Get();
27   Возвращает LoadedObject ? LoadedObject->GetClass() : FSoftClassPath{}
28   Ветка препроцессора — #else
29     Возвращает FSoftClassPath{}
```

<a id="sym-149164"></a>

## UE::ConcertSharedSlate::EnumerateProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 33 · function

```
void UE::ConcertSharedSlate::EnumerateProperties(TConstArrayView<TSoftObjectPtr<>> Objects,const IReplicationStreamModel & Model,const IPropertySourceProcessor * OptionalSource,FEnumerateProperties Callback)
```

AST · строки 33–43

```
35 Если (OptionalSource)
37   Вызывает EnumerateAllProperties(Objects, *OptionalSource, Model, Callback)
39 Иначе
41   Вызывает EnumerateRegisteredPropertiesOnly(Objects, Model, Callback)
```

<a id="sym-149165"></a>

## UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 46 · function

```
void UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly(TConstArrayView<TSoftObjectPtr<>> Objects,const IReplicationStreamModel & Model,FEnumerateProperties Callback)
```

AST · строки 46–64

```
48 Перебор — for (const TSoftObjectPtr<>& Object : Objects)
50   Объявляет — const FSoftClassPath ObjectClass = GetObjectClassFromModelOrLoad(Object, Model);
52   Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
53   Вызывает Model.ForEachProperty(Object.GetUniqueID(), [&Callback, &ObjectClass, &BreakBehavior](const FConcertPropertyChain& Chain) { BreakBehavior = Callback(ObjectClass, Chain); return BreakBehavior; })
59   Если (BreakBehavior == EBreakBehavior::Break)
61     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-149166"></a>

## UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly::__anonf3a57b940102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 54 · function

```
UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly::__anonf3a57b940102(const FConcertPropertyChain& Chain)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&Callback, &ObjectClass, &BreakBehavior]
55 Записывает в BreakBehavior значение Callback(ObjectClass, Chain)
56 Возвращает BreakBehavior
```

<a id="sym-149167"></a>

## UE::ConcertSharedSlate::EnumerateAllProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 67 · function

```
void UE::ConcertSharedSlate::EnumerateAllProperties(TConstArrayView<TSoftObjectPtr<>> Objects,const IPropertySourceProcessor & Source,const IReplicationStreamModel & Model,FEnumerateProperties Callback)
```

AST · строки 67–91

```
69 Объявляет — TSet<FSoftClassPath> VisitedClasses;
71 Перебор — for (const TSoftObjectPtr<>& Object : Objects)
73   Объявляет — const FSoftClassPath ObjectClass = GetObjectClassFromModelOrLoad(Object, Model);
74   Объявляет — const FPropertySourceContext ObjectQueryContext(Object, ObjectClass);
76   Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
77   Вызывает Source.ProcessPropertySource(ObjectQueryContext, [&Callback, &ObjectClass, &BreakBehavior](const IPropertySource& PropertySource) { PropertySource.EnumerateProperties([&Callback, &ObjectClass, &BreakBehavior](const FPropertyInfo& PropertyInfo) { BreakBehavior = Callback(ObjectClass, PropertyInfo.Property); return BreakBehavior; }); })
86   Если (BreakBehavior == EBreakBehavior::Break)
88     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-149168"></a>

## UE::ConcertSharedSlate::EnumerateAllProperties::__anonf3a57b940202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 78 · function

```
UE::ConcertSharedSlate::EnumerateAllProperties::__anonf3a57b940202(const IPropertySource& PropertySource)
```

Лямбда AST · строки 78–84

```
77 Захват лямбды — [&Callback, &ObjectClass, &BreakBehavior]
79 Вызывает PropertySource.EnumerateProperties([&Callback, &ObjectClass, &BreakBehavior](const FPropertyInfo& PropertyInfo) { BreakBehavior = Callback(ObjectClass, PropertyInfo.Property); return BreakBehavior; })
```

<a id="sym-149169"></a>

## UE::ConcertSharedSlate::EnumerateAllProperties::__anonf3a57b940202::__anonf3a57b940302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.cpp, строка 80 · function

```
UE::ConcertSharedSlate::EnumerateAllProperties::__anonf3a57b940202::__anonf3a57b940302(const FPropertyInfo& PropertyInfo)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [&Callback, &ObjectClass, &BreakBehavior]
81 Записывает в BreakBehavior значение Callback(ObjectClass, PropertyInfo.Property)
82 Возвращает BreakBehavior
```

<a id="sym-149170"></a>

## UE::ConcertSharedSlate::GetObjectClassFromModelOrLoad

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.h, строка 22 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::GetObjectClassFromModelOrLoad(const TSoftObjectPtr<> & Object,const IReplicationStreamModel & Model)
```

[Разбор связанной реализации](symbols-0150.md#sym-149163)

Комментарий исходника

```
Gets the class from the model or loads it. This function is designed to be used without assuming that it is run in editor-builds.
```

<a id="sym-149171"></a>

## UE::ConcertSharedSlate::EnumerateProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.h, строка 25 · prototype

```
void UE::ConcertSharedSlate::EnumerateProperties(TConstArrayView<TSoftObjectPtr<>> Objects,const IReplicationStreamModel & Model,const IPropertySourceProcessor * OptionalSource,FEnumerateProperties Callback)
```

[Разбор связанной реализации](symbols-0150.md#sym-149164)

Комментарий исходника

```
Calls EnumerateRegisteredPropertiesOnly or EnumerateAllProperties depending on whether OptionalSource is nullptr.
```

<a id="sym-149172"></a>

## UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.h, строка 27 · prototype

```
void UE::ConcertSharedSlate::EnumerateRegisteredPropertiesOnly(TConstArrayView<TSoftObjectPtr<>> Objects,const IReplicationStreamModel & Model,FEnumerateProperties Callback)
```

[Разбор связанной реализации](symbols-0150.md#sym-149165)

Комментарий исходника

```
Enumerates the properties that are assigned to the object in Model
```

<a id="sym-149173"></a>

## UE::ConcertSharedSlate::EnumerateAllProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/Utils/PropertyEnumerationUtils.h, строка 29 · prototype

```
void UE::ConcertSharedSlate::EnumerateAllProperties(TConstArrayView<TSoftObjectPtr<>> Objects,const IPropertySourceProcessor & Source,const IReplicationStreamModel & Model,FEnumerateProperties Callback)
```

[Разбор связанной реализации](symbols-0150.md#sym-149167)

Комментарий исходника

```
Enumerate the properties that are selectable in Source (e.g. all properties in that class, @see FSelectPropertyFromUClassModel).
```

<a id="sym-149174"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::Transform

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 16 · function

```
TArray<TReplicationColumnEntry<FReplicatedObjectData>> UE::ConcertSharedSlate::FObjectColumnAdapter::Transform(const TArray<FObjectColumnEntry> & Entries)
```

AST · строки 16–31

```
18 Объявляет — TArray<TReplicationColumnEntry<FReplicatedObjectData>> Result;
19 Вызывает Algo::Transform(Entries, Result, [](const FObjectColumnEntry& Entry) -> TReplicationColumnEntry<FReplicatedObjectData> { return { TReplicationColumnDelegates<FReplicatedObjectData>::FCreateColumn::CreateLambda([CreateDelegate = Entry.CreateColumn]() { return MakeShared<FObjectColumnAdapter>(CreateDelegate.Execute()); }), Entry.ColumnId, Entry.ColumnInfo }; })
30 Возвращает Result
```

<a id="sym-149175"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::Transform::__anon3d7aacc90102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 20 · function

```
TReplicationColumnEntry<FReplicatedObjectData> UE::ConcertSharedSlate::FObjectColumnAdapter::Transform::__anon3d7aacc90102(const FObjectColumnEntry& Entry)
```

Лямбда AST · строки 20–29

```
19 Захват лямбды — []
21 Возвращает { TReplicationColumnDelegates<FReplicatedObjectData>::FCreateColumn::CreateLambda([CreateDelegate = Entry.CreateColumn]() { return MakeShared<FObjectColumnAdapter>(CreateDelegate.Execute()); }), Entry.ColumnId, Entry.ColumnInfo }
```

<a id="sym-149176"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::Transform::__anon3d7aacc90102::__anon3d7aacc90202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 23 · function

```
UE::ConcertSharedSlate::FObjectColumnAdapter::Transform::__anon3d7aacc90102::__anon3d7aacc90202()
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [CreateDelegate = Entry.CreateColumn]
24 Возвращает MakeShared<FObjectColumnAdapter>(CreateDelegate.Execute())
```

<a id="sym-149177"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::FObjectColumnAdapter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 33 · function

```
UE::ConcertSharedSlate::FObjectColumnAdapter::FObjectColumnAdapter(TSharedRef<IObjectTreeColumn> InAdaptedColumn)
```

AST · строки 33–35

```
34 Инициализирует — : AdaptedColumn(MoveTemp(InAdaptedColumn))
35 Пустое тело функции.
```

<a id="sym-149178"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 37 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::FObjectColumnAdapter::CreateHeaderRowArgs() const
```

Возвращает результат AdaptedColumn->CreateHeaderRowArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает AdaptedColumn->CreateHeaderRowArgs()
```

<a id="sym-149179"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 38 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FObjectColumnAdapter::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 38–41

```
40 Возвращает AdaptedColumn->GenerateColumnWidget({ InArgs.HighlightText, Transform(InArgs.RowItem) })
```

<a id="sym-149180"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 42 · function

```
void UE::ConcertSharedSlate::FObjectColumnAdapter::PopulateSearchString(const FReplicatedObjectData & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 42–45

```
44 Возвращает AdaptedColumn->PopulateSearchString(Transform(InItem), InOutSearchStrings)
```

<a id="sym-149181"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 47 · function

```
bool UE::ConcertSharedSlate::FObjectColumnAdapter::CanBeSorted() const
```

Возвращает результат AdaptedColumn->CanBeSorted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает AdaptedColumn->CanBeSorted()
```

<a id="sym-149182"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 48 · function

```
bool UE::ConcertSharedSlate::FObjectColumnAdapter::IsLessThan(const FReplicatedObjectData & Left,const FReplicatedObjectData & Right) const
```

AST · строки 48–48

```
48 Возвращает AdaptedColumn->IsLessThan(Transform(Left), Transform(Right))
```

<a id="sym-149183"></a>

## UE::ConcertSharedSlate::FObjectColumnAdapter::Transform

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/ObjectColumnAdapter.h, строка 54 · function

```
FObjectTreeRowContext UE::ConcertSharedSlate::FObjectColumnAdapter::Transform(FReplicatedObjectData Data)
```

AST · строки 54–57

```
56 Возвращает { MoveTemp(Data) }
```

<a id="sym-149184"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 17 · function

```
TArray<TReplicationColumnEntry<FPropertyNodeData>> UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform(const TArray<FPropertyColumnEntry> & Entries)
```

AST · строки 17–32

```
19 Объявляет — TArray<TReplicationColumnEntry<FPropertyNodeData>> Result;
20 Вызывает Algo::Transform(Entries, Result, [](const FPropertyColumnEntry& Entry) -> TReplicationColumnEntry<FPropertyNodeData> { return { TReplicationColumnDelegates<FPropertyNodeData>::FCreateColumn::CreateLambda([CreateDelegate = Entry.CreateColumn]() { return MakeShared<FPropertyColumnAdapter>(CreateDelegate.Execute()); }), Entry.ColumnId, Entry.ColumnInfo }; })
31 Возвращает Result
```

<a id="sym-149185"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform::__anon427789570102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 21 · function

```
TReplicationColumnEntry<FPropertyNodeData> UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform::__anon427789570102(const FPropertyColumnEntry& Entry)
```

Лямбда AST · строки 21–30

```
20 Захват лямбды — []
22 Возвращает { TReplicationColumnDelegates<FPropertyNodeData>::FCreateColumn::CreateLambda([CreateDelegate = Entry.CreateColumn]() { return MakeShared<FPropertyColumnAdapter>(CreateDelegate.Execute()); }), Entry.ColumnId, Entry.ColumnInfo }
```

<a id="sym-149186"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform::__anon427789570102::__anon427789570202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 24 · function

```
UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform::__anon427789570102::__anon427789570202()
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [CreateDelegate = Entry.CreateColumn]
25 Возвращает MakeShared<FPropertyColumnAdapter>(CreateDelegate.Execute())
```

<a id="sym-149187"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::FPropertyColumnAdapter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 34 · function

```
UE::ConcertSharedSlate::FPropertyColumnAdapter::FPropertyColumnAdapter(TSharedRef<IPropertyTreeColumn> InAdaptedColumn)
```

AST · строки 34–36

```
35 Инициализирует — : AdaptedColumn(MoveTemp(InAdaptedColumn))
36 Пустое тело функции.
```

<a id="sym-149188"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 38 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::FPropertyColumnAdapter::CreateHeaderRowArgs() const
```

Возвращает результат AdaptedColumn->CreateHeaderRowArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает AdaptedColumn->CreateHeaderRowArgs()
```

<a id="sym-149189"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 39 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FPropertyColumnAdapter::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 39–42

```
41 Возвращает AdaptedColumn->GenerateColumnWidget({ InArgs.HighlightText, Transform(InArgs.RowItem) })
```

<a id="sym-149190"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 43 · function

```
void UE::ConcertSharedSlate::FPropertyColumnAdapter::PopulateSearchString(const FPropertyNodeData & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 43–46

```
45 Возвращает AdaptedColumn->PopulateSearchString(Transform(InItem), InOutSearchStrings)
```

<a id="sym-149191"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 48 · function

```
bool UE::ConcertSharedSlate::FPropertyColumnAdapter::CanBeSorted() const
```

Возвращает результат AdaptedColumn->CanBeSorted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает AdaptedColumn->CanBeSorted()
```

<a id="sym-149192"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 49 · function

```
bool UE::ConcertSharedSlate::FPropertyColumnAdapter::IsLessThan(const FPropertyNodeData & Left,const FPropertyNodeData & Right) const
```

AST · строки 49–49

```
49 Возвращает AdaptedColumn->IsLessThan(Transform(Left), Transform(Right))
```

<a id="sym-149193"></a>

## UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Column/PropertyColumnAdapter.h, строка 55 · function

```
FPropertyTreeRowContext UE::ConcertSharedSlate::FPropertyColumnAdapter::Transform(const FPropertyNodeData & Data)
```

AST · строки 55–60

```
57 Объявляет — const TOptional<FPropertyData>& PropertyData = Data.GetPropertyData();
58 Вызывает checkf(PropertyData, TEXT("This node is not a property node - column callbacks should not have been invoked on it!"))
59 Возвращает { *PropertyData }
```

<a id="sym-149194"></a>

## UE::ConcertSharedSlate::Private::SDefaultCategoryRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 20 · function

```
UE::ConcertSharedSlate::Private::SDefaultCategoryRow::SLATE_BEGIN_ARGS(SDefaultCategoryRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-149195"></a>

## UE::ConcertSharedSlate::Private::SDefaultCategoryRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 21 · function

```
UE::ConcertSharedSlate::Private::SDefaultCategoryRow::SLATE_ARGUMENT(FText,Label)
```

Границы Ctags · строки 21–35

```
26 Записывает в Label значение InArgs._Label
27 Операция — ChildSlot [ // Do not give this widget any highlight text because category rows are not part of the search SNew(STextBlock) .Text(Label) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
```

<a id="sym-149196"></a>

## UE::ConcertSharedSlate::Private::SDefaultCategoryRow::GenerateSearchTerms

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 38 · function

```
void UE::ConcertSharedSlate::Private::SDefaultCategoryRow::GenerateSearchTerms(const TArray<TSoftObjectPtr<>> & ContextObjects,TArray<FString> & InOutSearchTerms) const
```

AST · строки 38–46

```
40 Объявляет — const FString LabelString = Label.ToString();
41 Вызывает InOutSearchTerms.Add(LabelString)
43 Объявляет — TArray<FString> Split;
44 Вызывает LabelString.ParseIntoArray(Split, TEXT(" "))
45 Вызывает InOutSearchTerms.Append(Split)
```

<a id="sym-149197"></a>

## UE::ConcertSharedSlate::Private::SDefaultCategoryRow::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 47 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::Private::SDefaultCategoryRow::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает SharedThis(this)
```

<a id="sym-149198"></a>

## UE::ConcertSharedSlate::CreateDefaultCategoryGenerator

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 52 · function

```
FCreateCategoryRow UE::ConcertSharedSlate::CreateDefaultCategoryGenerator(TSharedRef<IObjectNameModel> NameModel)
```

AST · строки 52–65

```
54 Возвращает FCreateCategoryRow::CreateLambda([NameModel](const FCategoryRowGenerationArgs& Args) -> TSharedRef<ICategoryRow> { const TArray<TSoftObjectPtr<>>& ContextObjects = Args.ContextObjects; const FText Label = ContextObjects.IsEmpty() ? FText::GetEmpty() : NameModel->GetObjectDisplayName(ContextObjects[0]); // Do not give this widget any highlight text because category rows are not part of the search return SNew(Private::SDefaultCategoryRow) .Label(Label); })
```

<a id="sym-149199"></a>

## UE::ConcertSharedSlate::CreateDefaultCategoryGenerator::__anon6a8eef6f0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Extension/CategoryRowGeneration.cpp, строка 55 · function

```
TSharedRef<ICategoryRow> UE::ConcertSharedSlate::CreateDefaultCategoryGenerator::__anon6a8eef6f0102(const FCategoryRowGenerationArgs& Args)
```

Лямбда AST · строки 55–64

```
54 Захват лямбды — [NameModel]
56 Объявляет — const TArray<TSoftObjectPtr<>>& ContextObjects = Args.ContextObjects;
57 Объявляет — const FText Label = ContextObjects.IsEmpty() ? FText::GetEmpty() : NameModel->GetObjectDisplayName(ContextObjects[0]);
62 Возвращает SNew(Private::SDefaultCategoryRow) .Label(Label)
```

<a id="sym-149200"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/IReplicationStreamViewer.cpp, строка 7 · function

```
TArray<FSoftObjectPath> UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited() const
```

AST · строки 7–12

```
9 Объявляет — TArray<FSoftObjectPath> Result;
10 Вызывает Algo::Transform(GetSelectedObjects(), Result, [](const TSoftObjectPtr<>& Object){ return Object.GetUniqueID(); })
11 Возвращает Result
```

<a id="sym-149201"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited::__anona154a8020102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/IReplicationStreamViewer.cpp, строка 10 · function

```
UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited::__anona154a8020102(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 10–10

```
10 Захват лямбды — []
10 Возвращает Object.GetUniqueID()
```

<a id="sym-149202"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::FConsolidatedMultiStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 12 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::FConsolidatedMultiStreamModel(TSharedRef<IEditableReplicationStreamModel> InConsolidatedObjectModel,TSharedRef<IEditableMultiReplicationStreamModel> InMultiStreamModel,FGetAutoAssignTarget InGetAutoAssignTargetDelegate)
```

AST · строки 12–25

```
17 Инициализирует — : ConsolidatedStreamModel(MoveTemp(InConsolidatedObjectModel)) , MultiStreamModel(MoveTemp(InMultiStreamModel)) , GetAutoAssignTargetDelegate(MoveTemp(InGetAutoAssignTargetDelegate))
21 Вызывает MultiStreamModel->OnStreamExternallyChanged().AddRaw(this, &FConsolidatedMultiStreamModel::OnStreamExternallyChanged)
22 Вызывает MultiStreamModel->OnStreamSetChanged().AddRaw(this, &FConsolidatedMultiStreamModel::RebuildStreamSubscriptions)
23 Вызывает ConsolidatedStreamModel->OnObjectsChanged().AddRaw(this, &FConsolidatedMultiStreamModel::OnObjectsChanged_StreamForAdding)
24 Вызывает RebuildStreamSubscriptions()
```

<a id="sym-149203"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::~FConsolidatedMultiStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 27 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::~FConsolidatedMultiStreamModel()
```

AST · строки 27–33

```
29 Вызывает MultiStreamModel->OnStreamExternallyChanged().RemoveAll(this)
30 Вызывает MultiStreamModel->OnStreamSetChanged().RemoveAll(this)
31 Вызывает ConsolidatedStreamModel->OnObjectsChanged().RemoveAll(this)
32 Вызывает ClearStreamSubscriptions()
```

<a id="sym-149204"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 35 · function

```
FSoftClassPath UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

AST · строки 35–49

```
37 Объявляет — FSoftClassPath Result = ConsolidatedStreamModel->GetObjectClass(Object);
38 Если (Result.IsValid())
40   Возвращает Result
43 Вызывает MultiStreamModel->ForEachStream([&Object, &Result](const TSharedRef<IReplicationStreamModel>& Stream) { Result = Stream->GetObjectClass(Object); return Result.IsValid() ? EBreakBehavior::Break : EBreakBehavior::Continue; })
48 Возвращает Result
```

<a id="sym-149205"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass::__anonfdb547e30102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 44 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass::__anonfdb547e30102(const TSharedRef<IReplicationStreamModel>& Stream)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [&Object, &Result]
45 Записывает в Result значение Stream->GetObjectClass(Object)
46 Возвращает Result.IsValid() ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-149206"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 51 · function

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

AST · строки 51–65

```
53 Если (ConsolidatedStreamModel->ContainsObjects(Objects))
55   Возвращает true
58 Объявляет — bool bContains = false;
59 Вызывает MultiStreamModel->ForEachStream([&Objects, &bContains](const TSharedRef<IReplicationStreamModel>& Stream) { bContains = Stream->ContainsObjects(Objects); return bContains ? EBreakBehavior::Break : EBreakBehavior::Continue; })
64 Возвращает bContains
```

<a id="sym-149207"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects::__anonfdb547e30202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 60 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects::__anonfdb547e30202(const TSharedRef<IReplicationStreamModel>& Stream)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [&Objects, &bContains]
61 Записывает в bContains значение Stream->ContainsObjects(Objects)
62 Возвращает bContains ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-149208"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 67 · function

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

AST · строки 67–76

```
69 Объявляет — bool bContainsProperty = false;
70 Вызывает MultiStreamModel->ForEachStream([&Object, &Properties, &bContainsProperty](const TSharedRef<IReplicationStreamModel>& Model) { bContainsProperty = Model->ContainsProperties(Object, Properties); return bContainsProperty ? EBreakBehavior::Break : EBreakBehavior::Continue; })
75 Возвращает bContainsProperty
```

<a id="sym-149209"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties::__anonfdb547e30302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 71 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties::__anonfdb547e30302(const TSharedRef<IReplicationStreamModel>& Model)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [&Object, &Properties, &bContainsProperty]
72 Записывает в bContainsProperty значение Model->ContainsProperties(Object, Properties)
73 Возвращает bContainsProperty ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-149210"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 78 · function

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

AST · строки 78–107

```
80 Объявляет — TSet<FSoftObjectPath> UniquePathsOnly;
81 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
82 Объявляет — const auto ProcessObjects = [&Delegate, &UniquePathsOnly, &BreakBehavior](const FSoftObjectPath& Object) { bool bAlreadyInSet = false; UniquePathsOnly.Add(Object, &bAlreadyInSet); if (!bAlreadyInSet) { BreakBehavior = Delegate(Object); } return BreakBehavior; };
94 Объявляет — bool bAnyMappings = ConsolidatedStreamModel->ForEachReplicatedObject(ProcessObjects);
95 Если (BreakBehavior == EBreakBehavior::Break)
97   Возвращает bAnyMappings
100 Вызывает MultiStreamModel->ForEachStream([&BreakBehavior, &ProcessObjects, &bAnyMappings](const TSharedRef<IReplicationStreamModel>& Stream) { bAnyMappings |= Stream->ForEachReplicatedObject(ProcessObjects); return BreakBehavior; })
106 Возвращает bAnyMappings
```

<a id="sym-149211"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject::__anonfdb547e30402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 83 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject::__anonfdb547e30402(const FSoftObjectPath& Object)
```

Лямбда AST · строки 83–92

```
82 Захват лямбды — [&Delegate, &UniquePathsOnly, &BreakBehavior]
84 Объявляет — bool bAlreadyInSet = false;
85 Вызывает UniquePathsOnly.Add(Object, &bAlreadyInSet)
86 Если (!bAlreadyInSet)
88   Записывает в BreakBehavior значение Delegate(Object)
91 Возвращает BreakBehavior
```

<a id="sym-149212"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject::__anonfdb547e30502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 101 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject::__anonfdb547e30502(const TSharedRef<IReplicationStreamModel>& Stream)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [&BreakBehavior, &ProcessObjects, &bAnyMappings]
102 Обновляет bAnyMappings операцией |= с Stream->ForEachReplicatedObject(ProcessObjects)
103 Возвращает BreakBehavior
```

<a id="sym-149213"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 109 · function

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Property)> Delegate) const
```

AST · строки 109–123

```
111 Объявляет — bool bCalledAtLeastOnce = false;
112 Вызывает MultiStreamModel->ForEachStream([&Object, &Delegate, &bCalledAtLeastOnce](const TSharedRef<IReplicationStreamModel>& Model) { EBreakBehavior BreakBehavior = EBreakBehavior::Continue; bCalledAtLeastOnce |= Model->ForEachProperty(Object, [&Delegate, &BreakBehavior](const FConcertPropertyChain& Property) { BreakBehavior = Delegate(Property); return BreakBehavior; }); return BreakBehavior; })
122 Возвращает bCalledAtLeastOnce
```

<a id="sym-149214"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty::__anonfdb547e30602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 113 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty::__anonfdb547e30602(const TSharedRef<IReplicationStreamModel>& Model)
```

Лямбда AST · строки 113–121

```
112 Захват лямбды — [&Object, &Delegate, &bCalledAtLeastOnce]
114 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
115 Обновляет bCalledAtLeastOnce операцией |= с Model->ForEachProperty(Object, [&Delegate, &BreakBehavior](const FConcertPropertyChain& Property) { BreakBehavior = Delegate(Property); return BreakBehavior; })
120 Возвращает BreakBehavior
```

<a id="sym-149215"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty::__anonfdb547e30602::__anonfdb547e30702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 116 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty::__anonfdb547e30602::__anonfdb547e30702(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [&Delegate, &BreakBehavior]
117 Записывает в BreakBehavior значение Delegate(Property)
118 Возвращает BreakBehavior
```

<a id="sym-149216"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 125 · function

```
uint32 UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

AST · строки 125–148

```
127 Объявляет — uint32 PropertyUpperLimit = 0;
128 Вызывает MultiStreamModel->ForEachStream([&Object, &PropertyUpperLimit](const TSharedRef<IReplicationStreamModel>& Model) { PropertyUpperLimit += Model->GetNumProperties(Object); return EBreakBehavior::Continue; })
135 Объявляет — TSet<FConcertPropertyChain> Properties;
136 Вызывает Properties.Reserve(PropertyUpperLimit)
137 Вызывает MultiStreamModel->ForEachStream([&Object, &Properties](const TSharedRef<IReplicationStreamModel>& Model) { Model->ForEachProperty(Object, [&Properties](const FConcertPropertyChain& Property) { Properties.Add(Property); return EBreakBehavior::Continue; }); return EBreakBehavior::Continue; })
147 Возвращает Properties.Num()
```

<a id="sym-149217"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 129 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30802(const TSharedRef<IReplicationStreamModel>& Model)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [&Object, &PropertyUpperLimit]
130 Обновляет PropertyUpperLimit операцией += с Model->GetNumProperties(Object)
131 Возвращает EBreakBehavior::Continue
```

<a id="sym-149218"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 138 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30902(const TSharedRef<IReplicationStreamModel>& Model)
```

Лямбда AST · строки 138–145

```
137 Захват лямбды — [&Object, &Properties]
139 Вызывает Model->ForEachProperty(Object, [&Properties](const FConcertPropertyChain& Property) { Properties.Add(Property); return EBreakBehavior::Continue; })
144 Возвращает EBreakBehavior::Continue
```

<a id="sym-149219"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30902::__anonfdb547e30a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 140 · function

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties::__anonfdb547e30902::__anonfdb547e30a02(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [&Properties]
141 Вызывает Properties.Add(Property)
142 Возвращает EBreakBehavior::Continue
```

<a id="sym-149220"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 150 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

AST · строки 150–163

```
152 Объявляет — const TSharedPtr<IEditableReplicationStreamModel> TargetStream = GetAutoAssignTargetDelegate.IsBound() ? GetAutoAssignTargetDelegate.Execute(Objects) : nullptr;
155 Если (TargetStream && ensure(MultiStreamModel->GetEditableStreams().Contains(TargetStream.ToSharedRef())))
157   Вызывает TargetStream->AddObjects(Objects)
159 Иначе
161   Вызывает ConsolidatedStreamModel->AddObjects(Objects)
```

<a id="sym-149221"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 165 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

AST · строки 165–172

```
167 Вызывает ConsolidatedStreamModel->RemoveObjects(Objects)
168 Перебор — for (const TSharedRef<IEditableReplicationStreamModel>& Model : MultiStreamModel->GetEditableStreams())
170   Вызывает Model->RemoveObjects(Objects)
```

<a id="sym-149222"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_StreamForAdding

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 174 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_StreamForAdding(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

Передаёт управление OnObjectsChangedDelegate.Broadcast с аргументами AddedObjects, RemovedObjects, ChangeReason. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает OnObjectsChangedDelegate.Broadcast(AddedObjects, RemovedObjects, ChangeReason)
```

<a id="sym-149223"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_ClientStream

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 179 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_ClientStream(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

Передаёт управление OnObjectsChangedDelegate.Broadcast с аргументами AddedObjects, RemovedObjects, ChangeReason. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает OnObjectsChangedDelegate.Broadcast(AddedObjects, RemovedObjects, ChangeReason)
```

<a id="sym-149224"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnStreamExternallyChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 184 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnStreamExternallyChanged(TSharedRef<IReplicationStreamModel> Stream)
```

Передаёт управление OnObjectsChangedDelegate.Broadcast с аргументами {}, {}, EReplicatedObjectChangeReason::ExternalChange. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает OnObjectsChangedDelegate.Broadcast({}, {}, EReplicatedObjectChangeReason::ExternalChange)
```

<a id="sym-149225"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RebuildStreamSubscriptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 189 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RebuildStreamSubscriptions()
```

AST · строки 189–197

```
191 Вызывает ClearStreamSubscriptions()
193 Перебор — for (const TSharedRef<IEditableReplicationStreamModel>& Model : MultiStreamModel->GetEditableStreams())
195   Вызывает Model->OnObjectsChanged().AddRaw(this, &FConsolidatedMultiStreamModel::OnObjectsChanged_ClientStream)
```

<a id="sym-149226"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ClearStreamSubscriptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.cpp, строка 199 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ClearStreamSubscriptions()
```

AST · строки 199–209

```
201 Перебор — for (const TWeakPtr<IEditableReplicationStreamModel>& Model : SubscribedToViewers)
203   Если (const TSharedPtr<IEditableReplicationStreamModel> ModelPin = Model.Pin())
205     Вызывает ModelPin->OnObjectsChanged().RemoveAll(this)
208 Вызывает SubscribedToViewers.Empty()
```

<a id="sym-149227"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::FConsolidatedMultiStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 34 · prototype

```
UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::FConsolidatedMultiStreamModel(TSharedRef<IEditableReplicationStreamModel> InConsolidatedModel,TSharedRef<IEditableMultiReplicationStreamModel> InMultiStreamModel,FGetAutoAssignTarget InGetAutoAssignTargetDelegate)
```

[Разбор связанной реализации](symbols-0150.md#sym-149202)

<a id="sym-149228"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 42 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149204)

Комментарий исходника

```
~ Begin IReplicationStreamModel Interface
```

<a id="sym-149229"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 43 · prototype

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149206)

<a id="sym-149230"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 44 · prototype

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149208)

<a id="sym-149231"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 45 · prototype

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149210)

<a id="sym-149232"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 46 · prototype

```
bool UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Property)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149213)

<a id="sym-149233"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 47 · prototype

```
uint32 UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149216)

<a id="sym-149234"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 51 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149220)

Комментарий исходника

```
~ Begin IEditableReplicationStreamModel Interface
```

<a id="sym-149235"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 52 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149221)

<a id="sym-149236"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 53 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::AddProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает ensure(false)
```

<a id="sym-149237"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 54 · function

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RemoveProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает ensure(false)
```

<a id="sym-149238"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 55 · function

```
FOnObjectsChanged & UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnObjectsChangedDelegate
```

<a id="sym-149239"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 56 · function

```
FOnPropertiesChanged & UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnPropertiesChanged()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnPropertiesChangedDelegate
```

<a id="sym-149240"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_StreamForAdding

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 83 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_StreamForAdding(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

[Разбор связанной реализации](symbols-0150.md#sym-149222)

Комментарий исходника

```
Trigger our delegates when any of the substreams change.
```

<a id="sym-149241"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_ClientStream

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 84 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnObjectsChanged_ClientStream(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

[Разбор связанной реализации](symbols-0150.md#sym-149223)

<a id="sym-149242"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnStreamExternallyChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 87 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::OnStreamExternallyChanged(TSharedRef<IReplicationStreamModel> Stream)
```

[Разбор связанной реализации](symbols-0150.md#sym-149224)

Комментарий исходника

```
Trigger subscription rebuild when streams are added / removed.
```

<a id="sym-149243"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RebuildStreamSubscriptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 88 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::RebuildStreamSubscriptions()
```

[Разбор связанной реализации](symbols-0150.md#sym-149225)

<a id="sym-149244"></a>

## UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ClearStreamSubscriptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/ConsolidatedMultiStreamModel.h, строка 89 · prototype

```
void UE::ConcertSharedSlate::FConsolidatedMultiStreamModel::ClearStreamSubscriptions()
```

[Разбор связанной реализации](symbols-0150.md#sym-149226)

<a id="sym-149245"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.cpp, строка 12 · function

```
void UE::ConcertSharedSlate::SMultiReplicationStreamEditor::Construct(const FArguments & InArgs,FCreateMultiStreamEditorParams EditorParams,FCreateViewerParams ViewerParams)
```

AST · строки 12–31

```
14 Записывает в MultiStreamModel значение MoveTemp(EditorParams.MultiStreamModel)
15 Записывает в ConsolidatedModel значение MakeShared<FConsolidatedMultiStreamModel>(MoveTemp(EditorParams.ConsolidatedObjectModel), MoveTemp(EditorParams.MultiStreamModel), EditorParams.GetAutoAssignToStreamDelegate)
17 Объявляет — FCreateEditorParams BaseEditorParams { .DataModel = ConsolidatedModel.ToSharedRef(), .ObjectSource = MoveTemp(EditorParams.ObjectSource), .PropertySource = MoveTemp(EditorParams.PropertySource), .OnPreAddSelectedObjectsDelegate = MoveTemp(EditorParams.OnPreAddSelectedObjectsDelegate), .OnPostAddSelectedObjectsDelegate = MoveTemp(EditorParams.OnPostAddSelectedObjectsDelegate) };
25 Записывает в EditorView значение CreateBaseStreamEditor(MoveTemp(BaseEditorParams), MoveTemp(ViewerParams))
27 Операция — ChildSlot [ EditorView.ToSharedRef() ]
```

<a id="sym-149246"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.h, строка 36 · function

```
UE::ConcertSharedSlate::SMultiReplicationStreamEditor::SLATE_BEGIN_ARGS(SMultiReplicationStreamEditor)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-149247"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.h, строка 38 · prototype

```
UE::ConcertSharedSlate::SMultiReplicationStreamEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-149248"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetEditorBase

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.h, строка 42 · function

```
IReplicationStreamEditor & UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetEditorBase() const
```

Границы Ctags · строки 42–42

```
42 Возвращает *EditorView
```

<a id="sym-149249"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetMultiStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.h, строка 43 · function

```
IEditableMultiReplicationStreamModel & UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetMultiStreamModel() const
```

Границы Ctags · строки 43–43

```
43 Возвращает *MultiStreamModel
```

<a id="sym-149250"></a>

## UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetConsolidatedModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/MultiEditor/SMultiReplicationStreamEditor.h, строка 44 · function

```
IEditableReplicationStreamModel & UE::ConcertSharedSlate::SMultiReplicationStreamEditor::GetConsolidatedModel() const
```

Границы Ctags · строки 44–44

```
44 Возвращает *ConsolidatedModel
```

<a id="sym-149251"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 26 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Construct(const FArguments & InArgs,const TSharedRef<IEditableReplicationStreamModel> & InPropertiesModel,const TSharedRef<IObjectSelectionSourceModel> & InObjectSelectionSource,const TSharedRef<IPropertySourceProcessor> & InPropertySelectionSource)
```

AST · строки 26–83

```
32 Записывает в ObjectSelectionSource значение InObjectSelectionSource
33 Записывает в PropertySelectionSource значение InPropertySelectionSource
34 Записывает в ObjectHierarchy значение InArgs._ObjectHierarchy
36 Записывает в EditablePropertiesModel значение InPropertiesModel
37 Вызывает EditablePropertiesModel->OnObjectsChanged().AddSP(this, &SBaseReplicationStreamEditor::OnObjectsChanged)
38 Вызывает EditablePropertiesModel->OnPropertiesChanged().AddSP(this, &SBaseReplicationStreamEditor::OnPropertiesChanged)
40 Записывает в IsEditingEnabledAttribute значение InArgs._IsEditingEnabled
41 Записывает в EditingDisabledToolTipTextAttribute значение InArgs._EditingDisabledToolTipText
42 Записывает в OnExtendObjectsContextMenuDelegate значение InArgs._OnExtendObjectsContextMenu
43 Записывает в OnPreAddSelectedObjectsDelegate значение InArgs._OnPreAddSelectedObjectsDelegate
44 Записывает в OnPostAddSelectedObjectsDelegate значение InArgs._OnPostAddSelectedObjectsDelegate
46 Операция — ChildSlot [ SAssignNew(ReplicationViewer, SReplicationStreamViewer, EditablePropertiesModel.ToSharedRef()) .PropertyAssignmentView(InArgs._PropertyAssignmentView) .ObjectColumns(InArgs._ObjectColumns) .PrimaryObjectSort(InArgs._PrimaryObjectSort) .SecondaryObjectSort(InArgs._SecondaryObjectSort) .ObjectHierarchy(InArgs._ObjectHierarchy) .NameModel(InArgs._NameModel) .OnDeleteObjects(this, &SBaseReplicationStreamEditor::OnDeleteObjects) .OnObjectsContextMenuOpening(this, &SBaseReplicationStreamEditor::OnObjectsContextMenuOpening) .ShouldDisplayObject(InArgs._ShouldDisplayObject) .LeftOfObjectSearchBar() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ BuildRootAddObjectWidgets() ] +SHorizontalBox::Slot() .AutoWidth() [ InArgs._LeftOfObjectSearchBar.Widget ] ] .RightOfObjectSearchBar() [ InArgs._RightOfObjectSearchBar.Widget ] .GetHoveredRowContent_Lambda( [MakeOverlay = InArgs._MakeObjectRowOverlayWidget, Alignment = InArgs._ObjectOverlayAlignment] (const TSharedPtr<FReplicatedObjectData>& Data) { const TSharedRef<SWidget> OverlayWidget = MakeOverlay.IsBound() ? MakeOverlay.Execute(*Data) : SNullWidget::NullWidget; return FHoverRowContent{ OverlayWidget, Alignment }; }) .NoOutlinerObjects(LOCTEXT("NoObjects", "Add objects to replicate")) .WrapOutliner(InArgs._WrapOutliner) ]
```

<a id="sym-149252"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Construct::__anon5b17f1a90102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 76 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Construct::__anon5b17f1a90102(const TSharedPtr<FReplicatedObjectData>& Data)
```

Лямбда AST · строки 76–79

```
74 Захват лямбды — [MakeOverlay = InArgs._MakeObjectRowOverlayWidget, Alignment = InArgs._ObjectOverlayAlignment]
77 Объявляет — const TSharedRef<SWidget> OverlayWidget = MakeOverlay.IsBound() ? MakeOverlay.Execute(*Data) : SNullWidget::NullWidget;
78 Возвращает FHoverRowContent{ OverlayWidget, Alignment }
```

<a id="sym-149253"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::~SBaseReplicationStreamEditor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 85 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::~SBaseReplicationStreamEditor()
```

AST · строки 85–89

```
87 Вызывает EditablePropertiesModel->OnObjectsChanged().RemoveAll(this)
88 Вызывает EditablePropertiesModel->OnPropertiesChanged().RemoveAll(this)
```

<a id="sym-149254"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Refresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 91 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Refresh()
```

Передаёт управление ReplicationViewer->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает ReplicationViewer->Refresh()
```

<a id="sym-149255"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestObjectColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 96 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestObjectColumnResort(const FName & ColumnId)
```

Передаёт управление ReplicationViewer->RequestObjectColumnResort с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает ReplicationViewer->RequestObjectColumnResort(ColumnId)
```

<a id="sym-149256"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestPropertyColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 101 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestPropertyColumnResort(const FName & ColumnId)
```

Передаёт управление ReplicationViewer->RequestPropertyColumnResort с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает ReplicationViewer->RequestPropertyColumnResort(ColumnId)
```

<a id="sym-149257"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 106 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SetSelectedObjects(TConstArrayView<TSoftObjectPtr<>> Objects)
```

Передаёт управление ReplicationViewer->SetSelectedObjects с аргументами Objects. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает ReplicationViewer->SetSelectedObjects(Objects)
```

<a id="sym-149258"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 111 · function

```
TArray<TSoftObjectPtr<>> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetSelectedObjects() const
```

Возвращает результат ReplicationViewer->GetSelectedObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает ReplicationViewer->GetSelectedObjects()
```

<a id="sym-149259"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::IsEditingDisabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 116 · function

```
bool UE::ConcertSharedSlate::SBaseReplicationStreamEditor::IsEditingDisabled() const
```

AST · строки 116–120

```
118 Возвращает (IsEditingEnabledAttribute.IsBound() || IsEditingEnabledAttribute.IsSet()) && !IsEditingEnabledAttribute.Get()
```

<a id="sym-149260"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetEditingDisabledText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 122 · function

```
FText UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetEditingDisabledText() const
```

AST · строки 122–127

```
124 Возвращает (EditingDisabledToolTipTextAttribute.IsBound() || EditingDisabledToolTipTextAttribute.IsSet()) ? EditingDisabledToolTipTextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-149261"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 129 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

AST · строки 129–156

```
131 Вызывает ReplicationViewer->RequestObjectDataRefresh()
134 Если (!AddedObjects.IsEmpty())
136   Объявляет — TArray<TSoftObjectPtr<>> TopLevelObjects;
142   Вызывает Algo::TransformIf(AddedObjects, TopLevelObjects, [this, &AddedObjects](UObject* Object) { const TOptional<IObjectHierarchyModel::FParentInfo> ParentInfo = ObjectHierarchy ? ObjectHierarchy->GetParentInfo(Object) : TOptional<IObjectHierarchyModel::FParentInfo>{}; const bool bIsTopOfHierarchy = !ParentInfo || !AddedObjects.ContainsByPredicate([&ParentInfo](UObject* AddedObject){ return AddedObject == ParentInfo->Parent; }); return bIsTopOfHierarchy; }, [](UObject* Object){ return Object; })
150   Вызывает ReplicationViewer->SelectObjects(TopLevelObjects)
153   Объявляет — constexpr bool bRecursive = true;
154   Вызывает ReplicationViewer->ExpandObjects(TopLevelObjects, bRecursive)
```

<a id="sym-149262"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 144 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90202(UObject* Object)
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this, &AddedObjects]
145 Объявляет — const TOptional<IObjectHierarchyModel::FParentInfo> ParentInfo = ObjectHierarchy ? ObjectHierarchy->GetParentInfo(Object) : TOptional<IObjectHierarchyModel::FParentInfo>{};
146 Объявляет — const bool bIsTopOfHierarchy = !ParentInfo || !AddedObjects.ContainsByPredicate([&ParentInfo](UObject* AddedObject){ return AddedObject == ParentInfo->Parent; });
147 Возвращает bIsTopOfHierarchy
```

<a id="sym-149263"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90202::__anon5b17f1a90302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 146 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90202::__anon5b17f1a90302(UObject* AddedObject)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [&ParentInfo]
146 Возвращает AddedObject == ParentInfo->Parent
```

<a id="sym-149264"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 149 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged::__anon5b17f1a90402(UObject* Object)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает Object
```

<a id="sym-149265"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 158 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnPropertiesChanged()
```

Передаёт управление ReplicationViewer->RequestPropertyDataRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает ReplicationViewer->RequestPropertyDataRefresh()
```

<a id="sym-149266"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::BuildRootAddObjectWidgets

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 163 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::BuildRootAddObjectWidgets()
```

AST · строки 163–178

```
165 Объявляет — using namespace ConcertSharedSlate;
167 Объявляет — const TSharedRef<SHorizontalBox> Root = SNew(SHorizontalBox);
168 Объявляет — const FSourceModelBuilders<FSelectableObjectInfo>::FItemPickerArgs Args = MakeObjectSourceBuilderArgs();
169 Перебор — for (const TSourceSelectionCategory<FSelectableObjectInfo>& Category : ObjectSelectionSource->GetRootSources())
171   Операция — Root->AddSlot() .AutoWidth() [ FSourceModelBuilders<FSelectableObjectInfo>::BuildCategory(Category, Args) ]
177 Возвращает Root
```

<a id="sym-149267"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 180 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding(TArray<FSelectableObjectInfo> ObjectsToAdd)
```

AST · строки 180–194

```
182 Объявляет — TArray<UObject*> Objects;
183 Вызывает Algo::TransformIf( ObjectsToAdd, Objects, [](const FSelectableObjectInfo& SelectableObject) { return SelectableObject.Object.IsValid(); }, [](const FSelectableObjectInfo& SelectableObject){ return SelectableObject.Object.Get(); } )
190 Объявляет — TGuardValue<bool> GuardObjectSelection(bIsAddingFromSelection, true);
191 Вызывает OnPreAddSelectedObjectsDelegate.ExecuteIfBound(ObjectsToAdd)
192 Вызывает EditablePropertiesModel->AddObjects(Objects)
193 Вызывает OnPostAddSelectedObjectsDelegate.ExecuteIfBound(ObjectsToAdd)
```

<a id="sym-149268"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding::__anon5b17f1a90502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 186 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding::__anon5b17f1a90502(const FSelectableObjectInfo& SelectableObject)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает SelectableObject.Object.IsValid()
```

<a id="sym-149269"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding::__anon5b17f1a90602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 187 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding::__anon5b17f1a90602(const FSelectableObjectInfo& SelectableObject)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — []
187 Возвращает SelectableObject.Object.Get()
```

<a id="sym-149270"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 196 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects(const TArray<TSharedPtr<FReplicatedObjectData>> & ObjectsToDelete) const
```

AST · строки 196–223

```
198 Если (IsEditingDisabled())
200   Завершает вызов без значения
203 Объявляет — TArray<FSoftObjectPath> DeleteObjectPaths;
204 Вызывает Algo::Transform(ObjectsToDelete, DeleteObjectPaths, [](const TSharedPtr<FReplicatedObjectData>& Data) { return Data->GetObjectPath(); })
207 Объявляет — TArray<FSoftObjectPath> ObjectAndChildren;
208 Вызывает EditablePropertiesModel->ForEachReplicatedObject([&ObjectsToDelete, &ObjectAndChildren](const FSoftObjectPath& ReplicatedObject) { const bool bIsChildOfDeletedObject = Algo::AnyOf(ObjectsToDelete, [&ReplicatedObject](const TSharedPtr<FReplicatedObjectData>& ObjectData) { // ReplicatedObject is a child of a deleted object if the path before it contains one of the deleted objects return ReplicatedObject.ToString().Contains(ObjectData->GetObjectPath().ToString()); }); if (bIsChildOfDeletedObject) { ObjectAndChildren.Add(ReplicatedObject); } return EBreakBehavior::Continue; })
222 Вызывает EditablePropertiesModel->RemoveObjects(ObjectAndChildren)
```

<a id="sym-149271"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 204 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90702(const TSharedPtr<FReplicatedObjectData>& Data)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает Data->GetObjectPath()
```

<a id="sym-149272"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 209 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90802(const FSoftObjectPath& ReplicatedObject)
```

Лямбда AST · строки 209–220

```
208 Захват лямбды — [&ObjectsToDelete, &ObjectAndChildren]
210 Объявляет — const bool bIsChildOfDeletedObject = Algo::AnyOf(ObjectsToDelete, [&ReplicatedObject](const TSharedPtr<FReplicatedObjectData>& ObjectData) { // ReplicatedObject is a child of a deleted object if the path before it contains one of the deleted objects return ReplicatedObject.ToString().Contains(ObjectData->GetObjectPath().ToString()); });
215 Если (bIsChildOfDeletedObject)
217   Вызывает ObjectAndChildren.Add(ReplicatedObject)
219 Возвращает EBreakBehavior::Continue
```

<a id="sym-149273"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90802::__anon5b17f1a90902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 211 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects::__anon5b17f1a90802::__anon5b17f1a90902(const TSharedPtr<FReplicatedObjectData>& ObjectData)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [&ReplicatedObject]
213 Возвращает ReplicatedObject.ToString().Contains(ObjectData->GetObjectPath().ToString())
```

<a id="sym-149274"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 225 · function

```
TSharedPtr<SWidget> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening()
```

AST · строки 225–247

```
227 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
229 Вызывает AddObjectSourceContextMenuOptions(MenuBuilder)
230 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteItems", "Delete"), TAttribute<FText>::CreateLambda([this](){ return GetEditingDisabledText(); }), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SBaseReplicationStreamEditor::OnDeleteObjects_PassByValue, ReplicationViewer->GetSelectedObjectItems()), FCanExecuteAction::CreateLambda([this]() { return !IsEditingDisabled(); }) ), NAME_None, EUserInterfaceActionType::Button )
242 Объявляет — TArray<TSoftObjectPtr<>> SelectedObjects;
243 Вызывает Algo::Transform(ReplicationViewer->GetSelectedObjectItems(), SelectedObjects, [](const TSharedPtr<FReplicatedObjectData>& Data){ return Data->GetObjectPtr(); })
244 Вызывает OnExtendObjectsContextMenuDelegate.ExecuteIfBound(MenuBuilder, SelectedObjects)
246 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149275"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 232 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90a02()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [this]
232 Возвращает GetEditingDisabledText()
```

<a id="sym-149276"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 236 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90b02()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает !IsEditingDisabled()
```

<a id="sym-149277"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 243 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening::__anon5b17f1a90c02(const TSharedPtr<FReplicatedObjectData>& Data)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Возвращает Data->GetObjectPtr()
```

<a id="sym-149278"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 249 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 249–284

```
251 Объявляет — using namespace ConcertSharedSlate;
254 Объявляет — const TArray<TSharedPtr<FReplicatedObjectData>> SelectedObjects = ReplicationViewer->GetSelectedObjectItems();
255 Если (SelectedObjects.Num() != 1)
257   Завершает вызов без значения
260 Объявляет — const TArray<TSharedRef<IObjectSourceModel>> ContextMenuOptions = ObjectSelectionSource->GetContextMenuOptions(SelectedObjects[0]->GetObjectPath());
261 Если (ContextMenuOptions.IsEmpty())
263   Завершает вызов без значения
266 Объявляет — const FSourceModelBuilders<FSelectableObjectInfo>::FItemPickerArgs Args = MakeObjectSourceBuilderArgs();
267 Перебор — for (const TSharedRef<IObjectSourceModel>& SourceModel : ContextMenuOptions)
269   Объявляет — bool bCanAddAnyObject = false;
270   Вызывает SourceModel->EnumerateSelectableItems([this, &bCanAddAnyObject](const FSelectableObjectInfo& SelectableOption) mutable { bCanAddAnyObject |= !EditablePropertiesModel->ContainsObjects({ SelectableOption.Object.Get() }); return bCanAddAnyObject ? EBreakBehavior::Break : EBreakBehavior::Continue; })
277   Если (bCanAddAnyObject)
279     Вызывает FSourceModelBuilders<FSelectableObjectInfo>::AddOptionToMenu(SourceModel, Args, MenuBuilder)
283 Вызывает MenuBuilder.AddSeparator()
```

<a id="sym-149279"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions::__anon5b17f1a90d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 271 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions::__anon5b17f1a90d02(const FSelectableObjectInfo& SelectableOption)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [this, &bCanAddAnyObject]
272 Обновляет bCanAddAnyObject операцией |= с !EditablePropertiesModel->ContainsObjects({ SelectableOption.Object.Get() })
273 Возвращает bCanAddAnyObject ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-149280"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 286 · function

```
ConcertSharedSlate::FSourceModelBuilders<FSelectableObjectInfo>::FItemPickerArgs UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs()
```

AST · строки 286–311

```
288 Объявляет — using namespace ConcertSharedSlate;
289 Операция — using FBuilderDelegates = FSourceModelBuilders<FSelectableObjectInfo>;
291 Возвращает FSourceModelBuilders<FSelectableObjectInfo>::FItemPickerArgs { FBuilderDelegates::FOnItemsSelected::CreateSP(this, &SBaseReplicationStreamEditor::OnObjectsSelectedForAdding), FBuilderDelegates::FGetItemDisplayString::CreateLambda([](const FSelectableObjectInfo& Item) { return Item.Object.IsValid() ? DisplayUtils::GetObjectDisplayString(*Item.Object.Get()) : TEXT(""); }), FBuilderDelegates::FGetItemIcon::CreateLambda([](const FSelectableObjectInfo& Item) { return Item.Object.IsValid() ? DisplayUtils::GetObjectIcon(*Item.Object.Get()) : FSlateIcon(); }), FBuilderDelegates::FIsItemSelected::CreateLambda([this](const FSelectableObjectInfo& Item) { const UObject* Object = Item.Object.Get(); return !Object || ReplicationViewer->IsDisplayedInTopView(Object); }), TAttribute<bool>::CreateLambda([this]() { return !IsEditingDisabled(); }), TAttribute<FText>::CreateLambda([this]() { return GetEditingDisabledText(); }), EItemPickerFlags::DisplayOptionListInline }
```

<a id="sym-149281"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a90e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 295 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a90e02(const FSelectableObjectInfo& Item)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — []
296 Возвращает Item.Object.IsValid() ? DisplayUtils::GetObjectDisplayString(*Item.Object.Get()) : TEXT("")
```

<a id="sym-149282"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a90f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 299 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a90f02(const FSelectableObjectInfo& Item)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает Item.Object.IsValid() ? DisplayUtils::GetObjectIcon(*Item.Object.Get()) : FSlateIcon()
```

<a id="sym-149283"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 303 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91002(const FSelectableObjectInfo& Item)
```

Лямбда AST · строки 303–306

```
302 Захват лямбды — [this]
304 Объявляет — const UObject* Object = Item.Object.Get();
305 Возвращает !Object || ReplicationViewer->IsDisplayedInTopView(Object)
```

<a id="sym-149284"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 307 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91102()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает !IsEditingDisabled()
```

<a id="sym-149285"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.cpp, строка 308 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs::__anon5b17f1a91202()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this]
308 Возвращает GetEditingDisabledText()
```

<a id="sym-149286"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 54 · function

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SLATE_BEGIN_ARGS(SBaseReplicationStreamEditor)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-149287"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 57 · prototype

```
UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SLATE_ARGUMENT(TSharedPtr<IPropertyAssignmentView>,PropertyAssignmentView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
In the lower half of the editor, this view presents the properties associated with the object that is currently selected in the upper part of the view.
```

<a id="sym-149288"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Refresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 109 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::Refresh()
```

[Разбор связанной реализации](symbols-0150.md#sym-149254)

Комментарий исходника

```
~ Begin IReplicationStreamEditor Interface
```

<a id="sym-149289"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestObjectColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 110 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestObjectColumnResort(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0150.md#sym-149255)

<a id="sym-149290"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestPropertyColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 111 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::RequestPropertyColumnResort(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0150.md#sym-149256)

<a id="sym-149291"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 112 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::SetSelectedObjects(TConstArrayView<TSoftObjectPtr<>> Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149257)

<a id="sym-149292"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 113 · prototype

```
TArray<TSoftObjectPtr<>> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149258)

<a id="sym-149293"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::IsEditingDisabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 150 · prototype

```
bool UE::ConcertSharedSlate::SBaseReplicationStreamEditor::IsEditingDisabled() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149259)

<a id="sym-149294"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetEditingDisabledText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 151 · prototype

```
FText UE::ConcertSharedSlate::SBaseReplicationStreamEditor::GetEditingDisabledText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149260)

<a id="sym-149295"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 153 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsChanged(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

[Разбор связанной реализации](symbols-0150.md#sym-149261)

<a id="sym-149296"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 154 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnPropertiesChanged()
```

[Разбор связанной реализации](symbols-0150.md#sym-149265)

<a id="sym-149297"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::BuildRootAddObjectWidgets

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 157 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::BuildRootAddObjectWidgets()
```

[Разбор связанной реализации](symbols-0150.md#sym-149266)

Комментарий исходника

```
Customizing left objects search bar
```

<a id="sym-149298"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 158 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsSelectedForAdding(TArray<FSelectableObjectInfo> ObjectsToAdd)
```

[Разбор связанной реализации](symbols-0150.md#sym-149267)

<a id="sym-149299"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects_PassByValue

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 161 · function

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects_PassByValue(TArray<TSharedPtr<FReplicatedObjectData>> CopiedObjectsToDelete) const
```

Передаёт управление OnDeleteObjects с аргументами CopiedObjectsToDelete. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает OnDeleteObjects(CopiedObjectsToDelete)
```

<a id="sym-149300"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 162 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnDeleteObjects(const TArray<TSharedPtr<FReplicatedObjectData>> & ObjectsToDelete) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149270)

<a id="sym-149301"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 163 · prototype

```
TSharedPtr<SWidget> UE::ConcertSharedSlate::SBaseReplicationStreamEditor::OnObjectsContextMenuOpening()
```

[Разбор связанной реализации](symbols-0150.md#sym-149274)

<a id="sym-149302"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 164 · prototype

```
void UE::ConcertSharedSlate::SBaseReplicationStreamEditor::AddObjectSourceContextMenuOptions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0150.md#sym-149278)

<a id="sym-149303"></a>

## UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectEditor/SBaseReplicationStreamEditor.h, строка 167 · prototype

```
FSourceModelBuilders<FSelectableObjectInfo>::FItemPickerArgs UE::ConcertSharedSlate::SBaseReplicationStreamEditor::MakeObjectSourceBuilderArgs()
```

[Разбор связанной реализации](symbols-0150.md#sym-149280)

Комментарий исходника

```
Utils for building item source widgets
```

<a id="sym-149304"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 17 · function

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::Construct(const FArguments & InArgs,TSharedRef<IPropertyAssignmentView> InPropertyAssignmentView,TSharedRef<IReplicationStreamModel> InPropertiesModel)
```

AST · строки 17–28

```
19 Записывает в PropertyAssignmentView значение MoveTemp(InPropertyAssignmentView)
20 Записывает в PropertiesModel значение MoveTemp(InPropertiesModel)
22 Записывает в GetObjectClassDelegate значение InArgs._GetObjectClass
24 Операция — ChildSlot [ CreatePropertiesView(InArgs) ]
```

<a id="sym-149305"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 30 · function

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::RefreshPropertyData(const TArray<TSoftObjectPtr<>> & SelectedObjects)
```

AST · строки 30–49

```
32 Вызывает SCOPED_CONCERT_TRACE(RefreshPropertyData)
33 Если (SelectedObjects.IsEmpty())
35   Вызывает SetPropertyContent(EReplicatedPropertyContent::NoSelection)
36   Завершает вызов без значения
40 Объявляет — const TOptional<FSoftClassPath> SharedClass = GetClassForPropertiesFromSelection(SelectedObjects);
41 Если (!SharedClass)
43   Вызывает SetPropertyContent(EReplicatedPropertyContent::SelectionTooBig)
44   Завершает вызов без значения
47 Вызывает PropertyAssignmentView->RefreshData(SelectedObjects, *PropertiesModel)
48 Вызывает SetPropertyContent(EReplicatedPropertyContent::Properties)
```

<a id="sym-149306"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::CreatePropertiesView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicatedPropertyView::CreatePropertiesView(const FArguments & InArgs)
```

AST · строки 51–80

```
53 Возвращает SAssignNew(PropertyContent, SWidgetSwitcher) // Make sure the slots are coherent with the order of EReplicatedPropertyContent! .WidgetIndex(static_cast<int32>(EReplicatedPropertyContent::NoSelection)) // EReplicatedPropertyContent::Properties +SWidgetSwitcher::Slot() [ PropertyAssignmentView->GetWidget() ] // EReplicatedPropertyContent::NoSelection +SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoPropertyEditedObjects", "Select an object to see selected properties")) ] // EReplicatedPropertyContent::SelectionTooBig +SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectionTooBig", "Select objects of the same type type to see selected properties")) ]
```

<a id="sym-149307"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 82 · function

```
TOptional<FSoftClassPath> UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection(const TArray<TSoftObjectPtr<>> & Objects) const
```

AST · строки 82–92

```
84 Объявляет — FSoftClassPath SharedClass;
85 Объявляет — const bool bAllHaveSameClass = Algo::AllOf(Objects, [this, &SharedClass](const TSoftObjectPtr<>& Object) { const FSoftClassPath ObjectClass = GetObjectClass(Object); SharedClass = SharedClass.IsValid() ? SharedClass : ObjectClass; return ObjectClass == SharedClass; });
91 Возвращает bAllHaveSameClass ? SharedClass : TOptional<FSoftClassPath>{}
```

<a id="sym-149308"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection::__anon1481e0890102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 86 · function

```
UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection::__anon1481e0890102(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this, &SharedClass]
87 Объявляет — const FSoftClassPath ObjectClass = GetObjectClass(Object);
88 Записывает в SharedClass значение SharedClass.IsValid() ? SharedClass : ObjectClass
89 Возвращает ObjectClass == SharedClass
```

<a id="sym-149309"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::SetPropertyContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.cpp, строка 94 · function

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::SetPropertyContent(EReplicatedPropertyContent Content) const
```

AST · строки 94–97

```
96 Вызывает PropertyContent->SetActiveWidgetIndex(static_cast<int32>(Content))
```

<a id="sym-149310"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 25 · function

```
UE::ConcertSharedSlate::SReplicatedPropertyView::SLATE_BEGIN_ARGS(SReplicatedPropertyView)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-149311"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 28 · prototype

```
UE::ConcertSharedSlate::SReplicatedPropertyView::SLATE_EVENT(FGetObjectClass,GetObjectClass)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the class for the object since the object may not be in the model.
```

<a id="sym-149312"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 37 · prototype

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::RefreshPropertyData(const TArray<TSoftObjectPtr<>> & SelectedObjects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149305)

Комментарий исходника

```
Updates the displayed properties
```

<a id="sym-149313"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 39 · function

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::RequestResortForColumn(const FName & ColumnId) const
```

Передаёт управление PropertyAssignmentView->RequestResortForColumn с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает PropertyAssignmentView->RequestResortForColumn(ColumnId)
```

<a id="sym-149314"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::CreatePropertiesView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicatedPropertyView::CreatePropertiesView(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149306)

<a id="sym-149315"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 67 · prototype

```
TOptional<FSoftClassPath> UE::ConcertSharedSlate::SReplicatedPropertyView::GetClassForPropertiesFromSelection(const TArray<TSoftObjectPtr<>> & Objects) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149307)

Комментарий исходника

```
Given the selected objects, determines whether they all have the same class and returns it if so.
```

<a id="sym-149316"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::SetPropertyContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 69 · prototype

```
void UE::ConcertSharedSlate::SReplicatedPropertyView::SetPropertyContent(EReplicatedPropertyContent Content) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149309)

Комментарий исходника

```
Sets how to display this widget
```

<a id="sym-149317"></a>

## UE::ConcertSharedSlate::SReplicatedPropertyView::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicatedPropertyView.h, строка 71 · function

```
FSoftClassPath UE::ConcertSharedSlate::SReplicatedPropertyView::GetObjectClass(const TSoftObjectPtr<> & Object) const
```

Возвращает результат GetObjectClassDelegate.Execute с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает GetObjectClassDelegate.Execute(Object)
```

<a id="sym-149318"></a>

## UE::ConcertSharedSlate::Private::AllocateObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 31 · function

```
TSharedRef<FReplicatedObjectData> UE::ConcertSharedSlate::Private::AllocateObjectData(FSoftObjectPath ObjectPath)
```

AST · строки 31–34

```
33 Возвращает MakeShared<FReplicatedObjectData>(MoveTemp(ObjectPath))
```

<a id="sym-149319"></a>

## UE::ConcertSharedSlate::Private::AllocateObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 36 · function

```
TSharedRef<FReplicatedObjectData> UE::ConcertSharedSlate::Private::AllocateObjectData(TSoftObjectPtr<> Object)
```

AST · строки 36–39

```
38 Возвращает MakeShared<FReplicatedObjectData>(MoveTemp(Object))
```

<a id="sym-149320"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 42 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::Construct(const FArguments & InArgs,const TSharedRef<IReplicationStreamModel> & InPropertiesModel)
```

AST · строки 42–56

```
44 Записывает в PropertiesModel значение InPropertiesModel
45 Записывает в ObjectHierarchy значение InArgs._ObjectHierarchy
46 Записывает в NameModel значение InArgs._NameModel
47 Записывает в ShouldDisplayObjectDelegate значение InArgs._ShouldDisplayObject
49 Операция — ChildSlot [ CreateContentWidget(InArgs) ]
54 Вызывает Refresh()
55 Вызывает PropertyArea->SetExpanded(true)
```

<a id="sym-149321"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::Refresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 58 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::Refresh()
```

AST · строки 58–62

```
60 Вызывает RequestObjectDataRefresh()
61 Вызывает RequestPropertyDataRefresh()
```

<a id="sym-149322"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 64 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectColumnResort(const FName & ColumnId)
```

Передаёт управление ReplicatedObjects->RequestResortForColumn с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ReplicatedObjects->RequestResortForColumn(ColumnId)
```

<a id="sym-149323"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 69 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyColumnResort(const FName & ColumnId)
```

Передаёт управление PropertySection->RequestResortForColumn с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает PropertySection->RequestResortForColumn(ColumnId)
```

<a id="sym-149324"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 74 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::SetSelectedObjects(TConstArrayView<TSoftObjectPtr<>> Objects)
```

Передаёт управление SelectObjects с аргументами Objects, true. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает SelectObjects(Objects, true)
```

<a id="sym-149325"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 80 · function

```
TArray<TSoftObjectPtr<>> UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects() const
```

AST · строки 80–88

```
82 Объявляет — TArray<TSoftObjectPtr<>> Result;
83 Вызывает Algo::Transform(GetSelectedObjectItems(), Result, [](const TSharedPtr<FReplicatedObjectData>& Item) { return Item->GetObjectPtr(); })
87 Возвращает Result
```

<a id="sym-149326"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects::__anonca7735640102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 84 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects::__anonca7735640102(const TSharedPtr<FReplicatedObjectData>& Item)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — []
85 Возвращает Item->GetObjectPtr()
```

<a id="sym-149327"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 90 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects(TConstArrayView<TSoftObjectPtr<>> Objects,bool bAtEndOfTick)
```

AST · строки 90–111

```
92 Вызывает SCOPED_CONCERT_TRACE(SelectObjects)
94 Если (bHasRequestedObjectRefresh || bAtEndOfTick)
96   Записывает в PendingToSelect значение Objects
97   Завершает вызов без значения
100 Объявляет — TArray<TSharedPtr<FReplicatedObjectData>> NewSelectedItems;
101 Вызывает Algo::TransformIf(AllObjectRowData, NewSelectedItems, [this, &Objects](const TSharedPtr<FReplicatedObjectData>& ObjectData) { return Objects.Contains(ObjectData->GetObjectPtr()) && CanDisplayObject(ObjectData->GetObjectPtr()); }, [](const TSharedPtr<FReplicatedObjectData>& ObjectData){ return ObjectData; } )
107 Если (!NewSelectedItems.IsEmpty())
109   Вызывает ReplicatedObjects->SetSelectedItems(NewSelectedItems, true)
```

<a id="sym-149328"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects::__anonca7735640202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 102 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects::__anonca7735640202(const TSharedPtr<FReplicatedObjectData>& ObjectData)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this, &Objects]
103 Возвращает Objects.Contains(ObjectData->GetObjectPtr()) && CanDisplayObject(ObjectData->GetObjectPtr())
```

<a id="sym-149329"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects::__anonca7735640302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 105 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects::__anonca7735640302(const TSharedPtr<FReplicatedObjectData>& ObjectData)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает ObjectData
```

<a id="sym-149330"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 113 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects(TConstArrayView<TSoftObjectPtr<>> Objects,bool bRecursive,bool bAtEndOfTick)
```

AST · строки 113–155

```
115 Вызывает SCOPED_CONCERT_TRACE(ExpandObjects)
117 Если (Objects.IsEmpty())
119   Завершает вызов без значения
122 Если (bHasRequestedObjectRefresh || bAtEndOfTick)
124   Записывает в PendingToExpand значение Objects
125   Записывает в bPendingExpandRecursively значение bRecursive
126   Завершает вызов без значения
129 Объявляет — TArray<TSharedPtr<FReplicatedObjectData>> ItemsToExpand;
130 Вызывает ItemsToExpand.Reserve(Objects.Num())
131 Перебор — for (const TSoftObjectPtr<>& Path : Objects)
133   Если (const TSharedPtr<FReplicatedObjectData>* Item = PathToObjectDataCache.Find(Path.GetUniqueID()))
135     Вызывает ItemsToExpand.Add(*Item)
138   Если (bRecursive && ObjectHierarchy)
140     Вызывает ObjectHierarchy->ForEachChildRecursive(Path, [this, &ItemsToExpand](const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship) { if (const TSharedPtr<FReplicatedObjectData>* Item = PathToObjectDataCache.Find(ChildObject.GetUniqueID())) { ItemsToExpand.Add(*Item); } return EBreakBehavior::Continue; })
151 Если (!ItemsToExpand.IsEmpty())
153   Вызывает ReplicatedObjects->SetExpandedItems(ItemsToExpand, true)
```

<a id="sym-149331"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects::__anonca7735640402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 141 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects::__anonca7735640402(const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship)
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — [this, &ItemsToExpand]
142 Если (const TSharedPtr<FReplicatedObjectData>* Item = PathToObjectDataCache.Find(ChildObject.GetUniqueID()))
144   Вызывает ItemsToExpand.Add(*Item)
146 Возвращает EBreakBehavior::Continue
```

<a id="sym-149332"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 157 · function

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView(const FSoftObjectPath & Object) const
```

AST · строки 157–165

```
159 Объявляет — const bool bIsContainedActor = PropertiesModel->ContainsObjects({ Object } );
160 Объявляет — const bool bIsContainedSubobject = PropertiesModel->AnyOfSubobjects(Object, [this](const FSoftObjectPath& SubobjectPath) { return PropertiesModel->ContainsObjects({ SubobjectPath } ); });
164 Возвращает bIsContainedActor || bIsContainedSubobject
```

<a id="sym-149333"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView::__anonca7735640502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 161 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView::__anonca7735640502(const FSoftObjectPath& SubobjectPath)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Возвращает PropertiesModel->ContainsObjects({ SubobjectPath } )
```

<a id="sym-149334"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 167 · function

```
TArray<TSharedPtr<FReplicatedObjectData>> UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems() const
```

AST · строки 167–191

```
169 Объявляет — TArray<TSharedPtr<FReplicatedObjectData>> SelectedItems = ReplicatedObjects->GetSelectedItems();
171 Вызывает SelectedItems.SetNum(Algo::RemoveIf(SelectedItems, [this](const TSharedPtr<FReplicatedObjectData>& ObjectData) { const FSoftObjectPath& ObjectPath = ObjectData->GetObjectPath(); const bool bIsInModel = PropertiesModel->ContainsObjects({ ObjectPath }); const TOptional<FSoftObjectPath> OwningActor = ConcertSyncCore::GetActorOf(ObjectPath); // When displaying object from local machine... // ... the "Add Actor" button has added an actor without properties to the model; however objects without assigned properties are not transmitted to server. const bool bContainsOwningActor = OwningActor.IsSet() && PropertiesModel->ContainsObjects({ *OwningActor }); // When displaying object from remote machine... // ... we only see objects with actual properties assigned. const bool bIsSubobjectOfActor = OwningActor.IsSet() && ObjectPath.ToString().Contains(OwningActor->ToString()); // ... if ObjectData is an actor, we must also consider whether any of its subobjects is contained in the model bool bContainsAnySubobject = false; PropertiesModel->ForEachSubobject(ObjectPath, [&bContainsAnySubobject](const FSoftObjectPath& Child){ bContainsAnySubobject = true; return EBreakBehavior::Break; }); return !bIsInModel && !bContainsOwningActor && !bIsSubobjectOfActor && !bContainsAnySubobject; }))
190 Возвращает SelectedItems
```

<a id="sym-149335"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems::__anonca7735640602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 172 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems::__anonca7735640602(const TSharedPtr<FReplicatedObjectData>& ObjectData)
```

Лямбда AST · строки 172–189

```
171 Захват лямбды — [this]
173 Объявляет — const FSoftObjectPath& ObjectPath = ObjectData->GetObjectPath();
174 Объявляет — const bool bIsInModel = PropertiesModel->ContainsObjects({ ObjectPath });
176 Объявляет — const TOptional<FSoftObjectPath> OwningActor = ConcertSyncCore::GetActorOf(ObjectPath);
179 Объявляет — const bool bContainsOwningActor = OwningActor.IsSet() && PropertiesModel->ContainsObjects({ *OwningActor });
183 Объявляет — const bool bIsSubobjectOfActor = OwningActor.IsSet() && ObjectPath.ToString().Contains(OwningActor->ToString());
185 Объявляет — bool bContainsAnySubobject = false;
186 Вызывает PropertiesModel->ForEachSubobject(ObjectPath, [&bContainsAnySubobject](const FSoftObjectPath& Child){ bContainsAnySubobject = true; return EBreakBehavior::Break; })
188 Возвращает !bIsInModel && !bContainsOwningActor && !bIsSubobjectOfActor && !bContainsAnySubobject
```

<a id="sym-149336"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems::__anonca7735640602::__anonca7735640702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 186 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems::__anonca7735640602::__anonca7735640702(const FSoftObjectPath& Child)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [&bContainsAnySubobject]
186 Записывает в bContainsAnySubobject значение true
186 Возвращает EBreakBehavior::Break
```

<a id="sym-149337"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 193 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 193–226

```
195 Вызывает SCOPED_CONCERT_TRACE(TickReplicationStreamViewer)
197 Если (bHasRequestedObjectRefresh)
199   Записывает в bHasRequestedObjectRefresh значение false
200   Записывает в bHasRequestedPropertyRefresh значение true
201   Вызывает RefreshObjectData()
204 Если (bHasRequestedPropertyRefresh)
206   Записывает в bHasRequestedPropertyRefresh значение false
207   Вызывает PropertySection->RefreshPropertyData( // If we're about to change the selection, pass in those objects PendingToSelect.IsEmpty() ? GetSelectedObjects() : PendingToSelect )
213 Если (!PendingToSelect.IsEmpty())
215   Вызывает SelectObjects(PendingToSelect)
216   Вызывает PendingToSelect.Reset()
219 Если (!PendingToExpand.IsEmpty())
221   Вызывает ExpandObjects(PendingToExpand, bPendingExpandRecursively)
222   Вызывает PendingToExpand.Reset()
225 Вызывает IReplicationStreamViewer::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-149338"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateContentWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 228 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreateContentWidget(const FArguments & InArgs)
```

AST · строки 228–245

```
230 Возвращает SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(1.f) [ CreateOutlinerSection(InArgs) ] +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SReplicationStreamViewer::GetPropertyAreaSizeRule)) .Value(2.f) [ CreatePropertiesSection(InArgs) ]
```

<a id="sym-149339"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 247 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection(const FArguments & InArgs)
```

AST · строки 247–314

```
249 Объявляет — const FGetObjectClass GetObjectClassDelegate = FGetObjectClass::CreateSP(this, &SReplicationStreamViewer::GetObjectClass);
251 Объявляет — TArray<FObjectColumnEntry> Columns = InArgs._ObjectColumns;
252 Вызывает Columns.Add(ReplicationColumns::TopLevel::LabelColumn(NameModel.Get(), GetObjectClassDelegate))
253 Вызывает Columns.Add(ReplicationColumns::TopLevel::TypeColumn(GetObjectClassDelegate))
254 Вызывает Columns.Add(ReplicationColumns::TopLevel::NumPropertiesColumn(*PropertiesModel))
256 Объявляет — const bool bHasNoOutlinerObjectsAttribute = InArgs._NoOutlinerObjects.IsBound() || InArgs._NoOutlinerObjects.IsSet();
257 Объявляет — const TAttribute<FText> NoObjectsAttribute = bHasNoOutlinerObjectsAttribute ? InArgs._NoOutlinerObjects : LOCTEXT("NoObjects", "No objects to display");
260 Объявляет — const FColumnSortInfo PrimaryObjectSort = InArgs._PrimaryObjectSort.IsValid() ? InArgs._PrimaryObjectSort : FColumnSortInfo{ ReplicationColumns::TopLevel::LabelColumnId, EColumnSortMode::Ascending };
263 Объявляет — const FColumnSortInfo SecondaryObjectSort = InArgs._SecondaryObjectSort.IsValid() ? InArgs._SecondaryObjectSort : FColumnSortInfo{ ReplicationColumns::TopLevel::LabelColumnId, EColumnSortMode::Ascending };
267 Объявляет — const TSharedRef<SWidget> RightOfSearch = !ObjectHierarchy ? InArgs._RightOfObjectSearchBar.Widget // If the API user specifies an object hierarchy, then display view options for showing the actors' subobjects. : [this, &InArgs]() { ObjectViewOptions.OnDisplaySubobjectsToggled().AddSP(this, &SReplicationStreamViewer::OnSubobjectViewOptionToggled); return SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InArgs._RightOfObjectSearchBar.Widget ] +SHorizontalBox::Slot() .AutoWidth() [ ObjectViewOptions.MakeViewOptionsComboButton() ]; }();
288 Объявляет — TSharedRef<SWidget> Outliner = SAssignNew(ReplicatedObjects, SReplicationTreeView<FReplicatedObjectData>) .RootItemsSource(&RootObjectRowData) .OnGetChildren(this, &SReplicationStreamViewer::GetObjectRowChildren) .OnContextMenuOpening(InArgs._OnObjectsContextMenuOpening) .OnDeleteItems(InArgs._OnDeleteObjects) .OnSelectionChanged_Lambda([this]() { RequestPropertyDataRefresh(); }) .Columns(FObjectColumnAdapter::Transform(MoveTemp(Columns))) .ExpandableColumnLabel(ReplicationColumns::TopLevel::LabelColumnId) .PrimarySort(PrimaryObjectSort) .SecondarySort(SecondaryObjectSort) .SelectionMode(ESelectionMode::Multi) .LeftOfSearchBar() [ InArgs._LeftOfObjectSearchBar.Widget ] .RightOfSearchBar() [ RightOfSearch ] .NoItemsContent() [ SNew(STextBlock).Text(NoObjectsAttribute) ] .GetHoveredRowContent(InArgs._GetHoveredRowContent) .RowStyle(FAppStyle::Get(), "TableView.AlternatingRow");
311 Возвращает InArgs._WrapOutliner.IsBound() ? InArgs._WrapOutliner.Execute(Outliner) : Outliner
```

<a id="sym-149340"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection::__anonca7735640802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 271 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection::__anonca7735640802()
```

Лямбда AST · строки 271–286

```
270 Захват лямбды — [this, &InArgs]
272 Вызывает ObjectViewOptions.OnDisplaySubobjectsToggled().AddSP(this, &SReplicationStreamViewer::OnSubobjectViewOptionToggled)
273 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InArgs._RightOfObjectSearchBar.Widget ] +SHorizontalBox::Slot() .AutoWidth() [ ObjectViewOptions.MakeViewOptionsComboButton() ]
```

<a id="sym-149341"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection::__anonca7735640902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 294 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection::__anonca7735640902()
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [this]
295 Вызывает RequestPropertyDataRefresh()
```

<a id="sym-149342"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 316 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection(const FArguments & InArgs)
```

AST · строки 316–344

```
318 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(PropertyArea, SExpandableArea) .InitiallyCollapsed(true) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*PropertyArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(this, &SReplicationStreamViewer::OnPropertyAreaExpansionChanged) .Padding(0.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ReplicatedProperties", "Properties")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SAssignNew(PropertySection, SReplicatedPropertyView, InArgs._PropertyAssignmentView.ToSharedRef(), PropertiesModel.ToSharedRef()) .GetObjectClass(this, &SReplicationStreamViewer::GetObjectClass) .NameModel(InArgs._NameModel) ] ]
```

<a id="sym-149343"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection::__anonca7735640a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 325 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection::__anonca7735640a02()
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [this]
325 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*PropertyArea)
```

<a id="sym-149344"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 346 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData()
```

AST · строки 346–385

```
348 Вызывает SCOPED_CONCERT_TRACE(RefreshObjectData)
352 Вызывает AllObjectRowData.Empty()
355 Объявляет — TMap<FSoftObjectPath, TSharedPtr<FReplicatedObjectData>> NewPathToObjectDataCache;
360 Вызывает IterateDisplayableObjects([this, &NewPathToObjectDataCache](const FSoftObjectPath& ObjectPath) mutable { const TSharedPtr<FReplicatedObjectData>* ExistingItem = PathToObjectDataCache.Find(ObjectPath); ExistingItem = ExistingItem ? ExistingItem : NewPathToObjectDataCache.Find(ObjectPath); const TSharedRef<FReplicatedObjectData> Item = ExistingItem ? ExistingItem->ToSharedRef() : Private::AllocateObjectData(ObjectPath); AllObjectRowData.AddUnique(Item); NewPathToObjectDataCache.Emplace(ObjectPath, Item); BuildObjectHierarchyIfNeeded(Item, NewPathToObjectDataCache); return EBreakBehavior::Continue; })
376 Если (!PathToObjectDataCache.OrderIndependentCompareEqual(NewPathToObjectDataCache))
379   Записывает в PathToObjectDataCache значение MoveTemp(NewPathToObjectDataCache)
382   Вызывает BuildRootObjectRowData()
383   Вызывает ReplicatedObjects->RequestRefilter()
```

<a id="sym-149345"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData::__anonca7735640b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 361 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData::__anonca7735640b02(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 361–373

```
360 Захват лямбды — [this, &NewPathToObjectDataCache]
362 Объявляет — const TSharedPtr<FReplicatedObjectData>* ExistingItem = PathToObjectDataCache.Find(ObjectPath);
363 Записывает в ExistingItem значение ExistingItem ? ExistingItem : NewPathToObjectDataCache.Find(ObjectPath)
364 Объявляет — const TSharedRef<FReplicatedObjectData> Item = ExistingItem ? ExistingItem->ToSharedRef() : Private::AllocateObjectData(ObjectPath);
367 Вызывает AllObjectRowData.AddUnique(Item)
368 Вызывает NewPathToObjectDataCache.Emplace(ObjectPath, Item)
370 Вызывает BuildObjectHierarchyIfNeeded(Item, NewPathToObjectDataCache)
372 Возвращает EBreakBehavior::Continue
```

<a id="sym-149346"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 387 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects(TFunctionRef<void (const FSoftObjectPath & Object)> Delegate) const
```

AST · строки 387–425

```
392 Объявляет — TSet<FSoftObjectPath> AddedActors;
393 Объявляет — TSet<FSoftObjectPath> PendingActors;
395 Вызывает PropertiesModel->ForEachReplicatedObject([this, &Delegate, &AddedActors, &PendingActors](const FSoftObjectPath& Object) { if (const TOptional<FSoftObjectPath> OwningActor = ConcertSyncCore::GetActorOf(Object) ; OwningActor && CanDisplayObject(*OwningActor)) { PendingActors.Add(*OwningActor); } if (!CanDisplayObject(Object)) { return EBreakBehavior::Continue; } Delegate(Object); if (ConcertSyncCore::IsActor(Object)) { AddedActors.Add(Object); } return EBreakBehavior::Continue; })
417 Перебор — for (const FSoftObjectPath& PendingActor : PendingActors)
419   Если (!AddedActors.Contains(PendingActor))
421     Вызывает Delegate(PendingActor)
422     Вызывает AddedActors.Add(PendingActor)
```

<a id="sym-149347"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects::__anonca7735640c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 396 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects::__anonca7735640c02(const FSoftObjectPath& Object)
```

Лямбда AST · строки 396–414

```
395 Захват лямбды — [this, &Delegate, &AddedActors, &PendingActors]
397 Если (const TOptional<FSoftObjectPath> OwningActor = ConcertSyncCore::GetActorOf(Object) ; OwningActor && CanDisplayObject(*OwningActor))
400   Вызывает PendingActors.Add(*OwningActor)
402 Если (!CanDisplayObject(Object))
404   Возвращает EBreakBehavior::Continue
407 Вызывает Delegate(Object)
408 Если (ConcertSyncCore::IsActor(Object))
410   Вызывает AddedActors.Add(Object)
413 Возвращает EBreakBehavior::Continue
```

<a id="sym-149348"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 427 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData()
```

AST · строки 427–444

```
429 Вызывает RootObjectRowData.Empty()
431 Объявляет — TSet<TSharedPtr<FReplicatedObjectData>> NonRootNodes;
432 Перебор — for (const TSharedPtr<FReplicatedObjectData>& Node : AllObjectRowData)
434   Если (ConcertSyncCore::IsActor(Node->GetObjectPath()))
436     Вызывает RootObjectRowData.Add(Node)
440 Вызывает RootObjectRowData.Sort([](const TSharedPtr<FReplicatedObjectData>& Left, const TSharedPtr<FReplicatedObjectData>& Right) { return Left->GetObjectPath().GetSubPathString() < Right->GetObjectPath().GetSubPathString(); })
```

<a id="sym-149349"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData::__anonca7735640d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 441 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData::__anonca7735640d02(const TSharedPtr<FReplicatedObjectData>& Left, const TSharedPtr<FReplicatedObjectData>& Right)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — []
442 Возвращает Left->GetObjectPath().GetSubPathString() < Right->GetObjectPath().GetSubPathString()
```

<a id="sym-149350"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 446 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded(TSharedPtr<FReplicatedObjectData> ReplicatedObjectData,TMap<FSoftObjectPath,TSharedPtr<FReplicatedObjectData>> & NewPathToObjectDataCache)
```

AST · строки 446–485

```
449 Объявляет — const FSoftObjectPath& ObjectPath = ReplicatedObjectData->GetObjectPath();
450 Если (!ObjectHierarchy)
452   Завершает вызов без значения
456 Объявляет — const FSoftObjectPath OwningActor = ConcertSyncCore::GetActorOf(ObjectPath).Get(ObjectPath);
457 Если (!ConcertSyncCore::IsActor(OwningActor))
459   Завершает вызов без значения
463 Объявляет — const auto AddItem = [this, &NewPathToObjectDataCache](const TSoftObjectPtr<>& Object) { const FSoftObjectPath& ObjectPath = Object.GetUniqueID(); const TSharedPtr<FReplicatedObjectData>* ExistingItem = PathToObjectDataCache.Find(ObjectPath); ExistingItem = ExistingItem ? ExistingItem : NewPathToObjectDataCache.Find(ObjectPath); const TSharedRef<FReplicatedObjectData> Item = ExistingItem ? ExistingItem->ToSharedRef() : Private::AllocateObjectData(ObjectPath); AllObjectRowData.AddUnique(Item); NewPathToObjectDataCache.Emplace(ObjectPath, Item); };
475 Объявляет — const TSoftObjectPtr ActorPtr(OwningActor);
476 Вызывает AddItem(ActorPtr)
477 Вызывает ObjectHierarchy->ForEachChildRecursive(ActorPtr, [this, &AddItem](const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship) { if (CanDisplayObject(ChildObject)) { AddItem(ChildObject); } return EBreakBehavior::Continue; })
```

<a id="sym-149351"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded::__anonca7735640e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 464 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded::__anonca7735640e02(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 464–473

```
463 Захват лямбды — [this, &NewPathToObjectDataCache]
465 Объявляет — const FSoftObjectPath& ObjectPath = Object.GetUniqueID();
466 Объявляет — const TSharedPtr<FReplicatedObjectData>* ExistingItem = PathToObjectDataCache.Find(ObjectPath);
467 Записывает в ExistingItem значение ExistingItem ? ExistingItem : NewPathToObjectDataCache.Find(ObjectPath)
468 Объявляет — const TSharedRef<FReplicatedObjectData> Item = ExistingItem ? ExistingItem->ToSharedRef() : Private::AllocateObjectData(ObjectPath);
471 Вызывает AllObjectRowData.AddUnique(Item)
472 Вызывает NewPathToObjectDataCache.Emplace(ObjectPath, Item)
```

<a id="sym-149352"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded::__anonca7735640f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 478 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded::__anonca7735640f02(const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship)
```

Лямбда AST · строки 478–484

```
477 Захват лямбды — [this, &AddItem]
479 Если (CanDisplayObject(ChildObject))
481   Вызывает AddItem(ChildObject)
483 Возвращает EBreakBehavior::Continue
```

<a id="sym-149353"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 487 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren(TSharedPtr<FReplicatedObjectData> ReplicatedObjectData,TFunctionRef<void (TSharedPtr<FReplicatedObjectData>)> ProcessChild)
```

AST · строки 487–505

```
491 Объявляет — const TSoftObjectPtr<>& SearchedObject = ReplicatedObjectData->GetObjectPtr();
492 Если (!ObjectHierarchy)
494   Завершает вызов без значения
497 Вызывает ObjectHierarchy->ForEachDirectChild(SearchedObject, [this, &ProcessChild](const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship) { if (const TSharedPtr<FReplicatedObjectData>* ObjectData = PathToObjectDataCache.Find(ChildObject.GetUniqueID())) { ProcessChild(*ObjectData); } return EBreakBehavior::Continue; })
```

<a id="sym-149354"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren::__anonca7735641002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 498 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren::__anonca7735641002(const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship)
```

Лямбда AST · строки 498–504

```
497 Захват лямбды — [this, &ProcessChild]
499 Если (const TSharedPtr<FReplicatedObjectData>* ObjectData = PathToObjectDataCache.Find(ChildObject.GetUniqueID()))
501   Вызывает ProcessChild(*ObjectData)
503 Возвращает EBreakBehavior::Continue
```

<a id="sym-149355"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 506 · function

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject(const TSoftObjectPtr<> & Object) const
```

AST · строки 506–514

```
508 Объявляет — const TOptional<IObjectHierarchyModel::FParentInfo> ParentInfo = ObjectHierarchy ? ObjectHierarchy->GetParentInfo(Object) : TOptional<IObjectHierarchyModel::FParentInfo>{};
510 Объявляет — const bool bCanShowWithinHierarchy = (ParentInfo && ShouldDisplayObjectRelation(ParentInfo->Relationship)) || ConcertSyncCore::IsActor(Object.GetUniqueID());
512 Объявляет — const bool bDidDelegateAllow = !ShouldDisplayObjectDelegate.IsBound() || ShouldDisplayObjectDelegate.Execute(Object.GetUniqueID());
513 Возвращает bCanShowWithinHierarchy && bDidDelegateAllow
```

<a id="sym-149356"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::ShouldDisplayObjectRelation

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 516 · function

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::ShouldDisplayObjectRelation(EChildRelationship Relationship) const
```

AST · строки 516–520

```
518 Объявляет — const bool bSkipSubobject = Relationship == EChildRelationship::Subobject && !ObjectViewOptions.ShouldDisplaySubobjects();
519 Возвращает !bSkipSubobject
```

<a id="sym-149357"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.cpp, строка 522 · function

```
FSoftClassPath UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectClass(const TSoftObjectPtr<> & Object) const
```

AST · строки 522–539

```
524 Объявляет — const FSoftClassPath ResolvedClass = PropertiesModel->GetObjectClass(Object.GetUniqueID());
525 Если (ResolvedClass.IsValid())
527   Возвращает ResolvedClass
530 Ветка препроцессора — #if WITH_EDITOR
533   Объявляет — const UObject* LoadedObject = Object.Get();
534   Возвращает LoadedObject ? LoadedObject->GetClass() : FSoftClassPath{}
535   Ветка препроцессора — #else
537     Возвращает FSoftClassPath{}
```

<a id="sym-149358"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 52 · function

```
UE::ConcertSharedSlate::SReplicationStreamViewer::SLATE_BEGIN_ARGS(SReplicationStreamViewer)
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-149359"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 55 · prototype

```
UE::ConcertSharedSlate::SReplicationStreamViewer::SLATE_ARGUMENT(TSharedPtr<IPropertyAssignmentView>,PropertyAssignmentView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
In the lower half of the editor, this view presents the properties associated with the object that is currently selected in the upper part of the view.
```

<a id="sym-149360"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::Refresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 98 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::Refresh()
```

[Разбор связанной реализации](symbols-0150.md#sym-149321)

Комментарий исходника

```
~ Begin IReplicationStreamViewer Interface
```

<a id="sym-149361"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 99 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectColumnResort(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0150.md#sym-149322)

<a id="sym-149362"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 100 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyColumnResort(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0150.md#sym-149323)

<a id="sym-149363"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 101 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::SetSelectedObjects(TConstArrayView<TSoftObjectPtr<>> Objects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149324)

<a id="sym-149364"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 102 · prototype

```
TArray<TSoftObjectPtr<>> UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149325)

<a id="sym-149365"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectDataRefresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 105 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestObjectDataRefresh()
```

Выполняет присваивание bHasRequestedObjectRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в bHasRequestedObjectRefresh значение true
```

<a id="sym-149366"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyDataRefresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 106 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RequestPropertyDataRefresh()
```

Выполняет присваивание bHasRequestedPropertyRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в bHasRequestedPropertyRefresh значение true
```

<a id="sym-149367"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 109 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::SelectObjects(TConstArrayView<TSoftObjectPtr<>> Objects,bool bAtEndOfTick=false)
```

[Разбор связанной реализации](symbols-0150.md#sym-149327)

Комментарий исходника

```
Selects the given objects.
```

<a id="sym-149368"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 111 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::ExpandObjects(TConstArrayView<TSoftObjectPtr<>> Objects,bool bRecursive,bool bAtEndOfTick=false)
```

[Разбор связанной реализации](symbols-0150.md#sym-149330)

Комментарий исходника

```
Expands the given objects, recursively if desired.
```

<a id="sym-149369"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 114 · prototype

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::IsDisplayedInTopView(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149332)

Комментарий исходника

```
@return Whether Object is being displayed in the top object panel.
```

<a id="sym-149370"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 117 · prototype

```
TArray<TSharedPtr<FReplicatedObjectData>> UE::ConcertSharedSlate::SReplicationStreamViewer::GetSelectedObjectItems() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149334)

Комментарий исходника

```
@return Gets the root objects selected in the outliner; the subobject view chooses which of these objects (or their subobjects) end up in GetSelectedObjectShowingProperties.
```

<a id="sym-149371"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 120 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149337)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-149372"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateContentWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 161 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreateContentWidget(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149338)

Комментарий исходника

```
Widget creation helpers
```

<a id="sym-149373"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 162 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreateOutlinerSection(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149339)

<a id="sym-149374"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 163 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationStreamViewer::CreatePropertiesSection(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149342)

<a id="sym-149375"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 166 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::RefreshObjectData()
```

[Разбор связанной реализации](symbols-0150.md#sym-149344)

Комментарий исходника

```
Regenerates object row data in the top view
```

<a id="sym-149376"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 168 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::IterateDisplayableObjects(TFunctionRef<void (const FSoftObjectPath & Object)> Delegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149346)

Комментарий исходника

```
Lists all objects that need an object in the top-view.
```

<a id="sym-149377"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 171 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::BuildRootObjectRowData()
```

[Разбор связанной реализации](symbols-0150.md#sym-149348)

Комментарий исходника

```
Sets RootObjectRowData to all non-root nodes from ObjectRowData.
```

<a id="sym-149378"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 174 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::BuildObjectHierarchyIfNeeded(TSharedPtr<FReplicatedObjectData> ReplicatedObjectData,TMap<FSoftObjectPath,TSharedPtr<FReplicatedObjectData>> & NewPathToObjectDataCache)
```

[Разбор связанной реализации](symbols-0150.md#sym-149350)

Комментарий исходника

```
Creates an item for every object in the hierarchy of ReplicatedObjectData
```

<a id="sym-149379"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 175 · prototype

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectRowChildren(TSharedPtr<FReplicatedObjectData> ReplicatedObjectData,TFunctionRef<void (TSharedPtr<FReplicatedObjectData>)> ProcessChild)
```

[Разбор связанной реализации](symbols-0150.md#sym-149353)

<a id="sym-149380"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetPropertyAreaSizeRule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 178 · function

```
SSplitter::ESizeRule UE::ConcertSharedSlate::SReplicationStreamViewer::GetPropertyAreaSizeRule() const
```

Выбирает возвращаемое выражение по условию bIsPropertyAreaExpanded. При истинном условии вычисляется SSplitter::ESizeRule::FractionOfParent, при ложном — SSplitter::ESizeRule::SizeToContent.

AST · строки 178–178

```
178 Возвращает bIsPropertyAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-149381"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::OnPropertyAreaExpansionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 179 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::OnPropertyAreaExpansionChanged(bool bExpanded)
```

Выполняет присваивание bIsPropertyAreaExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в bIsPropertyAreaExpanded значение bExpanded
```

<a id="sym-149382"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::OnSubobjectViewOptionToggled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 182 · function

```
void UE::ConcertSharedSlate::SReplicationStreamViewer::OnSubobjectViewOptionToggled()
```

AST · строки 182–186

```
184 Вызывает RequestObjectDataRefresh()
185 Вызывает RequestPropertyDataRefresh()
```

<a id="sym-149383"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 189 · prototype

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject(const TSoftObjectPtr<> & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149355)

Комментарий исходника

```
Invokes the ShouldDisplayObjectDelegate to determine whether ObjectPath should be displayed.
```

<a id="sym-149384"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 190 · function

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::CanDisplayObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 190–190

```
190 Возвращает CanDisplayObject(TSoftObjectPtr<>(ObjectPath))
```

<a id="sym-149385"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::ShouldDisplayObjectRelation

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 192 · prototype

```
bool UE::ConcertSharedSlate::SReplicationStreamViewer::ShouldDisplayObjectRelation(EChildRelationship Relationship) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149356)

Комментарий исходника

```
Whether the view options allow this type of relationship to be shown.
```

<a id="sym-149386"></a>

## UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/SReplicationStreamViewer.h, строка 194 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::SReplicationStreamViewer::GetObjectClass(const TSoftObjectPtr<> & Object) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149357)

<a id="sym-149387"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeViewOptionsComboButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.cpp, строка 13 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeViewOptionsComboButton()
```

AST · строки 13–18

```
15 Возвращает ConcertFrontendUtils::CreateViewOptionsComboButton( FOnGetContent::CreateRaw(this, &FStreamViewerObjectViewOptions::MakeMenuWidget) )
```

<a id="sym-149388"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.cpp, строка 20 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget()
```

AST · строки 20–37

```
22 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
24 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplaySubobjects.Label", "Display Subobjects"), LOCTEXT("DisplaySubobjects.Tooltip", "Whether to display subobjects (with the exception of components, which are continued to be displayed).\nSubobjects are objects nested under other objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ bDisplaySubobjects = !bDisplaySubobjects; OnDisplaySubobjectsToggledDelegate.Broadcast(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplaySubobjects; })), NAME_None, EUserInterfaceActionType::ToggleButton )
36 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149389"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.cpp, строка 29 · function

```
UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50102()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Записывает в bDisplaySubobjects значение !bDisplaySubobjects
29 Вызывает OnDisplaySubobjectsToggledDelegate.Broadcast()
```

<a id="sym-149390"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.cpp, строка 30 · function

```
UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50202
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Возвращает true
```

<a id="sym-149391"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.cpp, строка 31 · function

```
UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget::__anon331b3df50302
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает bDisplaySubobjects
```

<a id="sym-149392"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeViewOptionsComboButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeViewOptionsComboButton()
```

[Разбор связанной реализации](symbols-0150.md#sym-149387)

Комментарий исходника

```
Makes a standard View Options widget, displaying the eye ball icon and showing the possible options.
```

<a id="sym-149393"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::MakeMenuWidget()
```

[Разбор связанной реализации](symbols-0150.md#sym-149388)

Комментарий исходника

```
Returns a Menu widgets containing the available options.
```

<a id="sym-149394"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::ShouldDisplaySubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.h, строка 23 · function

```
bool UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::ShouldDisplaySubobjects() const
```

AST · строки 23–23

```
23 Возвращает bDisplaySubobjects
```

<a id="sym-149395"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.h, строка 25 · prototype

```
UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::DECLARE_MULTICAST_DELEGATE(FOnDisplaySubobjectsToggled)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisplaySubobjectsToggled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-149396"></a>

## UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::OnDisplaySubobjectsToggled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/ObjectViewer/StreamViewerObjectViewOptions.h, строка 27 · function

```
FOnDisplaySubobjectsToggled & UE::ConcertSharedSlate::FStreamViewerObjectViewOptions::OnDisplaySubobjectsToggled()
```

Границы Ctags · строки 27–27

```
27 Возвращает OnDisplaySubobjectsToggledDelegate
```

<a id="sym-149397"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.cpp, строка 17 · function

```
void UE::ConcertSharedSlate::SCategoryColumnRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> InOwner)
```

AST · строки 17–54

```
20 Операция — ChildSlot .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBox) .MaxDesiredHeight(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Tree.RowHeight")) [ SNew(SBorder) .BorderImage(this, &SCategoryColumnRow::GetBackgroundImage) .Padding(FMargin(0.0f, 3.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(SExpanderArrow, SCategoryColumnRow::SharedThis(this)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ InArgs._Content.Widget ] ] ] ]
48 Вызывает ConstructInternal( Super::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwner )
```

<a id="sym-149398"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.cpp, строка 56 · function

```
FReply UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 56–65

```
58 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
60   Вызывает ToggleExpansion()
61   Возвращает FReply::Handled()
64 Возвращает FReply::Unhandled()
```

<a id="sym-149399"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.cpp, строка 67 · function

```
FReply UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-149400"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::GetBackgroundImage

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.cpp, строка 72 · function

```
const FSlateBrush * UE::ConcertSharedSlate::SCategoryColumnRow::GetBackgroundImage() const
```

AST · строки 72–86

```
74 Если (IsHovered())
76   Возвращает IsItemExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
80 Иначе
82   Возвращает IsItemExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-149401"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.h, строка 32 · function

```
UE::ConcertSharedSlate::SCategoryColumnRow::SLATE_BEGIN_ARGS(SCategoryColumnRow)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-149402"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::SLATE_NAMED_SLOT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.h, строка 34 · prototype

```
UE::ConcertSharedSlate::SCategoryColumnRow::SLATE_NAMED_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1812)

<a id="sym-149403"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.h, строка 39 · prototype

```
FReply UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149398)

<a id="sym-149404"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.h, строка 40 · prototype

```
FReply UE::ConcertSharedSlate::SCategoryColumnRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149399)

<a id="sym-149405"></a>

## UE::ConcertSharedSlate::SCategoryColumnRow::GetBackgroundImage

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SCategoryColumnRow.h, строка 46 · prototype

```
const FSlateBrush * UE::ConcertSharedSlate::SCategoryColumnRow::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149400)

<a id="sym-149406"></a>

## UE::ConcertSharedSlate::Private::BuildHierarchy

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 14 · function

```
TMap<FSoftObjectPath,TArray<FSoftObjectPath>> UE::ConcertSharedSlate::Private::BuildHierarchy(const TArray<TSoftObjectPtr<>> & RootObjects,IObjectHierarchyModel & HierarchyModel,bool bShouldShowSubobjects)
```

AST · строки 14–45

```
16 Объявляет — TMap<FSoftObjectPath, TArray<FSoftObjectPath>> Result;
18 Перебор — for (const TSoftObjectPtr<>& Object : RootObjects)
20   Вызывает HierarchyModel.ForEachChildRecursive( Object, [&Result](const TSoftObjectPtr<>& Parent, const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship) { // ForEachChildRecursive iterates through the hierarchy as it would be displayed by the component panel in the details panel // E.g. for ACharacter this would say // Parent = /Game/Maps.Map:PersistentLevel.Character.CapsuleComponent // ChildObject = /Game/Maps.Map:PersistentLevel.Character.CharacterMesh0 // However, we want Result to contain { /Game/Maps.Map:PersistentLevel.Character, /Game/Maps.Map:PersistentLevel.Character.CharacterMesh0 } // E.g. "/Game/Maps.Map:PersistentLevel.Actor.Component" FString ParentPathString = ChildObject.ToString(); int32 Index = INDEX_NONE; ParentPathString.FindLastChar('.', Index); ParentPathString.LeftInline(Index); const FSoftObjectPath ParentPath(*ParentPathString); Result.FindOrAdd(ParentPath).Add(ChildObject.GetUniqueID()); return EBreakBehavior::Continue; }, bShouldShowSubobjects ? EChildRelationshipFlags::All : EChildRelationshipFlags::Component )
44 Возвращает Result
```

<a id="sym-149407"></a>

## UE::ConcertSharedSlate::Private::BuildHierarchy::__anon118dffe30102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 23 · function

```
UE::ConcertSharedSlate::Private::BuildHierarchy::__anon118dffe30102(const TSoftObjectPtr<>& Parent, const TSoftObjectPtr<>& ChildObject, EChildRelationship Relationship)
```

Лямбда AST · строки 23–39

```
22 Захват лямбды — [&Result]
31 Объявляет — FString ParentPathString = ChildObject.ToString();
32 Объявляет — int32 Index = INDEX_NONE;
33 Вызывает ParentPathString.FindLastChar('.', Index)
34 Вызывает ParentPathString.LeftInline(Index)
36 Объявляет — const FSoftObjectPath ParentPath(*ParentPathString);
37 Вызывает Result.FindOrAdd(ParentPath).Add(ChildObject.GetUniqueID())
38 Возвращает EBreakBehavior::Continue
```

<a id="sym-149408"></a>

## UE::ConcertSharedSlate::Private::ForEachCategory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 47 · function

```
void UE::ConcertSharedSlate::Private::ForEachCategory(const TArray<TSoftObjectPtr<>> & Start,const TMap<FSoftObjectPath,TArray<FSoftObjectPath>> & Hierarchy,TFunctionRef<void (const TArray<TSoftObjectPtr<>> & ContextObjects)> Callback)
```

AST · строки 47–99

```
53 Если (Start.IsEmpty())
55   Завершает вызов без значения
59 Объявляет — const TSoftObjectPtr<> FirstEntry = Start[0];
60 Объявляет — const TArray<FSoftObjectPath>* FirstEntryChildren = Hierarchy.Find(FirstEntry.GetUniqueID());
61 Если (!FirstEntryChildren)
63   Завершает вызов без значения
67 Объявляет — const FString Base = FirstEntry.ToString();
68 Перебор — for (const FSoftObjectPath& ChildPath : *FirstEntryChildren)
71   Объявляет — FString ChildName = ChildPath.ToString();
73   Вызывает ChildName.RightChopInline(Base.Len() + 1)
75   Объявляет — TArray<TSoftObjectPtr<>> RelatedChildren;
77   Перебор — for (const TSoftObjectPtr<>& StartObject : Start)
79     Объявляет — const TArray<FSoftObjectPath>* Children = Hierarchy.Find(StartObject.GetUniqueID());
80     Если (!Children)
82       Переходит к следующей итерации — continue;
85     Объявляет — const FString ExpectedChildPathString = Base + TEXT(".") + ChildName;
86     Объявляет — const FSoftObjectPath ExpectedChildPath(*ExpectedChildPathString);
87     Если (Children->Contains(ExpectedChildPath))
89       Вызывает RelatedChildren.Emplace(ExpectedChildPath)
93   Если (!RelatedChildren.IsEmpty())
95     Вызывает Callback(RelatedChildren)
96     Вызывает ForEachCategory(RelatedChildren, Hierarchy, Callback)
```

<a id="sym-149409"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 102 · function

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::Construct(const FArguments & InArgs,TSharedRef<IPropertyTreeView> InTreeView)
```

AST · строки 102–112

```
104 Записывает в TreeView значение InTreeView
105 Записывает в ObjectHierarchy значение InArgs._ObjectHierarchy
106 Записывает в OptionalPropertySource значение InArgs._PropertySource
108 Операция — ChildSlot [ TreeView->GetWidget() ]
```

<a id="sym-149410"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 114 · function

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

AST · строки 114–167

```
116 Объявляет — TArray<FPropertyAssignmentEntry> Entries;
118 Записывает в DisplayedGroups значение { FObjectGroup{ Objects } }
120 Объявляет — auto[RootEntry, bRootSharesClass] = BuildAssignmentEntry(Objects, Model);
121 Если (!RootEntry.PropertiesToDisplay.IsEmpty() && ensureMsgf(bRootSharesClass, TEXT("Objects do not share the same class. Investigate invalid call.")))
123   Вызывает Entries.Emplace(MoveTemp(RootEntry))
126 Если (ObjectHierarchy)
128   Объявляет — using namespace Private;
129   Объявляет — const TMap<FSoftObjectPath, TArray<FSoftObjectPath>> HierarchyInfo = BuildHierarchy(Objects, *ObjectHierarchy, bShouldShowSubobjects);
130   Вызывает ForEachCategory(Objects, HierarchyInfo, [this, &Model, &Entries](const TArray<TSoftObjectPtr<>>& ContextObjects) { DisplayedGroups.Add(FObjectGroup{ ContextObjects }); auto[Entry, bShareClass] = BuildAssignmentEntry(ContextObjects, Model); if (bShareClass) { Entries.Emplace(MoveTemp(Entry)); } })
142 Если (!Entries.IsEmpty())
144   Объявляет — const bool bObjectsHaveChanged = PreviousSelectedObjects != Objects;
145   Записывает в PreviousSelectedObjects значение Objects
152   Объявляет — const bool bCanReusePropertyData = !bObjectsHaveChanged;
154   Вызывает TreeView->RefreshPropertyData(Entries, bCanReusePropertyData)
156   Если (bObjectsHaveChanged)
158     Вызывает OnObjectGroupsChangedDelegate.Broadcast()
161 Иначе
163   Вызывает PreviousSelectedObjects.Empty()
164   Вызывает TreeView->RefreshPropertyData({}, false)
165   Вызывает OnObjectGroupsChangedDelegate.Broadcast()
```

<a id="sym-149411"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData::__anon118dffe30202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 131 · function

```
UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData::__anon118dffe30202(const TArray<TSoftObjectPtr<>>& ContextObjects)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [this, &Model, &Entries]
132 Вызывает DisplayedGroups.Add(FObjectGroup{ ContextObjects })
134 Объявляет — auto[Entry, bShareClass] = BuildAssignmentEntry(ContextObjects, Model);
135 Если (bShareClass)
137   Вызывает Entries.Emplace(MoveTemp(Entry))
```

<a id="sym-149412"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::SetShouldShowSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 169 · function

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::SetShouldShowSubobjects(bool bShowSubobjects)
```

AST · строки 169–176

```
171 Если (bShouldShowSubobjects != bShowSubobjects)
173   Записывает в bShouldShowSubobjects значение bShowSubobjects
```

<a id="sym-149413"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 178 · function

```
SMultiObjectAssignment::FBuildAssignmentEntryResult UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

AST · строки 178–207

```
180 Объявляет — FBuildAssignmentEntryResult Result;
182 Записывает в Result.Entry значение { .ContextObjects = Objects }
183 Объявляет — TSet<FConcertPropertyChain>& Properties = Result.Entry.PropertiesToDisplay;
184 Объявляет — FSoftClassPath& ClassPath = Result.Entry.Class;
186 Объявляет — bool& bHasClassPath = Result.bHaveSharedClass;
187 Вызывает EnumerateProperties(Objects, Model, OptionalPropertySource.Get(), [&Properties, &bHasClassPath, &ClassPath](const FSoftClassPath& Class, const FConcertPropertyChain& Chain) { if (!bHasClassPath) { bHasClassPath = true; ClassPath = Class; } else if (ClassPath != Class) { // Duplicate class - caller of RefreshData should not have called us but handle it gracefully. bHasClassPath = false; return EBreakBehavior::Break; } Properties.Add(Chain); return EBreakBehavior::Continue; })
206 Возвращает Result
```

<a id="sym-149414"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry::__anon118dffe30302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.cpp, строка 189 · function

```
UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry::__anon118dffe30302(const FSoftClassPath& Class, const FConcertPropertyChain& Chain)
```

Лямбда AST · строки 189–204

```
188 Захват лямбды — [&Properties, &bHasClassPath, &ClassPath]
190 Если (!bHasClassPath)
192   Записывает в bHasClassPath значение true
193   Записывает в ClassPath значение Class
195 Иначе
195   Если (ClassPath != Class)
198     Записывает в bHasClassPath значение false
199     Возвращает EBreakBehavior::Break
202 Вызывает Properties.Add(Chain)
203 Возвращает EBreakBehavior::Continue
```

<a id="sym-149415"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 28 · function

```
UE::ConcertSharedSlate::SMultiObjectAssignment::SLATE_BEGIN_ARGS(SMultiObjectAssignment)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-149416"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 30 · prototype

```
UE::ConcertSharedSlate::SMultiObjectAssignment::SLATE_ARGUMENT(TSharedPtr<IPropertySourceProcessor>,PropertySource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional. If specified, displays the properties of this model instead of those assigned in the stream.
```

<a id="sym-149417"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 39 · prototype

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::RefreshData(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

[Разбор связанной реализации](symbols-0150.md#sym-149410)

Комментарий исходника

```
~ Begin IPropertyAssignmentView Interface
```

<a id="sym-149418"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 40 · function

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::RequestRefilter() const
```

Возвращает результат TreeView->RequestRefilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TreeView->RequestRefilter()
```

<a id="sym-149419"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 41 · function

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::RequestResortForColumn(const FName & ColumnId)
```

Возвращает результат TreeView->RequestRefilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TreeView->RequestRefilter()
```

<a id="sym-149420"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 42 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SMultiObjectAssignment::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает SharedThis(this)
```

<a id="sym-149421"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::GetDisplayedGroups

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 43 · function

```
TArray<FObjectGroup> UE::ConcertSharedSlate::SMultiObjectAssignment::GetDisplayedGroups() const
```

AST · строки 43–43

```
43 Возвращает DisplayedGroups
```

<a id="sym-149422"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::OnObjectGroupsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 44 · function

```
FOnSelectionChanged & UE::ConcertSharedSlate::SMultiObjectAssignment::OnObjectGroupsChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnObjectGroupsChangedDelegate
```

<a id="sym-149423"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::SetShouldShowSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 48 · prototype

```
void UE::ConcertSharedSlate::SMultiObjectAssignment::SetShouldShowSubobjects(bool bShowSubobjects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149412)

Комментарий исходника

```
~ End IMultiObjectPropertyAssignmentView Interface
```

<a id="sym-149424"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::GetShouldShowSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 49 · function

```
bool UE::ConcertSharedSlate::SMultiObjectAssignment::GetShouldShowSubobjects() const
```

AST · строки 49–49

```
49 Возвращает bShouldShowSubobjects
```

<a id="sym-149425"></a>

## UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SMultiObjectAssignment.h, строка 78 · prototype

```
FBuildAssignmentEntryResult UE::ConcertSharedSlate::SMultiObjectAssignment::BuildAssignmentEntry(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

[Разбор связанной реализации](symbols-0150.md#sym-149413)

Комментарий исходника

```
Builds a property section grouped by Objects (usually has 1 object - contains similar objects, like StaticMeshComponent0, for multi-edit purposes).
```

<a id="sym-149426"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.cpp, строка 11 · function

```
void UE::ConcertSharedSlate::SPerObjectPropertyAssignment::Construct(const FArguments & InArgs,TSharedRef<IPropertyTreeView> InTreeView)
```

AST · строки 11–20

```
13 Записывает в TreeView значение MoveTemp(InTreeView)
14 Записывает в OptionalPropertySource значение InArgs._PropertySource
16 Операция — ChildSlot [ TreeView->GetWidget() ]
```

<a id="sym-149427"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.cpp, строка 22 · function

```
void UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

AST · строки 22–74

```
24 Записывает в DisplayedGroups значение { FObjectGroup{ Objects } }
26 Объявляет — FPropertyAssignmentEntry AssignmentEntry { .ContextObjects = Objects };
27 Объявляет — TSet<FConcertPropertyChain>& Properties = AssignmentEntry.PropertiesToDisplay;
28 Объявляет — FSoftClassPath& ClassPath = AssignmentEntry.Class;
30 Объявляет — bool bHasClassPath = false;
31 Вызывает EnumerateProperties(Objects, Model, OptionalPropertySource.Get(), [&Properties, &bHasClassPath, &ClassPath](const FSoftClassPath& Class, const FConcertPropertyChain& Chain) { if (!bHasClassPath) { bHasClassPath = true; ClassPath = Class; } else if (ClassPath != Class) { // Duplicate class - caller of RefreshData should not have called us but handle it gracefully. bHasClassPath = false; return EBreakBehavior::Break; } Properties.Add(Chain); return EBreakBehavior::Continue; })
50 Если (bHasClassPath && !Properties.IsEmpty())
52   Объявляет — const bool bObjectsHaveChanged = PreviousSelectedObjects != Objects;
53   Записывает в PreviousSelectedObjects значение Objects
60   Объявляет — const bool bCanReusePropertyData = !bObjectsHaveChanged;
61   Вызывает TreeView->RefreshPropertyData({ AssignmentEntry }, bCanReusePropertyData)
63   Если (!bObjectsHaveChanged)
65     Вызывает OnObjectGroupsChangedDelegate.Broadcast()
68 Иначе
70   Вызывает PreviousSelectedObjects.Empty()
71   Вызывает TreeView->RefreshPropertyData({}, false)
72   Вызывает OnObjectGroupsChangedDelegate.Broadcast()
```

<a id="sym-149428"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData::__anonc1bd46e40102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.cpp, строка 33 · function

```
UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData::__anonc1bd46e40102(const FSoftClassPath& Class, const FConcertPropertyChain& Chain)
```

Лямбда AST · строки 33–48

```
32 Захват лямбды — [&Properties, &bHasClassPath, &ClassPath]
34 Если (!bHasClassPath)
36   Записывает в bHasClassPath значение true
37   Записывает в ClassPath значение Class
39 Иначе
39   Если (ClassPath != Class)
42     Записывает в bHasClassPath значение false
43     Возвращает EBreakBehavior::Break
46 Вызывает Properties.Add(Chain)
47 Возвращает EBreakBehavior::Continue
```

<a id="sym-149429"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 23 · function

```
UE::ConcertSharedSlate::SPerObjectPropertyAssignment::SLATE_BEGIN_ARGS(SPerObjectPropertyAssignment)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-149430"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 25 · prototype

```
UE::ConcertSharedSlate::SPerObjectPropertyAssignment::SLATE_ARGUMENT(TSharedPtr<IPropertySourceProcessor>,PropertySource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional. If specified, displays the properties of this model instead of those assigned in the stream.
```

<a id="sym-149431"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 31 · prototype

```
void UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RefreshData(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

[Разбор связанной реализации](symbols-0150.md#sym-149427)

Комментарий исходника

```
~ Begin IPropertyAssignmentView Interface
```

<a id="sym-149432"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 32 · function

```
void UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RequestRefilter() const
```

Возвращает результат TreeView->RequestRefilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TreeView->RequestRefilter()
```

<a id="sym-149433"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 33 · function

```
void UE::ConcertSharedSlate::SPerObjectPropertyAssignment::RequestResortForColumn(const FName & ColumnId)
```

Возвращает результат TreeView->RequestRefilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TreeView->RequestRefilter()
```

<a id="sym-149434"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 34 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SPerObjectPropertyAssignment::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает SharedThis(this)
```

<a id="sym-149435"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::GetDisplayedGroups

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 35 · function

```
TArray<FObjectGroup> UE::ConcertSharedSlate::SPerObjectPropertyAssignment::GetDisplayedGroups() const
```

AST · строки 35–35

```
35 Возвращает DisplayedGroups
```

<a id="sym-149436"></a>

## UE::ConcertSharedSlate::SPerObjectPropertyAssignment::OnObjectGroupsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPerObjectPropertyAssignment.h, строка 36 · function

```
FOnSelectionChanged & UE::ConcertSharedSlate::SPerObjectPropertyAssignment::OnObjectGroupsChanged()
```

Границы Ctags · строки 36–36

```
36 Возвращает OnObjectGroupsChangedDelegate
```

<a id="sym-149437"></a>

## UE::ConcertSharedSlate::Private::AllocateNode_Property

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 20 · function

```
TSharedRef<FPropertyNodeData> UE::ConcertSharedSlate::Private::AllocateNode_Property(TArray<TSoftObjectPtr<>> ContextObjects,FSoftClassPath OwningClass,FConcertPropertyChain PropertyChain)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPropertyNodeData>(FPropertyData{ MoveTemp(ContextObjects), MoveTemp(OwningClass), MoveTemp(PropertyChain) })
```

<a id="sym-149438"></a>

## UE::ConcertSharedSlate::Private::AllocateNode_Category

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 25 · function

```
TSharedRef<FPropertyNodeData> UE::ConcertSharedSlate::Private::AllocateNode_Category(TArray<TSoftObjectPtr<>> ContextObjects)
```

AST · строки 25–28

```
27 Возвращает MakeShared<FPropertyNodeData>(FCategoryData{ ContextObjects })
```

<a id="sym-149439"></a>

## UE::ConcertSharedSlate::Private::GetContext

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 30 · function

```
const TArray<TSoftObjectPtr<>> & UE::ConcertSharedSlate::Private::GetContext(const FPropertyNodeData & ode)
```

Границы Ctags · строки 30–35

```
32 Возвращает ode.IsCategoryNode() ? ode.GetCategoryData()->GetContextObjects() : ode.GetPropertyData()->GetContextObjects()
```

<a id="sym-149440"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 38 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::Construct(const FArguments & InArgs)
```

AST · строки 38–62

```
40 Записывает в FilterDelegate значение InArgs._FilterItem
41 Записывает в CreateCategoryRowDelegate значение InArgs._CreateCategoryRow
43 Операция — ChildSlot [ SAssignNew(TreeView, SReplicationTreeView<FPropertyNodeData>) .RootItemsSource(&RootPropertyNodes) .OnGetChildren(this, &SPropertyTreeView::GetPropertyRowChildren) .FilterItem(this, &SPropertyTreeView::FilterItem) .OverrideRowWidget(this, &SPropertyTreeView::OverrideRowWidget) .OverrideIsLessThan(this, &SPropertyTreeView::OverrideIsLessThan) .OverrideGetSearchTerms(this, &SPropertyTreeView::OverrideGetSearchTerms) .Columns(FPropertyColumnAdapter::Transform(InArgs._Columns)) .ExpandableColumnLabel(InArgs._ExpandableColumnLabel) .PrimarySort(InArgs._PrimarySort) .SecondarySort(InArgs._SecondarySort) .SelectionMode(InArgs._SelectionMode) .LeftOfSearchBar() [ InArgs._LeftOfSearchBar.Widget ] .RightOfSearchBar() [ InArgs._RightOfSearchBar.Widget ] .RowBelowSearchBar() [ InArgs._RowBelowSearchBar.Widget ] .NoItemsContent() [ InArgs._NoItemsContent.Widget ] ]
```

<a id="sym-149441"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 64 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData(const TArray<FPropertyAssignmentEntry> & Entries,bool bCanReuseExistingRowItems)
```

AST · строки 64–101

```
66 Вызывает SCOPED_CONCERT_TRACE(RefreshPropertyData)
67 Если (!bCanReuseExistingRowItems)
69   Вызывает ChainToPropertyDataCache.Reset()
70   Вызывает CategoryNodes.Reset()
73 Вызывает PropertyRowData.Empty()
76 Объявляет — TMap<FConcertPropertyChain, TArray<TSharedPtr<FPropertyNodeData>>> NewChainToPropertyDataCache;
77 Объявляет — TMap<TSoftObjectPtr<>, FCategoryMetaData> NewCategoryNodes;
79 Если (ShouldBuildCategories())
81   Вызывает RefreshCategoryNodes(Entries, NewCategoryNodes)
83 Вызывает RefreshPropertyNodes(Entries, NewChainToPropertyDataCache)
86 Записывает в ChainToPropertyDataCache значение MoveTemp(NewChainToPropertyDataCache)
87 Записывает в CategoryNodes значение MoveTemp(NewCategoryNodes)
91 Вызывает BuildRootPropertyRowData()
92 Вызывает TreeView->RequestRefilter()
95 Если (!bCanReuseExistingRowItems && ShouldBuildCategories())
97   Объявляет — TArray<TSharedPtr<FPropertyNodeData>> Categories;
98   Вызывает Algo::Transform(CategoryNodes, Categories, [](const TPair<TSoftObjectPtr<>, FCategoryMetaData>& Pair){ return Pair.Value.Node.ToSharedPtr(); })
99   Вызывает TreeView->SetExpandedItems(Categories, true)
```

<a id="sym-149442"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData::__anon6622b3780102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 98 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData::__anon6622b3780102(const TPair<TSoftObjectPtr<>, FCategoryMetaData>& Pair)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает Pair.Value.Node.ToSharedPtr()
```

<a id="sym-149443"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 103 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

AST · строки 103–115

```
105 Объявляет — const int32 Index = PropertyRowData.IndexOfByPredicate([&PropertyChain](const TSharedPtr<FPropertyNodeData>& Data) { const TOptional<FPropertyData>& PropertyData = Data->GetPropertyData(); return PropertyData && PropertyData->GetProperty() == PropertyChain; });
110 Если (PropertyRowData.IsValidIndex(Index))
112   Вызывает TreeView->SetExpandedItems({ PropertyRowData[Index] }, true)
113   Вызывает TreeView->RequestScrollIntoView(PropertyRowData[Index])
```

<a id="sym-149444"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView::__anon6622b3780202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 106 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView::__anon6622b3780202(const TSharedPtr<FPropertyNodeData>& Data)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [&PropertyChain]
107 Объявляет — const TOptional<FPropertyData>& PropertyData = Data->GetPropertyData();
108 Возвращает PropertyData && PropertyData->GetProperty() == PropertyChain
```

<a id="sym-149445"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 117 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes(const TArray<FPropertyAssignmentEntry> & Entries,TMap<TSoftObjectPtr<>,FCategoryMetaData> & NewCategoryNodes)
```

AST · строки 117–148

```
119 Вызывает SourceEntriesForSorting.Empty()
121 Перебор — for (const FPropertyAssignmentEntry& Entry : Entries)
123   Если (!ensure(!Entry.ContextObjects.IsEmpty()))
125     Переходит к следующей итерации — continue;
128   Вызывает SourceEntriesForSorting.Add(Entry.ContextObjects)
129   Объявляет — const TSoftObjectPtr<> FirstContextObject = Entry.ContextObjects[0];
132   Объявляет — const FCategoryMetaData* ExistingItem = CategoryNodes.Find(FirstContextObject);
133   Если (!ExistingItem)
135     Объявляет — const TSharedRef<FPropertyNodeData> NodeData = Private::AllocateNode_Category(Entry.ContextObjects);
136     Объявляет — const FCategoryRowGenerationArgs CategoryArgs(Entry.ContextObjects, TAttribute<FText>::CreateLambda([this](){ return TreeView->GetHighlightText(); }));
137     Объявляет — const TSharedRef<ICategoryRow> CategoryRow = CreateCategoryRowDelegate.Execute(CategoryArgs);
139     Объявляет — FCategoryMetaData& CategoryMetaData = CategoryNodes.Emplace(FirstContextObject, FCategoryMetaData(NodeData, CategoryRow));
140     Записывает в ExistingItem значение &CategoryMetaData
143   Вызывает PropertyRowData.Emplace(ExistingItem->Node)
146   Вызывает NewCategoryNodes.Emplace(FirstContextObject, *ExistingItem)
```

<a id="sym-149446"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes::__anon6622b3780302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 136 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes::__anon6622b3780302()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает TreeView->GetHighlightText()
```

<a id="sym-149447"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyNodes

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 150 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyNodes(const TArray<FPropertyAssignmentEntry> & Entries,TMap<FConcertPropertyChain,TArray<TSharedPtr<FPropertyNodeData>>> & NewChainToPropertyDataCache)
```

AST · строки 150–173

```
152 Перебор — for (const FPropertyAssignmentEntry& Entry : Entries)
154   Ветка препроцессора — #if UE_BUILD_DEBUG
155     Объявляет — TSet<FConcertPropertyChain> DuplicateChainDetection;
158   Перебор — for (const FConcertPropertyChain& PropertyChain : Entry.PropertiesToDisplay)
160     Ветка препроцессора — #if UE_BUILD_DEBUG
161       Вызывает check(!DuplicateChainDetection.Contains(PropertyChain))
162       Вызывает DuplicateChainDetection.Add(PropertyChain)
165     Объявляет — TSharedPtr<FPropertyNodeData> PreExisting = FindPropertyNode(PropertyChain, Entry.ContextObjects);
166     Объявляет — const TSharedRef<FPropertyNodeData> Item = PreExisting ? PreExisting.ToSharedRef() : Private::AllocateNode_Property(Entry.ContextObjects, Entry.Class, PropertyChain);
169     Вызывает PropertyRowData.Emplace(Item)
170     Вызывает NewChainToPropertyDataCache.FindOrAdd(PropertyChain).AddUnique(Item)
```

<a id="sym-149448"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 175 · function

```
TSharedPtr<FPropertyNodeData> UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode(const FConcertPropertyChain & PropertyChain,TConstArrayView<TSoftObjectPtr<>> ContextObjects)
```

AST · строки 175–198

```
177 Объявляет — const TArray<TSharedPtr<FPropertyNodeData>>* ExistingItems = ChainToPropertyDataCache.Find(PropertyChain);
178 Если (!ExistingItems)
180   Возвращает nullptr
183 Перебор — for (const TSharedPtr<FPropertyNodeData>& Item : *ExistingItems)
185   Объявляет — const TOptional<FPropertyData>& PropertyData = Item->GetPropertyData();
186   Объявляет — const bool bIsProperty = PropertyData->GetProperty() == PropertyChain;
187   Объявляет — const bool bReferencesContextObject = PropertyData->GetContextObjects().ContainsByPredicate([&ContextObjects](const TSoftObjectPtr<>& ContextObject) { return ContextObjects.Contains(ContextObject); });
191   Если (bIsProperty && bReferencesContextObject)
193     Возвращает Item
197 Возвращает nullptr
```

<a id="sym-149449"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode::__anon6622b3780402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 188 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode::__anon6622b3780402(const TSoftObjectPtr<>& ContextObject)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&ContextObjects]
189 Возвращает ContextObjects.Contains(ContextObject)
```

<a id="sym-149450"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 200 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData()
```

AST · строки 200–222

```
202 Вызывает RootPropertyNodes.Empty(PropertyRowData.Num())
204 Если (ShouldBuildCategories())
206   Вызывает Algo::TransformIf(PropertyRowData, RootPropertyNodes, [](const TSharedPtr<FPropertyNodeData>& NodeData){ return NodeData->IsCategoryNode(); }, [](const TSharedPtr<FPropertyNodeData>& NodeData){ return NodeData; } )
211 Иначе
213   Вызывает Algo::TransformIf(PropertyRowData, RootPropertyNodes, [](const TSharedPtr<FPropertyNodeData>& NodeData) { const TOptional<FPropertyData>& PropertyData = NodeData->GetPropertyData(); return PropertyData && PropertyData->GetProperty().IsRootProperty(); }, [](const TSharedPtr<FPropertyNodeData>& NodeData){ return NodeData; } )
```

<a id="sym-149451"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 207 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780502(const TSharedPtr<FPropertyNodeData>& NodeData)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает NodeData->IsCategoryNode()
```

<a id="sym-149452"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 208 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780602(const TSharedPtr<FPropertyNodeData>& NodeData)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — []
208 Возвращает NodeData
```

<a id="sym-149453"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 215 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780702(const TSharedPtr<FPropertyNodeData>& NodeData)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — []
216 Объявляет — const TOptional<FPropertyData>& PropertyData = NodeData->GetPropertyData();
217 Возвращает PropertyData && PropertyData->GetProperty().IsRootProperty()
```

<a id="sym-149454"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 219 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData::__anon6622b3780802(const TSharedPtr<FPropertyNodeData>& NodeData)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — []
219 Возвращает NodeData
```

<a id="sym-149455"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::GetPropertyRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 224 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::GetPropertyRowChildren(TSharedPtr<FPropertyNodeData> ParentNodeData,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

AST · строки 224–238

```
226 Вызывает SCOPED_CONCERT_TRACE(GetPropertyRowChildren)
228 Если (ParentNodeData->IsCategoryNode())
230   Объявляет — const TOptional<FCategoryData>& ParentCategoryData = ParentNodeData->GetCategoryData();
231   Вызывает check(ParentCategoryData)
232   Вызывает EnumerateRootProperties(*ParentCategoryData, ProcessChild)
234 Иначе
236   Вызывает EnumerateChildProperties(*ParentNodeData, ProcessChild)
```

<a id="sym-149456"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::EnumerateRootProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 240 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::EnumerateRootProperties(const FCategoryData & ParentCategoryData,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

AST · строки 240–258

```
242 Перебор — for (const TSharedPtr<FPropertyNodeData>& NodeData : PropertyRowData)
244   Объявляет — const TOptional<FPropertyData>& PropertyData = NodeData->GetPropertyData();
245   Если (!PropertyData)
247     Переходит к следующей итерации — continue;
250   Объявляет — const TArray<TSoftObjectPtr<>>& ParentContextObjects = ParentCategoryData.GetContextObjects();
251   Объявляет — const TArray<TSoftObjectPtr<>>& ContextObjects = PropertyData->GetContextObjects();
252   Объявляет — const bool bHaveSameContextObject = ContextObjects == ParentContextObjects;
253   Если (bHaveSameContextObject && PropertyData->GetProperty().IsRootProperty())
255     Вызывает ProcessChild(NodeData)
```

<a id="sym-149457"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::EnumerateChildProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 260 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::EnumerateChildProperties(const FPropertyNodeData & ParentNode,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

AST · строки 260–283

```
262 Объявляет — const TArray<TSoftObjectPtr<>>& ParentContext = Private::GetContext(ParentNode);
263 Объявляет — const TOptional<FPropertyData>& ParentPropertyData = ParentNode.GetPropertyData();
264 Вызывает check(ParentPropertyData)
267 Перебор — for (const TSharedPtr<FPropertyNodeData>& NodeData : PropertyRowData)
270   Объявляет — const TArray<TSoftObjectPtr<>>& OtherNodeContext = Private::GetContext(*NodeData);
271   Объявляет — const bool bContextIsSame = ParentContext == OtherNodeContext;
272   Если (!bContextIsSame)
274     Переходит к следующей итерации — continue;
277   Объявляет — const TOptional<FPropertyData>& PropertyData = NodeData->GetPropertyData();
278   Если (bContextIsSame && PropertyData && PropertyData->GetProperty().IsDirectChildOf(ParentPropertyData->GetProperty()))
280     Вызывает ProcessChild(NodeData)
```

<a id="sym-149458"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FilterItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 285 · function

```
EItemFilterResult UE::ConcertSharedSlate::SPropertyTreeView::FilterItem(const FPropertyNodeData & PropertyNodeData) const
```

AST · строки 285–290

```
287 Возвращает PropertyNodeData.IsCategoryNode() ? EItemFilterResult::IncludeOnlyIfChildIsIncluded : FilterDelegate.IsBound() ? FilterDelegate.Execute(*PropertyNodeData.GetPropertyData()) : EItemFilterResult::Include
```

<a id="sym-149459"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 292 · function

```
TSharedPtr<ITableRow> UE::ConcertSharedSlate::SPropertyTreeView::OverrideRowWidget(TSharedPtr<FPropertyNodeData> NodeData,const TSharedRef<STableViewBase> & TableViewBase,const TReplicationTreeData<FPropertyNodeData>::FGenerateRowArgs & Args)
```

AST · строки 292–304

```
294 Если (NodeData->IsCategoryNode() && ensure(CreateCategoryRowDelegate.IsBound()))
296   Объявляет — const FCategoryMetaData* CategoryMetaData = FindCategoryMetaData(*NodeData);
297   Возвращает SNew(SCategoryColumnRow, TableViewBase) .Content() [ CategoryMetaData->RowWidgetContent->GetWidget() ]
303 Возвращает nullptr
```

<a id="sym-149460"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideIsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 306 · function

```
EComparisonOverride UE::ConcertSharedSlate::SPropertyTreeView::OverrideIsLessThan(const TSharedPtr<FPropertyNodeData> & Left,const TSharedPtr<FPropertyNodeData> & Right) const
```

AST · строки 306–319

```
308 Если (!Left->IsCategoryNode() && !Right->IsCategoryNode())
310   Возвращает EComparisonOverride::UseDefault
313 Объявляет — const TArray<TSoftObjectPtr<>>& LeftContext = Private::GetContext(*Left);
314 Объявляет — const TArray<TSoftObjectPtr<>>& RightContext = Private::GetContext(*Right);
315 Объявляет — const int32 LeftIndex = SourceEntriesForSorting.IndexOfByKey(LeftContext);
316 Объявляет — const int32 RightIndex = SourceEntriesForSorting.IndexOfByKey(RightContext);
317 Вызывает ensure(SourceEntriesForSorting.IsValidIndex(LeftIndex) && SourceEntriesForSorting.IsValidIndex(RightIndex))
318 Возвращает LeftIndex < RightIndex ? EComparisonOverride::Less : EComparisonOverride::NotLess
```

<a id="sym-149461"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideGetSearchTerms

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.cpp, строка 321 · function

```
ESearchTermResult UE::ConcertSharedSlate::SPropertyTreeView::OverrideGetSearchTerms(const TSharedPtr<FPropertyNodeData> & NodeData,TArray<FString> & InOutSearchStrings) const
```

AST · строки 321–330

```
323 Объявляет — const FCategoryMetaData* CategoryMetaData = NodeData->IsCategoryNode() ? FindCategoryMetaData(*NodeData) : nullptr;
324 Если (CategoryMetaData)
326   Вызывает CategoryMetaData->RowWidgetContent->GenerateSearchTerms(NodeData->GetCategoryData()->GetContextObjects(), InOutSearchStrings)
327   Возвращает ESearchTermResult::UseOverrideOnly
329 Возвращает ESearchTermResult::UseDefault
```

<a id="sym-149462"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 35 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::SLATE_BEGIN_ARGS(SPropertyTreeView)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-149463"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 40 · prototype

```
UE::ConcertSharedSlate::SPropertyTreeView::SLATE_EVENT(SReplicationTreeView<FPropertyData>::FCustomFilter,FilterItem)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Optional callback to do more filtering of items on top of the search bar.
```

<a id="sym-149464"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 73 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyData(const TArray<FPropertyAssignmentEntry> & Entries,bool bCanReuseExistingRowItems)
```

[Разбор связанной реализации](symbols-0150.md#sym-149441)

Комментарий исходника

```
~ Begin IPropertyTreeView Interface
```

<a id="sym-149465"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 74 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RequestRefilter() const
```

Передаёт управление TreeView->RequestRefilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает TreeView->RequestRefilter()
```

<a id="sym-149466"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 75 · function

```
void UE::ConcertSharedSlate::SPropertyTreeView::RequestResortForColumn(const FName & ColumnId)
```

Передаёт управление TreeView->RequestResortForColumn с аргументами ColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает TreeView->RequestResortForColumn(ColumnId)
```

<a id="sym-149467"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 76 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0150.md#sym-149443)

<a id="sym-149468"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 77 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SPropertyTreeView::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает SharedThis(this)
```

<a id="sym-149469"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FCategoryMetaData::FCategoryMetaData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 96 · function

```
UE::ConcertSharedSlate::SPropertyTreeView::FCategoryMetaData::FCategoryMetaData(TSharedRef<FPropertyNodeData> Node,TSharedRef<ICategoryRow> RowWidgetContent)
```

AST · строки 96–99

```
97 Инициализирует — : Node(Node) , RowWidgetContent(RowWidgetContent)
99 Пустое тело функции.
```

<a id="sym-149470"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::ShouldBuildCategories

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 130 · function

```
bool UE::ConcertSharedSlate::SPropertyTreeView::ShouldBuildCategories() const
```

Возвращает результат CreateCategoryRowDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает CreateCategoryRowDelegate.IsBound()
```

<a id="sym-149471"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 132 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshCategoryNodes(const TArray<FPropertyAssignmentEntry> & Entries,TMap<TSoftObjectPtr<>,FCategoryMetaData> & NewCategoryNodes)
```

[Разбор связанной реализации](symbols-0150.md#sym-149445)

<a id="sym-149472"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyNodes

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 133 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::RefreshPropertyNodes(const TArray<FPropertyAssignmentEntry> & Entries,TMap<FConcertPropertyChain,TArray<TSharedPtr<FPropertyNodeData>>> & NewChainToPropertyDataCache)
```

[Разбор связанной реализации](symbols-0150.md#sym-149447)

<a id="sym-149473"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 136 · prototype

```
TSharedPtr<FPropertyNodeData> UE::ConcertSharedSlate::SPropertyTreeView::FindPropertyNode(const FConcertPropertyChain & PropertyChain,TConstArrayView<TSoftObjectPtr<>> ContextObjects)
```

[Разбор связанной реализации](symbols-0150.md#sym-149448)

Комментарий исходника

```
Looks in ChainToPropertyDataCache for any a node that is referencing PropertyChain and any of ContextObjects.
```

<a id="sym-149474"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FindCategoryMetaData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 138 · function

```
FCategoryMetaData * UE::ConcertSharedSlate::SPropertyTreeView::FindCategoryMetaData(const FPropertyNodeData & Item)
```

AST · строки 138–138

```
138 Возвращает CategoryNodes.Find(Item.GetCategoryData()->GetContextObjects()[0])
```

<a id="sym-149475"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FindCategoryMetaData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 139 · function

```
const FCategoryMetaData * UE::ConcertSharedSlate::SPropertyTreeView::FindCategoryMetaData(const FPropertyNodeData & Item) const
```

AST · строки 139–139

```
139 Вызывает check(Item.IsCategoryNode())
139 Возвращает CategoryNodes.Find(Item.GetCategoryData()->GetContextObjects()[0])
```

<a id="sym-149476"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 142 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::BuildRootPropertyRowData()
```

[Разбор связанной реализации](symbols-0150.md#sym-149450)

Комментарий исходника

```
Inits RootPropertyRowData from PropertyRowData.
```

<a id="sym-149477"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::GetPropertyRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 143 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::GetPropertyRowChildren(TSharedPtr<FPropertyNodeData> ParentNodeData,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149455)

<a id="sym-149478"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::EnumerateRootProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 144 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::EnumerateRootProperties(const FCategoryData & ParentCategoryData,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149456)

<a id="sym-149479"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::EnumerateChildProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 145 · prototype

```
void UE::ConcertSharedSlate::SPropertyTreeView::EnumerateChildProperties(const FPropertyNodeData & ParentNode,TFunctionRef<void (TSharedPtr<FPropertyNodeData>)> ProcessChild) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149457)

<a id="sym-149480"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::FilterItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 148 · prototype

```
EItemFilterResult UE::ConcertSharedSlate::SPropertyTreeView::FilterItem(const FPropertyNodeData & PropertyNodeData) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149458)

Комментарий исходника

```
Filters the item according to FilterDelegate.
```

<a id="sym-149481"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 150 · prototype

```
TSharedPtr<ITableRow> UE::ConcertSharedSlate::SPropertyTreeView::OverrideRowWidget(TSharedPtr<FPropertyNodeData> NodeData,const TSharedRef<STableViewBase> & TableViewBase,const TReplicationTreeData<FPropertyNodeData>::FGenerateRowArgs & Args)
```

[Разбор связанной реализации](symbols-0150.md#sym-149459)

Комментарий исходника

```
Generates a category row if NodeData is a category.
```

<a id="sym-149482"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideIsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 156 · prototype

```
EComparisonOverride UE::ConcertSharedSlate::SPropertyTreeView::OverrideIsLessThan(const TSharedPtr<FPropertyNodeData> & Left,const TSharedPtr<FPropertyNodeData> & Right) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149460)

Комментарий исходника

```
Overrides the sort if one of the nodes is a category
```

<a id="sym-149483"></a>

## UE::ConcertSharedSlate::SPropertyTreeView::OverrideGetSearchTerms

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Property/SPropertyTreeView.h, строка 158 · prototype

```
ESearchTermResult UE::ConcertSharedSlate::SPropertyTreeView::OverrideGetSearchTerms(const TSharedPtr<FPropertyNodeData> & NodeData,TArray<FString> & InOutSearchStrings) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149461)

Комментарий исходника

```
Overrides the search terms for category nodes.
```

<a id="sym-149484"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 33 · function

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn(IObjectNameModel * OptionalNameModel,FGetObjectClass GetObjectClassDelegate)
```

AST · строки 33–113

```
35 Операция — class FLabelColumn_Object : public IObjectTreeColumn { public: FLabelColumn_Object(IObjectNameModel* OptionalNameModel, FGetObjectClass GetObjectClassDelegate) : OptionalNameModel(OptionalNameModel) , GetObjectClassDelegate(MoveTemp(GetObjectClassDelegate)) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(LabelColumnId) .DefaultLabel(LOCTEXT("LabelColumnLabel", "Label")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.LabelSize")); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { const FReplicatedObjectData& ObjectData = InArgs.RowItem.RowData; const TSoftObjectPtr<>& Object = ObjectData.GetObjectPtr(); const FSlateIcon ClassIcon = GetObjectClassDelegate.IsBound() ? DisplayUtils::GetObjectIcon(GetObjectClassDelegate.Execute(Object)) : FSlateIcon{}; return SNew(SHorizontalBox) .ToolTipText(FText::FromString(Object.ToString())) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ClassIcon.GetOptionalIcon()) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text_Lambda([this, ObjectPtr = ObjectData.GetObjectPtr()](){ return GetDisplayText(ObjectPtr); }) ]; } virtual void PopulateSearchString(const FObjectTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { const FReplicatedObjectData& ObjectData = InItem.RowData; InOutSearchStrings.Add( DisplayUtils::GetObjectDisplayText(ObjectData.GetObjectPtr(), OptionalNameModel).ToString() ); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FObjectTreeRowContext& Left, const FObjectTreeRowContext& Right) const override { return GetDisplayText(Left.RowData.GetObjectPtr()).ToString() < GetDisplayText(Right.RowData.GetObjectPtr()).ToString(); } private: IObjectNameModel* const OptionalNameModel; const FGetObjectClass GetObjectClassDelegate; FText GetDisplayText(const TSoftObjectPtr<>& ObjectPtr) const { return DisplayUtils::GetObjectDisplayText(ObjectPtr, OptionalNameModel); } }
105 Возвращает { TReplicationColumnDelegates<FObjectTreeRowContext>::FCreateColumn::CreateLambda([OptionalNameModel, GetObjectClassDelegate = MoveTemp(GetObjectClassDelegate)]() { return MakeShared<FLabelColumn_Object>(OptionalNameModel, GetObjectClassDelegate); }), LabelColumnId, { static_cast<int32>(ETopLevelColumnOrder::Label) } }
```

<a id="sym-149485"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::FLabelColumn_Object

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 39 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::FLabelColumn_Object(IObjectNameModel * OptionalNameModel,FGetObjectClass GetObjectClassDelegate)
```

AST · строки 39–42

```
40 Инициализирует — : OptionalNameModel(OptionalNameModel) , GetObjectClassDelegate(MoveTemp(GetObjectClassDelegate))
42 Пустое тело функции.
```

<a id="sym-149486"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 44 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::CreateHeaderRowArgs() const
```

AST · строки 44–49

```
46 Возвращает SHeaderRow::Column(LabelColumnId) .DefaultLabel(LOCTEXT("LabelColumnLabel", "Label")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.LabelSize"))
```

<a id="sym-149487"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 51–78

```
53 Объявляет — const FReplicatedObjectData& ObjectData = InArgs.RowItem.RowData;
54 Объявляет — const TSoftObjectPtr<>& Object = ObjectData.GetObjectPtr();
56 Объявляет — const FSlateIcon ClassIcon = GetObjectClassDelegate.IsBound() ? DisplayUtils::GetObjectIcon(GetObjectClassDelegate.Execute(Object)) : FSlateIcon{};
57 Возвращает SNew(SHorizontalBox) .ToolTipText(FText::FromString(Object.ToString())) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ClassIcon.GetOptionalIcon()) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text_Lambda([this, ObjectPtr = ObjectData.GetObjectPtr()](){ return GetDisplayText(ObjectPtr); }) ]
```

<a id="sym-149488"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget::__anon86975cba0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 75 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget::__anon86975cba0102()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [HighlightText = InArgs.HighlightText]
75 Возвращает *HighlightText
```

<a id="sym-149489"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget::__anon86975cba0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 76 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GenerateColumnWidget::__anon86975cba0202()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this, ObjectPtr = ObjectData.GetObjectPtr()]
76 Возвращает GetDisplayText(ObjectPtr)
```

<a id="sym-149490"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 80 · function

```
void UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::PopulateSearchString(const FObjectTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 80–86

```
82 Объявляет — const FReplicatedObjectData& ObjectData = InItem.RowData;
83 Вызывает InOutSearchStrings.Add( DisplayUtils::GetObjectDisplayText(ObjectData.GetObjectPtr(), OptionalNameModel).ToString() )
```

<a id="sym-149491"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 88 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-149492"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 89 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::IsLessThan(const FObjectTreeRowContext & Left,const FObjectTreeRowContext & Right) const
```

AST · строки 89–92

```
91 Возвращает GetDisplayText(Left.RowData.GetObjectPtr()).ToString() < GetDisplayText(Right.RowData.GetObjectPtr()).ToString()
```

<a id="sym-149493"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 99 · function

```
FText UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::FLabelColumn_Object::GetDisplayText(const TSoftObjectPtr<> & ObjectPtr) const
```

Возвращает результат DisplayUtils::GetObjectDisplayText с аргументами ObjectPtr, OptionalNameModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает DisplayUtils::GetObjectDisplayText(ObjectPtr, OptionalNameModel)
```

<a id="sym-149494"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::__anon86975cba0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 107 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn::__anon86975cba0302()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [OptionalNameModel, GetObjectClassDelegate = MoveTemp(GetObjectClassDelegate)]
108 Возвращает MakeShared<FLabelColumn_Object>(OptionalNameModel, GetObjectClassDelegate)
```

<a id="sym-149495"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 115 · function

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn(FGetObjectClass GetObjectClassDelegate)
```

AST · строки 115–176

```
117 Операция — class FTypeColumn_Object : public IObjectTreeColumn { public: FTypeColumn_Object(FGetObjectClass GetObjectClassDelegate) : GetObjectClassDelegate(MoveTemp(GetObjectClassDelegate)) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(TypeColumnId) .DefaultLabel(LOCTEXT("TypeColumnLabel", "Type")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.TypeWidth")); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { const FSoftClassPath Class = GetClass(InArgs.RowItem.RowData.GetObjectPtr()); return SNew(SBox) .Padding(8, 0, 0, 0) // So the type name text is aligned with the header column text [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(DisplayUtils::GetObjectTypeText(Class)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]; } virtual void PopulateSearchString(const FObjectTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { const FSoftClassPath Class = GetClass(InItem.RowData.GetObjectPtr()); InOutSearchStrings.Add(DisplayUtils::GetObjectTypeText(Class).ToString()); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FObjectTreeRowContext& Left, const FObjectTreeRowContext& Right) const override { const FSoftClassPath LeftClass = GetClass(Left.RowData.GetObjectPtr()); const FSoftClassPath RightClass = GetClass(Right.RowData.GetObjectPtr()); return DisplayUtils::GetObjectTypeText(LeftClass).ToString() < DisplayUtils::GetObjectTypeText(RightClass).ToString(); } private: const FGetObjectClass GetObjectClassDelegate; FSoftClassPath GetClass(const TSoftObjectPtr<>& Object) const { return GetObjectClassDelegate.Execute(Object); } }
167 Вызывает check(GetObjectClassDelegate.IsBound())
168 Возвращает { TReplicationColumnDelegates<FObjectTreeRowContext>::FCreateColumn::CreateLambda([GetObjectClassDelegate = MoveTemp(GetObjectClassDelegate)]() { return MakeShared<FTypeColumn_Object>(GetObjectClassDelegate); }), TypeColumnId, { static_cast<int32>(ETopLevelColumnOrder::Type) } }
```

<a id="sym-149496"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::FTypeColumn_Object

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 121 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::FTypeColumn_Object(FGetObjectClass GetObjectClassDelegate)
```

AST · строки 121–123

```
122 Инициализирует — : GetObjectClassDelegate(MoveTemp(GetObjectClassDelegate))
123 Пустое тело функции.
```

<a id="sym-149497"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 125 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::CreateHeaderRowArgs() const
```

AST · строки 125–130

```
127 Возвращает SHeaderRow::Column(TypeColumnId) .DefaultLabel(LOCTEXT("TypeColumnLabel", "Type")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.TypeWidth"))
```

<a id="sym-149498"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 132 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 132–143

```
134 Объявляет — const FSoftClassPath Class = GetClass(InArgs.RowItem.RowData.GetObjectPtr());
135 Возвращает SNew(SBox) .Padding(8, 0, 0, 0) // So the type name text is aligned with the header column text [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(DisplayUtils::GetObjectTypeText(Class)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-149499"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GenerateColumnWidget::__anon86975cba0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 139 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GenerateColumnWidget::__anon86975cba0402()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [HighlightText = InArgs.HighlightText]
139 Возвращает *HighlightText
```

<a id="sym-149500"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 145 · function

```
void UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::PopulateSearchString(const FObjectTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 145–149

```
147 Объявляет — const FSoftClassPath Class = GetClass(InItem.RowData.GetObjectPtr());
148 Вызывает InOutSearchStrings.Add(DisplayUtils::GetObjectTypeText(Class).ToString())
```

<a id="sym-149501"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 151 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-149502"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 152 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::IsLessThan(const FObjectTreeRowContext & Left,const FObjectTreeRowContext & Right) const
```

AST · строки 152–158

```
154 Объявляет — const FSoftClassPath LeftClass = GetClass(Left.RowData.GetObjectPtr());
155 Объявляет — const FSoftClassPath RightClass = GetClass(Right.RowData.GetObjectPtr());
156 Возвращает DisplayUtils::GetObjectTypeText(LeftClass).ToString() < DisplayUtils::GetObjectTypeText(RightClass).ToString()
```

<a id="sym-149503"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GetClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 164 · function

```
FSoftClassPath UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::FTypeColumn_Object::GetClass(const TSoftObjectPtr<> & Object) const
```

Возвращает результат GetObjectClassDelegate.Execute с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает GetObjectClassDelegate.Execute(Object)
```

<a id="sym-149504"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::__anon86975cba0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 170 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn::__anon86975cba0502()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [GetObjectClassDelegate = MoveTemp(GetObjectClassDelegate)]
171 Возвращает MakeShared<FTypeColumn_Object>(GetObjectClassDelegate)
```

<a id="sym-149505"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 178 · function

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn(const IReplicationStreamModel & Model,ENumPropertiesFlags Flags)
```

AST с фрагментами · строки 178–264

```
180 Операция — class FNumPropertiesColumn_Object : public IObjectTreeColumn { public: FNumPropertiesColumn_Object(const IReplicationStreamModel& Model UE_LIFETIMEBOUND, ENumPropertiesFlags Flags) : Model(Model) , Flags(Flags) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(NumPropertiesColumnId) .DefaultLabel(LOCTEXT("NumPropertyColumnLabel", "# Properties")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.NumPropertiesSize")); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { return SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text_Raw(this, &FNumPropertiesColumn_Object::GetDisplayText, InArgs.RowItem.RowData.GetObjectPath()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]; } virtual void PopulateSearchString(const FObjectTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { InOutSearchStrings.Add( FString::FromInt(GetNumProperties(InItem.RowData.GetObjectPath())) ); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FObjectTreeRowContext& Left, const FObjectTreeRowContext& Right) const override { return GetNumProperties(Left.RowData.GetObjectPath()) < GetNumProperties(Right.RowData.GetObjectPath()); } private: const IReplicationStreamModel& Model; const ENumPropertiesFlags Flags; FText GetDisplayText(FSoftObjectPath ObjectPath) const { return FText::AsNumber(GetNumProperties(ObjectPath)); } uint32 GetNumProperties(const FSoftObjectPath& ObjectPath) const { const uint32 ObjectProperties = Model.GetNumProperties(ObjectPath); const bool bCountSubobjects = EnumHasAnyFlags(Flags, ENumPropertiesFlags::IncludeSubobjectCounts); if (!bCountSubobjects) { return ObjectProperties; } uint32 NumSubobjectProperties = 0; Model.ForEachSubobject(ObjectPath, [this, &NumSubobjectProperties](const FSoftObjectPath& Child) { NumSubobjectProperties += Model.GetNumProperties(Child); return EBreakBehavior::Continue; }); return ObjectProperties + NumSubobjectProperties; } }
256 Возвращает { TReplicationColumnDelegates<FObjectTreeRowContext>::FCreateColumn::CreateLambda([&Model, Flags]() { return MakeShared<FNumPropertiesColumn_Object>(Model, Flags); }), NumPropertiesColumnId, { static_cast<int32>(ETopLevelColumnOrder::NumProperties) } }
```

<a id="sym-149506"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::FNumPropertiesColumn_Object

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 184 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::FNumPropertiesColumn_Object(const IReplicationStreamModel & Model UE_LIFETIMEBOUND,ENumPropertiesFlags Flags)
```

AST · строки 184–187

```
185 Инициализирует — : Model(Model) , Flags(Flags)
187 Пустое тело функции.
```

<a id="sym-149507"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 189 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::CreateHeaderRowArgs() const
```

AST · строки 189–194

```
191 Возвращает SHeaderRow::Column(NumPropertiesColumnId) .DefaultLabel(LOCTEXT("NumPropertyColumnLabel", "# Properties")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Object.NumPropertiesSize"))
```

<a id="sym-149508"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 196 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 196–210

```
198 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text_Raw(this, &FNumPropertiesColumn_Object::GetDisplayText, InArgs.RowItem.RowData.GetObjectPath()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-149509"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GenerateColumnWidget::__anon86975cba0602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 206 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GenerateColumnWidget::__anon86975cba0602()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [HighlightText = InArgs.HighlightText]
206 Возвращает *HighlightText
```

<a id="sym-149510"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 212 · function

```
void UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::PopulateSearchString(const FObjectTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 212–217

```
214 Вызывает InOutSearchStrings.Add( FString::FromInt(GetNumProperties(InItem.RowData.GetObjectPath())) )
```

<a id="sym-149511"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 219 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–219

```
219 Возвращает true
```

<a id="sym-149512"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 220 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::IsLessThan(const FObjectTreeRowContext & Left,const FObjectTreeRowContext & Right) const
```

AST · строки 220–223

```
222 Возвращает GetNumProperties(Left.RowData.GetObjectPath()) < GetNumProperties(Right.RowData.GetObjectPath())
```

<a id="sym-149513"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 230 · function

```
FText UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetDisplayText(FSoftObjectPath ObjectPath) const
```

AST · строки 230–233

```
232 Возвращает FText::AsNumber(GetNumProperties(ObjectPath))
```

<a id="sym-149514"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 235 · function

```
uint32 UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetNumProperties(const FSoftObjectPath & ObjectPath) const
```

AST · строки 235–253

```
237 Объявляет — const uint32 ObjectProperties = Model.GetNumProperties(ObjectPath);
239 Объявляет — const bool bCountSubobjects = EnumHasAnyFlags(Flags, ENumPropertiesFlags::IncludeSubobjectCounts);
240 Если (!bCountSubobjects)
242   Возвращает ObjectProperties
245 Объявляет — uint32 NumSubobjectProperties = 0;
246 Вызывает Model.ForEachSubobject(ObjectPath, [this, &NumSubobjectProperties](const FSoftObjectPath& Child) { NumSubobjectProperties += Model.GetNumProperties(Child); return EBreakBehavior::Continue; })
252 Возвращает ObjectProperties + NumSubobjectProperties
```

<a id="sym-149515"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetNumProperties::__anon86975cba0702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 247 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::FNumPropertiesColumn_Object::GetNumProperties::__anon86975cba0702(const FSoftObjectPath& Child)
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [this, &NumSubobjectProperties]
248 Обновляет NumSubobjectProperties операцией += с Model.GetNumProperties(Child)
249 Возвращает EBreakBehavior::Continue
```

<a id="sym-149516"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::__anon86975cba0802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 258 · function

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn::__anon86975cba0802()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [&Model, Flags]
259 Возвращает MakeShared<FNumPropertiesColumn_Object>(Model, Flags)
```

<a id="sym-149517"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 276 · function

```
FPropertyColumnEntry UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn()
```

AST с фрагментами · строки 276–340

```
278 Операция — class FLabelColumn_Property : public IPropertyTreeColumn { public: virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(LabelColumnId) .DefaultLabel(LOCTEXT("LabelColumnLabel", "Label")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Property.LabelSize")); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { const FPropertyData& PropertyData = InArgs.RowItem.RowData; return SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(DisplayUtils::GetPropertyDisplayText(PropertyCache, PropertyData.GetProperty(), ResolveOrLoadClass(PropertyData))); } virtual void PopulateSearchString(const FPropertyTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { const FPropertyData& PropertyData = InItem.RowData; FString DisplayString = DisplayUtils::GetPropertyDisplayString(PropertyCache, InItem.RowData.GetProperty(), ResolveOrLoadClass(PropertyData)); InOutSearchStrings.Emplace(MoveTemp(DisplayString)); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FPropertyTreeRowContext& Left, const FPropertyTreeRowContext& Right) const override { SCOPED_CONCERT_TRACE(IsLess_ReplicationLabel) return DisplayUtils::GetPropertyDisplayString(PropertyCache, Left.RowData.GetProperty(), ResolveOrLoadClass(Left.RowData)) < DisplayUtils::GetPropertyDisplayString(PropertyCache, Right.RowData.GetProperty(), ResolveOrLoadClass(Right.RowData)); } private: /** * Maps FConcertPropertyChain to FProperty. * * This improves GetPropertyDisplayString performance. * This reduced time spent by ~75% when doing a full tree refresh. * * Mutable because the cache may be mutated but it does not inheritently change the state of this object. */ mutable ConcertSyncCore::PropertyChain::FPropertyResolutionCache PropertyCache; static UClass* ResolveOrLoadClass(const FPropertyData& PropertyData) { SCOPED_CONCERT_TRACE(ResolveOrLoadClass); return PropertyData.GetOwningClassPtr().LoadSynchronous(); } }
332 Возвращает { TReplicationColumnDelegates<FPropertyTreeRowContext>::FCreateColumn::CreateLambda([]() { return MakeShared<FLabelColumn_Property>(); }), LabelColumnId, { static_cast<int32>(EReplicationPropertyColumnOrder::Label) } }
```

<a id="sym-149518"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 282 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::CreateHeaderRowArgs() const
```

AST · строки 282–287

```
284 Возвращает SHeaderRow::Column(LabelColumnId) .DefaultLabel(LOCTEXT("LabelColumnLabel", "Label")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Property.LabelSize"))
```

<a id="sym-149519"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 289 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 289–296

```
291 Объявляет — const FPropertyData& PropertyData = InArgs.RowItem.RowData;
292 Возвращает SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(DisplayUtils::GetPropertyDisplayText(PropertyCache, PropertyData.GetProperty(), ResolveOrLoadClass(PropertyData)))
```

<a id="sym-149520"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::GenerateColumnWidget::__anon86975cba0902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 294 · function

```
UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::GenerateColumnWidget::__anon86975cba0902()
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [HighlightText = InArgs.HighlightText]
294 Возвращает *HighlightText
```

<a id="sym-149521"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 298 · function

```
void UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::PopulateSearchString(const FPropertyTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 298–303

```
300 Объявляет — const FPropertyData& PropertyData = InItem.RowData;
301 Объявляет — FString DisplayString = DisplayUtils::GetPropertyDisplayString(PropertyCache, InItem.RowData.GetProperty(), ResolveOrLoadClass(PropertyData));
302 Вызывает InOutSearchStrings.Emplace(MoveTemp(DisplayString))
```

<a id="sym-149522"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 305 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-149523"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 306 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::IsLessThan(const FPropertyTreeRowContext & Left,const FPropertyTreeRowContext & Right) const
```

AST с фрагментами · строки 306–311

```
308 Вызывает SCOPED_CONCERT_TRACE(IsLess_ReplicationLabel)
309 Возвращает DisplayUtils::GetPropertyDisplayString(PropertyCache, Left.RowData.GetProperty(), ResolveOrLoadClass(Left.RowData)) < DisplayUtils::GetPropertyDisplayString(PropertyCache, Right.RowData.GetProperty(), ResolveOrLoadClass(Right.RowData))
```

<a id="sym-149524"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::ResolveOrLoadClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 325 · function

```
UClass * UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::FLabelColumn_Property::ResolveOrLoadClass(const FPropertyData & PropertyData)
```

AST · строки 325–329

```
327 Вызывает SCOPED_CONCERT_TRACE(ResolveOrLoadClass)
328 Возвращает PropertyData.GetOwningClassPtr().LoadSynchronous()
```

<a id="sym-149525"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::__anon86975cba0a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 334 · function

```
UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn::__anon86975cba0a02()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — []
335 Возвращает MakeShared<FLabelColumn_Property>()
```

<a id="sym-149526"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 342 · function

```
FPropertyColumnEntry UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn()
```

AST с фрагментами · строки 342–399

```
344 Операция — class FTypeColumn_Property : public IPropertyTreeColumn { public: virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(TypeColumnId) .DefaultLabel(LOCTEXT("TypeColumnLabel", "Type")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Property.TypeSize")); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { const FPropertyData& PropertyData = InArgs.RowItem.RowData; return SNew(SBox) .Padding(8, 0, 0, 0) // So the type name text is aligned with the header column text [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(GetDisplayText(InArgs.RowItem.RowData)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]; } virtual void PopulateSearchString(const FPropertyTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { InOutSearchStrings.Add(GetDisplayText(InItem.RowData).ToString()); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FPropertyTreeRowContext& Left, const FPropertyTreeRowContext& Right) const override { SCOPED_CONCERT_TRACE(IsLess_ReplicationType) return GetDisplayText(Left.RowData).ToString() < GetDisplayText(Right.RowData).ToString(); } private: static FText GetDisplayText(const FPropertyData& Args) { UClass* Class = Args.GetOwningClassPtr().LoadSynchronous(); const FProperty* Property = Class ? ConcertSyncCore::PropertyChain::ResolveProperty(*Class, Args.GetProperty()) : nullptr; return Property ? FText::FromString(Property->GetCPPType()) : LOCTEXT("Unknown", "Unknown"); } }
391 Возвращает { TReplicationColumnDelegates<FPropertyTreeRowContext>::FCreateColumn::CreateLambda([]() { return MakeShared<FTypeColumn_Property>(); }), TypeColumnId, { static_cast<int32>(EReplicationPropertyColumnOrder::Type) } }
```

<a id="sym-149527"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 348 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::CreateHeaderRowArgs() const
```

AST · строки 348–353

```
350 Возвращает SHeaderRow::Column(TypeColumnId) .DefaultLabel(LOCTEXT("TypeColumnLabel", "Type")) .FillWidth(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Property.TypeSize"))
```

<a id="sym-149528"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 355 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 355–367

```
357 Объявляет — const FPropertyData& PropertyData = InArgs.RowItem.RowData;
358 Возвращает SNew(SBox) .Padding(8, 0, 0, 0) // So the type name text is aligned with the header column text [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(TAttribute<FText>::CreateLambda([HighlightText = InArgs.HighlightText](){ return *HighlightText; })) .Text(GetDisplayText(InArgs.RowItem.RowData)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-149529"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GenerateColumnWidget::__anon86975cba0b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 363 · function

```
UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GenerateColumnWidget::__anon86975cba0b02()
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [HighlightText = InArgs.HighlightText]
363 Возвращает *HighlightText
```

<a id="sym-149530"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 369 · function

```
void UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::PopulateSearchString(const FPropertyTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 369–372

```
371 Вызывает InOutSearchStrings.Add(GetDisplayText(InItem.RowData).ToString())
```

<a id="sym-149531"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 374 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 374–374

```
374 Возвращает true
```

<a id="sym-149532"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 375 · function

```
bool UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::IsLessThan(const FPropertyTreeRowContext & Left,const FPropertyTreeRowContext & Right) const
```

AST с фрагментами · строки 375–379

```
377 Вызывает SCOPED_CONCERT_TRACE(IsLess_ReplicationType)
378 Возвращает GetDisplayText(Left.RowData).ToString() < GetDisplayText(Right.RowData).ToString()
```

<a id="sym-149533"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 383 · function

```
FText UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::FTypeColumn_Property::GetDisplayText(const FPropertyData & Args)
```

AST · строки 383–388

```
385 Объявляет — UClass* Class = Args.GetOwningClassPtr().LoadSynchronous();
386 Объявляет — const FProperty* Property = Class ? ConcertSyncCore::PropertyChain::ResolveProperty(*Class, Args.GetProperty()) : nullptr;
387 Возвращает Property ? FText::FromString(Property->GetCPPType()) : LOCTEXT("Unknown", "Unknown")
```

<a id="sym-149534"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::__anon86975cba0c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/SelectionViewerColumns.cpp, строка 393 · function

```
UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn::__anon86975cba0c02()
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — []
394 Возвращает MakeShared<FTypeColumn_Property>()
```

<a id="sym-149535"></a>

## UE::ConcertSharedSlate::SReplicationColumnRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationColumnRow.h, строка 33 · function

```
UE::ConcertSharedSlate::SReplicationColumnRow::SLATE_BEGIN_ARGS(SReplicationColumnRow)
```

AST · строки 33–35

```
34 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"))
35 Пустое тело функции.
```

<a id="sym-149536"></a>

## UE::ConcertSharedSlate::SReplicationColumnRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationColumnRow.h, строка 37 · function

```
UE::ConcertSharedSlate::SReplicationColumnRow::SLATE_ARGUMENT(TSharedPtr<FText>,HighlightText)
```

Границы Ctags · строки 37–78

```
65 Записывает в ColumnGetterDelegate значение InArgs._ColumnGetter
66 Записывает в OverrideColumnWidgetDelegate значение InArgs._OverrideColumnWidget
67 Записывает в GetHoveredRowContent значение InArgs._GetHoveredRowContent
68 Записывает в HighlightText значение InArgs._HighlightText
69 Записывает в RowData значение InArgs._RowData
70 Записывает в ExpandableColumnLabel значение InArgs._ExpandableColumnLabel
72 Операция — using FTableRowArgs = typename STableRow<TSharedPtr<TListItemType>>::FArguments;
73 Вызывает SMultiColumnTableRow<TSharedPtr<TListItemType>>::Construct( FTableRowArgs() .Style(InArgs._Style), InOwner )
```

<a id="sym-149537"></a>

## UE::ConcertSharedSlate::SReplicationColumnRow::ConstructChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationColumnRow.h, строка 80 · function

```
void UE::ConcertSharedSlate::SReplicationColumnRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 80–114

```
82 Вызывает Super::ConstructChildren(InOwnerTableMode, InPadding, InContent)
84 Если (GetHoveredRowContent.IsBound())
86   Объявляет — const auto[HoverContent, HAlign] = GetHoveredRowContent.Execute(RowData);
87   Операция — this->ChildSlot [ SNew(SOverlay) // Generated columns +SOverlay::Slot() [ this->ChildSlot.GetWidget() ] // Hovered overlay +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign) [ SNew(SBox) .Visibility_Lambda([this](){ return this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) [ HoverContent ] ] ] ]
```

<a id="sym-149538"></a>

## UE::ConcertSharedSlate::SReplicationColumnRow::ConstructChildren::__anon4ced14380102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationColumnRow.h, строка 106 · function

```
UE::ConcertSharedSlate::SReplicationColumnRow::ConstructChildren::__anon4ced14380102()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-149539"></a>

## UE::ConcertSharedSlate::SReplicationColumnRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationColumnRow.h, строка 117 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 117–167

```
119 Объявляет — const TSharedPtr<SWidget> ColumnOverride = OverrideColumnWidgetDelegate.IsBound() ? OverrideColumnWidgetDelegate.Execute(ColumnName, *RowData.Get()) : nullptr;
122 Если (ColumnOverride)
124   Возвращает ColumnOverride.ToSharedRef()
127 Объявляет — TSharedPtr<IReplicationTreeColumn<TListItemType>> Column = ColumnGetterDelegate.Execute(ColumnName);
127 Вызывает ensure(Column)
128 Если (!Column)
130   Возвращает SNullWidget::NullWidget
133 Объявляет — const TSharedRef<SWidget> ColumnWidget = Column->GenerateColumnWidget({ HighlightText, *RowData.Get() });
134 Объявляет — const bool bNeedsExpanderArrow = ColumnName == ExpandableColumnLabel;
135 Если (!bNeedsExpanderArrow)
137   Возвращает SNew(SBox) // Enforce all items to be the same size so it is more consistent with other places, like the SSceneOutliner .MaxDesiredHeight(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Tree.RowHeight")) .VAlign(VAlign_Center) [ ColumnWidget ]
146 Возвращает SNew(SBox) // Enforce all items to be the same size so it is more consistent with other places, like the SSceneOutliner .MaxDesiredHeight(FConcertFrontendStyle::Get()->GetFloat("Concert.Replication.Tree.RowHeight")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SReplicationColumnRow::SharedThis(this)) .IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ColumnWidget ] ]
```

<a id="sym-149540"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 69 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_OneParam(FDeleteItems,const TArray<TSharedPtr<TItemType>> & SelectedItems)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FDeleteItems,const TArray<TSharedPtr<TItemType>> & SelectedItems). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-149541"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 70 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-149542"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 75 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_OneParam(EItemFilterResult,FCustomFilter,const TItemType & Item)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (EItemFilterResult,FCustomFilter,const TItemType & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-149543"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 76 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_TwoParams(EComparisonOverride,FIsLessThanOverride,const TSharedPtr<TItemType> & Left,const TSharedPtr<TItemType> & Right)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (EComparisonOverride,FIsLessThanOverride,const TSharedPtr<TItemType> & Left,const TSharedPtr<TItemType> & Right). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-149544"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 77 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_TwoParams(FGetItemChildren,TSharedPtr<TItemType> Item,TFunctionRef<void (TSharedPtr<TItemType>)> ProcessChild)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetItemChildren,TSharedPtr<TItemType> Item,TFunctionRef<void (TSharedPtr<TItemType>)> ProcessChild). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-149545"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 78 · prototype

```
UE::ConcertSharedSlate::SReplicationTreeView::DECLARE_DELEGATE_RetVal_TwoParams(ESearchTermResult,FGetSearchTermsOverride,const TSharedPtr<TItemType> & Item,TArray<FString> & InOutSearchTerms)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (ESearchTermResult,FGetSearchTermsOverride,const TSharedPtr<TItemType> & Item,TArray<FString> & InOutSearchTerms). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-149546"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 86 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::SLATE_BEGIN_ARGS(SReplicationTreeView<TItemType>)
```

AST · строки 86–90

```
87 Инициализирует — : _HeaderRowVisibility(EVisibility::Visible) , _SelectionMode(ESelectionMode::Single) , _RowStyle(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"))
90 Пустое тело функции.
```

<a id="sym-149547"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 92 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::SLATE_ARGUMENT(TArray<TSharedPtr<TItemType>> *,RootItemsSource)
```

Границы Ctags · строки 92–247

```
152 Записывает в AllRootItems значение InArgs._RootItemsSource
153 Вызывает check(AllRootItems)
155 Записывает в OnGetChildrenDelegate значение InArgs._OnGetChildren
156 Записывает в OnDeleteItemsDelegate значение InArgs._OnDeleteItems
157 Записывает в CustomFilterDelegate значение InArgs._FilterItem
158 Записывает в GetHoveredRowContentDelegate значение InArgs._GetHoveredRowContent
159 Записывает в OverrideColumnWidgetDelegate значение InArgs._OverrideColumnWidget
160 Записывает в OverrideRowWidgetDelegate значение InArgs._OverrideRowWidget
161 Записывает в OverrideIsLessThanDelegate значение InArgs._OverrideIsLessThan
162 Записывает в OverrideGetSearchTerms значение InArgs._OverrideGetSearchTerms
163 Записывает в ExpandableColumnId значение InArgs._ExpandableColumnLabel
164 Записывает в RowStyle значение InArgs._RowStyle
166 Записывает в SearchText значение MakeShared<FText>()
167 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const TSharedPtr<TItemType>&>>( TTextFilter<const TSharedPtr<TItemType>&>::FItemToStringArray::CreateSP(this, &SReplicationTreeView::PopulateSearchStrings) )
170 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SReplicationTreeView::RequestRefilter)
172 Операция — ChildSlot [ SNew(SVerticalBox) // Search +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1.f) .AutoWidth() [ InArgs._LeftOfSearchBar.Widget ] +SHorizontalBox::Slot() .Padding(1.f) .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search...")) .OnTextChanged(this, &SReplicationTreeView::OnSearchTextChanged) .OnTextCommitted(this, &SReplicationTreeView::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .Padding(1.f) .AutoWidth() [ InArgs._RightOfSearchBar.Widget ] ] // Optional slot between search bar and table, e.g. for an external SBasicFilterBar +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ InArgs._RowBelowSearchBar.Widget ] // Table row +SVerticalBox::Slot() .Padding(1.f) .FillHeight(1.f) [ SNew(SScrollBox) +SScrollBox::Slot() .FillSize(1.f) [ CreateTreeView(InArgs) ] ] ]
231 Если (!InArgs._PrimarySort.SortedColumnId.IsNone())
233   Вызывает SetPrimarySortMode( InArgs._PrimarySort.SortedColumnId, // In case None was specified by accident, use good defaults or no sorting will occur InArgs._PrimarySort.SortMode == EColumnSortMode::None ? EColumnSortMode::Ascending : InArgs._PrimarySort.SortMode )
239 Если (!InArgs._SecondarySort.SortedColumnId.IsNone())
241   Вызывает SetSecondarySortMode( InArgs._SecondarySort.SortedColumnId, // In case None was specified by accident, use good defaults or no sorting will occur InArgs._SecondarySort.SortMode == EColumnSortMode::None ? EColumnSortMode::Ascending : InArgs._SecondarySort.SortMode )
```

<a id="sym-149548"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 249 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::RequestRefilter()
```

AST · строки 249–253

```
251 Записывает в bFilterChanged значение true
252 Записывает в bRequestedSort значение true
```

<a id="sym-149549"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::RequestResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 254 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::RequestResort()
```

Выполняет присваивание bRequestedSort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в bRequestedSort значение true
```

<a id="sym-149550"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 260 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::RequestResortForColumn(const FName & ColumnId)
```

AST · строки 260–266

```
262 Если (PrimarySortInfo.SortedColumnId == ColumnId || SecondarySortInfo.SortedColumnId == ColumnId)
264   Вызывает RequestResort()
```

<a id="sym-149551"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SetPrimarySortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 268 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::SetPrimarySortMode(FName SortedColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 268–281

```
270 Объявляет — const TSharedPtr<IReplicationTreeColumn<TItemType>> Column = FindColumnByName(SortedColumnId);
271 Если (ensureAlways(Column && Column->CanBeSorted()))
273   Записывает в PrimarySortInfo значение { SortedColumnId, SortMode }
275   Если (SortedColumnId == SecondarySortInfo.SortedColumnId)
277     Записывает в SecondarySortInfo.SortedColumnId значение FName()
278     Записывает в SecondarySortInfo.SortMode значение EColumnSortMode::None
```

<a id="sym-149552"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SetSecondarySortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 282 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::SetSecondarySortMode(FName SortedColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 282–300

```
284 Если (!PrimarySortInfo.IsValid())
286   Вызывает SetPrimarySortMode(SortedColumnId, SortMode)
287   Завершает вызов без значения
290 Если (PrimarySortInfo.SortedColumnId == SortedColumnId)
292   Завершает вызов без значения
295 Объявляет — const TSharedPtr<IReplicationTreeColumn<TItemType>> Column = FindColumnByName(SortedColumnId);
296 Если (ensure(Column && Column->CanBeSorted()))
298   Записывает в SecondarySortInfo значение { SortedColumnId, SortMode }
```

<a id="sym-149553"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SetSelectedItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 302 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::SetSelectedItems(const TArray<TSharedPtr<TItemType>> & ObjectsToSelect,bool bIsSelected)
```

AST · строки 302–306

```
304 Вызывает TreeView->ClearSelection()
305 Вызывает TreeView->SetItemSelection(ObjectsToSelect, bIsSelected)
```

<a id="sym-149554"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::SetExpandedItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 307 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::SetExpandedItems(const TArray<TSharedPtr<TItemType>> & ObjectsToSelect,bool bIsExpanded)
```

AST · строки 307–313

```
309 Перебор — for (TSharedPtr<TItemType> Item : ObjectsToSelect)
311   Вызывает TreeView->SetItemExpansion(Item, bIsExpanded)
```

<a id="sym-149555"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::RequestScrollIntoView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 315 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::RequestScrollIntoView(const TSharedPtr<TItemType> & Item)
```

Передаёт управление TreeView->RequestScrollIntoView с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает TreeView->RequestScrollIntoView(Item)
```

<a id="sym-149556"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetSelectedItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 320 · function

```
TArray<TSharedPtr<TItemType>> UE::ConcertSharedSlate::SReplicationTreeView::GetSelectedItems() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-149557"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetFilteredRootItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 321 · function

```
const TArray<TSharedPtr<TItemType>> & UE::ConcertSharedSlate::SReplicationTreeView::GetFilteredRootItems() const
```

Границы Ctags · строки 321–321

```
321 Возвращает FilteredRootItems
```

<a id="sym-149558"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetHighlightText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 322 · function

```
const FText & UE::ConcertSharedSlate::SReplicationTreeView::GetHighlightText() const
```

Границы Ctags · строки 322–322

```
322 Возвращает *SearchText
```

<a id="sym-149559"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 324 · prototype

```
FReply UE::ConcertSharedSlate::SReplicationTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149581)

<a id="sym-149560"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 325 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149582)

<a id="sym-149561"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 399 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149583)

Комментарий исходника

```
STreeView creation
```

<a id="sym-149562"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 400 · prototype

```
TSharedRef<SHeaderRow> UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149588)

<a id="sym-149563"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnGenerateRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 401 · prototype

```
TSharedRef<ITableRow> UE::ConcertSharedSlate::SReplicationTreeView::OnGenerateRowWidget(TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149590)

<a id="sym-149564"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 402 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren(TSharedPtr<TItemType> Item,TArray<TSharedPtr<TItemType>> & OutChildren)
```

[Разбор связанной реализации](symbols-0150.md#sym-149591)

<a id="sym-149565"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortPriority

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 405 · prototype

```
EColumnSortPriority::Type UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortPriority(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149593)

Комментарий исходника

```
Sorting callbacks
```

<a id="sym-149566"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 406 · prototype

```
EColumnSortMode::Type UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149594)

<a id="sym-149567"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 407 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0150.md#sym-149595)

<a id="sym-149568"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 410 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149596)

Комментарий исходника

```
Searching callbacks
```

<a id="sym-149569"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 411 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0150.md#sym-149597)

<a id="sym-149570"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 419 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::PopulateSearchStrings(const TSharedPtr<TItemType> & Item,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-0150.md#sym-149598)

<a id="sym-149571"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 420 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters()
```

[Разбор связанной реализации](symbols-0150.md#sym-149599)

<a id="sym-149572"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 421 · prototype

```
EFilterResult UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive(const TSharedPtr<TItemType> & Item,TSet<TSharedPtr<TItemType>> & FilteredItemsToShow)
```

[Разбор связанной реализации](symbols-0150.md#sym-149601)

<a id="sym-149573"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 422 · prototype

```
EItemFilterResult UE::ConcertSharedSlate::SReplicationTreeView::PassesFilters(const TSharedPtr<TItemType> & Item)
```

[Разбор связанной реализации](symbols-0150.md#sym-149603)

<a id="sym-149574"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CleanseItemMetaData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 425 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::CleanseItemMetaData()
```

[Разбор связанной реализации](symbols-0150.md#sym-149604)

Комментарий исходника

```
Called after RootItems has changed. Removes all invalidated ItemMetaData entries
```

<a id="sym-149575"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ReapplyExpansionStates

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 427 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::ReapplyExpansionStates()
```

[Разбор связанной реализации](symbols-0150.md#sym-149605)

Комментарий исходника

```
Applies the cached expansion states to all items
```

<a id="sym-149576"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 429 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged(TSharedPtr<TItemType> Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0150.md#sym-149606)

Комментарий исходника

```
Callback into tree view when expansion state is changed.
```

<a id="sym-149577"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::IsSearching

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 432 · function

```
bool UE::ConcertSharedSlate::SReplicationTreeView::IsSearching() const
```

AST · строки 432–432

```
432 Возвращает !SearchTextFilter->GetRawFilterText().IsEmpty()
```

<a id="sym-149578"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Resort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 435 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::Resort()
```

[Разбор связанной реализации](symbols-0150.md#sym-149608)

Комментарий исходника

```
Sorting
```

<a id="sym-149579"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Sort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 436 · prototype

```
void UE::ConcertSharedSlate::SReplicationTreeView::Sort(TArray<TSharedPtr<TItemType>> & Items)
```

[Разбор связанной реализации](symbols-0150.md#sym-149609)

<a id="sym-149580"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::FindColumnByName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 437 · prototype

```
TSharedPtr<IReplicationTreeColumn<TItemType>> UE::ConcertSharedSlate::SReplicationTreeView::FindColumnByName(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149612)

<a id="sym-149581"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 441 · function

```
FReply UE::ConcertSharedSlate::SReplicationTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 441–450

```
443 Если (InKeyEvent.GetKey() == EKeys::Delete && OnDeleteItemsDelegate.IsBound())
445   Вызывает OnDeleteItemsDelegate.Execute(TreeView->GetSelectedItems())
446   Возвращает FReply::Handled()
449 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-149582"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 453 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 453–468

```
455 Вызывает SCOPED_CONCERT_TRACE(TickReplicationTree)
457 Если (bFilterChanged)
459   Вызывает ReapplyFilters()
462 Если (bRequestedSort)
464   Вызывает Resort()
467 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-149583"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 471 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView(const FArguments & InArgs)
```

AST · строки 471–521

```
473 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
475 Объявляет — const auto GetTreeVisibility = [this](){ return AllRootItems->IsEmpty() || FilteredRootItems.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; };
476 Объявляет — const auto GetWarningVisibility = [this](){ return AllRootItems->IsEmpty() || FilteredRootItems.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; };
478 Объявляет — TSharedRef<SWidget> Result = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(0) [ SAssignNew(VerticalBox, SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(TreeView, STreeView<TSharedPtr<TItemType>>) .Visibility_Lambda(GetTreeVisibility) .OnGetChildren(this, &SReplicationTreeView::GetRowChildren) .TreeItemsSource(&FilteredRootItems) .OnGenerateRow(this, &SReplicationTreeView::OnGenerateRowWidget) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnSelectionChanged_Lambda([OnSelectionChanged = InArgs._OnSelectionChanged](auto, auto){ OnSelectionChanged.ExecuteIfBound(); }) .OnExpansionChanged(this, &SReplicationTreeView::OnItemExpansionChanged) .SelectionMode(InArgs._SelectionMode) .AllowOverscroll(EAllowOverscroll::No) .HeaderRow(CreateHeaderRow(InArgs)) // Preserve the selection when the selected item is hidden due to a parent collapsing .AllowInvisibleItemSelection(true) ] +SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 20.f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this](){ return AllRootItems->IsEmpty() ? 1 : 0; }) .Visibility_Lambda(GetWarningVisibility) +SWidgetSwitcher::Slot() [ SNew(STextBlock).Text(LOCTEXT("AllFiltered", "All items are filtered.")) ] +SWidgetSwitcher::Slot() [ InArgs._NoItemsContent.Widget ] ] ];
520 Возвращает Result
```

<a id="sym-149584"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 475 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0102()
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [this]
475 Возвращает AllRootItems->IsEmpty() || FilteredRootItems.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-149585"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 476 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0202()
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [this]
476 Возвращает AllRootItems->IsEmpty() || FilteredRootItems.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-149586"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 494 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0302(auto, auto)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — [OnSelectionChanged = InArgs._OnSelectionChanged]
494 Вызывает OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-149587"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 510 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::CreateTreeView::__anon9d7394dd0402()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [this]
510 Возвращает AllRootItems->IsEmpty() ? 1 : 0
```

<a id="sym-149588"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 524 · function

```
TSharedRef<SHeaderRow> UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow(const FArguments & InArgs)
```

AST · строки 524–551

```
526 Перебор — for (const TReplicationColumnEntry<TItemType>& ColumnEntry : InArgs._Columns)
528   Объявляет — const FName& ColumnId = ColumnEntry.ColumnId;
529   Вызывает checkf(!ColumnInfos.Contains(ColumnId), TEXT("Duplicate column ID %s"), *ColumnId.ToString())
530   Вызывает ColumnInfos.Add(ColumnId, ColumnEntry)
533 Объявляет — TArray<FName> ColumnNames;
534 Вызывает ColumnInfos.GenerateKeyArray(ColumnNames)
535 Вызывает ColumnNames.Sort([this](const FName& Left, const FName& Right) { return ColumnInfos[Left].ColumnInfo.SortOrder < ColumnInfos[Right].ColumnInfo.SortOrder; })
537 Записывает в HeaderRow значение SNew(SHeaderRow).Visibility(InArgs._HeaderRowVisibility)
538 Перебор — for (const FName& ColumnName : ColumnNames)
540   Вызывает check(ColumnInfos[ColumnName].CreateColumn.IsBound())
541   Объявляет — TSharedRef<IReplicationTreeColumn<TItemType>> ColumnInstance = ColumnInfos[ColumnName].CreateColumn.Execute();
543   Объявляет — const SHeaderRow::FColumn::FArguments HeaderRowArgs = ColumnInstance->CreateHeaderRowArgs();
544   Вызывает checkf(HeaderRowArgs._ColumnId == ColumnName, TEXT("CreateHeaderRowArgs returned %s but in the TMap was bound to %s"), *HeaderRowArgs._ColumnId.ToString(), *ColumnName.ToString())
545   Вызывает HeaderRow->AddColumn(HeaderRowArgs)
547   Вызывает ColumnInstances.Add(ColumnName, MoveTemp(ColumnInstance))
550 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-149589"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow::__anon9d7394dd0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 535 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::CreateHeaderRow::__anon9d7394dd0502(const FName& Left, const FName& Right)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [this]
535 Возвращает ColumnInfos[Left].ColumnInfo.SortOrder < ColumnInfos[Right].ColumnInfo.SortOrder
```

<a id="sym-149590"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnGenerateRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 554 · function

```
TSharedRef<ITableRow> UE::ConcertSharedSlate::SReplicationTreeView::OnGenerateRowWidget(TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 554–577

```
556 Объявляет — const typename SReplicationColumnRow<TItemType>::FGetColumn ColumnGetter = SReplicationColumnRow<TItemType>::FGetColumn::CreateSP(this, &SReplicationTreeView::FindColumnByName );
560 Объявляет — const typename TReplicationTreeData<TItemType>::FGenerateRowArgs RowArgs { ColumnGetter, OverrideColumnWidgetDelegate, GetHoveredRowContentDelegate, SearchText, ExpandableColumnId, RowStyle };
569 Объявляет — const TSharedPtr<ITableRow> OverrideRowWidget = OverrideRowWidgetDelegate.IsBound() ? OverrideRowWidgetDelegate.Execute(Item, OwnerTable, RowArgs) : nullptr;
573 Возвращает OverrideRowWidget ? OverrideRowWidget.ToSharedRef() // Compile-time decide the row that is supposed to be generated : TReplicationTreeItemTraits<TItemType>::GenerateRowWidget(Item, OwnerTable, RowArgs)
```

<a id="sym-149591"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 580 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren(TSharedPtr<TItemType> Item,TArray<TSharedPtr<TItemType>> & OutChildren)
```

AST · строки 580–599

```
582 Если (OnGetChildrenDelegate.IsBound())
584   Вызывает OnGetChildrenDelegate.Execute(Item, [this, &OutChildren](TSharedPtr<TItemType> ItemToAdd) { const bool bAllowedByFilter = // When we applied the filter, was this item or one of its children allowed? AllFilteredItems.Contains(ItemToAdd) // Handle case where no filter has been applied, yet. || PassesFilters(ItemToAdd) != EItemFilterResult::Exclude; if (bAllowedByFilter) { OutChildren.Add(ItemToAdd); } })
597   Вызывает Sort(OutChildren)
```

<a id="sym-149592"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren::__anon9d7394dd0602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 585 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::GetRowChildren::__anon9d7394dd0602(TSharedPtr<TItemType> ItemToAdd)
```

Лямбда AST · строки 585–595

```
584 Захват лямбды — [this, &OutChildren]
586 Объявляет — const bool bAllowedByFilter = // When we applied the filter, was this item or one of its children allowed? AllFilteredItems.Contains(ItemToAdd) // Handle case where no filter has been applied, yet. || PassesFilters(ItemToAdd) != EItemFilterResult::Exclude;
591 Если (bAllowedByFilter)
593   Вызывает OutChildren.Add(ItemToAdd)
```

<a id="sym-149593"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortPriority

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 602 · function

```
EColumnSortPriority::Type UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortPriority(const FName ColumnId) const
```

AST · строки 602–614

```
604 Если (ColumnId == PrimarySortInfo.SortedColumnId)
606   Возвращает EColumnSortPriority::Primary
608 Если (ColumnId == SecondarySortInfo.SortedColumnId)
610   Возвращает EColumnSortPriority::Secondary
613 Возвращает EColumnSortPriority::Max
```

<a id="sym-149594"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 617 · function

```
EColumnSortMode::Type UE::ConcertSharedSlate::SReplicationTreeView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 617–628

```
619 Если (ColumnId == PrimarySortInfo.SortedColumnId && PrimarySortInfo.IsValid())
621   Возвращает PrimarySortInfo.SortMode
623 Если (ColumnId == SecondarySortInfo.SortedColumnId && SecondarySortInfo.IsValid())
625   Возвращает SecondarySortInfo.SortMode
627 Возвращает EColumnSortMode::None
```

<a id="sym-149595"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 631 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 631–655

```
637 Объявляет — const TSharedPtr<IReplicationTreeColumn<TItemType>> Column = FindColumnByName(ColumnId);
638 Если (!ensure(Column) // Cannot bind || !Column->CanBeSorted())
642   Завершает вызов без значения
645 Если (SortPriority == EColumnSortPriority::Primary)
647   Вызывает SetPrimarySortMode(ColumnId, InSortMode)
649 Иначе
649   Если (SortPriority == EColumnSortPriority::Secondary)
651     Вызывает SetSecondarySortMode(ColumnId, InSortMode)
654 Вызывает RequestResort()
```

<a id="sym-149596"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 658 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

AST · строки 658–664

```
660 Если (!InFilterText.EqualTo(*SearchText))
662   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-149597"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 667 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 667–672

```
669 Записывает в *SearchText значение InSearchText
670 Вызывает SearchTextFilter->SetRawFilterText(InSearchText)
671 Вызывает SearchBox->SetError(SearchTextFilter->GetFilterErrorText())
```

<a id="sym-149598"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 675 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::PopulateSearchStrings(const TSharedPtr<TItemType> & Item,TArray<FString> & OutSearchStrings)
```

AST · строки 675–687

```
677 Если (OverrideGetSearchTerms.IsBound() && OverrideGetSearchTerms.Execute(Item, OutSearchStrings) == ESearchTermResult::UseOverrideOnly)
680   Завершает вызов без значения
683 Перебор — for (const TPair<FName, TSharedRef<IReplicationTreeColumn<TItemType>>>& ColumnEntry : ColumnInstances)
685   Вызывает ColumnEntry.Value->PopulateSearchString(*Item, OutSearchStrings)
```

<a id="sym-149599"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 690 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters()
```

AST · строки 690–725

```
692 Вызывает SCOPED_CONCERT_TRACE(ReapplyFilters)
695 Объявляет — TArray<TSharedPtr<TItemType>> SelectedItems = TreeView->GetSelectedItems();
698 Вызывает FilteredRootItems.Reset(AllRootItems->Num())
699 Вызывает AllFilteredItems.Reset()
702 Перебор — for (const TSharedPtr<TItemType>& Activity : *AllRootItems)
704   Если (ApplyFiltersRecursive(Activity, AllFilteredItems) == EFilterResult::ItemOrChildrenPassFilter)
706     Вызывает FilteredRootItems.Add(Activity)
711 Вызывает SelectedItems.SetNum(Algo::RemoveIf(SelectedItems, [this](const TSharedPtr<TItemType>& Item){ return !FilteredRootItems.Contains(Item); }))
712 Если (!SelectedItems.IsEmpty())
714   Вызывает TreeView->SetItemSelection(SelectedItems, true)
715   Вызывает TreeView->RequestScrollIntoView(SelectedItems[0])
719 Вызывает CleanseItemMetaData()
720 Вызывает ReapplyExpansionStates()
722 Записывает в bFilterChanged значение false
723 Вызывает RequestResort()
724 Вызывает TreeView->RequestListRefresh()
```

<a id="sym-149600"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters::__anon9d7394dd0702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 711 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::ReapplyFilters::__anon9d7394dd0702(const TSharedPtr<TItemType>& Item)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [this]
711 Возвращает !FilteredRootItems.Contains(Item)
```

<a id="sym-149601"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 728 · function

```
SReplicationTreeView<TItemType>::EFilterResult UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive(const TSharedPtr<TItemType> & Item,TSet<TSharedPtr<TItemType>> & FilteredItemsToShow)
```

AST · строки 728–751

```
730 Объявляет — bool bPassesAtLeastOnce = false;
731 Объявляет — const EItemFilterResult ItemFilterResult = PassesFilters(Item);
733 Объявляет — bool bChildPassedAtLeastOnce = false;
734 Если (OnGetChildrenDelegate.IsBound())
736   Вызывает OnGetChildrenDelegate.Execute(Item, [this, &FilteredItemsToShow, &bChildPassedAtLeastOnce](TSharedPtr<TItemType> ItemToAdd) { bChildPassedAtLeastOnce |= ApplyFiltersRecursive(ItemToAdd, FilteredItemsToShow) == EFilterResult::ItemOrChildrenPassFilter; })
740   Записывает в bPassesAtLeastOnce значение bChildPassedAtLeastOnce
743 Обновляет bPassesAtLeastOnce операцией |= с ItemFilterResult == EItemFilterResult::Include || (ItemFilterResult == EItemFilterResult::IncludeOnlyIfChildIsIncluded && bChildPassedAtLeastOnce)
745 Если (bPassesAtLeastOnce)
747   Вызывает FilteredItemsToShow.Add(Item)
750 Возвращает bPassesAtLeastOnce ? EFilterResult::ItemOrChildrenPassFilter : EFilterResult::NoneInHierarchyPassFilter
```

<a id="sym-149602"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive::__anon9d7394dd0802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 737 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::ApplyFiltersRecursive::__anon9d7394dd0802(TSharedPtr<TItemType> ItemToAdd)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [this, &FilteredItemsToShow, &bChildPassedAtLeastOnce]
738 Обновляет bChildPassedAtLeastOnce операцией |= с ApplyFiltersRecursive(ItemToAdd, FilteredItemsToShow) == EFilterResult::ItemOrChildrenPassFilter
```

<a id="sym-149603"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 754 · function

```
EItemFilterResult UE::ConcertSharedSlate::SReplicationTreeView::PassesFilters(const TSharedPtr<TItemType> & Item)
```

AST · строки 754–763

```
756 Если (SearchTextFilter->PassesFilter(Item))
758   Возвращает CustomFilterDelegate.IsBound() ? CustomFilterDelegate.Execute(*Item) : EItemFilterResult::Include
762 Возвращает EItemFilterResult::Exclude
```

<a id="sym-149604"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::CleanseItemMetaData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 766 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::CleanseItemMetaData()
```

AST · строки 766–781

```
770 Если (IsSearching())
772   Завершает вызов без значения
775 Объявляет — TMap<TSharedPtr<TItemType>, FItemMetaData> NewItemMetaData;
776 Перебор — for (const TSharedPtr<TItemType>& Item : AllFilteredItems)
778   Вызывает NewItemMetaData.Add(Item, ItemMetaData.FindOrAdd(Item))
780 Записывает в ItemMetaData значение MoveTemp(NewItemMetaData)
```

<a id="sym-149605"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::ReapplyExpansionStates

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 784 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::ReapplyExpansionStates()
```

AST · строки 784–800

```
787 Записывает в bForceParentItemsExpanded значение IsSearching()
789 Перебор — for (const TSharedPtr<TItemType> Item : AllFilteredItems)
791   Если (const FItemMetaData* ItemInfo = ItemMetaData.Find(Item))
793     Вызывает TreeView->SetItemExpansion(Item, ItemInfo->bIsExpanded || bForceParentItemsExpanded)
795   Иначе
797     Вызывает TreeView->SetItemExpansion(Item, bForceParentItemsExpanded)
```

<a id="sym-149606"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 803 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged(TSharedPtr<TItemType> Item,bool bIsExpanded)
```

AST · строки 803–825

```
806 Если (bForceParentItemsExpanded)
808   Завершает вызов без значения
811 Записывает в ItemMetaData.FindOrAdd(Item).bIsExpanded значение bIsExpanded
812 Если (!bIsExpanded || !OnGetChildrenDelegate.IsBound())
814   Завершает вызов без значения
818 Вызывает OnGetChildrenDelegate.Execute(Item, [this](const TSharedPtr<TItemType>& Child) { if (const FItemMetaData* ChildMetaData = ItemMetaData.Find(Child)) { TreeView->SetItemExpansion(Child, ChildMetaData->bIsExpanded); } })
```

<a id="sym-149607"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged::__anon9d7394dd0902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 819 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::OnItemExpansionChanged::__anon9d7394dd0902(const TSharedPtr<TItemType>& Child)
```

Лямбда AST · строки 819–824

```
818 Захват лямбды — [this]
820 Если (const FItemMetaData* ChildMetaData = ItemMetaData.Find(Child))
822   Вызывает TreeView->SetItemExpansion(Child, ChildMetaData->bIsExpanded)
```

<a id="sym-149608"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Resort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 828 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::Resort()
```

AST · строки 828–835

```
830 Вызывает SCOPED_CONCERT_TRACE(Resort)
832 Вызывает Sort(FilteredRootItems)
834 Вызывает TreeView->RequestListRefresh()
```

<a id="sym-149609"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Sort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 838 · function

```
void UE::ConcertSharedSlate::SReplicationTreeView::Sort(TArray<TSharedPtr<TItemType>> & Items)
```

AST · строки 838–884

```
840 Вызывает SCOPED_CONCERT_TRACE(SortReplicationTree)
842 Объявляет — const auto IsLessThan = [this](const TSharedPtr<TItemType>& Left, const TSharedPtr<TItemType>& Right, const FName& ColumnName, EColumnSortMode::Type SortMode) { const TSharedPtr<IReplicationTreeColumn<TItemType>> Column = FindColumnByName(ColumnName); if (!ensure(Column) || !ensureMsgf(Column->CanBeSorted(), TEXT("Validate why invariant was broken."))) { return false; } switch (SortMode) { case EColumnSortMode::Ascending: return TReplicationTreeItemTraits<TItemType>::IsLessThan(*Left, *Right, *Column); case EColumnSortMode::Descending: return TReplicationTreeItemTraits<TItemType>::IsLessThan(*Right, *Left, *Column); case EColumnSortMode::None: default: return false; }; };
859 Вызывает Items.Sort([this, &IsLessThan](const TSharedPtr<TItemType>& Left, const TSharedPtr<TItemType>& Right) { const EComparisonOverride ComparisonOverride = OverrideIsLessThanDelegate.IsBound() ? OverrideIsLessThanDelegate.Execute(Left, Right) : EComparisonOverride::UseDefault; if (ComparisonOverride != EComparisonOverride::UseDefault) { return ComparisonOverride == EComparisonOverride::Less; } if (PrimarySortInfo.IsValid() && IsLessThan(Left, Right, PrimarySortInfo.SortedColumnId, PrimarySortInfo.SortMode)) { return true; // Left comes before Right } // Check for equality by inverting if (PrimarySortInfo.IsValid() && IsLessThan(Right, Left, PrimarySortInfo.SortedColumnId, PrimarySortInfo.SortMode)) { return false; // Right comes before Left } // Lhs == Rhs on the primary column, need to order according to the secondary column if one is set. return !SecondarySortInfo.IsValid() ? false : IsLessThan(Left, Right, SecondarySortInfo.SortedColumnId, SecondarySortInfo.SortMode); })
883 Записывает в bRequestedSort значение false
```

<a id="sym-149610"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Sort::__anon9d7394dd0a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 843 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::Sort::__anon9d7394dd0a02(const TSharedPtr<TItemType>& Left, const TSharedPtr<TItemType>& Right, const FName& ColumnName, EColumnSortMode::Type SortMode)
```

Лямбда AST · строки 843–857

```
842 Захват лямбды — [this]
844 Объявляет — const TSharedPtr<IReplicationTreeColumn<TItemType>> Column = FindColumnByName(ColumnName);
845 Если (!ensure(Column) || !ensureMsgf(Column->CanBeSorted(), TEXT("Validate why invariant was broken.")))
847   Возвращает false
850 Выбор ветви — switch (SortMode)
852   Ветка EColumnSortMode::Ascending
852     Возвращает TReplicationTreeItemTraits<TItemType>::IsLessThan(*Left, *Right, *Column)
853   Ветка EColumnSortMode::Descending
853     Возвращает TReplicationTreeItemTraits<TItemType>::IsLessThan(*Right, *Left, *Column)
854   Ветка EColumnSortMode::None
855   Ветка default
855     Возвращает false
856 Операция — ;
```

<a id="sym-149611"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::Sort::__anon9d7394dd0b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 860 · function

```
UE::ConcertSharedSlate::SReplicationTreeView::Sort::__anon9d7394dd0b02(const TSharedPtr<TItemType>& Left, const TSharedPtr<TItemType>& Right)
```

Лямбда AST · строки 860–881

```
859 Захват лямбды — [this, &IsLessThan]
861 Объявляет — const EComparisonOverride ComparisonOverride = OverrideIsLessThanDelegate.IsBound() ? OverrideIsLessThanDelegate.Execute(Left, Right) : EComparisonOverride::UseDefault;
862 Если (ComparisonOverride != EComparisonOverride::UseDefault)
864   Возвращает ComparisonOverride == EComparisonOverride::Less
867 Если (PrimarySortInfo.IsValid() && IsLessThan(Left, Right, PrimarySortInfo.SortedColumnId, PrimarySortInfo.SortMode))
869   Возвращает true
872 Если (PrimarySortInfo.IsValid() && IsLessThan(Right, Left, PrimarySortInfo.SortedColumnId, PrimarySortInfo.SortMode))
874   Возвращает false
878 Возвращает !SecondarySortInfo.IsValid() ? false : IsLessThan(Left, Right, SecondarySortInfo.SortedColumnId, SecondarySortInfo.SortMode)
```

<a id="sym-149612"></a>

## UE::ConcertSharedSlate::SReplicationTreeView::FindColumnByName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/SReplicationTreeView.h, строка 887 · function

```
TSharedPtr<IReplicationTreeColumn<TItemType>> UE::ConcertSharedSlate::SReplicationTreeView::FindColumnByName(const FName & ColumnId) const
```

AST · строки 887–891

```
889 Объявляет — const TSharedRef<IReplicationTreeColumn<TItemType>>* Instance = ColumnInstances.Find(ColumnId);
890 Возвращает Instance ? Instance->ToSharedPtr() : nullptr
```

<a id="sym-149613"></a>

## UE::ConcertSharedSlate::GenerateRowWidget_Default

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraits.h, строка 14 · function

```
TSharedRef<ITableRow> UE::ConcertSharedSlate::GenerateRowWidget_Default(TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable,const typename TReplicationTreeData<TItemType>::FGenerateRowArgs & AdditionalArgs)
```

AST · строки 14–24

```
16 Возвращает SNew(SReplicationColumnRow<TItemType>, OwnerTable) .HighlightText(AdditionalArgs.HighlightText) .ColumnGetter(AdditionalArgs.GetColumnDelegate) .OverrideColumnWidget(AdditionalArgs.OverrideColumnWidgetDelegate) .GetHoveredRowContent(AdditionalArgs.GetHoveredRowContent) .RowData(Item) .ExpandableColumnLabel(AdditionalArgs.ExpandableColumnId) .Style(AdditionalArgs.RowStyle)
```

<a id="sym-149614"></a>

## UE::ConcertSharedSlate::IsLessThan_Default

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraits.h, строка 28 · function

```
bool UE::ConcertSharedSlate::IsLessThan_Default(const TItemType & Left,const TItemType & Right,const IReplicationTreeColumn<TItemType> & SortByColumn)
```

Возвращает результат SortByColumn.IsLessThan с аргументами Left, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает SortByColumn.IsLessThan(Left, Right)
```

<a id="sym-149615"></a>

## UE::ConcertSharedSlate::TReplicationTreeItemTraits::GenerateRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraits.h, строка 43 · function

```
TSharedRef<ITableRow> UE::ConcertSharedSlate::TReplicationTreeItemTraits::GenerateRowWidget(TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable,const typename TReplicationTreeData<TItemType>::FGenerateRowArgs & AdditionalArgs)
```

Возвращает результат GenerateRowWidget_Default с аргументами Item, OwnerTable, AdditionalArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GenerateRowWidget_Default(Item, OwnerTable, AdditionalArgs)
```

<a id="sym-149616"></a>

## UE::ConcertSharedSlate::TReplicationTreeItemTraits::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraits.h, строка 49 · function

```
bool UE::ConcertSharedSlate::TReplicationTreeItemTraits::IsLessThan(const TItemType & Left,const TItemType & Right,const IReplicationTreeColumn<TItemType> & SortByColumn)
```

Возвращает результат IsLessThan_Default с аргументами Left, Right, SortByColumn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает IsLessThan_Default(Left, Right, SortByColumn)
```

<a id="sym-149617"></a>

## UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraitsInput.h, строка 33 · prototype

```
UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IReplicationTreeColumn<TItemType>>,FGetColumn,const FName & ColumnId)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IReplicationTreeColumn<TItemType>>,FGetColumn,const FName & ColumnId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-149618"></a>

## UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraitsInput.h, строка 34 · prototype

```
UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FOverrideColumnWidget,const FName & ColumnName,const TItemType & RowData)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOverrideColumnWidget,const FName & ColumnName,const TItemType & RowData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-149619"></a>

## UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraitsInput.h, строка 35 · prototype

```
UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_OneParam(FHoverRowContent,FGetHoveredRowContent,const TSharedPtr<TItemType> & Item)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FHoverRowContent,FGetHoveredRowContent,const TSharedPtr<TItemType> & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-149620"></a>

## UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/Editor/View/Tree/TreeItemTraitsInput.h, строка 56 · prototype

```
UE::ConcertSharedSlate::TReplicationTreeData::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedPtr<ITableRow>,FOverrideRowWidget,TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable,const FGenerateRowArgs & AdditionalArgs)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<ITableRow>,FOverrideRowWidget,TSharedPtr<TItemType> Item,const TSharedRef<STableViewBase> & OwnerTable,const FGenerateRowArgs & AdditionalArgs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-149621"></a>

## UE::ConcertSharedSlate::CreateReadOnlyStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 20 · function

```
TSharedRef<IReplicationStreamModel> UE::ConcertSharedSlate::CreateReadOnlyStreamModel(TAttribute<const FConcertObjectReplicationMap * > ReplicationMapAttribute)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FReadableReplicationStreamModel>(MoveTemp(ReplicationMapAttribute))
```

<a id="sym-149622"></a>

## UE::ConcertSharedSlate::CreateBaseStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 25 · function

```
TSharedRef<IEditableReplicationStreamModel> UE::ConcertSharedSlate::CreateBaseStreamModel(TAttribute<FConcertObjectReplicationMap * > ReplicationMapAttribute,TSharedPtr<IStreamExtender> Extender)
```

AST · строки 25–31

```
30 Возвращает MakeShared<FGenericReplicationStreamModel>(MoveTemp(ReplicationMapAttribute), MoveTemp(Extender))
```

<a id="sym-149623"></a>

## UE::ConcertSharedSlate::CreateBaseStreamEditor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 33 · function

```
TSharedRef<IReplicationStreamEditor> UE::ConcertSharedSlate::CreateBaseStreamEditor(FCreateEditorParams EditorParams,FCreateViewerParams ViewerParams)
```

AST · строки 33–53

```
35 Возвращает SNew(SBaseReplicationStreamEditor, EditorParams.DataModel, EditorParams.ObjectSource, EditorParams.PropertySource) .PropertyAssignmentView(MoveTemp(ViewerParams.PropertyAssignmentView)) .ObjectColumns(MoveTemp(ViewerParams.ObjectColumns)) .PrimaryObjectSort(ViewerParams.PrimaryObjectSort) .SecondaryObjectSort(ViewerParams.SecondaryObjectSort) .ObjectHierarchy(MoveTemp(ViewerParams.ObjectHierarchy)) .NameModel(MoveTemp(ViewerParams.NameModel)) .OnExtendObjectsContextMenu(MoveTemp(ViewerParams.OnExtendObjectsContextMenu)) .OnPreAddSelectedObjectsDelegate(MoveTemp(EditorParams.OnPreAddSelectedObjectsDelegate)) .OnPostAddSelectedObjectsDelegate(MoveTemp(EditorParams.OnPostAddSelectedObjectsDelegate)) .ShouldDisplayObject(MoveTemp(ViewerParams.ShouldDisplayObjectDelegate)) .MakeObjectRowOverlayWidget(MoveTemp(ViewerParams.MakeObjectRowOverlayWidgetDelegate)) .ObjectOverlayAlignment(ViewerParams.OverlayWidgetAlignment) .LeftOfObjectSearchBar() [ MoveTemp(ViewerParams.LeftOfObjectSearchBar.Widget) ] .RightOfObjectSearchBar() [ MoveTemp(ViewerParams.RightOfObjectSearchBar.Widget) ] .IsEditingEnabled(MoveTemp(EditorParams.IsEditingEnabled)) .EditingDisabledToolTipText(MoveTemp(EditorParams.EditingDisabledToolTipText)) .WrapOutliner(MoveTemp(ViewerParams.WrapOutlinerWidgetDelegate))
```

<a id="sym-149624"></a>

## UE::ConcertSharedSlate::CreateSearchablePropertyTreeView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 55 · function

```
TSharedRef<IPropertyTreeView> UE::ConcertSharedSlate::CreateSearchablePropertyTreeView(FCreatePropertyTreeViewParams Params)
```

AST · строки 55–88

```
58 Объявляет — const bool bHasLabel = Params.PropertyColumns.ContainsByPredicate([](const FPropertyColumnEntry& Entry) { return Entry.ColumnId == ReplicationColumns::Property::LabelColumnId; });
62 Если (!bHasLabel)
64   Вызывает Params.PropertyColumns.Add(ReplicationColumns::Property::LabelColumn())
67 Объявляет — SReplicationTreeView<FPropertyData>::FCustomFilter FilterDelegate = Params.FilterItem.IsBound() ? SReplicationTreeView<FPropertyData>::FCustomFilter::CreateLambda([Filter = MoveTemp(Params.FilterItem)](const FPropertyData& Item) { return Filter.Execute(Item) == EFilterResult::PassesFilter ? EItemFilterResult::Include : EItemFilterResult::Exclude; }) : SReplicationTreeView<FPropertyData>::FCustomFilter{};
76 Возвращает SNew(SPropertyTreeView) .FilterItem(MoveTemp(FilterDelegate)) .CreateCategoryRow(MoveTemp(Params.CreateCategoryRow)) .Columns(MoveTemp(Params.PropertyColumns)) .ExpandableColumnLabel(ReplicationColumns::Property::LabelColumnId) .PrimarySort(Params.PrimaryPropertySort) .SecondarySort(Params.SecondaryPropertySort) .SelectionMode(ESelectionMode::Multi) .LeftOfSearchBar() [ MoveTemp(Params.LeftOfPropertySearchBar.Widget) ] .RightOfSearchBar() [ MoveTemp(Params.RightOfPropertySearchBar.Widget) ] .RowBelowSearchBar() [ MoveTemp(Params.RowBelowSearchBar.Widget) ] .NoItemsContent() [ MoveTemp(Params.NoItemsContent.Widget) ]
```

<a id="sym-149625"></a>

## UE::ConcertSharedSlate::CreateSearchablePropertyTreeView::__anona6b25edf0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 59 · function

```
UE::ConcertSharedSlate::CreateSearchablePropertyTreeView::__anona6b25edf0102(const FPropertyColumnEntry& Entry)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает Entry.ColumnId == ReplicationColumns::Property::LabelColumnId
```

<a id="sym-149626"></a>

## UE::ConcertSharedSlate::CreateSearchablePropertyTreeView::__anona6b25edf0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 69 · function

```
UE::ConcertSharedSlate::CreateSearchablePropertyTreeView::__anona6b25edf0202(const FPropertyData& Item)
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [Filter = MoveTemp(Params.FilterItem)]
70 Возвращает Filter.Execute(Item) == EFilterResult::PassesFilter ? EItemFilterResult::Include : EItemFilterResult::Exclude
```

<a id="sym-149627"></a>

## UE::ConcertSharedSlate::CreatePerObjectAssignmentView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 90 · function

```
TSharedRef<IPropertyAssignmentView> UE::ConcertSharedSlate::CreatePerObjectAssignmentView(FCreatePerObjectAssignmentViewParams Params)
```

AST · строки 90–94

```
92 Возвращает SNew(SPerObjectPropertyAssignment, Params.PropertyTreeView) .PropertySource(Params.PropertySource)
```

<a id="sym-149628"></a>

## UE::ConcertSharedSlate::CreateMultiObjectAssignmentView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 96 · function

```
TSharedRef<IMultiObjectPropertyAssignmentView> UE::ConcertSharedSlate::CreateMultiObjectAssignmentView(FCreateMultiObjectAssignmentViewParams Params)
```

AST · строки 96–101

```
98 Возвращает SNew(SMultiObjectAssignment, Params.PropertyTreeView) .PropertySource(Params.PropertySource) .ObjectHierarchy(Params.ObjectHierarchy)
```

<a id="sym-149629"></a>

## UE::ConcertSharedSlate::CreateBaseMultiStreamEditor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Replication/ReplicationWidgetFactories.cpp, строка 103 · function

```
TSharedRef<IMultiReplicationStreamEditor> UE::ConcertSharedSlate::CreateBaseMultiStreamEditor(FCreateMultiStreamEditorParams EditorParams,FCreateViewerParams ViewerParams)
```

AST · строки 103–106

```
105 Возвращает SNew(SMultiReplicationStreamEditor, MoveTemp(EditorParams), MoveTemp(ViewerParams))
```

<a id="sym-149630"></a>

## SConcertScrollBox::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 11 · function

```
void SConcertScrollBox::Construct(const FArguments & InArgs)
```

AST · строки 11–67

```
13 Записывает в bIsLocked значение true
14 Записывает в bPreventLock значение false
16 Записывает в ScrollBar значение SNew(SScrollBar) .Thickness(FVector2D(12.0f, 12.0f))
19 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(ScrollBox, SScrollBox) .ExternalScrollbar(ScrollBar) .OnUserScrolled(this, &SConcertScrollBox::HandleUserScrolled) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .AutoHeight() [ CreateScrollBarButton(LOCTEXT("ScrollToStartToolTip", "Scroll to the start of the list."), TEXT("\xf077"), FOnClicked::CreateSP(this, &SConcertScrollBox::HandleScrollToStart)) ] +SVerticalBox::Slot() .FillHeight(1.f) [ ScrollBar.ToSharedRef() ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .AutoHeight() [ CreateScrollBarButton(LOCTEXT("ScrollToEndToolTip", "Scroll to the end of the list."), TEXT("\xf078"), FOnClicked::CreateSP(this, &SConcertScrollBox::HandleScrollToEnd)) ] ] ]
57 Перебор — for (const SConcertScrollBox::FSlot::FSlotArguments& InSlot : InArgs._Slots)
59   Если (InSlot.GetAttachedWidget())
61     Операция — ScrollBox->AddSlot() [ InSlot.GetAttachedWidget().ToSharedRef() ]
```

<a id="sym-149631"></a>

## SConcertScrollBox::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 69 · function

```
void SConcertScrollBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 69–86

```
71 Если (IsAtBottom() && !bPreventLock)
73   Записывает в bIsLocked значение true
76 Если (bIsLocked)
78   Вызывает ScrollBox->ScrollToEnd()
79 Операция — ;
82 Если (bPreventLock)
84   Записывает в bPreventLock значение false
```

<a id="sym-149632"></a>

## SConcertScrollBox::Slot

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 89 · function

```
SConcertScrollBox::FSlot::FSlotArguments SConcertScrollBox::Slot()
```

AST · строки 89–92

```
91 Возвращает SConcertScrollBox::FSlot::FSlotArguments(MakeUnique<SConcertScrollBox::FSlot>())
```

<a id="sym-149633"></a>

## SConcertScrollBox::HandleUserScrolled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 94 · function

```
void SConcertScrollBox::HandleUserScrolled(float)
```

AST · строки 94–98

```
96 Записывает в bPreventLock значение true
97 Записывает в bIsLocked значение false
```

<a id="sym-149634"></a>

## SConcertScrollBox::IsAtBottom

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 100 · function

```
bool SConcertScrollBox::IsAtBottom()
```

AST · строки 100–103

```
102 Возвращает ScrollBar->DistanceFromBottom() == 0.f
```

<a id="sym-149635"></a>

## SConcertScrollBox::HandleScrollToStart

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 105 · function

```
FReply SConcertScrollBox::HandleScrollToStart()
```

AST · строки 105–111

```
107 Записывает в bIsLocked значение false
108 Записывает в bPreventLock значение true
109 Вызывает ScrollBox->ScrollToStart()
110 Возвращает FReply::Handled()
```

<a id="sym-149636"></a>

## SConcertScrollBox::HandleScrollToEnd

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 113 · function

```
FReply SConcertScrollBox::HandleScrollToEnd()
```

AST · строки 113–118

```
115 Записывает в bIsLocked значение true
116 Вызывает ScrollBox->ScrollToEnd()
117 Возвращает FReply::Handled()
```

<a id="sym-149637"></a>

## SConcertScrollBox::CreateScrollBarButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 120 · function

```
TSharedRef<SButton> SConcertScrollBox::CreateScrollBarButton(const FText & InToolTip,const FString & InIcon,FOnClicked OnClickedDelegate) const
```

AST · строки 120–139

```
122 Возвращает SNew(SButton) .Visibility(this, &SConcertScrollBox::HandleScrollButtonsVisibility) .ToolTipText(InToolTip) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .OnClicked(OnClickedDelegate) .ContentPadding(FMargin(2.f, 2.f)) [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(InIcon)) /*fa-chevron-up*/ .Justification(ETextJustify::Center) ] ]
```

<a id="sym-149638"></a>

## SConcertScrollBox::HandleScrollButtonsVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertScrollBox.cpp, строка 141 · function

```
EVisibility SConcertScrollBox::HandleScrollButtonsVisibility() const
```

Возвращает результат ScrollBar->GetVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ScrollBar->GetVisibility()
```

<a id="sym-149639"></a>

## SConcertSessionRecovery::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 18 · function

```
void SConcertSessionRecovery::Construct(const FArguments & InArgs)
```

AST · строки 18–156

```
20 Записывает в IntroductionText значение InArgs._IntroductionText
21 Записывает в ParentWindow значение InArgs._ParentWindow
22 Записывает в OnRestoreFn значение InArgs._OnRestore
23 Записывает в OnCancelFn значение InArgs._OnCancel
24 Записывает в IsRecoverThroughButtonVisible значение InArgs._IsRecoverThroughButtonsVisible
26 Записывает в ActivityViewOptions значение MakeShared<FConcertSessionActivitiesOptions>()
27 Записывает в ActivityViewOptions->bEnableConnectionActivityFiltering значение InArgs._IsConnectionActivityFilteringEnabled
28 Записывает в ActivityViewOptions->bEnableLockActivityFiltering значение InArgs._IsLockActivityFilteringEnabled
29 Записывает в ActivityViewOptions->bEnablePackageActivityFiltering значение InArgs._IsPackageActivityFilteringEnabled
30 Записывает в ActivityViewOptions->bEnableTransactionActivityFiltering значение InArgs._IsTransactionActivityFilteringEnabled
31 Записывает в ActivityViewOptions->bEnableReplicationActivityFiltering значение InArgs._IsReplicationActivityFilteringEnabled
32 Записывает в ActivityViewOptions->bEnableIgnoredActivityFiltering значение InArgs._IsIgnoredActivityFilteringEnabled
34 Вызывает SAssignNew(ActivityView, SConcertSessionActivities) .OnFetchActivities(InArgs._OnFetchActivities) .OnMapActivityToClient(InArgs._OnMapActivityToClient) .OnMakeColumnOverlayWidget_Lambda([this](TWeakPtr<SMultiColumnTableRow<TSharedPtr<FConcertSessionActivity>>>, TWeakPtr<FConcertSessionActivity> Activity, const FName& ColumnId) { return MakeRecoverThroughWidget(Activity, ColumnId); }) .Columns(MakeColumns(InArgs)) .HighlightText(this, &SConcertSessionRecovery::HighlightSearchText) .TimeFormat(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetTimeFormat) .ConnectionActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetConnectionActivitiesVisibility) .LockActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetLockActivitiesVisibility) .PackageActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetPackageActivitiesVisibility) .TransactionActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetTransactionActivitiesVisibility) .ReplicationActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetReplicationActivitiesVisibility) .IgnoredActivitiesVisibility(ActivityViewOptions.Get(), &FConcertSessionActivitiesOptions::GetIgnoredActivitiesVisibility) .DetailsAreaVisibility(InArgs._DetailsAreaVisibility) .NoActivitiesReasonText(InArgs._NoActivitiesReasonText)
50 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // Contextual introduction. +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 6) [ SNew(STextBlock) .Text(IntroductionText) .Visibility(IntroductionText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) ] // Search bar. +SVerticalBox::Slot() .AutoHeight() .Padding(0, 1, 0, 2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search...")) .OnTextChanged(this, &SConcertSessionRecovery::OnSearchTextChanged) .OnTextCommitted(this, &SConcertSessionRecovery::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .AutoWidth() [ ActivityViewOptions->MakeViewOptionsComboButton() ] ] // Activity List +SVerticalBox::Slot() [ ActivityView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 2) [ SNew(SSeparator) ] // Status bar/View options. +SVerticalBox::Slot() .AutoHeight() .Padding(4, 2) [ ActivityViewOptions->MakeStatusBar( TAttribute<int32>(ActivityView.Get(), &SConcertSessionActivities::GetTotalActivityNum), TAttribute<int32>(ActivityView.Get(), &SConcertSessionActivities::GetDisplayedActivityNum) ) ] ] ] // Buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0, 6) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(2.0f, 0.0f)) .Visibility(InArgs._AreRecoverAllAndCancelButtonsVisible.Get() ? EVisibility::Visible : EVisibility::Collapsed) +SUniformGridPanel::Slot(0, 0) [ SNew(SPositiveActionButton) .ToolTipText(this, &SConcertSessionRecovery::GetRecoverAllButtonTooltip) .Text(LOCTEXT("RecoverAll", "Recover All")) .Icon(FAppStyle::GetBrush("Icons.CircleArrowRight")) .OnClicked(this, &SConcertSessionRecovery::OnRecoverAllClicked) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SNegativeActionButton) .ToolTipText(LOCTEXT("CancelRecoveryTooltip", "Discard any recoverable data for your assets and continue with their last saved state")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SConcertSessionRecovery::OnCancelRecoveryClicked) ] ] ] ]
```

<a id="sym-149640"></a>

## SConcertSessionRecovery::Construct::__anon3aaf58ec0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 37 · function

```
SConcertSessionRecovery::Construct::__anon3aaf58ec0102(TWeakPtr<SMultiColumnTableRow<TSharedPtr<FConcertSessionActivity>>>, TWeakPtr<FConcertSessionActivity> Activity, const FName& ColumnId)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Возвращает MakeRecoverThroughWidget(Activity, ColumnId)
```

<a id="sym-149641"></a>

## SConcertSessionRecovery::MakeColumns

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 158 · function

```
TArray<FActivityColumn> SConcertSessionRecovery::MakeColumns(const FArguments & InArgs) const
```

AST · строки 158–181

```
160 Объявляет — using namespace UE::ConcertSharedSlate;
161 Объявляет — TArray<FActivityColumn> Result;
163 Если (InArgs._WithClientAvatarColorColumn)
165   Вызывает Result.Add(ActivityColumn::AvatarColor())
167 Если (InArgs._WithClientNameColumn)
169   Вызывает Result.Add(ActivityColumn::ClientName())
171 Если (InArgs._WithOperationColumn)
173   Вызывает Result.Add(ActivityColumn::Operation())
175 Если (InArgs._WithPackageColumn)
177   Вызывает Result.Add(ActivityColumn::Package())
180 Возвращает Result
```

<a id="sym-149642"></a>

## SConcertSessionRecovery::MakeRecoverThroughWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 183 · function

```
TSharedPtr<SWidget> SConcertSessionRecovery::MakeRecoverThroughWidget(TWeakPtr<FConcertSessionActivity> Activity,const FName & ColumnId)
```

AST · строки 183–205

```
185 Если (TSharedPtr<FConcertSessionActivity> ActivityPin = Activity.Pin())
187   Если (ActivityView->IsLastColumn(ColumnId) && !ActivityPin->Activity.bIgnored)
190     Возвращает SNew(SBox) .Padding(FMargin(1, 1)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .Visibility_Lambda([this, Activity](){ return GetRecoverThroughButtonVisibility(Activity.Pin()); }) .OnClicked_Lambda([this, Activity](){ RecoverThrough(Activity.Pin()); return FReply::Handled(); }) .ToolTipText(this, &SConcertSessionRecovery::GetRecoverThroughButtonTooltip) .Icon(FAppStyle::GetBrush("Icons.CircleArrowRight")) ]
204 Возвращает nullptr
```

<a id="sym-149643"></a>

## SConcertSessionRecovery::MakeRecoverThroughWidget::__anon3aaf58ec0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 196 · function

```
SConcertSessionRecovery::MakeRecoverThroughWidget::__anon3aaf58ec0202()
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [this, Activity]
196 Возвращает GetRecoverThroughButtonVisibility(Activity.Pin())
```

<a id="sym-149644"></a>

## SConcertSessionRecovery::MakeRecoverThroughWidget::__anon3aaf58ec0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 197 · function

```
SConcertSessionRecovery::MakeRecoverThroughWidget::__anon3aaf58ec0302()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [this, Activity]
197 Вызывает RecoverThrough(Activity.Pin())
197 Возвращает FReply::Handled()
```

<a id="sym-149645"></a>

## SConcertSessionRecovery::Reset

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 207 · function

```
void SConcertSessionRecovery::Reset()
```

Передаёт управление ActivityView->ResetActivityList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает ActivityView->ResetActivityList()
```

<a id="sym-149646"></a>

## SConcertSessionRecovery::GetTotalActivityNum

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 212 · function

```
int32 SConcertSessionRecovery::GetTotalActivityNum() const
```

Возвращает результат ActivityView->GetTotalActivityNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает ActivityView->GetTotalActivityNum()
```

<a id="sym-149647"></a>

## SConcertSessionRecovery::GetMostRecentActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 217 · function

```
TSharedPtr<FConcertSessionActivity> SConcertSessionRecovery::GetMostRecentActivity() const
```

Возвращает результат ActivityView->GetMostRecentActivity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает ActivityView->GetMostRecentActivity()
```

<a id="sym-149648"></a>

## SConcertSessionRecovery::GetRecoverThroughButtonVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 222 · function

```
EVisibility SConcertSessionRecovery::GetRecoverThroughButtonVisibility(TSharedPtr<FConcertSessionActivity> Activity)
```

AST · строки 222–225

```
224 Возвращает Activity == ActivityView->GetSelectedActivity() && IsRecoverThroughButtonVisible.Get() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-149649"></a>

## SConcertSessionRecovery::GetRecoverThroughButtonTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 227 · function

```
FText SConcertSessionRecovery::GetRecoverThroughButtonTooltip() const
```

AST · строки 227–244

```
229 Если ((ActivityView->GetTotalActivityNum() == ActivityView->GetDisplayedActivityNum() && ActivityView->GetIgnoredActivityNum() == 0) || (ActivityView->GetTotalActivityNum() - ActivityView->GetDisplayedActivityNum() == ActivityView->GetIgnoredActivityNum()))
232   Возвращает LOCTEXT("RecoverThroughAll_Tooltip", "Recover all prior activities through this activity.")
234 Иначе
234   Если (ActivityView->GetTotalActivityNum() == ActivityView->GetDisplayedActivityNum())
236     Возвращает LOCTEXT("RecoverThroughWithIgnored_Tooltip", "Recover all prior activities through this activity, excluding unrecoverable ones (grayed out).")
238   Иначе
238     Если (ActivityView->GetIgnoredActivityNum() == 0 || !ActivityViewOptions->bDisplayIgnoredActivities)
240       Возвращает LOCTEXT("RecoverThroughWithFilter_Tooltip", "Recover all prior activities through this activity, including the ones currently filtered out by a text search or a view option.")
243 Возвращает LOCTEXT("RecoverThroughWithIgnoredAndFilter_Tooltip", "Recover all prior activities through this activity, excluding unrecoverable ones (grayed out), but including the those currently filtered out by a text search or a view option.")
```

<a id="sym-149650"></a>

## SConcertSessionRecovery::GetRecoverAllButtonTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 246 · function

```
FText SConcertSessionRecovery::GetRecoverAllButtonTooltip() const
```

AST · строки 246–263

```
248 Если ((ActivityView->GetTotalActivityNum() == ActivityView->GetDisplayedActivityNum() && ActivityView->GetIgnoredActivityNum() == 0) || (ActivityView->GetTotalActivityNum() - ActivityView->GetDisplayedActivityNum() == ActivityView->GetIgnoredActivityNum()))
251   Возвращает LOCTEXT("RecoverAll_Tooltip", "Recover all activities.")
253 Иначе
253   Если (ActivityView->GetTotalActivityNum() == ActivityView->GetDisplayedActivityNum())
255     Возвращает LOCTEXT("RecoverAllWithIgnored_Tooltip", "Recover all activities, excluding unrecoverable ones (grayed out).")
257   Иначе
257     Если (ActivityView->GetIgnoredActivityNum() == 0 || !ActivityViewOptions->bDisplayIgnoredActivities)
259       Возвращает LOCTEXT("RecoverAllWithFilter_Tooltip", "Recover all activities, including the ones currently filtered out by a text search or a view option.")
262 Возвращает LOCTEXT("RecoverAllWithIgnoredAndFilter_Tooltip", "Recover all activities, excluding unrecoverable ones (grayed out), but including those currently filtered out by a text search or a view option.")
```

<a id="sym-149651"></a>

## SConcertSessionRecovery::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 265 · function

```
void SConcertSessionRecovery::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 265–269

```
267 Записывает в SearchText значение InFilterText
268 Вызывает SearchBox->SetError(ActivityView->UpdateTextFilter(InFilterText))
```

<a id="sym-149652"></a>

## SConcertSessionRecovery::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 271 · function

```
void SConcertSessionRecovery::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

AST · строки 271–277

```
273 Если (!InFilterText.EqualTo(SearchText))
275   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-149653"></a>

## SConcertSessionRecovery::HighlightSearchText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 279 · function

```
FText SConcertSessionRecovery::HighlightSearchText() const
```

AST · строки 279–282

```
281 Возвращает SearchText
```

<a id="sym-149654"></a>

## SConcertSessionRecovery::OnCancelRecoveryClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 284 · function

```
FReply SConcertSessionRecovery::OnCancelRecoveryClicked()
```

AST · строки 284–297

```
286 Вызывает check(!RecoveryThroughItem.IsValid())
288 Если (OnCancelFn)
290   Вызывает OnCancelFn()
292 Иначе
294   Вызывает DismissWindow()
296 Возвращает FReply::Handled()
```

<a id="sym-149655"></a>

## SConcertSessionRecovery::OnRecoverAllClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 299 · function

```
FReply SConcertSessionRecovery::OnRecoverAllClicked()
```

AST · строки 299–304

```
302 Вызывает RecoverThrough(ActivityView->GetMostRecentActivity())
303 Возвращает FReply::Handled()
```

<a id="sym-149656"></a>

## SConcertSessionRecovery::RecoverThrough

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 306 · function

```
void SConcertSessionRecovery::RecoverThrough(TSharedPtr<FConcertSessionActivity> Item)
```

AST · строки 306–323

```
308 Объявляет — bool bShouldDismissWindow = true;
309 Если (Item)
311   Записывает в RecoveryThroughItem значение Item
313   Если (OnRestoreFn)
315     Записывает в bShouldDismissWindow значение OnRestoreFn(RecoveryThroughItem)
319 Если (bShouldDismissWindow)
321   Вызывает DismissWindow()
```

<a id="sym-149657"></a>

## SConcertSessionRecovery::DismissWindow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SConcertSessionRecovery.cpp, строка 325 · function

```
void SConcertSessionRecovery::DismissWindow()
```

AST · строки 325–331

```
327 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
329   Вызывает ParentWindowPin->RequestDestroyWindow()
```

<a id="sym-149658"></a>

## SPackageDetailsRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 22 · function

```
SPackageDetailsRow::SLATE_BEGIN_ARGS(SPackageDetailsRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-149659"></a>

## SPackageDetailsRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 36 · function

```
void SPackageDetailsRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 36–44

```
38 Записывает в Revision значение InArgs._Revision
39 Записывает в Name значение InArgs._Name
40 Записывает в ModifiedBy значение InArgs._ModifiedBy
41 Записывает в Action значение InArgs._Action
43 Вызывает SMultiColumnTableRow<TSharedPtr<int32> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-149660"></a>

## SPackageDetailsRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 49 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SPackageDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 49–76

```
51 Объявляет — FText ColumnText;
53 Если (ColumnName == PackageDetailsUI::RevisionLabel)
55   Записывает в ColumnText значение Revision
57 Иначе
57   Если (ColumnName == PackageDetailsUI::NameLabel)
59     Записывает в ColumnText значение Name
61   Иначе
61     Если (ColumnName == PackageDetailsUI::ModifiedByLabel)
63       Записывает в ColumnText значение ModifiedBy
65     Иначе
65       Если (ColumnName == PackageDetailsUI::ActionLabel)
67         Записывает в ColumnText значение Action
70 Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(ColumnText) ]
```

<a id="sym-149661"></a>

## SPackageDetails::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 94 · function

```
void SPackageDetails::Construct(const FArguments & InArgs)
```

AST · строки 94–114

```
96 Операция — ChildSlot [ SAssignNew(DetailListView, SListView<FListItemPtr>) .ListItemsSource(&DetailItems) .OnGenerateRow(this, &SPackageDetails::HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(PackageDetailsUI::RevisionLabel) .DefaultLabel(LOCTEXT("RevisionFlagsHeaderName", "Revision")) +SHeaderRow::Column(PackageDetailsUI::NameLabel) .DefaultLabel(LOCTEXT("NameColumnHeaderName", "Name")) +SHeaderRow::Column(PackageDetailsUI::ModifiedByLabel) .DefaultLabel(LOCTEXT("ModifiedByColumnHeaderName", "ModifiedBy")) +SHeaderRow::Column(PackageDetailsUI::ActionLabel) .DefaultLabel(LOCTEXT("ActionColumnHeaderName", "Action")) ) ]
```

<a id="sym-149662"></a>

## SPackageDetails::SetPackageInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 116 · function

```
void SPackageDetails::SetPackageInfo(const FConcertPackageInfo & InPackageInfo,const int64 InRevision,const FString & InModifiedBy)
```

AST · строки 116–158

```
118 Вызывает DetailItems.Reset()
120 Объявляет — FText Action = LOCTEXT("InvalidPackageAction", "Invalid Action");
122 Выбор ветви — switch (InPackageInfo.PackageUpdateType)
124   Ветка EConcertPackageUpdateType::Added
125     Записывает в Action значение LOCTEXT("PackageActionAdd", "Add")
126     Выходит из ближайшего цикла или switch — break;
127   Ветка EConcertPackageUpdateType::Deleted
128     Записывает в Action значение LOCTEXT("PackageActionDelete", "Delete")
129     Выходит из ближайшего цикла или switch — break;
130   Ветка EConcertPackageUpdateType::Renamed
131     Записывает в Action значение LOCTEXT("PackageActionRename", "Rename/Move")
132     Выходит из ближайшего цикла или switch — break;
133   Ветка EConcertPackageUpdateType::Saved
134     Записывает в Action значение LOCTEXT("PackageActionSave", "Save")
135     Выходит из ближайшего цикла или switch — break;
136   Ветка default
137     Выходит из ближайшего цикла или switch — break;
140 Объявляет — FPackageDetailsRow Row { FText::FromName(InPackageInfo.PackageName), FText::FromString(LexToString(InRevision)), InModifiedBy.IsEmpty() ? LOCTEXT("UnknownUser", "Unknown") : FText::FromString(InModifiedBy), MoveTemp(Action) };
148 Вызывает DetailItems.Emplace(MakeShared<FPackageDetailsRow>(MoveTemp(Row)))
150 Если (InPackageInfo.NewPackageName != FName())
152   Объявляет — FPackageDetailsRow RenamedRow;
153   Записывает в RenamedRow.PackageName значение FText::FromString(TEXT("-> ") + InPackageInfo.NewPackageName.ToString())
154   Вызывает DetailItems.Emplace(MakeShared<FPackageDetailsRow>(MoveTemp(RenamedRow)))
157 Вызывает DetailListView->RequestListRefresh()
```

<a id="sym-149663"></a>

## SPackageDetails::HandleGenerateRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/SPackageDetails.cpp, строка 160 · function

```
TSharedRef<ITableRow> SPackageDetails::HandleGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 160–167

```
162 Возвращает SNew(SPackageDetailsRow, OwnerTable) .Revision(InItem->Revision) .Name(InItem->PackageName) .ModifiedBy(InItem->ModifiedBy) .Action(InItem->Action)
```

<a id="sym-149664"></a>

## FActivityColumn::BuildColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/ActivityColumn.cpp, строка 5 · function

```
void FActivityColumn::BuildColumnWidget(const TSharedRef<SConcertSessionActivities> & Owner,const TSharedRef<FConcertSessionActivity> & Activity,SOverlay::FScopedWidgetSlotArguments & Slot) const
```

AST · строки 5–11

```
7 Если (GenerateColumnWidgetCallback.IsBound())
9   Вызывает GenerateColumnWidgetCallback.Execute(Owner, Activity, Slot)
```

<a id="sym-149665"></a>

## FActivityColumn::ExecutePopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/ActivityColumn.cpp, строка 13 · function

```
void FActivityColumn::ExecutePopulateSearchString(const TSharedRef<SConcertSessionActivities> & Owner,const FConcertSessionActivity & Activity,TArray<FString> & ExistingSearchStrings) const
```

AST · строки 13–19

```
15 Если (PopulateSearchStringCallback.IsBound())
17   Вызывает PopulateSearchStringCallback.Execute(Owner, Activity, ExistingSearchStrings)
```

<a id="sym-149666"></a>

## UE::ConcertSharedSlate::Private::GetActivityDateTime

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 17 · function

```
FText UE::ConcertSharedSlate::Private::GetActivityDateTime(const FConcertSessionActivity & Activity,ETimeFormat TimeFormat)
```

AST · строки 17–20

```
19 Возвращает TimeFormat == ETimeFormat::Relative ? ConcertFrontendUtils::FormatRelativeTime(Activity.Activity.EventTime) : FText::AsDateTime(Activity.Activity.EventTime)
```

<a id="sym-149667"></a>

## UE::ConcertSharedSlate::ActivityColumn::DateTime

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 30 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::DateTime()
```

Границы Ctags · строки 30–59

```
32 Возвращает FActivityColumn( SHeaderRow::Column(DateTimeColumnId) .DefaultLabel(LOCTEXT("DateTime", "Date/Time")) .FillSized(160) ) .ColumnSortOrder(static_cast<int32>(EPredefinedColumnOrder::DateTime)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([TimeFormat = Owner->GetTimeFormat(), WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]() { if (const TSharedPtr<FConcertSessionActivity> ItemPin = WeakActivity.Pin()) { return Private::GetActivityDateTime(*ItemPin, TimeFormat.Get()); } return FText::GetEmpty(); }) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { OutSearchStrings.Add(Private::GetActivityDateTime(Activity, Owner->GetTimeFormat().Get()).ToString()); }))
```

<a id="sym-149668"></a>

## UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 39 · function

```
UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0102(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 39–54

```
38 Захват лямбды — []
40 Операция — Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([TimeFormat = Owner->GetTimeFormat(), WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]() { if (const TSharedPtr<FConcertSessionActivity> ItemPin = WeakActivity.Pin()) { return Private::GetActivityDateTime(*ItemPin, TimeFormat.Get()); } return FText::GetEmpty(); }) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-149669"></a>

## UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0102::__anon1733b6cb0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 45 · function

```
UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0102::__anon1733b6cb0202()
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — [TimeFormat = Owner->GetTimeFormat(), WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]
46 Если (const TSharedPtr<FConcertSessionActivity> ItemPin = WeakActivity.Pin())
48   Возвращает Private::GetActivityDateTime(*ItemPin, TimeFormat.Get())
50 Возвращает FText::GetEmpty()
```

<a id="sym-149670"></a>

## UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 56 · function

```
UE::ConcertSharedSlate::ActivityColumn::DateTime::__anon1733b6cb0302(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Вызывает OutSearchStrings.Add(Private::GetActivityDateTime(Activity, Owner->GetTimeFormat().Get()).ToString())
```

<a id="sym-149671"></a>

## UE::ConcertSharedSlate::ActivityColumn::Summary

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 61 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Summary()
```

Границы Ctags · строки 61–94

```
63 Возвращает FActivityColumn( SHeaderRow::Column(SummaryColumnId) .DefaultLabel(LOCTEXT("Summary", "Summary")) .ShouldGenerateWidget(true) ) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { const FConcertSyncActivitySummary* Summary = Activity->ActivitySummary.Cast<FConcertSyncActivitySummary>(); constexpr bool bRichText = true; const FText SummaryText = Summary ? Summary->ToDisplayText(FText::GetEmpty(), bRichText) : FText::GetEmpty(); Slot .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(FConcertFrontendStyle::Get().Get()) .Text(SummaryText) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { if (const FConcertSyncActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncActivitySummary>(); Summary) { const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Activity.EndpointId); const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty(); constexpr bool bRichText = false; OutSearchStrings.Add(Summary->ToDisplayText(ClientName, bRichText).ToString()); } }))
```

<a id="sym-149672"></a>

## UE::ConcertSharedSlate::ActivityColumn::Summary::__anon1733b6cb0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 69 · function

```
UE::ConcertSharedSlate::ActivityColumn::Summary::__anon1733b6cb0402(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — []
70 Объявляет — const FConcertSyncActivitySummary* Summary = Activity->ActivitySummary.Cast<FConcertSyncActivitySummary>();
71 Объявляет — constexpr bool bRichText = true;
72 Объявляет — const FText SummaryText = Summary ? Summary->ToDisplayText(FText::GetEmpty(), bRichText) : FText::GetEmpty();
73 Операция — Slot .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(FConcertFrontendStyle::Get().Get()) .Text(SummaryText) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-149673"></a>

## UE::ConcertSharedSlate::ActivityColumn::Summary::__anon1733b6cb0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 83 · function

```
UE::ConcertSharedSlate::ActivityColumn::Summary::__anon1733b6cb0502(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 83–93

```
82 Захват лямбды — []
84 Если (const FConcertSyncActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncActivitySummary>(); Summary)
87   Объявляет — const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Activity.EndpointId);
88   Объявляет — const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty();
90   Объявляет — constexpr bool bRichText = false;
91   Вызывает OutSearchStrings.Add(Summary->ToDisplayText(ClientName, bRichText).ToString())
```

<a id="sym-149674"></a>

## UE::ConcertSharedSlate::ActivityColumn::AvatarColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 96 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::AvatarColor()
```

Границы Ctags · строки 96–119

```
98 Возвращает FActivityColumn( SHeaderRow::Column(AvatarColorColumnId) .DefaultLabel(INVTEXT("")) .FixedWidth(8) .ShouldGenerateWidget(true) ) .ColumnSortOrder(static_cast<int32>(EPredefinedColumnOrder::AvatarColor)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity->Activity.EndpointId); const FLinearColor AvatarColor = ClientInfo ? ClientInfo->AvatarColor : FConcertFrontendStyle::Get()->GetColor("Concert.DisconnectedColor"); Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SColorBlock) .Color(AvatarColor) .Size(FVector2D(4.f, 16.f)) ]; }))
```

<a id="sym-149675"></a>

## UE::ConcertSharedSlate::ActivityColumn::AvatarColor::__anon1733b6cb0602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 106 · function

```
UE::ConcertSharedSlate::ActivityColumn::AvatarColor::__anon1733b6cb0602(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 106–118

```
105 Захват лямбды — []
107 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity->Activity.EndpointId);
108 Объявляет — const FLinearColor AvatarColor = ClientInfo ? ClientInfo->AvatarColor : FConcertFrontendStyle::Get()->GetColor("Concert.DisconnectedColor");
109 Операция — Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SColorBlock) .Color(AvatarColor) .Size(FVector2D(4.f, 16.f)) ]
```

<a id="sym-149676"></a>

## UE::ConcertSharedSlate::ActivityColumn::ClientName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 121 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::ClientName()
```

Границы Ctags · строки 121–150

```
123 Возвращает FActivityColumn( SHeaderRow::Column(ClientNameColumnId) .DefaultLabel(LOCTEXT("Client", "Client")) .FillSized(80) ) .ColumnSortOrder(static_cast<int32>(EPredefinedColumnOrder::ClientName)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Get().Activity.EndpointId); const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty(); Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ClientName) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { if (const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Activity.EndpointId)) { const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty(); OutSearchStrings.Add(ClientName.ToString()); } }))
```

<a id="sym-149677"></a>

## UE::ConcertSharedSlate::ActivityColumn::ClientName::__anon1733b6cb0702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 130 · function

```
UE::ConcertSharedSlate::ActivityColumn::ClientName::__anon1733b6cb0702(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 130–141

```
129 Захват лямбды — []
131 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Get().Activity.EndpointId);
132 Объявляет — const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty();
134 Операция — Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ClientName) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-149678"></a>

## UE::ConcertSharedSlate::ActivityColumn::ClientName::__anon1733b6cb0802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 143 · function

```
UE::ConcertSharedSlate::ActivityColumn::ClientName::__anon1733b6cb0802(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 143–149

```
142 Захват лямбды — []
144 Если (const TOptional<FConcertClientInfo> ClientInfo = Owner->GetClientInfo(Activity.Activity.EndpointId))
146   Объявляет — const FText ClientName = ClientInfo ? FText::AsCultureInvariant(ClientInfo->DisplayName) : FText::GetEmpty();
147   Вызывает OutSearchStrings.Add(ClientName.ToString())
```

<a id="sym-149679"></a>

## UE::ConcertSharedSlate::ActivityColumn::Operation

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 152 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Operation()
```

Границы Ctags · строки 152–174

```
154 Возвращает FActivityColumn( SHeaderRow::Column(OperationColumnId) .DefaultLabel(LOCTEXT("Operation", "Operation")) .FillSized(160) ) .ColumnSortOrder(static_cast<int32>(EPredefinedColumnOrder::Operation)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Private::GetOperationName(*Activity)) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { OutSearchStrings.Add(Private::GetOperationName(Activity).ToString()); }))
```

<a id="sym-149680"></a>

## UE::ConcertSharedSlate::ActivityColumn::Operation::__anon1733b6cb0902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 161 · function

```
UE::ConcertSharedSlate::ActivityColumn::Operation::__anon1733b6cb0902(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 161–169

```
160 Захват лямбды — []
162 Операция — Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Private::GetOperationName(*Activity)) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-149681"></a>

## UE::ConcertSharedSlate::ActivityColumn::Operation::__anon1733b6cb0a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 171 · function

```
UE::ConcertSharedSlate::ActivityColumn::Operation::__anon1733b6cb0a02(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — []
172 Вызывает OutSearchStrings.Add(Private::GetOperationName(Activity).ToString())
```

<a id="sym-149682"></a>

## UE::ConcertSharedSlate::ActivityColumn::Package

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 176 · function

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Package()
```

Границы Ctags · строки 176–198

```
178 Возвращает FActivityColumn( SHeaderRow::Column(PackageColumnId) .DefaultLabel(LOCTEXT("Package", "Package")) .FillSized(200) ) .ColumnSortOrder(static_cast<int32>(EPredefinedColumnOrder::Package)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Private::GetPackageName(*Activity)) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { OutSearchStrings.Add(Private::GetPackageName(Activity).ToString()); }))
```

<a id="sym-149683"></a>

## UE::ConcertSharedSlate::ActivityColumn::Package::__anon1733b6cb0b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 185 · function

```
UE::ConcertSharedSlate::ActivityColumn::Package::__anon1733b6cb0b02(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 185–193

```
184 Захват лямбды — []
186 Операция — Slot .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Private::GetPackageName(*Activity)) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-149684"></a>

## UE::ConcertSharedSlate::ActivityColumn::Package::__anon1733b6cb0c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/PredefinedActivityColumns.cpp, строка 195 · function

```
UE::ConcertSharedSlate::ActivityColumn::Package::__anon1733b6cb0c02(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — []
196 Вызывает OutSearchStrings.Add(Private::GetPackageName(Activity).ToString())
```

<a id="sym-149685"></a>

## ConcertSessionActivityUtils::GetSummary

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 38 · function

```
FText ConcertSessionActivityUtils::GetSummary(const FConcertSessionActivity & Activity,const FText & ClientName,bool bAsRichText)
```

AST · строки 38–46

```
40 Если (const FConcertSyncActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncActivitySummary>())
42   Возвращает Summary->ToDisplayText(ClientName, bAsRichText)
45 Возвращает FText::GetEmpty()
```

<a id="sym-149686"></a>

## ConcertSessionActivityUtils::GetClientName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 48 · function

```
FText ConcertSessionActivityUtils::GetClientName(const TOptional<FConcertClientInfo> & InActivityClient)
```

AST · строки 48–51

```
50 Возвращает InActivityClient ? FText::AsCultureInvariant(InActivityClient->DisplayName) : FText::GetEmpty()
```

<a id="sym-149687"></a>

## ConcertSessionActivityUtils::GetClientName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 53 · function

```
FText ConcertSessionActivityUtils::GetClientName(const FConcertClientInfo * InActivityClient)
```

AST · строки 53–56

```
55 Возвращает InActivityClient ? FText::AsCultureInvariant(InActivityClient->DisplayName) : FText::GetEmpty()
```

<a id="sym-149688"></a>

## SConcertSessionActivityRow::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 67 · prototype

```
SConcertSessionActivityRow::DECLARE_DELEGATE_RetVal_OneParam(const FActivityColumn *,FGetColumn,const FName & ColumnId)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (const FActivityColumn *,FGetColumn,const FName & ColumnId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-149689"></a>

## SConcertSessionActivityRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 71 · function

```
SConcertSessionActivityRow::SLATE_BEGIN_ARGS(SConcertSessionActivityRow)
```

AST · строки 71–74

```
72 Инициализирует — : _OnMakeColumnOverlayWidget() , _DarkenMutedActivities(true)
74 Пустое тело функции.
```

<a id="sym-149690"></a>

## SConcertSessionActivityRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 76 · prototype

```
SConcertSessionActivityRow::SLATE_ARGUMENT(SConcertSessionActivities::FMakeColumnOverlayWidgetFunc,OnMakeColumnOverlayWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Function invoked when generating a row to add a widget above the column widget.
```

<a id="sym-149691"></a>

## SConcertSessionActivityRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 91 · prototype

```
TSharedRef<SWidget> SConcertSessionActivityRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149695)

Комментарий исходника

```
Generates the widget representing this row.
```

<a id="sym-149692"></a>

## SConcertSessionActivityRow::GetClientName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 96 · function

```
FText SConcertSessionActivityRow::GetClientName() const
```

AST · строки 96–96

```
96 Возвращает ClientName
```

<a id="sym-149693"></a>

## SConcertSessionActivityRow::MakeTooltipText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 99 · prototype

```
FText SConcertSessionActivityRow::MakeTooltipText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149696)

Комментарий исходника

```
Generates the tooltip for this row.
```

<a id="sym-149694"></a>

## SConcertSessionActivityRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 112 · function

```
void SConcertSessionActivityRow::Construct(const FArguments & InArgs,TSharedRef<SConcertSessionActivities> InOwner,TSharedRef<FConcertSessionActivity> InActivity,FGetColumn InColumnGetter,const TOptional<FConcertClientInfo> & InActivityClient,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 112–132

```
114 Вызывает check(InColumnGetter.IsBound())
115 Записывает в Owner значение InOwner
116 Записывает в Activity значение InActivity
117 Записывает в ColumnGetter значение InColumnGetter
119 Записывает в OnMakeColumnOverlayWidget значение InArgs._OnMakeColumnOverlayWidget
120 Записывает в AbsoluteDateTime значение ConcertFrontendUtils::FormatTime(InActivity->Activity.EventTime, ETimeFormat::Absolute)
121 Записывает в ClientName значение ConcertSessionActivityUtils::GetClientName(InActivityClient)
122 Записывает в bDarkenMutedActivities значение InArgs._DarkenMutedActivities
125 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionActivity>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
127 Объявляет — const bool bDarkenMutedActivity = bDarkenMutedActivities && (InActivity->Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None;
128 Если (InActivity->Activity.bIgnored || bDarkenMutedActivity)
130   Вызывает SetColorAndOpacity(FLinearColor(0.5, 0.5, 0.5, 0.5))
```

<a id="sym-149695"></a>

## SConcertSessionActivityRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 134 · function

```
TSharedRef<SWidget> SConcertSessionActivityRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 134–160

```
136 Объявляет — const TSharedPtr<SConcertSessionActivities> OwnerPin = Owner.Pin();
137 Объявляет — const TSharedPtr<FConcertSessionActivity> ActivityPin = Activity.Pin();
138 Вызывает check(OwnerPin && ActivityPin)
140 Объявляет — const TSharedRef<SOverlay> Overlay = SNew(SOverlay);
141 Если (const FActivityColumn* Column = ColumnGetter.Execute(ColumnId))
143   Объявляет — SOverlay::FScopedWidgetSlotArguments WidgetSlot = Overlay->AddSlot();
144   Вызывает Column->BuildColumnWidget(OwnerPin.ToSharedRef(), ActivityPin.ToSharedRef(), WidgetSlot)
147 Если (OnMakeColumnOverlayWidget.IsBound())
149   Если (TSharedPtr<SWidget> OverlayedWidget = OnMakeColumnOverlayWidget.Execute(SharedThis(this), ActivityPin, ColumnId))
151     Операция — Overlay->AddSlot() [ OverlayedWidget.ToSharedRef() ]
158 Вызывает SetToolTipText(TAttribute<FText>(this, &SConcertSessionActivityRow::MakeTooltipText))
159 Возвращает Overlay
```

<a id="sym-149696"></a>

## SConcertSessionActivityRow::MakeTooltipText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 162 · function

```
FText SConcertSessionActivityRow::MakeTooltipText() const
```

AST · строки 162–206

```
164 Если (TSharedPtr<FConcertSessionActivity> ActivityPin = Activity.Pin())
166   Объявляет — const FText Client = GetClientName();
167   Объявляет — const FText Operation = UE::ConcertSharedSlate::Private::GetOperationName(*ActivityPin);
168   Объявляет — const FText Package = UE::ConcertSharedSlate::Private::GetPackageName(*ActivityPin);
169   Объявляет — const FText Summary = ConcertSessionActivityUtils::GetSummary(*ActivityPin, Client, /*bAsRichText*/false);
171   Объявляет — FTextBuilder TextBuilder;
173   Если (!Operation.IsEmpty())
175     Вызывает TextBuilder.AppendLine(Operation)
178   Вызывает TextBuilder.AppendLineFormat(LOCTEXT("ActivityRowTooltip_DateTime", "{0} ({1})"), AbsoluteDateTime, ConcertFrontendUtils::FormatRelativeTime(ActivityPin->Activity.EventTime))
180   Если (!Package.IsEmpty())
182     Вызывает TextBuilder.AppendLine(Package)
185   Если (!Summary.IsEmpty())
187     Вызывает TextBuilder.AppendLine(Summary)
190   Если (ActivityPin->Activity.bIgnored)
192     Вызывает TextBuilder.AppendLine()
193     Вызывает TextBuilder.AppendLine(LOCTEXT("IgnoredActivity", "** This activity cannot be recovered (likely recorded during a Multi-User session). It is displayed for crash inspection only. It will be ignored on restore."))
196   Объявляет — const bool bDarkenMutedActivity = bDarkenMutedActivities && (ActivityPin->Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None;
197   Если (bDarkenMutedActivity)
199     Вызывает TextBuilder.AppendLine(LOCTEXT("MutedActivity", "** This activity is muted."))
202   Возвращает TextBuilder.ToText()
205 Возвращает FText::GetEmpty()
```

<a id="sym-149697"></a>

## SConcertSessionActivities::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 208 · function

```
void SConcertSessionActivities::Construct(const FArguments & InArgs)
```

AST · строки 208–371

```
210 Записывает в FetchActivitiesFn значение InArgs._OnFetchActivities
211 Записывает в GetActivityUserFn значение InArgs._OnMapActivityToClient
212 Записывает в GetTransactionEventFn значение InArgs._OnGetTransactionEvent
213 Записывает в GetPackageEventFn значение InArgs._OnGetPackageEvent
214 Записывает в MakeColumnOverlayWidgetFn значение InArgs._OnMakeColumnOverlayWidget
215 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
217 Записывает в HighlightText значение InArgs._HighlightText
219 Записывает в TimeFormat значение InArgs._TimeFormat
220 Записывает в ConnectionActivitiesVisibility значение InArgs._ConnectionActivitiesVisibility
221 Записывает в LockActivitiesVisibility значение InArgs._LockActivitiesVisibility
222 Записывает в PackageActivitiesVisibility значение InArgs._PackageActivitiesVisibility
223 Записывает в TransactionActivitiesVisibility значение InArgs._TransactionActivitiesVisibility
224 Записывает в ReplicationActivitiesVisibility значение InArgs._ReplicationActivitiesVisibility
225 Записывает в IgnoredActivitiesVisibility значение InArgs._IgnoredActivitiesVisibility
226 Записывает в DetailsAreaVisibility значение InArgs._DetailsAreaVisibility
227 Записывает в bAutoScrollDesired значение InArgs._IsAutoScrollEnabled
228 Записывает в bDarkenMutedActivities значение InArgs._DarkenMutedActivities
230 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const FConcertSessionActivity&>>(TTextFilter<const FConcertSessionActivity&>::FItemToStringArray::CreateSP(this, &SConcertSessionActivities::PopulateSearchStrings))
231 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SConcertSessionActivities::OnActivityFilterUpdated)
233 Если (InArgs._UndoHistoryReflectionProvider)
235   Записывает в ConcertReflectionDataProvider значение InArgs._UndoHistoryReflectionProvider
237 Объявляет — const TSharedRef<UE::UndoHistory::IReflectionDataProvider> ReflectionDataProvider = ConcertReflectionDataProvider ? ConcertReflectionDataProvider->ToSharedRef() : UE::UndoHistory::CreateDefaultReflectionProvider();
240 Вызывает CreateHeaderRow(InArgs)
241 Записывает в ActiveFilterFlags значение QueryActiveActivityFilters()
242 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) // Activity List +SSplitter::Slot() .Value(0.75) [ SNew(SOverlay) +SOverlay::Slot() // Activity list itself. [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(0) [ SAssignNew(ActivityView, SListView<TSharedPtr<FConcertSessionActivity>>) .ListItemsSource(&Activities) .OnGenerateRow(this, &SConcertSessionActivities::OnGenerateActivityRowWidget) .SelectionMode(InArgs._SelectionMode.Get(ESelectionMode::Single)) .AllowOverscroll(EAllowOverscroll::No) .OnListViewScrolled(this, &SConcertSessionActivities::OnListViewScrolled) .OnSelectionChanged(this, &SConcertSessionActivities::OnListViewSelectionChanged) .HeaderRow(HeaderRow) .OnContextMenuOpening_Lambda([this]() -> TSharedPtr<SWidget> { if (ActivityView->GetSelectedItems().Num() == 0) { return UE::ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), {}, true); } if (OnContextMenuOpening.IsBound()) { return OnContextMenuOpening.Execute(); } return {}; }) ] ] +SOverlay::Slot() // Display a reason why no activities are shown. .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility_Lambda([TextAttr = InArgs._NoActivitiesReasonText](){ return TextAttr.Get().IsEmptyOrWhitespace() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(InArgs._NoActivitiesReasonText) .Justification(ETextJustify::Center) ] ] // Activity details. +SSplitter::Slot() .Value(0.25) .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SConcertSessionActivities::GetDetailsAreaSizeRule)) [ SAssignNew(ExpandableDetails, SExpandableArea) .Visibility(GetDetailAreaVisibility()) .InitiallyCollapsed(true) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*ExpandableDetails); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(this, &SConcertSessionActivities::OnDetailsAreaExpansionChanged) .Padding(0.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Details", "Details")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SScrollBox) .ScrollBarThickness(FVector2D(12.0f, 5.0f)) // To have same thickness than the ListView scroll bar. +SScrollBox::Slot() [ SAssignNew(TransactionDetailsPanel, SUndoHistoryDetails, ReflectionDataProvider) .Visibility(EVisibility::Collapsed) ] +SScrollBox::Slot() [ SAssignNew(PackageDetailsPanel, SPackageDetails) .Visibility(EVisibility::Collapsed) ] ] +SOverlay::Slot() [ SAssignNew(NoDetailsPanel, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(EVisibility::Visible) [ SNew(STextBlock) .Text(this, &SConcertSessionActivities::GetNoDetailsText) ] ] +SOverlay::Slot() [ SAssignNew(LoadingDetailsPanel, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(EVisibility::Collapsed) [ SNew(SThrobber) ] ] ] ] ]
365 Вызывает FetchActivities()
367 Если (bAutoScrollDesired)
369   Вызывает FSlateApplication::Get().OnPostTick().AddSP(this, &SConcertSessionActivities::OnPostTick)
```

<a id="sym-149698"></a>

## SConcertSessionActivities::Construct::__anon0a0f02a10102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 269 · function

```
TSharedPtr<SWidget> SConcertSessionActivities::Construct::__anon0a0f02a10102()
```

Лямбда AST · строки 269–280

```
268 Захват лямбды — [this]
270 Если (ActivityView->GetSelectedItems().Num() == 0)
272   Возвращает UE::ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), {}, true)
275 Если (OnContextMenuOpening.IsBound())
277   Возвращает OnContextMenuOpening.Execute()
279 Возвращает {}
```

<a id="sym-149699"></a>

## SConcertSessionActivities::Construct::__anon0a0f02a10202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 289 · function

```
SConcertSessionActivities::Construct::__anon0a0f02a10202()
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [TextAttr = InArgs._NoActivitiesReasonText]
289 Возвращает TextAttr.Get().IsEmptyOrWhitespace() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-149700"></a>

## SConcertSessionActivities::Construct::__anon0a0f02a10302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 304 · function

```
SConcertSessionActivities::Construct::__anon0a0f02a10302()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [this]
304 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*ExpandableDetails)
```

<a id="sym-149701"></a>

## SConcertSessionActivities::CreateHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 373 · function

```
TSharedRef<SHeaderRow> SConcertSessionActivities::CreateHeaderRow(const FArguments & InArgs)
```

AST с фрагментами · строки 373–415

```
375 Объявляет — using namespace UE::ConcertSharedSlate;
376 Объявляет — TArray<FActivityColumn> Columns = InArgs._Columns;
379 Объявляет — const bool bContainsDateTime = Columns.FindByPredicate([](const FActivityColumn& Column) { return Column.ColumnId == ActivityColumn::DateTimeColumnId; }) != nullptr;
380 Вызывает checkf(!bContainsDateTime, TEXT("DateTime is already created by SConcertSessionActivities!")) Columns.Add(ActivityColumn::DateTime())
383 Вызывает Columns.Sort([](const FActivityColumn& Left, const FActivityColumn& Right) { return Left.GetColumnSortOrderValue() < Right.GetColumnSortOrderValue(); })
386 Объявляет — const bool bContainsSummary = Columns.FindByPredicate([](const FActivityColumn& Column) { return Column.ColumnId == ActivityColumn::SummaryColumnId; }) != nullptr;
387 Вызывает checkf(!bContainsSummary, TEXT("Summary is already created by SConcertSessionActivities!")) Columns.Add(ActivityColumn::Summary())
390 Записывает в HeaderRow значение SNew(SHeaderRow) .OnHiddenColumnsListChanged_Lambda([this, SaveCallback = InArgs._SaveColumnVisibilitySnapshot]() { // bIsUpdatingColumnVisibility is true when the columns visibility is being changed by OnColumnVisibilitySettingsChanged to prevent recursion if (SaveCallback.IsBound() && !bIsUpdatingColumnVisibility) { const FColumnVisibilitySnapshot Snapshot = SnapshotColumnVisibilityState(HeaderRow.ToSharedRef()); SaveCallback.Execute(Snapshot); } })
401 Объявляет — TSet<FName> DuplicateColumnDetection;
402 Перебор — for (FActivityColumn& Column : Columns)
404   Вызывает check(!DuplicateColumnDetection.Contains(Column.ColumnId))
405   Вызывает DuplicateColumnDetection.Add(Column.ColumnId)
408   Объявляет — FActivityColumn* ManagedByHeaderRow = new FActivityColumn(MoveTemp(Column));
409   Вызывает HeaderRow->AddColumn(*ManagedByHeaderRow)
412 Объявляет — TGuardValue<bool> GuardValue(bIsUpdatingColumnVisibility, true);
413 Вызывает RestoreColumnVisibilityState(HeaderRow.ToSharedRef(), InArgs._ColumnVisibilitySnapshot)
414 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-149702"></a>

## SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 379 · function

```
SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10402(const FActivityColumn& Column)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — []
379 Возвращает Column.ColumnId == ActivityColumn::DateTimeColumnId
```

<a id="sym-149703"></a>

## SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 383 · function

```
SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10502(const FActivityColumn& Left, const FActivityColumn& Right)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — []
383 Возвращает Left.GetColumnSortOrderValue() < Right.GetColumnSortOrderValue()
```

<a id="sym-149704"></a>

## SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 386 · function

```
SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10602(const FActivityColumn& Column)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает Column.ColumnId == ActivityColumn::SummaryColumnId
```

<a id="sym-149705"></a>

## SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 392 · function

```
SConcertSessionActivities::CreateHeaderRow::__anon0a0f02a10702()
```

Лямбда AST · строки 392–399

```
391 Захват лямбды — [this, SaveCallback = InArgs._SaveColumnVisibilitySnapshot]
394 Если (SaveCallback.IsBound() && !bIsUpdatingColumnVisibility)
396   Объявляет — const FColumnVisibilitySnapshot Snapshot = SnapshotColumnVisibilityState(HeaderRow.ToSharedRef());
397   Вызывает SaveCallback.Execute(Snapshot)
```

<a id="sym-149706"></a>

## SConcertSessionActivities::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 417 · function

```
TSharedRef<ITableRow> SConcertSessionActivities::OnGenerateActivityRowWidget(TSharedPtr<FConcertSessionActivity> Activity,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 417–437

```
419 Объявляет — const TOptional<FConcertClientInfo> ActivityClient = GetActivityUserFn.IsBound() ? GetActivityUserFn.Execute(Activity->Activity.EndpointId) : TOptional<FConcertClientInfo>{};
420 Объявляет — const SConcertSessionActivityRow::FGetColumn ColumnGetter = SConcertSessionActivityRow::FGetColumn::CreateLambda([this](const FName& ColumnId) -> const FActivityColumn* { for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns()) { if (Column.ColumnId == ColumnId) { return static_cast<const FActivityColumn*>(&Column); } } checkNoEntry(); return nullptr; });
434 Возвращает SNew(SConcertSessionActivityRow, SharedThis(this), Activity.ToSharedRef(), ColumnGetter, ActivityClient, OwnerTable) .OnMakeColumnOverlayWidget(MakeColumnOverlayWidgetFn) .DarkenMutedActivities(bDarkenMutedActivities)
```

<a id="sym-149707"></a>

## SConcertSessionActivities::OnGenerateActivityRowWidget::__anon0a0f02a10802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 421 · function

```
const FActivityColumn * SConcertSessionActivities::OnGenerateActivityRowWidget::__anon0a0f02a10802(const FName& ColumnId)
```

Лямбда AST · строки 421–432

```
420 Захват лямбды — [this]
422 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
424   Если (Column.ColumnId == ColumnId)
426     Возвращает static_cast<const FActivityColumn*>(&Column)
430 Вызывает checkNoEntry()
431 Возвращает nullptr
```

<a id="sym-149708"></a>

## SConcertSessionActivities::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 439 · function

```
void SConcertSessionActivities::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 439–449

```
441 Объявляет — EConcertActivityFilterFlags LatestFilterFlags = QueryActiveActivityFilters();
442 Если (ActiveFilterFlags != LatestFilterFlags)
444   Записывает в ActiveFilterFlags значение LatestFilterFlags
445   Вызывает OnActivityFilterUpdated()
448 Вызывает FetchActivities()
```

<a id="sym-149709"></a>

## SConcertSessionActivities::GetNoDetailsText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 451 · function

```
FText SConcertSessionActivities::GetNoDetailsText() const
```

AST · строки 451–456

```
453 Возвращает GetSelectedActivity() ? LOCTEXT("NoDetails_NotAvailable", "The selected activity doesn't have details to display.") : LOCTEXT("NoDetails_NoActivitySelected", "Select an activity to view its details.")
```

<a id="sym-149710"></a>

## SConcertSessionActivities::OnPostTick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 458 · function

```
void SConcertSessionActivities::OnPostTick(float)
```

AST · строки 458–474

```
465 Если (bActivityViewScrolled)
467   Записывает в bUserScrolling значение !ActivityView->GetScrollDistanceRemaining().IsNearlyZero()
468   Записывает в bActivityViewScrolled значение false
470 Иначе
470   Если (bAutoScrollDesired && !bUserScrolling && ActivityView->GetScrollDistanceRemaining().Y > 0)
472     Вызывает ActivityView->ScrollToBottom()
```

<a id="sym-149711"></a>

## SConcertSessionActivities::OnListViewScrolled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 476 · function

```
void SConcertSessionActivities::OnListViewScrolled(double InScrollOffset)
```

AST · строки 476–487

```
478 Записывает в bActivityViewScrolled значение true
480 Если (FetchActivitiesFn.IsBound())
482   Если (!bAllActivitiesFetched && ActivityView->GetScrollDistance().Y > 0.7)
484     Обновляет DesiredActivitiesCount операцией += с ActivitiesPerRequest
```

<a id="sym-149712"></a>

## SConcertSessionActivities::OnListViewSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 489 · function

```
void SConcertSessionActivities::OnListViewSelectionChanged(TSharedPtr<FConcertSessionActivity> InActivity,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateDetailArea с аргументами InActivity. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает UpdateDetailArea(InActivity)
```

<a id="sym-149713"></a>

## SConcertSessionActivities::OnDetailsAreaExpansionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 494 · function

```
void SConcertSessionActivities::OnDetailsAreaExpansionChanged(bool bExpanded)
```

AST · строки 494–498

```
496 Записывает в bDetailsAreaExpanded значение bExpanded
497 Вызывает UpdateDetailArea(bDetailsAreaExpanded ? GetSelectedActivity() : nullptr)
```

<a id="sym-149714"></a>

## SConcertSessionActivities::UpdateDetailArea

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 500 · function

```
void SConcertSessionActivities::UpdateDetailArea(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

AST · строки 500–518

```
502 Если (DetailsAreaVisibility != EVisibility::Visible || !bDetailsAreaExpanded)
504   Завершает вызов без значения
506 Иначе
506   Если (!InSelectedActivity.IsValid())
508     Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
510   Иначе
510     Если (InSelectedActivity->EventPayload)
512       Вызывает UpdateDetailsByEventPayload(InSelectedActivity)
514     Иначе
516       Вызывает UpdateDetailsByRequest(InSelectedActivity)
```

<a id="sym-149715"></a>

## SConcertSessionActivities::UpdateDetailsByEventPayload

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 520 · function

```
void SConcertSessionActivities::UpdateDetailsByEventPayload(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

AST · строки 520–547

```
522 Операция — static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, you may want to update this function");
523 Если (InSelectedActivity->Activity.EventType == EConcertSyncActivityEventType::Transaction)
525   Объявляет — FConcertSyncTransactionEvent TransactionEvent;
526   Вызывает InSelectedActivity->EventPayload->GetTypedPayload(TransactionEvent)
527   Если (TransactionEvent.Transaction.ExportedObjects.Num())
529     Вызывает DisplayTransactionDetails(*InSelectedActivity, TransactionEvent.Transaction)
531   Иначе
533     Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
536 Иначе
536   Если (InSelectedActivity->Activity.EventType == EConcertSyncActivityEventType::Package)
538     Объявляет — FConcertSyncPackageEvent PackageEvent;
539     Вызывает InSelectedActivity->EventPayload->GetTypedPayload(PackageEvent)
540     Вызывает checkf(!PackageEvent.Package.HasPackageData(), TEXT("UI should only request the package meta data because the package data is not useful and can be very large"))
541     Вызывает DisplayPackageDetails(*InSelectedActivity, PackageEvent.PackageRevision, PackageEvent.Package.Info)
543   Иначе
545     Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
```

<a id="sym-149716"></a>

## SConcertSessionActivities::UpdateDetailsByRequest

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 549 · function

```
void SConcertSessionActivities::UpdateDetailsByRequest(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

AST · строки 549–597

```
551 Если (InSelectedActivity->Activity.EventType == EConcertSyncActivityEventType::Transaction && GetTransactionEventFn.IsBound())
553   Вызывает SetDetailsPanelVisibility(LoadingDetailsPanel.Get())
554   Объявляет — TWeakPtr<SConcertSessionActivities> WeakSelf = SharedThis(this);
555   Вызывает GetTransactionEventFn.Execute(*InSelectedActivity).Next([WeakSelf, InSelectedActivity](const TOptional<FConcertSyncTransactionEvent>& TransactionEvent) { if (TSharedPtr<SConcertSessionActivities> Self = WeakSelf.Pin()) // If 'this' object hasn't been deleted. { if (Self->GetSelectedActivity() == InSelectedActivity) // Ensure the activity is still selected. { if (TransactionEvent.IsSet() && TransactionEvent->Transaction.ExportedObjects.Num()) { Self->DisplayTransactionDetails(*InSelectedActivity, TransactionEvent.GetValue().Transaction); } else { Self->SetDetailsPanelVisibility(Self->NoDetailsPanel.Get()); } } // else -> The details panel is presenting information for another activity (or no activity). } // else -> The widget was deleted. })
575 Иначе
575   Если (InSelectedActivity->Activity.EventType == EConcertSyncActivityEventType::Package && GetPackageEventFn.IsBound())
577     Вызывает SetDetailsPanelVisibility(LoadingDetailsPanel.Get())
578     Объявляет — FConcertSyncPackageEventMetaData PackageEventMetaData;
579     Если (GetPackageEventFn.Execute(*InSelectedActivity, PackageEventMetaData))
581       Вызывает DisplayPackageDetails(*InSelectedActivity, PackageEventMetaData.PackageRevision, PackageEventMetaData.PackageInfo)
583     Иначе
585       Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
588   Иначе
588     Если (InSelectedActivity->Activity.EventType == EConcertSyncActivityEventType::Replication)
591       Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
593     Иначе
595       Вызывает SetDetailsPanelVisibility(NoDetailsPanel.Get())
```

<a id="sym-149717"></a>

## SConcertSessionActivities::UpdateDetailsByRequest::__anon0a0f02a10902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 556 · function

```
SConcertSessionActivities::UpdateDetailsByRequest::__anon0a0f02a10902(const TOptional<FConcertSyncTransactionEvent>& TransactionEvent)
```

Лямбда AST · строки 556–573

```
555 Захват лямбды — [WeakSelf, InSelectedActivity]
557 Если (TSharedPtr<SConcertSessionActivities> Self = WeakSelf.Pin())
559   Если (Self->GetSelectedActivity() == InSelectedActivity)
561     Если (TransactionEvent.IsSet() && TransactionEvent->Transaction.ExportedObjects.Num())
563       Вызывает Self->DisplayTransactionDetails(*InSelectedActivity, TransactionEvent.GetValue().Transaction)
565     Иначе
567       Вызывает Self->SetDetailsPanelVisibility(Self->NoDetailsPanel.Get())
```

<a id="sym-149718"></a>

## SConcertSessionActivities::QueryActiveActivityFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 599 · function

```
EConcertActivityFilterFlags SConcertSessionActivities::QueryActiveActivityFilters() const
```

AST · строки 599–630

```
602 Объявляет — EConcertActivityFilterFlags ActiveFlags = EConcertActivityFilterFlags::ShowAll;
604 Если (ConnectionActivitiesVisibility.Get() != EVisibility::Visible)
606   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HideConnectionActivities
608 Если (LockActivitiesVisibility.Get() != EVisibility::Visible)
610   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HideLockActivities
612 Если (PackageActivitiesVisibility.Get() != EVisibility::Visible)
614   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HidePackageActivities
616 Если (TransactionActivitiesVisibility.Get() != EVisibility::Visible)
618   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HideTransactionActivities
620 Если (ReplicationActivitiesVisibility.Get() != EVisibility::Visible)
622   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HideReplicationActivities
624 Если (IgnoredActivitiesVisibility.Get() != EVisibility::Visible)
626   Обновляет ActiveFlags операцией |= с EConcertActivityFilterFlags::HideIgnoredActivities
629 Возвращает ActiveFlags
```

<a id="sym-149719"></a>

## SConcertSessionActivities::OnActivityFilterUpdated

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 632 · function

```
void SConcertSessionActivities::OnActivityFilterUpdated()
```

AST · строки 632–661

```
635 Объявляет — TSharedPtr<FConcertSessionActivity> SelectedActivity = GetSelectedActivity();
638 Вызывает Activities.Reset(AllActivities.Num())
641 Перебор — for (TSharedPtr<FConcertSessionActivity>& Activity : AllActivities)
643   Если (PassesFilters(*Activity))
645     Вызывает Activities.Add(Activity)
650 Если (SelectedActivity && Activities.Contains(SelectedActivity))
652   Вызывает ActivityView->SetItemSelection(SelectedActivity, true)
653   Вызывает ActivityView->RequestScrollIntoView(SelectedActivity)
655 Иначе
655   Если (bAutoScrollDesired && !bUserScrolling)
657     Вызывает ActivityView->ScrollToBottom()
660 Вызывает ActivityView->RequestListRefresh()
```

<a id="sym-149720"></a>

## SConcertSessionActivities::FetchActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 663 · function

```
void SConcertSessionActivities::FetchActivities()
```

AST · строки 663–725

```
665 Если (!FetchActivitiesFn.IsBound())
667   Завершает вызов без значения
670 Объявляет — bool bRefresh = false;
673 Если (!bAllActivitiesFetched && (Activities.Num() < DesiredActivitiesCount))
675   Объявляет — FText ErrorMsg;
676   Объявляет — int32 FetchCount = 0;
677   Объявляет — int32 StartInsertPos = AllActivities.Num();
679   Записывает в bAllActivitiesFetched значение FetchActivitiesFn.Execute(AllActivities, FetchCount, ErrorMsg)
680   Если (ErrorMsg.IsEmpty())
682     Если (FetchCount)
684       Цикл — for (int32 Index = StartInsertPos; Index < AllActivities.Num(); ++Index) // Append the fetched activities
686         Если (PassesFilters(*AllActivities[Index]))
688           Вызывает Activities.Add(AllActivities[Index])
689           Записывает в bRefresh значение true
692         Если (AllActivities[Index]->Activity.bIgnored)
694           Операция — ++IgnoredActivityNum
699   Иначе
701     Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
702     Записывает в NotificationConfig.bIsHeadless значение false
703     Записывает в NotificationConfig.bKeepOpenOnFailure значение true
704     Записывает в NotificationConfig.LogCategory значение &LogConcert
706     Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
707     Вызывает Notification.SetComplete(LOCTEXT("FetchError", "Failed to retrieve session activities"), ErrorMsg, /*Success*/ false)
711 Если (Activities.Num() && ActivityView->GetSelectedItems().Num() == 0)
713   Вызывает ActivityView->SetItemSelection(Activities[0], true)
716 Если (bRefresh)
718   Если (bAutoScrollDesired && !bUserScrolling)
720     Вызывает ActivityView->ScrollToBottom()
723   Вызывает ActivityView->RequestListRefresh()
```

<a id="sym-149721"></a>

## SConcertSessionActivities::Append

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 727 · function

```
void SConcertSessionActivities::Append(TSharedPtr<FConcertSessionActivity> Activity)
```

AST · строки 727–746

```
729 Если (Activity->Activity.bIgnored)
731   Операция — ++IgnoredActivityNum
734 Вызывает AllActivities.Add(Activity)
735 Если (PassesFilters(*Activity))
737   Вызывает Activities.Add(MoveTemp(Activity))
739   Если (bAutoScrollDesired && !bUserScrolling)
741     Вызывает ActivityView->ScrollToBottom()
744   Вызывает ActivityView->RequestListRefresh()
```

<a id="sym-149722"></a>

## SConcertSessionActivities::RequestRefresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 748 · function

```
void SConcertSessionActivities::RequestRefresh()
```

Передаёт управление ActivityView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает ActivityView->RequestListRefresh()
```

<a id="sym-149723"></a>

## SConcertSessionActivities::ResetActivityList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 753 · function

```
void SConcertSessionActivities::ResetActivityList()
```

AST · строки 753–762

```
755 Вызывает Activities.Reset()
756 Вызывает AllActivities.Reset()
757 Вызывает ActivityView->RequestListRefresh()
758 Записывает в bAllActivitiesFetched значение false
759 Записывает в bUserScrolling значение false
760 Записывает в DesiredActivitiesCount значение ActivitiesPerRequest
761 Записывает в IgnoredActivityNum значение 0
```

<a id="sym-149724"></a>

## SConcertSessionActivities::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 764 · function

```
bool SConcertSessionActivities::PassesFilters(const FConcertSessionActivity & Activity)
```

AST · строки 764–792

```
766 Если (Activity.Activity.EventType == EConcertSyncActivityEventType::Connection && ConnectionActivitiesVisibility.Get() != EVisibility::Visible)
768   Возвращает false
770 Иначе
770   Если (Activity.Activity.EventType == EConcertSyncActivityEventType::Lock && LockActivitiesVisibility.Get() != EVisibility::Visible)
772     Возвращает false
774   Иначе
774     Если (Activity.Activity.EventType == EConcertSyncActivityEventType::Package && PackageActivitiesVisibility.Get() != EVisibility::Visible)
776       Возвращает false
778     Иначе
778       Если (Activity.Activity.EventType == EConcertSyncActivityEventType::Transaction && TransactionActivitiesVisibility.Get() != EVisibility::Visible)
780         Возвращает false
782       Иначе
782         Если (Activity.Activity.EventType == EConcertSyncActivityEventType::Replication && ReplicationActivitiesVisibility.Get() != EVisibility::Visible)
784           Возвращает false
786         Иначе
786           Если (Activity.Activity.bIgnored && IgnoredActivitiesVisibility.Get() != EVisibility::Visible)
788             Возвращает false
791 Возвращает SearchTextFilter->PassesFilter(Activity)
```

<a id="sym-149725"></a>

## SConcertSessionActivities::UpdateTextFilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 794 · function

```
FText SConcertSessionActivities::UpdateTextFilter(const FText & InFilterText)
```

AST · строки 794–798

```
796 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
797 Возвращает SearchTextFilter->GetFilterErrorText()
```

<a id="sym-149726"></a>

## SConcertSessionActivities::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 800 · function

```
void SConcertSessionActivities::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

AST · строки 800–804

```
802 Объявляет — TGuardValue<bool> GuardValue(bIsUpdatingColumnVisibility, true);
803 Вызывает UE::ConcertSharedSlate::RestoreColumnVisibilityState(GetHeaderRow().ToSharedRef(), ColumnSnapshot)
```

<a id="sym-149727"></a>

## SConcertSessionActivities::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 806 · function

```
void SConcertSessionActivities::PopulateSearchStrings(const FConcertSessionActivity & Activity,TArray<FString> & OutSearchStrings)
```

AST · строки 806–813

```
808 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
810   Объявляет — const FActivityColumn& CastColumn = static_cast<const FActivityColumn&>(Column);
811   Вызывает CastColumn.ExecutePopulateSearchString(SharedThis(this), Activity, OutSearchStrings)
```

<a id="sym-149728"></a>

## SConcertSessionActivities::GetSelectedActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 815 · function

```
TSharedPtr<FConcertSessionActivity> SConcertSessionActivities::GetSelectedActivity() const
```

AST · строки 815–819

```
817 Объявляет — TArray<TSharedPtr<FConcertSessionActivity>> SelectedItems = ActivityView->GetSelectedItems();
818 Возвращает SelectedItems.Num() ? SelectedItems[0] : nullptr
```

<a id="sym-149729"></a>

## SConcertSessionActivities::GetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 821 · function

```
TArray<TSharedPtr<FConcertSessionActivity>> SConcertSessionActivities::GetSelectedActivities() const
```

Возвращает результат ActivityView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает ActivityView->GetSelectedItems()
```

<a id="sym-149730"></a>

## SConcertSessionActivities::GetMostRecentActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 826 · function

```
TSharedPtr<FConcertSessionActivity> SConcertSessionActivities::GetMostRecentActivity() const
```

AST · строки 826–841

```
832 Если (AllActivities.Num())
834   Если (AllActivities[0]->Activity.ActivityId > AllActivities.Last()->Activity.ActivityId)
836     Возвращает AllActivities[0]
838   Возвращает AllActivities.Last()
840 Возвращает nullptr
```

<a id="sym-149731"></a>

## SConcertSessionActivities::IsLastColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 843 · function

```
bool SConcertSessionActivities::IsLastColumn(const FName & ColumnId) const
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда UE::ConcertSharedSlate::ActivityColumn::SummaryColumnId.

AST · строки 843–847

```
846 Возвращает ColumnId == UE::ConcertSharedSlate::ActivityColumn::SummaryColumnId
```

<a id="sym-149732"></a>

## SConcertSessionActivities::DisplayTransactionDetails

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 849 · function

```
void SConcertSessionActivities::DisplayTransactionDetails(const FConcertSessionActivity & Activity,const FConcertTransactionEventBase & InTransaction)
```

AST · строки 849–879

```
851 Объявляет — const FConcertSyncTransactionActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncTransactionActivitySummary>();
852 Объявляет — FString TransactionTitle = Summary ? Summary->TransactionTitle.ToString() : FString();
854 Объявляет — FTransactionDiff TransactionDiff{ InTransaction.TransactionId, TransactionTitle };
856 Перебор — for (const FConcertExportedObject& ExportedObject : InTransaction.ExportedObjects)
858   Объявляет — FTransactionObjectDeltaChange DeltaChange;
859   Вызывает Algo::Transform(ExportedObject.PropertyDatas, DeltaChange.ChangedProperties, [](const FConcertSerializedPropertyData& PropertyData) { return PropertyData.PropertyName; })
861   Записывает в DeltaChange.bHasNameChange значение ExportedObject.ObjectData.NewName != FName()
862   Записывает в DeltaChange.bHasOuterChange значение ExportedObject.ObjectData.NewOuterPathName != FName()
863   Записывает в DeltaChange.bHasExternalPackageChange значение ExportedObject.ObjectData.NewExternalPackageName != FName()
864   Записывает в DeltaChange.bHasPendingKillChange значение ExportedObject.ObjectData.bIsPendingKill
866   Объявляет — FTransactionObjectId TransactionObjectId = ExportedObject.ObjectId.ToTransactionObjectId();
867   Объявляет — TSharedPtr<FTransactionObjectEvent> Event = MakeShared<FTransactionObjectEvent>(InTransaction.TransactionId, InTransaction.OperationId, ETransactionObjectEventType::Finalized, ETransactionObjectChangeCreatedBy::TransactionRecord, FTransactionObjectChange{ TransactionObjectId, (EObjectFlags)ExportedObject.ObjectId.ObjectPersistentFlags, MoveTemp(DeltaChange) }, nullptr);
870   Вызывает TransactionDiff.DiffMap.Emplace(TransactionObjectId.ObjectPathName, MoveTemp(Event))
873 Если (ConcertReflectionDataProvider)
875   Вызывает ConcertReflectionDataProvider.GetValue()->SetTransactionContext(InTransaction)
877 Вызывает TransactionDetailsPanel->SetSelectedTransaction(MoveTemp(TransactionDiff))
878 Вызывает SetDetailsPanelVisibility(TransactionDetailsPanel.Get())
```

<a id="sym-149733"></a>

## SConcertSessionActivities::DisplayTransactionDetails::__anon0a0f02a10a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 859 · function

```
SConcertSessionActivities::DisplayTransactionDetails::__anon0a0f02a10a02(const FConcertSerializedPropertyData& PropertyData)
```

Лямбда AST · строки 859–859

```
859 Захват лямбды — []
859 Возвращает PropertyData.PropertyName
```

<a id="sym-149734"></a>

## SConcertSessionActivities::DisplayPackageDetails

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 881 · function

```
void SConcertSessionActivities::DisplayPackageDetails(const FConcertSessionActivity & Activity,int64 PackageRevision,const FConcertPackageInfo & PackageInfo)
```

AST · строки 881–887

```
883 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = GetActivityUserFn.IsBound() ? GetActivityUserFn.Execute(Activity.Activity.EndpointId) : TOptional<FConcertClientInfo>{};
885 Вызывает PackageDetailsPanel->SetPackageInfo(PackageInfo, PackageRevision, ClientInfo ? ClientInfo->DisplayName : FString())
886 Вызывает SetDetailsPanelVisibility(PackageDetailsPanel.Get())
```

<a id="sym-149735"></a>

## SConcertSessionActivities::SetDetailsPanelVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 889 · function

```
void SConcertSessionActivities::SetDetailsPanelVisibility(const SWidget * VisiblePanel)
```

AST · строки 889–895

```
891 Вызывает TransactionDetailsPanel->SetVisibility(VisiblePanel == TransactionDetailsPanel.Get() ? EVisibility::Visible : EVisibility::Collapsed)
892 Вызывает PackageDetailsPanel->SetVisibility(VisiblePanel == PackageDetailsPanel.Get() ? EVisibility::Visible : EVisibility::Collapsed)
893 Вызывает NoDetailsPanel->SetVisibility(VisiblePanel == NoDetailsPanel.Get() ? EVisibility::Visible : EVisibility::Collapsed)
894 Вызывает LoadingDetailsPanel->SetVisibility(VisiblePanel == LoadingDetailsPanel.Get() ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-149736"></a>

## FConcertSessionActivitiesOptions::MakeStatusBar

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 897 · function

```
TSharedRef<SWidget> FConcertSessionActivitiesOptions::MakeStatusBar(TAttribute<int32> Total,TAttribute<int32> Displayed)
```

AST · строки 897–908

```
899 Возвращает SNew(STextBlock) .Text_Lambda([Total = MoveTemp(Total), Displayed = MoveTemp(Displayed)]() { if (Total.Get() == Displayed.Get()) { return FText::Format(LOCTEXT("OperationCount", "{0} operations"), Total.Get()); } return FText::Format(LOCTEXT("PartialOperationCount", "Showing {0} of {1} {1}|plural(one=operation,other=operations)"), Displayed.Get(), Total.Get()); })
```

<a id="sym-149737"></a>

## FConcertSessionActivitiesOptions::MakeStatusBar::__anon0a0f02a10b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 901 · function

```
FConcertSessionActivitiesOptions::MakeStatusBar::__anon0a0f02a10b02()
```

Лямбда AST · строки 901–907

```
900 Захват лямбды — [Total = MoveTemp(Total), Displayed = MoveTemp(Displayed)]
902 Если (Total.Get() == Displayed.Get())
904   Возвращает FText::Format(LOCTEXT("OperationCount", "{0} operations"), Total.Get())
906 Возвращает FText::Format(LOCTEXT("PartialOperationCount", "Showing {0} of {1} {1}|plural(one=operation,other=operations)"), Displayed.Get(), Total.Get())
```

<a id="sym-149738"></a>

## FConcertSessionActivitiesOptions::MakeViewOptionsComboButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 910 · function

```
TSharedRef<SWidget> FConcertSessionActivitiesOptions::MakeViewOptionsComboButton(TOptional<FExtendContextMenu> ExtendMenu)
```

AST · строки 910–915

```
912 Возвращает ConcertFrontendUtils::CreateViewOptionsComboButton( FOnGetContent::CreateRaw(this, &FConcertSessionActivitiesOptions::MakeMenuWidget, MoveTemp(ExtendMenu)) )
```

<a id="sym-149739"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 917 · function

```
TSharedRef<SWidget> FConcertSessionActivitiesOptions::MakeMenuWidget(TOptional<FExtendContextMenu> ExtendMenu)
```

AST · строки 917–1029

```
919 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
921 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayRelativeTime", "Display Relative Time"), LOCTEXT("DisplayRelativeTime_Tooltip", "Displays Time Relative to the Current Time"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::DisplayRelativeTimeCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayRelativeTime; })), NAME_None, EUserInterfaceActionType::ToggleButton )
933 Если (bEnablePackageActivityFiltering)
935   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowPackageActivities", "Show Package Activities"), LOCTEXT("ShowPackageActivities_Tooltip", "Displays create/save/rename/delete package events."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowPackageActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayPackageActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
948 Если (bEnableTransactionActivityFiltering)
950   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowTransactionActivities", "Show Transaction Activities"), LOCTEXT("ShowTransactionActivities_Tooltip", "Displays changes performed on assets."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowTransactionActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayTransactionActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
963 Если (bEnableConnectionActivityFiltering)
965   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowConnectionActivities", "Show Connection Activities"), LOCTEXT("ShowConnectionActivities_Tooltip", "Displays when client joined or left the session"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowConnectionActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayConnectionActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
978 Если (bEnableLockActivityFiltering)
980   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowLockActivities", "Show Lock Activities"), LOCTEXT("ShowLockActivities_Tooltip", "Displays lock/unlock events"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowLockActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayLockActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
993 Если (bEnableReplicationActivityFiltering)
995   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowReplicationActivities", "Show Replication Activities"), LOCTEXT("ShowReplicationActivities_Tooltip", "Displays replication events"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowReplicationActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayReplicationActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1008 Если (bEnableIgnoredActivityFiltering)
1010   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowIgnoredActivities", "Show Unrecoverable Activities"), LOCTEXT("ShowIgnoredActivities_Tooltip", "Displays activities that were recorded, but could not be recovered in this context."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertSessionActivitiesOptions::OnOptionToggled, ConcertSessionActivityUtils::ShowIgnoredActivitiesCheckBoxId), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bDisplayIgnoredActivities; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1023 Если (ExtendMenu)
1025   Вызывает ExtendMenu->Execute(MenuBuilder)
1028 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149740"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 927 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10c02
```

Лямбда AST · строки 927–927

```
927 Захват лямбды — []
927 Возвращает true
```

<a id="sym-149741"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 928 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10d02
```

Лямбда AST · строки 928–928

```
928 Захват лямбды — [this]
928 Возвращает bDisplayRelativeTime
```

<a id="sym-149742"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 941 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10e02
```

Лямбда AST · строки 941–941

```
941 Захват лямбды — []
941 Возвращает true
```

<a id="sym-149743"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 942 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a10f02
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — [this]
942 Возвращает bDisplayPackageActivities
```

<a id="sym-149744"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 956 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11002
```

Лямбда AST · строки 956–956

```
956 Захват лямбды — []
956 Возвращает true
```

<a id="sym-149745"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 957 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11102
```

Лямбда AST · строки 957–957

```
957 Захват лямбды — [this]
957 Возвращает bDisplayTransactionActivities
```

<a id="sym-149746"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 971 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11202
```

Лямбда AST · строки 971–971

```
971 Захват лямбды — []
971 Возвращает true
```

<a id="sym-149747"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 972 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11302
```

Лямбда AST · строки 972–972

```
972 Захват лямбды — [this]
972 Возвращает bDisplayConnectionActivities
```

<a id="sym-149748"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 986 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11402
```

Лямбда AST · строки 986–986

```
986 Захват лямбды — []
986 Возвращает true
```

<a id="sym-149749"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 987 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11502
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — [this]
987 Возвращает bDisplayLockActivities
```

<a id="sym-149750"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 1001 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11602
```

Лямбда AST · строки 1001–1001

```
1001 Захват лямбды — []
1001 Возвращает true
```

<a id="sym-149751"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 1002 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11702
```

Лямбда AST · строки 1002–1002

```
1002 Захват лямбды — [this]
1002 Возвращает bDisplayReplicationActivities
```

<a id="sym-149752"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 1016 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11802
```

Лямбда AST · строки 1016–1016

```
1016 Захват лямбды — []
1016 Возвращает true
```

<a id="sym-149753"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 1017 · function

```
FConcertSessionActivitiesOptions::MakeMenuWidget::__anon0a0f02a11902
```

Лямбда AST · строки 1017–1017

```
1017 Захват лямбды — [this]
1017 Возвращает bDisplayIgnoredActivities
```

<a id="sym-149754"></a>

## FConcertSessionActivitiesOptions::OnOptionToggled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SConcertSessionActivities.cpp, строка 1031 · function

```
void FConcertSessionActivitiesOptions::OnOptionToggled(const FName CheckBoxId)
```

AST · строки 1031–1061

```
1033 Если (CheckBoxId == ConcertSessionActivityUtils::DisplayRelativeTimeCheckBoxId)
1035   Записывает в bDisplayRelativeTime значение !bDisplayRelativeTime
1037 Иначе
1037   Если (CheckBoxId == ConcertSessionActivityUtils::ShowConnectionActivitiesCheckBoxId)
1039     Записывает в bDisplayConnectionActivities значение !bDisplayConnectionActivities
1041   Иначе
1041     Если (CheckBoxId == ConcertSessionActivityUtils::ShowLockActivitiesCheckBoxId)
1043       Записывает в bDisplayLockActivities значение !bDisplayLockActivities
1045     Иначе
1045       Если (CheckBoxId == ConcertSessionActivityUtils::ShowPackageActivitiesCheckBoxId)
1047         Записывает в bDisplayPackageActivities значение !bDisplayPackageActivities
1049       Иначе
1049         Если (CheckBoxId == ConcertSessionActivityUtils::ShowTransactionActivitiesCheckBoxId)
1051           Записывает в bDisplayTransactionActivities значение !bDisplayTransactionActivities
1053         Иначе
1053           Если (CheckBoxId == ConcertSessionActivityUtils::ShowReplicationActivitiesCheckBoxId)
1055             Записывает в bDisplayReplicationActivities значение !bDisplayReplicationActivities
1057           Иначе
1057             Если (CheckBoxId == ConcertSessionActivityUtils::ShowIgnoredActivitiesCheckBoxId)
1059               Записывает в bDisplayIgnoredActivities значение !bDisplayIgnoredActivities
```

<a id="sym-149755"></a>

## UE::ConcertSharedSlate::Private::GetOperationName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SessionActivityUtils.cpp, строка 10 · function

```
FText UE::ConcertSharedSlate::Private::GetOperationName(const FConcertSessionActivity & Activity)
```

Границы Ctags · строки 10–66

```
12 Операция — static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, you may want to update this location");
13 Если (const FConcertSyncTransactionActivitySummary* TransactionSummary = Activity.ActivitySummary.Cast<FConcertSyncTransactionActivitySummary>())
15   Возвращает TransactionSummary->TransactionTitle
18 Если (const FConcertSyncPackageActivitySummary* PackageSummary = Activity.ActivitySummary.Cast<FConcertSyncPackageActivitySummary>())
20   Объявляет — auto GetSavedOperationNameFn = [](const FConcertSyncPackageActivitySummary* PackageSummary) { if (PackageSummary->bAutoSave) { return LOCTEXT("AutoSavePackageOperation", "Auto-Save Package"); } return PackageSummary->bPreSave ? LOCTEXT("PreSavePackageOperation", "Pre-Save Package") : LOCTEXT("SavePackageOperation", "Save Package"); };
29   Выбор ветви — switch (PackageSummary->PackageUpdateType)
31     Ветка EConcertPackageUpdateType::Added
31       Возвращает LOCTEXT("NewPackageOperation", "New Package")
32     Ветка EConcertPackageUpdateType::Deleted
32       Возвращает LOCTEXT("DeletePackageOperation", "Delete Package")
33     Ветка EConcertPackageUpdateType::Renamed
33       Возвращает LOCTEXT("RenamePackageOperation", "Rename Package")
34     Ветка EConcertPackageUpdateType::Saved
34       Возвращает GetSavedOperationNameFn(PackageSummary)
35     Ветка EConcertPackageUpdateType::Dummy
35       Возвращает LOCTEXT("DiscardPackageOperation", "Discard Changes")
36     Ветка default
36       Выходит из ближайшего цикла или switch — break;
40 Если (const FConcertSyncConnectionActivitySummary* ConnectionSummary = Activity.ActivitySummary.Cast<FConcertSyncConnectionActivitySummary>())
42   Выбор ветви — switch (ConnectionSummary->ConnectionEventType)
44     Ветка EConcertSyncConnectionEventType::Connected
44       Возвращает LOCTEXT("JoinOperation", "Join Session")
45     Ветка EConcertSyncConnectionEventType::Disconnected
45       Возвращает LOCTEXT("LeaveOperation", "Leave Session")
46     Ветка default
46       Выходит из ближайшего цикла или switch — break;
50 Если (const FConcertSyncLockActivitySummary* LockSummary = Activity.ActivitySummary.Cast<FConcertSyncLockActivitySummary>())
52   Выбор ветви — switch (LockSummary->LockEventType)
54     Ветка EConcertSyncLockEventType::Locked
54       Возвращает LOCTEXT("LockOperation", "Lock")
55     Ветка EConcertSyncLockEventType::Unlocked
55       Возвращает LOCTEXT("UnlockOperation", "Unlock")
56     Ветка default
56       Выходит из ближайшего цикла или switch — break;
60 Если (const FConcertSyncReplicationActivitySummary* ActivitySummary = Activity.ActivitySummary.Cast<FConcertSyncReplicationActivitySummary>())
62   Возвращает ActivitySummary->ToDisplayTitle()
65 Возвращает FText::GetEmpty()
```

<a id="sym-149756"></a>

## UE::ConcertSharedSlate::Private::GetOperationName::__anon0ec1dc890102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SessionActivityUtils.cpp, строка 21 · function

```
UE::ConcertSharedSlate::Private::GetOperationName::__anon0ec1dc890102(const FConcertSyncPackageActivitySummary* PackageSummary)
```

Лямбда AST · строки 21–27

```
20 Захват лямбды — []
22 Если (PackageSummary->bAutoSave)
24   Возвращает LOCTEXT("AutoSavePackageOperation", "Auto-Save Package")
26 Возвращает PackageSummary->bPreSave ? LOCTEXT("PreSavePackageOperation", "Pre-Save Package") : LOCTEXT("SavePackageOperation", "Save Package")
```

<a id="sym-149757"></a>

## UE::ConcertSharedSlate::Private::GetPackageName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SessionActivityUtils.cpp, строка 68 · function

```
FText UE::ConcertSharedSlate::Private::GetPackageName(const FConcertSessionActivity & Activity)
```

Границы Ctags · строки 68–81

```
70 Если (const FConcertSyncPackageActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncPackageActivitySummary>())
72   Возвращает FText::FromName(Summary->PackageName)
75 Если (const FConcertSyncTransactionActivitySummary* Summary = Activity.ActivitySummary.Cast<FConcertSyncTransactionActivitySummary>())
77   Возвращает FText::FromName(Summary->PrimaryPackageName)
80 Возвращает FText::GetEmpty()
```

<a id="sym-149758"></a>

## UE::ConcertSharedSlate::Private::GetOperationName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SessionActivityUtils.h, строка 12 · prototype

```
FText UE::ConcertSharedSlate::Private::GetOperationName(const FConcertSessionActivity & Activity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149755)

<a id="sym-149759"></a>

## UE::ConcertSharedSlate::Private::GetPackageName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Activity/SessionActivityUtils.h, строка 13 · prototype

```
FText UE::ConcertSharedSlate::Private::GetPackageName(const FConcertSessionActivity & Activity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149757)

<a id="sym-149760"></a>

## SConcertSessionBrowser::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 35 · function

```
void SConcertSessionBrowser::Construct(const FArguments & InArgs,TSharedRef<IConcertSessionBrowserController> InController,TSharedPtr<FText> InSearchText)
```

AST · строки 35–78

```
37 Записывает в Controller значение InController
40 Записывает в PersistentSettings значение GetMutableDefault<UConcertSessionBrowserSettings>()
42 Записывает в DefaultSessionName значение InArgs._DefaultSessionName
43 Записывает в DefaultServerUrl значение InArgs._DefaultServerURL
45 Записывает в ExtendSessionContextMenu значение InArgs._ExtendSessionContextMenu
46 Записывает в OnSessionClicked значение InArgs._OnSessionClicked
47 Записывает в OnLiveSessionDoubleClicked значение InArgs._OnLiveSessionDoubleClicked
48 Записывает в OnArchivedSessionDoubleClicked значение InArgs._OnArchivedSessionDoubleClicked
49 Если (!OnArchivedSessionDoubleClicked.IsBound())
51   Записывает в OnArchivedSessionDoubleClicked значение FSessionDelegate::CreateSP(this, &SConcertSessionBrowser::InsertRestoreSessionAsEditableRowInternal)
53 Записывает в PostRequestedDeleteSession значение InArgs._PostRequestedDeleteSession
54 Записывает в AskUserToDeleteSessions значение InArgs._AskUserToDeleteSessions
57 Записывает в SearchedText значение InSearchText
58 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const FConcertSessionTreeItem&>>(TTextFilter<const FConcertSessionTreeItem&>::FItemToStringArray::CreateSP(this, &SConcertSessionBrowser::PopulateSearchStrings))
59 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SConcertSessionBrowser::RefreshSessionList)
61 Объявляет — auto GetSessions = [this]() { return Sessions; };
62 Записывает в ActiveSessionsGroupItem значение MakeShared<FConcertActiveGroupTreeItem>(GetSessions)
63 Записывает в ArchivedSessionsGroupItem значение MakeShared<FConcertArchivedGroupTreeItem>(GetSessions)
64 Записывает в TreeItemSource значение { ActiveSessionsGroupItem, ArchivedSessionsGroupItem }
66 Операция — ChildSlot [ MakeBrowserContent(InArgs) ]
71 Вызывает SessionsView->SetItemExpansion(ActiveSessionsGroupItem, true)
72 Вызывает SessionsView->SetItemExpansion(ArchivedSessionsGroupItem, true)
74 Если (!SearchedText->IsEmpty())
76   Вызывает SearchBox->SetText(*SearchedText)
```

<a id="sym-149761"></a>

## SConcertSessionBrowser::Construct::__anon125f17270102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 61 · function

```
SConcertSessionBrowser::Construct::__anon125f17270102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает Sessions
```

<a id="sym-149762"></a>

## SConcertSessionBrowser::MakeBrowserContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 80 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeBrowserContent(const FArguments & InArgs)
```

AST · строки 80–149

```
82 Объявляет — TSharedRef<SWidget> SessionTable = MakeSessionTableView(InArgs);
83 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(1.0f, 2.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ MakeControlBar(InArgs) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorThickness) .SeparatorImage(&FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorBrush) ] // The search text. +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 4.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search Session")) .OnTextChanged(this, &SConcertSessionBrowser::OnSearchTextChanged) .OnTextCommitted(this, &SConcertSessionBrowser::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .AutoWidth() [ ConcertFrontendUtils::CreateViewOptionsComboButton(FOnGetContent::CreateSP(this, &SConcertSessionBrowser::MakeViewOptionsComboButtonMenu)) ] ] // Session list. +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(1.0f, 2.0f) [ InArgs._ExtendSessionTable.IsBound() ? InArgs._ExtendSessionTable.Execute(SessionTable) : SessionTable ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SSeparator) ] // Session Count/View options filter. +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.0f, 0.0f)) [ MakeSessionTableFooter() ] ]
```

<a id="sym-149763"></a>

## SConcertSessionBrowser::OnGetChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 152 · function

```
void SConcertSessionBrowser::OnGetChildren(TSharedPtr<FConcertTreeItem> InItem,TArray<TSharedPtr<FConcertTreeItem>> & OutChildren)
```

Возвращает результат InItem->GetChildren с аргументами OutChildren. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает InItem->GetChildren(OutChildren)
```

<a id="sym-149764"></a>

## UE::SessionBrowser::Private::GetEType

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 161 · function

```
FConcertSessionTreeItem::EType UE::SessionBrowser::Private::GetEType()
```

AST · строки 161–171

```
163 Если (std::is_same<IConcertSessionBrowserController::FActiveSessionInfo,SessionType>::value)
165   Возвращает FConcertSessionTreeItem::EType::ActiveSession
167 Иначе
169   Возвращает FConcertSessionTreeItem::EType::ArchivedSession
```

<a id="sym-149765"></a>

## UE::SessionBrowser::Private::GenerateSessionItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 174 · function

```
FConcertSessionTreeItem UE::SessionBrowser::Private::GenerateSessionItem(const SessionType & Session)
```

AST · строки 174–194

```
176 Объявляет — FText Version = LOCTEXT("ConcertEmptyVersion", "Unset");
177 Если (Session.SessionInfo.VersionInfos.Num()>0)
179   Объявляет — const FConcertSessionVersionInfo& VersionInfo = Session.SessionInfo.VersionInfos.Last();
180   Записывает в Version значение VersionInfo.AsText()
182 Возвращает FConcertSessionTreeItem( GetEType<SessionType>(), Session.ServerInfo.AdminEndpointId, Session.SessionInfo.SessionId, Session.SessionInfo.SessionName, Session.ServerInfo.ServerName, Session.SessionInfo.Settings.ProjectName, Version.ToString(), Session.ServerInfo.ServerFlags, Session.SessionInfo.GetLastModified(), {} )
```

<a id="sym-149766"></a>

## SConcertSessionBrowser::RefreshSessionList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 198 · function

```
void SConcertSessionBrowser::RefreshSessionList()
```

AST · строки 198–264

```
201 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
202 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> ReselectedItems;
203 Объявляет — TSharedPtr<FConcertSessionTreeItem> NewEditableRowParent;
206 Объявляет — auto IsSelected = [&SelectedItems](const FConcertSessionTreeItem& Item) { return SelectedItems.ContainsByPredicate([Item](const TSharedPtr<FConcertSessionTreeItem>& Visited) { return *Visited == Item; }); };
211 Объявляет — auto ReconcileObjectInstances = [&](TSharedPtr<FConcertSessionTreeItem> NewItem) { if (IsSelected(*NewItem)) { ReselectedItems.Add(NewItem); } else if (EditableSessionRowParent.IsValid() && !NewEditableRowParent.IsValid() && *EditableSessionRowParent == *NewItem) { NewEditableRowParent = NewItem; } };
222 Объявляет — auto ConvertSession = [&](const auto& Session) { FConcertSessionTreeItem NewItem = UE::SessionBrowser::Private::GenerateSessionItem(Session); if (!IsFilteredOut(NewItem)) { const TSharedPtr<FConcertSessionTreeItem> Item = MakeShared<FConcertSessionTreeItem>(MoveTemp(NewItem)); AddSession(Item); ReconcileObjectInstances(Item); } };
232 Вызывает ResetSessions()
234 Объявляет — TArray<IConcertSessionBrowserController::FActiveSessionInfo> ActiveSessions = GetController()->GetActiveSessions();
235 Объявляет — TArray<IConcertSessionBrowserController::FArchivedSessionInfo> ArchivedSessions = GetController()->GetArchivedSessions();
236 Вызывает Algo::ForEach(ActiveSessions, ConvertSession)
237 Вызывает Algo::ForEach(ArchivedSessions, ConvertSession)
240 Записывает в EditableSessionRowParent значение NewEditableRowParent
241 Если (EditableSessionRow.IsValid())
243   Если (EditableSessionRow->Type == FConcertSessionTreeItem::EType::NewSession)
245     Вызывает InsertSessionAtBeginning(EditableSessionRow)
247   Иначе
247     Если (EditableSessionRowParent.IsValid())
249       Вызывает AddSession(EditableSessionRow)
254 Если (ReselectedItems.Num())
256   Перебор — for (const TSharedPtr<FConcertSessionTreeItem>& Item : ReselectedItems)
258     Вызывает SessionsView->SetItemSelection(Item, true)
262 Вызывает SortSessionList()
263 Вызывает SessionsView->RequestListRefresh()
```

<a id="sym-149767"></a>

## SConcertSessionBrowser::RefreshSessionList::__anon125f17270202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 207 · function

```
SConcertSessionBrowser::RefreshSessionList::__anon125f17270202(const FConcertSessionTreeItem& Item)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&SelectedItems]
208 Возвращает SelectedItems.ContainsByPredicate([Item](const TSharedPtr<FConcertSessionTreeItem>& Visited) { return *Visited == Item; })
```

<a id="sym-149768"></a>

## SConcertSessionBrowser::RefreshSessionList::__anon125f17270202::__anon125f17270302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 208 · function

```
SConcertSessionBrowser::RefreshSessionList::__anon125f17270202::__anon125f17270302(const TSharedPtr<FConcertSessionTreeItem>& Visited)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — [Item]
208 Возвращает *Visited == Item
```

<a id="sym-149769"></a>

## SConcertSessionBrowser::RefreshSessionList::__anon125f17270402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 212 · function

```
SConcertSessionBrowser::RefreshSessionList::__anon125f17270402(TSharedPtr<FConcertSessionTreeItem> NewItem)
```

Лямбда AST · строки 212–221

```
211 Захват лямбды — [&]
213 Если (IsSelected(*NewItem))
215   Вызывает ReselectedItems.Add(NewItem)
217 Иначе
217   Если (EditableSessionRowParent.IsValid() && !NewEditableRowParent.IsValid() && *EditableSessionRowParent == *NewItem)
219     Записывает в NewEditableRowParent значение NewItem
```

<a id="sym-149770"></a>

## SConcertSessionBrowser::RefreshSessionList::__anon125f17270502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 223 · function

```
SConcertSessionBrowser::RefreshSessionList::__anon125f17270502(const auto& Session)
```

Лямбда AST · строки 223–231

```
222 Захват лямбды — [&]
224 Объявляет — FConcertSessionTreeItem NewItem = UE::SessionBrowser::Private::GenerateSessionItem(Session);
225 Если (!IsFilteredOut(NewItem))
227   Объявляет — const TSharedPtr<FConcertSessionTreeItem> Item = MakeShared<FConcertSessionTreeItem>(MoveTemp(NewItem));
228   Вызывает AddSession(Item)
229   Вызывает ReconcileObjectInstances(Item)
```

<a id="sym-149771"></a>

## SConcertSessionBrowser::GetController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 266 · function

```
TSharedPtr<IConcertSessionBrowserController> SConcertSessionBrowser::GetController() const
```

AST · строки 266–271

```
268 Объявляет — TSharedPtr<IConcertSessionBrowserController> Result = Controller.Pin();
269 Вызывает check(Result)
270 Возвращает Result
```

<a id="sym-149772"></a>

## SConcertSessionBrowser::IsGroupItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 273 · function

```
bool SConcertSessionBrowser::IsGroupItem(const TSharedPtr<FConcertTreeItem> & TreeItem) const
```

AST · строки 273–276

```
275 Возвращает TreeItem == ActiveSessionsGroupItem || TreeItem == ArchivedSessionsGroupItem
```

<a id="sym-149773"></a>

## SConcertSessionBrowser::ResetSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 278 · function

```
void SConcertSessionBrowser::ResetSessions()
```

Передаёт управление Sessions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Sessions.Reset()
```

<a id="sym-149774"></a>

## SConcertSessionBrowser::AddSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 283 · function

```
void SConcertSessionBrowser::AddSession(TSharedPtr<FConcertSessionTreeItem> Session)
```

Передаёт управление Sessions.Add с аргументами Session. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает Sessions.Add(Session)
```

<a id="sym-149775"></a>

## SConcertSessionBrowser::InsertSessionAtBeginning

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 288 · function

```
void SConcertSessionBrowser::InsertSessionAtBeginning(TSharedPtr<FConcertSessionTreeItem> NewSession)
```

Передаёт управление Sessions.Insert с аргументами NewSession, 0. Сам вызов записан как отдельная инструкция.

AST · строки 288–292

```
291 Вызывает Sessions.Insert(NewSession, 0)
```

<a id="sym-149776"></a>

## SConcertSessionBrowser::InsertSessionAfterParent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 294 · function

```
void SConcertSessionBrowser::InsertSessionAfterParent(TSharedPtr<FConcertSessionTreeItem> NewSession,TSharedPtr<FConcertSessionTreeItem> Parent)
```

AST · строки 294–301

```
296 Объявляет — const int32 TreeParentIndex = Sessions.IndexOfByKey(Parent);
297 Если (TreeParentIndex != INDEX_NONE)
299   Вызывает Sessions.Insert(NewSession, TreeParentIndex + 1)
```

<a id="sym-149777"></a>

## SConcertSessionBrowser::InsertSessionAfterParentIfAvailableOrAtBeginning

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 303 · function

```
SConcertSessionBrowser::EInsertPosition SConcertSessionBrowser::InsertSessionAfterParentIfAvailableOrAtBeginning(TSharedPtr<FConcertSessionTreeItem> NewSession,TSharedPtr<FConcertSessionTreeItem> Parent)
```

AST · строки 303–309

```
305 Объявляет — const int32 ParentIndex = Sessions.IndexOfByKey(Parent);
306 Объявляет — const bool bPlaceAfterParent = ParentIndex != INDEX_NONE;
307 Вызывает Sessions.Insert(NewSession, bPlaceAfterParent ? ParentIndex + 1 : 0)
308 Возвращает bPlaceAfterParent ? EInsertPosition::AfterParent : EInsertPosition::AtBeginning
```

<a id="sym-149778"></a>

## SConcertSessionBrowser::RemoveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 311 · function

```
void SConcertSessionBrowser::RemoveSession(TSharedPtr<FConcertSessionTreeItem> Session)
```

Передаёт управление Sessions.RemoveSingle с аргументами Session. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает Sessions.RemoveSingle(Session)
```

<a id="sym-149779"></a>

## SConcertSessionBrowser::SortSessionList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 316 · function

```
void SConcertSessionBrowser::SortSessionList()
```

AST · строки 316–376

```
318 Вызывает check(!PrimarySortedColumn.IsNone())
320 Объявляет — auto Compare = [this](const TSharedPtr<FConcertSessionTreeItem>& Lhs, const TSharedPtr<FConcertSessionTreeItem>& Rhs, const FName& ColName, EColumnSortMode::Type SortMode) { if (Lhs->Type == FConcertSessionTreeItem::EType::NewSession) // Always keep editable 'new session' row at the top. { return true; } if (Rhs->Type == FConcertSessionTreeItem::EType::NewSession) { return false; } if (ColName == ConcertBrowserUtils::SessionColName) { return SortMode == EColumnSortMode::Ascending ? Lhs->SessionName < Rhs->SessionName : Lhs->SessionName > Rhs->SessionName; } if (ColName == ConcertBrowserUtils::ServerColName) { return SortMode == EColumnSortMode::Ascending ? Lhs->ServerName < Rhs->ServerName : Lhs->ServerName > Rhs->ServerName; } if (ColName == ConcertBrowserUtils::ProjectColName) { return SortMode == EColumnSortMode::Ascending ? Lhs->ProjectName < Rhs->ProjectName : Lhs->ProjectName > Rhs->ProjectName; } if (ColName == ConcertBrowserUtils::VersionColName) { return SortMode == EColumnSortMode::Ascending ? Lhs->ProjectVersion < Rhs->ProjectVersion : Lhs->ProjectVersion > Rhs->ProjectVersion; } if (ColName == ConcertBrowserUtils::LastModifiedColName) { return SortMode == EColumnSortMode::Ascending ? Lhs->LastModified < Rhs->LastModified : Lhs->LastModified > Rhs->LastModified; } else { // Did you add a new column? checkNoEntry(); return false; } };
359 Вызывает Sessions.Sort([&](const TSharedPtr<FConcertSessionTreeItem>& Lhs, const TSharedPtr<FConcertSessionTreeItem>& Rhs) { if (Compare(Lhs, Rhs, PrimarySortedColumn, PrimarySortMode)) { return true; // Lhs must be before Rhs based on the primary sort order. } if (Compare(Rhs, Lhs, PrimarySortedColumn, PrimarySortMode)) // Invert operands order (goal is to check if operands are equal or not) { return false; // Rhs must be before Lhs based on the primary sort. } else // Lhs == Rhs on the primary column, need to order accoding the secondary column if one is set. { return SecondarySortedColumn.IsNone() ? false : Compare(Lhs, Rhs, SecondarySortedColumn, SecondarySortMode); } })
375 Вызывает EnsureEditableParentChildOrder()
```

<a id="sym-149780"></a>

## SConcertSessionBrowser::SortSessionList::__anon125f17270602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 321 · function

```
SConcertSessionBrowser::SortSessionList::__anon125f17270602(const TSharedPtr<FConcertSessionTreeItem>& Lhs, const TSharedPtr<FConcertSessionTreeItem>& Rhs, const FName& ColName, EColumnSortMode::Type SortMode)
```

Лямбда AST · строки 321–357

```
320 Захват лямбды — [this]
322 Если (Lhs->Type == FConcertSessionTreeItem::EType::NewSession)
324   Возвращает true
326 Если (Rhs->Type == FConcertSessionTreeItem::EType::NewSession)
328   Возвращает false
331 Если (ColName == ConcertBrowserUtils::SessionColName)
333   Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->SessionName < Rhs->SessionName : Lhs->SessionName > Rhs->SessionName
335 Если (ColName == ConcertBrowserUtils::ServerColName)
337   Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->ServerName < Rhs->ServerName : Lhs->ServerName > Rhs->ServerName
339 Если (ColName == ConcertBrowserUtils::ProjectColName)
341   Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->ProjectName < Rhs->ProjectName : Lhs->ProjectName > Rhs->ProjectName
343 Если (ColName == ConcertBrowserUtils::VersionColName)
345   Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->ProjectVersion < Rhs->ProjectVersion : Lhs->ProjectVersion > Rhs->ProjectVersion
347 Если (ColName == ConcertBrowserUtils::LastModifiedColName)
349   Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->LastModified < Rhs->LastModified : Lhs->LastModified > Rhs->LastModified
351 Иначе
354   Вызывает checkNoEntry()
355   Возвращает false
```

<a id="sym-149781"></a>

## SConcertSessionBrowser::SortSessionList::__anon125f17270702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 360 · function

```
SConcertSessionBrowser::SortSessionList::__anon125f17270702(const TSharedPtr<FConcertSessionTreeItem>& Lhs, const TSharedPtr<FConcertSessionTreeItem>& Rhs)
```

Лямбда AST · строки 360–373

```
359 Захват лямбды — [&]
361 Если (Compare(Lhs, Rhs, PrimarySortedColumn, PrimarySortMode))
363   Возвращает true
365 Если (Compare(Rhs, Lhs, PrimarySortedColumn, PrimarySortMode))
367   Возвращает false
369 Иначе
371   Возвращает SecondarySortedColumn.IsNone() ? false : Compare(Lhs, Rhs, SecondarySortedColumn, SecondarySortMode)
```

<a id="sym-149782"></a>

## SConcertSessionBrowser::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 378 · function

```
void SConcertSessionBrowser::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 378–385

```
380 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
381 Вызывает SearchBox->SetError( SearchTextFilter->GetFilterErrorText() )
382 Записывает в *SearchedText значение InFilterText
384 Записывает в bRefreshSessionFilter значение true
```

<a id="sym-149783"></a>

## SConcertSessionBrowser::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 387 · function

```
void SConcertSessionBrowser::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

AST · строки 387–393

```
389 Если (!InFilterText.EqualTo(*SearchedText))
391   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-149784"></a>

## SConcertSessionBrowser::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 395 · function

```
void SConcertSessionBrowser::PopulateSearchStrings(const FConcertSessionTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 395–399

```
397 Вызывает OutSearchStrings.Add(Item.ServerName)
398 Вызывает OutSearchStrings.Add(Item.SessionName)
```

<a id="sym-149785"></a>

## SConcertSessionBrowser::IsFilteredOut

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 401 · function

```
bool SConcertSessionBrowser::IsFilteredOut(const FConcertSessionTreeItem & Item) const
```

AST · строки 401–409

```
403 Объявляет — bool bIsDefaultServer = LastDefaultServerUrl.IsEmpty() || Item.ServerName == LastDefaultServerUrl;
405 Возвращает (!PersistentSettings->bShowActiveSessions && (Item.Type == FConcertSessionTreeItem::EType::ActiveSession || Item.Type == FConcertSessionTreeItem::EType::SaveSession)) || (!PersistentSettings->bShowArchivedSessions && (Item.Type == FConcertSessionTreeItem::EType::ArchivedSession || Item.Type == FConcertSessionTreeItem::EType::RestoreSession)) || (PersistentSettings->bShowDefaultServerSessionsOnly && !bIsDefaultServer) || !SearchTextFilter->PassesFilter(Item)
```

<a id="sym-149786"></a>

## SConcertSessionBrowser::HighlightSearchText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 411 · function

```
FText SConcertSessionBrowser::HighlightSearchText() const
```

AST · строки 411–414

```
413 Возвращает *SearchedText
```

<a id="sym-149787"></a>

## SConcertSessionBrowser::MakeControlBar

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 416 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeControlBar(const FArguments & InArgs)
```

AST · строки 416–440

```
418 Возвращает SNew(SHorizontalBox) // The New/Join/Restore/Delete/Archive buttons +SHorizontalBox::Slot() .AutoWidth() [ MakeButtonBar(InArgs) ] // The search text. +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SSpacer) ] // Optional: everything to the right of the search bar, e.g. user name and settings combo button +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InArgs._RightOfControlButtons.Widget ]
```

<a id="sym-149788"></a>

## SConcertSessionBrowser::MakeButtonBar

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 442 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeButtonBar(const FArguments & InArgs)
```

AST · строки 442–489

```
444 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
445 Вызывает InArgs._ExtendControllButtons.ExecuteIfBound(Extender.Get())
446 Объявляет — FToolBarBuilder RowBuilder(nullptr, FMultiBoxCustomization::None, Extender);
449 Если (GetController()->CanEverCreateSessions())
451   Вызывает RowBuilder.BeginSection(ControlButtonExtensionHooks::BeforeSeparator)
452   Вызывает RowBuilder.AddWidget( ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.NewSession"), LOCTEXT("NewButtonTooltip", "Create a new session"), TAttribute<bool>(this, &SConcertSessionBrowser::IsNewButtonEnabledInternal), FOnClicked::CreateSP(this, &SConcertSessionBrowser::OnNewButtonClicked) ) )
460   Вызывает RowBuilder.EndSection()
461   Вызывает RowBuilder.AddSeparator(ControlButtonExtensionHooks::Separator)
463 Вызывает RowBuilder.BeginSection(ControlButtonExtensionHooks::AfterSeparator)
466 Вызывает RowBuilder.AddWidget( ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.RestoreSession"), LOCTEXT("RestoreButtonTooltip", "Restore the selected session"), TAttribute<bool>(this, &SConcertSessionBrowser::IsRestoreButtonEnabledInternal), FOnClicked::CreateSP(this, &SConcertSessionBrowser::OnRestoreButtonClicked) ) )
475 Вызывает RowBuilder.AddWidget( ConcertBrowserUtils::MakeIconButton(FConcertFrontendStyle::Get()->GetBrush("Concert.ArchiveSession"), LOCTEXT("ArchiveButtonTooltip", "Archive the selected session"), TAttribute<bool>(this, &SConcertSessionBrowser::IsArchiveButtonEnabledInternal), FOnClicked::CreateSP(this, &SConcertSessionBrowser::OnArchiveButtonClicked)) )
481 Вызывает RowBuilder.AddWidget( ConcertBrowserUtils::MakeIconButton(FConcertFrontendStyle::Get()->GetBrush("Concert.DeleteSession"), LOCTEXT("DeleteButtonTooltip", "Delete the selected session if permitted"), TAttribute<bool>(this, &SConcertSessionBrowser::IsDeleteButtonEnabledInternal), FOnClicked::CreateSP(this, &SConcertSessionBrowser::OnDeleteButtonClicked)) )
486 Вызывает RowBuilder.EndSection()
488 Возвращает RowBuilder.MakeWidget()
```

<a id="sym-149789"></a>

## SConcertSessionBrowser::MakeSessionTableView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 491 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeSessionTableView(const FArguments & InArgs)
```

AST · строки 491–558

```
493 Объявляет — using namespace UE::ConcertSharedSlate;
495 Записывает в PrimarySortedColumn значение ConcertBrowserUtils::SessionColName
496 Записывает в PrimarySortMode значение EColumnSortMode::Ascending
497 Записывает в SecondarySortedColumn значение FName()
498 Записывает в SecondarySortMode значение EColumnSortMode::Ascending
500 Записывает в SessionsView значение SNew(STreeView<TSharedPtr<FConcertTreeItem>>) .TreeItemsSource(&TreeItemSource) .OnGenerateRow(this, &SConcertSessionBrowser::OnGenerateSessionRowWidget) .OnGetChildren(this, &SConcertSessionBrowser::OnGetChildren) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SConcertSessionBrowser::OnSessionSelectionChanged) .OnContextMenuOpening(this, &SConcertSessionBrowser::MakeTableContextualMenu) .HeaderRow( SAssignNew(SessionHeaderRow, SHeaderRow) .OnHiddenColumnsListChanged_Lambda([this, SaveCallback = InArgs._SaveColumnVisibilitySnapshot]() { if (SaveCallback.IsBound()) { const FColumnVisibilitySnapshot Snapshot = SnapshotColumnVisibilityState(SessionHeaderRow.ToSharedRef()); SaveCallback.Execute(Snapshot); } }) +SHeaderRow::Column(ConcertBrowserUtils::SessionColName) .DefaultLabel(LOCTEXT("SessioName", "Session")) .FillWidth(2.f) .SortPriority(this, &SConcertSessionBrowser::GetColumnSortPriority, ConcertBrowserUtils::SessionColName) .SortMode(this, &SConcertSessionBrowser::GetColumnSortMode, ConcertBrowserUtils::SessionColName) .OnSort(this, &SConcertSessionBrowser::OnColumnSortModeChanged) .ShouldGenerateWidget(true) +SHeaderRow::Column(ConcertBrowserUtils::ServerColName) .DefaultLabel(LOCTEXT("Server", "Server")) .FillWidth(1.f) .SortPriority(this, &SConcertSessionBrowser::GetColumnSortPriority, ConcertBrowserUtils::ServerColName) .SortMode(this, &SConcertSessionBrowser::GetColumnSortMode, ConcertBrowserUtils::ServerColName) .OnSort(this, &SConcertSessionBrowser::OnColumnSortModeChanged) +SHeaderRow::Column(ConcertBrowserUtils::ProjectColName) .DefaultLabel(LOCTEXT("ProjectCol", "Project")) .FillWidth(1.f) .SortPriority(this, &SConcertSessionBrowser::GetColumnSortPriority, ConcertBrowserUtils::ProjectColName) .SortMode(this, &SConcertSessionBrowser::GetColumnSortMode, ConcertBrowserUtils::ProjectColName) .OnSort(this, &SConcertSessionBrowser::OnColumnSortModeChanged) +SHeaderRow::Column(ConcertBrowserUtils::VersionColName) .DefaultLabel(LOCTEXT("Version", "Version")) .FillWidth(1.f) .SortPriority(this, &SConcertSessionBrowser::GetColumnSortPriority, ConcertBrowserUtils::VersionColName) .SortMode(this, &SConcertSessionBrowser::GetColumnSortMode, ConcertBrowserUtils::VersionColName) .OnSort(this, &SConcertSessionBrowser::OnColumnSortModeChanged) +SHeaderRow::Column(ConcertBrowserUtils::LastModifiedColName) .DefaultLabel(LOCTEXT("LastModified", "Last Modified")) .FillWidth(1.f) .DefaultTooltip(LOCTEXT("LastModifiedTooltip", "The local time the session's directory was last modified")) .SortPriority(this, &SConcertSessionBrowser::GetColumnSortPriority, ConcertBrowserUtils::LastModifiedColName) .SortMode(this, &SConcertSessionBrowser::GetColumnSortMode, ConcertBrowserUtils::LastModifiedColName) .OnSort(this, &SConcertSessionBrowser::OnColumnSortModeChanged) )
556 Вызывает RestoreColumnVisibilityState(SessionHeaderRow.ToSharedRef(), InArgs._ColumnVisibilitySnapshot)
557 Возвращает SessionsView.ToSharedRef()
```

<a id="sym-149790"></a>

## SConcertSessionBrowser::MakeSessionTableView::__anon125f17270802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 510 · function

```
SConcertSessionBrowser::MakeSessionTableView::__anon125f17270802()
```

Лямбда AST · строки 510–516

```
509 Захват лямбды — [this, SaveCallback = InArgs._SaveColumnVisibilitySnapshot]
511 Если (SaveCallback.IsBound())
513   Объявляет — const FColumnVisibilitySnapshot Snapshot = SnapshotColumnVisibilityState(SessionHeaderRow.ToSharedRef());
514   Вызывает SaveCallback.Execute(Snapshot)
```

<a id="sym-149791"></a>

## SConcertSessionBrowser::GetColumnSortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 560 · function

```
EColumnSortMode::Type SConcertSessionBrowser::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 560–572

```
562 Если (ColumnId == PrimarySortedColumn)
564   Возвращает PrimarySortMode
566 Если (ColumnId == SecondarySortedColumn)
568   Возвращает SecondarySortMode
571 Возвращает EColumnSortMode::None
```

<a id="sym-149792"></a>

## SConcertSessionBrowser::GetColumnSortPriority

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 574 · function

```
EColumnSortPriority::Type SConcertSessionBrowser::GetColumnSortPriority(const FName ColumnId) const
```

AST · строки 574–586

```
576 Если (ColumnId == PrimarySortedColumn)
578   Возвращает EColumnSortPriority::Primary
580 Иначе
580   Если (ColumnId == SecondarySortedColumn)
582     Возвращает EColumnSortPriority::Secondary
585 Возвращает EColumnSortPriority::Max
```

<a id="sym-149793"></a>

## SConcertSessionBrowser::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 588 · function

```
void SConcertSessionBrowser::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 588–609

```
590 Если (SortPriority == EColumnSortPriority::Primary)
592   Записывает в PrimarySortedColumn значение ColumnId
593   Записывает в PrimarySortMode значение InSortMode
595   Если (ColumnId == SecondarySortedColumn)
597     Записывает в SecondarySortedColumn значение FName()
598     Записывает в SecondarySortMode значение EColumnSortMode::None
601 Иначе
601   Если (SortPriority == EColumnSortPriority::Secondary)
603     Записывает в SecondarySortedColumn значение ColumnId
604     Записывает в SecondarySortMode значение InSortMode
607 Вызывает SortSessionList()
608 Вызывает SessionsView->RequestListRefresh()
```

<a id="sym-149794"></a>

## SConcertSessionBrowser::EnsureEditableParentChildOrder

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 611 · function

```
void SConcertSessionBrowser::EnsureEditableParentChildOrder()
```

AST · строки 611–621

```
614 Если (EditableSessionRowParent.IsValid())
616   Вызывает check(EditableSessionRow.IsValid())
617   Вызывает RemoveSession(EditableSessionRow)
619   Вызывает InsertSessionAfterParent(EditableSessionRow, EditableSessionRowParent)
```

<a id="sym-149795"></a>

## SConcertSessionBrowser::OnGenerateSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 623 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::OnGenerateSessionRowWidget(TSharedPtr<FConcertTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 623–649

```
625 Если (IsGroupItem(Item))
627   Возвращает MakeGroupRowWidget(Item, OwnerTable)
630 Объявляет — const TSharedPtr<FConcertSessionTreeItem> SessionItem = StaticCastSharedPtr<FConcertSessionTreeItem>(Item);
631 Выбор ветви — switch (SessionItem->Type)
633   Ветка FConcertSessionTreeItem::EType::ActiveSession
634     Возвращает MakeActiveSessionRowWidget(SessionItem, OwnerTable)
636   Ветка FConcertSessionTreeItem::EType::ArchivedSession
637     Возвращает MakeArchivedSessionRowWidget(SessionItem, OwnerTable)
639   Ветка FConcertSessionTreeItem::EType::NewSession
640     Возвращает MakeNewSessionRowWidget(SessionItem, OwnerTable)
642   Ветка FConcertSessionTreeItem::EType::RestoreSession
643     Возвращает MakeRestoreSessionRowWidget(SessionItem, OwnerTable)
645   Ветка default
646     Вызывает check(SessionItem->Type == FConcertSessionTreeItem::EType::SaveSession)
647     Возвращает MakeSaveSessionRowWidget(SessionItem, OwnerTable)
```

<a id="sym-149796"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 651 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeActiveSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & ActiveItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 651–669

```
653 Объявляет — const TOptional<FConcertSessionInfo> SessionInfo = GetController()->GetActiveSessionInfo(ActiveItem->ServerAdminEndpointId, ActiveItem->SessionId);
656 Возвращает SNew(SSessionRow, ActiveItem, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .OnDoubleClickFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { OnLiveSessionDoubleClicked.ExecuteIfBound(Item); }) .OnRenameFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& NewName) { RequestRenameSession(Item, NewName); }) .IsDefaultSession([this](TSharedPtr<FConcertSessionTreeItem> ItemPin) { return ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession && DefaultSessionName.IsSet() && ItemPin->SessionName == DefaultSessionName.Get() && DefaultServerUrl.IsSet() && ItemPin->ServerName == DefaultServerUrl.Get(); }) .HighlightText(this, &SConcertSessionBrowser::HighlightSearchText) .ToolTipText(SessionInfo ? SessionInfo->ToDisplayString() : FText::GetEmpty()) .IsSelected_Lambda([this, ActiveItem]() { return SessionsView->GetSelectedItems().Num() == 1 && SessionsView->GetSelectedItems()[0] == ActiveItem; })
```

<a id="sym-149797"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 658 · function

```
SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270902(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [this]
658 Вызывает OnLiveSessionDoubleClicked.ExecuteIfBound(Item)
```

<a id="sym-149798"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 659 · function

```
SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270a02(const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& NewName)
```

Лямбда AST · строки 659–659

```
659 Захват лямбды — [this]
659 Вызывает RequestRenameSession(Item, NewName)
```

<a id="sym-149799"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 661 · function

```
SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270b02(TSharedPtr<FConcertSessionTreeItem> ItemPin)
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — [this]
662 Возвращает ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession && DefaultSessionName.IsSet() && ItemPin->SessionName == DefaultSessionName.Get() && DefaultServerUrl.IsSet() && ItemPin->ServerName == DefaultServerUrl.Get()
```

<a id="sym-149800"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 668 · function

```
SConcertSessionBrowser::MakeActiveSessionRowWidget::__anon125f17270c02()
```

Лямбда AST · строки 668–668

```
668 Захват лямбды — [this, ActiveItem]
668 Возвращает SessionsView->GetSelectedItems().Num() == 1 && SessionsView->GetSelectedItems()[0] == ActiveItem
```

<a id="sym-149801"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 671 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeArchivedSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 671–689

```
673 Объявляет — const TOptional<FConcertSessionInfo> SessionInfo = GetController()->GetArchivedSessionInfo(ArchivedItem->ServerAdminEndpointId, ArchivedItem->SessionId);
676 Возвращает SNew(SSessionRow, ArchivedItem, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .OnDoubleClickFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { OnArchivedSessionDoubleClicked.Execute(Item); }) .OnRenameFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& NewName) { RequestRenameSession(Item, NewName); }) .IsDefaultSession([this](TSharedPtr<FConcertSessionTreeItem> ItemPin) { return ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession && DefaultSessionName.IsSet() && ItemPin->SessionName == DefaultSessionName.Get() && DefaultServerUrl.IsSet() && ItemPin->ServerName == DefaultServerUrl.Get(); }) .HighlightText(this, &SConcertSessionBrowser::HighlightSearchText) .ToolTipText(SessionInfo ? SessionInfo->ToDisplayString() : FText::GetEmpty()) .IsSelected_Lambda([this, ArchivedItem]() { return SessionsView->GetSelectedItems().Num() == 1 && SessionsView->GetSelectedItems()[0] == ArchivedItem; })
```

<a id="sym-149802"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 678 · function

```
SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270d02(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 678–678

```
678 Захват лямбды — [this]
678 Вызывает OnArchivedSessionDoubleClicked.Execute(Item)
```

<a id="sym-149803"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 679 · function

```
SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270e02(const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& NewName)
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — [this]
679 Вызывает RequestRenameSession(Item, NewName)
```

<a id="sym-149804"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 681 · function

```
SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17270f02(TSharedPtr<FConcertSessionTreeItem> ItemPin)
```

Лямбда AST · строки 681–685

```
680 Захват лямбды — [this]
682 Возвращает ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession && DefaultSessionName.IsSet() && ItemPin->SessionName == DefaultSessionName.Get() && DefaultServerUrl.IsSet() && ItemPin->ServerName == DefaultServerUrl.Get()
```

<a id="sym-149805"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17271002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 688 · function

```
SConcertSessionBrowser::MakeArchivedSessionRowWidget::__anon125f17271002()
```

Лямбда AST · строки 688–688

```
688 Захват лямбды — [this, ArchivedItem]
688 Возвращает SessionsView->GetSelectedItems().Num() == 1 && SessionsView->GetSelectedItems()[0] == ArchivedItem
```

<a id="sym-149806"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 691 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeNewSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & NewItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 691–703

```
694 Объявляет — TAttribute<FString> DefaultServerUrlArg = DefaultServerUrl.IsSet() ? TAttribute<FString>::Create([this](){ return DefaultServerUrl.Get(); }) : TAttribute<FString>();
696 Возвращает SNew(SNewSessionRow, NewItem, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .GetServerFunc([this]() { return GetController()->GetServers(); }) // Let the row pull the servers for the combo box. .OnAcceptFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { RequestCreateSession(Item); }) // Accepting creates the session. .OnDeclineFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { RemoveSessionRow(Item); }) // Declining removes the editable 'new session' row from the view. .HighlightText(this, &SConcertSessionBrowser::HighlightSearchText) .DefaultServerURL(DefaultServerUrlArg)
```

<a id="sym-149807"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 695 · function

```
SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271102()
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — [this]
695 Возвращает DefaultServerUrl.Get()
```

<a id="sym-149808"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 698 · function

```
SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271202()
```

Лямбда AST · строки 698–698

```
698 Захват лямбды — [this]
698 Возвращает GetController()->GetServers()
```

<a id="sym-149809"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 699 · function

```
SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271302(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 699–699

```
699 Захват лямбды — [this]
699 Вызывает RequestCreateSession(Item)
```

<a id="sym-149810"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 700 · function

```
SConcertSessionBrowser::MakeNewSessionRowWidget::__anon125f17271402(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 700–700

```
700 Захват лямбды — [this]
700 Вызывает RemoveSessionRow(Item)
```

<a id="sym-149811"></a>

## SConcertSessionBrowser::MakeSaveSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 705 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeSaveSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & SaveItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 705–713

```
708 Возвращает SNew(SSaveRestoreSessionRow, SaveItem, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .OnAcceptFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& ArchiveName) { RequestArchiveSession(Item, ArchiveName); }) // Accepting archive the session. .OnDeclineFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { RemoveSessionRow(Item); }) // Declining removes the editable 'save session as' row from the view. .HighlightText(this, &SConcertSessionBrowser::HighlightSearchText)
```

<a id="sym-149812"></a>

## SConcertSessionBrowser::MakeSaveSessionRowWidget::__anon125f17271502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 710 · function

```
SConcertSessionBrowser::MakeSaveSessionRowWidget::__anon125f17271502(const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& ArchiveName)
```

Лямбда AST · строки 710–710

```
710 Захват лямбды — [this]
710 Вызывает RequestArchiveSession(Item, ArchiveName)
```

<a id="sym-149813"></a>

## SConcertSessionBrowser::MakeSaveSessionRowWidget::__anon125f17271602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 711 · function

```
SConcertSessionBrowser::MakeSaveSessionRowWidget::__anon125f17271602(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [this]
711 Вызывает RemoveSessionRow(Item)
```

<a id="sym-149814"></a>

## SConcertSessionBrowser::MakeGroupRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 715 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeGroupRowWidget(const TSharedPtr<FConcertTreeItem> & Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 715–721

```
717 Объявляет — const bool bIsActive = Item == ActiveSessionsGroupItem;
718 Возвращает SNew(SSessionGroupRow, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .GroupType(bIsActive ? SSessionGroupRow::EGroupType::Active : SSessionGroupRow::EGroupType::Archived)
```

<a id="sym-149815"></a>

## SConcertSessionBrowser::MakeRestoreSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 723 · function

```
TSharedRef<ITableRow> SConcertSessionBrowser::MakeRestoreSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & RestoreItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 723–731

```
726 Возвращает SNew(SSaveRestoreSessionRow, RestoreItem, OwnerTable) .Padding(FConcertFrontendStyle::Get()->GetMargin("Concert.SessionRowPadding")) .OnAcceptFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& SessionName) { RequestRestoreSession(Item, SessionName); }) // Accepting restores the session. .OnDeclineFunc([this](const TSharedPtr<FConcertSessionTreeItem>& Item) { RemoveSessionRow(Item); }) // Declining removes the editable 'restore session as' row from the view. .HighlightText(this, &SConcertSessionBrowser::HighlightSearchText)
```

<a id="sym-149816"></a>

## SConcertSessionBrowser::MakeRestoreSessionRowWidget::__anon125f17271702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 728 · function

```
SConcertSessionBrowser::MakeRestoreSessionRowWidget::__anon125f17271702(const TSharedPtr<FConcertSessionTreeItem>& Item, const FString& SessionName)
```

Лямбда AST · строки 728–728

```
728 Захват лямбды — [this]
728 Вызывает RequestRestoreSession(Item, SessionName)
```

<a id="sym-149817"></a>

## SConcertSessionBrowser::MakeRestoreSessionRowWidget::__anon125f17271802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 729 · function

```
SConcertSessionBrowser::MakeRestoreSessionRowWidget::__anon125f17271802(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 729–729

```
729 Захват лямбды — [this]
729 Вызывает RemoveSessionRow(Item)
```

<a id="sym-149818"></a>

## SConcertSessionBrowser::InsertNewSessionEditableRowInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 733 · function

```
void SConcertSessionBrowser::InsertNewSessionEditableRowInternal()
```

AST · строки 733–739

```
736 Объявляет — FConcertSessionTreeItem Item;
737 Записывает в Item.Type значение FConcertSessionTreeItem::EType::NewSession
738 Вызывает InsertEditableSessionRow(MakeShared<FConcertSessionTreeItem>(MoveTemp(Item)), nullptr)
```

<a id="sym-149819"></a>

## SConcertSessionBrowser::InsertRestoreSessionAsEditableRowInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 741 · function

```
void SConcertSessionBrowser::InsertRestoreSessionAsEditableRowInternal(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem)
```

AST · строки 741–745

```
744 Вызывает InsertEditableSessionRow(MakeShared<FConcertSessionTreeItem>(ArchivedItem->MakeCopyAsType(FConcertSessionTreeItem::EType::RestoreSession)), ArchivedItem)
```

<a id="sym-149820"></a>

## SConcertSessionBrowser::InsertArchiveSessionAsEditableRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 747 · function

```
void SConcertSessionBrowser::InsertArchiveSessionAsEditableRow(const TSharedPtr<FConcertSessionTreeItem> & LiveItem)
```

AST · строки 747–751

```
750 Вызывает InsertEditableSessionRow(MakeShared<FConcertSessionTreeItem>(LiveItem->MakeCopyAsType(FConcertSessionTreeItem::EType::SaveSession)), LiveItem)
```

<a id="sym-149821"></a>

## SConcertSessionBrowser::InsertEditableSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 753 · function

```
void SConcertSessionBrowser::InsertEditableSessionRow(TSharedPtr<FConcertSessionTreeItem> EditableItem,TSharedPtr<FConcertSessionTreeItem> ParentItem)
```

AST · строки 753–778

```
756 Объявляет — const EInsertPosition InsertPosition = InsertSessionAfterParentIfAvailableOrAtBeginning(EditableItem, ParentItem);
759 Вызывает RemoveSession(EditableSessionRow)
760 Записывает в EditableSessionRow значение EditableItem
761 Записывает в EditableSessionRowParent значение ParentItem
764 Вызывает SessionsView->SetSelection(EditableItem)
765 Вызывает SessionsView->RequestListRefresh()
770 Если (InsertPosition == EInsertPosition::AtBeginning)
772   Вызывает SessionsView->ScrollToTop()
774 Иначе
776   Вызывает SessionsView->RequestNavigateToItem(EditableItem)
```

<a id="sym-149822"></a>

## SConcertSessionBrowser::RemoveSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 780 · function

```
void SConcertSessionBrowser::RemoveSessionRow(const TSharedPtr<FConcertSessionTreeItem> & Item)
```

AST · строки 780–799

```
782 Вызывает RemoveSession(Item)
785 Если (Item == EditableSessionRowParent)
787   Вызывает RemoveSession(EditableSessionRow)
788   Вызывает EditableSessionRow.Reset()
792 Если (Item == EditableSessionRow)
794   Вызывает EditableSessionRow.Reset()
795   Вызывает EditableSessionRowParent.Reset()
798 Вызывает SessionsView->RequestListRefresh()
```

<a id="sym-149823"></a>

## SConcertSessionBrowser::MakeSessionTableFooter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 801 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeSessionTableFooter()
```

AST · строки 801–849

```
803 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock).Text_Lambda([this]() { // Don't count the 'New Session', 'Restore Session' and 'Archive Session' editable row, they are transient rows used for inline input only. const int32 DisplayedSessionNum = Sessions.Num() - (EditableSessionRow.IsValid() ? 1 : 0); const int32 AvailableSessionNum = GetController()->GetActiveSessions().Num() + GetController()->GetArchivedSessions().Num(); const int32 ServerNum = GetController()->GetServers().Num(); // If all discovered session are displayed (none excluded by a filter). if (DisplayedSessionNum == AvailableSessionNum) { if (GetController()->GetServers().Num() == 0) { return LOCTEXT("NoServerNoFilter", "No servers found"); } else { return FText::Format(LOCTEXT("NSessionNServerNoFilter", "{0} {0}|plural(one=session,other=sessions) on {1} {1}|plural(one=server,other=servers)"), DisplayedSessionNum, ServerNum); } } else // A filter is excluding at least one session. { if (DisplayedSessionNum == 0) { return FText::Format(LOCTEXT("NoSessionMatchNServer", "No matching sessions ({0} total on {1} {1}|plural(one=server,other=servers))"), AvailableSessionNum, ServerNum); } else { return FText::Format(LOCTEXT("NSessionNServer", "Showing {0} of {1} {1}|plural(one=session,other=sessions) on {2} {2}|plural(one=server,other=servers)"), DisplayedSessionNum, AvailableSessionNum, ServerNum); } } }) ] +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SSpacer) ]
```

<a id="sym-149824"></a>

## SConcertSessionBrowser::MakeSessionTableFooter::__anon125f17271902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 809 · function

```
SConcertSessionBrowser::MakeSessionTableFooter::__anon125f17271902()
```

Лямбда AST · строки 809–841

```
808 Захват лямбды — [this]
811 Объявляет — const int32 DisplayedSessionNum = Sessions.Num() - (EditableSessionRow.IsValid() ? 1 : 0);
812 Объявляет — const int32 AvailableSessionNum = GetController()->GetActiveSessions().Num() + GetController()->GetArchivedSessions().Num();
813 Объявляет — const int32 ServerNum = GetController()->GetServers().Num();
816 Если (DisplayedSessionNum == AvailableSessionNum)
818   Если (GetController()->GetServers().Num() == 0)
820     Возвращает LOCTEXT("NoServerNoFilter", "No servers found")
822   Иначе
824     Возвращает FText::Format(LOCTEXT("NSessionNServerNoFilter", "{0} {0}|plural(one=session,other=sessions) on {1} {1}|plural(one=server,other=servers)"), DisplayedSessionNum, ServerNum)
828 Иначе
830   Если (DisplayedSessionNum == 0)
832     Возвращает FText::Format(LOCTEXT("NoSessionMatchNServer", "No matching sessions ({0} total on {1} {1}|plural(one=server,other=servers))"), AvailableSessionNum, ServerNum)
835   Иначе
837     Возвращает FText::Format(LOCTEXT("NSessionNServer", "Showing {0} of {1} {1}|plural(one=session,other=sessions) on {2} {2}|plural(one=server,other=servers)"), DisplayedSessionNum, AvailableSessionNum, ServerNum)
```

<a id="sym-149825"></a>

## SConcertSessionBrowser::OnFilterMenuChecked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 851 · function

```
void SConcertSessionBrowser::OnFilterMenuChecked(const FName MenuName)
```

AST · строки 851–882

```
853 Если (MenuName == ConcertBrowserUtils::LastModifiedCheckBoxMenuName)
855   Выбор ветви — switch (PersistentSettings->LastModifiedTimeFormat)
857     Ветка ETimeFormat::Relative
858       Записывает в PersistentSettings->LastModifiedTimeFormat значение ETimeFormat::Absolute
859       Выходит из ближайшего цикла или switch — break;
860     Ветка ETimeFormat::Absolute
861       Записывает в PersistentSettings->LastModifiedTimeFormat значение ETimeFormat::Relative
862       Выходит из ближайшего цикла или switch — break;
863     Ветка default
864       Вызывает checkNoEntry()
867 Иначе
867   Если (MenuName == ConcertBrowserUtils::ActiveSessionsCheckBoxMenuName)
869     Записывает в PersistentSettings->bShowActiveSessions значение !PersistentSettings->bShowActiveSessions
871   Иначе
871     Если (MenuName == ConcertBrowserUtils::ArchivedSessionsCheckBoxMenuName)
873       Записывает в PersistentSettings->bShowArchivedSessions значение !PersistentSettings->bShowArchivedSessions
875     Иначе
875       Если (MenuName == ConcertBrowserUtils::DefaultServerCheckBoxMenuName)
877         Записывает в PersistentSettings->bShowDefaultServerSessionsOnly значение !PersistentSettings->bShowDefaultServerSessionsOnly
879 Записывает в bRefreshSessionFilter значение true
881 Вызывает PersistentSettings->SaveConfig()
```

<a id="sym-149826"></a>

## SConcertSessionBrowser::MakeTableContextualMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 884 · function

```
TSharedPtr<SWidget> SConcertSessionBrowser::MakeTableContextualMenu()
```

AST · строки 884–961

```
886 Если (SessionsView->GetSelectedItems().Num() == 0)
889   Возвращает UE::ConcertSharedSlate::MakeTableContextMenu(SessionHeaderRow.ToSharedRef(), {}, true)
892 Объявляет — const TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
893 Если (SelectedItems.Num() == 0)
896   Возвращает nullptr
898 Объявляет — TSharedPtr<FConcertSessionTreeItem> Item = SelectedItems[0];
900 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
901 Вызывает ExtendSessionContextMenu.ExecuteIfBound(Item, Extender.Get())
902 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, Extender);
905 Вызывает MenuBuilder.BeginSection(SessionContextMenuExtensionHooks::ManageSession, Item->Type == FConcertSessionTreeItem::EType::ActiveSession ? LOCTEXT("ActiveSessionSection", "Active Session"): LOCTEXT("ArchivedSessionSection", "Archived Session"))
909 Если (Item->Type == FConcertSessionTreeItem::EType::ActiveSession)
911   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CtxMenuArchive", "Archive"), LOCTEXT("CtxMenuArchive_Tooltip", "Archived the Session"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ OnArchiveButtonClicked(); }), FCanExecuteAction::CreateLambda([SelectedCount = SelectedItems.Num()] { return SelectedCount == 1; }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button)
922 Иначе
924   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CtxMenuRestore", "Restore"), LOCTEXT("CtxMenuRestore_Tooltip", "Restore the Session"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ OnRestoreButtonClicked(); }), FCanExecuteAction::CreateLambda([SelectedCount = SelectedItems.Num()] { return SelectedCount == 1; }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button)
936 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CtxMenuRename", "Rename"), LOCTEXT("CtxMenuRename_Tooltip", "Rename the Session"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Item](){ OnBeginEditingSessionName(Item); }), FCanExecuteAction::CreateLambda([this] { return IsRenameButtonEnabledInternal(); }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button)
947 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CtxMenuDelete", "Delete"), FText::Format(LOCTEXT("CtxMenuDelete_Tooltip", "Delete the {0}|plural(one=Session,other=Sessions)"), SelectedItems.Num()), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ OnDeleteButtonClicked(); }), FCanExecuteAction::CreateLambda([this] { return IsDeleteButtonEnabledInternal(); }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button)
958 Вызывает MenuBuilder.EndSection()
960 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149827"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 916 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271a02()
```

Лямбда AST · строки 916–916

```
916 Захват лямбды — [this]
916 Вызывает OnArchiveButtonClicked()
```

<a id="sym-149828"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 917 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271b02
```

Лямбда AST · строки 917–917

```
917 Захват лямбды — [SelectedCount = SelectedItems.Num()]
917 Возвращает SelectedCount == 1
```

<a id="sym-149829"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 918 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271c02
```

Лямбда AST · строки 918–918

```
918 Захват лямбды — [this]
918 Возвращает false
```

<a id="sym-149830"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 929 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271d02()
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — [this]
929 Вызывает OnRestoreButtonClicked()
```

<a id="sym-149831"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 930 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271e02
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — [SelectedCount = SelectedItems.Num()]
930 Возвращает SelectedCount == 1
```

<a id="sym-149832"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 931 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17271f02
```

Лямбда AST · строки 931–931

```
931 Захват лямбды — [this]
931 Возвращает false
```

<a id="sym-149833"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 941 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272002()
```

Лямбда AST · строки 941–941

```
941 Захват лямбды — [this, Item]
941 Вызывает OnBeginEditingSessionName(Item)
```

<a id="sym-149834"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 942 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272102
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — [this]
942 Возвращает IsRenameButtonEnabledInternal()
```

<a id="sym-149835"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 943 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272202
```

Лямбда AST · строки 943–943

```
943 Захват лямбды — [this]
943 Возвращает false
```

<a id="sym-149836"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 952 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272302()
```

Лямбда AST · строки 952–952

```
952 Захват лямбды — [this]
952 Вызывает OnDeleteButtonClicked()
```

<a id="sym-149837"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 953 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272402
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — [this]
953 Возвращает IsDeleteButtonEnabledInternal()
```

<a id="sym-149838"></a>

## SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 954 · function

```
SConcertSessionBrowser::MakeTableContextualMenu::__anon125f17272502
```

Лямбда AST · строки 954–954

```
954 Захват лямбды — [this]
954 Возвращает false
```

<a id="sym-149839"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 963 · function

```
TSharedRef<SWidget> SConcertSessionBrowser::MakeViewOptionsComboButtonMenu()
```

AST · строки 963–1023

```
965 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
967 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayLastModifiedInRelativeTime", "Display Relative Time"), TAttribute<FText>::CreateLambda([this]() { const bool bIsVisible = SessionHeaderRow->IsColumnVisible(ConcertBrowserUtils::LastModifiedColName); return bIsVisible ? LOCTEXT("DisplayLastModifiedInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayLastModifiedInRelativeTime.Tooltip.Hidden", "Disabled because the Last Modified column is hidden."); }), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SConcertSessionBrowser::OnFilterMenuChecked, ConcertBrowserUtils::LastModifiedCheckBoxMenuName), FCanExecuteAction::CreateLambda([this] { return SessionHeaderRow->IsColumnVisible(ConcertBrowserUtils::LastModifiedColName); }), FIsActionChecked::CreateLambda([this] { return PersistentSettings->LastModifiedTimeFormat == ETimeFormat::Relative; })), NAME_None, EUserInterfaceActionType::ToggleButton )
984 Вызывает MenuBuilder.AddSeparator()
986 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ActiveSessions_Label", "Active Sessions"), LOCTEXT("ActiveSessions_Tooltip", "Displays Active Sessions"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SConcertSessionBrowser::OnFilterMenuChecked, ConcertBrowserUtils::ActiveSessionsCheckBoxMenuName), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return PersistentSettings->bShowActiveSessions; })), NAME_None, EUserInterfaceActionType::ToggleButton )
998 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ArchivedSessions_Label", "Archived Sessions"), LOCTEXT("ArchivedSessions_Tooltip", "Displays Archived Sessions"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SConcertSessionBrowser::OnFilterMenuChecked, ConcertBrowserUtils::ArchivedSessionsCheckBoxMenuName), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return PersistentSettings->bShowArchivedSessions; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1010 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DefaultServer_Label", "Default Server Sessions"), LOCTEXT("DefaultServer_Tooltip", "Displays Sessions Hosted By the Default Server"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SConcertSessionBrowser::OnFilterMenuChecked, ConcertBrowserUtils::DefaultServerCheckBoxMenuName), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return PersistentSettings->bShowDefaultServerSessionsOnly; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1022 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149840"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 970 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272602()
```

Лямбда AST · строки 970–975

```
969 Захват лямбды — [this]
971 Объявляет — const bool bIsVisible = SessionHeaderRow->IsColumnVisible(ConcertBrowserUtils::LastModifiedColName);
972 Возвращает bIsVisible ? LOCTEXT("DisplayLastModifiedInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayLastModifiedInRelativeTime.Tooltip.Hidden", "Disabled because the Last Modified column is hidden.")
```

<a id="sym-149841"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 979 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272702
```

Лямбда AST · строки 979–979

```
979 Захват лямбды — [this]
979 Возвращает SessionHeaderRow->IsColumnVisible(ConcertBrowserUtils::LastModifiedColName)
```

<a id="sym-149842"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 980 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272802
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — [this]
980 Возвращает PersistentSettings->LastModifiedTimeFormat == ETimeFormat::Relative
```

<a id="sym-149843"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 992 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272902
```

Лямбда AST · строки 992–992

```
992 Захват лямбды — []
992 Возвращает true
```

<a id="sym-149844"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 993 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272a02
```

Лямбда AST · строки 993–993

```
993 Захват лямбды — [this]
993 Возвращает PersistentSettings->bShowActiveSessions
```

<a id="sym-149845"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1004 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272b02
```

Лямбда AST · строки 1004–1004

```
1004 Захват лямбды — []
1004 Возвращает true
```

<a id="sym-149846"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1005 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272c02
```

Лямбда AST · строки 1005–1005

```
1005 Захват лямбды — [this]
1005 Возвращает PersistentSettings->bShowArchivedSessions
```

<a id="sym-149847"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1016 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272d02
```

Лямбда AST · строки 1016–1016

```
1016 Захват лямбды — []
1016 Возвращает true
```

<a id="sym-149848"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1017 · function

```
SConcertSessionBrowser::MakeViewOptionsComboButtonMenu::__anon125f17272e02
```

Лямбда AST · строки 1017–1017

```
1017 Захват лямбды — [this]
1017 Возвращает PersistentSettings->bShowDefaultServerSessionsOnly
```

<a id="sym-149849"></a>

## SConcertSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1025 · function

```
void SConcertSessionBrowser::OnSessionSelectionChanged(TSharedPtr<FConcertTreeItem> SelectedSession,ESelectInfo::Type SelectInfo)
```

AST · строки 1025–1031

```
1027 Если (!IsGroupItem(SelectedSession))
1029   Вызывает OnSessionSelectionChanged(StaticCastSharedPtr<FConcertSessionTreeItem>(SelectedSession), SelectInfo)
```

<a id="sym-149850"></a>

## SConcertSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1033 · function

```
void SConcertSessionBrowser::OnSessionSelectionChanged(TSharedPtr<FConcertSessionTreeItem> SelectedSession,ESelectInfo::Type SelectInfo)
```

AST · строки 1033–1046

```
1036 Если (EditableSessionRow.IsValid() && SelectInfo != ESelectInfo::Direct)
1038   Вызывает RemoveSessionRow(EditableSessionRow)
1039   Вызывает check(!EditableSessionRow.IsValid() && !EditableSessionRowParent.IsValid())
1043 Вызывает Clients.Reset()
1045 Вызывает OnSessionClicked.ExecuteIfBound(SelectedSession)
```

<a id="sym-149851"></a>

## SConcertSessionBrowser::IsNewButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1048 · function

```
bool SConcertSessionBrowser::IsNewButtonEnabledInternal() const
```

AST · строки 1048–1051

```
1050 Возвращает GetController()->CanEverCreateSessions() && GetController()->GetServers().Num() > 0
```

<a id="sym-149852"></a>

## SConcertSessionBrowser::IsRestoreButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1053 · function

```
bool SConcertSessionBrowser::IsRestoreButtonEnabledInternal() const
```

AST · строки 1053–1057

```
1055 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1056 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ArchivedSession
```

<a id="sym-149853"></a>

## SConcertSessionBrowser::IsArchiveButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1059 · function

```
bool SConcertSessionBrowser::IsArchiveButtonEnabledInternal() const
```

AST · строки 1059–1063

```
1061 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1062 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ActiveSession
```

<a id="sym-149854"></a>

## SConcertSessionBrowser::IsRenameButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1065 · function

```
bool SConcertSessionBrowser::IsRenameButtonEnabledInternal() const
```

AST · строки 1065–1075

```
1067 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1068 Если (SelectedItems.Num() != 1)
1070   Возвращает false
1073 Возвращает (SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ActiveSession && GetController()->CanRenameActiveSession(SelectedItems[0]->ServerAdminEndpointId, SelectedItems[0]->SessionId)) || (SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ArchivedSession && GetController()->CanRenameArchivedSession(SelectedItems[0]->ServerAdminEndpointId, SelectedItems[0]->SessionId))
```

<a id="sym-149855"></a>

## SConcertSessionBrowser::IsDeleteButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1077 · function

```
bool SConcertSessionBrowser::IsDeleteButtonEnabledInternal() const
```

AST · строки 1077–1087

```
1079 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1080 Если (SelectedItems.Num() == 0)
1082   Возвращает false
1085 Возвращает (SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ActiveSession && GetController()->CanDeleteActiveSession(SelectedItems[0]->ServerAdminEndpointId, SelectedItems[0]->SessionId)) || (SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ArchivedSession && GetController()->CanDeleteArchivedSession(SelectedItems[0]->ServerAdminEndpointId, SelectedItems[0]->SessionId))
```

<a id="sym-149856"></a>

## SConcertSessionBrowser::OnNewButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1089 · function

```
FReply SConcertSessionBrowser::OnNewButtonClicked()
```

AST · строки 1089–1093

```
1091 Вызывает InsertNewSessionEditableRowInternal()
1092 Возвращает FReply::Handled()
```

<a id="sym-149857"></a>

## SConcertSessionBrowser::OnRestoreButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1095 · function

```
FReply SConcertSessionBrowser::OnRestoreButtonClicked()
```

AST · строки 1095–1104

```
1097 Объявляет — const TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1098 Если (SelectedItems.Num() == 1)
1100   Вызывает InsertRestoreSessionAsEditableRowInternal(SelectedItems[0])
1103 Возвращает FReply::Handled()
```

<a id="sym-149858"></a>

## SConcertSessionBrowser::OnArchiveButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1106 · function

```
FReply SConcertSessionBrowser::OnArchiveButtonClicked()
```

AST · строки 1106–1115

```
1108 Объявляет — const TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1109 Если (SelectedItems.Num() == 1)
1111   Вызывает InsertArchiveSessionAsEditableRow(SelectedItems[0])
1114 Возвращает FReply::Handled()
```

<a id="sym-149859"></a>

## SConcertSessionBrowser::OnDeleteButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1117 · function

```
FReply SConcertSessionBrowser::OnDeleteButtonClicked()
```

AST · строки 1117–1121

```
1119 Вызывает RequestDeleteSessions(GetSelectedItems())
1120 Возвращает FReply::Handled()
```

<a id="sym-149860"></a>

## SConcertSessionBrowser::OnBeginEditingSessionName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1123 · function

```
void SConcertSessionBrowser::OnBeginEditingSessionName(TSharedPtr<FConcertSessionTreeItem> Item)
```

Передаёт управление Item->OnBeginEditSessionNameRequest.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает Item->OnBeginEditSessionNameRequest.Broadcast()
```

<a id="sym-149861"></a>

## SConcertSessionBrowser::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1128 · function

```
void SConcertSessionBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1128–1143

```
1131 Если (DefaultServerUrl.IsSet() && LastDefaultServerUrl != DefaultServerUrl.Get())
1133   Записывает в LastDefaultServerUrl значение DefaultServerUrl.Get()
1134   Записывает в bRefreshSessionFilter значение true
1138 Если (bRefreshSessionFilter)
1140   Вызывает RefreshSessionList()
1141   Записывает в bRefreshSessionFilter значение false
```

<a id="sym-149862"></a>

## SConcertSessionBrowser::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1145 · function

```
FReply SConcertSessionBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1145–1174

```
1151 Если (InKeyEvent.GetKey() == EKeys::Delete && !EditableSessionRow.IsValid())
1153   Вызывает RequestDeleteSessions(GetSelectedItems())
1154   Возвращает FReply::Handled()
1157 Если (InKeyEvent.GetKey() == EKeys::Escape && EditableSessionRow.IsValid())
1159   Вызывает RemoveSessionRow(EditableSessionRow)
1160   Вызывает check(!EditableSessionRow.IsValid() && !EditableSessionRowParent.IsValid())
1161   Возвращает FReply::Handled()
1164 Если (InKeyEvent.GetKey() == EKeys::F2 && !EditableSessionRow.IsValid())
1166   Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = GetSelectedItems();
1167   Если (SelectedItems.Num() == 1)
1169     Вызывает SelectedItems[0]->OnBeginEditSessionNameRequest.Broadcast()
1173 Возвращает FReply::Unhandled()
```

<a id="sym-149863"></a>

## SConcertSessionBrowser::GetSelectedItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1176 · function

```
TArray<TSharedPtr<FConcertSessionTreeItem>> SConcertSessionBrowser::GetSelectedItems() const
```

AST · строки 1176–1186

```
1178 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> Result;
1179 Объявляет — const TArray<TSharedPtr<FConcertTreeItem>> Selected = SessionsView->GetSelectedItems();
1180 Вызывает Algo::ForEachIf( Selected, [this](const TSharedPtr<FConcertTreeItem>& Item){ return !IsGroupItem(Item); }, [&Result](const TSharedPtr<FConcertTreeItem>& Item){ Result.Add(StaticCastSharedPtr<FConcertSessionTreeItem>(Item)); } )
1185 Возвращает Result
```

<a id="sym-149864"></a>

## SConcertSessionBrowser::GetSelectedItems::__anon125f17272f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1182 · function

```
SConcertSessionBrowser::GetSelectedItems::__anon125f17272f02(const TSharedPtr<FConcertTreeItem>& Item)
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — [this]
1182 Возвращает !IsGroupItem(Item)
```

<a id="sym-149865"></a>

## SConcertSessionBrowser::GetSelectedItems::__anon125f17273002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1183 · function

```
SConcertSessionBrowser::GetSelectedItems::__anon125f17273002(const TSharedPtr<FConcertTreeItem>& Item)
```

Лямбда AST · строки 1183–1183

```
1183 Захват лямбды — [&Result]
1183 Вызывает Result.Add(StaticCastSharedPtr<FConcertSessionTreeItem>(Item))
```

<a id="sym-149866"></a>

## SConcertSessionBrowser::RequestCreateSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1188 · function

```
void SConcertSessionBrowser::RequestCreateSession(const TSharedPtr<FConcertSessionTreeItem> & NewItem)
```

AST · строки 1188–1192

```
1190 Вызывает GetController()->CreateSession(NewItem->ServerAdminEndpointId, NewItem->SessionName, NewItem->ProjectName)
1191 Вызывает RemoveSessionRow(NewItem)
```

<a id="sym-149867"></a>

## SConcertSessionBrowser::RequestArchiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1194 · function

```
void SConcertSessionBrowser::RequestArchiveSession(const TSharedPtr<FConcertSessionTreeItem> & SaveItem,const FString & ArchiveName)
```

AST · строки 1194–1198

```
1196 Вызывает GetController()->ArchiveSession(SaveItem->ServerAdminEndpointId, SaveItem->SessionId, ArchiveName, FConcertSessionFilter())
1197 Вызывает RemoveSessionRow(SaveItem)
```

<a id="sym-149868"></a>

## SConcertSessionBrowser::RequestRestoreSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1200 · function

```
void SConcertSessionBrowser::RequestRestoreSession(const TSharedPtr<FConcertSessionTreeItem> & RestoreItem,const FString & SessionName)
```

AST · строки 1200–1204

```
1202 Вызывает GetController()->RestoreSession(RestoreItem->ServerAdminEndpointId, RestoreItem->SessionId, SessionName, FConcertSessionFilter())
1203 Вызывает RemoveSessionRow(RestoreItem)
```

<a id="sym-149869"></a>

## SConcertSessionBrowser::RequestRenameSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1206 · function

```
void SConcertSessionBrowser::RequestRenameSession(const TSharedPtr<FConcertSessionTreeItem> & RenamedItem,const FString & NewName)
```

AST · строки 1206–1220

```
1208 Если (RenamedItem->Type == FConcertSessionTreeItem::EType::ActiveSession)
1210   Вызывает GetController()->RenameActiveSession(RenamedItem->ServerAdminEndpointId, RenamedItem->SessionId, NewName)
1212 Иначе
1212   Если (RenamedItem->Type == FConcertSessionTreeItem::EType::ArchivedSession)
1214     Вызывает GetController()->RenameArchivedSession(RenamedItem->ServerAdminEndpointId, RenamedItem->SessionId, NewName)
1219 Записывает в RenamedItem->SessionName значение NewName
```

<a id="sym-149870"></a>

## SConcertSessionBrowser::RequestDeleteSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SConcertSessionBrowser.cpp, строка 1222 · function

```
void SConcertSessionBrowser::RequestDeleteSessions(const TArray<TSharedPtr<FConcertSessionTreeItem>> & ItemsToDelete)
```

AST · строки 1222–1234

```
1224 Если (ItemsToDelete.Num() == 0)
1226   Завершает вызов без значения
1229 Если (!AskUserToDeleteSessions.IsBound() || AskUserToDeleteSessions.Execute(ItemsToDelete))
1231   Вызывает ConcertBrowserUtils::RequestItemDeletion(*GetController().Get(), ItemsToDelete)
1233 Вызывает PostRequestedDeleteSession.ExecuteIfBound(ItemsToDelete)
```

<a id="sym-149871"></a>

## SNewSessionRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 17 · function

```
void SNewSessionRow::Construct(const FArguments & InArgs,TSharedPtr<FConcertSessionTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 17–43

```
19 Записывает в Item значение MoveTemp(InItem)
20 Записывает в GetServersFunc значение InArgs._GetServerFunc
21 Записывает в AcceptFunc значение InArgs._OnAcceptFunc
22 Записывает в DeclineFunc значение InArgs._OnDeclineFunc
23 Записывает в HighlightText значение InArgs._HighlightText
24 Записывает в DefaultServerURL значение InArgs._DefaultServerURL
26 Вызывает check(GetServersFunc)
27 Вызывает check(AcceptFunc)
28 Вызывает check(DeclineFunc)
31 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionTreeItem>>::Construct(FSuperRowType::FArguments().Padding(InArgs._Padding), InOwnerTableView)
34 Вызывает TemporaryColumnShower .SetHeaderRow(InOwnerTableView->GetHeaderRow()) .SaveVisibilityAndSet(ConcertBrowserUtils::SessionColName, true) .SaveVisibilityAndSet(ConcertBrowserUtils::ServerColName, true) .SaveVisibilityAndSet(ConcertBrowserUtils::VersionColName, true) .SaveVisibilityAndSet(ConcertBrowserUtils::ProjectColName, true)
42 Вызывает UpdateServerList()
```

<a id="sym-149872"></a>

## SNewSessionRow::~SNewSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 45 · function

```
SNewSessionRow::~SNewSessionRow()
```

Передаёт управление TemporaryColumnShower.ResetToSavedVisibilities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TemporaryColumnShower.ResetToSavedVisibilities()
```

<a id="sym-149873"></a>

## SNewSessionRow::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 50 · function

```
void SNewSessionRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 50–60

```
53 Вызывает UpdateServerList()
56 Если (!bInitialFocusTaken)
58   Записывает в bInitialFocusTaken значение FSlateApplication::Get().SetKeyboardFocus(EditableSessionName.ToSharedRef())
```

<a id="sym-149874"></a>

## SNewSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 62 · function

```
TSharedRef<SWidget> SNewSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 62–176

```
64 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
66 Если (ColumnName == ConcertBrowserUtils::SessionColName)
68   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1.f, 1.f, 4.f, 1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] +SHorizontalBox::Slot() [ SAssignNew(EditableSessionName, SEditableTextBox) .HintText(LOCTEXT("EnterSessionNameHint", "Enter a session name")) .OnTextCommitted(this, &SNewSessionRow::OnSessionNameCommitted) .OnKeyDownHandler(this, &SNewSessionRow::OnKeyDownHandler) .OnTextChanged(this, &SNewSessionRow::OnSessionNameChanged) ] ] ]
107 Если (ColumnName == ConcertBrowserUtils::ServerColName)
109   Возвращает SNew(SHorizontalBox) // 'Server' combo +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 1) [ SAssignNew(ServersComboBox, SComboBox<TSharedPtr<FConcertServerInfo>>) .OptionsSource(&Servers) .OnGenerateWidget(this, &SNewSessionRow::OnGenerateServersComboOptionWidget) .ToolTipText(LOCTEXT("SelectServerTooltip", "Select the server on which the session should be created")) [ MakeSelectedServerWidget() ] ]
125 Если (ColumnName == ConcertBrowserUtils::VersionColName)
127   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(1.0f, 0.0f)) // 'Accept' button +SUniformGridPanel::Slot(0, 0) [ ConcertBrowserUtils::MakePositiveActionButton( FAppStyle::GetBrush("Icons.Check"), LOCTEXT("CreateCheckIconTooltip", "Create the session"), TAttribute<bool>::Create([this]() { return !EditableSessionName->GetText().IsEmpty(); }), FOnClicked::CreateRaw(this, &SNewSessionRow::OnAccept)) ] // 'Decline' button +SUniformGridPanel::Slot(1, 0) [ ConcertBrowserUtils::MakeNegativeActionButton( FAppStyle::GetBrush("Icons.X"), LOCTEXT("CancelIconTooltip", "Cancel"), true, // Always enabled. FOnClicked::CreateRaw(this, &SNewSessionRow::OnDecline)) ] ]
157 Если (ColumnName == ConcertBrowserUtils::ProjectColName)
159   Объявляет — FText ProjectName = FText::AsCultureInvariant(FApp::GetProjectName());
160   Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SAssignNew(ProjectNameTextBox, SEditableTextBox) .HintText(ProjectName) .Text(ProjectName) .OnTextCommitted(this, &SNewSessionRow::OnProjectNameCommitted) .OnKeyDownHandler(this, &SNewSessionRow::OnKeyDownHandler) ]
171 Иначе
173   Вызывает check(ColumnName == ConcertBrowserUtils::LastModifiedColName)
174   Возвращает SNullWidget::NullWidget
```

<a id="sym-149875"></a>

## SNewSessionRow::GenerateWidgetForColumn::__anonc5ab8ad70102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 142 · function

```
SNewSessionRow::GenerateWidgetForColumn::__anonc5ab8ad70102()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Возвращает !EditableSessionName->GetText().IsEmpty()
```

<a id="sym-149876"></a>

## SNewSessionRow::OnGenerateServersComboOptionWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 178 · function

```
TSharedRef<SWidget> SNewSessionRow::OnGenerateServersComboOptionWidget(TSharedPtr<FConcertServerInfo> ServerItem)
```

AST · строки 178–211

```
180 Объявляет — bool bIsDefaultServer = ServerItem->ServerName == DefaultServerURL.Get();
182 Объявляет — FText Tooltip;
183 Если (bIsDefaultServer)
185   Записывает в Tooltip значение LOCTEXT("DefaultServerTooltip", "Default Configured Server")
187 Иначе
187   Если (ServerItem->ServerName == FPlatformProcess::ComputerName())
189     Записывает в Tooltip значение LOCTEXT("LocalServerTooltip", "Local Server Running on This Computer")
191   Иначе
193     Записывает в Tooltip значение LOCTEXT("OnlineServerTooltip", "Online Server")
196 Возвращает SNew(SHorizontalBox) .ToolTipText(Tooltip) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(bIsDefaultServer ? FAppStyle::Get().GetFontStyle("BoldFont") : FAppStyle::Get().GetFontStyle("NormalFont")) .Text(GetServerDisplayName(ServerItem->ServerName)) ] +SHorizontalBox::Slot() .AutoWidth() [ ConcertBrowserUtils::MakeServerVersionIgnoredWidget(ServerItem->ServerFlags) ]
```

<a id="sym-149877"></a>

## SNewSessionRow::UpdateServerList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 213 · function

```
void SNewSessionRow::UpdateServerList()
```

AST · строки 213–283

```
216 Объявляет — TSharedPtr<FConcertServerInfo> SelectedItem = ServersComboBox->GetSelectedItem();
219 Вызывает Servers.Reset()
221 Объявляет — TSharedPtr<FConcertServerInfo> LocalServerInfo;
222 Объявляет — TSharedPtr<FConcertServerInfo> DefaultServerInfo;
223 Объявляет — TSharedPtr<FConcertServerInfo> SelectedServerInfo;
226 Перебор — for (const FConcertServerInfo& ServerInfo : GetServersFunc())
228   Объявляет — TSharedPtr<FConcertServerInfo> ComboItem = MakeShared<FConcertServerInfo>(ServerInfo);
231   Если (ComboItem->ServerName == DefaultServerURL.Get())
233     Записывает в DefaultServerInfo значение ComboItem
235   Иначе
235     Если (ComboItem->ServerName == FPlatformProcess::ComputerName())
237       Записывает в LocalServerInfo значение ComboItem
240   Если (SelectedItem.IsValid() && SelectedItem->ServerName == ComboItem->ServerName)
242     Записывает в SelectedServerInfo значение ComboItem
245   Вызывает Servers.Emplace(MoveTemp(ComboItem))
249 Вызывает Servers.Sort([](const TSharedPtr<FConcertServerInfo>& Lhs, const TSharedPtr<FConcertServerInfo>& Rhs) { return Lhs->ServerName < Rhs->ServerName; })
252 Если (LocalServerInfo.IsValid() && Servers[0] != LocalServerInfo)
254   Вызывает Servers.Remove(LocalServerInfo)
255   Вызывает Servers.Insert(LocalServerInfo, 0)
259 Если (DefaultServerInfo.IsValid() && Servers[0] != DefaultServerInfo)
261   Вызывает Servers.Remove(DefaultServerInfo)
262   Вызывает Servers.Insert(DefaultServerInfo, 0)
266 Если (SelectedServerInfo.IsValid())
269   Вызывает ServersComboBox->SetSelectedItem(SelectedServerInfo)
271 Иначе
271   Если (Servers.Num())
274     Вызывает ServersComboBox->SetSelectedItem(Servers[0])
276   Иначе
278     Вызывает ServersComboBox->ClearSelection()
279     Вызывает Servers.Reset()
282 Вызывает ServersComboBox->RefreshOptions()
```

<a id="sym-149878"></a>

## SNewSessionRow::UpdateServerList::__anonc5ab8ad70202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 249 · function

```
SNewSessionRow::UpdateServerList::__anonc5ab8ad70202(const TSharedPtr<FConcertServerInfo>& Lhs, const TSharedPtr<FConcertServerInfo>& Rhs)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — []
249 Возвращает Lhs->ServerName < Rhs->ServerName
```

<a id="sym-149879"></a>

## SNewSessionRow::MakeSelectedServerWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 285 · function

```
TSharedRef<SWidget> SNewSessionRow::MakeSelectedServerWidget()
```

AST · строки 285–304

```
287 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SNewSessionRow::GetSelectedServerText) .HighlightText(HighlightText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SImage) .Image(this, &SNewSessionRow::GetSelectedServerIgnoreVersionImage) .ToolTipText(this, &SNewSessionRow::GetSelectedServerIgnoreVersionTooltip) ]
```

<a id="sym-149880"></a>

## SNewSessionRow::GetSelectedServerText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 306 · function

```
FText SNewSessionRow::GetSelectedServerText() const
```

AST · строки 306–314

```
308 Объявляет — TSharedPtr<FConcertServerInfo> SelectedServer = ServersComboBox->GetSelectedItem();
309 Если (SelectedServer.IsValid())
311   Возвращает GetServerDisplayName(SelectedServer->ServerName)
313 Возвращает LOCTEXT("SelectAServer", "Select a Server")
```

<a id="sym-149881"></a>

## SNewSessionRow::GetServerDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 316 · function

```
FText SNewSessionRow::GetServerDisplayName(const FString & ServerName) const
```

AST · строки 316–328

```
318 Объявляет — const bool bIsDefaultServer = ServerName == DefaultServerURL.Get();
319 Если (bIsDefaultServer)
321   Возвращает FText::Format(LOCTEXT("DefaultServer", "{0} (Default)"), FText::FromString(FPlatformProcess::ComputerName()))
323 Если (ServerName == FPlatformProcess::ComputerName())
325   Возвращает FText::Format(LOCTEXT("MyComputer", "{0} (My Computer)"), FText::FromString(FPlatformProcess::ComputerName()))
327 Возвращает FText::FromString(ServerName)
```

<a id="sym-149882"></a>

## SNewSessionRow::GetSelectedServerIgnoreVersionImage

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 330 · function

```
const FSlateBrush * SNewSessionRow::GetSelectedServerIgnoreVersionImage() const
```

AST · строки 330–337

```
332 Если (ServersComboBox->GetSelectedItem() && (ServersComboBox->GetSelectedItem()->ServerFlags & EConcertServerFlags::IgnoreSessionRequirement) != EConcertServerFlags::None)
334   Возвращает FAppStyle::GetBrush("Icons.Warning")
336 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-149883"></a>

## SNewSessionRow::GetSelectedServerIgnoreVersionTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 339 · function

```
FText SNewSessionRow::GetSelectedServerIgnoreVersionTooltip() const
```

AST · строки 339–346

```
341 Если (ServersComboBox->GetSelectedItem() && (ServersComboBox->GetSelectedItem()->ServerFlags & EConcertServerFlags::IgnoreSessionRequirement) != EConcertServerFlags::None)
343   Возвращает ConcertBrowserUtils::GetServerVersionIgnoredTooltip()
345 Возвращает FText()
```

<a id="sym-149884"></a>

## SNewSessionRow::OnAccept

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 348 · function

```
FReply SNewSessionRow::OnAccept()
```

AST · строки 348–374

```
350 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
351 Объявляет — FString NewSessionName = EditableSessionName->GetText().ToString();
352 Объявляет — FText InvalidNameErrorMsg = ConcertSettingsUtils::ValidateSessionName(NewSessionName);
354 Если (InvalidNameErrorMsg.IsEmpty())
356   Записывает в ItemPin->SessionName значение NewSessionName
357   Записывает в ItemPin->ServerName значение ServersComboBox->GetSelectedItem()->ServerName
358   Записывает в ItemPin->ServerAdminEndpointId значение ServersComboBox->GetSelectedItem()->AdminEndpointId
359   Объявляет — FString CandidateProjectName = ProjectNameTextBox->GetText().ToString();
360   Если (CandidateProjectName.IsEmpty())
362     Записывает в CandidateProjectName значение FApp::GetProjectName()
364   Записывает в ItemPin->ProjectName значение CandidateProjectName
365   Вызывает AcceptFunc(ItemPin)
367 Иначе
369   Вызывает EditableSessionName->SetError(InvalidNameErrorMsg)
370   Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableSessionName)
373 Возвращает FReply::Handled()
```

<a id="sym-149885"></a>

## SNewSessionRow::OnDecline

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 376 · function

```
FReply SNewSessionRow::OnDecline()
```

AST · строки 376–380

```
378 Вызывает DeclineFunc(Item.Pin())
379 Возвращает FReply::Handled()
```

<a id="sym-149886"></a>

## SNewSessionRow::OnSessionNameChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 382 · function

```
void SNewSessionRow::OnSessionNameChanged(const FText & NewName)
```

AST · строки 382–385

```
384 Вызывает EditableSessionName->SetError(ConcertSettingsUtils::ValidateSessionName(NewName.ToString()))
```

<a id="sym-149887"></a>

## SNewSessionRow::OnProjectNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 387 · function

```
void SNewSessionRow::OnProjectNameCommitted(const FText & NewProjectName,ETextCommit::Type CommitType)
```

AST · строки 387–393

```
389 Если (CommitType == ETextCommit::OnEnter)
391   Вызывает OnAccept()
```

<a id="sym-149888"></a>

## SNewSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 395 · function

```
void SNewSessionRow::OnSessionNameCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 395–401

```
397 Если (CommitType == ETextCommit::OnEnter)
399   Вызывает OnAccept()
```

<a id="sym-149889"></a>

## SNewSessionRow::OnKeyDownHandler

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.cpp, строка 403 · function

```
FReply SNewSessionRow::OnKeyDownHandler(const FGeometry &,const FKeyEvent & KeyEvent)
```

AST · строки 403–407

```
406 Возвращает KeyEvent.GetKey() == EKeys::Escape ? OnDecline() : FReply::Unhandled()
```

<a id="sym-149890"></a>

## SNewSessionRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 31 · function

```
SNewSessionRow::SLATE_BEGIN_ARGS(SNewSessionRow)
```

AST · строки 31–36

```
32 Инициализирует — : _GetServerFunc() , _OnAcceptFunc() , _OnDeclineFunc() , _HighlightText()
36 Пустое тело функции.
```

<a id="sym-149891"></a>

## SNewSessionRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 37 · prototype

```
SNewSessionRow::SLATE_ARGUMENT(FGetServersFunc,GetServerFunc)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-149892"></a>

## SNewSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 50 · prototype

```
TSharedRef<SWidget> SNewSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149874)

<a id="sym-149893"></a>

## SNewSessionRow::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 51 · prototype

```
void SNewSessionRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149873)

<a id="sym-149894"></a>

## SNewSessionRow::OnGenerateServersComboOptionWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 55 · prototype

```
TSharedRef<SWidget> SNewSessionRow::OnGenerateServersComboOptionWidget(TSharedPtr<FConcertServerInfo> Item)
```

[Разбор связанной реализации](symbols-0150.md#sym-149876)

<a id="sym-149895"></a>

## SNewSessionRow::MakeSelectedServerWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 56 · prototype

```
TSharedRef<SWidget> SNewSessionRow::MakeSelectedServerWidget()
```

[Разбор связанной реализации](symbols-0150.md#sym-149879)

<a id="sym-149896"></a>

## SNewSessionRow::GetSelectedServerText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 57 · prototype

```
FText SNewSessionRow::GetSelectedServerText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149880)

<a id="sym-149897"></a>

## SNewSessionRow::GetSelectedServerIgnoreVersionImage

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 58 · prototype

```
const FSlateBrush * SNewSessionRow::GetSelectedServerIgnoreVersionImage() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149882)

<a id="sym-149898"></a>

## SNewSessionRow::GetSelectedServerIgnoreVersionTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 59 · prototype

```
FText SNewSessionRow::GetSelectedServerIgnoreVersionTooltip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149883)

<a id="sym-149899"></a>

## SNewSessionRow::GetServerDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 60 · prototype

```
FText SNewSessionRow::GetServerDisplayName(const FString & ServerName) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149881)

<a id="sym-149900"></a>

## SNewSessionRow::OnSessionNameChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 62 · prototype

```
void SNewSessionRow::OnSessionNameChanged(const FText & NewName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149886)

<a id="sym-149901"></a>

## SNewSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 63 · prototype

```
void SNewSessionRow::OnSessionNameCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149888)

<a id="sym-149902"></a>

## SNewSessionRow::OnProjectNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 64 · prototype

```
void SNewSessionRow::OnProjectNameCommitted(const FText & NewProjectName,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149887)

<a id="sym-149903"></a>

## SNewSessionRow::OnAccept

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 66 · prototype

```
FReply SNewSessionRow::OnAccept()
```

[Разбор связанной реализации](symbols-0150.md#sym-149884)

<a id="sym-149904"></a>

## SNewSessionRow::OnDecline

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 67 · prototype

```
FReply SNewSessionRow::OnDecline()
```

[Разбор связанной реализации](symbols-0150.md#sym-149885)

<a id="sym-149905"></a>

## SNewSessionRow::OnKeyDownHandler

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 68 · prototype

```
FReply SNewSessionRow::OnKeyDownHandler(const FGeometry &,const FKeyEvent &)
```

[Разбор связанной реализации](symbols-0150.md#sym-149889)

<a id="sym-149906"></a>

## SNewSessionRow::UpdateServerList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SNewSessionRow.h, строка 70 · prototype

```
void SNewSessionRow::UpdateServerList()
```

[Разбор связанной реализации](symbols-0150.md#sym-149877)

<a id="sym-149907"></a>

## SSaveRestoreSessionRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 18 · function

```
void SSaveRestoreSessionRow::Construct(const FArguments & InArgs,TSharedPtr<FConcertSessionTreeItem> InNode,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 18–37

```
20 Записывает в Item значение MoveTemp(InNode)
21 Записывает в AcceptFunc значение InArgs._OnAcceptFunc
22 Записывает в DeclineFunc значение InArgs._OnDeclineFunc
23 Записывает в HighlightText значение InArgs._HighlightText
25 Вызывает check(AcceptFunc)
26 Вызывает check(DeclineFunc)
29 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionTreeItem>>::Construct(FSuperRowType::FArguments().Padding(InArgs._Padding), InOwnerTableView)
32 Вызывает TemporaryColumnShower .SetHeaderRow(InOwnerTableView->GetHeaderRow()) .SaveVisibilityAndSet(ConcertBrowserUtils::SessionColName, true) .SaveVisibilityAndSet(ConcertBrowserUtils::ServerColName, true) .SaveVisibilityAndSet(ConcertBrowserUtils::ProjectColName, true)
```

<a id="sym-149908"></a>

## SSaveRestoreSessionRow::~SSaveRestoreSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 39 · function

```
SSaveRestoreSessionRow::~SSaveRestoreSessionRow()
```

Передаёт управление TemporaryColumnShower.ResetToSavedVisibilities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает TemporaryColumnShower.ResetToSavedVisibilities()
```

<a id="sym-149909"></a>

## SSaveRestoreSessionRow::GetWiresNeededByDepth

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 44 · function

```
TBitArray<> SSaveRestoreSessionRow::GetWiresNeededByDepth() const
```

AST · строки 44–49

```
46 Объявляет — TBitArray<> Bits;
47 Вызывает Bits.Add(false)
48 Возвращает Bits
```

<a id="sym-149910"></a>

## SSaveRestoreSessionRow::GetDefaultName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 51 · function

```
FText SSaveRestoreSessionRow::GetDefaultName(const FConcertSessionTreeItem & InItem) const
```

AST · строки 51–67

```
53 Если (InItem.Type == FConcertSessionTreeItem::EType::SaveSession)
55   Возвращает FText::Format(LOCTEXT("DefaultName", "{0}.{1}"), FText::FromString(InItem.SessionName), FText::FromString(FDateTime::UtcNow().ToString()))
59 Объявляет — static FRegexPattern Pattern(TEXT(R"((.*)\.\d+\.\d+\.\d+\-\d+\.\d+\.\d+$)"));
60 Объявляет — FRegexMatcher Matcher(Pattern, InItem.SessionName);
61 Если (Matcher.FindNext())
63   Возвращает FText::FromString(Matcher.GetCaptureGroup(1))
66 Возвращает FText::FromString(InItem.SessionName)
```

<a id="sym-149911"></a>

## SSaveRestoreSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 69 · function

```
TSharedRef<SWidget> SSaveRestoreSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 69–181

```
71 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
73 Если (ColumnName == ConcertBrowserUtils::SessionColName)
75   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8, 0) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(4) .StyleSet(&FAppStyle::Get()) .ShouldDrawWires(true) ] // 'Restore as/Save as' text +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0, 0.0) [ SNew(STextBlock) .Text(ItemPin->Type == FConcertSessionTreeItem::EType::RestoreSession ? LOCTEXT("RestoreAs", "Restore as:") : LOCTEXT("ArchiveAs", "Archive as:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) ] // Editable text. +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SAssignNew(EditableSessionName, SEditableTextBox) .HintText(ItemPin->Type == FConcertSessionTreeItem::EType::RestoreSession ? LOCTEXT("RestoreSessionHint", "Enter a session name") : LOCTEXT("ArchivSessionHint", "Enter an archive name")) .OnTextCommitted(this, &SSaveRestoreSessionRow::OnSessionNameCommitted) .OnKeyDownHandler(this, &SSaveRestoreSessionRow::OnKeyDownHandler) .OnTextChanged(this, &SSaveRestoreSessionRow::OnSessionNameChanged) .Text(GetDefaultName(*ItemPin)) .SelectAllTextWhenFocused(true) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) ] ]
126 Если (ColumnName == ConcertBrowserUtils::ServerColName)
129   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .VAlign(VAlign_Center) [ // Server. SNew(STextBlock) .Text(FText::FromString(ItemPin->ServerName)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) .HighlightText(HighlightText) ] ]
144 Если (ColumnName == ConcertBrowserUtils::ProjectColName)
146   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(1.0f, 0.0f)) // 'Accept' button +SUniformGridPanel::Slot(0, 0) [ ConcertBrowserUtils::MakePositiveActionButton( FAppStyle::GetBrush("Icons.Check"), ItemPin->Type == FConcertSessionTreeItem::EType::RestoreSession ? LOCTEXT("RestoreCheckIconTooltip", "Restore the session") : LOCTEXT("ArchiveCheckIconTooltip", "Archive the session"), TAttribute<bool>::Create([this]() { return !EditableSessionName->GetText().IsEmpty(); }), // Enabled? FOnClicked::CreateRaw(this, &SSaveRestoreSessionRow::OnAccept)) ] // 'Cancel' button +SUniformGridPanel::Slot(1, 0) [ ConcertBrowserUtils::MakeNegativeActionButton( FAppStyle::GetBrush("Icons.X"), LOCTEXT("CancelTooltip", "Cancel"), true, // Enabled? FOnClicked::CreateRaw(this, &SSaveRestoreSessionRow::OnDecline)) ] ]
176 Иначе
178   Вызывает check(ColumnName == ConcertBrowserUtils::VersionColName || ColumnName == ConcertBrowserUtils::LastModifiedColName)
179   Возвращает SNullWidget::NullWidget
```

<a id="sym-149912"></a>

## SSaveRestoreSessionRow::GenerateWidgetForColumn::__anon0d97e4a00102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 161 · function

```
SSaveRestoreSessionRow::GenerateWidgetForColumn::__anon0d97e4a00102()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает !EditableSessionName->GetText().IsEmpty()
```

<a id="sym-149913"></a>

## SSaveRestoreSessionRow::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 183 · function

```
void SSaveRestoreSessionRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 183–190

```
186 Если (!bInitialFocusTaken)
188   Записывает в bInitialFocusTaken значение FSlateApplication::Get().SetKeyboardFocus(EditableSessionName.ToSharedRef())
```

<a id="sym-149914"></a>

## SSaveRestoreSessionRow::OnSessionNameChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 192 · function

```
void SSaveRestoreSessionRow::OnSessionNameChanged(const FText & NewName)
```

AST · строки 192–195

```
194 Вызывает EditableSessionName->SetError(ConcertSettingsUtils::ValidateSessionName(NewName.ToString()))
```

<a id="sym-149915"></a>

## SSaveRestoreSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 197 · function

```
void SSaveRestoreSessionRow::OnSessionNameCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 197–204

```
199 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
200 Если (CommitType == ETextCommit::Type::OnEnter)
202   Вызывает OnAccept()
```

<a id="sym-149916"></a>

## SSaveRestoreSessionRow::OnAccept

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 206 · function

```
FReply SSaveRestoreSessionRow::OnAccept()
```

AST · строки 206–225

```
209 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
210 Объявляет — FString Name = EditableSessionName->GetText().ToString();
213 Объявляет — FText InvalidNameErrorMsg = ConcertSettingsUtils::ValidateSessionName(Name);
214 Если (InvalidNameErrorMsg.IsEmpty())
216   Вызывает AcceptFunc(ItemPin, Name)
218 Иначе
220   Вызывает EditableSessionName->SetError(InvalidNameErrorMsg)
221   Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableSessionName)
224 Возвращает FReply::Handled()
```

<a id="sym-149917"></a>

## SSaveRestoreSessionRow::OnDecline

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 227 · function

```
FReply SSaveRestoreSessionRow::OnDecline()
```

AST · строки 227–231

```
229 Вызывает DeclineFunc(Item.Pin())
230 Возвращает FReply::Handled()
```

<a id="sym-149918"></a>

## SSaveRestoreSessionRow::OnKeyDownHandler

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.cpp, строка 233 · function

```
FReply SSaveRestoreSessionRow::OnKeyDownHandler(const FGeometry &,const FKeyEvent & KeyEvent)
```

AST · строки 233–237

```
236 Возвращает KeyEvent.GetKey() == EKeys::Escape ? OnDecline() : FReply::Unhandled()
```

<a id="sym-149919"></a>

## SSaveRestoreSessionRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 28 · function

```
SSaveRestoreSessionRow::SLATE_BEGIN_ARGS(SSaveRestoreSessionRow)
```

AST · строки 28–32

```
29 Инициализирует — : _OnAcceptFunc() , _OnDeclineFunc() , _HighlightText()
32 Пустое тело функции.
```

<a id="sym-149920"></a>

## SSaveRestoreSessionRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 33 · prototype

```
SSaveRestoreSessionRow::SLATE_ARGUMENT(FAcceptFunc,OnAcceptFunc)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-149921"></a>

## SSaveRestoreSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 42 · prototype

```
TSharedRef<SWidget> SSaveRestoreSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149911)

<a id="sym-149922"></a>

## SSaveRestoreSessionRow::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 43 · prototype

```
void SSaveRestoreSessionRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149913)

<a id="sym-149923"></a>

## SSaveRestoreSessionRow::OnSessionNameChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 45 · prototype

```
void SSaveRestoreSessionRow::OnSessionNameChanged(const FText & NewName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149914)

<a id="sym-149924"></a>

## SSaveRestoreSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 46 · prototype

```
void SSaveRestoreSessionRow::OnSessionNameCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149915)

<a id="sym-149925"></a>

## SSaveRestoreSessionRow::OnAccept

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 47 · prototype

```
FReply SSaveRestoreSessionRow::OnAccept()
```

[Разбор связанной реализации](symbols-0150.md#sym-149916)

<a id="sym-149926"></a>

## SSaveRestoreSessionRow::OnDecline

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 48 · prototype

```
FReply SSaveRestoreSessionRow::OnDecline()
```

[Разбор связанной реализации](symbols-0150.md#sym-149917)

<a id="sym-149927"></a>

## SSaveRestoreSessionRow::OnKeyDownHandler

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 49 · prototype

```
FReply SSaveRestoreSessionRow::OnKeyDownHandler(const FGeometry &,const FKeyEvent &)
```

[Разбор связанной реализации](symbols-0150.md#sym-149918)

<a id="sym-149928"></a>

## SSaveRestoreSessionRow::GetWiresNeededByDepth

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 52 · prototype

```
TBitArray<> SSaveRestoreSessionRow::GetWiresNeededByDepth() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149909)

Комментарий исходника

```
Override SMultiColumnTableRow functions to ensure a wire is drawn between the item to restore and the editable row to link them together.
```

<a id="sym-149929"></a>

## SSaveRestoreSessionRow::IsLastChild

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 53 · function

```
bool SSaveRestoreSessionRow::IsLastChild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-149930"></a>

## SSaveRestoreSessionRow::DoesItemHaveChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 54 · function

```
int32 SSaveRestoreSessionRow::DoesItemHaveChildren() const
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-149931"></a>

## SSaveRestoreSessionRow::IsItemExpanded

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 55 · function

```
bool SSaveRestoreSessionRow::IsItemExpanded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-149932"></a>

## SSaveRestoreSessionRow::GetDefaultName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSaveRestoreSessionRow.h, строка 58 · prototype

```
FText SSaveRestoreSessionRow::GetDefaultName(const FConcertSessionTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149910)

Комментарий исходника

```
Generates a default name for an archive or a restored session.
```

<a id="sym-149933"></a>

## SSessionGroupRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionGroupRow.cpp, строка 12 · function

```
void SSessionGroupRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 12–16

```
14 Записывает в GroupType значение InArgs._GroupType
15 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionTreeItem>>::Construct(FSuperRowType::FArguments().Padding(InArgs._Padding), InOwnerTableView)
```

<a id="sym-149934"></a>

## SSessionGroupRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionGroupRow.cpp, строка 18 · function

```
TSharedRef<SWidget> SSessionGroupRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 18–58

```
20 Если (ColumnName == ConcertBrowserUtils::SessionColName)
22   Объявляет — const bool bIsActive = GroupType == EGroupType::Active;
23   Объявляет — const FText Label = bIsActive ? LOCTEXT("ActiveSessionsLabel", "Active Sessions") : LOCTEXT("ArchivedSessionsLabel", "Archived Sessions");
26   Объявляет — const FSlateBrush* Glyph = bIsActive ? FConcertFrontendStyle::Get()->GetBrush("Concert.ActiveSession.Icon") : FConcertFrontendStyle::Get()->GetBrush("Concert.ArchivedSession.Icon");
29   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(Glyph) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) ]
57 Возвращает SNullWidget::NullWidget
```

<a id="sym-149935"></a>

## SSessionGroupRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionGroupRow.h, строка 30 · function

```
SSessionGroupRow::SLATE_BEGIN_ARGS(SSessionGroupRow)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-149936"></a>

## SSessionGroupRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionGroupRow.h, строка 32 · prototype

```
SSessionGroupRow::SLATE_ARGUMENT(EGroupType,GroupType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-149937"></a>

## SSessionGroupRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionGroupRow.h, строка 38 · prototype

```
TSharedRef<SWidget> SSessionGroupRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149934)

<a id="sym-149938"></a>

## SSessionRow::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 14 · function

```
void SSessionRow::Construct(const FArguments & InArgs,TSharedPtr<FConcertSessionTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 14–32

```
16 Записывает в Item значение MoveTemp(InItem)
17 Записывает в DoubleClickFunc значение InArgs._OnDoubleClickFunc
18 Записывает в RenameFunc значение InArgs._OnRenameFunc
19 Записывает в IsDefaultSession значение InArgs._IsDefaultSession
20 Записывает в HighlightText значение InArgs._HighlightText
21 Записывает в IsSelected значение InArgs._IsSelected
23 Вызывает check(DoubleClickFunc)
24 Вызывает check(RenameFunc)
25 Вызывает check(IsDefaultSession)
28 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionTreeItem>>::Construct(FSuperRowType::FArguments().Padding(InArgs._Padding), InOwnerTableView)
31 Вызывает InItem->OnBeginEditSessionNameRequest.AddSP(this, &SSessionRow::OnBeginEditingSessionName)
```

<a id="sym-149939"></a>

## SSessionRow::GetFontColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 35 · function

```
FSlateColor SSessionRow::GetFontColor(bool bIsActiveSession,bool bIsDefault)
```

AST · строки 35–43

```
37 Если (bIsActiveSession)
39   Возвращает bIsDefault ? FSlateColor(FLinearColor::White) : FSlateColor(FLinearColor::White * 0.8f)
42 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-149940"></a>

## SSessionRow::GetFontInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 46 · function

```
FSlateFontInfo SSessionRow::GetFontInfo(bool bIsActiveSession,bool bIsDefault)
```

AST · строки 46–53

```
48 Если (bIsActiveSession)
50   Возвращает FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))
52 Возвращает FCoreStyle::GetDefaultFontStyle("Italic", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))
```

<a id="sym-149941"></a>

## SSessionRow::GenerateSessionColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 55 · function

```
TSharedRef<SWidget> SSessionRow::GenerateSessionColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 55–70

```
57 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SAssignNew(SessionNameText, SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::AsCultureInvariant(Item.Pin()->SessionName); }) .HighlightText(HighlightText) .OnTextCommitted(this, &SSessionRow::OnSessionNameCommitted) .IsReadOnly(false) .IsSelected(FIsSelected::CreateLambda([this]() { return IsSelected.Get(); })) .OnVerifyTextChanged(this, &SSessionRow::OnValidatingSessionName) .Font(FontInfo) .ColorAndOpacity(FontColor) ]
```

<a id="sym-149942"></a>

## SSessionRow::GenerateSessionColumn::__anonc5c6480d0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 61 · function

```
SSessionRow::GenerateSessionColumn::__anonc5c6480d0102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает FText::AsCultureInvariant(Item.Pin()->SessionName)
```

<a id="sym-149943"></a>

## SSessionRow::GenerateSessionColumn::__anonc5c6480d0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 65 · function

```
SSessionRow::GenerateSessionColumn::__anonc5c6480d0202()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает IsSelected.Get()
```

<a id="sym-149944"></a>

## SSessionRow::GenerateServerColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 72 · function

```
TSharedRef<SWidget> SSessionRow::GenerateServerColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 72–97

```
74 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
75 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsCultureInvariant(ItemPin->ServerName)) .HighlightText(HighlightText) .Font(FontInfo) .ColorAndOpacity(FontColor) ] +SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ ConcertBrowserUtils::MakeServerVersionIgnoredWidget(ItemPin->ServerFlags) ]
```

<a id="sym-149945"></a>

## SSessionRow::GenerateServerDefaultColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 99 · function

```
TSharedRef<SWidget> SSessionRow::GenerateServerDefaultColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 99–134

```
101 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
102 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(INVTEXT("{0} * "), FText::AsCultureInvariant(ItemPin->ServerName))) .HighlightText(HighlightText) .Font(FontInfo) .ColorAndOpacity(FontColor) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DefaultServerSession", "(Default Session/Server)")) .HighlightText(HighlightText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FConcertFrontendStyle::Get()->GetFloat("Concert.SessionBrowser.FontSize"))) .ColorAndOpacity(FontColor) ] +SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ ConcertBrowserUtils::MakeServerVersionIgnoredWidget(ItemPin->ServerFlags) ]
```

<a id="sym-149946"></a>

## SSessionRow::GenerateProjectColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 136 · function

```
TSharedRef<SWidget> SSessionRow::GenerateProjectColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 136–148

```
138 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::AsCultureInvariant(Item.Pin()->ProjectName); }) .HighlightText(HighlightText) .IsReadOnly(true) .Font(FontInfo) .ColorAndOpacity(FontColor) ]
```

<a id="sym-149947"></a>

## SSessionRow::GenerateProjectColumn::__anonc5c6480d0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 142 · function

```
SSessionRow::GenerateProjectColumn::__anonc5c6480d0302()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Возвращает FText::AsCultureInvariant(Item.Pin()->ProjectName)
```

<a id="sym-149948"></a>

## SSessionRow::GenerateVersionColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 150 · function

```
TSharedRef<SWidget> SSessionRow::GenerateVersionColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 150–162

```
152 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::AsCultureInvariant(Item.Pin()->ProjectVersion); }) .HighlightText(HighlightText) .IsReadOnly(true) .Font(FontInfo) .ColorAndOpacity(FontColor) ]
```

<a id="sym-149949"></a>

## SSessionRow::GenerateVersionColumn::__anonc5c6480d0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 156 · function

```
SSessionRow::GenerateVersionColumn::__anonc5c6480d0402()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Возвращает FText::AsCultureInvariant(Item.Pin()->ProjectVersion)
```

<a id="sym-149950"></a>

## SSessionRow::GenerateLastModifiedColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 164 · function

```
TSharedRef<SWidget> SSessionRow::GenerateLastModifiedColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

AST · строки 164–174

```
166 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this](){ return ConcertFrontendUtils::FormatTime(Item.Pin()->LastModified, GetMutableDefault<UConcertSessionBrowserSettings>()->LastModifiedTimeFormat); }) .Font(FontInfo) .ColorAndOpacity(FontColor) ]
```

<a id="sym-149951"></a>

## SSessionRow::GenerateLastModifiedColumn::__anonc5c6480d0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 170 · function

```
SSessionRow::GenerateLastModifiedColumn::__anonc5c6480d0502()
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Возвращает ConcertFrontendUtils::FormatTime(Item.Pin()->LastModified, GetMutableDefault<UConcertSessionBrowserSettings>()->LastModifiedTimeFormat)
```

<a id="sym-149952"></a>

## SSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 176 · function

```
TSharedRef<SWidget> SSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 176–234

```
178 Объявляет — TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin();
179 Объявляет — const bool bIsActiveSession = ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession;
180 Объявляет — const bool bIsDefaultConfig = IsDefaultSession(ItemPin);
181 Объявляет — FSlateFontInfo FontInfo = GetFontInfo(bIsActiveSession, bIsDefaultConfig);
182 Объявляет — FSlateColor FontColor = GetFontColor(bIsActiveSession, bIsDefaultConfig);
184 Если (ColumnName == ConcertBrowserUtils::SessionColName)
186   Объявляет — const FSlateBrush* Glyph = ItemPin->Type == FConcertSessionTreeItem::EType::ActiveSession ? FConcertFrontendStyle::Get()->GetBrush("Concert.ActiveSession.Icon") : FConcertFrontendStyle::Get()->GetBrush("Concert.ArchivedSession.Icon");
189   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(Glyph) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ GenerateSessionColumn(FontInfo, FontColor) ]
213 Если (ColumnName == ConcertBrowserUtils::ServerColName)
215   Если (bIsDefaultConfig)
217     Возвращает GenerateServerDefaultColumn(FontInfo, FontColor)
219   Возвращает GenerateServerColumn(FontInfo, FontColor)
222 Если (ColumnName == ConcertBrowserUtils::ProjectColName)
224   Возвращает GenerateProjectColumn(FontInfo, FontColor)
227 Если (ColumnName == ConcertBrowserUtils::VersionColName)
229   Возвращает GenerateVersionColumn(FontInfo, FontColor)
232 Вызывает check(ColumnName == ConcertBrowserUtils::LastModifiedColName)
233 Возвращает GenerateLastModifiedColumn(FontInfo, FontColor)
```

<a id="sym-149953"></a>

## SSessionRow::OnMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 236 · function

```
FReply SSessionRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 236–243

```
238 Если (TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin())
240   Вызывает DoubleClickFunc(ItemPin)
242 Возвращает FReply::Handled()
```

<a id="sym-149954"></a>

## SSessionRow::OnValidatingSessionName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 245 · function

```
bool SSessionRow::OnValidatingSessionName(const FText & NewSessionName,FText & OutError)
```

AST · строки 245–249

```
247 Записывает в OutError значение ConcertSettingsUtils::ValidateSessionName(NewSessionName.ToString())
248 Возвращает OutError.IsEmpty()
```

<a id="sym-149955"></a>

## SSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.cpp, строка 251 · function

```
void SSessionRow::OnSessionNameCommitted(const FText & NewSessionName,ETextCommit::Type CommitType)
```

AST · строки 251–269

```
253 Если (TSharedPtr<FConcertSessionTreeItem> ItemPin = Item.Pin())
255   Объявляет — FString NewName = NewSessionName.ToString();
256   Если (NewName != ItemPin->SessionName)
258     Если (ConcertSettingsUtils::ValidateSessionName(NewName).IsEmpty())
260       Вызывает RenameFunc(ItemPin, NewName)
262     Иначе
265       Вызывает FSlateApplication::Get().SetKeyboardFocus(SessionNameText)
```

<a id="sym-149956"></a>

## SSessionRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 23 · function

```
SSessionRow::SLATE_BEGIN_ARGS(SSessionRow)
```

AST · строки 23–28

```
24 Инициализирует — : _OnDoubleClickFunc() , _OnRenameFunc() , _HighlightText() , _IsSelected(false)
28 Пустое тело функции.
```

<a id="sym-149957"></a>

## SSessionRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 30 · prototype

```
SSessionRow::SLATE_ARGUMENT(FDoubleClickFunc,OnDoubleClickFunc)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-149958"></a>

## SSessionRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 42 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149952)

<a id="sym-149959"></a>

## SSessionRow::OnMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 43 · prototype

```
FReply SSessionRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149953)

<a id="sym-149960"></a>

## SSessionRow::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 45 · prototype

```
void SSessionRow::OnSessionNameCommitted(const FText & NewSessionName,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149955)

<a id="sym-149961"></a>

## SSessionRow::GetFontInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 48 · prototype

```
FSlateFontInfo SSessionRow::GetFontInfo(bool bIsActiveSession,bool bIsDefault)
```

[Разбор связанной реализации](symbols-0150.md#sym-149940)

<a id="sym-149962"></a>

## SSessionRow::GetFontColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 49 · prototype

```
FSlateColor SSessionRow::GetFontColor(bool bIsActiveSession,bool bIsDefault)
```

[Разбор связанной реализации](symbols-0150.md#sym-149939)

<a id="sym-149963"></a>

## SSessionRow::GenerateSessionColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 51 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateSessionColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149941)

<a id="sym-149964"></a>

## SSessionRow::GenerateServerColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 52 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateServerColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149944)

<a id="sym-149965"></a>

## SSessionRow::GenerateServerDefaultColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 53 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateServerDefaultColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149945)

<a id="sym-149966"></a>

## SSessionRow::GenerateProjectColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 54 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateProjectColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149946)

<a id="sym-149967"></a>

## SSessionRow::GenerateVersionColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 55 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateVersionColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149948)

<a id="sym-149968"></a>

## SSessionRow::GenerateLastModifiedColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 56 · prototype

```
TSharedRef<SWidget> SSessionRow::GenerateLastModifiedColumn(const FSlateFontInfo & FontInfo,const FSlateColor & FontColor)
```

[Разбор связанной реализации](symbols-0150.md#sym-149950)

<a id="sym-149969"></a>

## SSessionRow::OnBeginEditingSessionName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 58 · function

```
void SSessionRow::OnBeginEditingSessionName()
```

Передаёт управление SessionNameText->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает SessionNameText->EnterEditingMode()
```

<a id="sym-149970"></a>

## SSessionRow::OnValidatingSessionName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/Browser/SSessionRow.h, строка 59 · prototype

```
bool SSessionRow::OnValidatingSessionName(const FText & NewSessionName,FText & OutError)
```

[Разбор связанной реализации](symbols-0150.md#sym-149954)

<a id="sym-149971"></a>

## FAbstractSessionHistoryController::FAbstractSessionHistoryController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/AbstractSessionHistoryController.cpp, строка 9 · function

```
FAbstractSessionHistoryController::FAbstractSessionHistoryController(SSessionHistory::FArguments Arguments)
```

AST · строки 9–11

```
10 Инициализирует — : SessionHistory(MakeSessionHistory(MoveTemp(Arguments)))
11 Пустое тело функции.
```

<a id="sym-149972"></a>

## FAbstractSessionHistoryController::ReloadActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/AbstractSessionHistoryController.cpp, строка 13 · function

```
void FAbstractSessionHistoryController::ReloadActivities()
```

AST · строки 13–25

```
15 Объявляет — constexpr int64 MaximumNumberOfActivities = SSessionHistory::MaximumNumberOfActivities;
16 Объявляет — TMap<FGuid, FConcertClientInfo> EndpointClientInfoMap;
17 Объявляет — TArray<FConcertSessionActivity> FetchedActivities;
18 Вызывает GetActivities(MaximumNumberOfActivities, EndpointClientInfoMap, FetchedActivities)
21 Вызывает GetSessionHistory()->ReloadActivities( MoveTemp(EndpointClientInfoMap), MoveTemp(FetchedActivities) )
```

<a id="sym-149973"></a>

## FAbstractSessionHistoryController::MakeSessionHistory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/AbstractSessionHistoryController.cpp, строка 27 · function

```
TSharedRef<SSessionHistory> FAbstractSessionHistoryController::MakeSessionHistory(SSessionHistory::FArguments Arguments) const
```

AST · строки 27–34

```
29 Возвращает SArgumentNew( Arguments .GetPackageEvent_Raw(this, &FAbstractSessionHistoryController::GetPackageEvent) .GetTransactionEvent_Raw(this, &FAbstractSessionHistoryController::GetTransactionEvent), SSessionHistory)
```

<a id="sym-149974"></a>

## SEditableSessionHistory::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 11 · function

```
void SEditableSessionHistory::Construct(const FArguments & InArgs)
```

AST · строки 11–64

```
13 Вызывает check(InArgs._MakeSessionHistory.IsBound() && InArgs._CanDeleteActivities.IsBound() && InArgs._CanMuteActivities.IsBound() && InArgs._CanUnmuteActivities.IsBound() )
19 Записывает в CanDeleteActivitiesFunc значение InArgs._CanDeleteActivities
20 Записывает в DeleteActivitiesFunc значение InArgs._DeleteActivities
21 Записывает в CanMuteActivitiesFunc значение InArgs._CanMuteActivities
22 Записывает в MuteActivitiesFunc значение InArgs._MuteActivities
23 Записывает в CanUnmuteActivitiesFunc значение InArgs._CanUnmuteActivities
24 Записывает в UnmuteActivitiesFunc значение InArgs._UnmuteActivities
26 Записывает в SessionHistory значение InArgs._MakeSessionHistory.Execute( SSessionHistory::FArguments() .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SEditableSessionHistory::OnContextMenuOpening) .SearchButtonArea() [ SNew(SHorizontalBox) // Mute +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNegativeActionButton) .ActionButtonStyle(EActionButtonStyle::Warning) // Yellow .OnClicked(this, &SEditableSessionHistory::OnClickMuteActivitesButton) .ToolTipText(this, &SEditableSessionHistory::GetMuteActivitiesToolTip) .IsEnabled(this, &SEditableSessionHistory::IsMuteButtonEnabled) .Icon(FConcertFrontendStyle::Get()->GetBrush("Concert.MuteActivities")) ] // Unmute +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNegativeActionButton) .ActionButtonStyle(EActionButtonStyle::Warning) // Yellow .OnClicked(this, &SEditableSessionHistory::OnClickUnmuteActivitesButton) .ToolTipText(this, &SEditableSessionHistory::GetUnmuteActivitiesToolTip) .IsEnabled(this, &SEditableSessionHistory::IsUnmuteButtonEnabled) .Icon(FConcertFrontendStyle::Get()->GetBrush("Concert.UnmuteActivities")) ] ] )
60 Операция — ChildSlot [ SessionHistory.ToSharedRef() ]
```

<a id="sym-149975"></a>

## SEditableSessionHistory::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 66 · function

```
FReply SEditableSessionHistory::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 66–79

```
68 Если (InKeyEvent.GetKey() == EKeys::Delete)
70   Объявляет — const TSet<TSharedRef<FConcertSessionActivity>> SelectedActivities = SessionHistory->GetSelectedActivities();
71   Если (CanDeleteActivitiesFunc.Execute(SelectedActivities).CanPerformAction())
73     Вызывает DeleteActivitiesFunc.Execute(SelectedActivities)
75   Возвращает FReply::Handled()
78 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-149976"></a>

## SEditableSessionHistory::OnContextMenuOpening

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 81 · function

```
TSharedPtr<SWidget> SEditableSessionHistory::OnContextMenuOpening()
```

AST · строки 81–129

```
83 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
85 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MuteMenuLabel", "Mute"), FText::GetEmpty(), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.MuteActivities"), FUIAction( FExecuteAction::CreateLambda([this](){ OnClickMuteActivitesButton(); }), FCanExecuteAction::CreateLambda([this] { return IsMuteButtonEnabled(); }) ), NAME_None, EUserInterfaceActionType::Button )
96 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnmuteMenuLabel", "Unmute"), FText::GetEmpty(), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.UnmuteActivities"), FUIAction( FExecuteAction::CreateLambda([this](){ OnClickUnmuteActivitesButton(); }), FCanExecuteAction::CreateLambda([this] { return IsUnmuteButtonEnabled(); }) ), NAME_None, EUserInterfaceActionType::Button )
107 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EditMenuLabel", "Edit"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddMenuEntry( LOCTEXT("DeleteMenuLabel", "Delete"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([this](){ OnClickDeleteActivitiesButton(); }), FCanExecuteAction::CreateLambda([this] { return IsDeleteButtonEnabled(); }) ), NAME_None, EUserInterfaceActionType::Button ); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit") )
128 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-149977"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 90 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0102()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Вызывает OnClickMuteActivitesButton()
```

<a id="sym-149978"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 91 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0202
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Возвращает IsMuteButtonEnabled()
```

<a id="sym-149979"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 101 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0302()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Вызывает OnClickUnmuteActivitesButton()
```

<a id="sym-149980"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 102 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0402
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает IsUnmuteButtonEnabled()
```

<a id="sym-149981"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 111 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 111–123

```
110 Захват лямбды — [this]
112 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("DeleteMenuLabel", "Delete"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([this](){ OnClickDeleteActivitiesButton(); }), FCanExecuteAction::CreateLambda([this] { return IsDeleteButtonEnabled(); }) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-149982"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502::__anone8d0496f0602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 117 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502::__anone8d0496f0602()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Вызывает OnClickDeleteActivitiesButton()
```

<a id="sym-149983"></a>

## SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502::__anone8d0496f0702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 118 · function

```
SEditableSessionHistory::OnContextMenuOpening::__anone8d0496f0502::__anone8d0496f0702
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Возвращает IsDeleteButtonEnabled()
```

<a id="sym-149984"></a>

## SEditableSessionHistory::OnClickDeleteActivitiesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 131 · function

```
FReply SEditableSessionHistory::OnClickDeleteActivitiesButton() const
```

AST · строки 131–138

```
133 Если (DeleteActivitiesFunc.IsBound() && CanDeleteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities()).CanPerformAction())
135   Вызывает DeleteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities())
137 Возвращает FReply::Handled()
```

<a id="sym-149985"></a>

## SEditableSessionHistory::GetDeleteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 140 · function

```
FText SEditableSessionHistory::GetDeleteActivitiesToolTip() const
```

AST · строки 140–148

```
142 Возвращает GenerateTooltip( CanDeleteActivitiesFunc, LOCTEXT("Delete.SelectActivityToolTip", "Select some activities to delete from below (multi-select using CTRL + Click)."), LOCTEXT("Delete.SelectedActivitiesToolTip", "Delete selection from history (IDs: {0})"), LOCTEXT("Delete.CannotSelectedActivitiesToolTip", "Cannot delete:\n{0}") )
```

<a id="sym-149986"></a>

## SEditableSessionHistory::IsDeleteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 150 · function

```
bool SEditableSessionHistory::IsDeleteButtonEnabled() const
```

AST · строки 150–154

```
152 Объявляет — const TSet<TSharedRef<FConcertSessionActivity>> SelectedActivities = SessionHistory->GetSelectedActivities();
153 Возвращает SelectedActivities.Num() > 0 && CanDeleteActivitiesFunc.Execute(SelectedActivities).CanPerformAction()
```

<a id="sym-149987"></a>

## SEditableSessionHistory::OnClickMuteActivitesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 156 · function

```
FReply SEditableSessionHistory::OnClickMuteActivitesButton() const
```

AST · строки 156–163

```
158 Если (MuteActivitiesFunc.IsBound() && CanMuteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities()).CanPerformAction())
160   Вызывает MuteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities())
162 Возвращает FReply::Handled()
```

<a id="sym-149988"></a>

## SEditableSessionHistory::GetMuteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 165 · function

```
FText SEditableSessionHistory::GetMuteActivitiesToolTip() const
```

AST · строки 165–173

```
167 Возвращает GenerateTooltip( CanMuteActivitiesFunc, LOCTEXT("Mute.SelectActivityToolTip", "Select some activities to mute (multi-select using CTRL + Click)."), LOCTEXT("Mute.SelectedActivitiesToolTip", "Mute selection ({0})"), LOCTEXT("Mute.CannotSelectedActivitiesToolTip", "Cannot mute:\n{0}") )
```

<a id="sym-149989"></a>

## SEditableSessionHistory::IsMuteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 175 · function

```
bool SEditableSessionHistory::IsMuteButtonEnabled() const
```

AST · строки 175–179

```
177 Объявляет — const TSet<TSharedRef<FConcertSessionActivity>> SelectedActivities = SessionHistory->GetSelectedActivities();
178 Возвращает SelectedActivities.Num() > 0 && CanMuteActivitiesFunc.Execute(SelectedActivities).CanPerformAction()
```

<a id="sym-149990"></a>

## SEditableSessionHistory::OnClickUnmuteActivitesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 181 · function

```
FReply SEditableSessionHistory::OnClickUnmuteActivitesButton() const
```

AST · строки 181–188

```
183 Если (UnmuteActivitiesFunc.IsBound() && CanUnmuteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities()).CanPerformAction())
185   Вызывает UnmuteActivitiesFunc.Execute(SessionHistory->GetSelectedActivities())
187 Возвращает FReply::Handled()
```

<a id="sym-149991"></a>

## SEditableSessionHistory::GetUnmuteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 190 · function

```
FText SEditableSessionHistory::GetUnmuteActivitiesToolTip() const
```

AST · строки 190–198

```
192 Возвращает GenerateTooltip( CanUnmuteActivitiesFunc, LOCTEXT("Unmute.SelectActivityToolTip", "Select some activities to unmute (multi-select using CTRL + Click)."), LOCTEXT("Unmute.SelectedActivitiesToolTip", "Unmute selection ({0})"), LOCTEXT("Unmute.CannotSelectedActivitiesToolTip", "Cannot unmute:\n{0}") )
```

<a id="sym-149992"></a>

## SEditableSessionHistory::IsUnmuteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 200 · function

```
bool SEditableSessionHistory::IsUnmuteButtonEnabled() const
```

AST · строки 200–204

```
202 Объявляет — const TSet<TSharedRef<FConcertSessionActivity>> SelectedActivities = SessionHistory->GetSelectedActivities();
203 Возвращает SelectedActivities.Num() > 0 && CanUnmuteActivitiesFunc.Execute(SelectedActivities).CanPerformAction()
```

<a id="sym-149993"></a>

## SEditableSessionHistory::GenerateTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 206 · function

```
FText SEditableSessionHistory::GenerateTooltip(const FCanPerformActionOnActivities & CanPerformAction,FText SelectActivityToolTip,FText PerformActionToolTipFmt,FText CannotPerformActionToolTipFmt) const
```

AST · строки 206–229

```
208 Объявляет — TSet<TSharedRef<FConcertSessionActivity>> SelectedActivities = SessionHistory->GetSelectedActivities();
209 Если (SelectedActivities.Num() == 0)
211   Возвращает SelectActivityToolTip
214 Объявляет — const FCanPerformActionResult CanDeleteActivities = CanPerformAction.Execute(SelectedActivities);
215 Если (CanDeleteActivities.CanPerformAction())
217   Вызывает SelectedActivities.Sort([](const TSharedRef<FConcertSessionActivity>& First, const TSharedRef<FConcertSessionActivity>& Second) { return First->Activity.ActivityId <= Second->Activity.ActivityId; })
219   Объявляет — TArray<FString> Items;
220   Вызывает Algo::Transform(SelectedActivities, Items, [](const TSharedRef<FConcertSessionActivity>& Activity) { return FString::FromInt(Activity->Activity.ActivityId); })
224   Объявляет — const FString AllItems = FString::Join(Items, TEXT(", "));
226   Возвращает FText::Format(PerformActionToolTipFmt, FText::FromString(AllItems))
228 Возвращает FText::Format(CannotPerformActionToolTipFmt, CanDeleteActivities.DeletionReason.GetValue())
```

<a id="sym-149994"></a>

## SEditableSessionHistory::GenerateTooltip::__anone8d0496f0802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 217 · function

```
SEditableSessionHistory::GenerateTooltip::__anone8d0496f0802(const TSharedRef<FConcertSessionActivity>& First, const TSharedRef<FConcertSessionActivity>& Second)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает First->Activity.ActivityId <= Second->Activity.ActivityId
```

<a id="sym-149995"></a>

## SEditableSessionHistory::GenerateTooltip::__anone8d0496f0902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SEditableSessionHistory.cpp, строка 221 · function

```
SEditableSessionHistory::GenerateTooltip::__anone8d0496f0902(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает FString::FromInt(Activity->Activity.ActivityId)
```

<a id="sym-149996"></a>

## ConcertSessionHistoryUI::PackageNamePassesFilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 17 · function

```
bool ConcertSessionHistoryUI::PackageNamePassesFilter(const FName & PackageNameFilter,const TStructOnScope<FConcertSyncActivitySummary> & InActivitySummary)
```

AST · строки 17–40

```
19 Если (PackageNameFilter.IsNone())
21   Возвращает true
24 Если (const FConcertSyncLockActivitySummary* Summary = InActivitySummary.Cast<FConcertSyncLockActivitySummary>())
26   Возвращает Summary->PrimaryPackageName == PackageNameFilter
29 Если (const FConcertSyncTransactionActivitySummary* Summary = InActivitySummary.Cast<FConcertSyncTransactionActivitySummary>())
31   Возвращает Summary->PrimaryPackageName == PackageNameFilter
34 Если (const FConcertSyncPackageActivitySummary* Summary = InActivitySummary.Cast<FConcertSyncPackageActivitySummary>())
36   Возвращает Summary->PackageName == PackageNameFilter
39 Возвращает false
```

<a id="sym-149997"></a>

## SSessionHistory::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 43 · function

```
void SSessionHistory::Construct(const FArguments & InArgs)
```

AST · строки 43–154

```
45 Объявляет — using namespace UE::ConcertSharedSlate;
47 Записывает в AllowActivityFunc значение FAllowActivity::CreateLambda([this, PackageNameFilter = InArgs._PackageFilter, FilterFunc = InArgs._AllowActivity](const FConcertSyncActivity& Activity, const TStructOnScope<FConcertSyncActivitySummary>& Summary) { return ConcertSessionHistoryUI::PackageNamePassesFilter(PackageNameFilter, Summary) && (!FilterFunc.IsBound() || FilterFunc.Execute(Activity, Summary)); })
53 Вызывает ActivityMap.Reserve(MaximumNumberOfActivities)
54 Записывает в ActivityListViewOptions значение InArgs._ViewOptions.Get() ? InArgs._ViewOptions.Get() : MakeShared<FConcertSessionActivitiesOptions>()
56 Вызывает SAssignNew(ActivityListView, SConcertSessionActivities) .OnGetPackageEvent(InArgs._GetPackageEvent) .OnGetTransactionEvent(InArgs._GetTransactionEvent) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnMakeColumnOverlayWidget(InArgs._OnMakeColumnOverlayWidget) .OnMapActivityToClient(this, &SSessionHistory::GetClientInfo) .HighlightText(this, &SSessionHistory::HighlightSearchedText) .TimeFormat(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetTimeFormat) .Columns(InArgs._Columns) .ConnectionActivitiesVisibility(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetConnectionActivitiesVisibility) .LockActivitiesVisibility(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetLockActivitiesVisibility) .PackageActivitiesVisibility(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetPackageActivitiesVisibility) .TransactionActivitiesVisibility(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetTransactionActivitiesVisibility) .ReplicationActivitiesVisibility(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetReplicationActivitiesVisibility) .DetailsAreaVisibility(InArgs._DetailsAreaVisibility) .IsAutoScrollEnabled(true) .ColumnVisibilitySnapshot(InArgs._ColumnVisibilitySnapshot) .SaveColumnVisibilitySnapshot(InArgs._SaveColumnVisibilitySnapshot) .SelectionMode(InArgs._SelectionMode) .UndoHistoryReflectionProvider(InArgs._UndoHistoryReflectionProvider) .DarkenMutedActivities(InArgs._DarkenMutedActivities)
79 Объявляет — TSharedPtr<SVerticalBox> ButtonExtension;
80 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ButtonExtension, SVerticalBox) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 0, 2, 4) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search...")) .OnTextChanged(this, &SSessionHistory::OnSearchTextChanged) .OnTextCommitted(this, &SSessionHistory::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .AutoWidth() [ ActivityListViewOptions->MakeViewOptionsComboButton() ] ] +SVerticalBox::Slot() [ ActivityListView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .Padding(4, 3) [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() .Padding(4, 0, 4, 3) [ ActivityListViewOptions->MakeStatusBar( TAttribute<int32>(ActivityListView.Get(), &SConcertSessionActivities::GetTotalActivityNum), TAttribute<int32>(ActivityListView.Get(), &SConcertSessionActivities::GetDisplayedActivityNum) ) ] ]
136 Объявляет — const bool bHasExtensions = InArgs._SearchButtonArea.Widget != SNullWidget::NullWidget;
137 Если (bHasExtensions)
139   Операция — ButtonExtension->AddSlot() .AutoHeight() [ InArgs._SearchButtonArea.Widget ]
145   Операция — ButtonExtension->AddSlot() .AutoHeight() .Padding(0, 3) [ SNew(SSeparator) .Thickness(FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorThickness) .SeparatorImage(&FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorBrush) ]
```

<a id="sym-149998"></a>

## SSessionHistory::Construct::__anon656fc0750102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 48 · function

```
SSessionHistory::Construct::__anon656fc0750102(const FConcertSyncActivity& Activity, const TStructOnScope<FConcertSyncActivitySummary>& Summary)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [this, PackageNameFilter = InArgs._PackageFilter, FilterFunc = InArgs._AllowActivity]
49 Возвращает ConcertSessionHistoryUI::PackageNamePassesFilter(PackageNameFilter, Summary) && (!FilterFunc.IsBound() || FilterFunc.Execute(Activity, Summary))
```

<a id="sym-149999"></a>

## SSessionHistory::ReloadActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 156 · function

```
void SSessionHistory::ReloadActivities(TMap<FGuid,FConcertClientInfo> InEndpointClientInfoMap,TArray<FConcertSessionActivity> InFetchedActivities)
```

AST · строки 156–171

```
158 Записывает в EndpointClientInfoMap значение MoveTemp(InEndpointClientInfoMap)
159 Вызывает ActivityMap.Reset()
160 Вызывает ActivityListView->ResetActivityList()
162 Перебор — for (FConcertSessionActivity& FetchedActivity : InFetchedActivities)
164   Если (AllowActivityFunc.Execute(FetchedActivity.Activity, FetchedActivity.ActivitySummary))
166     Объявляет — TSharedRef<FConcertSessionActivity> NewActivity = MakeShared<FConcertSessionActivity>(MoveTemp(FetchedActivity));
167     Вызывает ActivityMap.Add(NewActivity->Activity.ActivityId, NewActivity)
168     Вызывает ActivityListView->Append(NewActivity)
```

<a id="sym-150000"></a>

## SSessionHistory::HandleActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 173 · function

```
void SSessionHistory::HandleActivityAddedOrUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope & InActivitySummary)
```

AST · строки 173–198

```
175 Объявляет — TStructOnScope<FConcertSyncActivitySummary> ActivitySummary;
176 Вызывает ActivitySummary.InitializeFromChecked(InActivitySummary)
178 Если (AllowActivityFunc.Execute(InActivity, ActivitySummary))
180   Вызывает EndpointClientInfoMap.Add(InActivity.EndpointId, InClientInfo)
182   Если (TSharedPtr<FConcertSessionActivity> ExistingActivity = ActivityMap.FindRef(InActivity.ActivityId))
184     Записывает в ExistingActivity->Activity значение InActivity
185     Записывает в ExistingActivity->ActivitySummary значение MoveTemp(ActivitySummary)
186     Вызывает ActivityListView->RequestRefresh()
188   Иначе
190     Объявляет — TSharedRef<FConcertSessionActivity> NewActivity = MakeShared<FConcertSessionActivity>();
191     Записывает в NewActivity->Activity значение InActivity
192     Записывает в NewActivity->ActivitySummary значение MoveTemp(ActivitySummary)
194     Вызывает ActivityMap.Add(NewActivity->Activity.ActivityId, NewActivity)
195     Вызывает ActivityListView->Append(NewActivity)
```

