# Записи 138001–139000

[По модулям](README.md) · [Предыдущий том](symbols-0138.md) · [Следующий том](symbols-0140.md)

<a id="sym-138001"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 144 · function

```
TArray<UObject * > UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetObjects(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 144–154

```
146 Объявляет — TArray<UObject*> Result;
148 Если (InPropertyHandle)
150   Вызывает InPropertyHandle->GetOuterObjects(Result)
153 Возвращает Result
```

<a id="sym-138002"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::IsObjectHierarchyReplicated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 156 · function

```
bool UE::MultiUserClient::Replication::DetailRowExtensionHandler::IsObjectHierarchyReplicated(const TWeakPtr<FMultiUserReplicationManager> & InWeakReplicationManager,TConstArrayView<UObject * > InObjects)
```

AST · строки 156–176

```
159 Объявляет — const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = InWeakReplicationManager.Pin();
160 Объявляет — const FOnlineClientManager* OnlineClientManager = ReplicationManager ? ReplicationManager->GetOnlineClientManager() : nullptr;
161 Если (!OnlineClientManager // Unset when not in any replicated session. || InObjects.IsEmpty())
164   Возвращает false
167 Возвращает Algo::AnyOf(InObjects, [OnlineClientManager](UObject* Object) { if (!Object) { return false; } AActor* OwningActor = Object->IsA<AActor>() ? Cast<AActor>(Object) : Object->GetTypedOuter<AActor>(); return OwningActor && OnlineClientManager->GetAuthorityCache().IsObjectOrChildReferenced(OwningActor); })
```

<a id="sym-138003"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::IsObjectHierarchyReplicated::__anon8c06313b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 168 · function

```
UE::MultiUserClient::Replication::DetailRowExtensionHandler::IsObjectHierarchyReplicated::__anon8c06313b0102(UObject* Object)
```

Лямбда AST · строки 168–175

```
167 Захват лямбды — [OnlineClientManager]
169 Если (!Object)
171   Возвращает false
173 Объявляет — AActor* OwningActor = Object->IsA<AActor>() ? Cast<AActor>(Object) : Object->GetTypedOuter<AActor>();
174 Возвращает OwningActor && OnlineClientManager->GetAuthorityCache().IsObjectOrChildReferenced(OwningActor)
```

<a id="sym-138004"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::FDetailRowExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 181 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::FDetailRowExtensionHandler(const TSharedRef<IConcertSyncClient> & InClient,const TSharedRef<FMultiUserReplicationManager> & InReplicationManager,FGetConcertBrowserWidget InGetOrInvokeBrowserTabDelegate)
```

AST · строки 181–200

```
186 Инициализирует — : WeakClient(InClient) , WeakReplicationManager(InReplicationManager) , GetOrInvokeBrowserTabDelegate(MoveTemp(InGetOrInvokeBrowserTabDelegate)) , OnReplicationConnectionChangedHandle( // Without this, the right column will be too small to host all icons (Reset to Default, MU, Sequencer, etc.) - so make it wider if needed. InReplicationManager->OnReplicationConnectionStateChanged().AddStatic(&DetailRowExtensionHandler::OnConnectionStateChanged) )
194 Вызывает check(GetOrInvokeBrowserTabDelegate.IsBound())
196 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
197 Вызывает EditModule.GetGlobalRowExtensionDelegate().AddRaw( this, &FDetailRowExtensionHandler::RegisterExtensionHandler )
```

<a id="sym-138005"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::~FDetailRowExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 202 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::~FDetailRowExtensionHandler()
```

AST · строки 202–213

```
204 Если (FPropertyEditorModule* EditModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
206   Вызывает EditModule->GetGlobalRowExtensionDelegate().RemoveAll(this)
209 Если (const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin())
211   Вызывает ReplicationManager->OnReplicationConnectionStateChanged().Remove(OnReplicationConnectionChangedHandle)
```

<a id="sym-138006"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::RegisterExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 215 · function

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::RegisterExtensionHandler(const FOnGenerateGlobalRowExtensionArgs & Args,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 215–246

```
220 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = Args.PropertyHandle;
221 Если (!PropertyHandle.IsValid())
223   Завершает вызов без значения
228 Объявляет — const bool bIsReplicated = DetailRowExtensionHandler::IsObjectHierarchyReplicated( WeakReplicationManager, DetailRowExtensionHandler::GetObjects(Args.PropertyHandle) );
231 Если (!bIsReplicated)
233   Завершает вызов без значения
236 Объявляет — FPropertyRowExtensionButton& CreateKey = OutExtensionButtons.AddDefaulted_GetRef();
237 Записывает в CreateKey.Icon значение FSlateIcon(FMultiUserReplicationStyle::GetStyleSetName(), TEXT("MultiUser.Icons.AddProperty.Small"))
238 Записывает в CreateKey.Label значение LOCTEXT("AddProperty.Label", "Replicate property")
239 Записывает в CreateKey.ToolTip значение TAttribute<FText>::CreateRaw(this, &FDetailRowExtensionHandler::GetToolTipText, PropertyHandle)
240 Записывает в CreateKey.UIAction значение FUIAction( FExecuteAction::CreateRaw(this, &FDetailRowExtensionHandler::OnAssignPropertyClicked, PropertyHandle), FCanExecuteAction::CreateRaw(this, &FDetailRowExtensionHandler::CanExecuteAssignPropertyClick, PropertyHandle), FGetActionCheckState(), FIsActionButtonVisible::CreateRaw(this, &FDetailRowExtensionHandler::IsAssignPropertyButtonVisible, PropertyHandle) )
```

<a id="sym-138007"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 248 · function

```
FText UE::MultiUserClient::Replication::FDetailRowExtensionHandler::GetToolTipText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 248–254

```
250 Объявляет — FText Reason;
251 Возвращает CanAssignPropertyWithReason(PropertyHandle, &Reason) ? LOCTEXT("AddProperty.Label.Tooltip", "Assign the property to yourself for replication in Multi-User.") : Reason
```

<a id="sym-138008"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 256 · function

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 256–295

```
258 Объявляет — using namespace DetailRowExtensionHandler;
259 Объявляет — const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin();
261 Если (!ensure(ReplicationManager) || !CanExecuteAssignPropertyClick(PropertyHandle))
263   Завершает вызов без значения
266 Объявляет — const FPathInfo PathInfo = GetPropertyPath(PropertyHandle);
267 Объявляет — const TOptional<FConcertPropertyChain> PropertyChain = PathInfo.IsValid() ? FConcertPropertyChain::CreateFromPath(*PathInfo.LeafClass, PathInfo.Path) : TOptional<FConcertPropertyChain>{};
271 Объявляет — TArray<UObject*> OuterObjects;
272 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
274 Вызывает OuterObjects.SetNum( Algo::RemoveIf(OuterObjects, [this, &PathInfo](const UObject* Object){ return !IsPropertyNotYetAssigned(*Object, PathInfo.Path);}) )
278 Если (PropertyChain && !OuterObjects.IsEmpty() && ensure(ReplicationManager->GetConnectionState() == EMultiUserReplicationConnectionState::Connected))
282   Объявляет — TArray<TSoftObjectPtr<>> ObjectsToAssignTo;
283   Вызывает Algo::Transform(OuterObjects, ObjectsToAssignTo, [](UObject* Object){ return Object; })
285   Вызывает MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo( *ReplicationManager->GetUnifiedClientView(), ReplicationManager->GetOnlineClientManager()->GetLocalClient().GetEndpointId(), ObjectsToAssignTo, *PropertyChain )
293   Вызывает SelectObjectsInReplicationUI(OuterObjects)
```

<a id="sym-138009"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked::__anon8c06313b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 275 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked::__anon8c06313b0202(const UObject* Object)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this, &PathInfo]
275 Возвращает !IsPropertyNotYetAssigned(*Object, PathInfo.Path)
```

<a id="sym-138010"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked::__anon8c06313b0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 283 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked::__anon8c06313b0302(UObject* Object)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — []
283 Возвращает Object
```

<a id="sym-138011"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsAssignPropertyButtonVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 297 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsAssignPropertyButtonVisible(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 297–302

```
299 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
300 Объявляет — const bool bIsReplicatableProperty = Property && ConcertSyncCore::PropertyChain::IsReplicatableProperty(*Property);
301 Возвращает bIsReplicatableProperty && IsConnectedToReplication()
```

<a id="sym-138012"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsConnectedToReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 304 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsConnectedToReplication() const
```

AST · строки 304–308

```
306 Объявляет — const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin();
307 Возвращает ensure(ReplicationManager) && ReplicationManager->GetConnectionState() == EMultiUserReplicationConnectionState::Connected
```

<a id="sym-138013"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 310 · function

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI(TConstArrayView<UObject * > ObjectsToSelect) const
```

AST · строки 310–333

```
312 Объявляет — TArray<TSoftObjectPtr<>> ActorsToSelect;
313 Вызывает Algo::Transform(ObjectsToSelect, ActorsToSelect, [](UObject* Object) { // IReplicationStreamViewer::SetSelectedObjects only allows selecting top-level objects, i.e. actors. // Subobjects will be shown implicitly by the bottom panel,. return Object->IsA<AActor>() ? Object : Object->GetTypedOuter<AActor>(); })
320 Объявляет — const TSharedPtr<SConcertBrowser> Browser = GetOrInvokeBrowserTabDelegate.Execute();
321 Если (!ensure(Browser))
323   Завершает вызов без значения
326 Объявляет — const TSharedPtr<SActiveSessionRoot> SessionRoot = GetActiveSessionWidgetFromBrowser(*Browser);
327 Объявляет — const TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor> ReplicationEditor = GetReplicationStreamEditorWidgetFromBrowser(*Browser);
328 Если (SessionRoot && ReplicationEditor)
330   Вызывает SessionRoot->OpenTab(EMultiUserTab::Replication)
331   Вызывает ReplicationEditor->GetEditorBase().SetSelectedObjects(ActorsToSelect)
```

<a id="sym-138014"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI::__anon8c06313b0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 314 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI::__anon8c06313b0402(UObject* Object)
```

Лямбда AST · строки 314–318

```
313 Захват лямбды — []
317 Возвращает Object->IsA<AActor>() ? Object : Object->GetTypedOuter<AActor>()
```

<a id="sym-138015"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 336 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason(TSharedPtr<IPropertyHandle> PropertyHandle,FText * OutReason) const
```

AST · строки 336–387

```
341 Объявляет — using namespace DetailRowExtensionHandler;
343 Объявляет — const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin();
344 Если (ensure(ReplicationManager) && ReplicationManager->GetConnectionState() != EMultiUserReplicationConnectionState::Connected)
346   Вызывает SET_REASON(LOCTEXT("Reason.NotInSession", "You're not in any Multi-User session."))
347   Возвращает false
352 Объявляет — const FPathInfo PathInfo = GetPropertyPath(PropertyHandle);
353 Если (!PathInfo.IsValid())
355   Вызывает SET_REASON(LOCTEXT("Reason.InvalidProperty", "This property cannot be replicated"))
356   Возвращает false
359 Объявляет — TArray<UObject*> OuterObjects;
360 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
361 Если (OuterObjects.IsEmpty())
364   Вызывает SET_REASON(LOCTEXT("Reason.NoObjects", "That object in the details panel is outdated."))
365   Возвращает false
369 Объявляет — const bool bIsAnyUnowned = Algo::AnyOf(OuterObjects, [this, &PathInfo](const UObject* Object) { return IsPropertyNotYetAssigned(*Object, PathInfo.Path); });
373 Если (bIsAnyUnowned)
375   Возвращает true
379 Если (OuterObjects.Num() > 1)
381   Вызывает SET_REASON(LOCTEXT("OwnedByMultiple", "You're editing multiple objects and the property is being replicated on each object already."))
382   Возвращает false
386 Возвращает IsPropertyNotYetAssignedWithReason(*OuterObjects[0], PathInfo.Path, OutReason)
```

<a id="sym-138016"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason::__anon8c06313b0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 370 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason::__anon8c06313b0502(const UObject* Object)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this, &PathInfo]
371 Возвращает IsPropertyNotYetAssigned(*Object, PathInfo.Path)
```

<a id="sym-138017"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 389 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason(const UObject & AssignedToObject,const TArray<FName> & PropertyPath,FText * OutReason) const
```

AST · строки 389–427

```
395 Объявляет — const TSharedPtr<FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin();
397 Объявляет — const TOptional<FGuid> OwningClient = ensure(ReplicationManager) ? ReplicationManager->GetOnlineClientManager()->GetAuthorityCache().GetClientWithAuthorityOverProperty(&AssignedToObject, PropertyPath) : TOptional<FGuid>{};
400 Если (OwningClient && *OwningClient == ReplicationManager->GetOnlineClientManager()->GetLocalClient().GetEndpointId())
402   Вызывает SET_REASON(LOCTEXT("AlreadyOwnedLocally", "You are already replicating this property."))
403   Возвращает false
406 Если (OwningClient)
409   Объявляет — const auto GetClientName = [this, &OwningClient] { const TSharedPtr<IConcertSyncClient> Client = WeakClient.Pin(); const TSharedPtr<IConcertClientSession> Session = Client ? Client->GetConcertClient()->GetCurrentSession() : nullptr; checkf(Session, TEXT("We checked for EMultiUserReplicationConnectionState::Connected above but have no valid session")); return ClientUtils::GetClientDisplayName(*Session, *OwningClient); };
417   Вызывает SET_REASON( FText::Format( LOCTEXT("Reason.OwnedByOtherClient", "This property is already owned by client {0}. Re-assign manually in replication view."), FText::FromString(GetClientName()) ) )
423   Возвращает false
426 Возвращает true
```

<a id="sym-138018"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason::__anon8c06313b0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 410 · function

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason::__anon8c06313b0602
```

Лямбда AST · строки 410–415

```
409 Захват лямбды — [this, &OwningClient]
411 Объявляет — const TSharedPtr<IConcertSyncClient> Client = WeakClient.Pin();
412 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client ? Client->GetConcertClient()->GetCurrentSession() : nullptr;
413 Вызывает checkf(Session, TEXT("We checked for EMultiUserReplicationConnectionState::Connected above but have no valid session"))
414 Возвращает ClientUtils::GetClientDisplayName(*Session, *OwningClient)
```

<a id="sym-138019"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::FDetailRowExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 27 · prototype

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::FDetailRowExtensionHandler(const TSharedRef<IConcertSyncClient> & InClient,const TSharedRef<FMultiUserReplicationManager> & InReplicationManager,FGetConcertBrowserWidget InGetOrInvokeBrowserTabDelegate)
```

[Разбор связанной реализации](symbols-0139.md#sym-138004)

<a id="sym-138020"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::~FDetailRowExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FDetailRowExtensionHandler::~FDetailRowExtensionHandler()
```

[Разбор связанной реализации](symbols-0139.md#sym-138005)

<a id="sym-138021"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::RegisterExtensionHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 46 · prototype

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::RegisterExtensionHandler(const FOnGenerateGlobalRowExtensionArgs & Args,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

[Разбор связанной реализации](symbols-0139.md#sym-138006)

Комментарий исходника

```
Adds the assign button to valid property rows.
```

<a id="sym-138022"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 52 · prototype

```
FText UE::MultiUserClient::Replication::FDetailRowExtensionHandler::GetToolTipText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138007)

Комментарий исходника

```
@return Displays the reason why the property cannot be assigned.
```

<a id="sym-138023"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 55 · prototype

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::OnAssignPropertyClicked(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138008)

Комментарий исходника

```
Assigns the property to the local client.
```

<a id="sym-138024"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanExecuteAssignPropertyClick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 57 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanExecuteAssignPropertyClick(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Возвращает результат CanAssignProperty с аргументами PropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает CanAssignProperty(PropertyHandle)
```

<a id="sym-138025"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsAssignPropertyButtonVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 59 · prototype

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsAssignPropertyButtonVisible(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138011)

Комментарий исходника

```
@return Whether the client is in a MU session and the property can ever be replicated.
```

<a id="sym-138026"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsConnectedToReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 62 · prototype

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsConnectedToReplication() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138012)

Комментарий исходника

```
@return Whether in a MU session and completed the replication handshake.
```

<a id="sym-138027"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 65 · prototype

```
void UE::MultiUserClient::Replication::FDetailRowExtensionHandler::SelectObjectsInReplicationUI(TConstArrayView<UObject * > ObjectsToSelect) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138013)

Комментарий исходника

```
Shows the replication UI if hidden and selects Objects.
```

<a id="sym-138028"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 68 · prototype

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignPropertyWithReason(TSharedPtr<IPropertyHandle> PropertyHandle,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138015)

Комментарий исходника

```
@return Whether PropertyHandle can be assigned to its outer objects.
```

<a id="sym-138029"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 69 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::CanAssignProperty(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Возвращает результат CanAssignPropertyWithReason с аргументами PropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает CanAssignPropertyWithReason(PropertyHandle)
```

<a id="sym-138030"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 72 · prototype

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssignedWithReason(const UObject & AssignedToObject,const TArray<FName> & PropertyPath,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138017)

Комментарий исходника

```
@return Whether the property identified by PropertyPath is not yet assigned to AssigedToObject by any client.
```

<a id="sym-138031"></a>

## UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssigned

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.h, строка 73 · function

```
bool UE::MultiUserClient::Replication::FDetailRowExtensionHandler::IsPropertyNotYetAssigned(const UObject & Object,const TArray<FName> & PropertyChainPath) const
```

Возвращает результат IsPropertyNotYetAssignedWithReason с аргументами Object, PropertyChainPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает IsPropertyNotYetAssignedWithReason(Object, PropertyChainPath)
```

<a id="sym-138032"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::FFrequencyChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.cpp, строка 10 · function

```
UE::MultiUserClient::Replication::FFrequencyChangeTracker::FFrequencyChangeTracker(IClientStreamSynchronizer & InStreamSynchronizer)
```

AST · строки 10–17

```
13 Инициализирует — : StreamSynchronizer(InStreamSynchronizer)
16 Вызывает StreamSynchronizer.OnServerStreamChanged().AddRaw(this, &FFrequencyChangeTracker::RefreshChanges)
```

<a id="sym-138033"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::~FFrequencyChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.cpp, строка 19 · function

```
UE::MultiUserClient::Replication::FFrequencyChangeTracker::~FFrequencyChangeTracker()
```

AST · строки 19–22

```
21 Вызывает StreamSynchronizer.OnServerStreamChanged().RemoveAll(this)
```

<a id="sym-138034"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::AddOverride

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.cpp, строка 24 · function

```
void UE::MultiUserClient::Replication::FFrequencyChangeTracker::AddOverride(FSoftObjectPath Object,FConcertObjectReplicationSettings NewSettings)
```

AST · строки 24–28

```
27 Вызывает RecordedChanges.OverridesToAdd.Emplace(MoveTemp(Object), MoveTemp(NewSettings))
```

<a id="sym-138035"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::BuildForSubmission

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.cpp, строка 30 · function

```
FFrequencyChangelist UE::MultiUserClient::Replication::FFrequencyChangeTracker::BuildForSubmission(const FStreamChangelist & ObjectChanges)
```

AST · строки 30–55

```
33 Объявляет — FFrequencyChangelist Result = RecordedChanges;
36 Объявляет — const FGuid StreamId = StreamSynchronizer.GetStreamId();
37 Объявляет — const FConcertObjectReplicationMap& ReplicationMap = StreamSynchronizer.GetServerState();
38 Цикл — for (auto IteratorForAdds = Result.OverridesToAdd.CreateIterator(); IteratorForAdds; ++IteratorForAdds)
40   Объявляет — const TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& Pair = *IteratorForAdds;
41   Если (!ReplicationMap.HasProperties(Pair.Key) && !ObjectChanges.ObjectsToPut.Contains({ StreamId, Pair.Key }))
43     Вызывает IteratorForAdds.RemoveCurrent()
48 Объявляет — const FConcertObjectReplicationSettings& DefaultsToSet = UMultiUserReplicationSettings::Get()->FrequencyRules.DefaultObjectFrequencySettings;
49 Если (DefaultsToSet != StreamSynchronizer.GetFrequencySettings().Defaults)
51   Записывает в Result.NewDefaults значение DefaultsToSet
54 Возвращает Result
```

<a id="sym-138036"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.cpp, строка 57 · function

```
void UE::MultiUserClient::Replication::FFrequencyChangeTracker::RefreshChanges()
```

AST · строки 57–70

```
59 Объявляет — const FConcertObjectReplicationMap& ReplicationMap = StreamSynchronizer.GetServerState();
60 Цикл — for (auto IteratorForAdds = RecordedChanges.OverridesToAdd.CreateIterator(); IteratorForAdds; ++IteratorForAdds)
62   Объявляет — const TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& Pair = *IteratorForAdds;
63   Если (!ReplicationMap.HasProperties(Pair.Key))
65     Вызывает IteratorForAdds.RemoveCurrent()
```

<a id="sym-138037"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::FFrequencyChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FFrequencyChangeTracker::FFrequencyChangeTracker(IClientStreamSynchronizer & InStreamSynchronizer UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138038"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::~FFrequencyChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 26 · prototype

```
UE::MultiUserClient::Replication::FFrequencyChangeTracker::~FFrequencyChangeTracker()
```

[Разбор связанной реализации](symbols-0139.md#sym-138033)

<a id="sym-138039"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::AddOverride

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 29 · prototype

```
void UE::MultiUserClient::Replication::FFrequencyChangeTracker::AddOverride(FSoftObjectPath Object,FConcertObjectReplicationSettings NewSettings)
```

[Разбор связанной реализации](symbols-0139.md#sym-138034)

Комментарий исходника

```
Adds a frequency override for the given object.
```

<a id="sym-138040"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::BuildForSubmission

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 34 · prototype

```
FFrequencyChangelist UE::MultiUserClient::Replication::FFrequencyChangeTracker::BuildForSubmission(const FStreamChangelist & ObjectChanges)
```

[Разбор связанной реализации](symbols-0139.md#sym-138035)

Комментарий исходника

```
Compares the recorded changes to about to be submitted ObjectChanges and strips any invalid changes.
```

<a id="sym-138041"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 37 · prototype

```
void UE::MultiUserClient::Replication::FFrequencyChangeTracker::RefreshChanges()
```

[Разбор связанной реализации](symbols-0139.md#sym-138036)

Комментарий исходника

```
Compares the local changes against the server state and optionally removes changes.
```

<a id="sym-138042"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 39 · prototype

```
UE::MultiUserClient::Replication::FFrequencyChangeTracker::DECLARE_MULTICAST_DELEGATE(FOnFrequencySettingsChanged)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrequencySettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-138043"></a>

## UE::MultiUserClient::Replication::FFrequencyChangeTracker::OnFrequencySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyChangeTracker.h, строка 41 · function

```
FOnFrequencySettingsChanged & UE::MultiUserClient::Replication::FFrequencyChangeTracker::OnFrequencySettingsChanged()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnFrequencySettingsChangedDelegate
```

<a id="sym-138044"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::SetFrequencySettingForClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.cpp, строка 7 · function

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::FrequencyUtils::SetFrequencySettingForClients(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,FOnlineClientManager & InClientManager,TFunctionRef<void (FConcertObjectReplicationSettings &)> ApplySettingChange)
```

AST · строки 7–46

```
14 Объявляет — TMap<FGuid, FConcertReplication_ChangeStream_Request> ParallelOperations;
16 Перебор — for (const FGuid& ClientId : Clients)
18   Объявляет — FOnlineClient* Client = InClientManager.FindClient(ClientId);
19   Если (Client && CanChangeFrequencySettings(ContextObject, *Client))
21     Объявляет — const FGuid StreamId = Client->GetStreamSynchronizer().GetStreamId();
22     Объявляет — const FConcertStreamFrequencySettings& AllSettings = Client->GetStreamSynchronizer().GetFrequencySettings();
23     Объявляет — FConcertObjectReplicationSettings PerObjectOverride = AllSettings.GetSettingsFor(ContextObject);
25     Объявляет — const bool bNeedsToApplyDefault = !AllSettings.ObjectOverrides.Contains(ContextObject);
27     Записывает в PerObjectOverride значение bNeedsToApplyDefault ? FConcertObjectReplicationSettings{ EConcertObjectReplicationMode::SpecifiedRate, 30 } : PerObjectOverride
28     Вызывает ApplySettingChange(PerObjectOverride)
29     Если (!ensure(PerObjectOverride.ReplicationRate > 0))
31       Переходит к следующей итерации — continue;
34     Объявляет — FConcertReplication_ChangeStream_Frequency FrequencyChange;
35     Вызывает FrequencyChange.OverridesToAdd.Add(ContextObject, PerObjectOverride)
36     Объявляет — FConcertReplication_ChangeStream_Request StreamChangeRequest;
37     Вызывает StreamChangeRequest.FrequencyChanges.Add(StreamId, FrequencyChange)
39     Вызывает ParallelOperations.Add(ClientId, StreamChangeRequest)
43 Возвращает ParallelOperations.IsEmpty() ? nullptr : ExecuteParallelStreamChanges(InClientManager, ParallelOperations)
```

<a id="sym-138045"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencySetting

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 28 · prototype

```
TOptional<TSubSetting> UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencySetting(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager,TSelectSubSetting && Transform)
```

[Разбор связанной реализации](symbols-0139.md#sym-138055)

Комментарий исходника

```
Gets the shared value from FConcertObjectReplicationSettings, if all clients share the same value. Transform selects the member.
```

<a id="sym-138046"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::SetFrequencySettingForClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 41 · prototype

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::FrequencyUtils::SetFrequencySettingForClients(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,FOnlineClientManager & InClientManager,TFunctionRef<void (FConcertObjectReplicationSettings &)> ApplySettingChange)
```

[Разбор связанной реализации](symbols-0139.md#sym-138044)

Комментарий исходника

```
Goes through all clients and sets a FConcertObjectReplicationSettings for ContextObject. The setting is applied by invoking ApplySettingChange.
@return Operations object that informs you when the change operations have completed.
```

<a id="sym-138047"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencyRate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 49 · function

```
TOptional<uint8> UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencyRate(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager)
```

AST · строки 49–59

```
51 Объявляет — bool bHasRightMode = false;
52 Объявляет — const TOptional<uint8> SharedMode = FindSharedFrequencySetting<uint8>(ContextObject, Clients, InClientManager, [&bHasRightMode](const FConcertObjectReplicationSettings& Setting) { bHasRightMode |= Setting.ReplicationMode == EConcertObjectReplicationMode::SpecifiedRate; return Setting.ReplicationRate; });
58 Возвращает bHasRightMode ? SharedMode : TOptional<uint8>{}
```

<a id="sym-138048"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencyRate::__anon5f55fc1e0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 54 · function

```
UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencyRate::__anon5f55fc1e0102(const FConcertObjectReplicationSettings& Setting)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&bHasRightMode]
55 Обновляет bHasRightMode операцией |= с Setting.ReplicationMode == EConcertObjectReplicationMode::SpecifiedRate
56 Возвращает Setting.ReplicationRate
```

<a id="sym-138049"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedReplicationMode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 62 · function

```
TOptional<EConcertObjectReplicationMode> UE::MultiUserClient::Replication::FrequencyUtils::FindSharedReplicationMode(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager)
```

AST · строки 62–69

```
64 Возвращает FindSharedFrequencySetting<EConcertObjectReplicationMode>(ContextObject, Clients, InClientManager, [](const FConcertObjectReplicationSettings& Setting) { return Setting.ReplicationMode; })
```

<a id="sym-138050"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedReplicationMode::__anon5f55fc1e0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 66 · function

```
UE::MultiUserClient::Replication::FrequencyUtils::FindSharedReplicationMode::__anon5f55fc1e0202(const FConcertObjectReplicationSettings& Setting)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает Setting.ReplicationMode
```

<a id="sym-138051"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::AllClientsHaveMode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 72 · function

```
bool UE::MultiUserClient::Replication::FrequencyUtils::AllClientsHaveMode(const EConcertObjectReplicationMode SearchedMode,const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager)
```

AST · строки 72–75

```
74 Возвращает SearchedMode == FindSharedReplicationMode(ContextObject, Clients, InClientManager)
```

<a id="sym-138052"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 78 · function

```
bool UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings(const FSoftObjectPath & ContextObject,const FOnlineClient & Client)
```

AST · строки 78–83

```
80 Объявляет — const bool bHasProperties = Client.GetStreamSynchronizer().GetServerState().HasProperties(ContextObject);
81 Объявляет — const bool bNotProcessingOtherRequests = Client.GetSubmissionWorkflow().CanSubmit();
82 Возвращает bHasProperties && bNotProcessingOtherRequests
```

<a id="sym-138053"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 86 · function

```
bool UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager)
```

AST · строки 86–93

```
88 Возвращает Algo::AllOf(Clients, [ContextObject, &InClientManager](const FGuid& ClientId) { const FOnlineClient* Client = InClientManager.FindClient(ClientId); return Client && CanChangeFrequencySettings(ContextObject, *Client); })
```

<a id="sym-138054"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings::__anon5f55fc1e0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 89 · function

```
UE::MultiUserClient::Replication::FrequencyUtils::CanChangeFrequencySettings::__anon5f55fc1e0302(const FGuid& ClientId)
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [ContextObject, &InClientManager]
90 Объявляет — const FOnlineClient* Client = InClientManager.FindClient(ClientId);
91 Возвращает Client && CanChangeFrequencySettings(ContextObject, *Client)
```

<a id="sym-138055"></a>

## UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencySetting

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Frequency/FrequencyUtils.h, строка 99 · function

```
TOptional<TSubSetting> UE::MultiUserClient::Replication::FrequencyUtils::FindSharedFrequencySetting(const FSoftObjectPath & ContextObject,const FInlineClientArray & Clients,const FOnlineClientManager & InClientManager,TSelectSubSetting && Transform)
```

AST · строки 99–128

```
107 Объявляет — TOptional<TSubSetting> SharedSetting;
108 Перебор — for (const FGuid& ClientId : Clients)
110   Объявляет — const FOnlineClient* Client = InClientManager.FindClient(ClientId);
111   Если (!Client)
113     Переходит к следующей итерации — continue;
116   Объявляет — const FConcertObjectReplicationSettings& ObjectSettings = Client->GetStreamSynchronizer().GetFrequencySettings().GetSettingsFor(ContextObject);
117   Объявляет — const TSubSetting SubSetting = Transform(ObjectSettings);
118   Если (SharedSetting && SharedSetting != SubSetting)
120     Возвращает {}
122   Иначе
124     Записывает в SharedSetting значение SubSetting
127 Возвращает SharedSetting
```

<a id="sym-138056"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::FGlobalAuthorityCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::FGlobalAuthorityCache(FOnlineClientManager & InClientManager)
```

AST · строки 12–14

```
13 Инициализирует — : ClientManager(InClientManager)
14 Пустое тело функции.
```

<a id="sym-138057"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 16 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterEvents()
```

AST · строки 16–22

```
18 Вызывает RegisterForClientEvents(ClientManager.GetLocalClient())
20 Вызывает ClientManager.OnPostRemoteClientAdded().AddRaw(this, &FGlobalAuthorityCache::OnPostRemoteClientAdded)
21 Вызывает ClientManager.OnPreRemoteClientRemoved().AddRaw(this, &FGlobalAuthorityCache::OnPreRemoteClientRemoved)
```

<a id="sym-138058"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithObjectInStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 24 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithObjectInStream(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

AST · строки 24–39

```
26 Объявляет — const TSet<FGuid>* Clients = StreamObjectsToClients.Find(Object);
27 Если (!Clients)
29   Завершает вызов без значения
32 Перебор — for (const FGuid& ClientId : *Clients)
34   Если (Callback(ClientId) == EBreakBehavior::Break)
36     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-138059"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsObjectOrChildReferenced

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 41 · function

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsObjectOrChildReferenced(const FSoftObjectPath & Object) const
```

AST · строки 41–52

```
43 Объявляет — const FString ObjectPathString = Object.ToString();
44 Перебор — for (const TPair<FSoftObjectPath, TSet<FGuid>>& Pair : StreamObjectsToClients)
46   Если (Pair.Key.ToString().Contains(ObjectPathString))
48     Возвращает true
51 Возвращает false
```

<a id="sym-138060"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 54 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithAuthorityOverObject(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

AST · строки 54–69

```
56 Объявляет — const TSet<FGuid>* Clients = AuthorityObjectsToClients.Find(Object);
57 Если (!Clients)
59   Завершает вызов без значения
62 Перебор — for (const FGuid& ClientId : *Clients)
64   Если (Callback(ClientId) == EBreakBehavior::Break)
66     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-138061"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 71 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject(const FSoftObjectPath & Object) const
```

AST · строки 71–80

```
73 Объявляет — TArray<FGuid> Result;
74 Вызывает ForEachClientWithAuthorityOverObject(Object, [&Result](const FGuid& ClientId) { Result.Add(ClientId); return EBreakBehavior::Continue; })
79 Возвращает Result
```

<a id="sym-138062"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject::__anona9ee3ec30102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 75 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject::__anona9ee3ec30102(const FGuid& ClientId)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [&Result]
76 Вызывает Result.Add(ClientId)
77 Возвращает EBreakBehavior::Continue
```

<a id="sym-138063"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 82 · function

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject(const FSoftObjectPath & Object,const FGuid & ClientId) const
```

AST · строки 82–91

```
84 Объявляет — bool bHasAuthority = false;
85 Вызывает ForEachClientWithAuthorityOverObject(Object, [&ClientId, &bHasAuthority](const FGuid& OtherClientId) { bHasAuthority = ClientId == OtherClientId; return bHasAuthority ? EBreakBehavior::Break : EBreakBehavior::Continue; })
90 Возвращает bHasAuthority
```

<a id="sym-138064"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject::__anona9ee3ec30202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 86 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject::__anona9ee3ec30202(const FGuid& OtherClientId)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [&ClientId, &bHasAuthority]
87 Записывает в bHasAuthority значение ClientId == OtherClientId
88 Возвращает bHasAuthority ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138065"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 93 · function

```
EAuthorityMutability UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission(const FSoftObjectPath & Object,const FGuid & ClientId,FProcessPropertyConflict ProcessConflict) const
```

AST · строки 93–120

```
95 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
96 Если (!ensure(Client))
98   Возвращает EAuthorityMutability::NotApplicable
102 Объявляет — const FConcertPropertySelection* PropertySelection = Client->GetStreamDiffer().GetPropertiesAfterSubmit(Object);
103 Если (!PropertySelection)
106   Возвращает EAuthorityMutability::NotApplicable
109 Объявляет — using namespace ConcertSyncCore::Replication::AuthorityConflictUtils;
110 Объявляет — const EAuthorityConflict Conflict = EnumerateAuthorityConflicts( ClientId, Object, PropertySelection->ReplicatedProperties, *this, [&ProcessConflict](const FGuid& ClientId, const FGuid&, const FConcertPropertyChain& ConflictingProperty) { return ProcessConflict(ClientId, ConflictingProperty); });
119 Возвращает Conflict == EAuthorityConflict::Allowed ? EAuthorityMutability::Allowed : EAuthorityMutability::Conflict
```

<a id="sym-138066"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission::__anona9ee3ec30302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 116 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission::__anona9ee3ec30302(const FGuid& ClientId, const FGuid&, const FConcertPropertyChain& ConflictingProperty)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [&ProcessConflict]
117 Возвращает ProcessConflict(ClientId, ConflictingProperty)
```

<a id="sym-138067"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientAddProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 122 · function

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientAddProperty(const FSoftObjectPath & Object,const FGuid & ClientId,const FConcertPropertyChain & Chain) const
```

AST · строки 122–138

```
124 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
125 Если (!ensure(Client))
127   Возвращает false
130 Объявляет — using namespace ConcertSyncCore::Replication::AuthorityConflictUtils;
131 Объявляет — const EAuthorityConflict Conflict = EnumerateAuthorityConflicts( ClientId, Object, { Chain }, *this );
137 Возвращает Conflict == EAuthorityConflict::Allowed
```

<a id="sym-138068"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientReferencingProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 140 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientReferencingProperty(const FSoftObjectPath & Object,const FConcertPropertyChain & Property,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

AST · строки 140–164

```
142 Объявляет — const TSet<FGuid>* ClientsWithStreams = StreamObjectsToClients.Find(Object);
143 Если (!ClientsWithStreams)
145   Завершает вызов без значения
148 Перебор — for (const FGuid& ClientId : *ClientsWithStreams)
150   Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
151   Если (!ensure(Client))
153     Переходит к следующей итерации — continue;
156   Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(Object);
157   Объявляет — const bool bContainsProperty = ensureMsgf(ObjectInfo, TEXT("RegisteredObjectsToClients lied. Investigate.")) && ObjectInfo->PropertySelection.ReplicatedProperties.Contains(Property);
159   Если (bContainsProperty && Callback(ClientId) == EBreakBehavior::Break)
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-138069"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 166 · function

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream(const FSoftObjectPath & Object,const FConcertPropertyChain & Property) const
```

AST · строки 166–175

```
168 Объявляет — bool bIsReferenced = false;
169 Вызывает ForEachClientReferencingProperty(Object, Property, [&](const FGuid& ClientId) { bIsReferenced = true; return EBreakBehavior::Continue; })
174 Возвращает bIsReferenced
```

<a id="sym-138070"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream::__anona9ee3ec30402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 170 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream::__anona9ee3ec30402(const FGuid& ClientId)
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — [&]
171 Записывает в bIsReferenced значение true
172 Возвращает EBreakBehavior::Continue
```

<a id="sym-138071"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 177 · function

```
TOptional<FGuid> UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty(const FSoftObjectPath & Object,const TArray<FName> & PropertyChain) const
```

AST · строки 177–202

```
179 Объявляет — TOptional<FGuid> Result;
180 Объявляет — const uint32 Hash = ConcertSyncCore::ComputeHashForPropertyChainContent(PropertyChain);
182 Вызывает ForEachClientWithAuthorityOverObject(Object, [this, &Object, &PropertyChain, &Result, Hash](const FGuid& ClientId) { const FOnlineClient* Client = ClientManager.FindClient(ClientId); if (!ensureMsgf(Client, TEXT("OnPreRemoteClientRemoved should have updated OwnedObjectsToClients"))) { return EBreakBehavior::Continue; } const FConcertReplicatedObjectInfo* ObjectInfo = Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(Object); const bool bHasObjectRegistered = ensureMsgf(ObjectInfo, TEXT("OnStreamChanged should have updated OwnedObjectsToClients")) && ObjectInfo->PropertySelection.ReplicatedProperties.ContainsByHash(Hash, PropertyChain); const bool bHasAuthority = Client->GetAuthoritySynchronizer().HasAuthorityOver(Object); if (bHasObjectRegistered && bHasAuthority) { Result = ClientId; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
201 Возвращает Result
```

<a id="sym-138072"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty::__anona9ee3ec30502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 183 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty::__anona9ee3ec30502(const FGuid& ClientId)
```

Лямбда AST · строки 183–200

```
182 Захват лямбды — [this, &Object, &PropertyChain, &Result, Hash]
184 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
185 Если (!ensureMsgf(Client, TEXT("OnPreRemoteClientRemoved should have updated OwnedObjectsToClients")))
187   Возвращает EBreakBehavior::Continue
190 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(Object);
191 Объявляет — const bool bHasObjectRegistered = ensureMsgf(ObjectInfo, TEXT("OnStreamChanged should have updated OwnedObjectsToClients")) && ObjectInfo->PropertySelection.ReplicatedProperties.ContainsByHash(Hash, PropertyChain);
193 Объявляет — const bool bHasAuthority = Client->GetAuthoritySynchronizer().HasAuthorityOver(Object);
194 Если (bHasObjectRegistered && bHasAuthority)
196   Записывает в Result значение ClientId
197   Возвращает EBreakBehavior::Break
199 Возвращает EBreakBehavior::Continue
```

<a id="sym-138073"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromAuthorityRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 204 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromAuthorityRequest(FConcertReplication_ChangeAuthority_Request & Request,const FGuid & SendingClient) const
```

Передаёт управление ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest с аргументами Request, SendingClient, *this. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest(Request, SendingClient, *this)
```

<a id="sym-138074"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromStreamRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 209 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromStreamRequest(FConcertReplication_ChangeStream_Request & Request,const FGuid & SendingClient) const
```

Передаёт управление ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest с аргументами Request, SendingClient, *this. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest(Request, SendingClient, *this)
```

<a id="sym-138075"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterForClientEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 214 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterForClientEvents(const FOnlineClient & Client)
```

AST · строки 214–219

```
216 Объявляет — const FGuid& ClientEndpointId = Client.GetEndpointId();
217 Вызывает Client.GetAuthoritySynchronizer().OnServerAuthorityChanged().AddRaw(this, &FGlobalAuthorityCache::OnPostAuthorityChanged, ClientEndpointId)
218 Вызывает Client.GetStreamSynchronizer().OnServerStreamChanged().AddRaw(this, &FGlobalAuthorityCache::OnStreamChanged, ClientEndpointId)
```

<a id="sym-138076"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::UnregisterFromClientEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 221 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::UnregisterFromClientEvents(const FOnlineClient & Client) const
```

AST · строки 221–225

```
223 Вызывает Client.GetAuthoritySynchronizer().OnServerAuthorityChanged().RemoveAll(this)
224 Вызывает Client.GetStreamSynchronizer().OnServerStreamChanged().RemoveAll(this)
```

<a id="sym-138077"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::AddClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 227 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::AddClient(const FGuid & ClientId)
```

AST · строки 227–248

```
229 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
230 Если (!ensure(Client))
232   Завершает вызов без значения
235 Объявляет — const FConcertObjectReplicationMap& ClientObjectMap = Client->GetStreamSynchronizer().GetServerState();
236 Объявляет — const IClientAuthoritySynchronizer& ClientAuthority = Client->GetAuthoritySynchronizer();
237 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& StreamContents : ClientObjectMap.ReplicatedObjects)
239   Объявляет — const FSoftObjectPath& Object = StreamContents.Key;
240   Вызывает StreamObjectsToClients.FindOrAdd(Object).Add(ClientId)
241   Вызывает StreamObjectHierarchy.AddObject(Object)
243   Если (ClientAuthority.HasAuthorityOver(Object))
245     Вызывает AuthorityObjectsToClients.FindOrAdd(Object).Add(ClientId)
```

<a id="sym-138078"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RemoveClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 250 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RemoveClient(const FGuid & ClientId)
```

AST · строки 250–270

```
252 Цикл — for (auto It = AuthorityObjectsToClients.CreateIterator(); It; ++It)
254   Вызывает It->Value.Remove(ClientId)
255   Если (It->Value.IsEmpty())
257     Вызывает It.RemoveCurrent()
261 Цикл — for (auto It = StreamObjectsToClients.CreateIterator(); It; ++It)
263   Вызывает It->Value.Remove(ClientId)
264   Если (It->Value.IsEmpty())
266     Вызывает StreamObjectHierarchy.RemoveObject(It->Key)
267     Вызывает It.RemoveCurrent()
```

<a id="sym-138079"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 272 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachStream(const FGuid & ClientEndpointId,TFunctionRef<EBreakBehavior (const FGuid & StreamId,const FConcertObjectReplicationMap & ReplicationMap)> Callback) const
```

AST · строки 272–282

```
274 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientEndpointId);
275 Если (!ensure(Client))
277   Завершает вызов без значения
280 Объявляет — const IClientStreamSynchronizer& StreamSynchronizer = Client->GetStreamSynchronizer();
281 Вызывает Callback(StreamSynchronizer.GetStreamId(), StreamSynchronizer.GetServerState())
```

<a id="sym-138080"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 284 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient(TFunctionRef<EBreakBehavior (const FGuid & ClientEndpointId)> Callback) const
```

AST · строки 284–304

```
286 Объявляет — auto ProcessClient = [&Callback](const FOnlineClient& Client) { return Client.GetAuthoritySynchronizer().HasAnyAuthority() ? Callback(Client.GetEndpointId()) :EBreakBehavior::Continue; };
293 Если (ProcessClient(ClientManager.GetLocalClient()) == EBreakBehavior::Break)
295   Завершает вызов без значения
297 Перебор — for (const TNonNullPtr<FRemoteClient>& RemoteClient : ClientManager.GetRemoteClients())
299   Если (ProcessClient(*RemoteClient) == EBreakBehavior::Break)
301     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-138081"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient::__anona9ee3ec30602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 287 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient::__anona9ee3ec30602(const FOnlineClient& Client)
```

Лямбда AST · строки 287–291

```
286 Захват лямбды — [&Callback]
288 Возвращает Client.GetAuthoritySynchronizer().HasAnyAuthority() ? Callback(Client.GetEndpointId()) :EBreakBehavior::Continue
```

<a id="sym-138082"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.cpp, строка 306 · function

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthority(const FGuid & ClientId,const FGuid & StreamId,const FSoftObjectPath & ObjectPath) const
```

AST · строки 306–309

```
308 Возвращает GetClientsWithAuthorityOverObject(ObjectPath).Contains(ClientId)
```

<a id="sym-138083"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::FGlobalAuthorityCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 37 · prototype

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::FGlobalAuthorityCache(FOnlineClientManager & InClientManager)
```

[Разбор связанной реализации](symbols-0139.md#sym-138056)

<a id="sym-138084"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterEvents()
```

[Разбор связанной реализации](symbols-0139.md#sym-138057)

Комментарий исходника

```
Called when the local client has been created and it is safe to register client events with FReplicationClientManager.
```

<a id="sym-138085"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithObjectInStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithObjectInStream(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138058)

Комментарий исходника

```
Iterates every client that Object in its stream.
```

<a id="sym-138086"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsObjectOrChildReferenced

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 45 · prototype

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsObjectOrChildReferenced(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138059)

Комментарий исходника

```
@return Whether the object is referenced by at least one client stream.
```

<a id="sym-138087"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 48 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientWithAuthorityOverObject(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138060)

Комментарий исходника

```
Iterates every client that has authority over Object.
```

<a id="sym-138088"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 50 · prototype

```
TArray<FGuid> UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientsWithAuthorityOverObject(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138061)

Комментарий исходника

```
Util that uses ForEachClientWithAuthorityOverObject to make an array.
```

<a id="sym-138089"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 52 · prototype

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthorityOverObject(const FSoftObjectPath & Object,const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138063)

Комментарий исходника

```
@return Returns whether the client has (partial) authority over the object.
```

<a id="sym-138090"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::__anon8bcadb280102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 55 · function

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::__anon8bcadb280102(auto&, auto&)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает EBreakBehavior::Break
```

<a id="sym-138091"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 55 · prototype

```
EAuthorityMutability UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientTakeAuthorityAfterSubmission(const FSoftObjectPath & Object,const FGuid & ClientId,FProcessPropertyConflict ProcessConflict=[](auto &,auto &){}) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138065)

Комментарий исходника

```
@return Whether the given client can take authority over the object without causing any conflicts. This also considers the changes made to the stream after submission.
```

<a id="sym-138092"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientAddProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 57 · prototype

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::CanClientAddProperty(const FSoftObjectPath & Object,const FGuid & ClientId,const FConcertPropertyChain & Chain) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138067)

Комментарий исходника

```
@return Whether the given client add the given property to the object without causing any conflicts.
```

<a id="sym-138093"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientReferencingProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 60 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClientReferencingProperty(const FSoftObjectPath & Object,const FConcertPropertyChain & Property,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138068)

Комментарий исходника

```
Iterates through every client whose stream is referencing Object's Property.
```

<a id="sym-138094"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 62 · prototype

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::IsPropertyReferencedByAnyClientStream(const FSoftObjectPath & Object,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138069)

Комментарий исходника

```
@return Whether any client is referencing Object in a stream.
```

<a id="sym-138095"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 65 · function

```
TOptional<FGuid> UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty(const FSoftObjectPath & Object,const FConcertPropertyChain & Property) const
```

AST · строки 65–65

```
65 Возвращает GetClientWithAuthorityOverProperty(Object, Property.GetPathToProperty())
```

<a id="sym-138096"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 67 · prototype

```
TOptional<FGuid> UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetClientWithAuthorityOverProperty(const FSoftObjectPath & Object,const TArray<FName> & PropertyChain) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138071)

Комментарий исходника

```
Gets the client that has authority over the given property, if there is any.
```

<a id="sym-138097"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromAuthorityRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 75 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromAuthorityRequest(FConcertReplication_ChangeAuthority_Request & Request,const FGuid & SendingClient) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138073)

Комментарий исходника

```
Removes entries from Request that would generate conflicts.

@param Request The request to clense
@param SendingClient The client that will send the request
```

<a id="sym-138098"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromStreamRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 82 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::CleanseConflictsFromStreamRequest(FConcertReplication_ChangeStream_Request & Request,const FGuid & SendingClient) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138074)

Комментарий исходника

```
Removes entries from Request that would generate conflicts.

@param Request The request to clense
@param SendingClient The client that will send the request
```

<a id="sym-138099"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetStreamObjectHierarchy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 85 · function

```
const ConcertSyncCore::FObjectPathHierarchy & UE::MultiUserClient::Replication::FGlobalAuthorityCache::GetStreamObjectHierarchy() const
```

Границы Ctags · строки 85–85

```
85 Возвращает StreamObjectHierarchy
```

<a id="sym-138100"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 87 · prototype

```
UE::MultiUserClient::Replication::FGlobalAuthorityCache::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCacheChanged,const FGuid & ClientId)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCacheChanged,const FGuid & ClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138101"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnCacheChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 89 · function

```
FOnCacheChanged & UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnCacheChanged()
```

Границы Ctags · строки 89–89

```
89 Возвращает OnCacheChangedDelegate
```

<a id="sym-138102"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterForClientEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 107 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RegisterForClientEvents(const FOnlineClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138075)

Комментарий исходника

```
Registers for authority and stream changes
```

<a id="sym-138103"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::UnregisterFromClientEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 108 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::UnregisterFromClientEvents(const FOnlineClient & Client) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138076)

<a id="sym-138104"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::AddClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 111 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::AddClient(const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138077)

Комментарий исходника

```
Adds the client to OwnedObjectsToClients
```

<a id="sym-138105"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RemoveClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 112 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RemoveClient(const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138078)

<a id="sym-138106"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPostRemoteClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 115 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPostRemoteClientAdded(FRemoteClient & RemoteClient)
```

AST · строки 115–119

```
117 Вызывает RebuildClient(RemoteClient.GetEndpointId())
118 Вызывает RegisterForClientEvents(RemoteClient)
```

<a id="sym-138107"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPreRemoteClientRemoved

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 120 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPreRemoteClientRemoved(FRemoteClient & RemoteClient)
```

AST · строки 120–124

```
122 Вызывает RemoveClient(RemoteClient.GetEndpointId())
123 Вызывает UnregisterFromClientEvents(RemoteClient)
```

<a id="sym-138108"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPostAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 127 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnPostAuthorityChanged(const FGuid ClientId)
```

Передаёт управление RebuildClient с аргументами ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает RebuildClient(ClientId)
```

<a id="sym-138109"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnStreamChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 128 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::OnStreamChanged(const FGuid ClientId)
```

Передаёт управление RebuildClient с аргументами ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает RebuildClient(ClientId)
```

<a id="sym-138110"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::RebuildClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 129 · function

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::RebuildClient(const FGuid ClientId)
```

AST · строки 129–134

```
131 Вызывает RemoveClient(ClientId)
132 Вызывает AddClient(ClientId)
133 Вызывает OnCacheChangedDelegate.Broadcast(ClientId)
```

<a id="sym-138111"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 137 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachStream(const FGuid & ClientEndpointId,TFunctionRef<EBreakBehavior (const FGuid & StreamId,const FConcertObjectReplicationMap & ReplicationMap)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138079)

Комментарий исходника

```
~ Begin IReplicationGroundTruth Interface
```

<a id="sym-138112"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 138 · prototype

```
void UE::MultiUserClient::Replication::FGlobalAuthorityCache::ForEachClient(TFunctionRef<EBreakBehavior (const FGuid & ClientEndpointId)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138080)

<a id="sym-138113"></a>

## UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/GlobalAuthorityCache.h, строка 139 · prototype

```
bool UE::MultiUserClient::Replication::FGlobalAuthorityCache::HasAuthority(const FGuid & ClientId,const FGuid & StreamId,const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138082)

<a id="sym-138114"></a>

## UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::ShowNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 22 · function

```
void UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::ShowNotification(const FConcertClientInfo & ClientInfo)
```

AST · строки 22–45

```
24 Вызывает check(IsInGameThread())
25 Если (!FSlateApplication::IsInitialized())
27   Завершает вызов без значения
30 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
31 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("DuplicateClient.Main", "Duplicate Client Name"));
32 Записывает в NotificationInfo.SubText значение FText::Format( LOCTEXT("DuplicateClient.SubTextFmt", "There are 2 clients with display name {0} and device name {1} in the session.\n" "Some replication features will not work as intended.\n\n" "Most likely, you have launched 2 editors on the same machine.\n" "Try setting a display name using different -CONCERTDISPLAYNAME flag values for each instance." ), FText::FromString(ClientInfo.DisplayName), FText::FromString(ClientInfo.DeviceName) )
41 Записывает в NotificationInfo.bFireAndForget значение true
42 Записывает в NotificationInfo.ExpireDuration значение 8.f
43 Вызывает NotificationManager.AddNotification(NotificationInfo) ->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-138115"></a>

## UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::HasNameConflictWithLogicallyDuplicateClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 48 · function

```
bool UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::HasNameConflictWithLogicallyDuplicateClient(const FOnlineClientManager & ClientManager,const IConcertClientSession & Session)
```

AST · строки 48–74

```
53 Объявляет — const FConcertClientInfo& ClientInfo = Session.GetLocalClientInfo();
54 Объявляет — const FGuid& LocalId = Session.GetSessionClientEndpointId();
56 Объявляет — bool bLocalClientHasContent = !ClientManager.GetLocalClient().GetStreamSynchronizer().GetServerState().IsEmpty();
57 Объявляет — bool bHasDuplicateClientName = false;
58 Вызывает ClientManager.ForEachClient( [&Session, &ClientInfo, &LocalId, &bHasDuplicateClientName, bLocalClientHasContent] (const FOnlineClient& Client) { FConcertSessionClientInfo OtherInfo; const bool bSuccess = Session.FindSessionClient(Client.GetEndpointId(), OtherInfo); bHasDuplicateClientName |= bSuccess && Client.GetEndpointId() != LocalId && ConcertSyncCore::Replication::AreLogicallySameClients(ClientInfo, OtherInfo.ClientInfo) // Only warn if either I or the other client is using replication. && (bLocalClientHasContent || !Client.GetStreamSynchronizer().GetServerState().IsEmpty()); return bHasDuplicateClientName ? EBreakBehavior::Break : EBreakBehavior::Continue; })
73 Возвращает bHasDuplicateClientName
```

<a id="sym-138116"></a>

## UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::HasNameConflictWithLogicallyDuplicateClient::__anonf876f1250102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 61 · function

```
UE::MultiUserClient::Replication::PrivateDuplicateUserNotifier::HasNameConflictWithLogicallyDuplicateClient::__anonf876f1250102(const FOnlineClient& Client)
```

Лямбда AST · строки 61–71

```
59 Захват лямбды — [&Session, &ClientInfo, &LocalId, &bHasDuplicateClientName, bLocalClientHasContent]
62 Объявляет — FConcertSessionClientInfo OtherInfo;
63 Объявляет — const bool bSuccess = Session.FindSessionClient(Client.GetEndpointId(), OtherInfo);
65 Обновляет bHasDuplicateClientName операцией |= с bSuccess && Client.GetEndpointId() != LocalId && ConcertSyncCore::Replication::AreLogicallySameClients(ClientInfo, OtherInfo.ClientInfo) // Only warn if either I or the other client is using replication. && (bLocalClientHasContent || !Client.GetStreamSynchronizer().GetServerState().IsEmpty())
70 Возвращает bHasDuplicateClientName ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138117"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::FDuplicateUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 79 · function

```
UE::MultiUserClient::Replication::FDuplicateUserNotifier::FDuplicateUserNotifier(IConcertClient & InClient,FOnlineClientManager & InOnlineClientManager)
```

AST · строки 79–87

```
83 Инициализирует — : Client(InClient) , OnlineClientManager(InOnlineClientManager)
86 Вызывает OnlineClientManager.GetAuthorityCache().OnCacheChanged().AddRaw(this, &FDuplicateUserNotifier::OnClientContentChanged)
```

<a id="sym-138118"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::~FDuplicateUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 89 · function

```
UE::MultiUserClient::Replication::FDuplicateUserNotifier::~FDuplicateUserNotifier()
```

AST · строки 89–92

```
91 Вызывает OnlineClientManager.GetAuthorityCache().OnCacheChanged().RemoveAll(this)
```

<a id="sym-138119"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::OnClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 94 · function

```
void UE::MultiUserClient::Replication::FDuplicateUserNotifier::OnClientContentChanged(const FGuid &)
```

AST · строки 94–102

```
96 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client.GetCurrentSession();
97 Если (ensureMsgf(Session, TEXT("We are already supposed to have been destroyed.")) && PrivateDuplicateUserNotifier::HasNameConflictWithLogicallyDuplicateClient(OnlineClientManager, *Session))
100   Вызывает ShowWarning()
```

<a id="sym-138120"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::ShowWarning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.cpp, строка 104 · function

```
void UE::MultiUserClient::Replication::FDuplicateUserNotifier::ShowWarning()
```

AST · строки 104–119

```
106 Если (!bHasWarnedUser)
108   Записывает в bHasWarnedUser значение true
109   Вызывает OnlineClientManager.GetAuthorityCache().OnCacheChanged().RemoveAll(this)
111   Объявляет — const FConcertClientInfo& ClientInfo = Client.GetClientInfo();
112   Вызывает UE_LOGF(LogConcert, Error, "There are 2 clients with display name %ls and device name %ls in the session. Some replication features won't work as intended.", *ClientInfo.DisplayName, *ClientInfo.DeviceName )
117   Вызывает PrivateDuplicateUserNotifier::ShowNotification(ClientInfo)
```

<a id="sym-138121"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::FDuplicateUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.h, строка 26 · prototype

```
UE::MultiUserClient::Replication::FDuplicateUserNotifier::FDuplicateUserNotifier(IConcertClient & InClient UE_LIFETIMEBOUND,FOnlineClientManager & InOnlineClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138122"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::~FDuplicateUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::FDuplicateUserNotifier::~FDuplicateUserNotifier()
```

[Разбор связанной реализации](symbols-0139.md#sym-138118)

<a id="sym-138123"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::OnClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.h, строка 43 · prototype

```
void UE::MultiUserClient::Replication::FDuplicateUserNotifier::OnClientContentChanged(const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138119)

Комментарий исходника

```
Invokes when any client's content changes.
```

<a id="sym-138124"></a>

## UE::MultiUserClient::Replication::FDuplicateUserNotifier::ShowWarning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/DuplicateUserNotifier.h, строка 46 · prototype

```
void UE::MultiUserClient::Replication::FDuplicateUserNotifier::ShowWarning()
```

[Разбор связанной реализации](symbols-0139.md#sym-138120)

Комментарий исходника

```
Shows the warning and prevents it from being shown again in the active session.
```

<a id="sym-138125"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::FMutingNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.cpp, строка 15 · function

```
UE::MultiUserClient::Replication::FMutingNotifier::FMutingNotifier(FMuteStateManager & InMuteManager)
```

AST · строки 15–19

```
16 Инициализирует — : MuteManager(InMuteManager)
18 Вызывает MuteManager.OnMuteRequestFailure().AddRaw(this, &FMutingNotifier::OnMuteRequestFailed)
```

<a id="sym-138126"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::~FMutingNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.cpp, строка 21 · function

```
UE::MultiUserClient::Replication::FMutingNotifier::~FMutingNotifier()
```

AST · строки 21–24

```
23 Вызывает MuteManager.OnMuteRequestFailure().RemoveAll(this)
```

<a id="sym-138127"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::OnMuteRequestFailed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.cpp, строка 26 · function

```
void UE::MultiUserClient::Replication::FMutingNotifier::OnMuteRequestFailed(const FConcertReplication_ChangeMuteState_Request & Request,const FConcertReplication_ChangeMuteState_Response & Response)
```

AST · строки 26–38

```
28 Если (FSlateApplication::IsInitialized())
30   Объявляет — FNotificationInfo Info(LOCTEXT("MuteRequestFailed.Title", "Pause / resume rejected by server."));
31   Записывает в Info.SubText значение LOCTEXT("MuteRequestFailed.Subtext", "Server-client state was likely de-synched.\nTry again.")
32   Записывает в Info.bFireAndForget значение true
33   Записывает в Info.ExpireDuration значение 4.f
34   Записывает в Info.bUseSuccessFailIcons значение true
35   Вызывает FSlateNotificationManager::Get().AddNotification(Info) ->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-138128"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::FMutingNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.h, строка 20 · prototype

```
UE::MultiUserClient::Replication::FMutingNotifier::FMutingNotifier(FMuteStateManager & InMuteManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138129"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::~FMutingNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::FMutingNotifier::~FMutingNotifier()
```

[Разбор связанной реализации](symbols-0139.md#sym-138126)

<a id="sym-138130"></a>

## UE::MultiUserClient::Replication::FMutingNotifier::OnMuteRequestFailed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/MutingNotifier.h, строка 28 · prototype

```
void UE::MultiUserClient::Replication::FMutingNotifier::OnMuteRequestFailed(const FConcertReplication_ChangeMuteState_Request & Request,const FConcertReplication_ChangeMuteState_Response & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138127)

<a id="sym-138131"></a>

## UE::MultiUserClient::Replication::FReplicationUserNotifier::FReplicationUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/ReplicationUserNotifier.cpp, строка 7 · function

```
UE::MultiUserClient::Replication::FReplicationUserNotifier::FReplicationUserNotifier(IConcertClient & InClient,FOnlineClientManager & InReplicationClientManager,FMuteStateManager & InMuteManager)
```

AST · строки 7–15

```
12 Инициализирует — : SubmissionNotifier(InReplicationClientManager) , MutingNotifier(InMuteManager) , DuplicateClientNameNotifier(InClient, InReplicationClientManager)
15 Пустое тело функции.
```

<a id="sym-138132"></a>

## UE::MultiUserClient::Replication::FReplicationUserNotifier::FReplicationUserNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Notification/ReplicationUserNotifier.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::FReplicationUserNotifier::FReplicationUserNotifier(IConcertClient & InClient UE_LIFETIMEBOUND,FOnlineClientManager & InReplicationClientManager UE_LIFETIMEBOUND,FMuteStateManager & InMuteManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138133"></a>

## UE::MultiUserClient::Replication::Private::GetFilterName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.cpp, строка 25 · function

```
FName UE::MultiUserClient::Replication::Private::GetFilterName()
```

Возвращает результат TEXT с аргументами "MultiUserReplicationFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("MultiUserReplicationFilter")
```

<a id="sym-138134"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FPreventReplicatedPropertyTransaction

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.cpp, строка 28 · function

```
UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FPreventReplicatedPropertyTransaction(IConcertSyncClient & InSyncClient,FOnlineClientManager & InClientManager,FMuteStateManager & InMuteManager)
```

AST · строки 28–41

```
33 Инициализирует — : SyncClient(InSyncClient) , ClientManager(InClientManager) , MuteManager(InMuteManager)
37 Вызывает SyncClient.GetTransactionBridge()->RegisterTransactionFilter( Private::GetFilterName(), FOnFilterTransactionDelegate::CreateRaw(this, &FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication) )
```

<a id="sym-138135"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::~FPreventReplicatedPropertyTransaction

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.cpp, строка 43 · function

```
UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::~FPreventReplicatedPropertyTransaction()
```

AST · строки 43–46

```
45 Вызывает SyncClient.GetTransactionBridge()->UnregisterTransactionFilter(Private::GetFilterName())
```

<a id="sym-138136"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.cpp, строка 48 · function

```
ETransactionFilterResult UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 48–88

```
50 Если (CVarAllowTransactionsOnReplicatedProperties.GetValueOnAnyThread())
52   Возвращает ETransactionFilterResult::UseDefault
57 Объявляет — const bool bIsMuted = MuteManager.GetSynchronizer().IsMuted(FilterArgs.ObjectToFilter);
59 Объявляет — const TArray<FName>& Properties = FilterArgs.TransactionEvent.GetChangedProperties();
62 Объявляет — const bool bOnlyHasReplicatedProperties = !bIsMuted && !Properties.IsEmpty() && Algo::AllOf(Properties, [this, &FilterArgs](const FName& RootProperty) { const FGlobalAuthorityCache& AuthorityCache = ClientManager.GetAuthorityCache(); const TOptional<FGuid> AuthoringClient = AuthorityCache.GetClientWithAuthorityOverProperty(FilterArgs.ObjectToFilter, { RootProperty }); const bool bHasAuthoringClient = AuthoringClient.IsSet(); const bool bIsLocalClient = bHasAuthoringClient && *AuthoringClient == ClientManager.GetLocalClient().GetEndpointId(); if (bIsLocalClient) { const IConcertClientReplicationManager* ReplicationManager = SyncClient.GetReplicationManager(); check(ReplicationManager); // Just because a client has authority, it does not mean they're replicating.
				// Replication is only happening when a client also has sync control.
				// Since we only query sync control of the local client, we only know for our local client whether it has sync control...
				const FGuid ClientStreamId = ClientManager.GetLocalClient().GetStreamSynchronizer().GetStreamId();
				return ReplicationManager->HasSyncControl({ ClientStreamId, FilterArgs.ObjectToFilter});
			}
			// ... and for remote clients we'll just assume they're replicating when they have authority. return bHasAuthoringClient; });
85 Возвращает bOnlyHasReplicatedProperties ? ETransactionFilterResult::ExcludeObject : ETransactionFilterResult::UseDefault
```

<a id="sym-138137"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication::__anonbcdad7810102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.cpp, строка 63 · function

```
UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication::__anonbcdad7810102(const FName& RootProperty)
```

Лямбда AST · строки 63–81

```
62 Захват лямбды — [this, &FilterArgs]
64 Объявляет — const FGlobalAuthorityCache& AuthorityCache = ClientManager.GetAuthorityCache();
65 Объявляет — const TOptional<FGuid> AuthoringClient = AuthorityCache.GetClientWithAuthorityOverProperty(FilterArgs.ObjectToFilter, { RootProperty });
66 Объявляет — const bool bHasAuthoringClient = AuthoringClient.IsSet();
67 Объявляет — const bool bIsLocalClient = bHasAuthoringClient && *AuthoringClient == ClientManager.GetLocalClient().GetEndpointId();
68 Если (bIsLocalClient)
70   Объявляет — const IConcertClientReplicationManager* ReplicationManager = SyncClient.GetReplicationManager();
71   Вызывает check(ReplicationManager)
76   Объявляет — const FGuid ClientStreamId = ClientManager.GetLocalClient().GetStreamSynchronizer().GetStreamId();
77   Возвращает ReplicationManager->HasSyncControl({ ClientStreamId, FilterArgs.ObjectToFilter})
80 Возвращает bHasAuthoringClient
```

<a id="sym-138138"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FPreventReplicatedPropertyTransaction

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.h, строка 24 · prototype

```
UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FPreventReplicatedPropertyTransaction(IConcertSyncClient & InSyncClient UE_LIFETIMEBOUND,FOnlineClientManager & InClientManager UE_LIFETIMEBOUND,FMuteStateManager & InMuteManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138139"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::~FPreventReplicatedPropertyTransaction

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.h, строка 29 · prototype

```
UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::~FPreventReplicatedPropertyTransaction()
```

[Разбор связанной реализации](symbols-0139.md#sym-138135)

<a id="sym-138140"></a>

## UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PreventReplicatedPropertyTransaction.h, строка 41 · prototype

```
ETransactionFilterResult UE::MultiUserClient::Replication::FPreventReplicatedPropertyTransaction::FilterTransactionAffectedByReplication(const FConcertTransactionFilterArgs & FilterArgs)
```

[Разбор связанной реализации](symbols-0139.md#sym-138136)

<a id="sym-138141"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::FAutoPropertyOwnershipTaker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::FAutoPropertyOwnershipTaker(FUserPropertySelector & InPropertySelector,FLocalClient & InLocalClient,FGlobalAuthorityCache & InReplicationCache)
```

AST · строки 11–22

```
16 Инициализирует — : PropertySelector(InPropertySelector) , LocalClient(InLocalClient) , ReplicationCache(InReplicationCache)
20 Вызывает PropertySelector.OnPropertiesAddedByUser().AddRaw(this, &FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser)
21 Вызывает PropertySelector.OnPropertiesRemovedByUser().AddRaw(this, &FAutoPropertyOwnershipTaker::OnPropertiesRemovedByUser)
```

<a id="sym-138142"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::~FAutoPropertyOwnershipTaker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 24 · function

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::~FAutoPropertyOwnershipTaker()
```

AST · строки 24–28

```
26 Вызывает PropertySelector.OnPropertiesAddedByUser().RemoveAll(this)
27 Вызывает PropertySelector.OnPropertiesRemovedByUser().RemoveAll(this)
```

<a id="sym-138143"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 30 · function

```
void UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser(UObject * Object,TArrayView<const FConcertPropertyChain> Properties) const
```

AST · строки 30–44

```
32 Объявляет — TArray<FConcertPropertyChain> AddedProperties;
33 Вызывает Algo::TransformIf(Properties, AddedProperties, [this, Object](const FConcertPropertyChain& Property){ return !ReplicationCache.IsPropertyReferencedByAnyClientStream(Object, Property); }, [](const FConcertPropertyChain& Property){ return Property; } )
38 Если (!AddedProperties.IsEmpty())
40   Объявляет — const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel>& EditModel = LocalClient.GetClientEditModel();
41   Вызывает EditModel->AddObjects({ Object })
42   Вызывает EditModel->AddProperties(Object, AddedProperties)
```

<a id="sym-138144"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser::__anon839b35230102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 34 · function

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser::__anon839b35230102(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this, Object]
34 Возвращает !ReplicationCache.IsPropertyReferencedByAnyClientStream(Object, Property)
```

<a id="sym-138145"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser::__anon839b35230202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 35 · function

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser::__anon839b35230202(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает Property
```

<a id="sym-138146"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesRemovedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.cpp, строка 46 · function

```
void UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesRemovedByUser(UObject * Object,TArrayView<const FConcertPropertyChain> Properties) const
```

AST · строки 46–50

```
48 Объявляет — const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel>& EditModel = LocalClient.GetClientEditModel();
49 Вызывает EditModel->RemoveProperties(Object, Properties)
```

<a id="sym-138147"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::FAutoPropertyOwnershipTaker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::FAutoPropertyOwnershipTaker(FUserPropertySelector & InPropertySelector UE_LIFETIMEBOUND,FLocalClient & InLocalClient UE_LIFETIMEBOUND,FGlobalAuthorityCache & InReplicationCache UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138148"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::~FAutoPropertyOwnershipTaker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.h, строка 28 · prototype

```
UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::~FAutoPropertyOwnershipTaker()
```

[Разбор связанной реализации](symbols-0139.md#sym-138142)

<a id="sym-138149"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesAddedByUser(UObject * Object,TArrayView<const FConcertPropertyChain> Properties) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138143)

<a id="sym-138150"></a>

## UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesRemovedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/AutoPropertyOwnershipTaker.h, строка 40 · prototype

```
void UE::MultiUserClient::Replication::FAutoPropertyOwnershipTaker::OnPropertiesRemovedByUser(UObject * Object,TArrayView<const FConcertPropertyChain> ConcertPropertyChains) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138146)

<a id="sym-138151"></a>

## UE::MultiUserClient::Replication::Private::FUserPropertySource::FUserPropertySource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 19 · function

```
UE::MultiUserClient::Replication::Private::FUserPropertySource::FUserPropertySource(FSoftObjectPath Object,const ConcertSharedSlate::IReplicationStreamModel & InUserSelection UE_LIFETIMEBOUND,const FOnlineClientManager & InClientManager UE_LIFETIMEBOUND)
```

AST · строки 19–27

```
24 Инициализирует — : Object(MoveTemp(Object)) , UserSelection(InUserSelection) , ClientManager(InClientManager)
27 Пустое тело функции.
```

<a id="sym-138152"></a>

## UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 30 · function

```
void UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties(TFunctionRef<EBreakBehavior (const ConcertSharedSlate::FPropertyInfo & Property)> Delegate) const
```

AST · строки 30–83

```
33 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
34 Вызывает UserSelection.ForEachProperty(Object, [&Delegate, &BreakBehavior](const FConcertPropertyChain& Property) { BreakBehavior = Delegate(ConcertSharedSlate::FPropertyInfo(Property)); return BreakBehavior; })
39 Если (BreakBehavior == EBreakBehavior::Break)
41   Завершает вызов без значения
47 Операция — using FHash = uint32;
48 Операция — using FPropertyPtrArray = TArray<const FConcertPropertyChain*, TInlineAllocator<4>>;
49 Объявляет — TMap<FHash, FPropertyPtrArray, TInlineSetAllocator<512>> VisitedProperties;
51 Вызывает ClientManager.ForEachClient([this, &Delegate, &VisitedProperties](const FOnlineClient& Client) { const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetStreamSynchronizer() .GetServerState() .ReplicatedObjects.Find(Object); if (!ObjectInfo) { return EBreakBehavior::Continue; } for (const FConcertPropertyChain& PropertyChain : ObjectInfo->PropertySelection.ReplicatedProperties) { const FHash Hash = GetTypeHash(PropertyChain); FPropertyPtrArray& PropertyArray = VisitedProperties.FindOrAdd(Hash); const bool bListedByOtherStream = PropertyArray.ContainsByPredicate([&PropertyChain](const FConcertPropertyChain* Visited){ return PropertyChain == *Visited; }); // Properties should not be listed multiple times const bool bAlreadyListed = bListedByOtherStream || UserSelection.ContainsProperties(Object, { PropertyChain }); if (bAlreadyListed) { continue; } if (Delegate(ConcertSharedSlate::FPropertyInfo(PropertyChain)) == EBreakBehavior::Break) { return EBreakBehavior::Break; } PropertyArray.Add(&PropertyChain); } return EBreakBehavior::Continue; })
```

<a id="sym-138153"></a>

## UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 35 · function

```
UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0102(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [&Delegate, &BreakBehavior]
36 Записывает в BreakBehavior значение Delegate(ConcertSharedSlate::FPropertyInfo(Property))
37 Возвращает BreakBehavior
```

<a id="sym-138154"></a>

## UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 52 · function

```
UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0202(const FOnlineClient& Client)
```

Лямбда AST · строки 52–82

```
51 Захват лямбды — [this, &Delegate, &VisitedProperties]
53 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetStreamSynchronizer() .GetServerState() .ReplicatedObjects.Find(Object);
56 Если (!ObjectInfo)
58   Возвращает EBreakBehavior::Continue
61 Перебор — for (const FConcertPropertyChain& PropertyChain : ObjectInfo->PropertySelection.ReplicatedProperties)
63   Объявляет — const FHash Hash = GetTypeHash(PropertyChain);
64   Объявляет — FPropertyPtrArray& PropertyArray = VisitedProperties.FindOrAdd(Hash);
65   Объявляет — const bool bListedByOtherStream = PropertyArray.ContainsByPredicate([&PropertyChain](const FConcertPropertyChain* Visited){ return PropertyChain == *Visited; });
68   Объявляет — const bool bAlreadyListed = bListedByOtherStream || UserSelection.ContainsProperties(Object, { PropertyChain });
70   Если (bAlreadyListed)
72     Переходит к следующей итерации — continue;
75   Если (Delegate(ConcertSharedSlate::FPropertyInfo(PropertyChain)) == EBreakBehavior::Break)
77     Возвращает EBreakBehavior::Break
79   Вызывает PropertyArray.Add(&PropertyChain)
81 Возвращает EBreakBehavior::Continue
```

<a id="sym-138155"></a>

## UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0202::__anon12c6370a0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 65 · function

```
UE::MultiUserClient::Replication::Private::FUserPropertySource::EnumerateProperties::__anon12c6370a0202::__anon12c6370a0302(const FConcertPropertyChain* Visited)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [&PropertyChain]
65 Возвращает PropertyChain == *Visited
```

<a id="sym-138156"></a>

## UE::MultiUserClient::Replication::FUserPropertySelectionSource::FUserPropertySelectionSource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 98 · function

```
UE::MultiUserClient::Replication::FUserPropertySelectionSource::FUserPropertySelectionSource(const ConcertSharedSlate::IReplicationStreamModel & InUserSelection,const FOnlineClientManager & InClientManager)
```

AST · строки 98–104

```
102 Инициализирует — : UserSelection(InUserSelection) , ClientManager(InClientManager)
104 Пустое тело функции.
```

<a id="sym-138157"></a>

## UE::MultiUserClient::Replication::FUserPropertySelectionSource::ProcessPropertySource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.cpp, строка 106 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelectionSource::ProcessPropertySource(const ConcertSharedSlate::FPropertySourceContext & Context,TFunctionRef<void (const ConcertSharedSlate::IPropertySource & Model)> Processor) const
```

AST · строки 106–113

```
111 Объявляет — const Private::FUserPropertySource UserPropertySource(Context.Object.GetUniqueID(), UserSelection, ClientManager);
112 Вызывает Processor(UserPropertySource)
```

<a id="sym-138158"></a>

## UE::MultiUserClient::Replication::FUserPropertySelectionSource::FUserPropertySelectionSource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.h, строка 27 · prototype

```
UE::MultiUserClient::Replication::FUserPropertySelectionSource::FUserPropertySelectionSource(const ConcertSharedSlate::IReplicationStreamModel & InUserSelection UE_LIFETIMEBOUND,const FOnlineClientManager & InClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138159"></a>

## UE::MultiUserClient::Replication::FUserPropertySelectionSource::ProcessPropertySource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelectionSource.h, строка 33 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelectionSource::ProcessPropertySource(const ConcertSharedSlate::FPropertySourceContext & Context,TFunctionRef<void (const ConcertSharedSlate::IPropertySource & Model)> Processor) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138157)

Комментарий исходника

```
~ Begin IPropertySourceProcessor Interface
```

<a id="sym-138160"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 19 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector(FOnlineClientManager & InOnlineClientManager,FOfflineClientManager & InOfflineClientManger)
```

AST · строки 19–44

```
23 Инициализирует — : OnlineClientManager(InOnlineClientManager) , OfflineClientManager(InOfflineClientManger) , PropertySelection(NewObject<UMultiUserReplicationStream>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)) , SelectionEditModel(ConcertSharedSlate::CreateBaseStreamModel(PropertySelection->MakeReplicationMapGetterAttribute())) , PropertyProcessor(MakeShared<FUserPropertySelectionSource>(*SelectionEditModel, InOnlineClientManager))
29 Вызывает OnlineClientManager.OnPostRemoteClientAdded().AddRaw(this, &FUserPropertySelector::OnClientAdded)
30 Вызывает OnlineClientManager.ForEachClient([this](FOnlineClient& Client) { RegisterOnlineClient(Client); return EBreakBehavior::Continue; })
36 Вызывает OfflineClientManager.OnPostClientAdded().AddRaw(this, &FUserPropertySelector::RegisterOfflineClient)
37 Вызывает OfflineClientManager.ForEachClient([this](FOfflineClient& Client) { RegisterOfflineClient(Client); return EBreakBehavior::Continue; })
43 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FUserPropertySelector::OnObjectTransacted)
```

<a id="sym-138161"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector::__anon3c3ea4940102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 31 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector::__anon3c3ea4940102(FOnlineClient& Client)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [this]
32 Вызывает RegisterOnlineClient(Client)
33 Возвращает EBreakBehavior::Continue
```

<a id="sym-138162"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector::__anon3c3ea4940202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 38 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector::__anon3c3ea4940202(FOfflineClient& Client)
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [this]
39 Вызывает RegisterOfflineClient(Client)
40 Возвращает EBreakBehavior::Continue
```

<a id="sym-138163"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 46 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector()
```

AST · строки 46–63

```
48 Вызывает OnlineClientManager.OnPostRemoteClientAdded().RemoveAll(this)
49 Вызывает OnlineClientManager.ForEachClient([this](FOnlineClient& Client) { Client.GetStreamSynchronizer().OnServerStreamChanged().RemoveAll(this); return EBreakBehavior::Continue; })
55 Вызывает OfflineClientManager.OnPostClientAdded().RemoveAll(this)
56 Вызывает OfflineClientManager.ForEachClient([this](FOfflineClient& Client) { Client.OnStreamPredictionChanged().RemoveAll(this); return EBreakBehavior::Continue; })
62 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-138164"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector::__anon3c3ea4940302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 50 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector::__anon3c3ea4940302(FOnlineClient& Client)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [this]
51 Вызывает Client.GetStreamSynchronizer().OnServerStreamChanged().RemoveAll(this)
52 Возвращает EBreakBehavior::Continue
```

<a id="sym-138165"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector::__anon3c3ea4940402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 57 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::~FUserPropertySelector::__anon3c3ea4940402(FOfflineClient& Client)
```

Лямбда AST · строки 57–60

```
56 Захват лямбды — [this]
58 Вызывает Client.OnStreamPredictionChanged().RemoveAll(this)
59 Возвращает EBreakBehavior::Continue
```

<a id="sym-138166"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::AddUserSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 65 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::AddUserSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 65–72

```
67 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedProperties", "Select replicated property"));
68 Вызывает PropertySelection->Modify()
70 Вызывает InternalAddSelectedProperties(Object, Properties)
71 Вызывает OnPropertiesAddedByUserDelegate.Broadcast(Object, Properties)
```

<a id="sym-138167"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RemoveUserSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 74 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RemoveUserSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 74–81

```
76 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSelectedProperties", "Deselect replicated property"));
77 Вызывает PropertySelection->Modify()
79 Вызывает InternalRemoveSelectedProperties(Object, Properties)
80 Вызывает OnPropertiesRemovedByUserDelegate.Broadcast(Object, Properties)
```

<a id="sym-138168"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::IsPropertySelected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 83 · function

```
bool UE::MultiUserClient::Replication::FUserPropertySelector::IsPropertySelected(const FSoftObjectPath & Object,const FConcertPropertyChain & Property) const
```

AST · строки 83–87

```
85 Возвращает OnlineClientManager.GetAuthorityCache().IsPropertyReferencedByAnyClientStream(Object, Property) || SelectionEditModel->HasProperty(Object, Property)
```

<a id="sym-138169"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::GetPropertySourceProcessor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 89 · function

```
TSharedRef<ConcertSharedSlate::IPropertySourceProcessor> UE::MultiUserClient::Replication::FUserPropertySelector::GetPropertySourceProcessor() const
```

AST · строки 89–92

```
91 Возвращает PropertyProcessor
```

<a id="sym-138170"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 94 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами PropertySelection. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Collector.AddReferencedObject(PropertySelection)
```

<a id="sym-138171"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 99 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnClientAdded(FRemoteClient & Client)
```

Передаёт управление RegisterOnlineClient с аргументами Client. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает RegisterOnlineClient(Client)
```

<a id="sym-138172"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 104 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOnlineClient(FOnlineClient & Client)
```

AST · строки 104–110

```
106 Объявляет — IClientStreamSynchronizer& StreamSynchronizer = Client.GetStreamSynchronizer();
107 Вызывает TrackProperties(StreamSynchronizer.GetServerState())
109 Вызывает StreamSynchronizer.OnServerStreamChanged().AddRaw(this, &FUserPropertySelector::OnOnlineClientContentChanged, Client.GetEndpointId())
```

<a id="sym-138173"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 112 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOfflineClient(FOfflineClient & Client)
```

AST · строки 112–118

```
114 Вызывает TrackProperties(Client.GetPredictedStream().ReplicationMap)
116 Объявляет — const TNonNullPtr<const FOfflineClient>& NonNullClient = &Client;
117 Вызывает Client.OnStreamPredictionChanged().AddRaw(this, &FUserPropertySelector::OnOfflineClientContentChanged, NonNullClient)
```

<a id="sym-138174"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnOnlineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 120 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnOnlineClientContentChanged(const FGuid ClientId)
```

AST · строки 120–127

```
122 Объявляет — const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId);
123 Если (ensure(Client))
125   Вызывает TrackProperties(Client->GetStreamSynchronizer().GetServerState())
```

<a id="sym-138175"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 129 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnOfflineClientContentChanged(const TNonNullPtr<const FOfflineClient> Client)
```

AST · строки 129–132

```
131 Вызывает TrackProperties(Client->GetPredictedStream().ReplicationMap)
```

<a id="sym-138176"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::TrackProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 134 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::TrackProperties(const FConcertObjectReplicationMap & ReplicationMap)
```

AST · строки 134–151

```
136 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : ReplicationMap.ReplicatedObjects)
138   Объявляет — UObject* Object = Pair.Key.ResolveObject();
140   Если (!Object)
142     Переходит к следующей итерации — continue;
145   Перебор — for (const FConcertPropertyChain& Property : Pair.Value.PropertySelection.ReplicatedProperties)
148     Вызывает InternalAddSelectedProperties(Object, { Property })
```

<a id="sym-138177"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnObjectTransacted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 153 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent &) const
```

AST · строки 153–160

```
155 Если (Object == PropertySelection)
158   Вызывает OnPropertySelectionChangedDelegate.Broadcast()
```

<a id="sym-138178"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::InternalAddSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 162 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::InternalAddSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 162–168

```
164 Вызывает SelectionEditModel->AddObjects({ Object })
165 Вызывает SelectionEditModel->AddProperties({ Object }, Properties)
167 Вызывает OnPropertySelectionChangedDelegate.Broadcast()
```

<a id="sym-138179"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::InternalRemoveSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.cpp, строка 170 · function

```
void UE::MultiUserClient::Replication::FUserPropertySelector::InternalRemoveSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

AST · строки 170–182

```
172 Вызывает SelectionEditModel->RemoveProperties({ Object }, Properties)
173 Если (!SelectionEditModel->HasAnyPropertyAssigned(Object))
175   Вызывает SelectionEditModel->RemoveObjects({ Object })
178 Объявляет — const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> ClientEditModel = OnlineClientManager.GetLocalClient().GetClientEditModel();
179 Вызывает ClientEditModel->RemoveProperties({ Object }, Properties)
181 Вызывает OnPropertySelectionChangedDelegate.Broadcast()
```

<a id="sym-138180"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 46 · prototype

```
UE::MultiUserClient::Replication::FUserPropertySelector::FUserPropertySelector(FOnlineClientManager & InOnlineClientManager UE_LIFETIMEBOUND,FOfflineClientManager & InOfflineClientManger UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138181"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::AddUserSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 53 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::AddUserSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0139.md#sym-138166)

Комментарий исходника

```
Add Properties to the user's selection for Object. These properties were purposefully selected added by the user.
```

<a id="sym-138182"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RemoveUserSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 55 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RemoveUserSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0139.md#sym-138167)

Комментарий исходника

```
Removes Properties from the user's selection for Object. These properties were purposefully selected added by the user.
```

<a id="sym-138183"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::IsPropertySelected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 57 · prototype

```
bool UE::MultiUserClient::Replication::FUserPropertySelector::IsPropertySelected(const FSoftObjectPath & Object,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138168)

Комментарий исходника

```
@return Whether Property is selected for Object.
```

<a id="sym-138184"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::GetPropertySourceProcessor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 59 · prototype

```
TSharedRef<ConcertSharedSlate::IPropertySourceProcessor> UE::MultiUserClient::Replication::FUserPropertySelector::GetPropertySourceProcessor() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138169)

<a id="sym-138185"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 61 · function

```
UE::MultiUserClient::Replication::FUserPropertySelector::DECLARE_MULTICAST_DELEGATE(FOnPropertySelectionChanged)
```

Границы Ctags · строки 61–63

```
63 Возвращает OnPropertySelectionChangedDelegate
```

<a id="sym-138186"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 65 · prototype

```
UE::MultiUserClient::Replication::FUserPropertySelector::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPropertiesChangedByUser,UObject *,TConstArrayView<FConcertPropertyChain>)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertiesChangedByUser,UObject *,TConstArrayView<FConcertPropertyChain>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-138187"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnPropertiesAddedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 67 · function

```
FOnPropertiesChangedByUser & UE::MultiUserClient::Replication::FUserPropertySelector::OnPropertiesAddedByUser()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnPropertiesAddedByUserDelegate
```

<a id="sym-138188"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnPropertiesRemovedByUser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 69 · function

```
FOnPropertiesChangedByUser & UE::MultiUserClient::Replication::FUserPropertySelector::OnPropertiesRemovedByUser()
```

Границы Ctags · строки 69–69

```
69 Возвращает OnPropertiesRemovedByUserDelegate
```

<a id="sym-138189"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 72 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0139.md#sym-138170)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-138190"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::GetReferencerName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 73 · function

```
FString UE::MultiUserClient::Replication::FUserPropertySelector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FUserPropertySelector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает TEXT("FUserPropertySelector")
```

<a id="sym-138191"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 102 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnClientAdded(FRemoteClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138171)

Комментарий исходника

```
Called when a remote client joins.
```

<a id="sym-138192"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 104 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOnlineClient(FOnlineClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138172)

Комментарий исходника

```
Ensures that whenever the client's server state changes, its properties are tracked as user selected.
```

<a id="sym-138193"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 105 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::RegisterOfflineClient(FOfflineClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138173)

<a id="sym-138194"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnOnlineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 108 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnOnlineClientContentChanged(const FGuid ClientId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138174)

Комментарий исходника

```
Tracks all properties of the client as user selected.
```

<a id="sym-138195"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 110 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnOfflineClientContentChanged(const TNonNullPtr<const FOfflineClient> Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138175)

Комментарий исходника

```
Tracks all properties the offline client will get upon rejoining as user selected.
```

<a id="sym-138196"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::TrackProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 112 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::TrackProperties(const FConcertObjectReplicationMap & ReplicationMap)
```

[Разбор связанной реализации](symbols-0139.md#sym-138176)

Комментарий исходника

```
Adds all properties in the replication map as user selected.
```

<a id="sym-138197"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::OnObjectTransacted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 115 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent &) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138177)

Комментарий исходника

```
If PropertySelection is transacted, broadcast OnPropertySelectionChangedDelegate.
```

<a id="sym-138198"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::InternalAddSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 117 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::InternalAddSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0139.md#sym-138178)

<a id="sym-138199"></a>

## UE::MultiUserClient::Replication::FUserPropertySelector::InternalRemoveSelectedProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/PropertySelection/UserPropertySelector.h, строка 118 · prototype

```
void UE::MultiUserClient::Replication::FUserPropertySelector::InternalRemoveSelectedProperties(UObject * Object,TConstArrayView<FConcertPropertyChain> Properties)
```

[Разбор связанной реализации](symbols-0139.md#sym-138179)

<a id="sym-138200"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::FMuteStateQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.cpp, строка 10 · function

```
UE::MultiUserClient::Replication::FMuteStateQueryService::FMuteStateQueryService(TWeakPtr<FToken> InToken,const IConcertSyncClient & InOwningClient)
```

AST · строки 10–13

```
11 Инициализирует — : Token(MoveTemp(InToken)) , OwningClient(InOwningClient)
13 Пустое тело функции.
```

<a id="sym-138201"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.cpp, строка 15 · function

```
void UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent()
```

AST · строки 15–34

```
18 Объявляет — IConcertClientReplicationManager* ReplicationManager = OwningClient.GetReplicationManager();
19 Если (!OnMuteStateQueriedDelegate.IsBound() || !ensure(ReplicationManager))
21   Завершает вызов без значения
25 Вызывает ReplicationManager->QueryMuteState() .Next([this, WeakToken = Token](FConcertReplication_QueryMuteState_Response&& Response) { // If WeakToken is not valid, our this pointer has been destroyed (there's currently no API for cancelling started requests). if (WeakToken.IsValid()) { OnMuteStateQueriedDelegate.Broadcast(Response); } })
```

<a id="sym-138202"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent::__anonaa638f7d0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent::__anonaa638f7d0102(FConcertReplication_QueryMuteState_Response&& Response)
```

Лямбда AST · строки 27–33

```
26 Захват лямбды — [this, WeakToken = Token]
29 Если (WeakToken.IsValid())
31   Вызывает OnMuteStateQueriedDelegate.Broadcast(Response)
```

<a id="sym-138203"></a>

## UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.h, строка 17 · prototype

```
UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMuteStateQueried,const FConcertReplication_QueryMuteState_Response & NewMuteState)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMuteStateQueried,const FConcertReplication_QueryMuteState_Response & NewMuteState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138204"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::FMuteStateQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.h, строка 29 · prototype

```
UE::MultiUserClient::Replication::FMuteStateQueryService::FMuteStateQueryService(TWeakPtr<FToken> InToken,const IConcertSyncClient & InOwningClient UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InToken Used to check whether this instance was destroyed after a response is received.
@param InOwningClient The client through which queries are made. The caller ensures it outlasts the constructed instance.
```

<a id="sym-138205"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::RequestInstantRefresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.h, строка 32 · function

```
void UE::MultiUserClient::Replication::FMuteStateQueryService::RequestInstantRefresh()
```

Передаёт управление SendQueryEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает SendQueryEvent()
```

<a id="sym-138206"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::OnMuteStateQueried

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.h, строка 34 · function

```
FOnMuteStateQueried & UE::MultiUserClient::Replication::FMuteStateQueryService::OnMuteStateQueried()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnMuteStateQueriedDelegate
```

<a id="sym-138207"></a>

## UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/MuteStateQueryService.h, строка 53 · prototype

```
void UE::MultiUserClient::Replication::FMuteStateQueryService::SendQueryEvent()
```

[Разбор связанной реализации](symbols-0139.md#sym-138201)

Комментарий исходника

```
Queries the server for the client's current state.
```

<a id="sym-138208"></a>

## UE::MultiUserClient::Replication::__anon8e9716530102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.cpp, строка 13 · function

```
UE::MultiUserClient::Replication::__anon8e9716530102(float)
```

Лямбда AST · строки 13–16

```
12 Захват лямбды — [this]
14 Вызывает Tick()
15 Возвращает true
```

<a id="sym-138209"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::FRegularQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.cpp, строка 7 · function

```
UE::MultiUserClient::Replication::FRegularQueryService::FRegularQueryService(const IConcertSyncClient & InOwningClient,float InInterval)
```

AST · строки 7–19

```
8 Инициализирует — : OwningClient(InOwningClient) , TickerDelegateHandle(FTSTicker::GetCoreTicker().AddTicker( TEXT("Multi-User Replication Query"), InInterval, [this](float) { Tick(); return true; })) , StreamAndAuthorityQueryService(Token, OwningClient) , MuteStateQueryService(Token, OwningClient)
19 Пустое тело функции.
```

<a id="sym-138210"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::~FRegularQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.cpp, строка 21 · function

```
UE::MultiUserClient::Replication::FRegularQueryService::~FRegularQueryService()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FTSTicker::RemoveTicker(TickerDelegateHandle)
```

<a id="sym-138211"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.cpp, строка 26 · function

```
void UE::MultiUserClient::Replication::FRegularQueryService::Tick()
```

AST · строки 26–30

```
28 Вызывает StreamAndAuthorityQueryService.SendQueryEvent()
29 Вызывает MuteStateQueryService.SendQueryEvent()
```

<a id="sym-138212"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::FRegularQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.h, строка 29 · prototype

```
UE::MultiUserClient::Replication::FRegularQueryService::FRegularQueryService(const IConcertSyncClient & InOwningClient UE_LIFETIMEBOUND,float InInterval=1.f)
```

Комментарий исходника

```
@param InOwningClient The client through which queries are made. The caller ensures it outlasts the constructed instance.
@param InInterval The interval at which queries are to be made.
```

<a id="sym-138213"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::~FRegularQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::FRegularQueryService::~FRegularQueryService()
```

[Разбор связанной реализации](symbols-0139.md#sym-138210)

<a id="sym-138214"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::GetStreamAndAuthorityQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.h, строка 33 · function

```
FStreamAndAuthorityQueryService & UE::MultiUserClient::Replication::FRegularQueryService::GetStreamAndAuthorityQueryService()
```

Границы Ctags · строки 33–33

```
33 Возвращает StreamAndAuthorityQueryService
```

<a id="sym-138215"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::GetMuteStateQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.h, строка 35 · function

```
FMuteStateQueryService & UE::MultiUserClient::Replication::FRegularQueryService::GetMuteStateQueryService()
```

Границы Ctags · строки 35–35

```
35 Возвращает MuteStateQueryService
```

<a id="sym-138216"></a>

## UE::MultiUserClient::Replication::FRegularQueryService::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/RegularQueryService.h, строка 59 · prototype

```
void UE::MultiUserClient::Replication::FRegularQueryService::Tick()
```

[Разбор связанной реализации](symbols-0139.md#sym-138211)

Комментарий исходника

```
Ticks the sub-services when it is time to send a new request.
```

<a id="sym-138217"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::FStreamAndAuthorityQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::FStreamAndAuthorityQueryService(TWeakPtr<FToken> InToken,const IConcertSyncClient & InOwningClient)
```

AST · строки 12–15

```
13 Инициализирует — : Token(MoveTemp(InToken)) , OwningClient(InOwningClient)
15 Пустое тело функции.
```

<a id="sym-138218"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 17 · function

```
FDelegateHandle UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery(const FGuid & EndpointId,FStreamQueryDelegate Delegate)
```

AST · строки 17–26

```
19 Объявляет — FStreamQueryInfo& Info = StreamQueryInfos.FindOrAdd(EndpointId);
20 Объявляет — const FDelegateHandle DelegateHandle = Info.Delegate.AddLambda([Delegate = MoveTemp(Delegate)](const TArray<FConcertBaseStreamInfo>& Descriptions) { Delegate.Execute(Descriptions); });
24 Вызывает Info.Handles.Add(DelegateHandle)
25 Возвращает DelegateHandle
```

<a id="sym-138219"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery::__anonf76521c90102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 21 · function

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery::__anonf76521c90102(const TArray<FConcertBaseStreamInfo>& Descriptions)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [Delegate = MoveTemp(Delegate)]
22 Вызывает Delegate.Execute(Descriptions)
```

<a id="sym-138220"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 28 · function

```
FDelegateHandle UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery(const FGuid & EndpointId,FAuthorityQueryDelegate Delegate)
```

AST · строки 28–37

```
30 Объявляет — FAuthorityQueryInfo& Info = AuthorityQueryInfos.FindOrAdd(EndpointId);
31 Объявляет — const FDelegateHandle DelegateHandle = Info.Delegate.AddLambda([Delegate = MoveTemp(Delegate)](const TArray<FConcertAuthorityClientInfo>& Infos) { Delegate.Execute(Infos); });
35 Вызывает Info.Handles.Add(DelegateHandle)
36 Возвращает DelegateHandle
```

<a id="sym-138221"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery::__anonf76521c90202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 32 · function

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery::__anonf76521c90202(const TArray<FConcertAuthorityClientInfo>& Infos)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [Delegate = MoveTemp(Delegate)]
33 Вызывает Delegate.Execute(Infos)
```

<a id="sym-138222"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 39 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterStreamQuery(const FDelegateHandle & Handle)
```

AST · строки 39–60

```
41 Цикл — for (auto StreamIt = StreamQueryInfos.CreateIterator(); StreamIt; ++StreamIt)
43   Объявляет — FStreamQueryInfo& Info = StreamIt->Value;
44   Если (Info.Handles.Contains(Handle))
46     Вызывает Info.Handles.Remove(Handle)
47     Вызывает Info.Delegate.Remove(Handle)
52     Если (!bIsHandlingQueryResponse && Info.Handles.IsEmpty())
54       Вызывает StreamIt.RemoveCurrent()
57     Завершает вызов без значения
```

<a id="sym-138223"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 62 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterAuthorityQuery(const FDelegateHandle & Handle)
```

AST · строки 62–83

```
64 Цикл — for (auto AuthorityIt = AuthorityQueryInfos.CreateIterator(); AuthorityIt; ++AuthorityIt)
66   Объявляет — FAuthorityQueryInfo& Info = AuthorityIt->Value;
67   Если (Info.Handles.Contains(Handle))
69     Вызывает Info.Handles.Remove(Handle)
70     Вызывает Info.Delegate.Remove(Handle)
75     Если (!bIsHandlingQueryResponse && Info.Handles.IsEmpty())
77       Вызывает AuthorityIt.RemoveCurrent()
80     Завершает вызов без значения
```

<a id="sym-138224"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 85 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent()
```

AST · строки 85–109

```
87 Объявляет — IConcertClientReplicationManager* ReplicationManager = OwningClient.GetReplicationManager();
88 Если (!ensure(ReplicationManager))
90   Завершает вызов без значения
93 Объявляет — FConcertReplication_QueryReplicationInfo_Request Request;
94 Вызывает BuildStreamRequest(Request)
95 Вызывает BuildAuthorityRequest(Request)
97 Если (!Request.ClientEndpointIds.IsEmpty())
99   Вызывает ReplicationManager->QueryClientInfo({ Request }) .Next([this, WeakToken = Token](FConcertReplication_QueryReplicationInfo_Response&& Response) { const bool bCanProcessRequest = WeakToken.Pin().IsValid(); if (bCanProcessRequest) { HandleQueryResponse(Response); } })
```

<a id="sym-138225"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent::__anonf76521c90302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 101 · function

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent::__anonf76521c90302(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 101–107

```
100 Захват лямбды — [this, WeakToken = Token]
102 Объявляет — const bool bCanProcessRequest = WeakToken.Pin().IsValid();
103 Если (bCanProcessRequest)
105   Вызывает HandleQueryResponse(Response)
```

<a id="sym-138226"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildStreamRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 111 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildStreamRequest(FConcertReplication_QueryReplicationInfo_Request & Request) const
```

AST · строки 111–124

```
113 Если (StreamQueryInfos.IsEmpty())
115   Обновляет Request.QueryFlags операцией |= с EConcertQueryClientStreamFlags::SkipStreamInfo
117 Иначе
119   Перебор — for (const TPair<FGuid, FStreamQueryInfo>& Query : StreamQueryInfos)
121     Вызывает Request.ClientEndpointIds.Add(Query.Key)
```

<a id="sym-138227"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildAuthorityRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 126 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildAuthorityRequest(FConcertReplication_QueryReplicationInfo_Request & Request) const
```

AST · строки 126–139

```
128 Если (AuthorityQueryInfos.IsEmpty())
130   Обновляет Request.QueryFlags операцией |= с EConcertQueryClientStreamFlags::SkipAuthority
132 Иначе
134   Перебор — for (const TPair<FGuid, FAuthorityQueryInfo>& Query : AuthorityQueryInfos)
136     Вызывает Request.ClientEndpointIds.Add(Query.Key)
```

<a id="sym-138228"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::HandleQueryResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 141 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::HandleQueryResponse(const FConcertReplication_QueryReplicationInfo_Response & Response)
```

AST · строки 141–166

```
145 Объявляет — TGuardValue<bool> Guard(bIsHandlingQueryResponse, true);
147 Перебор — for (const TPair<FGuid, FConcertQueriedClientInfo>& StreamQueryPair : Response.ClientInfo)
149   Объявляет — const FGuid StreamId = StreamQueryPair.Key;
152   Если (const FStreamQueryInfo* QueryInfo = StreamQueryInfos.Find(StreamId))
154     Вызывает QueryInfo->Delegate.Broadcast(StreamQueryPair.Value.Streams)
158   Если (const FAuthorityQueryInfo* QueryInfo = AuthorityQueryInfos.Find(StreamId))
160     Вызывает QueryInfo->Delegate.Broadcast(StreamQueryPair.Value.Authority)
165 Вызывает CompactDelegates()
```

<a id="sym-138229"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::CompactDelegates

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.cpp, строка 168 · function

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::CompactDelegates()
```

AST · строки 168–185

```
170 Цикл — for (auto StreamIt = StreamQueryInfos.CreateIterator(); StreamIt; ++StreamIt)
172   Если (StreamIt->Value.Handles.IsEmpty())
174     Вызывает StreamIt.RemoveCurrent()
178 Цикл — for (auto Authority = AuthorityQueryInfos.CreateIterator(); Authority; ++Authority)
180   Если (Authority->Value.Handles.IsEmpty())
182     Вызывает Authority.RemoveCurrent()
```

<a id="sym-138230"></a>

## UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 17 · prototype

```
UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam(FStreamQueryDelegate,const TArray<FConcertBaseStreamInfo> &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FStreamQueryDelegate,const TArray<FConcertBaseStreamInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138231"></a>

## UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 18 · prototype

```
UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam(FAuthorityQueryDelegate,const TArray<FConcertAuthorityClientInfo> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FAuthorityQueryDelegate,const TArray<FConcertAuthorityClientInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138232"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::FStreamAndAuthorityQueryService

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::FStreamAndAuthorityQueryService(TWeakPtr<FToken> InToken,const IConcertSyncClient & InOwningClient UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InToken Used to check whether this instance was destroyed after a response is received.
@param InOwningClient The client through which queries are made. The caller ensures it outlasts the constructed instance.
```

<a id="sym-138233"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 33 · prototype

```
FDelegateHandle UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterStreamQuery(const FGuid & EndpointId,FStreamQueryDelegate Delegate)
```

[Разбор связанной реализации](symbols-0139.md#sym-138218)

Комментарий исходника

```
Registers a delegate to invoke for querying an endpoint about its registered streams.
```

<a id="sym-138234"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 35 · prototype

```
FDelegateHandle UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::RegisterAuthorityQuery(const FGuid & EndpointId,FAuthorityQueryDelegate Delegate)
```

[Разбор связанной реализации](symbols-0139.md#sym-138220)

Комментарий исходника

```
Registers a delegate to invoke for querying an endpoint about its authority.
```

<a id="sym-138235"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 37 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterStreamQuery(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0139.md#sym-138222)

<a id="sym-138236"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 38 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::UnregisterAuthorityQuery(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0139.md#sym-138223)

<a id="sym-138237"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 54 · prototype

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::DECLARE_MULTICAST_DELEGATE_OneParam(FMulticastStreamQueryDelegate,const TArray<FConcertBaseStreamInfo> &)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FMulticastStreamQueryDelegate,const TArray<FConcertBaseStreamInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138238"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 55 · prototype

```
UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::DECLARE_MULTICAST_DELEGATE_OneParam(FMulticastAuthorityQueryDelegate,const TArray<FConcertAuthorityClientInfo> &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FMulticastAuthorityQueryDelegate,const TArray<FConcertAuthorityClientInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138239"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 72 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::SendQueryEvent()
```

[Разбор связанной реализации](symbols-0139.md#sym-138224)

Комментарий исходника

```
Queries the server for the client's current state.
```

<a id="sym-138240"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildStreamRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 74 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildStreamRequest(FConcertReplication_QueryReplicationInfo_Request & Request) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138226)

<a id="sym-138241"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildAuthorityRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 75 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::BuildAuthorityRequest(FConcertReplication_QueryReplicationInfo_Request & Request) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138227)

<a id="sym-138242"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::HandleQueryResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 78 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::HandleQueryResponse(const FConcertReplication_QueryReplicationInfo_Response & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138228)

Комментарий исходника

```
Handles the server's response.
```

<a id="sym-138243"></a>

## UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::CompactDelegates

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Query/StreamAndAuthorityQueryService.h, строка 79 · prototype

```
void UE::MultiUserClient::Replication::FStreamAndAuthorityQueryService::CompactDelegates()
```

[Разбор связанной реализации](symbols-0139.md#sym-138229)

<a id="sym-138244"></a>

## UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_CreateNewStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/StreamRequestUtils.cpp, строка 11 · function

```
FConcertReplication_ChangeStream_Request UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_CreateNewStream(const FGuid & StreamId,const FStreamChangelist & ObjectChanges,FFrequencyChangelist FrequencyChanges)
```

AST · строки 11–51

```
17 Объявляет — const TMap<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& ObjectsToPut = ObjectChanges.ObjectsToPut;
19 Объявляет — FConcertReplication_ChangeStream_Request Request;
20 Вызывает Request.StreamsToAdd.Emplace()
21 Объявляет — FConcertReplicationStream& NewStream = Request.StreamsToAdd[0];
22 Записывает в NewStream.BaseDescription.Identifier значение StreamId
25 Объявляет — FConcertObjectReplicationMap& ReplicationMap = NewStream.BaseDescription.ReplicationMap;
26 Вызывает ReplicationMap.ReplicatedObjects.Reserve(ObjectsToPut.Num())
27 Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& PutObjectPair : ObjectsToPut)
29   Объявляет — const TOptional<FConcertReplicatedObjectInfo> NewObjectInfo = PutObjectPair.Value.MakeObjectInfoIfValid();
31   Если (!NewObjectInfo)
33     Переходит к следующей итерации — continue;
35   Вызывает checkf(PutObjectPair.Key.StreamId == StreamId, TEXT("BuildChangeRequest should always use LocalClientStreamId ID!"))
37   Вызывает ReplicationMap.ReplicatedObjects.Add(PutObjectPair.Key.Object, *NewObjectInfo)
40 Объявляет — FConcertStreamFrequencySettings& FrequencySettings = NewStream.BaseDescription.FrequencySettings;
41 Если (FrequencyChanges.NewDefaults)
43   Записывает в FrequencySettings.Defaults значение MoveTemp(*FrequencyChanges.NewDefaults)
45 Перебор — for (TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& Overrides : FrequencyChanges.OverridesToAdd)
47   Вызывает FrequencySettings.ObjectOverrides.Emplace(MoveTemp(Overrides.Key), MoveTemp(Overrides.Value))
50 Возвращает Request
```

<a id="sym-138245"></a>

## UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_UpdateExistingStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/StreamRequestUtils.cpp, строка 53 · function

```
FConcertReplication_ChangeStream_Request UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_UpdateExistingStream(const FGuid & StreamId,FStreamChangelist ObjectChanges,FFrequencyChangelist FrequencyChanges)
```

AST · строки 53–71

```
59 Объявляет — FConcertReplication_ChangeStream_Request Result { MoveTemp(ObjectChanges.ObjectsToRemove), MoveTemp(ObjectChanges.ObjectsToPut) };
61 Объявляет — FConcertReplication_ChangeStream_Frequency& FrequencyChangeRequest = Result.FrequencyChanges.Add(StreamId);
62 Если (FrequencyChanges.NewDefaults)
64   Записывает в FrequencyChangeRequest.NewDefaults значение MoveTemp(*FrequencyChanges.NewDefaults)
65   Записывает в FrequencyChangeRequest.Flags значение EConcertReplicationChangeFrequencyFlags::SetDefaults
67 Записывает в FrequencyChangeRequest.OverridesToAdd значение MoveTemp(FrequencyChanges.OverridesToAdd)
68 Записывает в FrequencyChangeRequest.OverridesToRemove значение MoveTemp(FrequencyChanges.OverridesToRemove)
70 Возвращает Result
```

<a id="sym-138246"></a>

## UE::MultiUserClient::Replication::FFrequencyChangelist::IsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/StreamRequestUtils.h, строка 27 · function

```
bool UE::MultiUserClient::Replication::FFrequencyChangelist::IsEmpty() const
```

AST · строки 27–27

```
27 Возвращает OverridesToRemove.IsEmpty() && OverridesToAdd.IsEmpty() && !NewDefaults.IsSet()
```

<a id="sym-138247"></a>

## UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_CreateNewStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/StreamRequestUtils.h, строка 39 · prototype

```
FConcertReplication_ChangeStream_Request UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_CreateNewStream(const FGuid & StreamId,const FStreamChangelist & ObjectChanges,FFrequencyChangelist FrequencyChanges=FFrequencyChangelist ())
```

[Разбор связанной реализации](symbols-0139.md#sym-138244)

Комментарий исходника

```
Builds a request for creating a new stream.
@param StreamId The stream that should be modified
@param ObjectChanges The object changes to be made
@param FrequencyChanges The frequency changes to be made
```

<a id="sym-138248"></a>

## UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_UpdateExistingStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/StreamRequestUtils.h, строка 51 · prototype

```
FConcertReplication_ChangeStream_Request UE::MultiUserClient::Replication::StreamRequestUtils::BuildChangeRequest_UpdateExistingStream(const FGuid & StreamId,FStreamChangelist ObjectChanges,FFrequencyChangelist FrequencyChanges=FFrequencyChangelist ())
```

[Разбор связанной реализации](symbols-0139.md#sym-138245)

Комментарий исходника

```
Builds a request for updating a preexisting stream.
@param StreamId The stream that should be modified
@param ObjectChanges The object changes to be made
@param FrequencyChanges The frequency changes to be made
```

<a id="sym-138249"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::RemoveInvalidClientEntries

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 19 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::RemoveInvalidClientEntries(const FOnlineClientManager & ClientManager,TMap<FGuid,FSubmissionParams> ParallelOperations)
```

AST · строки 19–29

```
21 Цикл — for (auto It = ParallelOperations.CreateIterator(); It; ++It)
23   Объявляет — const TPair<FGuid, FSubmissionParams>& Operation =*It;
24   Если (!ensure(ClientManager.FindClient(Operation.Key)))
26     Вызывает It.RemoveCurrent()
```

<a id="sym-138250"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::FDeferredSubmitter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 46 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::FDeferredSubmitter(FSyncOperation & InOwner,FOnlineClientManager & InClientManager,FSubmissionQueue & InSubmissionQueue,const FGuid & InClientId,FSubmissionParams && InSubmissionParams)
```

AST · строки 46–58

```
53 Инициализирует — : Owner(InOwner) , ClientManager(InClientManager) , SubmissionQueue(InSubmissionQueue) , ClientId(InClientId) , SubmissionParams(MoveTemp(InSubmissionParams))
58 Пустое тело функции.
```

<a id="sym-138251"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::~FDeferredSubmitter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 60 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::~FDeferredSubmitter()
```

AST · строки 60–67

```
62 Вызывает checkf(IsInGameThread(), TEXT("You must destroy IParallelSubmissionOperation on the game thread"))
63 Если (FOnlineClient* Client = ClientManager.FindClient(ClientId))
65   Вызывает Client->GetSubmissionQueue().Dequeue_GameThread(*this)
```

<a id="sym-138252"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::EnqueueOrSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 69 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::EnqueueOrSubmit()
```

Передаёт управление SubmissionQueue.SubmitNowOrEnqueue_GameThread с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SubmissionQueue.SubmitNowOrEnqueue_GameThread(*this)
```

<a id="sym-138253"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::GetClientId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 74 · function

```
const FGuid & UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::GetClientId() const
```

Границы Ctags · строки 74–74

```
74 Возвращает ClientId
```

<a id="sym-138254"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 76 · prototype

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138267)

<a id="sym-138255"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FSyncOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 84 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FSyncOperation(FOnlineClientManager & ClientManager,TMap<FGuid,FSubmissionParams> && Operations)
```

AST с фрагментами · строки 84–103

```
86 Объявляет — const int32 NumOperations = Operations.Num();
87 Вызывает IntermediateResults.StreamResponses.Reserve(NumOperations)
88 Вызывает IntermediateResults.AuthorityResponses.Reserve(NumOperations)
89 Вызывает SubOperations.Reserve(NumOperations)
92 Перебор — for (TPair<FGuid, FSubmissionParams>& Pair : Operations)
95   Объявляет — const FGuid& ClientId = Pair.Key;
96   Вызывает IntermediateResults.StreamResponses.Add(ClientId)
97   Вызывает IntermediateResults.AuthorityResponses.Add(ClientId)
99   Объявляет — FOnlineClient* Client = ClientManager.FindClient(ClientId);
100   Вызывает checkf(Client, TEXT("Was supposed to have been validated ExecuteParallelStreamChanges."))
101   Вызывает SubOperations.Emplace(*this, ClientManager, ClientId, MoveTemp(Pair.Value), Client->GetSubmissionQueue())
```

<a id="sym-138256"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::~FSyncOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 105 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::~FSyncOperation()
```

AST · строки 105–113

```
107 Если (!bPromiseWasSet)
109   Записывает в bPromiseWasSet значение true
110   Объявляет — constexpr bool bWasCancelled = true;
111   Вызывает Promise.EmplaceValue(FParallelExecutionResult{ bWasCancelled })
```

<a id="sym-138257"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::StartSubmissions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 115 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::StartSubmissions()
```

AST · строки 115–123

```
118 Перебор — for (FPendingOperation& PendingOperation : SubOperations)
120   Объявляет — FDeferredSubmitter& Submitter = PendingOperation.Submitter;
121   Вызывает Submitter.EnqueueOrSubmit()
```

<a id="sym-138258"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompletedFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 126 · function

```
TFuture<FParallelExecutionResult> UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompletedFuture_AnyThread()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Promise.GetFuture()
```

<a id="sym-138259"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompleteStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 129 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompleteStream(const FGuid & ClientId,FSubmitStreamChangesResponse && Response)
```

AST · строки 129–135

```
131 Записывает в IntermediateResults.StreamResponses[ClientId] значение MoveTemp(Response)
132 Вызывает FindOperationByClient(ClientId)->bHasCompletedStreamChanges.store(true, std::memory_order_release)
134 Вызывает FinishIfDone()
```

<a id="sym-138260"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompleteAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 137 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnCompleteAuthority(const FGuid & ClientId,FSubmitAuthorityChangesResponse && Response)
```

AST · строки 137–145

```
139 Записывает в IntermediateResults.AuthorityResponses[ClientId] значение MoveTemp(Response)
140 Вызывает FindOperationByClient(ClientId)->bHasCompletedAuthority.store(true, std::memory_order_release)
142 Объявляет — const bool bIsFailure = Response.ErrorCode == EAuthoritySubmissionResponseErrorCode::Timeout || (Response.Response && !Response.Response->RejectedObjects.IsEmpty());
143 Вызывает UE_CLOGF(bIsFailure, LogConcert, Warning, "Remote authority change to client %ls failed", *ClientId.ToString())
144 Вызывает FinishIfDone()
```

<a id="sym-138261"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnSubmissionFailure

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 147 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::OnSubmissionFailure(const FGuid & ClientId)
```

AST · строки 147–153

```
149 Объявляет — FPendingOperation* PendingOperation = FindOperationByClient(ClientId);
150 Вызывает PendingOperation->bHasCompletedStreamChanges.store(true, std::memory_order_release)
151 Вызывает PendingOperation->bHasCompletedAuthority.store(true, std::memory_order_release)
152 Вызывает FinishIfDone()
```

<a id="sym-138262"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FPendingOperation::FPendingOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 181 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FPendingOperation::FPendingOperation(FSyncOperation & InOwner,FOnlineClientManager & InClientManager,const FGuid & InClientId,FSubmissionParams && InSubmissionParams,FSubmissionQueue & InSubmissionQueue)
```

AST · строки 181–189

```
188 Инициализирует — : Submitter(InOwner, InClientManager, InSubmissionQueue, InClientId, MoveTemp(InSubmissionParams))
189 Пустое тело функции.
```

<a id="sym-138263"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FinishIfDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 203 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FinishIfDone()
```

AST · строки 203–220

```
205 Объявляет — const bool bAllDone = Algo::AllOf(SubOperations, [](const FPendingOperation& OperationInfo) { // This is called right after OnCompleteStream or OnCompleteAuthority. // This may run concurrently: e.g. the game thread is completing an operation and the UDP is timing out an operation. // In that case, both threads wrote to these bools with memory_order_release (in OnCompleteStream and OnCompleteAuthority), // meaning the writes happen-before these reads. return OperationInfo.bHasCompletedStreamChanges.load(std::memory_order_acquire) && OperationInfo.bHasCompletedAuthority.load(std::memory_order_acquire); });
216 Если (bAllDone && !bPromiseWasSet.exchange(true))
218   Вызывает Promise.EmplaceValue(MoveTemp(IntermediateResults))
```

<a id="sym-138264"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FinishIfDone::__anonde210ddc0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 206 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FinishIfDone::__anonde210ddc0102(const FPendingOperation& OperationInfo)
```

Лямбда AST · строки 206–213

```
205 Захват лямбды — []
211 Возвращает OperationInfo.bHasCompletedStreamChanges.load(std::memory_order_acquire) && OperationInfo.bHasCompletedAuthority.load(std::memory_order_acquire)
```

<a id="sym-138265"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FindOperationByClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 222 · function

```
FPendingOperation * UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FindOperationByClient(const FGuid & ClientId)
```

AST · строки 222–228

```
224 Возвращает SubOperations.FindByPredicate([&ClientId](const FPendingOperation& Operation) { return Operation.Submitter.GetClientId() == ClientId; })
```

<a id="sym-138266"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FindOperationByClient::__anonde210ddc0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 225 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FSyncOperation::FindOperationByClient::__anonde210ddc0202(const FPendingOperation& Operation)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [&ClientId]
226 Возвращает Operation.Submitter.GetClientId() == ClientId
```

<a id="sym-138267"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 231 · function

```
void UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

AST · строки 231–257

```
233 Объявляет — const TSharedPtr<ISubmissionOperation> SubmissionOperation = Workflow.SubmitChanges(SubmissionParams);
234 Если (ensure(SubmissionOperation))
236   Вызывает SubmissionOperation->OnCompleteStreamChangesFuture_AnyThread() .Next([this, WeakOwner = Owner.AsWeak()](FSubmitStreamChangesResponse&& Response) { if (const TSharedPtr<FSyncOperation> SyncOperation = WeakOwner.Pin()) { SyncOperation->OnCompleteStream(ClientId, MoveTemp(Response)); } })
244   Вызывает SubmissionOperation->OnCompleteAuthorityChangeFuture_AnyThread() .Next([this, WeakOwner = Owner.AsWeak()](FSubmitAuthorityChangesResponse&& Response) { if (const TSharedPtr<FSyncOperation> SyncOperation = WeakOwner.Pin()) { SyncOperation->OnCompleteAuthority(ClientId, MoveTemp(Response)); } })
253 Иначе
255   Вызывает Owner.OnSubmissionFailure(ClientId)
```

<a id="sym-138268"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread::__anonde210ddc0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 238 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread::__anonde210ddc0302(FSubmitStreamChangesResponse&& Response)
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [this, WeakOwner = Owner.AsWeak()]
239 Если (const TSharedPtr<FSyncOperation> SyncOperation = WeakOwner.Pin())
241   Вызывает SyncOperation->OnCompleteStream(ClientId, MoveTemp(Response))
```

<a id="sym-138269"></a>

## UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread::__anonde210ddc0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 246 · function

```
UE::MultiUserClient::Replication::ParallelSubmission::Private::FDeferredSubmitter::PerformSubmission_GameThread::__anonde210ddc0402(FSubmitAuthorityChangesResponse&& Response)
```

Лямбда AST · строки 246–251

```
245 Захват лямбды — [this, WeakOwner = Owner.AsWeak()]
247 Если (const TSharedPtr<FSyncOperation> SyncOperation = WeakOwner.Pin())
249   Вызывает SyncOperation->OnCompleteAuthority(ClientId, MoveTemp(Response))
```

<a id="sym-138270"></a>

## UE::MultiUserClient::Replication::ExecuteParallelStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 260 · function

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::ExecuteParallelStreamChanges(FOnlineClientManager & ClientManager,TMap<FGuid,FSubmissionParams> ParallelOperations)
```

AST · строки 260–272

```
262 Вызывает ParallelSubmission::Private::RemoveInvalidClientEntries(ClientManager, ParallelOperations)
263 Если (!ensure(!ParallelOperations.IsEmpty()))
265   Возвращает nullptr
268 Объявляет — using namespace ParallelSubmission::Private;
269 Объявляет — TSharedRef<FSyncOperation> Operation = MakeShared<FSyncOperation>(ClientManager, MoveTemp(ParallelOperations));
270 Вызывает Operation->StartSubmissions()
271 Возвращает Operation
```

<a id="sym-138271"></a>

## UE::MultiUserClient::Replication::ExecuteParallelStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.cpp, строка 274 · function

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::ExecuteParallelStreamChanges(FOnlineClientManager & ClientManager,TMap<FGuid,FConcertReplication_ChangeStream_Request> ParallelOperations)
```

AST · строки 274–289

```
276 Если (!ensure(!ParallelOperations.IsEmpty()))
278   Возвращает nullptr
281 Объявляет — TMap<FGuid, FSubmissionParams> Transformed;
282 Вызывает Transformed.Reserve(ParallelOperations.Num())
283 Перебор — for (TPair<FGuid, FConcertReplication_ChangeStream_Request>& RequestPair : ParallelOperations)
285   Вызывает Transformed.Emplace(RequestPair.Key, FSubmissionParams{ MoveTemp(RequestPair.Value) })
288 Возвращает ExecuteParallelStreamChanges(ClientManager, MoveTemp(Transformed))
```

<a id="sym-138272"></a>

## UE::MultiUserClient::Replication::IParallelSubmissionOperation::OnCompletedFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.h, строка 38 · prototype

```
TFuture<FParallelExecutionResult> UE::MultiUserClient::Replication::IParallelSubmissionOperation::OnCompletedFuture_AnyThread()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138273"></a>

## UE::MultiUserClient::Replication::IParallelSubmissionOperation::~IParallelSubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.h, строка 40 · prototype

```
UE::MultiUserClient::Replication::IParallelSubmissionOperation::~IParallelSubmissionOperation()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-138274"></a>

## UE::MultiUserClient::Replication::ExecuteParallelStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.h, строка 54 · prototype

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::ExecuteParallelStreamChanges(FOnlineClientManager & ClientManager,TMap<FGuid,FSubmissionParams> ParallelOperations)
```

[Разбор связанной реализации](symbols-0139.md#sym-138270)

Комментарий исходника

```
Executes the stream changes in parallel on the remote clients.

@param ClientManager Used to get the clients to send to
@param ParallelOperations The operations to complete

@return Object you can get future through. This object also handles correct unregistering from other systems when you destroy it.
@note The returned object MUST be destroyed on the game thread.
```

<a id="sym-138275"></a>

## UE::MultiUserClient::Replication::ExecuteParallelStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/Util/SynchronizedRequestUtils.h, строка 56 · prototype

```
TSharedPtr<IParallelSubmissionOperation> UE::MultiUserClient::Replication::ExecuteParallelStreamChanges(FOnlineClientManager & ClientManager,TMap<FGuid,FConcertReplication_ChangeStream_Request> ParallelOperations)
```

[Разбор связанной реализации](symbols-0139.md#sym-138271)

Комментарий исходника

```
Util for transforming into FSubmissionParams
```

<a id="sym-138276"></a>

## UE::MultiUserClient::Replication::LogNetworkMessage

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationCVars.h, строка 16 · function

```
void UE::MultiUserClient::Replication::LogNetworkMessage(const TAutoConsoleVariable<bool> & ShouldLog,const TMessage & Message)
```

AST · строки 16–24

```
18 Если (ShouldLog.GetValueOnAnyThread())
20   Объявляет — FString JsonString;
21   Вызывает FJsonObjectConverter::UStructToJsonObjectString(TMessage::StaticStruct(), &Message, JsonString, 0, 0)
22   Вызывает UE_LOGF(LogConcert, Log, "%ls\n%ls", *TMessage::StaticStruct()->GetName(), *JsonString)
```

<a id="sym-138277"></a>

## UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::FOfflineClientAdapter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 25 · function

```
UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::FOfflineClientAdapter(const FOfflineClient & Client)
```

AST · строки 25–27

```
26 Инициализирует — : Client(Client)
27 Пустое тело функции.
```

<a id="sym-138278"></a>

## UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 30 · function

```
const FConcertClientInfo & UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetClientInfo() const
```

Возвращает результат Client.GetClientInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает Client.GetClientInfo()
```

<a id="sym-138279"></a>

## UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetLastAssociatedEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 31 · function

```
const FGuid & UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetLastAssociatedEndpoint() const
```

Возвращает результат Client.GetLastAssociatedEndpoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает Client.GetLastAssociatedEndpoint()
```

<a id="sym-138280"></a>

## UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetPredictedStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 32 · function

```
const FConcertBaseStreamInfo & UE::MultiUserClient::Replication::PrivateReplicationManager::FOfflineClientAdapter::GetPredictedStream() const
```

Возвращает результат Client.GetPredictedStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает Client.GetPredictedStream()
```

<a id="sym-138281"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FMultiUserReplicationManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 39 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::FMultiUserReplicationManager(TSharedRef<IConcertSyncClient> InClient)
```

AST · строки 39–46

```
40 Инициализирует — : Client(MoveTemp(InClient))
42 Вызывает Client->GetConcertClient()->OnSessionConnectionChanged().AddRaw( this, &FMultiUserReplicationManager::OnSessionConnectionChanged )
```

<a id="sym-138282"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::~FMultiUserReplicationManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 48 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::~FMultiUserReplicationManager()
```

AST · строки 48–51

```
50 Вызывает Client->GetConcertClient()->OnSessionConnectionChanged().RemoveAll(this)
```

<a id="sym-138283"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 53 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession()
```

AST · строки 53–76

```
55 Объявляет — IConcertClientReplicationManager* Manager = Client->GetReplicationManager();
56 Если (!ensure(ConnectionState == EMultiUserReplicationConnectionState::Disconnected) || !ensure(Manager))
59   Завершает вызов без значения
62 Записывает в ConnectionState значение EMultiUserReplicationConnectionState::Connecting
63 Вызывает Manager->JoinReplicationSession({}) .Next([WeakThis = AsWeak()](ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& JoinSessionResult) { // The future can execute on any thread ExecuteOnGameThread(TEXT("JoinReplicationSession"), [WeakThis, JoinSessionResult = MoveTemp(JoinSessionResult)]() { // Shutting down engine? if (const TSharedPtr<FMultiUserReplicationManager> ThisPin = WeakThis.Pin()) { ThisPin->HandleReplicationSessionJoined(JoinSessionResult); } }); })
```

<a id="sym-138284"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession::__anon0f0538190102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 65 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession::__anon0f0538190102(ConcertSyncClient::Replication::FJoinReplicatedSessionResult&& JoinSessionResult)
```

Лямбда AST · строки 65–75

```
64 Захват лямбды — [WeakThis = AsWeak()]
67 Вызывает ExecuteOnGameThread(TEXT("JoinReplicationSession"), [WeakThis, JoinSessionResult = MoveTemp(JoinSessionResult)]() { // Shutting down engine? if (const TSharedPtr<FMultiUserReplicationManager> ThisPin = WeakThis.Pin()) { ThisPin->HandleReplicationSessionJoined(JoinSessionResult); } })
```

<a id="sym-138285"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession::__anon0f0538190102::__anon0f0538190202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 68 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession::__anon0f0538190102::__anon0f0538190202()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [WeakThis, JoinSessionResult = MoveTemp(JoinSessionResult)]
70 Если (const TSharedPtr<FMultiUserReplicationManager> ThisPin = WeakThis.Pin())
72   Вызывает ThisPin->HandleReplicationSessionJoined(JoinSessionResult)
```

<a id="sym-138286"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 78 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnSessionConnectionChanged(IConcertClientSession & ConcertClientSession,EConcertConnectionStatus ConcertConnectionStatus)
```

AST · строки 78–97

```
83 Выбор ветви — switch (ConcertConnectionStatus)
85   Ветка EConcertConnectionStatus::Connecting
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EConcertConnectionStatus::Connected
88     Вызывает JoinReplicationSession()
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EConcertConnectionStatus::Disconnecting
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EConcertConnectionStatus::Disconnected
93     Вызывает OnLeaveSession(ConcertClientSession)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка default
95     Операция — ;
```

<a id="sym-138287"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 99 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnLeaveSession(IConcertClientSession &)
```

AST · строки 99–105

```
102 Вызывает SetConnectionStateAndBroadcast(EMultiUserReplicationConnectionState::Disconnected)
104 Вызывает ConnectedState.Reset()
```

<a id="sym-138288"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::HandleReplicationSessionJoined

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 107 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::HandleReplicationSessionJoined(const ConcertSyncClient::Replication::FJoinReplicatedSessionResult & JoinSessionResult)
```

AST · строки 107–123

```
109 Объявляет — const bool bSuccess = JoinSessionResult.ErrorCode == EJoinReplicationErrorCode::Success;
110 Если (bSuccess)
112   Вызывает ConnectedState.Emplace(Client, DiscoveryContainer)
113   Вызывает SetupClientConnectionEvents()
114   Вызывает SetConnectionStateAndBroadcast(EMultiUserReplicationConnectionState::Connected)
117   Вызывает RestoreContentFromLastTime()
119 Иначе
121   Вызывает SetConnectionStateAndBroadcast(EMultiUserReplicationConnectionState::Disconnected)
```

<a id="sym-138289"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetConnectionStateAndBroadcast

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 125 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetConnectionStateAndBroadcast(EMultiUserReplicationConnectionState NewState)
```

AST · строки 125–129

```
127 Записывает в ConnectionState значение NewState
128 Вызывает OnReplicationConnectionStateChangedDelegate.Broadcast(ConnectionState)
```

<a id="sym-138290"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RestoreContentFromLastTime

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 131 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RestoreContentFromLastTime()
```

AST · строки 131–138

```
133 Вызывает Client->GetReplicationManager()->RestoreContent( { .Flags = EConcertReplicationRestoreContentFlags::All | EConcertReplicationRestoreContentFlags::ValidateUniqueClient } )
```

<a id="sym-138291"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 140 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents()
```

AST · строки 140–149

```
142 Объявляет — FOnlineClientManager& OnlineClientManager = ConnectedState->OnlineClientManager;
143 Вызывает OnlineClientManager.ForEachClient([this](FOnlineClient& InClient){ SetupClientDelegates(InClient); return EBreakBehavior::Continue; })
144 Вызывает OnlineClientManager.OnPostRemoteClientAdded().AddRaw(this, &FMultiUserReplicationManager::OnReplicationClientConnected)
146 Объявляет — FOfflineClientManager& OfflineClientManager = ConnectedState->OfflineClientManager;
147 Вызывает OfflineClientManager.OnClientsChanged().AddRaw(this, &FMultiUserReplicationManager::OnInternalOfflineClientsChanged)
148 Вызывает OfflineClientManager.OnClientContentChanged().AddRaw(this, &FMultiUserReplicationManager::OnInternalOfflineClientContentChanged)
```

<a id="sym-138292"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents::__anon0f0538190302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 143 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents::__anon0f0538190302(FOnlineClient& InClient)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Вызывает SetupClientDelegates(InClient)
143 Возвращает EBreakBehavior::Continue
```

<a id="sym-138293"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientDelegates

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 151 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientDelegates(FOnlineClient & InClient) const
```

AST · строки 151–155

```
153 Вызывает InClient.GetStreamSynchronizer().OnServerStreamChanged().AddRaw(this, &FMultiUserReplicationManager::OnClientStreamServerStateChanged, InClient.GetEndpointId())
154 Вызывает InClient.GetAuthoritySynchronizer().OnServerAuthorityChanged().AddRaw(this, &FMultiUserReplicationManager::OnClientAuthorityServerStateChanged, InClient.GetEndpointId())
```

<a id="sym-138294"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientStreamServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 157 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientStreamServerStateChanged(const FGuid EndpointId) const
```

AST · строки 157–161

```
159 Вызывает UE_LOGF(LogConcert, Verbose, "Client %ls stream changed", *EndpointId.ToString())
160 Вызывает OnStreamServerStateChangedDelegate.Broadcast(EndpointId)
```

<a id="sym-138295"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientAuthorityServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 163 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientAuthorityServerStateChanged(const FGuid EndpointId) const
```

AST · строки 163–167

```
165 Вызывает UE_LOGF(LogConcert, Verbose, "Client %ls authority changed", *EndpointId.ToString())
166 Вызывает OnAuthorityServerStateChangedDelegate.Broadcast(EndpointId)
```

<a id="sym-138296"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationMapForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 169 · function

```
const FConcertObjectReplicationMap * UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationMapForClient(const FGuid & ClientId) const
```

AST · строки 169–187

```
171 Если (ConnectedState && ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
173   Если (const FOnlineClient* OnlineClient = ConnectedState->OnlineClientManager.FindClient(ClientId))
175     Возвращает &OnlineClient->GetStreamSynchronizer().GetServerState()
178   Если (const FOfflineClient* OfflineClient = ConnectedState->OfflineClientManager.FindClient(ClientId))
180     Возвращает &OfflineClient->GetPredictedStream().ReplicationMap
183   Возвращает nullptr
186 Возвращает nullptr
```

<a id="sym-138297"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationFrequenciesForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 189 · function

```
const FConcertStreamFrequencySettings * UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationFrequenciesForClient(const FGuid & ClientId) const
```

AST · строки 189–206

```
191 Если (ConnectedState && ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
193   Если (const FOnlineClient* OnlineClient = ConnectedState->OnlineClientManager.FindClient(ClientId))
195     Возвращает &OnlineClient->GetStreamSynchronizer().GetFrequencySettings()
198   Если (const FOfflineClient* OfflineClient = ConnectedState->OfflineClientManager.FindClient(ClientId))
200     Возвращает &OfflineClient->GetPredictedStream().FrequencySettings
203   Возвращает nullptr
205 Возвращает nullptr
```

<a id="sym-138298"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::IsReplicatingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 208 · function

```
bool UE::MultiUserClient::Replication::FMultiUserReplicationManager::IsReplicatingObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

AST · строки 208–216

```
210 Если (ConnectedState && ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
212   Объявляет — const FOnlineClient* ReplicationClient = ConnectedState->OnlineClientManager.FindClient(ClientId);
213   Возвращает ReplicationClient && ReplicationClient->GetAuthoritySynchronizer().HasAuthorityOver(ObjectPath)
215 Возвращает false
```

<a id="sym-138299"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RegisterReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 218 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RegisterReplicationDiscoverer(TSharedRef<IReplicationDiscoverer> Discoverer)
```

AST · строки 218–224

```
220 Если (ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
222   Вызывает DiscoveryContainer.AddDiscoverer(Discoverer)
```

<a id="sym-138300"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RemoveReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 226 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RemoveReplicationDiscoverer(const TSharedRef<IReplicationDiscoverer> & Discoverer)
```

AST · строки 226–232

```
228 Если (ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
230   Вызывает DiscoveryContainer.RemoveDiscoverer(Discoverer)
```

<a id="sym-138301"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::EnqueueChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 234 · function

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FMultiUserReplicationManager::EnqueueChanges(const FGuid & ClientId,TAttribute<FChangeClientReplicationRequest> SubmissionParams)
```

AST · строки 234–249

```
236 Если (!ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")))
238   Возвращает FExternalClientChangeRequestHandler::MakeFailedOperation(EChangeStreamOperationResult::NotOnGameThread, EChangeAuthorityOperationResult::NotOnGameThread)
241 Если (ConnectedState)
243   Объявляет — FOnlineClient* ReplicationClient = ConnectedState->OnlineClientManager.FindClient(ClientId);
244   Возвращает ReplicationClient ? ReplicationClient->GetExternalRequestHandler().HandleRequest(MoveTemp(SubmissionParams)) : FExternalClientChangeRequestHandler::MakeFailedOperation(EChangeStreamOperationResult::UnknownClient, EChangeAuthorityOperationResult::UnknownClient)
248 Возвращает FExternalClientChangeRequestHandler::MakeFailedOperation(EChangeStreamOperationResult::NotInSession, EChangeAuthorityOperationResult::NotInSession)
```

<a id="sym-138302"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 251 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient(TFunctionRef<EBreakBehavior (const IOfflineReplicationClient &)> Callback) const
```

AST · строки 251–262

```
253 Если (ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")) && ConnectedState)
256   Вызывает ConnectedState->OfflineClientManager.ForEachClient([&Callback](const FOfflineClient& OfflineClient) { const PrivateReplicationManager::FOfflineClientAdapter OfflineClientAdapter(OfflineClient); return Callback(OfflineClientAdapter); })
```

<a id="sym-138303"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient::__anon0f0538190402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 257 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient::__anon0f0538190402(const FOfflineClient& OfflineClient)
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [&Callback]
258 Объявляет — const PrivateReplicationManager::FOfflineClientAdapter OfflineClientAdapter(OfflineClient);
259 Возвращает Callback(OfflineClientAdapter)
```

<a id="sym-138304"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 264 · function

```
bool UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindOfflineClient(const FGuid & ClientId,TFunctionRef<void (const IOfflineReplicationClient &)> Callback) const
```

AST · строки 264–280

```
266 Если (!ensureMsgf(IsInGameThread(), TEXT("To simplify implementation, only calls from game thread are allowed.")) || !ConnectedState)
269   Возвращает false
272 Объявляет — const FOfflineClient* OfflineClient = ConnectedState->OfflineClientManager.FindClient(ClientId);
273 Если (OfflineClient)
275   Вызывает Callback(PrivateReplicationManager::FOfflineClientAdapter(*OfflineClient))
276   Возвращает true
279 Возвращает false
```

<a id="sym-138305"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FConnectedState::FConnectedState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.cpp, строка 282 · function

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::FConnectedState::FConnectedState(TSharedRef<IConcertSyncClient> InClient,FReplicationDiscoveryContainer & InDiscoveryContainer)
```

Границы Ctags · строки 282–303

```
303 Пустое тело функции.
```

<a id="sym-138306"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FMultiUserReplicationManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 56 · prototype

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::FMultiUserReplicationManager(TSharedRef<IConcertSyncClient> InClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138281)

<a id="sym-138307"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 66 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::JoinReplicationSession()
```

[Разбор связанной реализации](symbols-0139.md#sym-138283)

Комментарий исходника

```
Joins the replication session.

Joining occurs automatically after successful connection to the Concert session. However the request can be
rejected by the server. In that case, the user can manually attempt to connect again, which is what this
is exposed publicly for.
```

<a id="sym-138308"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOnlineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 69 · function

```
FOnlineClientManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOnlineClientManager()
```

AST · строки 69–69

```
69 Возвращает ConnectedState ? &ConnectedState->OnlineClientManager : nullptr
```

<a id="sym-138309"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOnlineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 70 · function

```
const FOnlineClientManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOnlineClientManager() const
```

AST · строки 70–70

```
70 Возвращает ConnectedState ? &ConnectedState->OnlineClientManager : nullptr
```

<a id="sym-138310"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 73 · function

```
FOfflineClientManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOfflineClientManager()
```

AST · строки 73–73

```
73 Возвращает ConnectedState ? &ConnectedState->OfflineClientManager : nullptr
```

<a id="sym-138311"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 74 · function

```
const FOfflineClientManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetOfflineClientManager() const
```

AST · строки 74–74

```
74 Возвращает ConnectedState ? &ConnectedState->OfflineClientManager : nullptr
```

<a id="sym-138312"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 77 · function

```
FUnifiedClientView * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUnifiedClientView()
```

AST · строки 77–77

```
77 Возвращает ConnectedState ? &ConnectedState->UnifiedClientView : nullptr
```

<a id="sym-138313"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 78 · function

```
const FUnifiedClientView * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUnifiedClientView() const
```

AST · строки 78–78

```
78 Возвращает ConnectedState ? &ConnectedState->UnifiedClientView : nullptr
```

<a id="sym-138314"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetMuteManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 81 · function

```
FMuteStateManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetMuteManager()
```

AST · строки 81–81

```
81 Возвращает ConnectedState ? &ConnectedState->MuteManager : nullptr
```

<a id="sym-138315"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetMuteManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 82 · function

```
const FMuteStateManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetMuteManager() const
```

AST · строки 82–82

```
82 Возвращает ConnectedState ? &ConnectedState->MuteManager : nullptr
```

<a id="sym-138316"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 85 · function

```
FPresetManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetPresetManager()
```

AST · строки 85–85

```
85 Возвращает ConnectedState ? &ConnectedState->PresetManager : nullptr
```

<a id="sym-138317"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 86 · function

```
const FPresetManager * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetPresetManager() const
```

AST · строки 86–86

```
86 Возвращает ConnectedState ? &ConnectedState->PresetManager : nullptr
```

<a id="sym-138318"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUserPropertySelector

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 89 · function

```
FUserPropertySelector * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUserPropertySelector()
```

AST · строки 89–89

```
89 Возвращает ConnectedState ? &ConnectedState->PropertySelector : nullptr
```

<a id="sym-138319"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUserPropertySelector

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 90 · function

```
const FUserPropertySelector * UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetUserPropertySelector() const
```

AST · строки 90–90

```
90 Возвращает ConnectedState ? &ConnectedState->PropertySelector : nullptr
```

<a id="sym-138320"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 93 · prototype

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplicationConnectionStateChanged,EMultiUserReplicationConnectionState)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplicationConnectionStateChanged,EMultiUserReplicationConnectionState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138321"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnReplicationConnectionStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 94 · function

```
FOnReplicationConnectionStateChanged & UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnReplicationConnectionStateChanged()
```

Границы Ctags · строки 94–94

```
94 Возвращает OnReplicationConnectionStateChangedDelegate
```

<a id="sym-138322"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetConnectionState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 95 · function

```
EMultiUserReplicationConnectionState UE::MultiUserClient::Replication::FMultiUserReplicationManager::GetConnectionState() const
```

AST · строки 95–95

```
95 Возвращает ConnectionState
```

<a id="sym-138323"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationMapForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 98 · prototype

```
const FConcertObjectReplicationMap * UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationMapForClient(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138296)

Комментарий исходника

```
~ Begin IMultiUserReplication Interface
```

<a id="sym-138324"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationFrequenciesForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 99 · prototype

```
const FConcertStreamFrequencySettings * UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindReplicationFrequenciesForClient(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138297)

<a id="sym-138325"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::IsReplicatingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 100 · prototype

```
bool UE::MultiUserClient::Replication::FMultiUserReplicationManager::IsReplicatingObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138298)

<a id="sym-138326"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RegisterReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 101 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RegisterReplicationDiscoverer(TSharedRef<IReplicationDiscoverer> Discoverer)
```

[Разбор связанной реализации](symbols-0139.md#sym-138299)

<a id="sym-138327"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RemoveReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 102 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RemoveReplicationDiscoverer(const TSharedRef<IReplicationDiscoverer> & Discoverer)
```

[Разбор связанной реализации](symbols-0139.md#sym-138300)

<a id="sym-138328"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::EnqueueChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 103 · prototype

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FMultiUserReplicationManager::EnqueueChanges(const FGuid & ClientId,TAttribute<FChangeClientReplicationRequest> SubmissionParams)
```

[Разбор связанной реализации](symbols-0139.md#sym-138301)

<a id="sym-138329"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 104 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::ForEachOfflineClient(TFunctionRef<EBreakBehavior (const IOfflineReplicationClient &)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138302)

<a id="sym-138330"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 105 · prototype

```
bool UE::MultiUserClient::Replication::FMultiUserReplicationManager::FindOfflineClient(const FGuid & ClientId,TFunctionRef<void (const IOfflineReplicationClient &)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138304)

<a id="sym-138331"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnStreamServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 106 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnStreamServerStateChanged()
```

Границы Ctags · строки 106–106

```
106 Возвращает OnStreamServerStateChangedDelegate
```

<a id="sym-138332"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnAuthorityServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 107 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnAuthorityServerStateChanged()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnAuthorityServerStateChangedDelegate
```

<a id="sym-138333"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnOfflineClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 108 · function

```
FOnOfflineClientsChanged & UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnOfflineClientsChanged()
```

Границы Ctags · строки 108–108

```
108 Возвращает OnOfflineClientsChangedDelegate
```

<a id="sym-138334"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 109 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnOfflineClientContentChanged()
```

Границы Ctags · строки 109–109

```
109 Возвращает OnOfflineClientContentChangedDelegate
```

<a id="sym-138335"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::FConnectedState::FConnectedState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 169 · prototype

```
UE::MultiUserClient::Replication::FMultiUserReplicationManager::FConnectedState::FConnectedState(TSharedRef<IConcertSyncClient> InClient,FReplicationDiscoveryContainer & InDiscoveryContainer)
```

[Разбор связанной реализации](symbols-0139.md#sym-138305)

<a id="sym-138336"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 190 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnSessionConnectionChanged(IConcertClientSession & ConcertClientSession,EConcertConnectionStatus ConcertConnectionStatus)
```

[Разбор связанной реализации](symbols-0139.md#sym-138286)

Комментарий исходника

```
Callback into Concert for when client connection has changed.
```

<a id="sym-138337"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 192 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnLeaveSession(IConcertClientSession &)
```

[Разбор связанной реализации](symbols-0139.md#sym-138287)

Комментарий исходника

```
Leaves the current replication session
```

<a id="sym-138338"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::HandleReplicationSessionJoined

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 195 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::HandleReplicationSessionJoined(const ConcertSyncClient::Replication::FJoinReplicatedSessionResult & JoinSessionResult)
```

[Разбор связанной реализации](symbols-0139.md#sym-138288)

Комментарий исходника

```
Handles server response for joining replication session
```

<a id="sym-138339"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetConnectionStateAndBroadcast

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 197 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetConnectionStateAndBroadcast(EMultiUserReplicationConnectionState NewState)
```

[Разбор связанной реализации](symbols-0139.md#sym-138289)

Комментарий исходника

```
Sets the current connection state and triggers OnReplicationConnectionStateChangedDelegate.
```

<a id="sym-138340"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::RestoreContentFromLastTime

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 199 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::RestoreContentFromLastTime()
```

[Разбор связанной реализации](symbols-0139.md#sym-138290)

Комментарий исходника

```
Restores the content the client had when they last left the session.
```

<a id="sym-138341"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 202 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientConnectionEvents()
```

[Разбор связанной реализации](symbols-0139.md#sym-138291)

Комментарий исходника

```
Sets up delegates for implementing the broadcasting of OnStreamServerStateChangedDelegate and OnAuthorityServerStateChangedDelegate.
```

<a id="sym-138342"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnInternalOfflineClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 203 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnInternalOfflineClientsChanged() const
```

Передаёт управление OnOfflineClientsChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает OnOfflineClientsChangedDelegate.Broadcast()
```

<a id="sym-138343"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnInternalOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 204 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnInternalOfflineClientContentChanged(FOfflineClient & OfflineClient) const
```

AST · строки 204–204

```
204 Вызывает OnOfflineClientContentChangedDelegate.Broadcast(OfflineClient.GetLastAssociatedEndpoint())
```

<a id="sym-138344"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnReplicationClientConnected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 205 · function

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnReplicationClientConnected(FRemoteClient & RemoteClient) const
```

Передаёт управление SetupClientDelegates с аргументами RemoteClient. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает SetupClientDelegates(RemoteClient)
```

<a id="sym-138345"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientDelegates

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 208 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::SetupClientDelegates(FOnlineClient & InClient) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138293)

Комментарий исходника

```
Sets up delegates for reacting to content changes.
```

<a id="sym-138346"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientStreamServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 209 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientStreamServerStateChanged(const FGuid EndpointId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138294)

<a id="sym-138347"></a>

## UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientAuthorityServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/MultiUserReplicationManager.h, строка 210 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserReplicationManager::OnClientAuthorityServerStateChanged(const FGuid EndpointId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138295)

<a id="sym-138348"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::FMuteChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FMuteChangeTracker::FMuteChangeTracker(FMuteStateSynchronizer & InMuteStateSynchronizer,const FGlobalAuthorityCache & InAuthorityCache)
```

AST · строки 11–16

```
12 Инициализирует — : MuteStateSynchronizer(InMuteStateSynchronizer) , AuthorityCache(InAuthorityCache)
15 Вызывает MuteStateSynchronizer.OnMuteStateChanged().AddRaw(this, &FMuteChangeTracker::RefreshChanges)
```

<a id="sym-138349"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::~FMuteChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::FMuteChangeTracker::~FMuteChangeTracker()
```

AST · строки 18–21

```
20 Вызывает MuteStateSynchronizer.OnMuteStateChanged().RemoveAll(this)
```

<a id="sym-138350"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::ToggleMuteState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 23 · function

```
void UE::MultiUserClient::Replication::FMuteChangeTracker::ToggleMuteState(const FSoftObjectPath & ObjectPath)
```

AST · строки 23–31

```
25 Если (CanChangeMuteState(ObjectPath))
27   Объявляет — const bool bIsCurrentlyMuted = MuteStateSynchronizer.IsMuted(ObjectPath);
28   Вызывает LocalChanges.Add(ObjectPath, !bIsCurrentlyMuted)
29   Вызывает OnLocalMuteStateOverridenDelegate.Broadcast()
```

<a id="sym-138351"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::CanChangeMuteState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 33 · function

```
bool UE::MultiUserClient::Replication::FMuteChangeTracker::CanChangeMuteState(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат AuthorityCache.IsObjectOrChildReferenced с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает AuthorityCache.IsObjectOrChildReferenced(ObjectPath)
```

<a id="sym-138352"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 38 · function

```
bool UE::MultiUserClient::Replication::FMuteChangeTracker::IsMuted(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат MuteStateSynchronizer.IsMuted с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MuteStateSynchronizer.IsMuted(ObjectPath)
```

<a id="sym-138353"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 43 · function

```
void UE::MultiUserClient::Replication::FMuteChangeTracker::RefreshChanges()
```

AST · строки 43–55

```
45 Цикл — for (auto It = LocalChanges.CreateIterator(); It; ++It)
47   Объявляет — const FSoftObjectPath& ObjectPath = It->Key;
48   Объявляет — const bool bWillBeMuted = It->Value;
50   Если (!CanChangeMuteState(ObjectPath) || bWillBeMuted == MuteStateSynchronizer.IsMuted(ObjectPath))
52     Вызывает It.RemoveCurrent()
```

<a id="sym-138354"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::BuildChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.cpp, строка 57 · function

```
FConcertReplication_ChangeMuteState_Request UE::MultiUserClient::Replication::FMuteChangeTracker::BuildChangeRequest() const
```

AST · строки 57–72

```
59 Объявляет — FConcertReplication_ChangeMuteState_Request Request;
60 Перебор — for (const TPair<FSoftObjectPath, bool>& Change : LocalChanges)
63   Если (!CanChangeMuteState(Change.Key))
65     Переходит к следующей итерации — continue;
68   Объявляет — TMap<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& MuteMap = Change.Value ? Request.ObjectsToMute : Request.ObjectsToUnmute;
69   Вызывает MuteMap.Add(Change.Key, FConcertReplication_ObjectMuteSetting{ EConcertReplicationMuteOption::ObjectAndSubobjects })
71 Возвращает Request
```

<a id="sym-138355"></a>

## UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 17 · prototype

```
UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE(FOnLocalMuteStateOverriden)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLocalMuteStateOverriden). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-138356"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::FMuteChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FMuteChangeTracker::FMuteChangeTracker(FMuteStateSynchronizer & InMuteStateSynchronizer UE_LIFETIMEBOUND,const FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138357"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::~FMuteChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 24 · prototype

```
UE::MultiUserClient::Replication::FMuteChangeTracker::~FMuteChangeTracker()
```

[Разбор связанной реализации](symbols-0139.md#sym-138349)

<a id="sym-138358"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::CanChangeMuteState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 27 · prototype

```
bool UE::MultiUserClient::Replication::FMuteChangeTracker::CanChangeMuteState(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138351)

Комментарий исходника

```
@return Whether the mute state of this object can be changed. True if the object is at least in one client stream.
```

<a id="sym-138359"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 29 · prototype

```
bool UE::MultiUserClient::Replication::FMuteChangeTracker::IsMuted(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138352)

Комментарий исходника

```
@return Returns whether ObjectPath according to the local, unsubmitted changes or returns the state on the server if no local changes have been made.
```

<a id="sym-138360"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::ToggleMuteState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 32 · prototype

```
void UE::MultiUserClient::Replication::FMuteChangeTracker::ToggleMuteState(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0139.md#sym-138350)

Комментарий исходника

```
Toggles the mute state of ObjectPath if allowed. The mute setting will apply to all subobjects as well (unless they are overriden, too).
```

<a id="sym-138361"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::ClearLocalMuteOverrides

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 35 · function

```
void UE::MultiUserClient::Replication::FMuteChangeTracker::ClearLocalMuteOverrides()
```

Передаёт управление LocalChanges.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает LocalChanges.Reset()
```

<a id="sym-138362"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 37 · prototype

```
void UE::MultiUserClient::Replication::FMuteChangeTracker::RefreshChanges()
```

[Разбор связанной реализации](symbols-0139.md#sym-138353)

Комментарий исходника

```
Compares the local changes against the server state and kicks out any (now) invalid changes.
```

<a id="sym-138363"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::BuildChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 40 · prototype

```
FConcertReplication_ChangeMuteState_Request UE::MultiUserClient::Replication::FMuteChangeTracker::BuildChangeRequest() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138354)

Комментарий исходника

```
@return A request contains all the pending local changes.
```

<a id="sym-138364"></a>

## UE::MultiUserClient::Replication::FMuteChangeTracker::OnLocalMuteStateOverriden

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteChangeTracker.h, строка 43 · function

```
FOnLocalMuteStateOverriden & UE::MultiUserClient::Replication::FMuteChangeTracker::OnLocalMuteStateOverriden()
```

Границы Ctags · строки 43–43

```
43 Возвращает OnLocalMuteStateOverridenDelegate
```

<a id="sym-138365"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager(const IConcertSyncClient & InClient,FMuteStateQueryService & InMuteQueryService,const FGlobalAuthorityCache & InAuthorityCache)
```

AST · строки 11–24

```
12 Инициализирует — : Client(InClient) , MuteQueryService(InMuteQueryService) , MuteStateSynchronizer(InMuteQueryService) , ChangeTracker(MuteStateSynchronizer, InAuthorityCache)
17 Вызывает ChangeTracker.OnLocalMuteStateOverriden().AddLambda([this]() { if (!FCoreDelegates::OnEndFrame.IsBoundToObject(this)) { FCoreDelegates::OnEndFrame.AddRaw(this, &FMuteStateManager::OnEndOfFrame); } })
```

<a id="sym-138366"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager::__anon739814540102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager::__anon739814540102()
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — [this]
19 Если (!FCoreDelegates::OnEndFrame.IsBoundToObject(this))
21   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FMuteStateManager::OnEndOfFrame)
```

<a id="sym-138367"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::~FMuteStateManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 26 · function

```
UE::MultiUserClient::Replication::FMuteStateManager::~FMuteStateManager()
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-138368"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::OnEndOfFrame

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 31 · function

```
void UE::MultiUserClient::Replication::FMuteStateManager::OnEndOfFrame()
```

AST · строки 31–38

```
33 Если (!bIsMuteChangeInProgress)
35   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
36   Вызывает SendChangeRequest()
```

<a id="sym-138369"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 40 · function

```
void UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest()
```

AST · строки 40–77

```
42 Объявляет — IConcertClientReplicationManager* ReplicationManager = Client.GetReplicationManager();
43 Объявляет — const FConcertReplication_ChangeMuteState_Request Request = ChangeTracker.BuildChangeRequest();
44 Если (Request.IsEmpty() || !ensure(ReplicationManager))
46   Завершает вызов без значения
49 Записывает в bIsMuteChangeInProgress значение true
50 Вызывает ReplicationManager->ChangeMuteState(Request) .Next([this, Request, WeakToken = Token.ToWeakPtr()](FConcertReplication_ChangeMuteState_Response&& Response) { if (!WeakToken.IsValid()) { return; } bIsMuteChangeInProgress = false; if (Response.IsSuccess()) { // This will implicitly refresh ChangeTracker's local state because FMuteStateSynchronizer::OnMuteStateChanged is broadcast. MuteStateSynchronizer.UpdateStateFromSuccessfulChange(Request); } else { // If the response fails, keep the local changes. The state will be cleansed next time we attempt to submit or the FMuteStateQueryService receives the new server state. // This can e.g. notify the user of the failure OnMuteRequestFailureDelegate.Broadcast(Request, Response); } })
76 Вызывает MuteQueryService.RequestInstantRefresh()
```

<a id="sym-138370"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest::__anon739814540202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.cpp, строка 52 · function

```
UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest::__anon739814540202(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 52–71

```
51 Захват лямбды — [this, Request, WeakToken = Token.ToWeakPtr()]
53 Если (!WeakToken.IsValid())
55   Завершает вызов без значения
58 Записывает в bIsMuteChangeInProgress значение false
59 Если (Response.IsSuccess())
62   Вызывает MuteStateSynchronizer.UpdateStateFromSuccessfulChange(Request)
64 Иначе
69   Вызывает OnMuteRequestFailureDelegate.Broadcast(Request, Response)
```

<a id="sym-138371"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 25 · prototype

```
UE::MultiUserClient::Replication::FMuteStateManager::FMuteStateManager(const IConcertSyncClient & InClient UE_LIFETIMEBOUND,FMuteStateQueryService & InMuteQueryService UE_LIFETIMEBOUND,const FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138372"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::~FMuteStateManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 26 · prototype

```
UE::MultiUserClient::Replication::FMuteStateManager::~FMuteStateManager()
```

[Разбор связанной реализации](symbols-0139.md#sym-138367)

<a id="sym-138373"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::GetChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 29 · function

```
FMuteChangeTracker & UE::MultiUserClient::Replication::FMuteStateManager::GetChangeTracker()
```

Границы Ctags · строки 29–29

```
29 Возвращает ChangeTracker
```

<a id="sym-138374"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::GetSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 31 · function

```
const FMuteStateSynchronizer & UE::MultiUserClient::Replication::FMuteStateManager::GetSynchronizer() const
```

Границы Ctags · строки 31–31

```
31 Возвращает MuteStateSynchronizer
```

<a id="sym-138375"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 34 · prototype

```
UE::MultiUserClient::Replication::FMuteStateManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMuteRequestFailure,const FConcertReplication_ChangeMuteState_Request &,const FConcertReplication_ChangeMuteState_Response &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMuteRequestFailure,const FConcertReplication_ChangeMuteState_Request &,const FConcertReplication_ChangeMuteState_Response &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-138376"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::OnMuteRequestFailure

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 35 · function

```
FOnMuteRequestFailure & UE::MultiUserClient::Replication::FMuteStateManager::OnMuteRequestFailure()
```

Границы Ctags · строки 35–35

```
35 Возвращает OnMuteRequestFailureDelegate
```

<a id="sym-138377"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::OnEndOfFrame

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 59 · prototype

```
void UE::MultiUserClient::Replication::FMuteStateManager::OnEndOfFrame()
```

[Разбор связанной реализации](symbols-0139.md#sym-138368)

Комментарий исходника

```
When a change is made to ChangeTracker, we subscribe FCoreDelegates::OnEndFrame to this function.
```

<a id="sym-138378"></a>

## UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateManager.h, строка 61 · prototype

```
void UE::MultiUserClient::Replication::FMuteStateManager::SendChangeRequest()
```

[Разбор связанной реализации](symbols-0139.md#sym-138369)

Комментарий исходника

```
Checks the changes pending in ChangeTracker and sends them to the server, if any.
```

<a id="sym-138379"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::FMuteStateSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FMuteStateSynchronizer::FMuteStateSynchronizer(FMuteStateQueryService & InMuteQueryService)
```

AST · строки 11–15

```
12 Инициализирует — : MuteQueryService(InMuteQueryService)
14 Вызывает MuteQueryService.OnMuteStateQueried().AddRaw(this, &FMuteStateSynchronizer::UpdateFromServerState)
```

<a id="sym-138380"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::~FMuteStateSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.cpp, строка 17 · function

```
UE::MultiUserClient::Replication::FMuteStateSynchronizer::~FMuteStateSynchronizer()
```

AST · строки 17–20

```
19 Вызывает MuteQueryService.OnMuteStateQueried().RemoveAll(this)
```

<a id="sym-138381"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateStateFromSuccessfulChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.cpp, строка 22 · function

```
void UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateStateFromSuccessfulChange(const FConcertReplication_ChangeMuteState_Request & Request)
```

AST · строки 22–41

```
24 Если (!ensure(!Request.IsEmpty()))
26   Завершает вызов без значения
29 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& MutedObject : Request.ObjectsToMute)
31   Вызывает MutedObjects.Add(MutedObject.Key)
32   Вызывает ExplicitlyMutedObjects.Add(MutedObject.Key, MutedObject.Value)
34 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& UnmutedObject : Request.ObjectsToUnmute)
36   Вызывает MutedObjects.Remove(UnmutedObject.Key)
37   Вызывает ExplicitlyUnmutedObjects.Add(UnmutedObject.Key, UnmutedObject.Value)
40 Вызывает OnMuteStateChangedDelegate.Broadcast()
```

<a id="sym-138382"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.cpp, строка 43 · function

```
void UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState(const FConcertReplication_QueryMuteState_Response & NewMuteState)
```

AST · строки 43–54

```
45 Объявляет — const int32 NumExpectedElements = NewMuteState.ExplicitlyMutedObjects.Num() + NewMuteState.ImplicitlyMutedObjects.Num();
46 Вызывает MutedObjects.Empty(NumExpectedElements)
48 Вызывает Algo::Transform(NewMuteState.ExplicitlyMutedObjects, MutedObjects, [](const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& Pair){ return Pair.Key; })
49 Вызывает MutedObjects.Append(NewMuteState.ImplicitlyMutedObjects)
50 Записывает в ExplicitlyMutedObjects значение NewMuteState.ExplicitlyMutedObjects
51 Записывает в ExplicitlyUnmutedObjects значение NewMuteState.ExplicitlyUnmutedObjects
53 Вызывает OnMuteStateChangedDelegate.Broadcast()
```

<a id="sym-138383"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState::__anon97dcbc870102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.cpp, строка 48 · function

```
UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState::__anon97dcbc870102(const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& Pair)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает Pair.Key
```

<a id="sym-138384"></a>

## UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::DECLARE_MULTICAST_DELEGATE(FOnMuteStateChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMuteStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-138385"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::FMuteStateSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 31 · prototype

```
UE::MultiUserClient::Replication::FMuteStateSynchronizer::FMuteStateSynchronizer(FMuteStateQueryService & InMuteQueryService UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138386"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::~FMuteStateSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FMuteStateSynchronizer::~FMuteStateSynchronizer()
```

[Разбор связанной реализации](symbols-0139.md#sym-138380)

<a id="sym-138387"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 35 · function

```
bool UE::MultiUserClient::Replication::FMuteStateSynchronizer::IsMuted(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат MutedObjects.Contains с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает MutedObjects.Contains(ObjectPath)
```

<a id="sym-138388"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::GetExplicitlyMutedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 37 · function

```
const TMap<FSoftObjectPath,FConcertReplication_ObjectMuteSetting> & UE::MultiUserClient::Replication::FMuteStateSynchronizer::GetExplicitlyMutedObjects() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ExplicitlyMutedObjects
```

<a id="sym-138389"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::GetExplicitlyUnmutedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 38 · function

```
const TMap<FSoftObjectPath,FConcertReplication_ObjectMuteSetting> & UE::MultiUserClient::Replication::FMuteStateSynchronizer::GetExplicitlyUnmutedObjects() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ExplicitlyUnmutedObjects
```

<a id="sym-138390"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateStateFromSuccessfulChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 44 · prototype

```
void UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateStateFromSuccessfulChange(const FConcertReplication_ChangeMuteState_Request & Request)
```

[Разбор связанной реализации](symbols-0139.md#sym-138381)

Комментарий исходника

```
Update the mute state after the local application has successfully changed mute state.
FMuteStateQueryService will eventually notify us of the change but this applies it instantaneously.
```

<a id="sym-138391"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::OnMuteStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 47 · function

```
FOnMuteStateChanged & UE::MultiUserClient::Replication::FMuteStateSynchronizer::OnMuteStateChanged()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnMuteStateChangedDelegate
```

<a id="sym-138392"></a>

## UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Muting/MuteStateSynchronizer.h, строка 65 · prototype

```
void UE::MultiUserClient::Replication::FMuteStateSynchronizer::UpdateFromServerState(const FConcertReplication_QueryMuteState_Response & NewMuteState)
```

[Разбор связанной реализации](symbols-0139.md#sym-138382)

Комментарий исходника

```
Updates MutedObjects from the mute state on the server.
```

<a id="sym-138393"></a>

## UE::MultiUserClient::Replication::Private::Combine

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 30 · function

```
EPresetState UE::MultiUserClient::Replication::Private::Combine(EPresetState Base,EPresetState New)
```

AST · строки 30–34

```
32 Возвращает Base == EPresetState::FailedToMapObjects && New == EPresetState::FailedToMapObjects ? EPresetState::FailedToMapObjects : EPresetState::Valid
```

<a id="sym-138394"></a>

## UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 36 · function

```
void UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromRequest(FConcertReplicationStream & Stream)
```

AST · строки 36–47

```
38 Объявляет — TMap<FSoftObjectPath, FConcertReplicatedObjectInfo>& ReplicationMap = Stream.BaseDescription.ReplicationMap.ReplicatedObjects;
39 Цикл — for (auto It = ReplicationMap.CreateIterator(); It; ++It)
41   Объявляет — const bool bIsEmpty = It->Value.PropertySelection.ReplicatedProperties.IsEmpty();
42   Если (bIsEmpty)
44     Вызывает It.RemoveCurrent()
```

<a id="sym-138395"></a>

## UE::MultiUserClient::Replication::Private::ProcessNonEmptyRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 49 · function

```
void UE::MultiUserClient::Replication::Private::ProcessNonEmptyRequest(const FConcertSessionClientInfo & ClientSessionInfo,FConcertReplication_PutState_Request & Request,const FMultiUserReplicationClientPreset * ClientSessionContent,const FConcertObjectReplicationMap & OriginalReplicationMap)
```

AST · строки 49–65

```
51 Объявляет — const FGuid& StreamId = MultiUserStreamID;
52 Объявляет — FConcertReplicationStream Stream { { .Identifier = StreamId, .ReplicationMap = OriginalReplicationMap } };
54 Вызывает RemoveEmptyObjectsFromRequest(Stream)
55 Записывает в Stream.BaseDescription.FrequencySettings значение ClientSessionContent->FrequencySettings
56 Вызывает Request.NewStreams.Add(ClientSessionInfo.ClientEndpointId, { TArray{ Stream } })
60 Объявляет — TArray<FConcertObjectInStreamID>& OwnedObjects = Request.NewAuthorityState.Add(ClientSessionInfo.ClientEndpointId).Objects;
61 Вызывает Algo::Transform(Stream.BaseDescription.ReplicationMap.ReplicatedObjects, OwnedObjects, [&StreamId](const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair) { return FConcertObjectInStreamID{ StreamId, Pair.Key }; })
```

<a id="sym-138396"></a>

## UE::MultiUserClient::Replication::Private::ProcessNonEmptyRequest::__anon0d31f52a0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 62 · function

```
UE::MultiUserClient::Replication::Private::ProcessNonEmptyRequest::__anon0d31f52a0102(const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&StreamId]
63 Возвращает FConcertObjectInStreamID{ StreamId, Pair.Key }
```

<a id="sym-138397"></a>

## UE::MultiUserClient::Replication::Private::AddClientToRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 67 · function

```
EPresetState UE::MultiUserClient::Replication::Private::AddClientToRequest(const FConcertSessionClientInfo & ClientSessionInfo,FConcertReplication_PutState_Request & Request,const UMultiUserReplicationSessionPreset & Preset,bool bClearUnreferencedClients)
```

AST · строки 67–112

```
74 Объявляет — const auto AddRequestToClearClient = [&Request, &ClientSessionInfo]() { Request.NewStreams.Add(ClientSessionInfo.ClientEndpointId, {}); };
79 Объявляет — const FMultiUserReplicationClientPreset* ClientSessionContent = Preset.GetClientContent(ClientSessionInfo.ClientInfo);
80 Если (!ClientSessionContent)
82   Если (bClearUnreferencedClients)
84     Вызывает AddRequestToClearClient()
86   Возвращает EPresetState::Valid
89 Объявляет — const FConcertObjectReplicationMap& OriginalReplicationMap = ClientSessionContent->ReplicationMap;
90 Если (OriginalReplicationMap.IsEmpty())
92   Вызывает AddRequestToClearClient()
93   Возвращает EPresetState::Valid
96 Вызывает check(GWorld)
97 Объявляет — const FConcertObjectReplicationMap TranslatedReplicationMap = ConcertSyncCore::RemapReplicationMap( OriginalReplicationMap, ClientSessionContent->ActorLabelRemappingData, *GWorld );
102 Если (TranslatedReplicationMap.IsEmpty())
104   Вызывает AddRequestToClearClient()
105   Возвращает EPresetState::FailedToMapObjects
107 Иначе
109   Вызывает ProcessNonEmptyRequest(ClientSessionInfo, Request, ClientSessionContent, TranslatedReplicationMap)
110   Возвращает EPresetState::Valid
```

<a id="sym-138398"></a>

## UE::MultiUserClient::Replication::Private::AddClientToRequest::__anon0d31f52a0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 75 · function

```
UE::MultiUserClient::Replication::Private::AddClientToRequest::__anon0d31f52a0202()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&Request, &ClientSessionInfo]
76 Вызывает Request.NewStreams.Add(ClientSessionInfo.ClientEndpointId, {})
```

<a id="sym-138399"></a>

## UE::MultiUserClient::Replication::Private::FillStreamAndAuthorityRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 114 · function

```
TOptional<EPresetState> UE::MultiUserClient::Replication::Private::FillStreamAndAuthorityRequest(FConcertReplication_PutState_Request & Request,const UMultiUserReplicationSessionPreset & Preset,const IConcertClientSession & Session,bool bClearUnreferencedClients)
```

AST · строки 114–135

```
122 Если (ensure(GWorld))
124   Объявляет — EPresetState PresetState = AddClientToRequest( { Session.GetSessionClientEndpointId(), Session.GetLocalClientInfo() }, Request, Preset, bClearUnreferencedClients );
127   Перебор — for (const FConcertSessionClientInfo& ClientSessionInfo : Session.GetSessionClients())
129     Объявляет — const EPresetState RemoteClientState = AddClientToRequest(ClientSessionInfo, Request, Preset, bClearUnreferencedClients);
130     Записывает в PresetState значение Combine(PresetState, RemoteClientState)
132   Возвращает PresetState
134 Возвращает {}
```

<a id="sym-138400"></a>

## UE::MultiUserClient::Replication::Private::FillMuteStateRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 137 · function

```
void UE::MultiUserClient::Replication::Private::FillMuteStateRequest(FConcertReplication_PutState_Request & Request,const UMultiUserReplicationSessionPreset & Preset,const IConcertClientSession & Session)
```

AST · строки 137–176

```
143 Объявляет — FConcertReplication_ChangeMuteState_Request& MuteRequest = Request.MuteChange;
144 Записывает в MuteRequest.Flags значение EConcertReplicationMuteRequestFlags::ClearMuteState
146 Объявляет — const auto IsReferencedByConnectedClient = [&Request, &Session](const FSoftObjectPath& ObjectPath) { return Algo::AnyOf(Request.NewStreams, [&Session, &ObjectPath](const TPair<FGuid, FConcertReplicationStreamArray>& ClientContent) { const FGuid& EndpointId = ClientContent.Key; FConcertSessionClientInfo Dummy; const bool bIsConnected = Session.GetSessionClientEndpointId() == EndpointId || Session.FindSessionClient(EndpointId, Dummy); // Case: User muted Floor but only Floor.StaticMeshComponent0 is replicated. Hence, also look for child objects being referenced. const bool bIsReferenced = ConcertSyncCore::IsObjectOrChildReferenced(ClientContent.Value.Streams, ObjectPath); return bIsConnected && bIsReferenced; }); };
161 Объявляет — const FMultiUserMuteSessionContent& MuteContent = Preset.GetMuteContent();
162 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& MutedObject : MuteContent.MutedObjects)
164   Если (IsReferencedByConnectedClient(MutedObject.Key))
166     Вызывает MuteRequest.ObjectsToMute.Add(MutedObject.Key, MutedObject.Value)
169 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& UnmutedObject : MuteContent.UnmutedObjects)
171   Если (IsReferencedByConnectedClient(UnmutedObject.Key))
173     Вызывает MuteRequest.ObjectsToUnmute.Add(UnmutedObject.Key, UnmutedObject.Value)
```

<a id="sym-138401"></a>

## UE::MultiUserClient::Replication::Private::FillMuteStateRequest::__anon0d31f52a0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 147 · function

```
UE::MultiUserClient::Replication::Private::FillMuteStateRequest::__anon0d31f52a0302(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 147–159

```
146 Захват лямбды — [&Request, &Session]
148 Возвращает Algo::AnyOf(Request.NewStreams, [&Session, &ObjectPath](const TPair<FGuid, FConcertReplicationStreamArray>& ClientContent) { const FGuid& EndpointId = ClientContent.Key; FConcertSessionClientInfo Dummy; const bool bIsConnected = Session.GetSessionClientEndpointId() == EndpointId || Session.FindSessionClient(EndpointId, Dummy); // Case: User muted Floor but only Floor.StaticMeshComponent0 is replicated. Hence, also look for child objects being referenced. const bool bIsReferenced = ConcertSyncCore::IsObjectOrChildReferenced(ClientContent.Value.Streams, ObjectPath); return bIsConnected && bIsReferenced; })
```

<a id="sym-138402"></a>

## UE::MultiUserClient::Replication::Private::FillMuteStateRequest::__anon0d31f52a0302::__anon0d31f52a0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 149 · function

```
UE::MultiUserClient::Replication::Private::FillMuteStateRequest::__anon0d31f52a0302::__anon0d31f52a0402(const TPair<FGuid, FConcertReplicationStreamArray>& ClientContent)
```

Лямбда AST · строки 149–158

```
148 Захват лямбды — [&Session, &ObjectPath]
150 Объявляет — const FGuid& EndpointId = ClientContent.Key;
151 Объявляет — FConcertSessionClientInfo Dummy;
153 Объявляет — const bool bIsConnected = Session.GetSessionClientEndpointId() == EndpointId || Session.FindSessionClient(EndpointId, Dummy);
155 Объявляет — const bool bIsReferenced = ConcertSyncCore::IsObjectOrChildReferenced(ClientContent.Value.Streams, ObjectPath);
157 Возвращает bIsConnected && bIsReferenced
```

<a id="sym-138403"></a>

## UE::MultiUserClient::Replication::Private::BuildRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 178 · function

```
TPair<FConcertReplication_PutState_Request,TOptional<EPresetState>> UE::MultiUserClient::Replication::Private::BuildRequest(const UMultiUserReplicationSessionPreset & Preset,const IConcertClientSession & Session,EApplyPresetFlags Flags)
```

AST · строки 178–194

```
184 Объявляет — FConcertReplication_PutState_Request Request;
186 Объявляет — const bool bClearUnreferencedClients = EnumHasAnyFlags(Flags, EApplyPresetFlags::ClearUnreferencedClients);
187 Объявляет — const TOptional<EPresetState> PresetState = FillStreamAndAuthorityRequest(Request, Preset, Session, bClearUnreferencedClients);
191 Вызывает FillMuteStateRequest(Request, Preset, Session)
193 Возвращает { MoveTemp(Request), PresetState }
```

<a id="sym-138404"></a>

## UE::MultiUserClient::Replication::Private::ExtractErrorCode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 196 · function

```
EReplaceSessionContentErrorCode UE::MultiUserClient::Replication::Private::ExtractErrorCode(const FConcertReplication_PutState_Response & Response)
```

AST · строки 196–210

```
198 Выбор ветви — switch (Response.ResponseCode)
200   Ветка EConcertReplicationPutStateResponseCode::Success
200     Возвращает EReplaceSessionContentErrorCode::Success
201   Ветка EConcertReplicationPutStateResponseCode::Timeout
201     Возвращает EReplaceSessionContentErrorCode::Timeout
202   Ветка EConcertReplicationPutStateResponseCode::FeatureDisabled
202     Возвращает EReplaceSessionContentErrorCode::FeatureDisabled
204   Ветка EConcertReplicationPutStateResponseCode::ClientUnknown
204     Операция — [[fallthrough]];
205   Ветка EConcertReplicationPutStateResponseCode::StreamError
205     Операция — [[fallthrough]];
206   Ветка EConcertReplicationPutStateResponseCode::AuthorityConflict
206     Операция — [[fallthrough]];
207   Ветка EConcertReplicationPutStateResponseCode::MuteError
207     Операция — [[fallthrough]];
208   Ветка default
208     Возвращает EReplaceSessionContentErrorCode::Rejected
```

<a id="sym-138405"></a>

## UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 212 · function

```
void UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromLocalClient(ConcertSharedSlate::IEditableReplicationStreamModel & EditModel)
```

AST · строки 212–224

```
214 Объявляет — TArray<FSoftObjectPath> EmptyObjects;
215 Вызывает EditModel.ForEachReplicatedObject([&EditModel, &EmptyObjects](const FSoftObjectPath& Object) { if (EditModel.GetNumProperties(Object) == 0) { EmptyObjects.Add(Object); } return EBreakBehavior::Continue; })
223 Вызывает EditModel.RemoveObjects(EmptyObjects)
```

<a id="sym-138406"></a>

## UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromLocalClient::__anon0d31f52a0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 216 · function

```
UE::MultiUserClient::Replication::Private::RemoveEmptyObjectsFromLocalClient::__anon0d31f52a0502(const FSoftObjectPath& Object)
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [&EditModel, &EmptyObjects]
217 Если (EditModel.GetNumProperties(Object) == 0)
219   Вызывает EmptyObjects.Add(Object)
221 Возвращает EBreakBehavior::Continue
```

<a id="sym-138407"></a>

## UE::MultiUserClient::Replication::Private::DetermineSavedClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 226 · function

```
TArray<TPair<const FOnlineClient *,FConcertClientInfo>> UE::MultiUserClient::Replication::Private::DetermineSavedClients(const FOnlineClientManager & ClientManager,const IConcertClientSession & Session,const FSavePresetOptions & Options)
```

AST · строки 226–252

```
232 Объявляет — TArray<TPair<const FOnlineClient*, FConcertClientInfo>> IncludedClients;
233 Вызывает ClientManager.ForEachClient([&Session, &IncludedClients, &Options](const FOnlineClient& Client) { FConcertClientInfo ClientInfo; const bool bGotClientInfo = ClientUtils::GetClientDisplayInfo(Session, Client.GetEndpointId(), ClientInfo); if (!ensure(bGotClientInfo)) { return EBreakBehavior::Continue; } const bool bIsFilteredOut = Options.ClientFilterDelegate.IsBound() && Options.ClientFilterDelegate.Execute(ClientInfo) == EFilterResult::Exclude; if (bIsFilteredOut) { return EBreakBehavior::Continue; } IncludedClients.Emplace(&Client, ClientInfo); return EBreakBehavior::Continue; })
251 Возвращает IncludedClients
```

<a id="sym-138408"></a>

## UE::MultiUserClient::Replication::Private::DetermineSavedClients::__anon0d31f52a0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 234 · function

```
UE::MultiUserClient::Replication::Private::DetermineSavedClients::__anon0d31f52a0602(const FOnlineClient& Client)
```

Лямбда AST · строки 234–250

```
233 Захват лямбды — [&Session, &IncludedClients, &Options]
235 Объявляет — FConcertClientInfo ClientInfo;
236 Объявляет — const bool bGotClientInfo = ClientUtils::GetClientDisplayInfo(Session, Client.GetEndpointId(), ClientInfo);
237 Если (!ensure(bGotClientInfo))
239   Возвращает EBreakBehavior::Continue
242 Объявляет — const bool bIsFilteredOut = Options.ClientFilterDelegate.IsBound() && Options.ClientFilterDelegate.Execute(ClientInfo) == EFilterResult::Exclude;
243 Если (bIsFilteredOut)
245   Возвращает EBreakBehavior::Continue
248 Вызывает IncludedClients.Emplace(&Client, ClientInfo)
249 Возвращает EBreakBehavior::Continue
```

<a id="sym-138409"></a>

## UE::MultiUserClient::Replication::FPresetManager::FPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 257 · function

```
UE::MultiUserClient::Replication::FPresetManager::FPresetManager(const IConcertSyncClient & SyncClient,const FOnlineClientManager & ClientManager,const FMuteStateSynchronizer & MuteStateSynchronizer)
```

AST · строки 257–268

```
262 Инициализирует — : SyncClient(SyncClient) , ClientManager(ClientManager) , MuteStateSynchronizer(MuteStateSynchronizer)
266 Объявляет — IConcertClientReplicationManager& ReplicationManager = *SyncClient.GetReplicationManager();
267 Вызывает ReplicationManager.OnPostRemoteEditApplied().AddRaw(this, &FPresetManager::OnPostRemoteEditApplied)
```

<a id="sym-138410"></a>

## UE::MultiUserClient::Replication::FPresetManager::~FPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 270 · function

```
UE::MultiUserClient::Replication::FPresetManager::~FPresetManager()
```

AST · строки 270–280

```
272 Объявляет — IConcertClientReplicationManager& ReplicationManager = *SyncClient.GetReplicationManager();
273 Вызывает ReplicationManager.OnPostRemoteEditApplied().RemoveAll(this)
275 Если (InProgressSessionReplacementOp)
277   Вызывает InProgressSessionReplacementOp->EmplaceValue(FReplaceSessionContentResult{ EReplaceSessionContentErrorCode::Cancelled })
278   Вызывает InProgressSessionReplacementOp.Reset()
```

<a id="sym-138411"></a>

## UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 282 · function

```
TFuture<FReplaceSessionContentResult> UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset(const UMultiUserReplicationSessionPreset & Preset,EApplyPresetFlags Flags)
```

AST · строки 282–327

```
284 Если (!ensure(!IsPresetChangeInProgress()))
286   Возвращает MakeFulfilledPromise<FReplaceSessionContentResult>(EReplaceSessionContentErrorCode::InProgress).GetFuture()
289 Объявляет — const TSharedPtr<IConcertClientSession> Session = SyncClient.GetConcertClient()->GetCurrentSession();
290 Если (!ensure(Session))
292   Возвращает MakeFulfilledPromise<FReplaceSessionContentResult>(EReplaceSessionContentErrorCode::Timeout).GetFuture()
295 Объявляет — const auto[Request, PresetState] = Private::BuildRequest(Preset, *Session, Flags);
296 Если (!PresetState || *PresetState == Private::EPresetState::FailedToMapObjects)
298   Объявляет — const EReplaceSessionContentErrorCode ErrorCode = PresetState ? EReplaceSessionContentErrorCode::NoObjectsFound : EReplaceSessionContentErrorCode::NoWorld;
300   Возвращает MakeFulfilledPromise<FReplaceSessionContentResult>(ErrorCode).GetFuture()
303 Записывает в InProgressSessionReplacementOp значение MakeShared<TPromise<FReplaceSessionContentResult>>()
304 Вызывает SyncClient.GetReplicationManager() ->PutClientState(Request) .Next( [this, WeakPromise = TWeakPtr<TPromise<FReplaceSessionContentResult>>(InProgressSessionReplacementOp)] (FConcertReplication_PutState_Response&& Response) { // If WeakPromise is stale, the request completes after our owning FPresetManager has been destroyed. // In that case, it is not safe to access this. if (const TSharedPtr<TPromise<FReplaceSessionContentResult>> PromisePin = WeakPromise.Pin()) { // Destroy before emplacing promise because its future may trigger another ReplaceSessionContentWithPreset call (unlikely); PromisePin will keep it alive for now. InProgressSessionReplacementOp.Reset(); PromisePin->EmplaceValue(Private::ExtractErrorCode(Response)); // The client may have added an object via the Add button but not assigned any properties. // Those empty objects exist locally only and were never submitted to the server. // Remove those because it is a client expectation that the final list only contains the objects that were in the preset. ConcertSharedSlate::IEditableReplicationStreamModel& EditModel = *ClientManager.GetLocalClient().GetClientEditModel(); Private::RemoveEmptyObjectsFromLocalClient(EditModel); } })
326 Возвращает InProgressSessionReplacementOp->GetFuture()
```

<a id="sym-138412"></a>

## UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset::__anon0d31f52a0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 309 · function

```
UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset::__anon0d31f52a0702(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 309–324

```
307 Захват лямбды — [this, WeakPromise = TWeakPtr<TPromise<FReplaceSessionContentResult>>(InProgressSessionReplacementOp)]
312 Если (const TSharedPtr<TPromise<FReplaceSessionContentResult>> PromisePin = WeakPromise.Pin())
315   Вызывает InProgressSessionReplacementOp.Reset()
316   Вызывает PromisePin->EmplaceValue(Private::ExtractErrorCode(Response))
321   Объявляет — ConcertSharedSlate::IEditableReplicationStreamModel& EditModel = *ClientManager.GetLocalClient().GetClientEditModel();
322   Вызывает Private::RemoveEmptyObjectsFromLocalClient(EditModel)
```

<a id="sym-138413"></a>

## UE::MultiUserClient::Replication::FPresetManager::CanSavePreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 329 · function

```
ECanSaveResult UE::MultiUserClient::Replication::FPresetManager::CanSavePreset(const FSavePresetOptions & Options) const
```

AST · строки 329–338

```
331 Объявляет — const TSharedPtr<IConcertClientSession> Session = SyncClient.GetConcertClient()->GetCurrentSession();
332 Вызывает checkf(Session, TEXT("FPresetManager is only supposed to exist while in a session"))
334 Объявляет — const TArray<TPair<const FOnlineClient*, FConcertClientInfo>> IncludedClients = Private::DetermineSavedClients(ClientManager, *Session, Options);
335 Возвращает IncludedClients.IsEmpty() ? ECanSaveResult::NoClients : ECanSaveResult::Yes
```

<a id="sym-138414"></a>

## UE::MultiUserClient::Replication::FPresetManager::ExportToPresetAndSaveAs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 340 · function

```
UMultiUserReplicationSessionPreset * UE::MultiUserClient::Replication::FPresetManager::ExportToPresetAndSaveAs(const FSavePresetOptions & Options)
```

AST · строки 340–349

```
342 Объявляет — UMultiUserReplicationSessionPreset* Preset = ExportToPreset(Options);
343 Если (Preset)
345   Объявляет — TArray<UObject*> SavedAssets;
346   Вызывает FEditorFileUtils::SaveAssetsAs({ Preset }, SavedAssets)
348 Возвращает Preset
```

<a id="sym-138415"></a>

## UE::MultiUserClient::Replication::FPresetManager::ExportToPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 351 · function

```
UMultiUserReplicationSessionPreset * UE::MultiUserClient::Replication::FPresetManager::ExportToPreset(const FSavePresetOptions & Options) const
```

AST · строки 351–393

```
353 Объявляет — const TSharedPtr<IConcertClientSession> Session = SyncClient.GetConcertClient()->GetCurrentSession();
354 Вызывает checkf(Session, TEXT("FPresetManager is only supposed to exist while in a session"))
356 Объявляет — const TArray<TPair<const FOnlineClient*, FConcertClientInfo>> IncludedClients = Private::DetermineSavedClients(ClientManager, *Session, Options);
357 Если (IncludedClients.IsEmpty())
359   Возвращает nullptr
362 Объявляет — UMultiUserReplicationSessionPreset* Preset = NewObject<UMultiUserReplicationSessionPreset>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMultiUserReplicationSessionPreset::StaticClass(), TEXT("ReplicationPreset")), // Mark as transient so FEditorFileUtils::SaveAssetsAs creates a new package for the object. RF_Transient );
368 Перебор — for (const TPair<const FOnlineClient*, FConcertClientInfo>& ClientData : IncludedClients)
370   Объявляет — const auto[Client, ClientInfo] = ClientData;
371   Объявляет — UMultiUserReplicationStream* CopiedClientStream = Client->GetClientStreamObject();
372   Объявляет — FMultiUserReplicationClientPreset* TargetClientPreset = Preset->AddClientIfUnique(ClientInfo, MultiUserStreamID);
373   Если (!TargetClientPreset)
375     Вызывает UE_LOGF(LogConcert, Warning, "There are multiple clients with display name %ls and device name %ls in the session. Only the 1st encountered will be saved into the preset. Did you perhaps launch 2 editors on the same machine (if so you can use -CONCERTDISPLAYNAME)?", *ClientInfo.DisplayName, *ClientInfo.DeviceName )
380     Переходит к следующей итерации — continue;
383   Записывает в TargetClientPreset->ReplicationMap значение CopiedClientStream->ReplicationMap
384   Записывает в TargetClientPreset->FrequencySettings значение Client->GetStreamSynchronizer().GetFrequencySettings()
385   Записывает в TargetClientPreset->ActorLabelRemappingData значение ConcertSyncCore::GenerateRemappingData(TargetClientPreset->ReplicationMap)
388 Вызывает Preset->SetMuteContent( FMultiUserMuteSessionContent(MuteStateSynchronizer.GetExplicitlyMutedObjects(), MuteStateSynchronizer.GetExplicitlyUnmutedObjects()) )
392 Возвращает Preset
```

<a id="sym-138416"></a>

## UE::MultiUserClient::Replication::FPresetManager::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.cpp, строка 395 · function

```
void UE::MultiUserClient::Replication::FPresetManager::OnPostRemoteEditApplied(const ConcertSyncClient::Replication::FRemoteEditEvent & Event) const
```

AST · строки 395–405

```
397 Если (Event.Reason == EConcertReplicationChangeClientReason::PutRequest)
402   Объявляет — ConcertSharedSlate::IEditableReplicationStreamModel& EditModel = *ClientManager.GetLocalClient().GetClientEditModel();
403   Вызывает Private::RemoveEmptyObjectsFromLocalClient(EditModel)
```

<a id="sym-138417"></a>

## UE::MultiUserClient::Replication::FPresetManager::FPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 34 · prototype

```
UE::MultiUserClient::Replication::FPresetManager::FPresetManager(const IConcertSyncClient & SyncClient UE_LIFETIMEBOUND,const FOnlineClientManager & ClientManager UE_LIFETIMEBOUND,const FMuteStateSynchronizer & MuteStateSynchronizer UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138418"></a>

## UE::MultiUserClient::Replication::FPresetManager::~FPresetManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 39 · prototype

```
UE::MultiUserClient::Replication::FPresetManager::~FPresetManager()
```

[Разбор связанной реализации](symbols-0139.md#sym-138410)

<a id="sym-138419"></a>

## UE::MultiUserClient::Replication::FPresetManager::IsPresetChangeInProgress

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 42 · function

```
bool UE::MultiUserClient::Replication::FPresetManager::IsPresetChangeInProgress() const
```

Возвращает результат InProgressSessionReplacementOp.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает InProgressSessionReplacementOp.IsValid()
```

<a id="sym-138420"></a>

## UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 45 · prototype

```
TFuture<FReplaceSessionContentResult> UE::MultiUserClient::Replication::FPresetManager::ReplaceSessionContentWithPreset(const UMultiUserReplicationSessionPreset & Preset,EApplyPresetFlags Flags=EApplyPresetFlags::None)
```

[Разбор связанной реализации](symbols-0139.md#sym-138411)

Комментарий исходника

```
Applies Preset to all clients in the session.
```

<a id="sym-138421"></a>

## UE::MultiUserClient::Replication::FPresetManager::CanSavePreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 48 · prototype

```
ECanSaveResult UE::MultiUserClient::Replication::FPresetManager::CanSavePreset(const FSavePresetOptions & Options={}) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138413)

Комментарий исходника

```
@return Whether a preset can be saved (i.e. at least one client is included).
```

<a id="sym-138422"></a>

## UE::MultiUserClient::Replication::FPresetManager::ExportToPresetAndSaveAs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 53 · prototype

```
UMultiUserReplicationSessionPreset * UE::MultiUserClient::Replication::FPresetManager::ExportToPresetAndSaveAs(const FSavePresetOptions & Options={})
```

[Разбор связанной реализации](symbols-0139.md#sym-138414)

Комментарий исходника

```
Exports the current session content to a preset, asks the user where to save it, then saves it.
@return A future that finishes when saving has completed.
```

<a id="sym-138423"></a>

## UE::MultiUserClient::Replication::FPresetManager::ExportToPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 68 · prototype

```
UMultiUserReplicationSessionPreset * UE::MultiUserClient::Replication::FPresetManager::ExportToPreset(const FSavePresetOptions & Options) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138415)

Комментарий исходника

```
Exports the current session content to a preset.
```

<a id="sym-138424"></a>

## UE::MultiUserClient::Replication::FPresetManager::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetManager.h, строка 71 · prototype

```
void UE::MultiUserClient::Replication::FPresetManager::OnPostRemoteEditApplied(const ConcertSyncClient::Replication::FRemoteEditEvent &) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138416)

Комментарий исходника

```
Called when the local client receives a remote edit.
```

<a id="sym-138425"></a>

## UE::MultiUserClient::Replication::ForEachSavedActorLabel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/PresetUtils.h, строка 16 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,const FSoftObjectPath &,const FString &> void UE::MultiUserClient::Replication::ForEachSavedActorLabel(const UMultiUserReplicationSessionPreset & Preset,TLambda && Callback)
```

AST · строки 16–30

```
18 Перебор — for (const FMultiUserReplicationClientPreset& ClientPreset : Preset.GetClientPresets())
20   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicationRemappingData_Actor>& Pair : ClientPreset.ActorLabelRemappingData.ActorData)
22     Объявляет — const FSoftObjectPath& ActorPath = Pair.Key;
23     Объявляет — const FString& Label = Pair.Value.Label;
24     Если (Callback(ActorPath, Label) == EBreakBehavior::Break)
26       Завершает вызов без значения
```

<a id="sym-138426"></a>

## UE::MultiUserClient::Replication::FReplaceSessionContentResult::FReplaceSessionContentResult

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/ReplaceSessionContentResult.h, строка 36 · function

```
UE::MultiUserClient::Replication::FReplaceSessionContentResult::FReplaceSessionContentResult(EReplaceSessionContentErrorCode ErrorCode=EReplaceSessionContentErrorCode::Success)
```

AST · строки 36–38

```
37 Инициализирует — : ErrorCode(ErrorCode)
38 Пустое тело функции.
```

<a id="sym-138427"></a>

## UE::MultiUserClient::Replication::FReplaceSessionContentResult::IsSuccess

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/ReplaceSessionContentResult.h, строка 40 · function

```
bool UE::MultiUserClient::Replication::FReplaceSessionContentResult::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EReplaceSessionContentErrorCode::Success.

AST · строки 40–40

```
40 Возвращает ErrorCode == EReplaceSessionContentErrorCode::Success
```

<a id="sym-138428"></a>

## UE::MultiUserClient::Replication::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/SavePresetOptions.h, строка 19 · prototype

```
UE::MultiUserClient::Replication::ENUM_CLASS_FLAGS(EApplyPresetFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-138429"></a>

## UE::MultiUserClient::Replication::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Preset/SavePresetOptions.h, строка 22 · prototype

```
UE::MultiUserClient::Replication::DECLARE_DELEGATE_RetVal_OneParam(EFilterResult,FFilterClientForPreset,const FConcertClientInfo &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (EFilterResult,FFilterClientForPreset,const FConcertClientInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-138430"></a>

## UE::MultiUserClient::Replication::__anone5040bf10102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::__anone5040bf10102()
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает &UMultiUserReplicationSettings::Get()->ReplicationEditorSettings
```

<a id="sym-138431"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::FMultiUserStreamExtender

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 13 · function

```
UE::MultiUserClient::Replication::FMultiUserStreamExtender::FMultiUserStreamExtender(const FGuid & InClientId,FReplicationDiscoveryContainer & InRegisteredExtenders)
```

AST · строки 13–22

```
14 Инициализирует — : ClientId(InClientId) , ExtendBySettings( // Use MU settings for auto adding properties & objects TAttribute<const FConcertStreamObjectAutoBindingRules*>::CreateLambda([]() { return &UMultiUserReplicationSettings::Get()->ReplicationEditorSettings; })) , RegisteredExtenders(InRegisteredExtenders)
22 Пустое тело функции.
```

<a id="sym-138432"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 24 · function

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStream(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context)
```

AST · строки 24–31

```
26 Если (bShouldExtend)
28   Вызывает ExtendBySettings.ExtendStream(ExtendedObject, Context)
29   Вызывает ExtendStreamWithRegisteredDiscoverers(ExtendedObject, Context)
```

<a id="sym-138433"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 33 · function

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context) const
```

AST · строки 33–56

```
35 Операция — class FDiscoveryContext : public IReplicationDiscoveryContext { ConcertSharedSlate::IStreamExtensionContext& Context; public: explicit FDiscoveryContext(ConcertSharedSlate::IStreamExtensionContext& InContext) : Context(InContext) {} virtual void AddPropertyTo(UObject& Object, FConcertPropertyChain PropertyChain) override { Context.AddPropertyTo(Object, MoveTemp(PropertyChain)); } virtual void AddAdditionalObject(UObject& Object) override { Context.AddAdditionalObject(Object); } }
54 Объявляет — FDiscoveryContext MultiUserContext(Context);
55 Вызывает RegisteredExtenders.DiscoverReplicationSettings({ ExtendedObject, ClientId, MultiUserContext })
```

<a id="sym-138434"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::FDiscoveryContext

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 40 · function

```
UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::FDiscoveryContext(ConcertSharedSlate::IStreamExtensionContext & InContext)
```

AST · строки 40–42

```
41 Инициализирует — : Context(InContext)
42 Пустое тело функции.
```

<a id="sym-138435"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::AddPropertyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 44 · function

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::AddPropertyTo(UObject & Object,FConcertPropertyChain PropertyChain)
```

AST · строки 44–47

```
46 Вызывает Context.AddPropertyTo(Object, MoveTemp(PropertyChain))
```

<a id="sym-138436"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::AddAdditionalObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.cpp, строка 48 · function

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers::FDiscoveryContext::AddAdditionalObject(UObject & Object)
```

Передаёт управление Context.AddAdditionalObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Context.AddAdditionalObject(Object)
```

<a id="sym-138437"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::FMultiUserStreamExtender

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FMultiUserStreamExtender::FMultiUserStreamExtender(const FGuid & InClientId,FReplicationDiscoveryContainer & InRegisteredExtenders)
```

[Разбор связанной реализации](symbols-0139.md#sym-138431)

Комментарий исходника

```
@param InClientId The ID of the owning FReplicationClient instance.
@param InRegisteredExtenders Holds all IReplicationDiscoverer that were registered to Multi User. The caller ensures it outlives the constructed instance.
```

<a id="sym-138438"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::SetShouldExtend

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.h, строка 35 · function

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::SetShouldExtend(bool bValue)
```

Выполняет присваивание bShouldExtend из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bShouldExtend значение bValue
```

<a id="sym-138439"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.h, строка 38 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStream(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context)
```

[Разбор связанной реализации](symbols-0139.md#sym-138432)

Комментарий исходника

```
~ Begin IStreamExtender Interface
```

<a id="sym-138440"></a>

## UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/MultiUserStreamExtender.h, строка 54 · prototype

```
void UE::MultiUserClient::Replication::FMultiUserStreamExtender::ExtendStreamWithRegisteredDiscoverers(UObject & ExtendedObject,ConcertSharedSlate::IStreamExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138433)

<a id="sym-138441"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::AddDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.cpp, строка 7 · function

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::AddDiscoverer(TSharedRef<IReplicationDiscoverer> Discoverer)
```

AST · строки 7–10

```
9 Вызывает Discoverers.AddUnique(MoveTemp(Discoverer))
```

<a id="sym-138442"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::RemoveDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.cpp, строка 12 · function

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::RemoveDiscoverer(const TSharedRef<IReplicationDiscoverer> & Discoverer)
```

Передаёт управление Discoverers.RemoveSingle с аргументами Discoverer. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Discoverers.RemoveSingle(Discoverer)
```

<a id="sym-138443"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.cpp, строка 17 · function

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::DiscoverReplicationSettings(const FReplicationDiscoveryParams & Params)
```

AST · строки 17–26

```
20 Цикл — for (int32 Index = Discoverers.Num() - 1; Discoverers.IsValidIndex(Index); --Index)
22   Объявляет — const TSharedRef<IReplicationDiscoverer>& Discoverer = Discoverers[Index];
23   Вызывает Discoverer->DiscoverReplicationSettings(Params)
```

<a id="sym-138444"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::AddDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.h, строка 24 · prototype

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::AddDiscoverer(TSharedRef<IReplicationDiscoverer> Discoverer)
```

[Разбор связанной реализации](symbols-0139.md#sym-138441)

<a id="sym-138445"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::RemoveDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.h, строка 25 · prototype

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::RemoveDiscoverer(const TSharedRef<IReplicationDiscoverer> & Discoverer)
```

[Разбор связанной реализации](symbols-0139.md#sym-138442)

<a id="sym-138446"></a>

## UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/Discovery/ReplicationDiscoveryContainer.h, строка 28 · prototype

```
void UE::MultiUserClient::Replication::FReplicationDiscoveryContainer::DiscoverReplicationSettings(const FReplicationDiscoveryParams & Params)
```

[Разбор связанной реализации](symbols-0139.md#sym-138443)

Комментарий исходника

```
~ Begin IReplicationDiscovery Interface
```

<a id="sym-138447"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 24 · prototype

```
FGuid UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetStreamId() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138448"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 27 · prototype

```
const FConcertObjectReplicationMap & UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetServerState() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138449"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 30 · prototype

```
const FConcertStreamFrequencySettings & UE::MultiUserClient::Replication::IClientStreamSynchronizer::GetFrequencySettings() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138450"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::IClientStreamSynchronizer::DECLARE_MULTICAST_DELEGATE(FOnServerStateChanged)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServerStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-138451"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::OnServerStreamChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 34 · prototype

```
FOnServerStateChanged & UE::MultiUserClient::Replication::IClientStreamSynchronizer::OnServerStreamChanged()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138452"></a>

## UE::MultiUserClient::Replication::IClientStreamSynchronizer::~IClientStreamSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 36 · prototype

```
UE::MultiUserClient::Replication::IClientStreamSynchronizer::~IClientStreamSynchronizer()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-138453"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_Base::OnServerStreamChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/IClientStreamSynchronizer.h, строка 46 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FStreamSynchronizer_Base::OnServerStreamChanged()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnServerStateChangedDelegate
```

<a id="sym-138454"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::FStreamChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FStreamChangeTracker::FStreamChangeTracker(IClientStreamSynchronizer & InStreamSynchronizer,TAttribute<FConcertObjectReplicationMap * > InStreamWithInProgressChangesAttribute,FOnModifyReplicationMap InOnModifyReplicationMapDelegate)
```

AST · строки 14–25

```
19 Инициализирует — : StreamSynchronizer(InStreamSynchronizer) , StreamWithInProgressChangesAttribute(MoveTemp(InStreamWithInProgressChangesAttribute)) , OnModifyReplicationMapDelegate(MoveTemp(InOnModifyReplicationMapDelegate))
23 Вызывает check(InStreamWithInProgressChangesAttribute.IsBound() || InStreamWithInProgressChangesAttribute.IsSet())
24 Вызывает StreamSynchronizer.OnServerStreamChanged().AddRaw(this, &FStreamChangeTracker::RefreshChangesCache)
```

<a id="sym-138455"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::~FStreamChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FStreamChangeTracker::~FStreamChangeTracker()
```

AST · строки 27–30

```
29 Вызывает StreamSynchronizer.OnServerStreamChanged().RemoveAll(this)
```

<a id="sym-138456"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::RefreshChangesCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 32 · function

```
void UE::MultiUserClient::Replication::FStreamChangeTracker::RefreshChangesCache()
```

AST · строки 32–35

```
34 Записывает в CachedDeltaChange значение DiffChanges()
```

<a id="sym-138457"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::HasChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 37 · function

```
bool UE::MultiUserClient::Replication::FStreamChangeTracker::HasChanges() const
```

AST · строки 37–40

```
39 Возвращает !CachedDeltaChange.ObjectsToPut.IsEmpty() || !CachedDeltaChange.ObjectsToRemove.IsEmpty()
```

<a id="sym-138458"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DoesObjectHavePropertiesAfterSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 42 · function

```
bool UE::MultiUserClient::Replication::FStreamChangeTracker::DoesObjectHavePropertiesAfterSubmit(const FSoftObjectPath & ObjectPath) const
```

AST · строки 42–57

```
44 Объявляет — const EObjectChangeType ChangeType = GetObjectChanges(ObjectPath);
45 Выбор ветви — switch (ChangeType)
47   Ветка EObjectChangeType::NoChange
47     Возвращает StreamSynchronizer.GetServerState().ReplicatedObjects.Contains(ObjectPath)
49   Ветка EObjectChangeType::PropertiesModified
49     Возвращает true
50   Ветка EObjectChangeType::Added
50     Возвращает true
52   Ветка EObjectChangeType::Removed
52     Возвращает false
53   Ветка default
54     Вызывает checkNoEntry()
55     Возвращает false
```

<a id="sym-138459"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::GetPropertiesAfterSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 59 · function

```
const FConcertPropertySelection * UE::MultiUserClient::Replication::FStreamChangeTracker::GetPropertiesAfterSubmit(const FSoftObjectPath & ObjectPath) const
```

AST · строки 59–71

```
61 Объявляет — const FGuid StreamId = StreamSynchronizer.GetStreamId();
62 Объявляет — const FConcertObjectInStreamID ObjectId { StreamId, ObjectPath };
63 Объявляет — const FConcertReplication_ChangeStream_PutObject* PutObject = CachedDeltaChange.ObjectsToPut.Find(ObjectId);
64 Если (PutObject && !PutObject->Properties.ReplicatedProperties.IsEmpty())
66   Возвращает &PutObject->Properties
69 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = StreamSynchronizer.GetServerState().ReplicatedObjects.Find(ObjectPath);
70 Возвращает ObjectInfo ? &ObjectInfo->PropertySelection : nullptr
```

<a id="sym-138460"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::GetObjectChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 73 · function

```
FStreamChangeTracker::EObjectChangeType UE::MultiUserClient::Replication::FStreamChangeTracker::GetObjectChanges(const FSoftObjectPath & Object) const
```

AST · строки 73–90

```
75 Объявляет — const FGuid StreamId = StreamSynchronizer.GetStreamId();
76 Объявляет — const FConcertObjectInStreamID ObjectId { StreamId, Object };
77 Если (CachedDeltaChange.ObjectsToRemove.Contains(ObjectId))
79   Возвращает EObjectChangeType::Removed
82 Объявляет — const FConcertReplication_ChangeStream_PutObject* PutObject = CachedDeltaChange.ObjectsToPut.Find(ObjectId);
83 Если (!PutObject)
85   Возвращает EObjectChangeType::NoChange
88 Объявляет — const bool bObjectIsOnServer = StreamSynchronizer.GetServerState().ReplicatedObjects.Contains(Object);
89 Возвращает bObjectIsOnServer ? EObjectChangeType::PropertiesModified : EObjectChangeType::Added
```

<a id="sym-138461"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 92 · function

```
FStreamChangelist UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Changed)
```

AST · строки 92–108

```
99 Объявляет — FConcertObjectReplicationMap Cleansed = Changed;
100 Вызывает ConcertSyncCore::Replication::ChangeStreamUtils::IterateInvalidEntries(Changed, [&Cleansed](const FSoftObjectPath& InvalidObject, const FConcertReplicatedObjectInfo&) { Cleansed.ReplicatedObjects.Remove(InvalidObject); return EBreakBehavior::Continue; })
106 Объявляет — FConcertReplication_ChangeStream_Request Request = ConcertSyncCore::Replication::ChangeStreamUtils::BuildRequestFromDiff(StreamId, Base, Cleansed);
107 Возвращает { MoveTemp(Request.ObjectsToRemove), MoveTemp(Request.ObjectsToPut) }
```

<a id="sym-138462"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges::__anon5ccc2c130102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.cpp, строка 101 · function

```
UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges::__anon5ccc2c130102(const FSoftObjectPath& InvalidObject, const FConcertReplicatedObjectInfo&)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [&Cleansed]
102 Вызывает Cleansed.ReplicatedObjects.Remove(InvalidObject)
103 Возвращает EBreakBehavior::Continue
```

<a id="sym-138463"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::FStreamChangeTracker::DECLARE_DELEGATE(FOnModifyReplicationMap)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModifyReplicationMap). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-138464"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::FStreamChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 31 · prototype

```
UE::MultiUserClient::Replication::FStreamChangeTracker::FStreamChangeTracker(IClientStreamSynchronizer & InStreamSynchronizer,TAttribute<FConcertObjectReplicationMap * > InStreamWithInProgressChangesAttribute,FOnModifyReplicationMap InOnModifyReplicationMapDelegate)
```

[Разбор связанной реализации](symbols-0139.md#sym-138454)

<a id="sym-138465"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::~FStreamChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 36 · prototype

```
UE::MultiUserClient::Replication::FStreamChangeTracker::~FStreamChangeTracker()
```

[Разбор связанной реализации](symbols-0139.md#sym-138455)

<a id="sym-138466"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::RefreshChangesCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 46 · prototype

```
void UE::MultiUserClient::Replication::FStreamChangeTracker::RefreshChangesCache()
```

[Разбор связанной реализации](symbols-0139.md#sym-138456)

Комментарий исходника

```
Clears and rebuilds CachedDeltaChange in response to the underlying StreamWithInProgressChangesAttribute having been changed.

This iterates through all elements, which is suboptimal. However, this is needed e.g. after an undo & redo command.
In the future, we could implement a more efficient version that just responds to the relevant events (like adding an object).
While this function does redundant work, it should really not be a big performance bog after all. Also it is called
infrequently e.g. in response to a user pressing a button so we should be fine.
```

<a id="sym-138467"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::GetCachedDeltaChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 47 · function

```
const FStreamChangelist & UE::MultiUserClient::Replication::FStreamChangeTracker::GetCachedDeltaChange() const
```

Границы Ctags · строки 47–47

```
47 Возвращает CachedDeltaChange
```

<a id="sym-138468"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::HasChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 50 · prototype

```
bool UE::MultiUserClient::Replication::FStreamChangeTracker::HasChanges() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138457)

Комментарий исходника

```
@return Whether there are any changes that that can be submitted to the server (excludes those with warnings).
```

<a id="sym-138469"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DoesObjectHavePropertiesAfterSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 53 · prototype

```
bool UE::MultiUserClient::Replication::FStreamChangeTracker::DoesObjectHavePropertiesAfterSubmit(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138458)

Комментарий исходника

```
@return If changes are submitted, is ObjectPath in the stream?
```

<a id="sym-138470"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::GetPropertiesAfterSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 55 · prototype

```
const FConcertPropertySelection * UE::MultiUserClient::Replication::FStreamChangeTracker::GetPropertiesAfterSubmit(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138459)

Комментарий исходника

```
@return Gets the final state the object will have after submission.
```

<a id="sym-138471"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::GetObjectChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 65 · prototype

```
EObjectChangeType UE::MultiUserClient::Replication::FStreamChangeTracker::GetObjectChanges(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138460)

Комментарий исходника

```
@return Whether this object's local configuration differs from the server version.
```

<a id="sym-138472"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 87 · function

```
FStreamChangelist UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges() const
```

AST · строки 87–91

```
89 Объявляет — const FConcertObjectReplicationMap* Map = StreamWithInProgressChangesAttribute.Get();
90 Возвращает Map ? DiffChanges(StreamSynchronizer.GetStreamId(), StreamSynchronizer.GetServerState(), *Map) : FStreamChangelist{}
```

<a id="sym-138473"></a>

## UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamChangeTracker.h, строка 93 · prototype

```
FStreamChangelist UE::MultiUserClient::Replication::FStreamChangeTracker::DiffChanges(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Changed)
```

[Разбор связанной реализации](symbols-0139.md#sym-138461)

Комментарий исходника

```
Builds the changelist to get from Base to Changed.
```

<a id="sym-138474"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::FStreamSynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::FStreamSynchronizer_LocalClient(TSharedRef<IConcertSyncClient> InLocalClient,const FGuid & InLocalClientStreamId)
```

AST · строки 12–24

```
16 Инициализирует — : LocalClient(MoveTemp(InLocalClient)) , LocalClientStreamId(InLocalClientStreamId)
19 Объявляет — IConcertClientReplicationManager* ReplicationManager = LocalClient->GetReplicationManager();
20 Если (ensure(ReplicationManager))
22   Вызывает ReplicationManager->OnPostStreamsChanged().AddRaw(this, &FStreamSynchronizer_LocalClient::OnPostStreamsChanged)
```

<a id="sym-138475"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::~FStreamSynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 26 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::~FStreamSynchronizer_LocalClient()
```

AST · строки 26–32

```
28 Если (IConcertClientReplicationManager* ReplicationManager = LocalClient->GetReplicationManager())
30   Вызывает ReplicationManager->OnPostStreamsChanged().RemoveAll(this)
```

<a id="sym-138476"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 34 · function

```
const FConcertObjectReplicationMap & UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetServerState() const
```

Границы Ctags · строки 34–38

```
36 Объявляет — const FConcertBaseStreamInfo* Description = GetLocalMultiUserStream();
37 Возвращает Description ? Description->ReplicationMap : EmptyState.ReplicationMap
```

<a id="sym-138477"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 40 · function

```
const FConcertStreamFrequencySettings & UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetFrequencySettings() const
```

Границы Ctags · строки 40–44

```
42 Объявляет — const FConcertBaseStreamInfo* Description = GetLocalMultiUserStream();
43 Возвращает Description ? Description->FrequencySettings : EmptyState.FrequencySettings
```

<a id="sym-138478"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 46 · function

```
void UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnPostStreamsChanged()
```

Передаёт управление OnServerStateChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–50

```
49 Вызывает OnServerStateChangedDelegate.Broadcast()
```

<a id="sym-138479"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 52 · function

```
const FConcertBaseStreamInfo * UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream() const
```

AST · строки 52–71

```
54 Объявляет — IConcertClientReplicationManager* ReplicationManager = LocalClient->GetReplicationManager();
55 Если (!ensure(ReplicationManager))
57   Возвращает nullptr
60 Объявляет — const FConcertBaseStreamInfo* Result = nullptr;
61 Вызывает ReplicationManager->ForEachRegisteredStream([this, &Result](const FConcertReplicationStream& Stream) { if (Stream.BaseDescription.Identifier == LocalClientStreamId) { Result = &Stream.BaseDescription; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
70 Возвращает Result
```

<a id="sym-138480"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream::__anon034320380102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.cpp, строка 62 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream::__anon034320380102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — [this, &Result]
63 Если (Stream.BaseDescription.Identifier == LocalClientStreamId)
65   Записывает в Result значение &Stream.BaseDescription
66   Возвращает EBreakBehavior::Break
68 Возвращает EBreakBehavior::Continue
```

<a id="sym-138481"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::FStreamSynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 19 · prototype

```
UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::FStreamSynchronizer_LocalClient(TSharedRef<IConcertSyncClient> InLocalClient,const FGuid & InLocalClientStreamId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138474)

<a id="sym-138482"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 23 · function

```
FGuid UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetStreamId() const
```

AST · строки 23–23

```
23 Возвращает LocalClientStreamId
```

<a id="sym-138483"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 24 · prototype

```
const FConcertObjectReplicationMap & UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetServerState() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138476)

<a id="sym-138484"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 25 · prototype

```
const FConcertStreamFrequencySettings & UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetFrequencySettings() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138477)

<a id="sym-138485"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnServerStreamChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 26 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnServerStreamChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnServerStateChangedDelegate
```

<a id="sym-138486"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::OnPostStreamsChanged()
```

[Разбор связанной реализации](symbols-0139.md#sym-138478)

<a id="sym-138487"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_LocalClient.h, строка 43 · prototype

```
const FConcertBaseStreamInfo * UE::MultiUserClient::Replication::FStreamSynchronizer_LocalClient::GetLocalMultiUserStream() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138479)

<a id="sym-138488"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::FStreamSynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.cpp, строка 13 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::FStreamSynchronizer_RemoteClient(const FGuid & RemoteEndpointId,FStreamAndAuthorityQueryService & InQueryService)
```

AST · строки 13–21

```
14 Инициализирует — : QueryService(InQueryService) , QueryStreamHandle( QueryService.RegisterStreamQuery( RemoteEndpointId, FStreamQueryDelegate::CreateRaw(this, &FStreamSynchronizer_RemoteClient::HandleStreamQuery) ) )
21 Пустое тело функции.
```

<a id="sym-138489"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::~FStreamSynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.cpp, строка 23 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::~FStreamSynchronizer_RemoteClient()
```

Передаёт управление QueryService.UnregisterStreamQuery с аргументами QueryStreamHandle. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает QueryService.UnregisterStreamQuery(QueryStreamHandle)
```

<a id="sym-138490"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.cpp, строка 28 · function

```
FGuid UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetStreamId() const
```

AST · строки 28–31

```
30 Возвращает MultiUserStreamID
```

<a id="sym-138491"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.cpp, строка 33 · function

```
void UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery(const TArray<FConcertBaseStreamInfo> & Streams)
```

AST · строки 33–54

```
37 Объявляет — const FConcertBaseStreamInfo* MultiUserDescription = Streams.FindByPredicate([](const FConcertBaseStreamInfo& Description) { return Description.Identifier == MultiUserStreamID; });
41 Если (MultiUserDescription // Avoid unnecessary Broadcast()s && LastKnownServerState != *MultiUserDescription)
45   Записывает в LastKnownServerState значение *MultiUserDescription
46   Вызывает OnServerStateChangedDelegate.Broadcast()
49 Иначе
49   Если (!MultiUserDescription && !LastKnownServerState.ReplicationMap.ReplicatedObjects.IsEmpty())
51     Записывает в LastKnownServerState значение {}
52     Вызывает OnServerStateChangedDelegate.Broadcast()
```

<a id="sym-138492"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery::__anone49141f90102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.cpp, строка 38 · function

```
UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery::__anone49141f90102(const FConcertBaseStreamInfo& Description)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает Description.Identifier == MultiUserStreamID
```

<a id="sym-138493"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::FStreamSynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::FStreamSynchronizer_RemoteClient(const FGuid & RemoteEndpointId,FStreamAndAuthorityQueryService & InQueryService UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138494"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 25 · prototype

```
FGuid UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetStreamId() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138490)

Комментарий исходника

```
~ Begin IClientStreamSynchronizer Interface
```

<a id="sym-138495"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 26 · function

```
const FConcertObjectReplicationMap & UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetServerState() const
```

Границы Ctags · строки 26–26

```
26 Возвращает LastKnownServerState.ReplicationMap
```

<a id="sym-138496"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 27 · function

```
const FConcertStreamFrequencySettings & UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::GetFrequencySettings() const
```

Границы Ctags · строки 27–27

```
27 Возвращает LastKnownServerState.FrequencySettings
```

<a id="sym-138497"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::OnServerStreamChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 28 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::OnServerStreamChanged()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnServerStateChangedDelegate
```

<a id="sym-138498"></a>

## UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Stream/StreamSynchronizer_RemoteClient.h, строка 45 · prototype

```
void UE::MultiUserClient::Replication::FStreamSynchronizer_RemoteClient::HandleStreamQuery(const TArray<FConcertBaseStreamInfo> & Streams)
```

[Разбор связанной реализации](symbols-0139.md#sym-138491)

Комментарий исходника

```
Called in regular intervals with the contents of the remote client.
```

<a id="sym-138499"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::FAutoSubmissionPolicy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FAutoSubmissionPolicy::FAutoSubmissionPolicy(FSubmissionQueue & InSubmissionQueue,const FChangeRequestBuilder & InRequestBuilder,ConcertSharedSlate::IEditableReplicationStreamModel & InStreamEditorModel,FAuthorityChangeTracker & InAuthorityChangeTracker,FFrequencyChangeTracker & InFrequencyChangeTracker)
```

AST · строки 14–32

```
21 Инициализирует — : FSelfUnregisteringDeferredSubmitter(InSubmissionQueue) , SubmissionQueue(InSubmissionQueue) , RequestBuilder(InRequestBuilder) , StreamEditorModel(InStreamEditorModel) , AuthorityChangeTracker(InAuthorityChangeTracker) , FrequencyChangeTracker(InFrequencyChangeTracker)
28 Вызывает StreamEditorModel.OnObjectsChanged().AddRaw(this, &FAutoSubmissionPolicy::OnObjectsChanged)
29 Вызывает StreamEditorModel.OnPropertiesChanged().AddRaw(this, &FAutoSubmissionPolicy::OnChangesDetected)
30 Вызывает AuthorityChangeTracker.OnChangedOwnedObjects().AddRaw(this, &FAutoSubmissionPolicy::OnChangesDetected)
31 Вызывает FrequencyChangeTracker.OnFrequencySettingsChanged().AddRaw(this, &FAutoSubmissionPolicy::OnChangesDetected)
```

<a id="sym-138500"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::~FAutoSubmissionPolicy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.cpp, строка 34 · function

```
UE::MultiUserClient::Replication::FAutoSubmissionPolicy::~FAutoSubmissionPolicy()
```

AST · строки 34–40

```
36 Вызывает StreamEditorModel.OnObjectsChanged().RemoveAll(this)
37 Вызывает StreamEditorModel.OnPropertiesChanged().RemoveAll(this)
38 Вызывает AuthorityChangeTracker.OnChangedOwnedObjects().RemoveAll(this)
39 Вызывает FrequencyChangeTracker.OnFrequencySettingsChanged().RemoveAll(this)
```

<a id="sym-138501"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::ProcessAccumulatedChangesAndSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.cpp, строка 42 · function

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::ProcessAccumulatedChangesAndSubmit()
```

AST · строки 42–48

```
44 Если (bIsDirty)
46   Вызывает SubmissionQueue.SubmitNowOrEnqueue_GameThread(*this)
```

<a id="sym-138502"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.cpp, строка 50 · function

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

AST · строки 50–64

```
52 Объявляет — using namespace UE::ConcertSyncClient::Replication;
53 Записывает в bIsDirty значение false
57 Объявляет — TOptional<FConcertReplication_ChangeAuthority_Request> AuthorityChangeRequest = RequestBuilder.BuildAuthorityChange();
58 Объявляет — TOptional<FConcertReplication_ChangeStream_Request> StreamRequest = RequestBuilder.BuildStreamChange();
60 Если (AuthorityChangeRequest || StreamRequest)
62   Вызывает Workflow.SubmitChanges({ StreamRequest, AuthorityChangeRequest })
```

<a id="sym-138503"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnChangesDetected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.cpp, строка 66 · function

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnChangesDetected()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bIsDirty значение true
```

<a id="sym-138504"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::FAutoSubmissionPolicy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 40 · prototype

```
UE::MultiUserClient::Replication::FAutoSubmissionPolicy::FAutoSubmissionPolicy(FSubmissionQueue & InSubmissionQueue UE_LIFETIMEBOUND,const FChangeRequestBuilder & InRequestBuilder UE_LIFETIMEBOUND,ConcertSharedSlate::IEditableReplicationStreamModel & InStreamEditorModel UE_LIFETIMEBOUND,FAuthorityChangeTracker & InAuthorityChangeTracker UE_LIFETIMEBOUND,FFrequencyChangeTracker & InFrequencyChangeTracker UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138505"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::~FAutoSubmissionPolicy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 47 · prototype

```
UE::MultiUserClient::Replication::FAutoSubmissionPolicy::~FAutoSubmissionPolicy()
```

[Разбор связанной реализации](symbols-0139.md#sym-138500)

<a id="sym-138506"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::ProcessAccumulatedChangesAndSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 50 · prototype

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::ProcessAccumulatedChangesAndSubmit()
```

[Разбор связанной реализации](symbols-0139.md#sym-138501)

Комментарий исходника

```
Checks whether any changes have been made since the last call and submits a change request if so.
```

<a id="sym-138507"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 70 · prototype

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138502)

Комментарий исходника

```
~ Begin FSelfUnregisteringDeferredSubmitter Interface
```

<a id="sym-138508"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnObjectsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 73 · function

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnObjectsChanged(TArrayView<UObject * const>,TArrayView<const FSoftObjectPath>,ConcertSharedSlate::EReplicatedObjectChangeReason)
```

Передаёт управление OnChangesDetected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает OnChangesDetected()
```

<a id="sym-138509"></a>

## UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnChangesDetected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/AutoSubmissionPolicy.h, строка 74 · prototype

```
void UE::MultiUserClient::Replication::FAutoSubmissionPolicy::OnChangesDetected()
```

[Разбор связанной реализации](symbols-0139.md#sym-138503)

<a id="sym-138510"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::FChangeRequestBuilder

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FChangeRequestBuilder::FChangeRequestBuilder(const FGuid & InLocalClientId,const FGlobalAuthorityCache & InAuthorityCache,IClientStreamSynchronizer & InStreamSynchronizer,FStreamChangeTracker & InStreamChangeTracker,FAuthorityChangeTracker & InAuthorityChangeTracker,FFrequencyChangeTracker & InFrequencyChangeTracker)
```

AST · строки 12–26

```
20 Инициализирует — : LocalClientId(InLocalClientId) , AuthorityCache(InAuthorityCache) , StreamSynchronizer(InStreamSynchronizer) , StreamChangeTracker(InStreamChangeTracker) , AuthorityChangeTracker(InAuthorityChangeTracker) , FrequencyChangeTracker(InFrequencyChangeTracker)
26 Пустое тело функции.
```

<a id="sym-138511"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildStreamChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.cpp, строка 28 · function

```
TOptional<FConcertReplication_ChangeStream_Request> UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildStreamChange() const
```

AST · строки 28–48

```
30 Объявляет — using namespace UE::ConcertSyncClient::Replication;
31 Объявляет — TOptional<FConcertReplication_ChangeStream_Request> StreamRequest;
33 Объявляет — const FStreamChangelist& Changelist = StreamChangeTracker.GetCachedDeltaChange();
34 Объявляет — const bool bIsChangelistEmpty = Changelist.ObjectsToPut.IsEmpty() && Changelist.ObjectsToRemove.IsEmpty();
35 Если (!bIsChangelistEmpty)
37   Объявляет — const FFrequencyChangelist& FrequencyChanges = FrequencyChangeTracker.BuildForSubmission(Changelist);
39   Записывает в StreamRequest значение StreamSynchronizer.GetServerState().ReplicatedObjects.IsEmpty() ? StreamRequestUtils::BuildChangeRequest_CreateNewStream(GetLocalClientStreamId(), Changelist, FrequencyChanges) : StreamRequestUtils::BuildChangeRequest_UpdateExistingStream(GetLocalClientStreamId(), Changelist, FrequencyChanges)
44   Вызывает AuthorityCache.CleanseConflictsFromStreamRequest(*StreamRequest, LocalClientId)
47 Возвращает StreamRequest
```

<a id="sym-138512"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildAuthorityChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.cpp, строка 50 · function

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildAuthorityChange() const
```

AST · строки 50–53

```
52 Возвращает AuthorityChangeTracker.BuildChangeRequest(GetLocalClientStreamId())
```

<a id="sym-138513"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::GetLocalClientStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.cpp, строка 55 · function

```
FGuid UE::MultiUserClient::Replication::FChangeRequestBuilder::GetLocalClientStreamId() const
```

Возвращает результат StreamSynchronizer.GetStreamId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает StreamSynchronizer.GetStreamId()
```

<a id="sym-138514"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::FChangeRequestBuilder

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.h, строка 35 · prototype

```
UE::MultiUserClient::Replication::FChangeRequestBuilder::FChangeRequestBuilder(const FGuid & InLocalClientId,const FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND,IClientStreamSynchronizer & InStreamSynchronizer UE_LIFETIMEBOUND,FStreamChangeTracker & InStreamChangeTracker UE_LIFETIMEBOUND,FAuthorityChangeTracker & InAuthorityChangeTracker UE_LIFETIMEBOUND,FFrequencyChangeTracker & InFrequencyChangeTracker UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InLocalClientId Endpoint ID of the client for which the request is being generated
@param InAuthorityCache Used to predict conflicts. The caller ensures it outlives the constructed instance.
@param InStreamSynchronizer Used to determine whether a new stream must be created. The caller ensures it outlives the constructed instance.
@param InStreamChangeTracker Builds object part of the stream request. The caller ensures it outlives the constructed instance.
@param InAuthorityChangeTracker Builds the authority changing request. The caller ensures it outlives the constructed instance.
@param InFrequencyChangeTracker Builds the object replication frequency part of the request. The caller ensures it outlives the constructed instance.
```

<a id="sym-138515"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildStreamChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.h, строка 45 · prototype

```
TOptional<FConcertReplication_ChangeStream_Request> UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildStreamChange() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138511)

Комментарий исходника

```
@return Valid request that can be sent to the server, if there are any local changes.
```

<a id="sym-138516"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildAuthorityChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.h, строка 48 · prototype

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::FChangeRequestBuilder::BuildAuthorityChange() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138512)

Комментарий исходника

```
@return Valid request that can be sent to the server, if there are any local changes.
```

<a id="sym-138517"></a>

## UE::MultiUserClient::Replication::FChangeRequestBuilder::GetLocalClientStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ChangeRequestBuilder.h, строка 69 · prototype

```
FGuid UE::MultiUserClient::Replication::FChangeRequestBuilder::GetLocalClientStreamId() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138513)

Комментарий исходника

```
@return The ID MU uses for its single stream.
```

<a id="sym-138518"></a>

## UE::MultiUserClient::Replication::LexToText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Data/AuhtoritySubmission.cpp, строка 9 · function

```
FText UE::MultiUserClient::Replication::LexToText(EAuthoritySubmissionResponseErrorCode ErrorCode)
```

AST · строки 9–22

```
11 Выбор ветви — switch (ErrorCode)
13   Ветка EAuthoritySubmissionResponseErrorCode::Success
13     Возвращает LOCTEXT("Success", "Success")
14   Ветка EAuthoritySubmissionResponseErrorCode::NoChange
14     Возвращает LOCTEXT("NoChange", "No Change")
15   Ветка EAuthoritySubmissionResponseErrorCode::Timeout
15     Возвращает LOCTEXT("Timeout", "Timeout")
16   Ветка EAuthoritySubmissionResponseErrorCode::CancelledDueToStreamUpdate
16     Возвращает LOCTEXT("CancelledDueToStreamUpdate", "Failed because stream dependency could not be updated")
17   Ветка EAuthoritySubmissionResponseErrorCode::Cancelled
17     Возвращает LOCTEXT("Cancelled", "Cancelled")
18   Ветка default
19     Вызывает checkNoEntry()
20     Возвращает LOCTEXT("Unknown", "Unknown")
20     Операция — ;
```

<a id="sym-138519"></a>

## UE::MultiUserClient::Replication::LexToText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Data/AuthoritySubmission.h, строка 45 · prototype

```
FText UE::MultiUserClient::Replication::LexToText(EAuthoritySubmissionResponseErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0139.md#sym-138518)

<a id="sym-138520"></a>

## UE::MultiUserClient::Replication::CanEverSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Data/EChangeUploadability.h, строка 19 · function

```
bool UE::MultiUserClient::Replication::CanEverSubmit(EChangeUploadability Uploadability)
```

Результат определяет оператор != для левого операнда Uploadability и правого операнда EChangeUploadability::NotAvailable.

AST · строки 19–22

```
21 Возвращает Uploadability != EChangeUploadability::NotAvailable
```

<a id="sym-138521"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::GeneratePutRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 17 · function

```
TOptional<FConcertReplication_ChangeStream_PutObject> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::GeneratePutRequest(const UObject & Object,FPropertyChange && PropertyChange,const FConcertObjectReplicationMap & ClientStreamContent)
```

AST · строки 17–64

```
24 Объявляет — const FConcertReplicatedObjectInfo* ExistingObjectInfo = ClientStreamContent.ReplicatedObjects.Find(&Object);
25 Если (ExistingObjectInfo)
27   Объявляет — FConcertReplicatedObjectInfo NewObjectInfo = FConcertReplicatedObjectInfo::Make(Object);
28   Объявляет — TSet<FConcertPropertyChain>& ReplicatedProperties = NewObjectInfo.PropertySelection.ReplicatedProperties;
29   Выбор ветви — switch (PropertyChange.ChangeType)
31     Ветка EPropertyChangeType::Put
32       Записывает в ReplicatedProperties значение MoveTemp(PropertyChange.Properties)
33       Выходит из ближайшего цикла или switch — break;
34     Ветка EPropertyChangeType::Add
35       Вызывает ReplicatedProperties.Append(PropertyChange.Properties)
36       Выходит из ближайшего цикла или switch — break;
37     Ветка EPropertyChangeType::Remove
38       Перебор — for (const FConcertPropertyChain& Property : PropertyChange.Properties)
40         Вызывает ReplicatedProperties.Remove(Property)
42       Выходит из ближайшего цикла или switch — break;
43     Ветка default
43       Вызывает checkNoEntry()
43       Выходит из ближайшего цикла или switch — break;
45   Возвращает FConcertReplication_ChangeStream_PutObject::MakeFromChange(*ExistingObjectInfo, NewObjectInfo)
47 Иначе
49   Объявляет — FConcertReplicatedObjectInfo NewObjectInfo = FConcertReplicatedObjectInfo::Make(Object);
50   Объявляет — TSet<FConcertPropertyChain>& ReplicatedProperties = NewObjectInfo.PropertySelection.ReplicatedProperties;
51   Выбор ветви — switch (PropertyChange.ChangeType)
53     Ветка EPropertyChangeType::Put
54     Ветка EPropertyChangeType::Add
55       Записывает в ReplicatedProperties значение MoveTemp(PropertyChange.Properties)
56       Возвращает FConcertReplication_ChangeStream_PutObject::MakeFromInfo(NewObjectInfo)
57     Ветка EPropertyChangeType::Remove
58       Возвращает {}
59     Ветка default
59       Вызывает checkNoEntry()
59       Выходит из ближайшего цикла или switch — break;
63 Возвращает {}
```

<a id="sym-138522"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 66 · function

```
void UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildStreamChanges(TMap<UObject *,FPropertyChange> && PropertyChanges,const FGuid & ClientStreamId,const FConcertObjectReplicationMap & ClientStreamContent,FStreamChangelist & StreamChangelist)
```

AST · строки 66–94

```
73 Перебор — for (TPair<UObject*, FPropertyChange>& PropertyChange : PropertyChanges)
75   Объявляет — UObject* Object = PropertyChange.Key;
76   Если (!Object)
78     Переходит к следующей итерации — continue;
81   Объявляет — TOptional<FConcertReplication_ChangeStream_PutObject> PutRequest = GeneratePutRequest(*Object, MoveTemp(PropertyChange.Value), ClientStreamContent);
82   Если (PutRequest)
86     Вызывает PutRequest->Properties.DiscoverAndAddImplicitParentProperties()
88     Вызывает StreamChangelist.ObjectsToPut.Add( FConcertObjectInStreamID { ClientStreamId, Object }, MoveTemp(*PutRequest) )
```

<a id="sym-138523"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildAuthorityChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 96 · function

```
void UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildAuthorityChanges(TSet<FSoftObjectPath> && ObjectsToRemove,const FGuid & ClientStreamId,FStreamChangelist & StreamChangelist)
```

AST · строки 96–104

```
98 Перебор — for (FSoftObjectPath& RemovedObject : ObjectsToRemove)
100   Вызывает StreamChangelist.ObjectsToRemove.Emplace( FConcertObjectInStreamID{ ClientStreamId, MoveTemp(RemovedObject) } )
```

<a id="sym-138524"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildFrequencyChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 106 · function

```
FFrequencyChangelist UE::MultiUserClient::Replication::ClientChangeConversionUtils::Private::BuildFrequencyChanges(FConcertReplication_ChangeStream_Frequency FrequencyChanges)
```

AST · строки 106–114

```
108 Объявляет — FFrequencyChangelist Changelist;
109 Записывает в Changelist.OverridesToAdd значение MoveTemp(FrequencyChanges.OverridesToAdd)
110 Записывает в Changelist.OverridesToRemove значение MoveTemp(FrequencyChanges.OverridesToRemove)
111 Записывает в Changelist.NewDefaults значение EnumHasAnyFlags(FrequencyChanges.Flags, EConcertReplicationChangeFrequencyFlags::SetDefaults) ? MoveTemp(FrequencyChanges.NewDefaults) : TOptional<FConcertObjectReplicationSettings>{}
113 Возвращает Changelist
```

<a id="sym-138525"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 117 · function

```
TOptional<FConcertReplication_ChangeStream_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(FChangeStreamRequest Request,const FGuid & ClientStreamId,const FConcertObjectReplicationMap & ClientStreamContent)
```

AST · строки 117–136

```
123 Объявляет — FStreamChangelist StreamChangelist;
124 Вызывает Private::BuildStreamChanges(MoveTemp(Request.PropertyChanges), ClientStreamId, ClientStreamContent, StreamChangelist)
125 Вызывает Private::BuildAuthorityChanges(MoveTemp(Request.ObjectsToRemove), ClientStreamId, StreamChangelist)
126 Объявляет — FFrequencyChangelist FrequencyChangelist = Private::BuildFrequencyChanges(MoveTemp(Request.FrequencyChanges));
127 Если (StreamChangelist.ObjectsToPut.IsEmpty() && StreamChangelist.ObjectsToRemove.IsEmpty() && FrequencyChangelist.IsEmpty())
129   Возвращает {}
132 Объявляет — const bool bNeedsToRegisterStream = ClientStreamContent.IsEmpty();
133 Возвращает bNeedsToRegisterStream ? StreamRequestUtils::BuildChangeRequest_CreateNewStream(ClientStreamId, StreamChangelist, MoveTemp(FrequencyChangelist)) : StreamRequestUtils::BuildChangeRequest_UpdateExistingStream(ClientStreamId, MoveTemp(StreamChangelist), MoveTemp(FrequencyChangelist))
```

<a id="sym-138526"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 138 · function

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(FChangeAuthorityRequest Request,const FGuid & ClientStreamId)
```

AST · строки 138–155

```
143 Объявляет — FConcertReplication_ChangeAuthority_Request Result;
144 Перебор — for (FSoftObjectPath& TakeAuthority : Request.ObjectsToStartReplicating)
146   Записывает в Result.TakeAuthority.Emplace(MoveTemp(TakeAuthority)) .StreamIds значение { { ClientStreamId } }
149 Перебор — for (FSoftObjectPath& ReleaseAuthority : Request.ObjectToStopReplicating)
151   Записывает в Result.ReleaseAuthority.Emplace(MoveTemp(ReleaseAuthority)) .StreamIds значение { { ClientStreamId } }
154 Возвращает Result
```

<a id="sym-138527"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 157 · function

```
EChangeStreamOperationResult UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode(const FSubmitStreamChangesResponse & Response)
```

AST · строки 157–173

```
159 Выбор ветви — switch (Response.ErrorCode)
161   Ветка EStreamSubmissionErrorCode::Success
163     Возвращает !ensureMsgf(Response.SubmissionInfo.IsSet(), TEXT("Success implies set response. Investigate.")) || Response.SubmissionInfo->Response.IsFailure() ? EChangeStreamOperationResult::Rejected : EChangeStreamOperationResult::Success
166   Ветка EStreamSubmissionErrorCode::NoChange
166     Возвращает EChangeStreamOperationResult::NoChanges
167   Ветка EStreamSubmissionErrorCode::Timeout
167     Возвращает EChangeStreamOperationResult::Timeout
168   Ветка EStreamSubmissionErrorCode::Cancelled
168     Возвращает EChangeStreamOperationResult::Cancelled
169   Ветка default
170     Вызывает checkNoEntry()
171     Возвращает EChangeStreamOperationResult::Cancelled
```

<a id="sym-138528"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 175 · function

```
EChangeAuthorityOperationResult UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode(const FSubmitAuthorityChangesResponse & Response)
```

AST · строки 175–192

```
177 Выбор ветви — switch (Response.ErrorCode)
179   Ветка EAuthoritySubmissionResponseErrorCode::Success
181     Возвращает !ensureMsgf(Response.Response.IsSet(), TEXT("Success implies set response. Investigate.")) || !Response.Response->RejectedObjects.IsEmpty() ? EChangeAuthorityOperationResult::RejectedFullyOrPartially : EChangeAuthorityOperationResult::Success
184   Ветка EAuthoritySubmissionResponseErrorCode::NoChange
184     Возвращает EChangeAuthorityOperationResult::NoChanges
185   Ветка EAuthoritySubmissionResponseErrorCode::Timeout
185     Возвращает EChangeAuthorityOperationResult::Timeout
186   Ветка EAuthoritySubmissionResponseErrorCode::CancelledDueToStreamUpdate
186     Возвращает EChangeAuthorityOperationResult::CancelledDueToStreamUpdate
187   Ветка EAuthoritySubmissionResponseErrorCode::Cancelled
187     Возвращает EChangeAuthorityOperationResult::Cancelled
188   Ветка default
189     Вызывает checkNoEntry()
190     Возвращает EChangeAuthorityOperationResult::Cancelled
```

<a id="sym-138529"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 194 · function

```
FChangeClientStreamResponse UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(const FSubmitStreamChangesResponse & Response)
```

AST · строки 194–226

```
196 Объявляет — FChangeClientStreamResponse Result { ExtractErrorCode(Response) };
198 Если (Response.SubmissionInfo)
200   Объявляет — FConcertReplication_ChangeStream_Response ContainedResponse = Response.SubmissionInfo->Response;
202   Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplicatedObjectId>& Pair : ContainedResponse.AuthorityConflicts)
204     Вызывает Result.AuthorityConflicts.Add(Pair.Key.Object, Pair.Value.SenderEndpointId)
207   Перебор — for (const TPair<FConcertObjectInStreamID, EConcertPutObjectErrorCode>& Pair : ContainedResponse.ObjectsToPutSemanticErrors)
209     Вызывает Result.SemanticErrors.Add(Pair.Key.Object, Transform(Pair.Value))
212   Перебор — for (const TPair<FConcertObjectInStreamID, EConcertChangeObjectFrequencyErrorCode>& Pair : ContainedResponse.FrequencyErrors.OverrideFailures)
214     Вызывает Result.FrequencyErrors.ObjectErrors.Add(Pair.Key.Object, Transform(Pair.Value))
216   Если (!ContainedResponse.FrequencyErrors.DefaultFailures.IsEmpty())
218     Вызывает ensure(ContainedResponse.FrequencyErrors.DefaultFailures.Num() == 1)
219     Записывает в Result.FrequencyErrors.DefaultChangeErrorCode значение Transform(ContainedResponse.FrequencyErrors.DefaultFailures.CreateIterator().Value())
222   Записывает в Result.bFailedStreamCreation значение !ContainedResponse.FailedStreamCreation.IsEmpty()
225 Возвращает Result
```

<a id="sym-138530"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 228 · function

```
FChangeClientAuthorityResponse UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(const FSubmitAuthorityChangesResponse & Response)
```

AST · строки 228–241

```
230 Объявляет — FChangeClientAuthorityResponse Result{ ExtractErrorCode(Response) };
232 Если (Response.Response)
234   Перебор — for (const TPair<FSoftObjectPath, FConcertStreamArray>& Pair : Response.Response->RejectedObjects)
236     Вызывает Result.RejectedObjects.Add(Pair.Key)
240 Возвращает Result
```

<a id="sym-138531"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 243 · function

```
EPutObjectErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertPutObjectErrorCode ErrorCode)
```

AST · строки 243–249

```
245 Операция — static_assert(static_cast<int32>(EPutObjectErrorCode::MissingData) == static_cast<int32>(EConcertPutObjectErrorCode::MissingData), "Update this code when making modification to the enums");
246 Операция — static_assert(static_cast<int32>(EPutObjectErrorCode::UnresolvedStream) == static_cast<int32>(EConcertPutObjectErrorCode::UnresolvedStream), "Update this code when making modification to the enums");
247 Операция — static_assert(static_cast<int32>(EPutObjectErrorCode::Count) == static_cast<int32>(EConcertPutObjectErrorCode::Count), "Update this code when making modification to the enums");
248 Возвращает static_cast<EPutObjectErrorCode>(ErrorCode)
```

<a id="sym-138532"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 251 · function

```
EChangeObjectFrequencyErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertChangeObjectFrequencyErrorCode ErrorCode)
```

AST · строки 251–257

```
253 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::UnregisteredStream) == static_cast<int32>(EConcertChangeObjectFrequencyErrorCode::NotRegistered), "Update this code when making modification to the enums");
254 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::InvalidReplicationRate) == static_cast<int32>(EConcertChangeObjectFrequencyErrorCode::InvalidReplicationRate), "Update this code when making modification to the enums");
255 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::Count) == static_cast<int32>(EConcertChangeObjectFrequencyErrorCode::Count), "Update this code when making modification to the enums");
256 Возвращает static_cast<EChangeObjectFrequencyErrorCode>(ErrorCode)
```

<a id="sym-138533"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.cpp, строка 259 · function

```
EChangeObjectFrequencyErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertChangeStreamFrequencyErrorCode ErrorCode)
```

AST · строки 259–265

```
261 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::UnregisteredStream) == static_cast<int32>(EConcertChangeStreamFrequencyErrorCode::UnknownStream), "Update this code when making modification to the enums");
262 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::InvalidReplicationRate) == static_cast<int32>(EConcertChangeStreamFrequencyErrorCode::InvalidReplicationRate), "Update this code when making modification to the enums");
263 Операция — static_assert(static_cast<int32>(EChangeObjectFrequencyErrorCode::Count) == static_cast<int32>(EConcertChangeStreamFrequencyErrorCode::Count), "Update this code when making modification to the enums");
264 Возвращает static_cast<EChangeObjectFrequencyErrorCode>(ErrorCode)
```

<a id="sym-138534"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 35 · prototype

```
TOptional<FConcertReplication_ChangeStream_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(FChangeStreamRequest Request,const FGuid & ClientStreamId,const FConcertObjectReplicationMap & ClientStreamContent)
```

[Разбор связанной реализации](symbols-0139.md#sym-138525)

Комментарий исходника

```
Transforms FChangeStreamRequest to FConcertReplication_ChangeStream_Request, if the request is correctly formatted.
```

<a id="sym-138535"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 42 · prototype

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(FChangeAuthorityRequest Request,const FGuid & ClientStreamId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138526)

Комментарий исходника

```
Transforms FChangeAuthorityRequest to FConcertReplication_ChangeStream_Request, if the request is correctly formatted.
```

<a id="sym-138536"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 47 · prototype

```
EChangeStreamOperationResult UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode(const FSubmitStreamChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138527)

<a id="sym-138537"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 48 · prototype

```
EChangeAuthorityOperationResult UE::MultiUserClient::Replication::ClientChangeConversionUtils::ExtractErrorCode(const FSubmitAuthorityChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138528)

<a id="sym-138538"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 50 · prototype

```
FChangeClientStreamResponse UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(const FSubmitStreamChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138529)

<a id="sym-138539"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 51 · prototype

```
FChangeClientAuthorityResponse UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(const FSubmitAuthorityChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138530)

<a id="sym-138540"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 53 · prototype

```
EChangeObjectFrequencyErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertChangeObjectFrequencyErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0139.md#sym-138532)

<a id="sym-138541"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 54 · prototype

```
EChangeObjectFrequencyErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertChangeStreamFrequencyErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0139.md#sym-138533)

<a id="sym-138542"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 55 · prototype

```
EPutObjectErrorCode UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(EConcertPutObjectErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0139.md#sym-138531)

<a id="sym-138543"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 57 · function

```
TOptional<FConcertReplication_ChangeStream_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(TOptional<FChangeStreamRequest> Request,const FGuid & ClientStreamId,const FConcertObjectReplicationMap & ClientStreamContent)
```

AST · строки 57–66

```
63 Возвращает Request ? Transform(MoveTemp(*Request), ClientStreamId, ClientStreamContent) : TOptional<FConcertReplication_ChangeStream_Request>{}
```

<a id="sym-138544"></a>

## UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeConversionUtils.h, строка 68 · function

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::ClientChangeConversionUtils::Transform(TOptional<FChangeAuthorityRequest> Request,const FGuid & ClientStreamId)
```

AST · строки 68–76

```
73 Возвращает Request ? Transform(MoveTemp(*Request), ClientStreamId) : TOptional<FConcertReplication_ChangeAuthority_Request>{}
```

<a id="sym-138545"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::StartOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 13 · function

```
TSharedRef<FClientChangeOperation> UE::MultiUserClient::Replication::FClientChangeOperation::StartOperation(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FSubmissionQueue & InSubmissionQueue,FOnOperationCompleted InOnOperationCompletedFunc,TAttribute<FChangeClientReplicationRequest> InMakeSubmissionParamsAttribute)
```

AST · строки 13–32

```
21 Объявляет — TSharedRef<FClientChangeOperation> Operation = MakeShared<FClientChangeOperation>( InStreamId, MoveTemp(InGetStreamContentDelegate), MoveTemp(InOnOperationCompletedFunc), MoveTemp(InMakeSubmissionParamsAttribute) );
29 Вызывает InSubmissionQueue.SubmitNowOrEnqueue_GameThread(*Operation)
31 Возвращает Operation
```

<a id="sym-138546"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::FClientChangeOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 34 · function

```
UE::MultiUserClient::Replication::FClientChangeOperation::FClientChangeOperation(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FOnOperationCompleted OnOperationCompletedFunc,TAttribute<FChangeClientReplicationRequest> InMakeSubmissionParamsAttribute)
```

AST · строки 34–44

```
40 Инициализирует — : StreamId(InStreamId) , GetStreamContentDelegate(MoveTemp(InGetStreamContentDelegate)) , OnOperationCompletedFunc(MoveTemp(OnOperationCompletedFunc)) , MakeSubmissionParamsAttribute(MoveTemp(InMakeSubmissionParamsAttribute))
44 Пустое тело функции.
```

<a id="sym-138547"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::~FClientChangeOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 46 · function

```
UE::MultiUserClient::Replication::FClientChangeOperation::~FClientChangeOperation()
```

AST · строки 46–62

```
48 Объявляет — const bool bIsAlreadyCompleted = StreamResult && AuthorityResult;
49 Если (!StreamResult)
51   Вызывает EmplaceStreamResult(FChangeClientStreamResponse{ EChangeStreamOperationResult::Cancelled })
53 Если (!AuthorityResult)
56   Вызывает EmplaceAuthorityResult(FChangeClientAuthorityResponse{ EChangeAuthorityOperationResult::Cancelled })
58 Если (!bIsAlreadyCompleted)
60   Вызывает OperationCompletedPromise.EmplaceValue(FChangeClientReplicationResult{ *StreamResult, *AuthorityResult })
```

<a id="sym-138548"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 64 · function

```
void UE::MultiUserClient::Replication::FClientChangeOperation::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

AST · строки 64–83

```
66 Вызывает check(!StreamResult && !AuthorityResult)
68 Объявляет — FChangeClientReplicationRequest Request = MakeSubmissionParamsAttribute.Get();
69 Если (!Request.StreamChangeRequest && !Request.AuthorityChangeRequest)
71   Вызывает EmplaceStreamResult(FChangeClientStreamResponse{ EChangeStreamOperationResult::NoChanges })
72   Вызывает EmplaceAuthorityResult(FChangeClientAuthorityResponse{ EChangeAuthorityOperationResult::NoChanges })
73   Вызывает CompleteOperation()
75 Иначе
77   Объявляет — const TSharedPtr<ISubmissionOperation> SubmissionOperation = Workflow.SubmitChanges({ ClientChangeConversionUtils::Transform(MoveTemp(Request.StreamChangeRequest), StreamId, *GetStreamContentDelegate.Execute()), ClientChangeConversionUtils::Transform(MoveTemp(Request.AuthorityChangeRequest), StreamId) });
81   Вызывает SetUpOperation(SubmissionOperation)
```

<a id="sym-138549"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 85 · function

```
void UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation(const TSharedPtr<ISubmissionOperation> & SubmissionOperation)
```

AST · строки 85–124

```
87 Если (!SubmissionOperation)
89   Вызывает UE_LOGF(LogConcert, Error, "Failed to submit request to server. Check log for additional errors.")
90   Вызывает EmplaceStreamResult(FChangeClientStreamResponse{ EChangeStreamOperationResult::FailedToSendRequest })
91   Вызывает EmplaceAuthorityResult(FChangeClientAuthorityResponse{ EChangeAuthorityOperationResult::FailedToSendRequest })
92   Вызывает CompleteOperation()
93   Завершает вызов без значения
99 Вызывает SubmissionOperation->OnCompleteStreamChangesFuture_AnyThread() .Next([WeakThis = SharedThis(this).ToWeakPtr()](FSubmitStreamChangesResponse&& Response) { if (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin()) { ThisPin->EmplaceStreamResult(FChangeClientStreamResponse{ ClientChangeConversionUtils::Transform(Response) }); } })
107 Вызывает SubmissionOperation->OnCompleteAuthorityChangeFuture_AnyThread() .Next([WeakThis = SharedThis(this).ToWeakPtr()](FSubmitAuthorityChangesResponse&& Response) { if (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin()) { ThisPin->EmplaceAuthorityResult(FChangeClientAuthorityResponse{ ClientChangeConversionUtils::Transform(Response) }); } })
115 Вызывает SubmissionOperation->OnCompletedOperation_AnyThread() .Next([WeakThis = SharedThis(this).ToWeakPtr()](ESubmissionOperationCompletedCode Response) { if (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin()) { check(ThisPin->StreamResult && ThisPin->AuthorityResult); ThisPin->CompleteOperation(); } })
```

<a id="sym-138550"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 101 · function

```
UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0102(FSubmitStreamChangesResponse&& Response)
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
102 Если (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin())
104   Вызывает ThisPin->EmplaceStreamResult(FChangeClientStreamResponse{ ClientChangeConversionUtils::Transform(Response) })
```

<a id="sym-138551"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 109 · function

```
UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0202(FSubmitAuthorityChangesResponse&& Response)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
110 Если (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin())
112   Вызывает ThisPin->EmplaceAuthorityResult(FChangeClientAuthorityResponse{ ClientChangeConversionUtils::Transform(Response) })
```

<a id="sym-138552"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.cpp, строка 117 · function

```
UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation::__anonfd756bfd0302(ESubmissionOperationCompletedCode Response)
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
118 Если (const TSharedPtr<FClientChangeOperation> ThisPin = WeakThis.Pin())
120   Вызывает check(ThisPin->StreamResult && ThisPin->AuthorityResult)
121   Вызывает ThisPin->CompleteOperation()
```

<a id="sym-138553"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::StartOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 46 · prototype

```
TSharedRef<FClientChangeOperation> UE::MultiUserClient::Replication::FClientChangeOperation::StartOperation(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FSubmissionQueue & InSubmissionQueue,FOnOperationCompleted InOnOperationCompletedFunc,TAttribute<FChangeClientReplicationRequest> InMakeSubmissionParamsAttribute)
```

[Разбор связанной реализации](symbols-0139.md#sym-138545)

Комментарий исходника

```
@param InStreamId The stream ID the client uses.
@param InGetStreamContentDelegate Delegate for getting the content of the client's stream
@param InSubmissionQueue The client's queue, which is used to enqueue this operation. The caller, which is FExternalClientChangeRequestHandler,
keeps the constructed operation alive until either it is executed by the queue or the queue is destroyed. The caller handles dequeuing this
operation if the client is destroyed.
@param InOnOperationCompletedFunc Callback function which let's FExternalClientChangeRequestHandler know when the operation is done. Executing
this function causes FExternalClientChangeRequestHandler to stop reference this operation so it may be destroyed immediately when invoked!
@param InMakeSubmissionParamsAttribute Callback to build submission params when task is ready to be executed.
```

<a id="sym-138554"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::OnChangeStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 56 · function

```
TFuture<FChangeClientStreamResponse> UE::MultiUserClient::Replication::FClientChangeOperation::OnChangeStream()
```

Возвращает результат ChangeStreamPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает ChangeStreamPromise.GetFuture()
```

<a id="sym-138555"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::OnChangeAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 57 · function

```
TFuture<FChangeClientAuthorityResponse> UE::MultiUserClient::Replication::FClientChangeOperation::OnChangeAuthority()
```

Возвращает результат ChangeAuthorityPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает ChangeAuthorityPromise.GetFuture()
```

<a id="sym-138556"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::OnOperationCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 58 · function

```
TFuture<FChangeClientReplicationResult> UE::MultiUserClient::Replication::FClientChangeOperation::OnOperationCompleted()
```

Возвращает результат OperationCompletedPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает OperationCompletedPromise.GetFuture()
```

<a id="sym-138557"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 62 · prototype

```
void UE::MultiUserClient::Replication::FClientChangeOperation::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138548)

Комментарий исходника

```
~ Begin IDeferredSubmitter Interface
```

<a id="sym-138558"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::FClientChangeOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 90 · prototype

```
UE::MultiUserClient::Replication::FClientChangeOperation::FClientChangeOperation(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FOnOperationCompleted InOnOperationCompletedFunc,TAttribute<FChangeClientReplicationRequest> InMakeSubmissionParamsAttribute)
```

[Разбор связанной реализации](symbols-0139.md#sym-138546)

<a id="sym-138559"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::EmplaceStreamResult

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 97 · function

```
void UE::MultiUserClient::Replication::FClientChangeOperation::EmplaceStreamResult(FChangeClientStreamResponse Result)
```

AST · строки 97–104

```
99 Если (ensure(!StreamResult))
101   Записывает в StreamResult значение MoveTemp(Result)
102   Вызывает ChangeStreamPromise.EmplaceValue(*StreamResult)
```

<a id="sym-138560"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::EmplaceAuthorityResult

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 105 · function

```
void UE::MultiUserClient::Replication::FClientChangeOperation::EmplaceAuthorityResult(FChangeClientAuthorityResponse Result)
```

AST · строки 105–112

```
107 Если (ensure(!AuthorityResult))
109   Записывает в AuthorityResult значение MoveTemp(Result)
110   Вызывает ChangeAuthorityPromise.EmplaceValue(*AuthorityResult)
```

<a id="sym-138561"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::CompleteOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 113 · function

```
void UE::MultiUserClient::Replication::FClientChangeOperation::CompleteOperation()
```

AST · строки 113–117

```
115 Вызывает OperationCompletedPromise.EmplaceValue(FChangeClientReplicationResult{ *StreamResult, *AuthorityResult })
116 Вызывает OnOperationCompletedFunc()
```

<a id="sym-138562"></a>

## UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ClientChangeOperation.h, строка 120 · prototype

```
void UE::MultiUserClient::Replication::FClientChangeOperation::SetUpOperation(const TSharedPtr<ISubmissionOperation> & SubmissionOperation)
```

[Разбор связанной реализации](symbols-0139.md#sym-138549)

Комментарий исходника

```
Handles an operation received from ISubmissionWorkflow.
```

<a id="sym-138563"></a>

## UE::MultiUserClient::Replication::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeDelegates.h, строка 11 · prototype

```
UE::MultiUserClient::Replication::DECLARE_DELEGATE_RetVal(const FConcertObjectReplicationMap *,FGetStreamContent)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (const FConcertObjectReplicationMap *,FGetStreamContent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-138564"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 14 · function

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation(EChangeStreamOperationResult StreamResult,EChangeAuthorityOperationResult AuthorityResult)
```

AST · строки 14–41

```
19 Операция — class FNotInSessionOperation : public IClientChangeOperation { TPromise<FChangeClientStreamResponse> ChangeStreamPromise; TPromise<FChangeClientAuthorityResponse> ChangeAuthorityPromise; TPromise<FChangeClientReplicationResult> OperationCompletedPromise; public: FNotInSessionOperation(EChangeStreamOperationResult StreamErrorCode, EChangeAuthorityOperationResult AuthorityErrorCode) : ChangeStreamPromise(MakeFulfilledPromise<FChangeClientStreamResponse>(FChangeClientStreamResponse{ StreamErrorCode })) , ChangeAuthorityPromise(MakeFulfilledPromise<FChangeClientAuthorityResponse>(FChangeClientAuthorityResponse{ AuthorityErrorCode })) , OperationCompletedPromise(MakeFulfilledPromise<FChangeClientReplicationResult>(FChangeClientReplicationResult{ { StreamErrorCode }, { AuthorityErrorCode } })) {} //~ Begin IClientChangeOperation Interface virtual TFuture<FChangeClientStreamResponse> OnChangeStream() override { return ChangeStreamPromise.GetFuture(); } virtual TFuture<FChangeClientAuthorityResponse> OnChangeAuthority() override { return ChangeAuthorityPromise.GetFuture(); } virtual TFuture<FChangeClientReplicationResult> OnOperationCompleted() override { return OperationCompletedPromise.GetFuture(); } //~ End IClientChangeOperation Interface }
40 Возвращает MakeShared<FNotInSessionOperation>(StreamResult, AuthorityResult)
```

<a id="sym-138565"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::FNotInSessionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::FNotInSessionOperation(EChangeStreamOperationResult StreamErrorCode,EChangeAuthorityOperationResult AuthorityErrorCode)
```

AST · строки 27–31

```
28 Инициализирует — : ChangeStreamPromise(MakeFulfilledPromise<FChangeClientStreamResponse>(FChangeClientStreamResponse{ StreamErrorCode })) , ChangeAuthorityPromise(MakeFulfilledPromise<FChangeClientAuthorityResponse>(FChangeClientAuthorityResponse{ AuthorityErrorCode })) , OperationCompletedPromise(MakeFulfilledPromise<FChangeClientReplicationResult>(FChangeClientReplicationResult{ { StreamErrorCode }, { AuthorityErrorCode } }))
31 Пустое тело функции.
```

<a id="sym-138566"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnChangeStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 34 · function

```
TFuture<FChangeClientStreamResponse> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnChangeStream()
```

Возвращает результат ChangeStreamPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает ChangeStreamPromise.GetFuture()
```

<a id="sym-138567"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnChangeAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 35 · function

```
TFuture<FChangeClientAuthorityResponse> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnChangeAuthority()
```

Возвращает результат ChangeAuthorityPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает ChangeAuthorityPromise.GetFuture()
```

<a id="sym-138568"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnOperationCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 36 · function

```
TFuture<FChangeClientReplicationResult> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation::FNotInSessionOperation::OnOperationCompleted()
```

Возвращает результат OperationCompletedPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает OperationCompletedPromise.GetFuture()
```

<a id="sym-138569"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::FExternalClientChangeRequestHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 43 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::FExternalClientChangeRequestHandler(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FSubmissionQueue & InSubmissionQueue)
```

AST · строки 43–51

```
48 Инициализирует — : StreamId(InStreamId) , GetStreamContentDelegate(MoveTemp(InGetStreamContentDelegate)) , SubmissionQueue(InSubmissionQueue)
51 Пустое тело функции.
```

<a id="sym-138570"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::~FExternalClientChangeRequestHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 53 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::~FExternalClientChangeRequestHandler()
```

AST · строки 53–64

```
59 Перебор — for (const TPair<FOperationId, TSharedRef<FClientChangeOperation>>& Op : PendingOperations)
62   Вызывает SubmissionQueue.Dequeue_GameThread(*Op.Value)
```

<a id="sym-138571"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 66 · function

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest(TAttribute<FChangeClientReplicationRequest> SubmissionParams)
```

AST · строки 66–82

```
68 Вызывает check(IsInGameThread())
69 Объявляет — TSharedRef<FClientChangeOperation> Result = FClientChangeOperation::StartOperation( StreamId, GetStreamContentDelegate, SubmissionQueue, [this, OperationId = NextOperationId, WeakToken = LifetimeToken.ToWeakPtr()]() { OnOperationCompleted(OperationId, WeakToken, this); }, MoveTemp(SubmissionParams) );
79 Вызывает PendingOperations.Add(NextOperationId, Result)
80 Операция — ++NextOperationId
81 Возвращает Result
```

<a id="sym-138572"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest::__anon9fc309360102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 74 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest::__anon9fc309360102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this, OperationId = NextOperationId, WeakToken = LifetimeToken.ToWeakPtr()]
75 Вызывает OnOperationCompleted(OperationId, WeakToken, this)
```

<a id="sym-138573"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 84 · function

```
void UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted(FOperationId OperationId,TWeakPtr<FToken> WeakToken,FExternalClientChangeRequestHandler * GuardedThis)
```

AST · строки 84–120

```
89 Объявляет — const TSharedPtr<FToken> TokenPin = WeakToken.Pin();
90 Если (!TokenPin)
94   Завершает вызов без значения
97 Объявляет — auto Unregister = [OperationId, GuardedThis]() { const int32 NumRemoved = GuardedThis->PendingOperations.Remove(OperationId); const bool bFailedInstantly = OperationId == GuardedThis->NextOperationId; check(NumRemoved > 0 || bFailedInstantly); };
104 Если (IsInGameThread())
106   Вызывает Unregister()
108 Иначе
111   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakToken, Unregister]() { // Latent callback. Must check for destruction of FExternalClientChangeRequestHandler again. if (const TSharedPtr<FToken> TokenPin = WeakToken.Pin()) { Unregister(); } })
```

<a id="sym-138574"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted::__anon9fc309360202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 98 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted::__anon9fc309360202()
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [OperationId, GuardedThis]
99 Объявляет — const int32 NumRemoved = GuardedThis->PendingOperations.Remove(OperationId);
100 Объявляет — const bool bFailedInstantly = OperationId == GuardedThis->NextOperationId;
101 Вызывает check(NumRemoved > 0 || bFailedInstantly)
```

<a id="sym-138575"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted::__anon9fc309360302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.cpp, строка 112 · function

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted::__anon9fc309360302()
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [WeakToken, Unregister]
114 Если (const TSharedPtr<FToken> TokenPin = WeakToken.Pin())
116   Вызывает Unregister()
```

<a id="sym-138576"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.h, строка 39 · prototype

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::MakeFailedOperation(EChangeStreamOperationResult StreamResult,EChangeAuthorityOperationResult AuthorityResult)
```

[Разбор связанной реализации](symbols-0139.md#sym-138564)

Комментарий исходника

```
@return An operation to return when not in any session.
```

<a id="sym-138577"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::FExternalClientChangeRequestHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.h, строка 46 · prototype

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::FExternalClientChangeRequestHandler(const FGuid & InStreamId,FGetStreamContent InGetStreamContentDelegate,FSubmissionQueue & InSubmissionQueue)
```

[Разбор связанной реализации](symbols-0139.md#sym-138569)

Комментарий исходника

```
@param InStreamId The stream ID the client uses.
@param InGetStreamContentDelegate Delegate for getting the content of the client's stream
@param InSubmissionQueue Used to enqueue the external requests. The owning FMultiUserReplicationManager ensures it outlives the constructed instance.
```

<a id="sym-138578"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::~FExternalClientChangeRequestHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.h, строка 51 · prototype

```
UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::~FExternalClientChangeRequestHandler()
```

[Разбор связанной реализации](symbols-0139.md#sym-138570)

<a id="sym-138579"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.h, строка 54 · prototype

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::HandleRequest(TAttribute<FChangeClientReplicationRequest> SubmissionParams)
```

[Разбор связанной реализации](symbols-0139.md#sym-138571)

Комментарий исходника

```
IMultiUserReplication::EnqueueChanges forwards requests to this function.
```

<a id="sym-138580"></a>

## UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/External/ExternalClientChangeRequestHandler.h, строка 95 · prototype

```
void UE::MultiUserClient::Replication::FExternalClientChangeRequestHandler::OnOperationCompleted(FOperationId OperationId,TWeakPtr<FToken> WeakToken,FExternalClientChangeRequestHandler * GuardedThis)
```

[Разбор связанной реализации](symbols-0139.md#sym-138573)

Комментарий исходника

```
Removes the operation from PendingOperations.
```

<a id="sym-138581"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::IsModifyingStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 30 · prototype

```
bool UE::MultiUserClient::Replication::ISubmissionOperation::IsModifyingStreams() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138582"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::OnCompleteStreamChangesFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 38 · prototype

```
TFuture<FSubmitStreamChangesResponse> UE::MultiUserClient::Replication::ISubmissionOperation::OnCompleteStreamChangesFuture_AnyThread()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138583"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::OnRequestAuthorityChangeFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 46 · prototype

```
TFuture<FSubmitAuthorityChangesRequest> UE::MultiUserClient::Replication::ISubmissionOperation::OnRequestAuthorityChangeFuture_AnyThread()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138584"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::OnCompleteAuthorityChangeFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 54 · prototype

```
TFuture<FSubmitAuthorityChangesResponse> UE::MultiUserClient::Replication::ISubmissionOperation::OnCompleteAuthorityChangeFuture_AnyThread()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138585"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::OnCompletedOperation_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 62 · prototype

```
TFuture<ESubmissionOperationCompletedCode> UE::MultiUserClient::Replication::ISubmissionOperation::OnCompletedOperation_AnyThread()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138586"></a>

## UE::MultiUserClient::Replication::ISubmissionOperation::~ISubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionOperation.h, строка 64 · prototype

```
UE::MultiUserClient::Replication::ISubmissionOperation::~ISubmissionOperation()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-138587"></a>

## UE::MultiUserClient::Replication::FSubmissionParams::IsStreamChangeEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 28 · function

```
bool UE::MultiUserClient::Replication::FSubmissionParams::IsStreamChangeEmpty() const
```

AST · строки 28–28

```
28 Возвращает !StreamRequest.IsSet() || StreamRequest->IsEmpty()
```

<a id="sym-138588"></a>

## UE::MultiUserClient::Replication::FSubmissionParams::IsAuthorityChangeEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 29 · function

```
bool UE::MultiUserClient::Replication::FSubmissionParams::IsAuthorityChangeEmpty() const
```

AST · строки 29–29

```
29 Возвращает !AuthorityRequest.IsSet() || AuthorityRequest->IsEmpty()
```

<a id="sym-138589"></a>

## UE::MultiUserClient::Replication::FSubmissionParams::IsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 30 · function

```
bool UE::MultiUserClient::Replication::FSubmissionParams::IsEmpty() const
```

AST · строки 30–30

```
30 Возвращает IsStreamChangeEmpty() && IsAuthorityChangeEmpty()
```

<a id="sym-138590"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::SubmitChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 55 · prototype

```
TSharedPtr<ISubmissionOperation> UE::MultiUserClient::Replication::ISubmissionWorkflow::SubmitChanges(FSubmissionParams Params)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138591"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::GetUploadability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 58 · prototype

```
EChangeUploadability UE::MultiUserClient::Replication::ISubmissionWorkflow::GetUploadability() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138592"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::CanSubmit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 59 · function

```
bool UE::MultiUserClient::Replication::ISubmissionWorkflow::CanSubmit() const
```

AST · строки 59–59

```
59 Возвращает GetUploadability() == EChangeUploadability::Ready
```

<a id="sym-138593"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 61 · prototype

```
UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStreamRequestCompleted,const FSubmitStreamChangesResponse &)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStreamRequestCompleted,const FSubmitStreamChangesResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-138594"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::OnStreamRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 66 · prototype

```
FOnStreamRequestCompleted & UE::MultiUserClient::Replication::ISubmissionWorkflow::OnStreamRequestCompleted_AnyThread()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138595"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 68 · prototype

```
UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAuthorityRequestCompleted,const FSubmitAuthorityChangesRequest &,const FSubmitAuthorityChangesResponse &)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAuthorityRequestCompleted,const FSubmitAuthorityChangesRequest &,const FSubmitAuthorityChangesResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-138596"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::OnAuthorityRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 73 · prototype

```
FOnAuthorityRequestCompleted & UE::MultiUserClient::Replication::ISubmissionWorkflow::OnAuthorityRequestCompleted_AnyThread()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138597"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 75 · prototype

```
UE::MultiUserClient::Replication::ISubmissionWorkflow::DECLARE_MULTICAST_DELEGATE(FOnSubmitOperationCompleted)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubmitOperationCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-138598"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::OnSubmitOperationCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 77 · prototype

```
FOnSubmitOperationCompleted & UE::MultiUserClient::Replication::ISubmissionWorkflow::OnSubmitOperationCompleted_AnyThread()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138599"></a>

## UE::MultiUserClient::Replication::ISubmissionWorkflow::~ISubmissionWorkflow

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 79 · prototype

```
UE::MultiUserClient::Replication::ISubmissionWorkflow::~ISubmissionWorkflow()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-138600"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnStreamRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 88 · function

```
FOnStreamRequestCompleted & UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnStreamRequestCompleted_AnyThread()
```

Границы Ctags · строки 88–88

```
88 Возвращает StreamRequestCompletedDelegate
```

<a id="sym-138601"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnAuthorityRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 89 · function

```
FOnAuthorityRequestCompleted & UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnAuthorityRequestCompleted_AnyThread()
```

Границы Ctags · строки 89–89

```
89 Возвращает AuthorityRequestCompletedDelegate
```

<a id="sym-138602"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnSubmitOperationCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/ISubmissionWorkflow.h, строка 90 · function

```
FOnSubmitOperationCompleted & UE::MultiUserClient::Replication::FSubmissionWorkflowBase::OnSubmitOperationCompleted_AnyThread()
```

Границы Ctags · строки 90–90

```
90 Возвращает OnSubmitOperationCompletedDelegate
```

<a id="sym-138603"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::BuildChangesForTransferal

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 35 · function

```
FObjectReassignment UE::MultiUserClient::Replication::ReassignObjectProperties::BuildChangesForTransferal(const FOnlineClientManager & ClientManager,TConstArrayView<FSoftObjectPath> ObjectsToReassign,const FGuid & StreamId)
```

AST · строки 35–95

```
37 Объявляет — FObjectReassignment Result;
38 Объявляет — TMap<FGuid, FConcertObjectReplicationMap>& OldRegisteredObjects = Result.OldRegisteredObjects;
39 Объявляет — TMap<FGuid, FConcertStreamFrequencySettings>& OldFrequencies = Result.OldFrequencies;
40 Объявляет — TMap<FGuid, FConcertReplication_ChangeStream_Request>& ReassignedClientRequests = Result.ReassignedClientRequests;
41 Объявляет — TMap<FGuid, TArray<FSoftObjectPath>>& ReassignedAuthority = Result.ReassignedAuthority;
43 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectsToReassign)
45   Объявляет — const FConcertObjectInStreamID ObjectId{ StreamId, ObjectPath };
47   Объявляет — const FGlobalAuthorityCache& AuthorityCache = ClientManager.GetAuthorityCache();
48   Вызывает AuthorityCache.ForEachClientWithObjectInStream(ObjectPath, [&ClientManager, &OldRegisteredObjects, &OldFrequencies, &ReassignedClientRequests, &ReassignedAuthority, &ObjectPath, &ObjectId, &AuthorityCache](const FGuid& ClientId) { // Get the property assignments of the client being reassigned from const FOnlineClient* ClientToReassignFrom = ClientManager.FindClient(ClientId); if (!ensureMsgf(ClientToReassignFrom, TEXT("Authority cache out of sync"))) { return EBreakBehavior::Continue; } const IClientStreamSynchronizer& ReassignedStreamSynchronizer = ClientToReassignFrom->GetStreamSynchronizer(); const FConcertReplicatedObjectInfo* ObjectInfo = ReassignedStreamSynchronizer.GetServerState().ReplicatedObjects.Find(ObjectId.Object); if (!ensureMsgf(ObjectInfo, TEXT("ForEachClientWithObjectInStream lied"))) { return EBreakBehavior::Continue; } // Transfer from client being reassigned from to the client being assigned to OldRegisteredObjects.FindOrAdd(ClientId).ReplicatedObjects.Add(ObjectPath, *ObjectInfo); // Remove the object completely from the reassigned client. ReassignedClientRequests.FindOrAdd(ClientId).ObjectsToRemove.Add(ObjectId); // Later we can determine whether to give the assigned to client authority if (AuthorityCache.HasAuthorityOverObject(ObjectPath, ClientId)) { ReassignedAuthority.FindOrAdd(ClientId).Add(ObjectPath); } // Keep track of this object's frequency settings so it can be transferred const FConcertObjectReplicationSettings* OverrideFrequencySettings = ReassignedStreamSynchronizer.GetFrequencySettings().ObjectOverrides.Find(ObjectId.Object); if (OverrideFrequencySettings) { OldFrequencies.FindOrAdd(ClientId).ObjectOverrides.Add(ObjectId.Object, *OverrideFrequencySettings); } return EBreakBehavior::Continue; })
87 Перебор — for (TPair<FGuid, FConcertStreamFrequencySettings>& OldFrequency : OldFrequencies)
89   Объявляет — const FOnlineClient* ClientToReassignFrom = ClientManager.FindClient(OldFrequency.Key);
90   Вызывает check(ClientToReassignFrom)
91   Записывает в OldFrequency.Value.Defaults значение ClientToReassignFrom->GetStreamSynchronizer().GetFrequencySettings().Defaults
94 Возвращает Result
```

<a id="sym-138604"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::BuildChangesForTransferal::__anonbba34fe30102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 50 · function

```
UE::MultiUserClient::Replication::ReassignObjectProperties::BuildChangesForTransferal::__anonbba34fe30102(const FGuid& ClientId)
```

Лямбда AST · строки 50–83

```
49 Захват лямбды — [&ClientManager, &OldRegisteredObjects, &OldFrequencies, &ReassignedClientRequests, &ReassignedAuthority, &ObjectPath, &ObjectId, &AuthorityCache]
52 Объявляет — const FOnlineClient* ClientToReassignFrom = ClientManager.FindClient(ClientId);
53 Если (!ensureMsgf(ClientToReassignFrom, TEXT("Authority cache out of sync")))
55   Возвращает EBreakBehavior::Continue
58 Объявляет — const IClientStreamSynchronizer& ReassignedStreamSynchronizer = ClientToReassignFrom->GetStreamSynchronizer();
59 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = ReassignedStreamSynchronizer.GetServerState().ReplicatedObjects.Find(ObjectId.Object);
60 Если (!ensureMsgf(ObjectInfo, TEXT("ForEachClientWithObjectInStream lied")))
62   Возвращает EBreakBehavior::Continue
66 Вызывает OldRegisteredObjects.FindOrAdd(ClientId).ReplicatedObjects.Add(ObjectPath, *ObjectInfo)
68 Вызывает ReassignedClientRequests.FindOrAdd(ClientId).ObjectsToRemove.Add(ObjectId)
70 Если (AuthorityCache.HasAuthorityOverObject(ObjectPath, ClientId))
72   Вызывает ReassignedAuthority.FindOrAdd(ClientId).Add(ObjectPath)
76 Объявляет — const FConcertObjectReplicationSettings* OverrideFrequencySettings = ReassignedStreamSynchronizer.GetFrequencySettings().ObjectOverrides.Find(ObjectId.Object);
77 Если (OverrideFrequencySettings)
79   Вызывает OldFrequencies.FindOrAdd(ClientId).ObjectOverrides.Add(ObjectId.Object, *OverrideFrequencySettings)
82 Возвращает EBreakBehavior::Continue
```

<a id="sym-138605"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::GetHighestFrequency

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 97 · function

```
FConcertObjectReplicationSettings UE::MultiUserClient::Replication::ReassignObjectProperties::GetHighestFrequency(const FSoftObjectPath & Object,const TMap<FClientId,FConcertStreamFrequencySettings> & OldFrequencies)
```

AST · строки 97–113

```
99 Объявляет — TOptional<FConcertObjectReplicationSettings> Settings;
100 Перебор — for (const TPair<FClientId, FConcertStreamFrequencySettings>& Pair : OldFrequencies)
102   Объявляет — const FConcertObjectReplicationSettings& ClientSettings = Pair.Value.GetSettingsFor(Object);
103   Если (!Settings)
105     Записывает в Settings значение ClientSettings
107   Иначе
107     Если (*Settings <= ClientSettings)
109       Записывает в Settings значение ClientSettings
112 Возвращает Settings.Get(FConcertObjectReplicationSettings{})
```

<a id="sym-138606"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::MakeChangelistFromAppliedChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 116 · function

```
TPair<FStreamChangelist,FFrequencyChangelist> UE::MultiUserClient::Replication::ReassignObjectProperties::MakeChangelistFromAppliedChanges(const TMap<FGuid,FConcertObjectReplicationMap> & OldRegisteredObjects,const TMap<FClientId,FConcertStreamFrequencySettings> & OldFrequencies,const FParallelExecutionResult & ParallelExecutionResult,const IClientStreamSynchronizer & AssignedToStreamSynchronizer)
```

AST · строки 116–171

```
123 Объявляет — FStreamChangelist ObjectChanges;
124 Объявляет — FFrequencyChangelist FrequencyChanges;
126 Объявляет — const FConcertObjectReplicationMap& CurrentTargetClientState = AssignedToStreamSynchronizer.GetServerState();
127 Объявляет — const FConcertStreamFrequencySettings& CurrentFrequencySettings = AssignedToStreamSynchronizer.GetFrequencySettings();
128 Объявляет — const FGuid TargetStreamId = AssignedToStreamSynchronizer.GetStreamId();
129 Перебор — for (const TPair<FGuid, FSubmitStreamChangesResponse>& ChangesRequestedOnRemote : ParallelExecutionResult.StreamResponses)
131   Объявляет — const TOptional<FCompletedChangeSubmission>& SubmissionInfo = ChangesRequestedOnRemote.Value.SubmissionInfo;
132   Если (!SubmissionInfo || SubmissionInfo->Response.IsFailure())
134     Переходит к следующей итерации — continue;
137   Объявляет — const FConcertObjectReplicationMap& ObjectReplicationMap = OldRegisteredObjects[ChangesRequestedOnRemote.Key];
138   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ChangesToApply : ObjectReplicationMap.ReplicatedObjects)
140     Объявляет — const FSoftObjectPath& ObjectPath = ChangesToApply.Key;
141     Объявляет — const FConcertObjectInStreamID ObjectId { TargetStreamId, ObjectPath };
142     Объявляет — TOptional<FConcertReplication_ChangeStream_PutObject> PutRequest = FConcertReplication_ChangeStream_PutObject::MakeFromInfo(ChangesToApply.Value);
143     Если (!ensure(PutRequest))
145       Переходит к следующей итерации — continue;
150     Объявляет — const FConcertReplicatedObjectInfo* CurrentInfo = CurrentTargetClientState.ReplicatedObjects.Find(ObjectId.Object);
151     Если (CurrentInfo)
153       Перебор — for (const FConcertPropertyChain& PropertyChain : CurrentInfo->PropertySelection.ReplicatedProperties)
155         Вызывает PutRequest->Properties.ReplicatedProperties.Add(PropertyChain)
159     Вызывает ObjectChanges.ObjectsToPut.Add(ObjectId, MoveTemp(*PutRequest))
162     Объявляет — const FConcertObjectReplicationSettings& CurrentObjectFrequencySettings = CurrentFrequencySettings.GetSettingsFor(ObjectPath);
163     Объявляет — const FConcertObjectReplicationSettings HighestSourceFrequencySettings = GetHighestFrequency(ObjectPath, OldFrequencies);
164     Если (CurrentObjectFrequencySettings < HighestSourceFrequencySettings)
166       Вызывает FrequencyChanges.OverridesToAdd.Add(ObjectPath, HighestSourceFrequencySettings)
170 Возвращает { ObjectChanges, FrequencyChanges }
```

<a id="sym-138607"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::MakeAuthorityRequestFrom

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 174 · function

```
FConcertReplication_ChangeAuthority_Request UE::MultiUserClient::Replication::ReassignObjectProperties::MakeAuthorityRequestFrom(const TMap<FGuid,TArray<FSoftObjectPath>> & ReassignedAuthority,const FParallelExecutionResult & ParallelExecutionResult,const FGuid & TargetStreamId)
```

AST · строки 174–201

```
180 Объявляет — FConcertReplication_ChangeAuthority_Request ResultRequest;
181 Перебор — for (const TPair<FGuid, FSubmitStreamChangesResponse>& ChangesRequestedOnRemote : ParallelExecutionResult.StreamResponses)
183   Объявляет — const TOptional<FCompletedChangeSubmission>& SubmissionInfo = ChangesRequestedOnRemote.Value.SubmissionInfo;
184   Если (!SubmissionInfo || SubmissionInfo->Response.IsFailure())
186     Переходит к следующей итерации — continue;
189   Объявляет — const TArray<FSoftObjectPath>* PreviousAuthority = ReassignedAuthority.Find(ChangesRequestedOnRemote.Key);
190   Если (!PreviousAuthority)
192     Переходит к следующей итерации — continue;
195   Перебор — for (const FSoftObjectPath& ObjectPath : *PreviousAuthority)
197     Вызывает ResultRequest.TakeAuthority.Add(ObjectPath, FConcertStreamArray{{ TargetStreamId }})
200 Возвращает ResultRequest
```

<a id="sym-138608"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent_SingleObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 204 · function

```
bool UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent_SingleObject(const FConcertObjectReplicationMap & TargetClientObjects,const FOnlineClientManager & ClientManager,const FSoftObjectPath & ObjectToCheck)
```

AST · строки 204–230

```
210 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = TargetClientObjects.ReplicatedObjects.Find(ObjectToCheck);
212 Объявляет — bool bIncludesAllOtherClients = true;
213 Вызывает ClientManager.ForEachClient([&ObjectToCheck, ObjectInfo, &bIncludesAllOtherClients](const FOnlineClient& OtherClient) { const FConcertObjectReplicationMap& OtherClientObjects = OtherClient.GetStreamSynchronizer().GetServerState(); const FConcertReplicatedObjectInfo* OtherObjectInfo = OtherClientObjects.ReplicatedObjects.Find(ObjectToCheck); // TargetClient has at least as much if OtherClient has nothing if (!OtherObjectInfo || OtherObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty()) { return EBreakBehavior::Continue; } const bool bTargetContainsOther = ObjectInfo && ObjectInfo->PropertySelection.Includes(OtherObjectInfo->PropertySelection); bIncludesAllOtherClients &= bTargetContainsOther; return bIncludesAllOtherClients ? EBreakBehavior::Continue : EBreakBehavior::Break; })
229 Возвращает bIncludesAllOtherClients
```

<a id="sym-138609"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent_SingleObject::__anonbba34fe30202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 214 · function

```
UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent_SingleObject::__anonbba34fe30202(const FOnlineClient& OtherClient)
```

Лямбда AST · строки 214–227

```
213 Захват лямбды — [&ObjectToCheck, ObjectInfo, &bIncludesAllOtherClients]
215 Объявляет — const FConcertObjectReplicationMap& OtherClientObjects = OtherClient.GetStreamSynchronizer().GetServerState();
216 Объявляет — const FConcertReplicatedObjectInfo* OtherObjectInfo = OtherClientObjects.ReplicatedObjects.Find(ObjectToCheck);
219 Если (!OtherObjectInfo || OtherObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty())
221   Возвращает EBreakBehavior::Continue
224 Объявляет — const bool bTargetContainsOther = ObjectInfo && ObjectInfo->PropertySelection.Includes(OtherObjectInfo->PropertySelection);
225 Обновляет bIncludesAllOtherClients операцией &= с bTargetContainsOther
226 Возвращает bIncludesAllOtherClients ? EBreakBehavior::Continue : EBreakBehavior::Break
```

<a id="sym-138610"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 233 · function

```
bool UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent(const FGuid & TargetClientId,TConstArrayView<FSoftObjectPath> ObjectsToCheck,const FOnlineClientManager & ClientManager)
```

AST · строки 233–250

```
239 Объявляет — const FOnlineClient* TargetClient = ClientManager.FindClient(TargetClientId);
240 Если (!ensure(TargetClient))
242   Возвращает false
245 Объявляет — const FConcertObjectReplicationMap& TargetClientObjects = TargetClient->GetStreamSynchronizer().GetServerState();
246 Возвращает Algo::AllOf(ObjectsToCheck, [&ClientManager, &TargetClientObjects](const FSoftObjectPath& ObjectToCheck) { return DoesTargetIncludeOtherClientsContent_SingleObject(TargetClientObjects, ClientManager, ObjectToCheck); })
```

<a id="sym-138611"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent::__anonbba34fe30302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 247 · function

```
UE::MultiUserClient::Replication::ReassignObjectProperties::DoesTargetIncludeOtherClientsContent::__anonbba34fe30302(const FSoftObjectPath& ObjectToCheck)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&ClientManager, &TargetClientObjects]
248 Возвращает DoesTargetIncludeOtherClientsContent_SingleObject(TargetClientObjects, ClientManager, ObjectToCheck)
```

<a id="sym-138612"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::HasAnyProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 253 · function

```
bool UE::MultiUserClient::Replication::ReassignObjectProperties::HasAnyProperties(const FGuid & ClientId,TConstArrayView<FSoftObjectPath> ObjectsToCheck,const FOnlineClientManager & ClientManager)
```

AST · строки 253–267

```
255 Объявляет — const FOnlineClient* TargetClient = ClientManager.FindClient(ClientId);
256 Если (!ensure(TargetClient))
258   Возвращает false
261 Объявляет — const FConcertObjectReplicationMap& TargetClientObjects = TargetClient->GetStreamSynchronizer().GetServerState();
262 Возвращает Algo::AnyOf(ObjectsToCheck, [&TargetClientObjects](const FSoftObjectPath& ObjectPath) { const FConcertReplicatedObjectInfo* ObjectInfo = TargetClientObjects.ReplicatedObjects.Find(ObjectPath); return ObjectInfo && !ObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty(); })
```

<a id="sym-138613"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::HasAnyProperties::__anonbba34fe30402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 263 · function

```
UE::MultiUserClient::Replication::ReassignObjectProperties::HasAnyProperties::__anonbba34fe30402(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [&TargetClientObjects]
264 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = TargetClientObjects.ReplicatedObjects.Find(ObjectPath);
265 Возвращает ObjectInfo && !ObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty()
```

<a id="sym-138614"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::EnumerateOwningOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 270 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,const FGuid &> void UE::MultiUserClient::Replication::ReassignObjectProperties::EnumerateOwningOnlineClients(const FOnlineClientManager & ClientManager,const FSoftObjectPath & ObjectPath,TCallback && Callback)
```

AST · строки 270–281

```
276 Вызывает ClientManager.ForEachClient([&ObjectPath, &Callback](const FOnlineClient& ReplicationClient) { const bool bHasProperties = ReplicationClient.GetStreamSynchronizer().GetServerState().HasProperties(ObjectPath); return bHasProperties ? Callback(ReplicationClient.GetEndpointId()) : EBreakBehavior::Continue; })
```

<a id="sym-138615"></a>

## UE::MultiUserClient::Replication::ReassignObjectProperties::EnumerateOwningOnlineClients::__anonbba34fe30502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 277 · function

```
UE::MultiUserClient::Replication::ReassignObjectProperties::EnumerateOwningOnlineClients::__anonbba34fe30502(const FOnlineClient& ReplicationClient)
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [&ObjectPath, &Callback]
278 Объявляет — const bool bHasProperties = ReplicationClient.GetStreamSynchronizer().GetServerState().HasProperties(ObjectPath);
279 Возвращает bHasProperties ? Callback(ReplicationClient.GetEndpointId()) : EBreakBehavior::Continue
```

<a id="sym-138616"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FReassignObjectPropertiesLogic

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 286 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FReassignObjectPropertiesLogic(FOnlineClientManager & InClientManager)
```

AST · строки 286–290

```
287 Инициализирует — : ClientManager(InClientManager)
289 Вызывает ClientManager.OnRemoteClientsChanged().AddRaw(this, &FReassignObjectPropertiesLogic::OnRemoteClientsChanged)
```

<a id="sym-138617"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::~FReassignObjectPropertiesLogic

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 292 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::~FReassignObjectPropertiesLogic()
```

AST · строки 292–302

```
296 Вызывает ClientManager.OnRemoteClientsChanged().RemoveAll(this)
298 Если (FSubmissionQueue* SubmissionQueue = FindSubmissionQueueForTargetClient())
300   Вызывает SubmissionQueue->Dequeue_GameThread(*this)
```

<a id="sym-138618"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 304 · function

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf(TConstArrayView<FSoftObjectPath> Objects,const FGuid & TargetClientId) const
```

AST · строки 304–316

```
306 Объявляет — bool bOwnsAny = false;
307 Цикл — for (int32 i = 0; i < Objects.Num() && !bOwnsAny; ++i)
309   Вызывает ReassignObjectProperties::EnumerateOwningOnlineClients(ClientManager, Objects[i],[&bOwnsAny, &TargetClientId](const FGuid& ClientId) { bOwnsAny |= ClientId == TargetClientId; return bOwnsAny ? EBreakBehavior::Break : EBreakBehavior::Continue; })
315 Возвращает bOwnsAny
```

<a id="sym-138619"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf::__anonbba34fe30602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 310 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf::__anonbba34fe30602(const FGuid& ClientId)
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [&bOwnsAny, &TargetClientId]
311 Обновляет bOwnsAny операцией |= с ClientId == TargetClientId
312 Возвращает bOwnsAny ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138620"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 318 · function

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned(TConstArrayView<FSoftObjectPath> Objects) const
```

AST · строки 318–330

```
320 Объявляет — bool bOwnsAny = false;
321 Цикл — for (int32 i = 0; i < Objects.Num() && !bOwnsAny; ++i)
323   Вызывает ReassignObjectProperties::EnumerateOwningOnlineClients(ClientManager,Objects[i], [&bOwnsAny](const FGuid& ClientId) { bOwnsAny = true; return bOwnsAny ? EBreakBehavior::Break : EBreakBehavior::Continue; })
329 Возвращает bOwnsAny
```

<a id="sym-138621"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned::__anonbba34fe30702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 324 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned::__anonbba34fe30702(const FGuid& ClientId)
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [&bOwnsAny]
325 Записывает в bOwnsAny значение true
326 Возвращает bOwnsAny ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138622"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::CanReassignAnyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 333 · function

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::CanReassignAnyTo(TConstArrayView<FSoftObjectPath> ObjectsToReassign,const FGuid & ClientId,FText * Reason) const
```

AST · строки 333–363

```
336 Если (InProgressOperation)
338   Вызывает SET_REASON(LOCTEXT("OperationInProgress", "Wait for the previous reassignment operation to finish."))
339   Возвращает false
342 Объявляет — const FOnlineClient* Client = ClientManager.FindClient(ClientId);
343 Если (!Client)
345   Вызывает SET_REASON(LOCTEXT("Reason.ClientDisconnected", "Client disconnected"))
346   Возвращает false
350 Если (ReassignObjectProperties::DoesTargetIncludeOtherClientsContent(ClientId, ObjectsToReassign, ClientManager))
352   Объявляет — const bool bHasAnyProperties = ReassignObjectProperties::HasAnyProperties(ClientId, ObjectsToReassign, ClientManager);
353   Вызывает SET_REASON( FText::Format( LOCTEXT("Reason.NothingToAssignFmt", "Nothing to assign: {0}"), bHasAnyProperties ? LOCTEXT("OwnsAll", "client already owns all properties.") : LOCTEXT("HasNone", "assign some properties first.") ) )
359   Возвращает false
362 Возвращает true
```

<a id="sym-138623"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 366 · function

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo(TArray<FSoftObjectPath> ObjectsToReassign,const FGuid & ClientId)
```

AST · строки 366–408

```
368 Объявляет — using namespace ConcertSyncClient::Replication;
370 Объявляет — const FOnlineClient* ClientToAssignTo = ClientManager.FindClient(ClientId);
371 Если (!ensure(ClientToAssignTo))
373   Вызывает UE_LOGF(LogConcert, Error, "Property Reassignment: The target client is not editable.")
374   Завершает вызов без значения
377 Объявляет — const IClientStreamSynchronizer& StreamSynchronizer = ClientToAssignTo->GetStreamSynchronizer();
378 Объявляет — const FGuid& TargetStreamId = StreamSynchronizer.GetStreamId();
379 Объявляет — auto[OldRegisteredObjects, OldFrequencies, ReassignedClientRequests, ReassignedAuthority] = ReassignObjectProperties::BuildChangesForTransferal( ClientManager, ObjectsToReassign, TargetStreamId );
387 Объявляет — const TSharedPtr<IParallelSubmissionOperation> ParallelSubmissionOperation = ExecuteParallelStreamChanges(ClientManager, ReassignedClientRequests);
388 Если (!ensureMsgf(ParallelSubmissionOperation, TEXT("Investigate why starting task failed")))
390   Завершает вызов без значения
393 Записывает в InProgressOperation значение FOperationData{ MoveTemp(ObjectsToReassign), ClientId, MoveTemp(OldRegisteredObjects),MoveTemp(OldFrequencies), MoveTemp(ReassignedAuthority), ParallelSubmissionOperation.ToSharedRef() }
397 Вызывает ParallelSubmissionOperation->OnCompletedFuture_AnyThread() .Next([this](FParallelExecutionResult&& Result) { // When "this" is being destroyed, there is no sense in further processing. // IParallelSubmissionOperation's RAII sets bWasCancelled = true when it is destroyed. // The IParallelSubmissionOperation is destroyed just before "this" due to InProgressOperation keeping the only strong reference. if (!Result.bWasCancelled) { OnAssignedFromClientsCompleted(Result); } })
```

<a id="sym-138624"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo::__anonbba34fe30802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 399 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo::__anonbba34fe30802(FParallelExecutionResult&& Result)
```

Лямбда AST · строки 399–407

```
398 Захват лямбды — [this]
403 Если (!Result.bWasCancelled)
405   Вызывает OnAssignedFromClientsCompleted(Result)
```

<a id="sym-138625"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 410 · function

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning(const FSoftObjectPath & ObjectPath) const
```

AST · строки 410–422

```
412 Если (!InProgressOperation)
414   Возвращает false
417 Возвращает Algo::AnyOf(InProgressOperation->OldRegisteredObjects, [&ObjectPath](const TPair<FGuid, FConcertObjectReplicationMap>& Change) { const FConcertReplicatedObjectInfo* ObjectInfo = Change.Value.ReplicatedObjects.Find(ObjectPath); return ObjectInfo && !ObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty(); })
```

<a id="sym-138626"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning::__anonbba34fe30902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 418 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning::__anonbba34fe30902(const TPair<FGuid, FConcertObjectReplicationMap>& Change)
```

Лямбда AST · строки 418–421

```
417 Захват лямбды — [&ObjectPath]
419 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Change.Value.ReplicatedObjects.Find(ObjectPath);
420 Возвращает ObjectInfo && !ObjectInfo->PropertySelection.ReplicatedProperties.IsEmpty()
```

<a id="sym-138627"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GetTimeReassignmentWasStarted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 424 · function

```
TOptional<FDateTime> UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GetTimeReassignmentWasStarted() const
```

AST · строки 424–427

```
426 Возвращает InProgressOperation ? InProgressOperation->StartTime : TOptional<FDateTime>{}
```

<a id="sym-138628"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnRemoteClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 429 · function

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnRemoteClientsChanged()
```

AST · строки 429–439

```
431 Если (InProgressOperation && !ClientManager.FindClient(InProgressOperation->AssignedToClient))
433   Вызывает UE_LOGF(LogConcert, Warning, "Client %ls disconnected while reassigning objects to it. Cancelling the operation however object may already have been removed on other clients.", *InProgressOperation->AssignedToClient.ToString() )
437   Вызывает InProgressOperation.Reset()
```

<a id="sym-138629"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 441 · function

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted(FParallelExecutionResult ParallelResult)
```

AST · строки 441–454

```
443 Записывает в InProgressOperation->ParallelIntermediateResult значение MoveTemp(ParallelResult)
444 Вызывает GuardedExecuteOnGameThread([this]() { FSubmissionQueue* SubmissionQueue = FindSubmissionQueueForTargetClient(); if (ensureMsgf(SubmissionQueue, TEXT("Target client (likely) disconnected during reassignment but FReassignObjectPropertiesLogic should have handled canelling the reassignment."))) { // It would be better to check ParallelResult for failed sub-actions and possibly take them out of the request we're about to send to the reassigned to client.
				// For now, we'll just send and worst case the change is rejected by the server. SubmissionQueue->SubmitNowOrEnqueue_GameThread(*this); } })
```

<a id="sym-138630"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted::__anonbba34fe30a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 445 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted::__anonbba34fe30a02()
```

Лямбда AST · строки 445–453

```
444 Захват лямбды — [this]
446 Объявляет — FSubmissionQueue* SubmissionQueue = FindSubmissionQueueForTargetClient();
447 Если (ensureMsgf(SubmissionQueue, TEXT("Target client (likely) disconnected during reassignment but FReassignObjectPropertiesLogic should have handled canelling the reassignment.")))
451   Вызывает SubmissionQueue->SubmitNowOrEnqueue_GameThread(*this)
```

<a id="sym-138631"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FindSubmissionQueueForTargetClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 456 · function

```
FSubmissionQueue * UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FindSubmissionQueueForTargetClient() const
```

AST · строки 456–462

```
458 Объявляет — FOnlineClient* Client = InProgressOperation.IsSet() ? ClientManager.FindClient(InProgressOperation->AssignedToClient) : nullptr;
461 Возвращает Client ? &Client->GetSubmissionQueue() : nullptr
```

<a id="sym-138632"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 464 · function

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

AST · строки 464–521

```
467 Если (!InProgressOperation)
469   Завершает вызов без значения
472 Объявляет — const FOnlineClient* ClientToAssignTo = ClientManager.FindClient(InProgressOperation->AssignedToClient);
473 Если (!ensureMsgf(ClientToAssignTo, TEXT("FReassignObjectPropertiesLogic should have cancelled the change upon disconnect")))
475   Вызывает UE_LOGF(LogConcert, Error, "Property Reassignment: The target client is no longer editable.")
476   Завершает вызов без значения
480 Объявляет — const FParallelExecutionResult& ParallelResult = *InProgressOperation->ParallelIntermediateResult;
481 Объявляет — const bool bAtLeastOneSucceeded = Algo::AnyOf(ParallelResult.StreamResponses, [](const TPair<FGuid, FSubmitStreamChangesResponse>& Response) { return Response.Value.SubmissionInfo && Response.Value.SubmissionInfo->Response.IsSuccess(); });
485 Если (!bAtLeastOneSucceeded)
487   Вызывает UE_LOGF(LogConcert, Warning, "Property Reassignment: No reassignment will take place because all remote clients failed.")
488   Вызывает InProgressOperation.Reset()
489   Завершает вызов без значения
492 Объявляет — const IClientStreamSynchronizer& StreamSynchronizer = ClientToAssignTo->GetStreamSynchronizer();
493 Объявляет — const FGuid& StreamId = StreamSynchronizer.GetStreamId();
494 Объявляет — const bool bIsStreamRegistered = !StreamSynchronizer.GetServerState().IsEmpty();
495 Объявляет — auto[ObjectChanges, FrequencyChanges] = ReassignObjectProperties::MakeChangelistFromAppliedChanges( InProgressOperation->OldRegisteredObjects, InProgressOperation->OldFrequencies, ParallelResult, StreamSynchronizer );
501 Объявляет — FConcertReplication_ChangeStream_Request AssignedToClientRequest = bIsStreamRegistered ? StreamRequestUtils::BuildChangeRequest_UpdateExistingStream(StreamId, ObjectChanges, MoveTemp(FrequencyChanges)) : StreamRequestUtils::BuildChangeRequest_CreateNewStream(StreamId, ObjectChanges, MoveTemp(FrequencyChanges));
505 Объявляет — const TSharedPtr<ISubmissionOperation> SubmitOperation = Workflow.SubmitChanges({ MoveTemp(AssignedToClientRequest), ReassignObjectProperties::MakeAuthorityRequestFrom(InProgressOperation->OldAuthority, ParallelResult, StreamId) });
509 Если (!ensure(SubmitOperation))
511   Вызывает UE_LOGF(LogConcert, Error, "Property Reassignment: Failed to give target client properties.")
512   Завершает вызов без значения
515 Вызывает SubmitOperation->OnCompletedOperation_AnyThread().Next([this](ESubmissionOperationCompletedCode) { // We're not on game thread if OnCompletedOperation completes due to a timeout. // By contract, IParallelSubmissionOperation must be destroyed on the game thread! GuardedExecuteOnGameThread([this]() { InProgressOperation.Reset(); }); })
```

<a id="sym-138633"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 482 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30b02(const TPair<FGuid, FSubmitStreamChangesResponse>& Response)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — []
483 Возвращает Response.Value.SubmissionInfo && Response.Value.SubmissionInfo->Response.IsSuccess()
```

<a id="sym-138634"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 516 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30c02(ESubmissionOperationCompletedCode)
```

Лямбда AST · строки 516–520

```
515 Захват лямбды — [this]
519 Вызывает GuardedExecuteOnGameThread([this]() { InProgressOperation.Reset(); })
```

<a id="sym-138635"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30c02::__anonbba34fe30d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 519 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread::__anonbba34fe30c02::__anonbba34fe30d02()
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — [this]
519 Вызывает InProgressOperation.Reset()
```

<a id="sym-138636"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 523 · function

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread(TUniqueFunction<void ()> Callback) const
```

AST · строки 523–539

```
525 Если (IsInGameThread())
527   Вызывает Callback()
529 Иначе
531   Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), WeakToken = DestructionToken.ToWeakPtr()]() { if (WeakToken.IsValid()) { Callback(); } })
```

<a id="sym-138637"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread::__anonbba34fe30e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.cpp, строка 532 · function

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread::__anonbba34fe30e02()
```

Лямбда AST · строки 532–537

```
531 Захват лямбды — [Callback = MoveTemp(Callback), WeakToken = DestructionToken.ToWeakPtr()]
533 Если (WeakToken.IsValid())
535   Вызывает Callback()
```

<a id="sym-138638"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FReassignObjectPropertiesLogic

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 44 · prototype

```
UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FReassignObjectPropertiesLogic(FOnlineClientManager & InClientManager)
```

[Разбор связанной реализации](symbols-0139.md#sym-138616)

<a id="sym-138639"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 48 · prototype

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OwnsAnyOf(TConstArrayView<FSoftObjectPath> Objects,const FGuid & TargetClientId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138618)

Комментарий исходника

```
@return Whether ClientId has ownership over at least one
```

<a id="sym-138640"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 50 · prototype

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsAnyObjectOwned(TConstArrayView<FSoftObjectPath> Objects) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138620)

Комментарий исходника

```
@return Whether any of the following objects has at least one owner
```

<a id="sym-138641"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::CanReassignAnyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 53 · prototype

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::CanReassignAnyTo(TConstArrayView<FSoftObjectPath> ObjectsToReassign,const FGuid & ClientId,FText * Reason=nullptr) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138622)

Комментарий исходника

```
@return Whether content can be assigned to this client (not possible if client does not allow remote changing of streams).
```

<a id="sym-138642"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 55 · prototype

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::ReassignAllTo(TArray<FSoftObjectPath> ObjectsToReassign,const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138623)

Комментарий исходника

```
Reassigns all properties mapped to the objects from other clients to ClientId.
```

<a id="sym-138643"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 58 · prototype

```
bool UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::IsReassigning(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138625)

Комментарий исходника

```
@return Whether ObjectPath is currently being reassigned by this logic.
```

<a id="sym-138644"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GetTimeReassignmentWasStarted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 60 · prototype

```
TOptional<FDateTime> UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GetTimeReassignmentWasStarted() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138627)

Комментарий исходника

```
@return The local time at which reassignment operation was started. Useful for UI showing throbber but only if operation takes long.
```

<a id="sym-138645"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnRemoteClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 104 · prototype

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnRemoteClientsChanged()
```

[Разбор связанной реализации](symbols-0139.md#sym-138628)

<a id="sym-138646"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 107 · prototype

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::OnAssignedFromClientsCompleted(FParallelExecutionResult ParallelResult)
```

[Разбор связанной реализации](symbols-0139.md#sym-138629)

Комментарий исходника

```
Called once all clients being reassigned have remove their object bindings. The target client will now receive all the previous bindings.
```

<a id="sym-138647"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FindSubmissionQueueForTargetClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 109 · prototype

```
FSubmissionQueue * UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::FindSubmissionQueueForTargetClient() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138631)

Комментарий исходника

```
@return Finds the submission queue for the client being reassigned to.
```

<a id="sym-138648"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 112 · prototype

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138632)

Комментарий исходника

```
~ Begin IDeferredSubmitter Interface
```

<a id="sym-138649"></a>

## UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/MultiEdit/ReassignObjectPropertiesLogic.h, строка 116 · prototype

```
void UE::MultiUserClient::Replication::FReassignObjectPropertiesLogic::GuardedExecuteOnGameThread(TUniqueFunction<void ()> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138636)

Комментарий исходника

```
Executes an action straight away if on game thread or schedules for it to be executed. Will ensure that "this" is not destroyed if scheduled latently.
```

<a id="sym-138650"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.cpp, строка 17 · function

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Construct(const FArguments & InArgs)
```

AST · строки 17–26

```
19 Записывает в ErrorsAttribute значение InArgs._Errors
21 Вызывает Super::Construct( Super::FArguments() .Message(LOCTEXT("MainMessage", "Errors taking ownership")) .OnCloseClicked(InArgs._OnCloseClicked) )
```

<a id="sym-138651"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Refresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.cpp, строка 28 · function

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Refresh()
```

AST · строки 28–43

```
30 Объявляет — TSharedRef<SVerticalBox> Result = SNew(SVerticalBox);
31 Объявляет — const FAccumulatedAuthorityErrors& Errors = *ErrorsAttribute.Get();
33 Если (Errors.NumTimeouts > 0)
35   Вызывает AddTimeoutErrorWidget(Result, Errors)
37 Если (!Errors.Rejected.IsEmpty())
39   Вызывает AddRejectionErrorWidget(Result, Errors)
42 Вызывает SetErrorContent(Result)
```

<a id="sym-138652"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddTimeoutErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.cpp, строка 45 · function

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddTimeoutErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedAuthorityErrors & Errors)
```

AST · строки 45–55

```
47 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("TimeoutsFmt", "{0} {0}|plural(one=Timeout,other=Timeouts)"), Errors.NumTimeouts)) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138653"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.cpp, строка 57 · function

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedAuthorityErrors & Errors)
```

AST · строки 57–74

```
59 Объявляет — const int32 NumConflicts = Algo::TransformAccumulate(Errors.Rejected, [](const TPair<FSoftObjectPath, int32>& Pair){ return Pair.Value; }, 0);
60 Объявляет — const FText Text = FText::Format( LOCTEXT("RejectionsFmt", "{0} {0}|plural(one=Rejection,other=Rejections) for {1} {1}|plural(one=Object,other=Objects)"), NumConflicts, Errors.Rejected.Num() );
66 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(Text) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138654"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget::__anon4d831a540102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.cpp, строка 59 · function

```
UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget::__anon4d831a540102(const TPair<FSoftObjectPath, int32>& Pair)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает Pair.Value
```

<a id="sym-138655"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 17 · function

```
UE::MultiUserClient::Replication::SAuthorityRejectedNotification::SLATE_BEGIN_ARGS(SAuthorityRejectedNotification)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-138656"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 20 · prototype

```
UE::MultiUserClient::Replication::SAuthorityRejectedNotification::SLATE_ATTRIBUTE(const FAccumulatedAuthorityErrors *,Errors)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The errors to display
```

<a id="sym-138657"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Refresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 28 · prototype

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::Refresh()
```

[Разбор связанной реализации](symbols-0139.md#sym-138651)

Комментарий исходника

```
Rebuilds the UI from the errors.
```

<a id="sym-138658"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::OnSetCompletionState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 31 · function

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-138659"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AsWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 32 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает AsShared()
```

<a id="sym-138660"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddTimeoutErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddTimeoutErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedAuthorityErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138652)

<a id="sym-138661"></a>

## UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SAuthorityRejectedNotification.h, строка 40 · prototype

```
void UE::MultiUserClient::Replication::SAuthorityRejectedNotification::AddRejectionErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedAuthorityErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138653)

<a id="sym-138662"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.cpp, строка 16 · function

```
void UE::MultiUserClient::Replication::SBaseRejectionNotification::Construct(const FArguments & InArgs)
```

AST · строки 16–40

```
18 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .DesiredSizeOverride(FVector2D(32,32)) ] +SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) [ BuildErrorContent(InArgs) ] ]
39 Вызывает Refresh()
```

<a id="sym-138663"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::SetErrorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.cpp, строка 42 · function

```
void UE::MultiUserClient::Replication::SBaseRejectionNotification::SetErrorContent(const TSharedRef<SWidget> & Widget)
```

Передаёт управление ErrorContent->SetContent с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает ErrorContent->SetContent(Widget)
```

<a id="sym-138664"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::BuildErrorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.cpp, строка 47 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SBaseRejectionNotification::BuildErrorContent(const FArguments & InArgs)
```

AST · строки 47–83

```
49 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InArgs._Message) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .AutoHeight() [ SAssignNew(ErrorContent, SBox) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Close", "Close")) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) .OnClicked(InArgs._OnCloseClicked) ] ]
```

<a id="sym-138665"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 19 · function

```
UE::MultiUserClient::Replication::SBaseRejectionNotification::SLATE_BEGIN_ARGS(SBaseRejectionNotification)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-138666"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 22 · prototype

```
UE::MultiUserClient::Replication::SBaseRejectionNotification::SLATE_ARGUMENT(FText,Message)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The main message displayed at the top
```

<a id="sym-138667"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::Refresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 30 · prototype

```
void UE::MultiUserClient::Replication::SBaseRejectionNotification::Refresh()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138668"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::OnSetCompletionState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 33 · function

```
void UE::MultiUserClient::Replication::SBaseRejectionNotification::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-138669"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::AsWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 34 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SBaseRejectionNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает AsShared()
```

<a id="sym-138670"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::SetErrorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::SBaseRejectionNotification::SetErrorContent(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0139.md#sym-138663)

<a id="sym-138671"></a>

## UE::MultiUserClient::Replication::SBaseRejectionNotification::BuildErrorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SBaseRejectionNotification.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SBaseRejectionNotification::BuildErrorContent(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0139.md#sym-138664)

<a id="sym-138672"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 17 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::Construct(const FArguments & InArgs)
```

AST · строки 17–26

```
19 Записывает в ErrorsAttribute значение InArgs._Errors
21 Вызывает Super::Construct( Super::FArguments() .Message(LOCTEXT("MainMessage", "Errors updating stream")) .OnCloseClicked(InArgs._OnCloseClicked) )
```

<a id="sym-138673"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::Refresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 28 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::Refresh()
```

AST · строки 28–51

```
30 Объявляет — TSharedRef<SVerticalBox> Result = SNew(SVerticalBox);
31 Объявляет — const FAccumulatedStreamErrors& Errors = *ErrorsAttribute.Get();
33 Если (Errors.NumTimeouts > 0)
35   Вызывает AddTimeoutErrorWidget(Result, Errors)
37 Если (!Errors.AuthorityConflicts.IsEmpty())
39   Вызывает AddAuthorityConflictErrorWidget(Result, Errors)
41 Если (!Errors.SemanticErrors.IsEmpty())
43   Вызывает AddSemanticErrorWidget(Result, Errors)
45 Если (Errors.bFailedStreamCreation)
47   Вызывает AddStreamCreationErrorWidget(Result, Errors)
50 Вызывает SetErrorContent(Result)
```

<a id="sym-138674"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddTimeoutErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 53 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddTimeoutErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

AST · строки 53–63

```
55 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("TimeoutsFmt", "{0} {0}|plural(one=Timeout,other=Timeouts)"), Errors.NumTimeouts)) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138675"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 65 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

AST · строки 65–82

```
67 Объявляет — const int32 NumConflicts = Algo::TransformAccumulate(Errors.AuthorityConflicts, [](const TPair<FSoftObjectPath, int32>& Pair){ return Pair.Value; }, 0);
68 Объявляет — const FText Text = FText::Format( LOCTEXT("ConflictsFmt", "{0} {0}|plural(one=Conflict,other=Conflicts) for {1} {1}|plural(one=Object,other=Objects)"), NumConflicts, Errors.AuthorityConflicts.Num() );
74 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(Text) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138676"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget::__anon8af078b70102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 67 · function

```
UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget::__anon8af078b70102(const TPair<FSoftObjectPath, int32>& Pair)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Pair.Value
```

<a id="sym-138677"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 84 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

AST · строки 84–101

```
86 Объявляет — const int32 NumConflicts = Algo::TransformAccumulate(Errors.SemanticErrors, [](const TPair<FSoftObjectPath, int32>& Pair){ return Pair.Value; }, 0);
87 Объявляет — const FText Text = FText::Format( LOCTEXT("SemanticErrorsFmt", "{0} {0}|plural(one=Semantic Error,other=Semantic Errors) for {1} {1}|plural(one=Object,other=Objects)"), NumConflicts, Errors.AuthorityConflicts.Num() );
93 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(Text) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138678"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget::__anon8af078b70202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 86 · function

```
UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget::__anon8af078b70202(const TPair<FSoftObjectPath, int32>& Pair)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает Pair.Value
```

<a id="sym-138679"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddStreamCreationErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.cpp, строка 103 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddStreamCreationErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

AST · строки 103–113

```
105 Операция — Result->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("RejectionsFmt", "Failed to create stream")) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NotificationList.WidgetText")) ]
```

<a id="sym-138680"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 17 · function

```
UE::MultiUserClient::Replication::SStreamRejectedNotification::SLATE_BEGIN_ARGS(SStreamRejectedNotification)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-138681"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 20 · prototype

```
UE::MultiUserClient::Replication::SStreamRejectedNotification::SLATE_ATTRIBUTE(const FAccumulatedStreamErrors *,Errors)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The errors to display
```

<a id="sym-138682"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::Refresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 28 · prototype

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::Refresh()
```

[Разбор связанной реализации](symbols-0139.md#sym-138673)

Комментарий исходника

```
Rebuilds the UI from the errors.
```

<a id="sym-138683"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::OnSetCompletionState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 31 · function

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-138684"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AsWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 32 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SStreamRejectedNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает AsShared()
```

<a id="sym-138685"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddTimeoutErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddTimeoutErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138674)

<a id="sym-138686"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 40 · prototype

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddAuthorityConflictErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138675)

<a id="sym-138687"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 41 · prototype

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddSemanticErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138677)

<a id="sym-138688"></a>

## UE::MultiUserClient::Replication::SStreamRejectedNotification::AddStreamCreationErrorWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SStreamRejectedNotification.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::SStreamRejectedNotification::AddStreamCreationErrorWidget(TSharedRef<SVerticalBox> Result,const FAccumulatedStreamErrors & Errors)
```

[Разбор связанной реализации](symbols-0139.md#sym-138679)

<a id="sym-138689"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::FSubmissionNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 19 · function

```
UE::MultiUserClient::Replication::FSubmissionNotifier::FSubmissionNotifier(FOnlineClientManager & InReplicationClientManager)
```

AST · строки 19–24

```
20 Инициализирует — : ReplicationClientManager(InReplicationClientManager)
22 Вызывает ReplicationClientManager.OnPostRemoteClientAdded().AddRaw(this, &FSubmissionNotifier::OnPostRemoteClientAdded)
23 Вызывает RegisterClient(ReplicationClientManager.GetLocalClient())
```

<a id="sym-138690"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::~FSubmissionNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 26 · function

```
UE::MultiUserClient::Replication::FSubmissionNotifier::~FSubmissionNotifier()
```

AST · строки 26–41

```
28 Вызывает CloseStreamNotification()
29 Вызывает CloseAuthorityNotification()
33 Вызывает ReplicationClientManager.OnPostRemoteClientAdded().RemoveAll(this)
34 Вызывает ReplicationClientManager.OnPreRemoteClientRemoved().RemoveAll(this)
36 Вызывает UnregisterClient(ReplicationClientManager.GetLocalClient())
37 Перебор — for (const TNonNullPtr<FRemoteClient>& RemoteClient : ReplicationClientManager.GetRemoteClients())
39   Вызывает UnregisterClient(*RemoteClient)
```

<a id="sym-138691"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 43 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::Tick(float DeltaTime)
```

AST · строки 43–47

```
45 Вызывает ProcessCompletedStreamChanges()
46 Вызывает ProcessCompletedAuthorityChanges()
```

<a id="sym-138692"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::GetStatId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 49 · function

```
TStatId UE::MultiUserClient::Replication::FSubmissionNotifier::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSubmissionNotifier, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSubmissionNotifier, STATGROUP_Tickables)
```

<a id="sym-138693"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnPostRemoteClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 54 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnPostRemoteClientAdded(FRemoteClient & RemoteReplicationClient)
```

Передаёт управление RegisterClient с аргументами RemoteReplicationClient. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает RegisterClient(RemoteReplicationClient)
```

<a id="sym-138694"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::RegisterClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 59 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::RegisterClient(FOnlineClient & Client)
```

AST · строки 59–63

```
61 Вызывает Client.GetSubmissionWorkflow().OnStreamRequestCompleted_AnyThread().AddRaw(this, &FSubmissionNotifier::OnStreamRequestCompleted_AnyThread)
62 Вызывает Client.GetSubmissionWorkflow().OnAuthorityRequestCompleted_AnyThread().AddRaw(this, &FSubmissionNotifier::OnAuthorityRequestCompleted_AnyThread)
```

<a id="sym-138695"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::UnregisterClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 65 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::UnregisterClient(FOnlineClient & Client)
```

AST · строки 65–69

```
67 Вызывает Client.GetSubmissionWorkflow().OnStreamRequestCompleted_AnyThread().RemoveAll(this)
68 Вызывает Client.GetSubmissionWorkflow().OnAuthorityRequestCompleted_AnyThread().RemoveAll(this)
```

<a id="sym-138696"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnStreamRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 71 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnStreamRequestCompleted_AnyThread(const FSubmitStreamChangesResponse & Response)
```

Передаёт управление StreamRequestQueue.Enqueue с аргументами Response. Сам вызов записан как отдельная инструкция.

AST · строки 71–75

```
74 Вызывает StreamRequestQueue.Enqueue(Response)
```

<a id="sym-138697"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnAuthorityRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 77 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnAuthorityRequestCompleted_AnyThread(const FSubmitAuthorityChangesRequest & Request,const FSubmitAuthorityChangesResponse & Response)
```

Передаёт управление AuthorityRequestQueue.Enqueue с аргументами { Request, Response }. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
80 Вызывает AuthorityRequestQueue.Enqueue({ Request, Response })
```

<a id="sym-138698"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 83 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedStreamChanges()
```

AST · строки 83–92

```
85 Объявляет — FSubmitStreamChangesResponse Response;
86 Цикл с условием — while (StreamRequestQueue.Dequeue(Response))
88   Вызывает AccumulateStreamRejections(Response)
91 Вызывает CreateOrUpdateStreamNotification()
```

<a id="sym-138699"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedAuthorityChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 94 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedAuthorityChanges()
```

AST · строки 94–103

```
96 Объявляет — TPair<FSubmitAuthorityChangesRequest, FSubmitAuthorityChangesResponse> PendingPair;
97 Цикл с условием — while (AuthorityRequestQueue.Dequeue(PendingPair))
99   Вызывает AccumulateAuthorityRejections(PendingPair.Key, PendingPair.Value)
102 Вызывает CreateOrUpdateAuthorityNotification()
```

<a id="sym-138700"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateStreamRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 105 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateStreamRejections(const FSubmitStreamChangesResponse & CompletedOp)
```

AST · строки 105–129

```
107 Выбор ветви — switch(CompletedOp.ErrorCode)
109   Ветка EStreamSubmissionErrorCode::Success
110     Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplicatedObjectId>& Pair : CompletedOp.SubmissionInfo->Response.AuthorityConflicts)
112       Обновляет StreamErrors.AuthorityConflicts.FindOrAdd(Pair.Key.Object, 0) операцией += с 1
114     Перебор — for (const TPair<FConcertObjectInStreamID, EConcertPutObjectErrorCode>& Pair : CompletedOp.SubmissionInfo->Response.ObjectsToPutSemanticErrors)
116       Обновляет StreamErrors.SemanticErrors.FindOrAdd(Pair.Key.Object, 0) операцией += с 1
118     Обновляет StreamErrors.bFailedStreamCreation операцией |= с !CompletedOp.SubmissionInfo->Response.FailedStreamCreation.IsEmpty()
119     Выходит из ближайшего цикла или switch — break;
121   Ветка EStreamSubmissionErrorCode::Timeout
122     Операция — ++StreamErrors.NumTimeouts
123     Выходит из ближайшего цикла или switch — break;
125   Ветка EStreamSubmissionErrorCode::NoChange
125     Выходит из ближайшего цикла или switch — break;
126   Ветка EStreamSubmissionErrorCode::Cancelled
126     Выходит из ближайшего цикла или switch — break;
127   Ветка default
127     Операция — ;
```

<a id="sym-138701"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateAuthorityRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 131 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateAuthorityRejections(const FSubmitAuthorityChangesRequest & RequestOp,const FSubmitAuthorityChangesResponse & ResponseOp)
```

AST · строки 131–151

```
133 Выбор ветви — switch (ResponseOp.ErrorCode)
135   Ветка EAuthoritySubmissionResponseErrorCode::Success
136     Перебор — for (const TPair<FSoftObjectPath, FConcertStreamArray>& Pair : ResponseOp.Response->RejectedObjects)
138       Обновляет AuthorityErrors.Rejected.FindOrAdd(Pair.Key, 0) операцией += с 1
140     Выходит из ближайшего цикла или switch — break;
142   Ветка EAuthoritySubmissionResponseErrorCode::Timeout
143     Операция — ++AuthorityErrors.NumTimeouts
144     Выходит из ближайшего цикла или switch — break;
146   Ветка EAuthoritySubmissionResponseErrorCode::NoChange
146     Выходит из ближайшего цикла или switch — break;
147   Ветка EAuthoritySubmissionResponseErrorCode::CancelledDueToStreamUpdate
147     Выходит из ближайшего цикла или switch — break;
148   Ветка EAuthoritySubmissionResponseErrorCode::Cancelled
148     Выходит из ближайшего цикла или switch — break;
149   Ветка default
149     Операция — ;
```

<a id="sym-138702"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 153 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification()
```

AST · строки 153–174

```
155 Если (!HasStreamRejections())
157   Завершает вызов без значения
160 Если (StreamRejectedNotification)
162   Вызывает StreamRejectedNotification->Refresh()
164 Иначе
166   Записывает в StreamRejectedNotification значение SNew(SStreamRejectedNotification) .Errors_Lambda([this](){ return &StreamErrors; }) .OnCloseClicked_Raw(this, &FSubmissionNotifier::CloseStreamNotification)
169   Объявляет — FNotificationInfo Info(StreamRejectedNotification.ToSharedRef());
170   Записывает в Info.bFireAndForget значение false
171   Записывает в Info.ExpireDuration значение 1.f
172   Записывает в StreamNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-138703"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification::__anon50cfccb70102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 167 · function

```
UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification::__anon50cfccb70102()
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [this]
167 Возвращает &StreamErrors
```

<a id="sym-138704"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 176 · function

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification()
```

AST · строки 176–197

```
178 Если (!HasAuthorityRejections())
180   Завершает вызов без значения
183 Если (AuthorityRejectedNotification)
185   Вызывает AuthorityRejectedNotification->Refresh()
187 Иначе
189   Записывает в AuthorityRejectedNotification значение SNew(SAuthorityRejectedNotification) .Errors_Lambda([this](){ return &AuthorityErrors; }) .OnCloseClicked_Raw(this, &FSubmissionNotifier::CloseAuthorityNotification)
192   Объявляет — FNotificationInfo Info(AuthorityRejectedNotification.ToSharedRef());
193   Записывает в Info.bFireAndForget значение false
194   Записывает в Info.ExpireDuration значение 1.f
195   Записывает в AuthorityNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-138705"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification::__anon50cfccb70202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 190 · function

```
UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification::__anon50cfccb70202()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает &AuthorityErrors
```

<a id="sym-138706"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CloseStreamNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 199 · function

```
FReply UE::MultiUserClient::Replication::FSubmissionNotifier::CloseStreamNotification()
```

AST · строки 199–211

```
201 Если (StreamNotificationItem)
203   Вызывает StreamRejectedNotification.Reset()
204   Вызывает StreamNotificationItem->ExpireAndFadeout()
205   Вызывает StreamNotificationItem.Reset()
207   Записывает в StreamErrors значение {}
210 Возвращает FReply::Handled()
```

<a id="sym-138707"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CloseAuthorityNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.cpp, строка 213 · function

```
FReply UE::MultiUserClient::Replication::FSubmissionNotifier::CloseAuthorityNotification()
```

AST · строки 213–225

```
215 Если (AuthorityNotificationItem)
217   Вызывает AuthorityRejectedNotification.Reset()
218   Вызывает AuthorityNotificationItem->ExpireAndFadeout()
219   Вызывает AuthorityNotificationItem.Reset()
221   Записывает в AuthorityErrors значение {}
224 Возвращает FReply::Handled()
```

<a id="sym-138708"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::FSubmissionNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 35 · prototype

```
UE::MultiUserClient::Replication::FSubmissionNotifier::FSubmissionNotifier(FOnlineClientManager & InReplicationClientManager)
```

[Разбор связанной реализации](symbols-0139.md#sym-138689)

<a id="sym-138709"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::~FSubmissionNotifier

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 36 · prototype

```
UE::MultiUserClient::Replication::FSubmissionNotifier::~FSubmissionNotifier()
```

[Разбор связанной реализации](symbols-0139.md#sym-138690)

<a id="sym-138710"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0139.md#sym-138691)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-138711"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::GetStatId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 40 · prototype

```
TStatId UE::MultiUserClient::Replication::FSubmissionNotifier::GetStatId() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138692)

<a id="sym-138712"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnPostRemoteClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 70 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnPostRemoteClientAdded(FRemoteClient & RemoteReplicationClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138693)

Комментарий исходника

```
Client events
```

<a id="sym-138713"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::RegisterClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 71 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::RegisterClient(FOnlineClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138694)

<a id="sym-138714"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::UnregisterClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 72 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::UnregisterClient(FOnlineClient & Client)
```

[Разбор связанной реализации](symbols-0139.md#sym-138695)

<a id="sym-138715"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnStreamRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 75 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnStreamRequestCompleted_AnyThread(const FSubmitStreamChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138696)

Комментарий исходника

```
Per-client submission events
```

<a id="sym-138716"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::OnAuthorityRequestCompleted_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 76 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::OnAuthorityRequestCompleted_AnyThread(const FSubmitAuthorityChangesRequest & Request,const FSubmitAuthorityChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138697)

<a id="sym-138717"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedStreamChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 79 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedStreamChanges()
```

[Разбор связанной реализации](symbols-0139.md#sym-138698)

Комментарий исходника

```
Process asynchronously received completions
```

<a id="sym-138718"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedAuthorityChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 80 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::ProcessCompletedAuthorityChanges()
```

[Разбор связанной реализации](symbols-0139.md#sym-138699)

<a id="sym-138719"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateStreamRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 83 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateStreamRejections(const FSubmitStreamChangesResponse & CompletedOp)
```

[Разбор связанной реализации](symbols-0139.md#sym-138700)

Комментарий исходника

```
Handle rejections
```

<a id="sym-138720"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateAuthorityRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 84 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::AccumulateAuthorityRejections(const FSubmitAuthorityChangesRequest & RequestOp,const FSubmitAuthorityChangesResponse & ResponseOp)
```

[Разбор связанной реализации](symbols-0139.md#sym-138701)

<a id="sym-138721"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::HasStreamRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 85 · function

```
bool UE::MultiUserClient::Replication::FSubmissionNotifier::HasStreamRejections() const
```

AST · строки 85–85

```
85 Возвращает StreamErrors.NumTimeouts > 0 || !StreamErrors.AuthorityConflicts.IsEmpty() || !StreamErrors.SemanticErrors.IsEmpty() || StreamErrors.bFailedStreamCreation
```

<a id="sym-138722"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::HasAuthorityRejections

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 86 · function

```
bool UE::MultiUserClient::Replication::FSubmissionNotifier::HasAuthorityRejections() const
```

AST · строки 86–86

```
86 Возвращает AuthorityErrors.NumTimeouts > 0 || !AuthorityErrors.Rejected.IsEmpty()
```

<a id="sym-138723"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 89 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateStreamNotification()
```

[Разбор связанной реализации](symbols-0139.md#sym-138702)

Комментарий исходника

```
Updating the notifications
```

<a id="sym-138724"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 90 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionNotifier::CreateOrUpdateAuthorityNotification()
```

[Разбор связанной реализации](symbols-0139.md#sym-138704)

<a id="sym-138725"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CloseStreamNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 93 · prototype

```
FReply UE::MultiUserClient::Replication::FSubmissionNotifier::CloseStreamNotification()
```

[Разбор связанной реализации](symbols-0139.md#sym-138706)

Комментарий исходника

```
Button events
```

<a id="sym-138726"></a>

## UE::MultiUserClient::Replication::FSubmissionNotifier::CloseAuthorityNotification

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Notification/SubmissionNotifier.h, строка 94 · prototype

```
FReply UE::MultiUserClient::Replication::FSubmissionNotifier::CloseAuthorityNotification()
```

[Разбор связанной реализации](symbols-0139.md#sym-138707)

<a id="sym-138727"></a>

## UE::MultiUserClient::Replication::IDeferredSubmitter::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/DeferredSubmitter.h, строка 26 · prototype

```
void UE::MultiUserClient::Replication::IDeferredSubmitter::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-138728"></a>

## UE::MultiUserClient::Replication::IDeferredSubmitter::~IDeferredSubmitter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/DeferredSubmitter.h, строка 28 · prototype

```
UE::MultiUserClient::Replication::IDeferredSubmitter::~IDeferredSubmitter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-138729"></a>

## UE::MultiUserClient::Replication::FSelfUnregisteringDeferredSubmitter::FSelfUnregisteringDeferredSubmitter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/DeferredSubmitter.h, строка 38 · function

```
UE::MultiUserClient::Replication::FSelfUnregisteringDeferredSubmitter::FSelfUnregisteringDeferredSubmitter(FSubmissionQueue & InSubmissionQueue)
```

AST · строки 38–40

```
39 Инициализирует — : SubmissionQueue(InSubmissionQueue)
40 Пустое тело функции.
```

<a id="sym-138730"></a>

## UE::MultiUserClient::Replication::FSelfUnregisteringDeferredSubmitter::~FSelfUnregisteringDeferredSubmitter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/DeferredSubmitter.h, строка 42 · function

```
UE::MultiUserClient::Replication::FSelfUnregisteringDeferredSubmitter::~FSelfUnregisteringDeferredSubmitter()
```

Передаёт управление SubmissionQueue.Dequeue_GameThread с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает SubmissionQueue.Dequeue_GameThread(*this)
```

<a id="sym-138731"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::FSubmissionQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FSubmissionQueue::FSubmissionQueue(ISubmissionWorkflow & InWorkflow)
```

AST · строки 12–16

```
13 Инициализирует — : Workflow(InWorkflow)
15 Вызывает Workflow.OnSubmitOperationCompleted_AnyThread().AddRaw(this, &FSubmissionQueue::OnSubmissionCompleted)
```

<a id="sym-138732"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::~FSubmissionQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::FSubmissionQueue::~FSubmissionQueue()
```

AST · строки 18–21

```
20 Вызывает Workflow.OnSubmitOperationCompleted_AnyThread().RemoveAll(this)
```

<a id="sym-138733"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::SubmitNowOrEnqueue_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 23 · function

```
void UE::MultiUserClient::Replication::FSubmissionQueue::SubmitNowOrEnqueue_GameThread(IDeferredSubmitter & DeferredSubmission)
```

AST · строки 23–38

```
25 Если (!ensure(IsInGameThread()))
27   Завершает вызов без значения
30 Если (Workflow.CanSubmit())
32   Вызывает DeferredSubmission.PerformSubmission_GameThread(Workflow)
34 Иначе
34   Если (!Queue.Contains(&DeferredSubmission))
36     Вызывает Queue.AddTail(&DeferredSubmission)
```

<a id="sym-138734"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::Dequeue_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 40 · function

```
void UE::MultiUserClient::Replication::FSubmissionQueue::Dequeue_GameThread(IDeferredSubmitter & DeferredSubmission)
```

AST · строки 40–52

```
42 Если (!IsInGameThread())
47   Вызывает ensureMsgf(IsEngineExitRequested(), TEXT("Called outside of game thread but not a problem if engine is shutting down. Check your destruction logic."))
48   Завершает вызов без значения
51 Вызывает Queue.RemoveNode(&DeferredSubmission)
```

<a id="sym-138735"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 54 · function

```
void UE::MultiUserClient::Replication::FSubmissionQueue::Tick(float DeltaTime)
```

AST · строки 54–60

```
56 Если (bTaskFinishedOutsideGameThread)
58   Вызывает ProcessNextInQueue()
```

<a id="sym-138736"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::GetStatId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 62 · function

```
TStatId UE::MultiUserClient::Replication::FSubmissionQueue::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSubmissionNotifier, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSubmissionNotifier, STATGROUP_Tickables)
```

<a id="sym-138737"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::OnSubmissionCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 67 · function

```
void UE::MultiUserClient::Replication::FSubmissionQueue::OnSubmissionCompleted()
```

AST · строки 67–77

```
69 Если (IsInGameThread())
71   Вызывает ProcessNextInQueue()
73 Иначе
75   Записывает в bTaskFinishedOutsideGameThread значение true
```

<a id="sym-138738"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::ProcessNextInQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.cpp, строка 79 · function

```
void UE::MultiUserClient::Replication::FSubmissionQueue::ProcessNextInQueue()
```

AST · строки 79–98

```
81 Вызывает check(IsInGameThread())
82 Записывает в bTaskFinishedOutsideGameThread значение false
84 Если (!Queue.GetHead())
86   Завершает вызов без значения
89 Объявляет — IDeferredSubmitter* Submitter = Queue.GetHead()->GetValue();
90 Вызывает Queue.RemoveNode(Queue.GetHead())
91 Вызывает Submitter->PerformSubmission_GameThread(Workflow)
94 Если (Workflow.CanSubmit())
96   Вызывает ProcessNextInQueue()
```

<a id="sym-138739"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::FSubmissionQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FSubmissionQueue::FSubmissionQueue(ISubmissionWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138731)

Комментарий исходника

```
@param InWorkflow Used to dispatch requests. The caller ensures it outlives the constructed instance.
```

<a id="sym-138740"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::~FSubmissionQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 33 · prototype

```
UE::MultiUserClient::Replication::FSubmissionQueue::~FSubmissionQueue()
```

[Разбор связанной реализации](symbols-0139.md#sym-138732)

<a id="sym-138741"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::SubmitNowOrEnqueue_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 44 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionQueue::SubmitNowOrEnqueue_GameThread(IDeferredSubmitter & DeferredSubmission)
```

[Разбор связанной реализации](symbols-0139.md#sym-138733)

Комментарий исходника

```
Enqueues a submission.

For convenience, enqueueing the same object multiple times is ignored.
Suppose you call Enqueue(A), Enqueue(B), Enqueue(A), then the queue will look like this A > B.

@note You are responsible for calling Dequeue_GameThread when your IDeferredSubmission is destroyed.
@see FSelfUnregisteringDeferredSubmission
```

<a id="sym-138742"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::Dequeue_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 47 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionQueue::Dequeue_GameThread(IDeferredSubmitter & DeferredSubmission)
```

[Разбор связанной реализации](symbols-0139.md#sym-138734)

Комментарий исходника

```
Dequeues a latent submission. It does not need to executed anymore.
```

<a id="sym-138743"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 50 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionQueue::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0139.md#sym-138735)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-138744"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::GetStatId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 51 · prototype

```
TStatId UE::MultiUserClient::Replication::FSubmissionQueue::GetStatId() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138736)

<a id="sym-138745"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::OnSubmissionCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 68 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionQueue::OnSubmissionCompleted()
```

[Разбор связанной реализации](symbols-0139.md#sym-138737)

<a id="sym-138746"></a>

## UE::MultiUserClient::Replication::FSubmissionQueue::ProcessNextInQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Queue/SubmissionQueue.h, строка 69 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionQueue::ProcessNextInQueue()
```

[Разбор связанной реализации](symbols-0139.md#sym-138738)

<a id="sym-138747"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::FRemoteSubmissionListener

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 17 · function

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::FRemoteSubmissionListener(TSharedRef<IConcertClientSession> InConcertSession,IClientStreamSynchronizer & InStreamSynchronizer,FSubmissionQueue & InSubmissionQueue)
```

AST · строки 17–28

```
22 Инициализирует — : FSelfUnregisteringDeferredSubmitter(InSubmissionQueue) , ConcertSession(MoveTemp(InConcertSession)) , StreamSynchronizer(InStreamSynchronizer) , SubmissionQueue(InSubmissionQueue)
27 Вызывает ConcertSession->RegisterCustomRequestHandler<FMultiUser_ChangeRemote_Request, FMultiUser_ChangeRemote_Response>(this, &FRemoteSubmissionListener::HandleChangeRemoteRequest)
```

<a id="sym-138748"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::~FRemoteSubmissionListener

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 30 · function

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::~FRemoteSubmissionListener()
```

AST · строки 30–33

```
32 Вызывает ConcertSession->UnregisterCustomRequestHandler<FMultiUser_ChangeRemote_Request>()
```

<a id="sym-138749"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleChangeRemoteRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 35 · function

```
EConcertSessionResponseCode UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleChangeRemoteRequest(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_Request & Request,FMultiUser_ChangeRemote_Response & Response)
```

AST с фрагментами · строки 35–61

```
41 Вызывает UE_LOGF(LogConcert, Log, "Received remote change request from %ls", *ClientUtils::GetClientDisplayName(*ConcertSession, Context.SourceEndpointId))
42 Вызывает LogNetworkMessage(CVarLogRemoteChangeRequestsAndResponses, Request)
43 Операция — ON_SCOPE_EXIT{ LogNetworkMessage(CVarLogRemoteChangeRequestsAndResponses, Response); }
44 Записывает в Response.bTimeout значение false
46 Если (InProgressOperation.IsSet())
48   Записывает в Response.Error значение EMultiUserChangeRemoteRequestError::OtherInProgress
49   Возвращает EConcertSessionResponseCode::Failed
52 Если (!CanProcessRequest(Request))
54   Записывает в Response.Error значение EMultiUserChangeRemoteRequestError::RejectedChange
55   Возвращает EConcertSessionResponseCode::Failed
58 Записывает в InProgressOperation значение { Request, Context.SourceEndpointId }
59 Вызывает SubmissionQueue.SubmitNowOrEnqueue_GameThread(*this)
60 Возвращает EConcertSessionResponseCode::Success
```

<a id="sym-138750"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 63 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

AST · строки 63–113

```
65 Объявляет — using namespace ConcertSyncClient::Replication;
67 Объявляет — const FMultiUser_ChangeRemote_Request& RequestData = InProgressOperation->Request;
68 Если (!CanProcessRequest(RequestData))
70   Вызывает CancelOperation(EMultiUserCancelRemoteChangeReason::PredictedConflict)
71   Завершает вызов без значения
74 Объявляет — const bool bHasStreamOnServer = !StreamSynchronizer.GetServerState().ReplicatedObjects.IsEmpty();
75 Объявляет — const bool bIsAddingStream = !RequestData.StreamChangeRequest.StreamsToAdd.IsEmpty();
76 Объявляет — const bool bHasStreamCreationConflict = (bHasStreamOnServer && bIsAddingStream) || (!bHasStreamOnServer && !bIsAddingStream);
77 Если (bHasStreamCreationConflict)
80   Вызывает CancelOperation(EMultiUserCancelRemoteChangeReason::PredictedConflict)
81   Завершает вызов без значения
84 Объявляет — const TSharedPtr<ISubmissionOperation> Operation = Workflow.SubmitChanges({ FConcertReplication_ChangeStream_Request { RequestData.StreamChangeRequest }, FConcertReplication_ChangeAuthority_Request{ RequestData.AuthorityRequest } } );
87 Если (!ensure(Operation))
89   Вызывает CancelOperation(EMultiUserCancelRemoteChangeReason::FailedToCreate)
90   Завершает вызов без значения
93 Если (!RequestData.StreamChangeRequest.IsEmpty())
95   Вызывает Operation->OnCompleteStreamChangesFuture_AnyThread().Next([this, Token = LifetimeToken.ToWeakPtr()](FSubmitStreamChangesResponse&& Response) { if (const TSharedPtr<FToken> TokenPin = Token.Pin()) { HandleStreamChangeDone(Response); } })
103 Если (!RequestData.AuthorityRequest.IsEmpty())
105   Вызывает Operation->OnCompleteAuthorityChangeFuture_AnyThread().Next([this, Token = LifetimeToken.ToWeakPtr()](FSubmitAuthorityChangesResponse&& Response) { if (const TSharedPtr<FToken> TokenPin = Token.Pin()) { HandleAuthorityChangeDone(Response); } })
```

<a id="sym-138751"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread::__anon6428190e0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 96 · function

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread::__anon6428190e0102(FSubmitStreamChangesResponse&& Response)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — [this, Token = LifetimeToken.ToWeakPtr()]
97 Если (const TSharedPtr<FToken> TokenPin = Token.Pin())
99   Вызывает HandleStreamChangeDone(Response)
```

<a id="sym-138752"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread::__anon6428190e0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 106 · function

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread::__anon6428190e0202(FSubmitAuthorityChangesResponse&& Response)
```

Лямбда AST · строки 106–111

```
105 Захват лямбды — [this, Token = LifetimeToken.ToWeakPtr()]
107 Если (const TSharedPtr<FToken> TokenPin = Token.Pin())
109   Вызывает HandleAuthorityChangeDone(Response)
```

<a id="sym-138753"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleStreamChangeDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 115 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleStreamChangeDone(const FSubmitStreamChangesResponse & Response)
```

AST · строки 115–127

```
117 Объявляет — const bool bProcessed = Response.ErrorCode == EStreamSubmissionErrorCode::Success && ensure(Response.SubmissionInfo.IsSet());
118 Объявляет — FMultiUser_ChangeRemote_StreamUpdatedEvent ProgressEvent { bProcessed };
119 Если (bProcessed)
121   Записывает в ProgressEvent.StreamChangeResponse значение Response.SubmissionInfo->Response
124 Записывает в InProgressOperation->bFinishedStream значение true
125 Вызывает ConcertSession->SendCustomEvent(ProgressEvent, InProgressOperation->RequestingEndpointId, EConcertMessageFlags::ReliableOrdered)
126 Вызывает FinishOperationIfDone()
```

<a id="sym-138754"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleAuthorityChangeDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 129 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleAuthorityChangeDone(const FSubmitAuthorityChangesResponse & Response)
```

AST · строки 129–141

```
131 Объявляет — const bool bProcessed = Response.ErrorCode == EAuthoritySubmissionResponseErrorCode::Success && ensure(Response.Response.IsSet());
132 Объявляет — FMultiUser_ChangeRemote_AuthorityUpdatedEvent ProgressEvent { bProcessed };
133 Если (bProcessed)
135   Записывает в ProgressEvent.AuthorityChangeResponse значение *Response.Response
138 Записывает в InProgressOperation->bFinishedAuthority значение true
139 Вызывает ConcertSession->SendCustomEvent(ProgressEvent, InProgressOperation->RequestingEndpointId, EConcertMessageFlags::ReliableOrdered)
140 Вызывает FinishOperationIfDone()
```

<a id="sym-138755"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::FinishOperationIfDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 143 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::FinishOperationIfDone()
```

AST · строки 143–151

```
145 Объявляет — const bool bIsStreamDone = InProgressOperation->bFinishedStream || InProgressOperation->Request.StreamChangeRequest.IsEmpty();
146 Объявляет — const bool bIsAuthorityDone = InProgressOperation->bFinishedAuthority || InProgressOperation->Request.AuthorityRequest.IsEmpty();
147 Если (bIsStreamDone && bIsAuthorityDone)
149   Вызывает CleanUpOperation()
```

<a id="sym-138756"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CanProcessRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 153 · function

```
bool UE::MultiUserClient::Replication::FRemoteSubmissionListener::CanProcessRequest(const FMultiUser_ChangeRemote_Request & Request)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–157

```
156 Возвращает true
```

<a id="sym-138757"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CancelOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 159 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::CancelOperation(EMultiUserCancelRemoteChangeReason Reason)
```

AST · строки 159–163

```
161 Вызывает ConcertSession->SendCustomEvent(FMultiUser_ChangeRemote_Cancelled{ Reason }, InProgressOperation->RequestingEndpointId, EConcertMessageFlags::ReliableOrdered)
162 Вызывает CleanUpOperation()
```

<a id="sym-138758"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CleanUpOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.cpp, строка 165 · function

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::CleanUpOperation()
```

Передаёт управление InProgressOperation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает InProgressOperation.Reset()
```

<a id="sym-138759"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::FRemoteSubmissionListener

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 43 · prototype

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::FRemoteSubmissionListener(TSharedRef<IConcertClientSession> InConcertSession,IClientStreamSynchronizer & InStreamSynchronizer,FSubmissionQueue & InSubmissionQueue)
```

[Разбор связанной реализации](symbols-0139.md#sym-138747)

<a id="sym-138760"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::~FRemoteSubmissionListener

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 44 · prototype

```
UE::MultiUserClient::Replication::FRemoteSubmissionListener::~FRemoteSubmissionListener()
```

[Разбор связанной реализации](symbols-0139.md#sym-138748)

<a id="sym-138761"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleChangeRemoteRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 71 · prototype

```
EConcertSessionResponseCode UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleChangeRemoteRequest(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_Request & Request,FMultiUser_ChangeRemote_Response & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138749)

Комментарий исходника

```
Handles remote change event.
```

<a id="sym-138762"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::SubmitNowOrWaitUntilReady

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 74 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::SubmitNowOrWaitUntilReady(int32 NumTriesSoFar=0)
```

Комментарий исходника

```
Checks whether the local submit operation is ready. If not, we subscribe to it finishing and try again.
```

<a id="sym-138763"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 77 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::PerformSubmission_GameThread(ISubmissionWorkflow & Workflow)
```

[Разбор связанной реализации](symbols-0139.md#sym-138750)

Комментарий исходника

```
~ Begin IDeferredSubmission Interface
```

<a id="sym-138764"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::SubmitRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 81 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::SubmitRequest()
```

Комментарий исходника

```
The submission workflow is ready for submission. Do the submission.
```

<a id="sym-138765"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleStreamChangeDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 83 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleStreamChangeDone(const FSubmitStreamChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138753)

<a id="sym-138766"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleAuthorityChangeDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 84 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::HandleAuthorityChangeDone(const FSubmitAuthorityChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138754)

<a id="sym-138767"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::FinishOperationIfDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 85 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::FinishOperationIfDone()
```

[Разбор связанной реализации](symbols-0139.md#sym-138755)

<a id="sym-138768"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CanProcessRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 88 · prototype

```
bool UE::MultiUserClient::Replication::FRemoteSubmissionListener::CanProcessRequest(const FMultiUser_ChangeRemote_Request & Request)
```

[Разбор связанной реализации](symbols-0139.md#sym-138756)

Комментарий исходника

```
@return Whether this remote request should be processed. Returns false if there are any authority conflicts.
```

<a id="sym-138769"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CancelOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 91 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::CancelOperation(EMultiUserCancelRemoteChangeReason Reason)
```

[Разбор связанной реализации](symbols-0139.md#sym-138757)

Комментарий исходника

```
Sends a cancel event to the requester and cleans up the operation.
```

<a id="sym-138770"></a>

## UE::MultiUserClient::Replication::FRemoteSubmissionListener::CleanUpOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/RemoteSubmissionListener.h, строка 93 · prototype

```
void UE::MultiUserClient::Replication::FRemoteSubmissionListener::CleanUpOperation()
```

[Разбор связанной реализации](symbols-0139.md#sym-138758)

Комментарий исходника

```
Resets InProgressOperation and does any other clean-up.
```

<a id="sym-138771"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FSubmissionWorkflow_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FSubmissionWorkflow_RemoteClient(TSharedRef<IConcertClientSession> InConcertSession,const FGuid & InRemoteClientEndpointId)
```

AST · строки 14–25

```
18 Инициализирует — : RemoteClientEndpointId(InRemoteClientEndpointId) , ConcertSession(MoveTemp(InConcertSession))
23 Вызывает ConcertSession->RegisterCustomEventHandler<FMultiUser_ChangeRemote_StreamUpdatedEvent>(this, &FSubmissionWorkflow_RemoteClient::OnStreamRemoteChangeEvent)
24 Вызывает ConcertSession->RegisterCustomEventHandler<FMultiUser_ChangeRemote_AuthorityUpdatedEvent>(this, &FSubmissionWorkflow_RemoteClient::OnAuthorityRemoteChangeEvent)
```

<a id="sym-138772"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::~FSubmissionWorkflow_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::~FSubmissionWorkflow_RemoteClient()
```

AST · строки 27–32

```
29 Вызывает ConcertSession->UnregisterCustomEventHandler<FMultiUser_ChangeRemote_StreamUpdatedEvent>(this)
30 Вызывает ConcertSession->UnregisterCustomEventHandler<FMultiUser_ChangeRemote_AuthorityUpdatedEvent>(this)
```

<a id="sym-138773"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 34 · function

```
TSharedPtr<ISubmissionOperation> UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges(FSubmissionParams Params)
```

AST · строки 34–63

```
36 Если (Params.IsEmpty() || !CanSubmit())
38   Возвращает nullptr
41 Объявляет — const bool bIsModifyingStream = !Params.IsStreamChangeEmpty();
42 Объявляет — const TSharedRef<FSingleClientSubmissionOperation> OperationResult = MakeShared<FSingleClientSubmissionOperation>(bIsModifyingStream);
45 Вызывает EarlyCompletePromisesForUnchangedData(Params, OperationResult)
46 Объявляет — const FMultiUser_ChangeRemote_Request Request { Params.StreamRequest ? *Params.StreamRequest : FConcertReplication_ChangeStream_Request{}, Params.AuthorityRequest ? *Params.AuthorityRequest : FConcertReplication_ChangeAuthority_Request{}, };
51 Записывает в InProgressOperation значение { MoveTemp(Params), OperationResult }
53 Вызывает ConcertSession->SendCustomRequest<FMultiUser_ChangeRemote_Request, FMultiUser_ChangeRemote_Response>(Request, RemoteClientEndpointId) .Next([this, WeakToken = LifetimeToken.ToWeakPtr()](FMultiUser_ChangeRemote_Response&& Response) { if (WeakToken.Pin()) { ProcessSubmissionResponse(Response); } })
62 Возвращает OperationResult
```

<a id="sym-138774"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges::__anon1ae1e8c10102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 55 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges::__anon1ae1e8c10102(FMultiUser_ChangeRemote_Response&& Response)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [this, WeakToken = LifetimeToken.ToWeakPtr()]
56 Если (WeakToken.Pin())
58   Вызывает ProcessSubmissionResponse(Response)
```

<a id="sym-138775"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetUploadability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 65 · function

```
EChangeUploadability UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetUploadability() const
```

AST · строки 65–74

```
67 Если (InProgressOperation.IsSet())
69   Возвращает EChangeUploadability::InProgress
73 Возвращает EChangeUploadability::Ready
```

<a id="sym-138776"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::ProcessSubmissionResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 76 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::ProcessSubmissionResponse(const FMultiUser_ChangeRemote_Response & Response)
```

AST · строки 76–88

```
78 Если (Response.bTimeout)
80   Вызывает TimeoutAndClean()
82 Иначе
82   Если (Response.Error != EMultiUserChangeRemoteRequestError::Accepted)
84     Вызывает HandleFailureResponse(Response.Error)
87 Вызывает UE_LOGF(LogConcert, Log, "Remote client %ls accepted change request", *GetRemoteClientName())
```

<a id="sym-138777"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAndClean

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 90 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAndClean()
```

AST · строки 90–97

```
92 Вызывает UE_LOGF(LogConcert, Warning, "Change request to client %ls timed out", *GetRemoteClientName())
94 Вызывает TimeoutStreamChangeIfUnset()
95 Вызывает TimeoutAuthorityChangeIfUnset()
96 Вызывает CleanUpSubmissionProcess()
```

<a id="sym-138778"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutStreamChangeIfUnset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 99 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutStreamChangeIfUnset()
```

AST · строки 99–107

```
101 Если (!InProgressOperation->Parameters.IsStreamChangeEmpty())
103   Объявляет — const FSubmitStreamChangesResponse StreamResponse { EStreamSubmissionErrorCode::Timeout };
104   Вызывает GetOperation().EmplaceStreamPromise(StreamResponse)
105   Вызывает StreamRequestCompletedDelegate.Broadcast(StreamResponse)
```

<a id="sym-138779"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAuthorityChangeIfUnset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 109 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAuthorityChangeIfUnset()
```

AST · строки 109–119

```
111 Если (!InProgressOperation->ExposedOperation->HasSetAuthorityResponsePromise())
114   Объявляет — const FSubmitAuthorityChangesRequest AuthorityRequest { EAuthoritySubmissionRequestErrorCode::Success, InProgressOperation->Parameters.AuthorityRequest };
115   Объявляет — const FSubmitAuthorityChangesResponse AuthorityResponse { EAuthoritySubmissionResponseErrorCode::Timeout };
116   Вызывает GetOperation().EmplaceAuthorityResponsePromise(AuthorityResponse)
117   Вызывает AuthorityRequestCompletedDelegate.Broadcast(AuthorityRequest, AuthorityResponse)
```

<a id="sym-138780"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::HandleFailureResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 121 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::HandleFailureResponse(EMultiUserChangeRemoteRequestError ErrorFlags)
```

AST · строки 121–141

```
123 Вызывает UE_LOGF(LogConcert, Warning, "Change request to client %ls failed (error flags: %d)", *GetRemoteClientName(), static_cast<int32>(ErrorFlags))
125 Выбор ветви — switch (ErrorFlags)
127   Ветка EMultiUserChangeRemoteRequestError::PredictedConflict
129   Ветка EMultiUserChangeRemoteRequestError::OtherInProgress
131   Ветка EMultiUserChangeRemoteRequestError::RejectedChange
132     Вызывает TimeoutStreamChangeIfUnset()
133     Вызывает TimeoutAuthorityChangeIfUnset()
134     Вызывает CleanUpSubmissionProcess()
135     Выходит из ближайшего цикла или switch — break;
137   Ветка EMultiUserChangeRemoteRequestError::Accepted
138   Ветка default
139     Вызывает checkNoEntry()
```

<a id="sym-138781"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::CleanUpSubmissionProcess

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 143 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::CleanUpSubmissionProcess()
```

AST · строки 143–153

```
145 Если (InProgressOperation)
147   Объявляет — const TSharedPtr<FSingleClientSubmissionOperation> ExposedOperation = InProgressOperation->ExposedOperation;
148   Вызывает InProgressOperation.Reset()
150   Вызывает ExposedOperation->EmplaceCompleteOperationPromise(ESubmissionOperationCompletedCode::Processed)
151   Вызывает OnSubmitOperationCompletedDelegate.Broadcast()
```

<a id="sym-138782"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::EarlyCompletePromisesForUnchangedData

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 155 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::EarlyCompletePromisesForUnchangedData(const FSubmissionParams & Params,const TSharedRef<FSingleClientSubmissionOperation> & OperationResult) const
```

AST · строки 155–179

```
158 Если (Params.IsStreamChangeEmpty())
160   Объявляет — const FSubmitStreamChangesResponse StreamResponse { EStreamSubmissionErrorCode::NoChange };
161   Вызывает OperationResult->EmplaceStreamPromise(StreamResponse)
162   Вызывает StreamRequestCompletedDelegate.Broadcast(StreamResponse)
166 Если (Params.IsAuthorityChangeEmpty())
168   Объявляет — FSubmitAuthorityChangesRequest RequestEvent { EAuthoritySubmissionRequestErrorCode::NoChange, Params.AuthorityRequest };
169   Объявляет — FSubmitAuthorityChangesResponse ResponseEvent { EAuthoritySubmissionResponseErrorCode::NoChange };
170   Вызывает OperationResult->EmplaceAuthorityRequestPromise(RequestEvent)
171   Вызывает OperationResult->EmplaceAuthorityResponsePromise(ResponseEvent)
172   Вызывает AuthorityRequestCompletedDelegate.Broadcast(RequestEvent, ResponseEvent)
174 Иначе
177   Вызывает OperationResult->EmplaceAuthorityRequestPromise({ EAuthoritySubmissionRequestErrorCode::Success, Params.AuthorityRequest })
```

<a id="sym-138783"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnStreamRemoteChangeEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 181 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnStreamRemoteChangeEvent(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_StreamUpdatedEvent & EventData)
```

AST · строки 181–207

```
184 Если (!InProgressOperation.IsSet() ||Context.SourceEndpointId != RemoteClientEndpointId)
186   Завершает вызов без значения
189 Объявляет — FSingleClientSubmissionOperation& Operation = GetOperation();
190 Если (EventData.bProcessedSuccessfully)
192   Объявляет — const FCompletedChangeSubmission StreamChangeSubmission { *InProgressOperation->Parameters.StreamRequest, { EventData.StreamChangeResponse } };
193   Объявляет — const FSubmitStreamChangesResponse StreamResponse { EStreamSubmissionErrorCode::Success, StreamChangeSubmission };
194   Вызывает Operation.EmplaceStreamPromise(StreamResponse)
195   Вызывает StreamRequestCompletedDelegate.Broadcast(StreamResponse)
197 Иначе
199   Объявляет — const FSubmitStreamChangesResponse StreamResponse{ EStreamSubmissionErrorCode::Timeout };
200   Вызывает Operation.EmplaceStreamPromise(StreamResponse)
201   Вызывает StreamRequestCompletedDelegate.Broadcast(StreamResponse)
205 Вызывает UE_CLOGF(!EventData.bProcessedSuccessfully, LogConcert, Error, "Remote stream change to client %ls failed", *GetRemoteClientName())
206 Вызывает FinishSubmissionIfDone()
```

<a id="sym-138784"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnAuthorityRemoteChangeEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 209 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnAuthorityRemoteChangeEvent(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_AuthorityUpdatedEvent & EventData)
```

AST · строки 209–234

```
212 Если (!InProgressOperation.IsSet() || Context.SourceEndpointId != RemoteClientEndpointId)
214   Завершает вызов без значения
217 Объявляет — FSingleClientSubmissionOperation& Operation = GetOperation();
218 Объявляет — const FSubmitAuthorityChangesRequest AuthorityRequest { EAuthoritySubmissionRequestErrorCode::Success, InProgressOperation->Parameters.AuthorityRequest };
219 Если (EventData.bProcessedSuccessfully)
221   Объявляет — const FConcertReplication_ChangeAuthority_Response ReceivedResponse { EventData.AuthorityChangeResponse };
222   Объявляет — const FSubmitAuthorityChangesResponse AuthorityResponse { EAuthoritySubmissionResponseErrorCode::Success, ReceivedResponse };
223   Вызывает Operation.EmplaceAuthorityResponsePromise(AuthorityResponse)
224   Вызывает AuthorityRequestCompletedDelegate.Broadcast(AuthorityRequest, AuthorityResponse)
226 Иначе
228   Объявляет — const FSubmitAuthorityChangesResponse AuthorityResponse { EAuthoritySubmissionResponseErrorCode::Timeout };
229   Вызывает Operation.EmplaceAuthorityResponsePromise(AuthorityResponse)
230   Вызывает AuthorityRequestCompletedDelegate.Broadcast(AuthorityRequest, AuthorityResponse)
233 Вызывает FinishSubmissionIfDone()
```

<a id="sym-138785"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FinishSubmissionIfDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 236 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FinishSubmissionIfDone()
```

AST · строки 236–245

```
238 Объявляет — FSingleClientSubmissionOperation& Operation = GetOperation();
239 Объявляет — const bool bIsStreamChangeDone = Operation.HasSetStreamPromise() || InProgressOperation->Parameters.StreamRequest->IsEmpty();
240 Объявляет — const bool bIsAuthorityChangeDone = Operation.HasSetAuthorityResponsePromise() || InProgressOperation->Parameters.AuthorityRequest->IsEmpty();
241 Если (bIsStreamChangeDone && bIsAuthorityChangeDone)
243   Вызывает CleanUpSubmissionProcess()
```

<a id="sym-138786"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetRemoteClientName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.cpp, строка 247 · function

```
FString UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetRemoteClientName() const
```

Возвращает результат ClientUtils::GetClientDisplayName с аргументами *ConcertSession, RemoteClientEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает ClientUtils::GetClientDisplayName(*ConcertSession, RemoteClientEndpointId)
```

<a id="sym-138787"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FSubmissionWorkflow_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FSubmissionWorkflow_RemoteClient(TSharedRef<IConcertClientSession> InConcertSession,const FGuid & InRemoteClientEndpointId)
```

[Разбор связанной реализации](symbols-0139.md#sym-138771)

<a id="sym-138788"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 36 · prototype

```
TSharedPtr<ISubmissionOperation> UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::SubmitChanges(FSubmissionParams Params)
```

[Разбор связанной реализации](symbols-0139.md#sym-138773)

Комментарий исходника

```
~ Begin ISubmissionWorkflow Interface
```

<a id="sym-138789"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetUploadability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 37 · prototype

```
EChangeUploadability UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetUploadability() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138775)

<a id="sym-138790"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::ProcessSubmissionResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 62 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::ProcessSubmissionResponse(const FMultiUser_ChangeRemote_Response & Response)
```

[Разбор связанной реализации](symbols-0139.md#sym-138776)

Комментарий исходника

```
Handles a response from a remote client.
```

<a id="sym-138791"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAndClean

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 65 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAndClean()
```

[Разбор связанной реализации](symbols-0139.md#sym-138777)

Комментарий исходника

```
Handles timeout of submission response.
```

<a id="sym-138792"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutStreamChangeIfUnset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 66 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutStreamChangeIfUnset()
```

[Разбор связанной реализации](symbols-0139.md#sym-138778)

<a id="sym-138793"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAuthorityChangeIfUnset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 67 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::TimeoutAuthorityChangeIfUnset()
```

[Разбор связанной реализации](symbols-0139.md#sym-138779)

<a id="sym-138794"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::HandleFailureResponse

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 70 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::HandleFailureResponse(EMultiUserChangeRemoteRequestError ErrorFlags)
```

[Разбор связанной реализации](symbols-0139.md#sym-138780)

Комментарий исходника

```
Handles a response from the client that indicates failure.
```

<a id="sym-138795"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::CleanUpSubmissionProcess

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 72 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::CleanUpSubmissionProcess()
```

[Разбор связанной реализации](symbols-0139.md#sym-138781)

Комментарий исходника

```
Cleans up side effects from last submission process
```

<a id="sym-138796"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 74 · function

```
FSingleClientSubmissionOperation & UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetOperation()
```

Границы Ctags · строки 74–74

```
74 Возвращает *InProgressOperation->ExposedOperation
```

<a id="sym-138797"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::EarlyCompletePromisesForUnchangedData

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 77 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::EarlyCompletePromisesForUnchangedData(const FSubmissionParams & Params,const TSharedRef<FSingleClientSubmissionOperation> & OperationResult) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138782)

Комментарий исходника

```
Checks which data is not being changed by Params and completes the corresponding promises on OperationResult.
```

<a id="sym-138798"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnStreamRemoteChangeEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 80 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnStreamRemoteChangeEvent(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_StreamUpdatedEvent & EventData)
```

[Разбор связанной реализации](symbols-0139.md#sym-138783)

Комментарий исходника

```
Called by remote client to update us about progress.
```

<a id="sym-138799"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnAuthorityRemoteChangeEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 81 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::OnAuthorityRemoteChangeEvent(const FConcertSessionContext & Context,const FMultiUser_ChangeRemote_AuthorityUpdatedEvent & EventData)
```

[Разбор связанной реализации](symbols-0139.md#sym-138784)

<a id="sym-138800"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FinishSubmissionIfDone

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 82 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::FinishSubmissionIfDone()
```

[Разбор связанной реализации](symbols-0139.md#sym-138785)

<a id="sym-138801"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetRemoteClientName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/Remote/SubmissionWorkflow_RemoteClient.h, строка 84 · prototype

```
FString UE::MultiUserClient::Replication::FSubmissionWorkflow_RemoteClient::GetRemoteClientName() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138786)

<a id="sym-138802"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::FSingleClientSubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 19 · function

```
UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::FSingleClientSubmissionOperation(bool bInModifiesStreams)
```

AST · строки 19–21

```
20 Инициализирует — : bModifiesStreams(bInModifiesStreams)
21 Пустое тело функции.
```

<a id="sym-138803"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::~FSingleClientSubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 23 · function

```
UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::~FSingleClientSubmissionOperation()
```

AST · строки 23–41

```
25 Если (!bStreamPromiseWasSet)
27   Вызывает StreamChangesPromise.EmplaceValue(FSubmitStreamChangesResponse{ EStreamSubmissionErrorCode::Cancelled })
29 Если (!bAuthorityRequestPromiseWasSet)
31   Вызывает AuthorityChangeRequestPromise.EmplaceValue(FSubmitAuthorityChangesRequest{ EAuthoritySubmissionRequestErrorCode::Cancelled })
33 Если (!bAuthorityResponsePromiseWasSet)
35   Вызывает AuthorityChangeResponsePromise.EmplaceValue(FSubmitAuthorityChangesResponse{ EAuthoritySubmissionResponseErrorCode::Cancelled })
37 Если (!bCompleteOperationPromiseWasSet)
39   Вызывает CompleteOperationPromise.EmplaceValue(ESubmissionOperationCompletedCode::Cancelled)
```

<a id="sym-138804"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceStreamPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 43 · function

```
void UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceStreamPromise(FSubmitStreamChangesResponse Result)
```

AST · строки 43–49

```
45 Записывает в bStreamPromiseWasSet значение true
46 Вызывает StreamChangesPromise.EmplaceValue(MoveTemp(Result))
48 Вызывает UE_LOGF(LogConcert, Log, "Submission operation: Completed stream request stage.")
```

<a id="sym-138805"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceAuthorityRequestPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 50 · function

```
void UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceAuthorityRequestPromise(FSubmitAuthorityChangesRequest Result)
```

AST · строки 50–56

```
52 Записывает в bAuthorityRequestPromiseWasSet значение true
53 Вызывает AuthorityChangeRequestPromise.EmplaceValue(MoveTemp(Result))
55 Вызывает UE_LOGF(LogConcert, Log, "Submission operation: Complete authority request stage.")
```

<a id="sym-138806"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceAuthorityResponsePromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 57 · function

```
void UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceAuthorityResponsePromise(FSubmitAuthorityChangesResponse Result)
```

AST · строки 57–63

```
59 Записывает в bAuthorityResponsePromiseWasSet значение true
60 Вызывает AuthorityChangeResponsePromise.EmplaceValue(MoveTemp(Result))
62 Вызывает UE_LOGF(LogConcert, Log, "Submission operation: Completed authority response stage.")
```

<a id="sym-138807"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceCompleteOperationPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 64 · function

```
void UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::EmplaceCompleteOperationPromise(ESubmissionOperationCompletedCode Result)
```

AST · строки 64–84

```
67 Если (!ensureMsgf(bStreamPromiseWasSet, TEXT("All other stages should be explicitly completed before calling EmplaceCompleteOperationPromise. Check implementation logic.")))
69   Вызывает EmplaceStreamPromise(FSubmitStreamChangesResponse{ EStreamSubmissionErrorCode::Cancelled })
71 Если (!ensureMsgf(bAuthorityRequestPromiseWasSet, TEXT("All other stages should be explicitly completed before calling EmplaceCompleteOperationPromise. Check implementation logic.")))
73   Вызывает EmplaceAuthorityRequestPromise(FSubmitAuthorityChangesRequest{ EAuthoritySubmissionRequestErrorCode::Cancelled })
75 Если (!ensureMsgf(bAuthorityResponsePromiseWasSet, TEXT("All other stages should be explicitly completed before calling EmplaceCompleteOperationPromise. Check implementation logic.")))
77   Вызывает EmplaceAuthorityResponsePromise(FSubmitAuthorityChangesResponse{ EAuthoritySubmissionResponseErrorCode::Cancelled })
80 Записывает в bCompleteOperationPromiseWasSet значение true
81 Вызывает CompleteOperationPromise.EmplaceValue(Result)
83 Вызывает UE_LOGF(LogConcert, Log, "Submission operation: Completed operation.")
```

<a id="sym-138808"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetStreamPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 86 · function

```
bool UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetStreamPromise() const
```

AST · строки 86–86

```
86 Возвращает bStreamPromiseWasSet
```

<a id="sym-138809"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetAuthorityRequestPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 87 · function

```
bool UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetAuthorityRequestPromise() const
```

AST · строки 87–87

```
87 Возвращает bAuthorityRequestPromiseWasSet
```

<a id="sym-138810"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetAuthorityResponsePromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 88 · function

```
bool UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetAuthorityResponsePromise() const
```

AST · строки 88–88

```
88 Возвращает bAuthorityResponsePromiseWasSet
```

<a id="sym-138811"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetCompleteOperationPromise

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 89 · function

```
bool UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::HasSetCompleteOperationPromise() const
```

AST · строки 89–89

```
89 Возвращает bCompleteOperationPromiseWasSet
```

<a id="sym-138812"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::IsModifyingStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 92 · function

```
bool UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::IsModifyingStreams() const
```

AST · строки 92–92

```
92 Возвращает bModifiesStreams
```

<a id="sym-138813"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompleteStreamChangesFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 93 · function

```
TFuture<FSubmitStreamChangesResponse> UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompleteStreamChangesFuture_AnyThread()
```

Возвращает результат StreamChangesPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает StreamChangesPromise.GetFuture()
```

<a id="sym-138814"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnRequestAuthorityChangeFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 94 · function

```
TFuture<FSubmitAuthorityChangesRequest> UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnRequestAuthorityChangeFuture_AnyThread()
```

Возвращает результат AuthorityChangeRequestPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает AuthorityChangeRequestPromise.GetFuture()
```

<a id="sym-138815"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompleteAuthorityChangeFuture_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 95 · function

```
TFuture<FSubmitAuthorityChangesResponse> UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompleteAuthorityChangeFuture_AnyThread()
```

Возвращает результат AuthorityChangeResponsePromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AuthorityChangeResponsePromise.GetFuture()
```

<a id="sym-138816"></a>

## UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompletedOperation_AnyThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SingleClientSubmissionOperation.h, строка 96 · function

```
TFuture<ESubmissionOperationCompletedCode> UE::MultiUserClient::Replication::FSingleClientSubmissionOperation::OnCompletedOperation_AnyThread()
```

Возвращает результат CompleteOperationPromise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает CompleteOperationPromise.GetFuture()
```

<a id="sym-138817"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::FSubmissionWorkflow_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 12 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::FSubmissionWorkflow_LocalClient(TSharedRef<IConcertSyncClient> InClient)
```

AST · строки 12–14

```
13 Инициализирует — : Client(MoveTemp(InClient))
14 Пустое тело функции.
```

<a id="sym-138818"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::GetUploadability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 16 · function

```
EChangeUploadability UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::GetUploadability() const
```

AST · строки 16–20

```
18 Объявляет — const bool bOperationInProgress = InProgressOperation.IsSet();
19 Возвращает bOperationInProgress ? EChangeUploadability::InProgress : EChangeUploadability::Ready
```

<a id="sym-138819"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 22 · function

```
TSharedPtr<ISubmissionOperation> UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges(FSubmissionParams Params)
```

AST · строки 22–67

```
24 Объявляет — using namespace ConcertSyncClient::Replication;
26 Объявляет — IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager();
27 Если (Params.IsEmpty() || !CanSubmit() || !ensure(ReplicationManager))
29   Возвращает nullptr
32 Объявляет — const TOptional<FConcertReplication_ChangeStream_Request>& OptionalStreamRequest = Params.StreamRequest;
33 Объявляет — TOptional<FConcertReplication_ChangeAuthority_Request>& OptionalAuthorityRequest = Params.AuthorityRequest;
35 Объявляет — const bool bIsStreamChangeEmpty = Params.IsStreamChangeEmpty();
36 Объявляет — const bool bModifyStreams = !bIsStreamChangeEmpty;
37 Объявляет — const TSharedRef<FSingleClientSubmissionOperation> Operation = MakeShared<FSingleClientSubmissionOperation>(bModifyStreams);
38 Записывает в InProgressOperation значение { Operation }
40 Если (bIsStreamChangeEmpty)
42   Объявляет — const FSubmitStreamChangesResponse CompletedChange { EStreamSubmissionErrorCode::NoChange };
43   Вызывает Operation->EmplaceStreamPromise(CompletedChange)
44   Вызывает StreamRequestCompletedDelegate.Broadcast(CompletedChange)
46   Вызывает HandlePendingAuthorityChangeRequest(MoveTemp(*OptionalAuthorityRequest))
48 Иначе
50   Вызывает ReplicationManager->ChangeStream(*OptionalStreamRequest) .Next([this, DestructionDetection = LifetimeToken->AsWeak(), OptionalStreamRequest, AuthorityRequest = MoveTemp(OptionalAuthorityRequest)](FConcertReplication_ChangeStream_Response&& Response) mutable { const FSubmitStreamChangesResponse SubmissionResult { EStreamSubmissionErrorCode::Success, { FCompletedChangeSubmission{*OptionalStreamRequest, Response } } }; // The request might execute after we're destroyed, e.g. by leaving session while request is on the way. // In that case, the Concert session triggers the OnSessionConnectionChanged which destroys us. Only after that, all the requests are timed out. if (DestructionDetection.IsValid()) { OnStreamChangeCompleted(*OptionalStreamRequest, Response, MoveTemp(AuthorityRequest)); } return SubmissionResult; })
66 Возвращает Operation
```

<a id="sym-138820"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges::__anonb3954ec50102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 52 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges::__anonb3954ec50102(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 52–62

```
51 Захват лямбды — [this, DestructionDetection = LifetimeToken->AsWeak(), OptionalStreamRequest, AuthorityRequest = MoveTemp(OptionalAuthorityRequest)]
53 Объявляет — const FSubmitStreamChangesResponse SubmissionResult { EStreamSubmissionErrorCode::Success, { FCompletedChangeSubmission{*OptionalStreamRequest, Response } } };
56 Если (DestructionDetection.IsValid())
58   Вызывает OnStreamChangeCompleted(*OptionalStreamRequest, Response, MoveTemp(AuthorityRequest))
61 Возвращает SubmissionResult
```

<a id="sym-138821"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::OnStreamChangeCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 69 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::OnStreamChangeCompleted(const FConcertReplication_ChangeStream_Request & StreamChangeRequest,const FConcertReplication_ChangeStream_Response & ChangeStreamResponse,TOptional<FConcertReplication_ChangeAuthority_Request> AuthorityChangeRequest)
```

AST · строки 69–93

```
75 Объявляет — const TSharedRef<FSingleClientSubmissionOperation> Operation = InProgressOperation->Operation;
77 Объявляет — const EStreamSubmissionErrorCode ErrorCode = ChangeStreamResponse.ErrorCode == EReplicationResponseErrorCode::Handled ? EStreamSubmissionErrorCode::Success : EStreamSubmissionErrorCode::Timeout;
80 Объявляет — const FSubmitStreamChangesResponse CompletedChange{ ErrorCode, { FCompletedChangeSubmission{ StreamChangeRequest, ChangeStreamResponse }} };
81 Вызывает Operation->EmplaceStreamPromise(CompletedChange)
82 Вызывает StreamRequestCompletedDelegate.Broadcast(CompletedChange)
84 Если (ChangeStreamResponse.IsSuccess())
86   Вызывает HandlePendingAuthorityChangeRequest(MoveTemp(AuthorityChangeRequest))
88 Иначе
90   Вызывает SkipAuthorityStage(EAuthoritySubmissionRequestErrorCode::CancelledDueToStreamUpdate, EAuthoritySubmissionResponseErrorCode::CancelledDueToStreamUpdate)
91   Вызывает CleanUpSubmissionOperation()
```

<a id="sym-138822"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 95 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest(TOptional<FConcertReplication_ChangeAuthority_Request> AuthorityChangeRequest)
```

AST · строки 95–132

```
97 Объявляет — using namespace ConcertSyncClient::Replication;
98 Объявляет — IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager();
99 Если (!ensure(ReplicationManager))
101   Вызывает SkipAuthorityStage(EAuthoritySubmissionRequestErrorCode::Cancelled, EAuthoritySubmissionResponseErrorCode::Cancelled)
102   Вызывает CleanUpSubmissionOperation()
103   Завершает вызов без значения
106 Объявляет — const TSharedRef<FSingleClientSubmissionOperation> Operation = InProgressOperation->Operation;
107 Объявляет — const bool bHasNoChanges = !AuthorityChangeRequest || AuthorityChangeRequest->IsEmpty();
108 Если (bHasNoChanges)
110   Вызывает SkipAuthorityStage(EAuthoritySubmissionRequestErrorCode::NoChange, EAuthoritySubmissionResponseErrorCode::NoChange)
111   Вызывает CleanUpSubmissionOperation()
112   Завершает вызов без значения
115 Объявляет — FSubmitAuthorityChangesRequest Request{ EAuthoritySubmissionRequestErrorCode::Success, AuthorityChangeRequest };
116 Вызывает Operation->EmplaceAuthorityRequestPromise(Request)
117 Вызывает ReplicationManager->RequestAuthorityChange(MoveTemp(*AuthorityChangeRequest)) .Next([this, Request = MoveTemp(Request), DestructionDetection = LifetimeToken->AsWeak()](FConcertReplication_ChangeAuthority_Response&& Response) { if (DestructionDetection.IsValid()) { const EAuthoritySubmissionResponseErrorCode ErrorCode = Response.ErrorCode == EReplicationResponseErrorCode::Handled ? EAuthoritySubmissionResponseErrorCode::Success : EAuthoritySubmissionResponseErrorCode::Timeout; const FSubmitAuthorityChangesResponse Result { ErrorCode, MoveTemp(Response) }; InProgressOperation->Operation->EmplaceAuthorityResponsePromise(Result); AuthorityRequestCompletedDelegate.Broadcast(Request, Result); CleanUpSubmissionOperation(); } })
```

<a id="sym-138823"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest::__anonb3954ec50202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 119 · function

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest::__anonb3954ec50202(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 119–131

```
118 Захват лямбды — [this, Request = MoveTemp(Request), DestructionDetection = LifetimeToken->AsWeak()]
120 Если (DestructionDetection.IsValid())
122   Объявляет — const EAuthoritySubmissionResponseErrorCode ErrorCode = Response.ErrorCode == EReplicationResponseErrorCode::Handled ? EAuthoritySubmissionResponseErrorCode::Success : EAuthoritySubmissionResponseErrorCode::Timeout;
125   Объявляет — const FSubmitAuthorityChangesResponse Result { ErrorCode, MoveTemp(Response) };
127   Вызывает InProgressOperation->Operation->EmplaceAuthorityResponsePromise(Result)
128   Вызывает AuthorityRequestCompletedDelegate.Broadcast(Request, Result)
129   Вызывает CleanUpSubmissionOperation()
```

<a id="sym-138824"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SkipAuthorityStage

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 134 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SkipAuthorityStage(EAuthoritySubmissionRequestErrorCode RequestCode,EAuthoritySubmissionResponseErrorCode ResponseCode)
```

AST · строки 134–143

```
136 Объявляет — const TSharedRef<FSingleClientSubmissionOperation>& Operation = InProgressOperation->Operation;
137 Объявляет — const FSubmitAuthorityChangesRequest Request{ RequestCode };
138 Объявляет — const FSubmitAuthorityChangesResponse Response{ ResponseCode };
140 Вызывает Operation->EmplaceAuthorityRequestPromise(Request)
141 Вызывает Operation->EmplaceAuthorityResponsePromise(Response)
142 Вызывает AuthorityRequestCompletedDelegate.Broadcast(Request, Response)
```

<a id="sym-138825"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::CleanUpSubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.cpp, строка 145 · function

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::CleanUpSubmissionOperation()
```

AST · строки 145–152

```
147 Объявляет — const TSharedRef<FSingleClientSubmissionOperation> Operation = InProgressOperation->Operation;
148 Вызывает InProgressOperation.Reset()
150 Вызывает Operation->EmplaceCompleteOperationPromise(ESubmissionOperationCompletedCode::Processed)
151 Вызывает OnSubmitOperationCompletedDelegate.Broadcast()
```

<a id="sym-138826"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::FSubmissionWorkflow_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 28 · prototype

```
UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::FSubmissionWorkflow_LocalClient(TSharedRef<IConcertSyncClient> InClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138817)

<a id="sym-138827"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 31 · prototype

```
TSharedPtr<ISubmissionOperation> UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SubmitChanges(FSubmissionParams Params)
```

[Разбор связанной реализации](symbols-0139.md#sym-138819)

Комментарий исходника

```
~ Begin ISubmissionWorkflow Interface
```

<a id="sym-138828"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::GetUploadability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 32 · prototype

```
EChangeUploadability UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::GetUploadability() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138818)

<a id="sym-138829"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::OnStreamChangeCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 54 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::OnStreamChangeCompleted(const FConcertReplication_ChangeStream_Request & StreamChangeRequest,const FConcertReplication_ChangeStream_Response & ChangeStreamResponse,TOptional<FConcertReplication_ChangeAuthority_Request> AuthorityChangeRequest)
```

[Разбор связанной реализации](symbols-0139.md#sym-138821)

Комментарий исходника

```
Advances the request by requesting authority.
```

<a id="sym-138830"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 59 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::HandlePendingAuthorityChangeRequest(TOptional<FConcertReplication_ChangeAuthority_Request> AuthorityChangeRequest)
```

[Разбор связанной реализации](symbols-0139.md#sym-138822)

<a id="sym-138831"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SkipAuthorityStage

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 61 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::SkipAuthorityStage(EAuthoritySubmissionRequestErrorCode RequestCode,EAuthoritySubmissionResponseErrorCode ResponseCode)
```

[Разбор связанной реализации](symbols-0139.md#sym-138824)

<a id="sym-138832"></a>

## UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::CleanUpSubmissionOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Submission/SubmissionWorkflow_LocalClient.h, строка 62 · prototype

```
void UE::MultiUserClient::Replication::FSubmissionWorkflow_LocalClient::CleanUpSubmissionOperation()
```

[Разбор связанной реализации](symbols-0139.md#sym-138825)

<a id="sym-138833"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::FMultiUserSandboxEntryPoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.cpp, строка 13 · function

```
UE::MultiUserClient::FMultiUserSandboxEntryPoint::FMultiUserSandboxEntryPoint(const TSharedRef<IConcertSyncClient> & InMultiUserClient)
```

AST · строки 13–15

```
14 Инициализирует — : MultiUserClient(InMultiUserClient)
15 Пустое тело функции.
```

<a id="sym-138834"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::SummonProviderUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.cpp, строка 17 · function

```
void UE::MultiUserClient::FMultiUserSandboxEntryPoint::SummonProviderUI()
```

Передаёт управление OnSummonProviderUIDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает OnSummonProviderUIDelegate.Broadcast()
```

<a id="sym-138835"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::GetEntryPointLabel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.cpp, строка 22 · function

```
FText UE::MultiUserClient::FMultiUserSandboxEntryPoint::GetEntryPointLabel() const
```

Возвращает результат LOCTEXT с аргументами "EntryPoint.Label", "Multi User". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("EntryPoint.Label", "Multi User")
```

<a id="sym-138836"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::OwnsSandbox

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.cpp, строка 27 · function

```
bool UE::MultiUserClient::FMultiUserSandboxEntryPoint::OwnsSandbox(const FileSandboxCore::ISandboxInstance & InSandbox) const
```

AST · строки 27–30

```
29 Возвращает MultiUserClient->GetConcertClient()->GetCurrentSession().IsValid()
```

<a id="sym-138837"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::FMultiUserSandboxEntryPoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.h, строка 17 · prototype

```
UE::MultiUserClient::FMultiUserSandboxEntryPoint::FMultiUserSandboxEntryPoint(const TSharedRef<IConcertSyncClient> & InMultiUserClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138833)

<a id="sym-138838"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::SummonProviderUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.h, строка 20 · prototype

```
void UE::MultiUserClient::FMultiUserSandboxEntryPoint::SummonProviderUI()
```

[Разбор связанной реализации](symbols-0139.md#sym-138834)

Комментарий исходника

```
~ Begin ISandboxEntryPoint Interface
```

<a id="sym-138839"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::GetEntryPointLabel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.h, строка 21 · prototype

```
FText UE::MultiUserClient::FMultiUserSandboxEntryPoint::GetEntryPointLabel() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138835)

<a id="sym-138840"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::OwnsSandbox

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.h, строка 22 · prototype

```
bool UE::MultiUserClient::FMultiUserSandboxEntryPoint::OwnsSandbox(const FileSandboxCore::ISandboxInstance & InSandbox) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138836)

<a id="sym-138841"></a>

## UE::MultiUserClient::FMultiUserSandboxEntryPoint::OnSummonProviderUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxEntryPoint.h, строка 26 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::FMultiUserSandboxEntryPoint::OnSummonProviderUI()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnSummonProviderUIDelegate
```

<a id="sym-138842"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::FMultiUserSandboxIntegration

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.cpp, строка 11 · function

```
UE::MultiUserClient::FMultiUserSandboxIntegration::FMultiUserSandboxIntegration(const TSharedRef<IConcertSyncClient> & InMultiUserClient)
```

AST · строки 11–18

```
12 Инициализирует — : EntryPoint(MakeShared<FMultiUserSandboxEntryPoint>(InMultiUserClient)) , ExternalSandboxViewModel(FileSandboxUI::MakeExternalSandboxActiveViewModel(EntryPoint))
15 Объявляет — using namespace UE::FileSandboxUI;
16 Объявляет — ISandboxEntryPointRegistry& EntryPointsRegistry = IFileSandboxUIModule::Get().GetEntryPointRegistry();
17 Вызывает EntryPointsRegistry.RegisterEntryPoint(EntryPoint)
```

<a id="sym-138843"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::~FMultiUserSandboxIntegration

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.cpp, строка 20 · function

```
UE::MultiUserClient::FMultiUserSandboxIntegration::~FMultiUserSandboxIntegration()
```

AST · строки 20–28

```
22 Объявляет — using namespace UE::FileSandboxUI;
23 Если (IFileSandboxUIModule::IsAvailable())
25   Объявляет — ISandboxEntryPointRegistry& EntryPointsRegistry = IFileSandboxUIModule::Get().GetEntryPointRegistry();
26   Вызывает EntryPointsRegistry.UnregisterEntryPoint(EntryPoint)
```

<a id="sym-138844"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::FMultiUserSandboxIntegration

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.h, строка 18 · prototype

```
UE::MultiUserClient::FMultiUserSandboxIntegration::FMultiUserSandboxIntegration(const TSharedRef<IConcertSyncClient> & InMultiUserClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138842)

<a id="sym-138845"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::~FMultiUserSandboxIntegration

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.h, строка 19 · prototype

```
UE::MultiUserClient::FMultiUserSandboxIntegration::~FMultiUserSandboxIntegration()
```

[Разбор связанной реализации](symbols-0139.md#sym-138843)

<a id="sym-138846"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::GetEntryPoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.h, строка 21 · function

```
const TSharedRef<FMultiUserSandboxEntryPoint> & UE::MultiUserClient::FMultiUserSandboxIntegration::GetEntryPoint() const
```

Границы Ctags · строки 21–21

```
21 Возвращает EntryPoint
```

<a id="sym-138847"></a>

## UE::MultiUserClient::FMultiUserSandboxIntegration::GetExternalSandboxViewModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Sandbox/MultiUserSandboxIntegration.h, строка 22 · function

```
const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & UE::MultiUserClient::FMultiUserSandboxIntegration::GetExternalSandboxViewModel() const
```

Границы Ctags · строки 22–22

```
22 Возвращает ExternalSandboxViewModel
```

<a id="sym-138848"></a>

## FMultiUserActorFrequencyStackEntry::Matches

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.cpp, строка 8 · function

```
bool FMultiUserActorFrequencyStackEntry::Matches(UObject & Object) const
```

AST · строки 8–30

```
10 Объявляет — const FSoftClassPath ObjectClass = Object.GetClass();
11 Объявляет — const bool bMatchesAnyClass = Algo::AnyOf(MatchingClasses, [&ObjectClass](const FSoftClassPath& Class){ return ObjectClass == Class; });
12 Если (bMatchesAnyClass || Object.IsA<AActor>())
14   Возвращает bMatchesAnyClass
17 Объявляет — AActor* ObjectOwner = Object.GetTypedOuter<AActor>();
18 Если (!ObjectOwner)
20   Возвращает false
23 Объявляет — bool bFoundObject = false;
24 Вызывает SubobjectMatchingRules.MatchSubobjectsRecursivelyBreakable(*ObjectOwner, [&Object, &bFoundObject](UObject& MatchedObject) { bFoundObject |= &MatchedObject == &Object; return bFoundObject ? EBreakBehavior::Break : EBreakBehavior::Continue; })
29 Возвращает bFoundObject
```

<a id="sym-138849"></a>

## FMultiUserActorFrequencyStackEntry::Matches::__anonc37b95330102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.cpp, строка 11 · function

```
FMultiUserActorFrequencyStackEntry::Matches::__anonc37b95330102(const FSoftClassPath& Class)
```

Лямбда AST · строки 11–11

```
11 Захват лямбды — [&ObjectClass]
11 Возвращает ObjectClass == Class
```

<a id="sym-138850"></a>

## FMultiUserActorFrequencyStackEntry::Matches::__anonc37b95330202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.cpp, строка 25 · function

```
FMultiUserActorFrequencyStackEntry::Matches::__anonc37b95330202(UObject& MatchedObject)
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [&Object, &bFoundObject]
26 Обновляет bFoundObject операцией |= с &MatchedObject == &Object
27 Возвращает bFoundObject ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138851"></a>

## FMultiUserFrequencyDefaultRules::FindOverrideSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.cpp, строка 32 · function

```
TOptional<FConcertObjectReplicationSettings> FMultiUserFrequencyDefaultRules::FindOverrideSettings(UObject & Object) const
```

AST · строки 32–42

```
34 Перебор — for (const FMultiUserActorFrequencyStackEntry& Entry : FrequencyRuleStack)
36   Если (Entry.Matches(Object))
38     Возвращает Entry.ReplicationSettings
41 Возвращает {}
```

<a id="sym-138852"></a>

## FMultiUserActorFrequencyStackEntry::Matches

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.h, строка 49 · prototype

```
bool FMultiUserActorFrequencyStackEntry::Matches(UObject & Object) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138848)

Комментарий исходника

```
@return Whether Object matches the these rules.
```

<a id="sym-138853"></a>

## FMultiUserFrequencyDefaultRules::FindOverrideSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/FrequencyDefaultRules.h, строка 89 · prototype

```
TOptional<FConcertObjectReplicationSettings> FMultiUserFrequencyDefaultRules::FindOverrideSettings(UObject & Object) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138851)

Комментарий исходника

```
Goes through FrequencyRuleStack and returns the FConcertObjectReplicationSettings of the entry that was matched.

If none was matched, the object should not have any frequency override and should default to the stream's
FConcertBaseStreamInfo::FrequencySettings::Defaults, which should be set to DefaultObjectFrequencySettings.
```

<a id="sym-138854"></a>

## UMultiUserReplicationSettings::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/MultiUserReplicationSettings.h, строка 19 · function

```
UMultiUserReplicationSettings * UMultiUserReplicationSettings::Get()
```

AST · строки 19–19

```
19 Возвращает GetMutableDefault<UMultiUserReplicationSettings>()
```

<a id="sym-138855"></a>

## UMultiUserReplicationSettings::DetermineObjectFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Settings/MultiUserReplicationSettings.h, строка 36 · function

```
TOptional<FConcertObjectReplicationSettings> UMultiUserReplicationSettings::DetermineObjectFrequencySettings(UObject & Object) const
```

Возвращает результат FrequencyRules.FindOverrideSettings с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FrequencyRules.FindOverrideSettings(Object)
```

<a id="sym-138856"></a>

## SActiveSessionDetailsRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 48 · function

```
SActiveSessionDetailsRow::SLATE_BEGIN_ARGS(SActiveSessionDetailsRow)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-138857"></a>

## SActiveSessionDetailsRow::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 49 · function

```
SActiveSessionDetailsRow::SLATE_END_ARGS()
```

Границы Ctags · строки 49–68

```
61 Записывает в SyncClient значение MoveTemp(InSyncClient)
62 Записывает в ClientSession значение MoveTemp(InClientSession)
63 Записывает в SessionClientInfo значение MoveTemp(InClientInfo)
64 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertSessionClientInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
67 Вызывает SetToolTipText(MakeAttributeSP(this, &SActiveSessionDetailsRow::GetRowToolTip))
```

<a id="sym-138858"></a>

## SActiveSessionDetailsRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 70 · function

```
TSharedRef<SWidget> SActiveSessionDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 70–153

```
72 Если (ColumnName == ActiveSessionDetailsUI::DisplayNameColumnName)
74   Объявляет — const TSharedPtr<IConcertSyncClient> SyncClientPin = SyncClient.Pin();
75   Объявляет — const TSharedPtr<FConcertSessionClientInfo> SessionClientInfoPin = SessionClientInfo.Pin();
76   Если (!SyncClientPin)
78     Возвращает SNew(STextBlock).Text(LOCTEXT("Unavailable", "Unavailable"))
81   Объявляет — const bool bIsLocalClient = SyncClientPin->GetConcertClient()->GetCurrentSession()->GetSessionClientEndpointId() == SessionClientInfoPin->ClientEndpointId;
82   Объявляет — const FText ParenthesesContent = bIsLocalClient ? UE::ConcertSharedSlate::ParenthesesClientNameContent::LocalClient : FText::GetEmpty();
83   Возвращает SNew(UE::ConcertSharedSlate::SClientName) .ClientInfo(UE::ConcertClientSharedSlate::MakeClientInfoAttribute(SyncClientPin->GetConcertClient(), SessionClientInfoPin->ClientEndpointId)) .ParenthesisContent(ParenthesesContent)
87 Иначе
87   Если (ColumnName == ActiveSessionDetailsUI::PresenceColumnName)
90     Объявляет — TArray<FConcertActionDefinition> ActionDefs;
91     Объявляет — TSharedRef<SHorizontalBox> PresenceCell = SNew(SHorizontalBox);
93     Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
94     Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = SyncClient.Pin();
95     Если (ClientInfoPin.IsValid() && SyncClientPin.IsValid())
97       Вызывает SyncClientPin->GetSessionClientActions(*ClientInfoPin, ActionDefs)
98       Вызывает ConcertClientFrontendUtils::AppendButtons(PresenceCell, ActionDefs)
100     Возвращает PresenceCell
102   Иначе
104     Вызывает check(ColumnName == ActiveSessionDetailsUI::LevelColumnName)
106     Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
107     Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPin = ClientSession.Pin();
108     Объявляет — TSharedPtr<SWidget> LevelWidget;
111     Если (ClientInfoPin.IsValid() && ClientSessionPin.IsValid() && ClientInfoPin->ClientEndpointId != ClientSessionPin->GetSessionClientEndpointId())
113       Записывает в LevelWidget значение SNew(SOverlay) +SOverlay::Slot() [ SNew(SHyperlink) .Visibility_Lambda([this]() { return GetOtherLevelVisibility(); }) .Text(this, &SActiveSessionDetailsRow::GetLevel) .ToolTipText(this, &SActiveSessionDetailsRow::GetOtherLevelTooltip) .OnNavigate(this, &SActiveSessionDetailsRow::OnOtherLevelClicked) ] +SOverlay::Slot() [ SNew(STextBlock) .Visibility_Lambda([this]() { return GetOtherLevelVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(LOCTEXT("LevelNotAvailableInGame", "N/A (-game)")) // The only known reason for the level to be unknown and invisible is b/c the user is in -game. .ToolTipText(LOCTEXT("LevelNotAvailableInGame_Tooltip", "The presence/level information is not emitted by clients running Editor in -game mode.")) ]
130     Иначе
132       Записывает в LevelWidget значение SNew(STextBlock) .Text(this, &SActiveSessionDetailsRow::GetLevel) .ToolTipText(FText(LOCTEXT("YourLevel", "The level opened in your editor.")))
138     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 4.0f, 2.0f, 6.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("LevelEditor.Tabs.Levels")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 4.0f)) [ LevelWidget.ToSharedRef() ]
```

<a id="sym-138859"></a>

## SActiveSessionDetailsRow::GenerateWidgetForColumn::__anon1c427ead0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 117 · function

```
SActiveSessionDetailsRow::GenerateWidgetForColumn::__anon1c427ead0102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает GetOtherLevelVisibility()
```

<a id="sym-138860"></a>

## SActiveSessionDetailsRow::GenerateWidgetForColumn::__anon1c427ead0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 125 · function

```
SActiveSessionDetailsRow::GenerateWidgetForColumn::__anon1c427ead0202()
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Возвращает GetOtherLevelVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-138861"></a>

## SActiveSessionDetailsRow::GetRowToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 155 · function

```
FText SActiveSessionDetailsRow::GetRowToolTip() const
```

AST · строки 155–161

```
159 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
160 Возвращает ClientInfoPin.IsValid() ? ClientInfoPin->ToDisplayString() : FText()
```

<a id="sym-138862"></a>

## SActiveSessionDetailsRow::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 163 · function

```
FText SActiveSessionDetailsRow::GetDisplayName() const
```

AST · строки 163–182

```
165 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
166 Если (ClientInfoPin.IsValid())
171   Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPin = ClientSession.Pin();
172   Если (ClientSessionPin.IsValid() && ClientInfoPin->ClientEndpointId == ClientSessionPin->GetSessionClientEndpointId())
174     Возвращает FText::Format(LOCTEXT("ClientDisplayNameIsYouFmt", "{0} (You)"), FText::FromString(ClientSessionPin->GetLocalClientInfo().DisplayName))
178   Возвращает FText::FromString(ClientInfoPin->ClientInfo.DisplayName)
181 Возвращает FText()
```

<a id="sym-138863"></a>

## SActiveSessionDetailsRow::GetOtherLevelVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 184 · function

```
EVisibility SActiveSessionDetailsRow::GetOtherLevelVisibility() const
```

AST · строки 184–202

```
186 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
187 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = SyncClient.Pin();
189 Если (ClientInfoPin && SyncClientPin)
191   Объявляет — EEditorPlayMode EditorPlayMode = EEditorPlayMode::None;
192   Если (IConcertClientPresenceManager* PresenceManager = SyncClientPin->GetPresenceManager())
194     Если (!PresenceManager->GetPresenceWorldPath(ClientInfoPin->ClientEndpointId, EditorPlayMode).IsEmpty())
196       Возвращает EVisibility::Visible
201 Возвращает EVisibility::Hidden
```

<a id="sym-138864"></a>

## SActiveSessionDetailsRow::GetOtherLevelTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 204 · function

```
FText SActiveSessionDetailsRow::GetOtherLevelTooltip() const
```

AST · строки 204–212

```
206 Если (TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin())
208   Возвращает FText::Format(LOCTEXT("OtherUserLevel_Tooltip", "The level opened in {0} editor. Click to open this level."), FText::FromString(ClientInfoPin->ClientInfo.DisplayName))
211 Возвращает FText::GetEmpty()
```

<a id="sym-138865"></a>

## SActiveSessionDetailsRow::GetLevel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 214 · function

```
FText SActiveSessionDetailsRow::GetLevel() const
```

AST · строки 214–246

```
216 Объявляет — FString WorldPath;
218 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
219 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = SyncClient.Pin();
221 Если (ClientInfoPin && SyncClientPin)
225   Объявляет — EEditorPlayMode EditorPlayMode = EEditorPlayMode::None;
226   Если (IConcertClientPresenceManager* PresenceManager = SyncClientPin->GetPresenceManager())
228     Записывает в WorldPath значение PresenceManager->GetPresenceWorldPath(ClientInfoPin->ClientEndpointId, EditorPlayMode)
233   Записывает в WorldPath значение FPackageName::ObjectPathToPackageName(WorldPath)
235   Если (EditorPlayMode == EEditorPlayMode::PIE)
237     Обновляет WorldPath операцией += с TEXT(" (PIE)")
239   Иначе
239     Если (EditorPlayMode == EEditorPlayMode::SIE)
241       Обновляет WorldPath операцией += с TEXT(" (SIE)")
245 Возвращает FText::FromString(WorldPath)
```

<a id="sym-138866"></a>

## SActiveSessionDetailsRow::OnOtherLevelClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 248 · function

```
void SActiveSessionDetailsRow::OnOtherLevelClicked()
```

AST · строки 248–286

```
250 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
251 Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPin = ClientSession.Pin();
252 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClientPin = SyncClient.Pin();
255 Если (ClientInfoPin && ClientSessionPin && ConcertSyncClientPin && ConcertSyncClientPin->GetPresenceManager() && ClientInfoPin->ClientEndpointId != ClientSessionPin->GetSessionClientEndpointId())
258   Объявляет — IConcertClientPresenceManager* PresenceManager = ConcertSyncClientPin->GetPresenceManager();
259   Объявляет — EEditorPlayMode EditorPlayMode;
260   Объявляет — FString RowWorldPath = PresenceManager->GetPresenceWorldPath(ClientInfoPin->ClientEndpointId, EditorPlayMode);
261   Объявляет — FString ThisClientSessionWorldPath = PresenceManager->GetPresenceWorldPath(ClientSessionPin->GetSessionClientEndpointId(), EditorPlayMode);
264   Если (ThisClientSessionWorldPath != RowWorldPath)
267     Объявляет — bool bPromptUserToSave = true;
268     Объявляет — bool bSaveMapPackages = true;
269     Объявляет — bool bSaveContentPackages = false;
270     Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages) == false)
272       Завершает вызов без значения
276     Объявляет — FString WorlPathname;
277     Объявляет — const bool bLoadAsTemplate = false;
278     Объявляет — const bool bShowProgress = true;
279     Вызывает FPackageName::TryConvertLongPackageNameToFilename(RowWorldPath, WorlPathname)
280     Вызывает FEditorFileUtils::LoadMap(WorlPathname, bLoadAsTemplate, bShowProgress)
283     Вызывает PresenceManager->InitiateJumpToPresence(ClientInfoPin->ClientEndpointId)
```

<a id="sym-138867"></a>

## SActiveSessionDetailsRow::GetAvatarFont

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 288 · function

```
FSlateFontInfo SActiveSessionDetailsRow::GetAvatarFont() const
```

AST · строки 288–308

```
291 Объявляет — FSlateFontInfo ClientIconFontInfo = FAppStyle::Get().GetFontStyle(ConcertClientFrontendUtils::ButtonIconSyle);
292 Записывает в ClientIconFontInfo.Size значение 8
293 Записывает в ClientIconFontInfo.OutlineSettings.OutlineSize значение 1
295 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
296 Если (ClientInfoPin.IsValid())
298   Объявляет — FLinearColor ClientOutlineColor = ClientInfoPin->ClientInfo.AvatarColor * 0.6f;
299   Записывает в ClientOutlineColor.A значение ClientInfoPin->ClientInfo.AvatarColor.A
300   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение ClientOutlineColor
302 Иначе
304   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение FLinearColor(0.75, 0.75, 0.75)
307 Возвращает ClientIconFontInfo
```

<a id="sym-138868"></a>

## SActiveSessionDetailsRow::GetAvatarColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 310 · function

```
FSlateColor SActiveSessionDetailsRow::GetAvatarColor() const
```

AST · строки 310–319

```
312 Объявляет — TSharedPtr<FConcertSessionClientInfo> ClientInfoPin = SessionClientInfo.Pin();
313 Если (ClientInfoPin.IsValid())
315   Возвращает ClientInfoPin->ClientInfo.AvatarColor
318 Возвращает FSlateColor(FLinearColor(0.75, 0.75, 0.75))
```

<a id="sym-138869"></a>

## SActiveSessionOverviewTab::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 327 · function

```
void SActiveSessionOverviewTab::Construct(const FArguments & InArgs,TSharedPtr<IConcertSyncClient> InConcertSyncClient)
```

AST · строки 327–443

```
329 Записывает в WeakConcertSyncClient значение InConcertSyncClient
330 Записывает в SessionHistoryController значение MakeShared<FClientSessionHistoryController>(InConcertSyncClient.ToSharedRef())
332 Если (InConcertSyncClient.IsValid())
334   Объявляет — IConcertClientRef ConcertClient = InConcertSyncClient->GetConcertClient();
335   Вызывает ConcertClient->OnSessionStartup().AddSP(this, &SActiveSessionOverviewTab::HandleSessionStartup)
336   Вызывает ConcertClient->OnSessionShutdown().AddSP(this, &SActiveSessionOverviewTab::HandleSessionShutdown)
338   Если (TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession())
340     Записывает в WeakSessionPtr значение ClientSession
341     Записывает в ClientInfo значение MakeShared<FConcertSessionClientInfo>(FConcertSessionClientInfo{ClientSession->GetSessionClientEndpointId(), ClientSession->GetLocalClientInfo()})
342     Вызывает ClientSession->OnSessionClientChanged().AddSP(this, &SActiveSessionOverviewTab::HandleSessionClientChanged)
343     Вызывает InConcertSyncClient->GetTransactionBridge()->OnConflictResolutionForPendingSend().AddSP(this, &SActiveSessionOverviewTab::OnSendConflict)
346   Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = InConcertSyncClient->GetWorkspace();
347   Вызывает Workspace->OnActivityAddedOrUpdated().AddSP(this, &SActiveSessionOverviewTab::ActivityUpdated)
348   Вызывает Workspace->AddWorkspaceCanProcessPackagesDelegate( TEXT("SActiveSession"), FCanProcessPendingPackages::CreateSP(this, &SActiveSessionOverviewTab::CanProcessPendingPackages))
352 Операция — ChildSlot [ SNew(SVerticalBox) // Clients + History +SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SSplitter) .Orientation(Orient_Vertical) // Clients. +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SActiveSessionOverviewTab::GetClientAreaSizeRule)) .Value(0.3) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(ClientArea, SExpandableArea) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*ClientArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(this, &SActiveSessionOverviewTab::OnClientAreaExpansionChanged) .Padding(0.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("SessionConnectedClients", "Clients")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SAssignNew(ClientsListView, SListView<TSharedPtr<FConcertSessionClientInfo>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&Clients) .OnGenerateRow(this, &SActiveSessionOverviewTab::HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(ActiveSessionDetailsUI::DisplayNameColumnName) .DefaultLabel(LOCTEXT("UserDisplayName", "Display Name")) +SHeaderRow::Column(ActiveSessionDetailsUI::PresenceColumnName) .DefaultLabel(LOCTEXT("UserPresence", "Presence")) +SHeaderRow::Column(ActiveSessionDetailsUI::LevelColumnName) .DefaultLabel(LOCTEXT("UserLevel", "Level")) ) ] ] ] // History (activity feed). +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SActiveSessionOverviewTab::GetHistoryAreaSizeRule)) .Value(0.7) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(HistoryArea, SExpandableArea) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*HistoryArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(this, &SActiveSessionOverviewTab::OnHistoryAreaExpansionChanged) .Padding(0.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("SessionHistory", "History")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SessionHistoryController->GetSessionHistory() ] ] ] ] ]
440 Вызывает RegisterActiveTimer(1.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SActiveSessionOverviewTab::HandleLocalClientInfoChangePollingTimer))
442 Вызывает UpdateSessionClientListView()
```

<a id="sym-138870"></a>

## SActiveSessionOverviewTab::Construct::__anon1c427ead0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 374 · function

```
SActiveSessionOverviewTab::Construct::__anon1c427ead0302()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*ClientArea)
```

<a id="sym-138871"></a>

## SActiveSessionOverviewTab::Construct::__anon1c427ead0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 417 · function

```
SActiveSessionOverviewTab::Construct::__anon1c427ead0402()
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [this]
417 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*HistoryArea)
```

<a id="sym-138872"></a>

## SActiveSessionOverviewTab::HandleGenerateRow

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 445 · function

```
TSharedRef<ITableRow> SActiveSessionOverviewTab::HandleGenerateRow(TSharedPtr<FConcertSessionClientInfo> InClientInfo,const TSharedRef<STableViewBase> & OwnerTable) const
```

Возвращает результат SNew с аргументами SActiveSessionDetailsRow, WeakConcertSyncClient, WeakSessionPtr, InClientInfo, OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–449

```
448 Возвращает SNew(SActiveSessionDetailsRow, WeakConcertSyncClient, WeakSessionPtr, InClientInfo, OwnerTable)
```

<a id="sym-138873"></a>

## SActiveSessionOverviewTab::HandleSessionStartup

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 451 · function

```
void SActiveSessionOverviewTab::HandleSessionStartup(TSharedRef<IConcertClientSession> InClientSession)
```

AST · строки 451–468

```
453 Записывает в WeakSessionPtr значение InClientSession
454 Вызывает InClientSession->OnSessionClientChanged().AddSP(this, &SActiveSessionOverviewTab::HandleSessionClientChanged)
455 Если (TSharedPtr<IConcertSyncClient> SyncClient = WeakConcertSyncClient.Pin())
457   Вызывает SyncClient->GetTransactionBridge()->OnConflictResolutionForPendingSend().AddSP(this, &SActiveSessionOverviewTab::OnSendConflict)
460 Записывает в ClientInfo значение MakeShared<FConcertSessionClientInfo>(FConcertSessionClientInfo{InClientSession->GetSessionClientEndpointId(), InClientSession->GetLocalClientInfo()})
462 Вызывает UpdateSessionClientListView()
464 Если (SessionHistoryController.IsValid())
466   Вызывает SessionHistoryController->ReloadActivities()
```

<a id="sym-138874"></a>

## SActiveSessionOverviewTab::HandleSessionShutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 470 · function

```
void SActiveSessionOverviewTab::HandleSessionShutdown(TSharedRef<IConcertClientSession> InClientSession)
```

AST · строки 470–492

```
472 Если (InClientSession == WeakSessionPtr)
474   Вызывает WeakSessionPtr.Reset()
475   Вызывает InClientSession->OnSessionClientChanged().RemoveAll(this)
476   Если (TSharedPtr<IConcertSyncClient> SyncClient = WeakConcertSyncClient.Pin())
478     Вызывает SyncClient->GetTransactionBridge()->OnConflictResolutionForPendingSend().RemoveAll(this)
480   Вызывает Clients.Reset()
482   Если (ClientsListView.IsValid())
484     Вызывает ClientsListView->RequestListRefresh()
487   Если (SessionHistoryController.IsValid())
489     Вызывает SessionHistoryController->ReloadActivities()
```

<a id="sym-138875"></a>

## SActiveSessionOverviewTab::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 494 · function

```
void SActiveSessionOverviewTab::HandleSessionClientChanged(IConcertClientSession &,EConcertClientStatus ClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

Передаёт управление UpdateSessionClientListView с аргументами &InClientInfo, ClientStatus. Сам вызов записан как отдельная инструкция.

AST · строки 494–498

```
497 Вызывает UpdateSessionClientListView(&InClientInfo, ClientStatus)
```

<a id="sym-138876"></a>

## SActiveSessionOverviewTab::HandleLocalClientInfoChangePollingTimer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 500 · function

```
EActiveTimerReturnType SActiveSessionOverviewTab::HandleLocalClientInfoChangePollingTimer(double InCurrentTime,float InDeltaTime)
```

AST · строки 500–542

```
505 Операция — #define MU_TEST_UPDATE_CLIENT_INFO_FROM_SETTINGS 0
507 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSessionPtr.Pin();
508 Если (Session.IsValid() && ClientInfo.IsValid())
510   Ветка препроцессора — #if MU_TEST_UPDATE_CLIENT_INFO_FROM_SETTINGS
511     Если (TSharedPtr<IConcertSyncClient> SyncClientPin = WeakConcertSyncClient.Pin())
514       Объявляет — const FConcertClientInfo& LatestClientInfo = Session->GetLocalClientInfo();
515       Объявляет — const UConcertClientConfig* ConcertClientConfig = SyncClientPin->GetConcertClient()->GetConfiguration();
516       Если (ConcertClientConfig->ClientSettings.AvatarColor != LatestClientInfo.AvatarColor || ConcertClientConfig->ClientSettings.DisplayName != LatestClientInfo.DisplayName || ConcertClientConfig->ClientSettings.DesktopAvatarActorClass != LatestClientInfo.DesktopAvatarActorClass || ConcertClientConfig->ClientSettings.VRAvatarActorClass != LatestClientInfo.VRAvatarActorClass)
521         Объявляет — FConcertClientInfoUpdate ClientInfoUpdate;
522         Записывает в ClientInfoUpdate.DisplayName значение ConcertClientConfig->ClientSettings.DisplayName
523         Записывает в ClientInfoUpdate.AvatarColor значение ConcertClientConfig->ClientSettings.AvatarColor
524         Записывает в ClientInfoUpdate.DesktopAvatarActorClass значение ConcertClientConfig->ClientSettings.DesktopAvatarActorClass.ToString()
525         Записывает в ClientInfoUpdate.VRAvatarActorClass значение ConcertClientConfig->ClientSettings.VRAvatarActorClass.ToString()
526         Вызывает Session->UpdateLocalClientInfo(ClientInfoUpdate)
532   Объявляет — const FConcertClientInfo& LatestClientInfo = Session->GetLocalClientInfo();
533   Если (LatestClientInfo.DisplayName != ClientInfo->ClientInfo.DisplayName || LatestClientInfo.AvatarColor != ClientInfo->ClientInfo.AvatarColor)
536     Записывает в ClientInfo->ClientInfo значение LatestClientInfo
537     Вызывает UpdateSessionClientListView(ClientInfo.Get(), EConcertClientStatus::Updated)
541 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-138877"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 544 · function

```
void SActiveSessionOverviewTab::UpdateSessionClientListView(const FConcertSessionClientInfo * InClientInfo,EConcertClientStatus ClientStatus)
```

AST · строки 544–626

```
547 Вызывает check(ClientsListView.IsValid())
550 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSessionPtr.Pin();
551 Если (Session.IsValid())
554   Объявляет — TArray<TSharedPtr<FConcertSessionClientInfo>> SelectedItems = ClientsListView->GetSelectedItems();
555   Вызывает checkf(SelectedItems.Num() <= 1, TEXT("ActiveSession's client list view should not support multiple selection."))
558   Если (InClientInfo)
560     Если (ClientStatus == EConcertClientStatus::Connected)
562       Вызывает Clients.Emplace(MakeShared<FConcertSessionClientInfo>(*InClientInfo))
564     Иначе
566       Объявляет — int32 Index = Clients.IndexOfByPredicate([InClientInfo](const TSharedPtr<FConcertSessionClientInfo>& Visited) { return InClientInfo->ClientEndpointId == Visited->ClientEndpointId; });
567       Если (Index != INDEX_NONE)
569         Если (ClientStatus == EConcertClientStatus::Disconnected)
571           Вызывает Clients.RemoveAt(Index)
573         Иначе
573           Если (ensure(ClientStatus == EConcertClientStatus::Updated))
575             Записывает в *Clients[Index] значение *InClientInfo
580   Иначе
583     Объявляет — TArray<FConcertSessionClientInfo> OtherConnectedClients = Session->GetSessionClients();
584     Объявляет — TArray<TSharedPtr<FConcertSessionClientInfo>> UpdatedClientList;
585     Вызывает UpdatedClientList.Reserve(OtherConnectedClients.Num() + 1)
586     Вызывает Algo::Transform(OtherConnectedClients, UpdatedClientList, [](FConcertSessionClientInfo InClient) { return MakeShared<FConcertSessionClientInfo>(MoveTemp(InClient)); })
592     Если (ClientInfo.IsValid())
594       Вызывает UpdatedClientList.Emplace(ClientInfo)
598     Вызывает ConcertFrontendUtils::SyncArraysByPredicate(Clients, MoveTemp(UpdatedClientList), [](const TSharedPtr<FConcertSessionClientInfo>& ClientToFind) { return [ClientToFind](const TSharedPtr<FConcertSessionClientInfo>& PotentialClient) { return PotentialClient->ClientEndpointId == ClientToFind->ClientEndpointId; }; })
608   Вызывает Clients.StableSort([](const TSharedPtr<FConcertSessionClientInfo>& ClientOne, const TSharedPtr<FConcertSessionClientInfo>& ClientTwo) { return ClientOne->ClientInfo.DisplayName < ClientTwo->ClientInfo.DisplayName; })
614   Если (SelectedItems.Num() > 0)
616     Вызывает ClientsListView->SetSelection(SelectedItems[0])
619 Иначе
622   Вызывает Clients.Reset()
625 Вызывает ClientsListView->RequestListRefresh()
```

<a id="sym-138878"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 566 · function

```
SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0502(const TSharedPtr<FConcertSessionClientInfo>& Visited)
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [InClientInfo]
566 Возвращает InClientInfo->ClientEndpointId == Visited->ClientEndpointId
```

<a id="sym-138879"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 587 · function

```
SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0602(FConcertSessionClientInfo InClient)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — []
588 Возвращает MakeShared<FConcertSessionClientInfo>(MoveTemp(InClient))
```

<a id="sym-138880"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 599 · function

```
SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0702(const TSharedPtr<FConcertSessionClientInfo>& ClientToFind)
```

Лямбда AST · строки 599–604

```
598 Захват лямбды — []
600 Возвращает [ClientToFind](const TSharedPtr<FConcertSessionClientInfo>& PotentialClient) { return PotentialClient->ClientEndpointId == ClientToFind->ClientEndpointId; }
```

<a id="sym-138881"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0702::__anon1c427ead0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 601 · function

```
SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0702::__anon1c427ead0802(const TSharedPtr<FConcertSessionClientInfo>& PotentialClient)
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — [ClientToFind]
602 Возвращает PotentialClient->ClientEndpointId == ClientToFind->ClientEndpointId
```

<a id="sym-138882"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 609 · function

```
SActiveSessionOverviewTab::UpdateSessionClientListView::__anon1c427ead0902(const TSharedPtr<FConcertSessionClientInfo>& ClientOne, const TSharedPtr<FConcertSessionClientInfo>& ClientTwo)
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — []
610 Возвращает ClientOne->ClientInfo.DisplayName < ClientTwo->ClientInfo.DisplayName
```

<a id="sym-138883"></a>

## SActiveSessionOverviewTab::OnSendConflict

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 628 · function

```
void SActiveSessionOverviewTab::OnSendConflict(const FConcertConflictDescriptionBase & ConflictDescription)
```

AST · строки 628–638

```
630 Объявляет — FAsyncTaskNotificationConfig Config;
631 Записывает в Config.bKeepOpenOnFailure значение true
632 Записывает в Config.TitleText значение ConflictDescription.GetConflictTitle()
633 Записывает в Config.ExpireDuration значение 5.0f
635 Объявляет — FAsyncTaskNotification Notification(Config);
636 Вызывает Notification.SetHyperlink(FSimpleDelegate(), LOCTEXT("TransactionConflictDetails", "See Details..."))
637 Вызывает Notification.SetComplete(Config.TitleText, ConflictDescription.GetConflictDetails(), false)
```

<a id="sym-138884"></a>

## SActiveSessionOverviewTab::SetSelectedClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 640 · function

```
void SActiveSessionOverviewTab::SetSelectedClient(const FGuid & InClientEndpointId,ESelectInfo::Type SelectInfo)
```

AST · строки 640–655

```
642 Если (ClientsListView.IsValid())
644   Объявляет — TSharedPtr<FConcertSessionClientInfo> NewSelectedClient = FindAvailableClient(InClientEndpointId);
646   Если (NewSelectedClient.IsValid())
648     Вызывает ClientsListView->SetSelection(NewSelectedClient, SelectInfo)
650   Иначе
652     Вызывает ClientsListView->ClearSelection()
```

<a id="sym-138885"></a>

## SActiveSessionOverviewTab::FindAvailableClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 657 · function

```
TSharedPtr<FConcertSessionClientInfo> SActiveSessionOverviewTab::FindAvailableClient(const FGuid & InClientEndpointId) const
```

AST · строки 657–665

```
659 Объявляет — const TSharedPtr<FConcertSessionClientInfo>* FoundClientPtr = Clients.FindByPredicate([&InClientEndpointId](const TSharedPtr<FConcertSessionClientInfo>& PotentialClient) { return PotentialClient->ClientEndpointId == InClientEndpointId; });
664 Возвращает FoundClientPtr ? *FoundClientPtr : nullptr
```

<a id="sym-138886"></a>

## SActiveSessionOverviewTab::FindAvailableClient::__anon1c427ead0a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 660 · function

```
SActiveSessionOverviewTab::FindAvailableClient::__anon1c427ead0a02(const TSharedPtr<FConcertSessionClientInfo>& PotentialClient)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [&InClientEndpointId]
661 Возвращает PotentialClient->ClientEndpointId == InClientEndpointId
```

<a id="sym-138887"></a>

## SActiveSessionOverviewTab::CanProcessPendingPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 667 · function

```
bool SActiveSessionOverviewTab::CanProcessPendingPackages() const
```

AST · строки 667–670

```
669 Возвращает bCanHotReload
```

<a id="sym-138888"></a>

## SActiveSessionOverviewTab::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 672 · function

```
void SActiveSessionOverviewTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 672–678

```
674 Если (bCanHotReload && CanReloadDialog)
676   Записывает в CanReloadDialog значение {}
```

<a id="sym-138889"></a>

## UE::MultiUserClient::Private::IsMapAsset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 682 · function

```
bool UE::MultiUserClient::Private::IsMapAsset(FName PackageName)
```

AST · строки 682–693

```
684 Объявляет — FString FullPath;
685 Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), FullPath, FPackageName::GetMapPackageExtension()))
687   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullPath))
689     Возвращает true
692 Возвращает false
```

<a id="sym-138890"></a>

## UE::MultiUserClient::Private::MakeReloadDialog

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 695 · function

```
TSharedPtr<SMessageDialog> UE::MultiUserClient::Private::MakeReloadDialog(FName PackageName)
```

AST · строки 695–711

```
697 Объявляет — static const FText DialogTitle = LOCTEXT("ActiveSessionPendingHotReloadTitle", "A level hot reload is pending.");
699 Объявляет — static const FText ReloadButton = LOCTEXT("ActiveSessionPendingHotReloadButton", "Reload");
701 Объявляет — const FText ReloadMessage = FText::Format( LOCTEXT("ActiveSessionPendingHotReload","A hot reload on {0} is pending. Please dismiss this notification to continue with reload. All transactions will be queued until this occurs."), FText::FromName(PackageName) );
707 Возвращает SNew(SMessageDialog) .Title(DialogTitle) .Message(ReloadMessage) .Buttons( { SCustomDialog::FButton(ReloadButton) } )
```

<a id="sym-138891"></a>

## SActiveSessionOverviewTab::ActivityUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 714 · function

```
void SActiveSessionOverviewTab::ActivityUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope & ActivitySummary)
```

AST · строки 714–751

```
716 Если (InActivity.EventType == EConcertSyncActivityEventType::Package)
718   Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = WeakConcertSyncClient.Pin();
719   Если (!WeakSessionPtr.IsValid() || !SyncClientPin || CanReloadDialog)
721     Завершает вызов без значения
724   Если (InActivity.EndpointId == WeakSessionPtr.Pin()->GetSessionClientEndpointId())
726     Завершает вызов без значения
729   Вызывает check(ActivitySummary.GetStruct()->IsChildOf(FConcertSyncPackageActivitySummary::StaticStruct()))
730   Объявляет — const FConcertSyncPackageActivitySummary* ActivitySummaryPtr = (FConcertSyncPackageActivitySummary*)ActivitySummary.GetStructMemory();
734   Объявляет — const UConcertClientConfig* ConcertClientConfig = SyncClientPin->GetConcertClient()->GetConfiguration();
735   Если (ConcertClientConfig->bShouldPromptForHotReloadOnLevel)
737     Объявляет — const bool bIsAMap = UE::MultiUserClient::Private::IsMapAsset(ActivitySummaryPtr->PackageName);
738     Если (bIsAMap)
740       Записывает в bCanHotReload значение false
741       Записывает в CanReloadDialog значение UE::MultiUserClient::Private::MakeReloadDialog(ActivitySummaryPtr->PackageName)
742       Вызывает CanReloadDialog->GetOnWindowClosedEvent().AddLambda([this](const TSharedRef<SWindow>& ClosedWindow) { bCanHotReload = true; })
747       Вызывает CanReloadDialog->Show()
```

<a id="sym-138892"></a>

## SActiveSessionOverviewTab::ActivityUpdated::__anon1c427ead0b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.cpp, строка 743 · function

```
SActiveSessionOverviewTab::ActivityUpdated::__anon1c427ead0b02(const TSharedRef<SWindow>& ClosedWindow)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [this]
744 Записывает в bCanHotReload значение true
```

<a id="sym-138893"></a>

## SActiveSessionOverviewTab::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 31 · function

```
SActiveSessionOverviewTab::SLATE_BEGIN_ARGS(SActiveSessionOverviewTab)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-138894"></a>

## SActiveSessionOverviewTab::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 32 · prototype

```
SActiveSessionOverviewTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-138895"></a>

## SActiveSessionOverviewTab::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 39 · prototype

```
void SActiveSessionOverviewTab::Construct(const FArguments & InArgs,TSharedPtr<IConcertSyncClient> InConcertSyncClient)
```

[Разбор связанной реализации](symbols-0139.md#sym-138869)

Комментарий исходника

```
Constructs the active session tab.

@param InArgs The Slate argument list.
```

<a id="sym-138896"></a>

## SActiveSessionOverviewTab::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 41 · prototype

```
void SActiveSessionOverviewTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0139.md#sym-138888)

<a id="sym-138897"></a>

## SActiveSessionOverviewTab::HandleGenerateRow

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 82 · prototype

```
TSharedRef<ITableRow> SActiveSessionOverviewTab::HandleGenerateRow(TSharedPtr<FConcertSessionClientInfo> InClientInfo,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138872)

Комментарий исходника

```
Generate a new client row
```

<a id="sym-138898"></a>

## SActiveSessionOverviewTab::HandleSessionStartup

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 85 · prototype

```
void SActiveSessionOverviewTab::HandleSessionStartup(TSharedRef<IConcertClientSession> InClientSession)
```

[Разбор связанной реализации](symbols-0139.md#sym-138873)

Комментарий исходника

```
Handle a session startup
```

<a id="sym-138899"></a>

## SActiveSessionOverviewTab::HandleSessionShutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 88 · prototype

```
void SActiveSessionOverviewTab::HandleSessionShutdown(TSharedRef<IConcertClientSession> InClientSession)
```

[Разбор связанной реализации](symbols-0139.md#sym-138874)

Комментарий исходника

```
Handle a session shutdown
```

<a id="sym-138900"></a>

## SActiveSessionOverviewTab::HandleSessionClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 91 · prototype

```
void SActiveSessionOverviewTab::HandleSessionClientChanged(IConcertClientSession &,EConcertClientStatus ClientStatus,const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0139.md#sym-138875)

Комментарий исходника

```
Handle a session client change
```

<a id="sym-138901"></a>

## SActiveSessionOverviewTab::HandleLocalClientInfoChangePollingTimer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 94 · prototype

```
EActiveTimerReturnType SActiveSessionOverviewTab::HandleLocalClientInfoChangePollingTimer(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0139.md#sym-138876)

Комментарий исходника

```
Polls the local client info and detect if it changed in order to update its representation in real time.
```

<a id="sym-138902"></a>

## SActiveSessionOverviewTab::UpdateSessionClientListView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 97 · prototype

```
void SActiveSessionOverviewTab::UpdateSessionClientListView(const FConcertSessionClientInfo * Client=nullptr,EConcertClientStatus Status=EConcertClientStatus::Updated)
```

[Разбор связанной реализации](symbols-0139.md#sym-138877)

Комментарий исходника

```
Update the list of clients while keeping the alphabetical sorting
```

<a id="sym-138903"></a>

## SActiveSessionOverviewTab::SetSelectedClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 100 · prototype

```
void SActiveSessionOverviewTab::SetSelectedClient(const FGuid & InClientEndpointId,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0139.md#sym-138884)

Комментарий исходника

```
Set the selected client in the clients list view
```

<a id="sym-138904"></a>

## SActiveSessionOverviewTab::FindAvailableClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 103 · prototype

```
TSharedPtr<FConcertSessionClientInfo> SActiveSessionOverviewTab::FindAvailableClient(const FGuid & InClientEndpointId) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138885)

Комментарий исходника

```
Find a client with its endpoint id
```

<a id="sym-138905"></a>

## SActiveSessionOverviewTab::GetClientAreaSizeRule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 106 · function

```
SSplitter::ESizeRule SActiveSessionOverviewTab::GetClientAreaSizeRule() const
```

Выбирает возвращаемое выражение по условию bClientAreaExpanded. При истинном условии вычисляется SSplitter::ESizeRule::FractionOfParent, при ложном — SSplitter::ESizeRule::SizeToContent.

AST · строки 106–106

```
106 Возвращает bClientAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-138906"></a>

## SActiveSessionOverviewTab::OnClientAreaExpansionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 107 · function

```
void SActiveSessionOverviewTab::OnClientAreaExpansionChanged(bool bExpanded)
```

Выполняет присваивание bClientAreaExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bClientAreaExpanded значение bExpanded
```

<a id="sym-138907"></a>

## SActiveSessionOverviewTab::GetHistoryAreaSizeRule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 110 · function

```
SSplitter::ESizeRule SActiveSessionOverviewTab::GetHistoryAreaSizeRule() const
```

Выбирает возвращаемое выражение по условию bHistoryAreaExpanded. При истинном условии вычисляется SSplitter::ESizeRule::FractionOfParent, при ложном — SSplitter::ESizeRule::SizeToContent.

AST · строки 110–110

```
110 Возвращает bHistoryAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-138908"></a>

## SActiveSessionOverviewTab::OnHistoryAreaExpansionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 111 · function

```
void SActiveSessionOverviewTab::OnHistoryAreaExpansionChanged(bool bExpanded)
```

Выполняет присваивание bHistoryAreaExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в bHistoryAreaExpanded значение bExpanded
```

<a id="sym-138909"></a>

## SActiveSessionOverviewTab::OnSendConflict

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 114 · prototype

```
void SActiveSessionOverviewTab::OnSendConflict(const FConcertConflictDescriptionBase & ConflictMsg)
```

[Разбор связанной реализации](symbols-0139.md#sym-138883)

Комментарий исходника

```
Delegate handler when a conflict between inbound transaction and those stored pending outbound transactions.
```

<a id="sym-138910"></a>

## SActiveSessionOverviewTab::OnPackageChangeActivity

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 117 · prototype

```
void SActiveSessionOverviewTab::OnPackageChangeActivity()
```

Комментарий исходника

```
Delegate handler on inbound transactions that focus specifically on packages.
```

<a id="sym-138911"></a>

## SActiveSessionOverviewTab::CanProcessPendingPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 120 · prototype

```
bool SActiveSessionOverviewTab::CanProcessPendingPackages() const
```

[Разбор связанной реализации](symbols-0139.md#sym-138887)

Комментарий исходника

```
Delegate handler to indicate if we can hot reload an inbound package.
```

<a id="sym-138912"></a>

## SActiveSessionOverviewTab::ActivityUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Overview/SActiveSessionOverviewTab.h, строка 123 · prototype

```
void SActiveSessionOverviewTab::ActivityUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope &)
```

[Разбор связанной реализации](symbols-0139.md#sym-138891)

Комментарий исходника

```
Delegate handler invoked when an activity has been received by multi-user.
```

<a id="sym-138913"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils.h, строка 26 · prototype

```
void UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions(FMenuBuilder & MenuBuilder,const TSoftObjectPtr<> & ContextObject,const IConcertClient & ConcertClient,const FOnlineClientManager & ReplicationManager,ConcertSharedSlate::IObjectHierarchyModel & ObjectHierarchy,FReassignObjectPropertiesLogic & ReassignmentLogic,ConcertSharedSlate::IMultiReplicationStreamEditor & MultiStreamEditor)
```

[Разбор связанной реализации](symbols-0139.md#sym-138959)

Комментарий исходника

```
Adds menu entries for reassigning the object to another client.
```

<a id="sym-138914"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils.h, строка 37 · prototype

```
void UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObjects,FOnlineClientManager & InClientManager)
```

[Разбор связанной реализации](symbols-0139.md#sym-138948)

Комментарий исходника

```
Adds an edit box for batch reassigning the select object's frequencies for all replicating clients.
```

<a id="sym-138915"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsIfOneContextObject_MultiClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils.h, строка 39 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsIfOneContextObject_MultiClient(FMenuBuilder & MenuBuilder,TConstArrayView<TSoftObjectPtr<>> ContextObjects,FOnlineClientManager & InClientManager)
```

AST · строки 39–45

```
41 Если (ContextObjects.Num() == 1)
43   Вызывает AddFrequencyOptionsForMultipleClients(MenuBuilder, ContextObjects[0].GetUniqueID(), InClientManager)
```

<a id="sym-138916"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetRealtimeTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 28 · function

```
FText UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetRealtimeTooltip()
```

AST · строки 28–28

```
28 Возвращает LOCTEXT("ListView_Realtime.ToolTip", "The object will replicate as fast as possible (every tick).")
```

<a id="sym-138917"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetSpecifiedRateTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 29 · function

```
FText UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetSpecifiedRateTooltip()
```

Возвращает результат LOCTEXT с аргументами "ListView_SpecifiedRate.ToolTip", "The object replicates at the specified rate per second.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает LOCTEXT("ListView_SpecifiedRate.ToolTip", "The object replicates at the specified rate per second.")
```

<a id="sym-138918"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetEditBoxInstructionsTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 30 · function

```
FText UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetEditBoxInstructionsTooltip()
```

Возвращает результат LOCTEXT с аргументами "Frequency.ToolTip", "Specifies how often this object should replicate in 1 second.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает LOCTEXT("Frequency.ToolTip", "Specifies how often this object should replicate in 1 second.")
```

<a id="sym-138919"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 37 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_BEGIN_ARGS(SFrequencyNumericBox)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-138920"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 39 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_ARGUMENT(FSoftObjectPath,SelectedObject)
```

Границы Ctags · строки 39–79

```
45 Записывает в ContextObject значение InArgs._SelectedObject
46 Записывает в ClientsAttribute значение InArgs._Clients
47 Записывает в ClientManager значение &InClientManager
49 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(100.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SNumericEntryBox<uint8>) .AllowSpin(false) .IsEnabled(this, &SFrequencyNumericBox::GetIsEnabled) .Value(this, &SFrequencyNumericBox::GetValue) .OnValueCommitted(this, &SFrequencyNumericBox::OnValueCommitted) .ToolTipText(this, &SFrequencyNumericBox::GetToolTipText) .UndeterminedString(LOCTEXT("Single.Undetermined", "n/a")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SScaleBox) [ SNew(SThrobber) .Visibility_Lambda([this](){ return InProgressChange.IsSet() ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) ] ] ] ]
```

<a id="sym-138921"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_ARGUMENT::__anona1faa2ad0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 74 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::SLATE_ARGUMENT::__anona1faa2ad0102()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Возвращает InProgressChange.IsSet() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-138922"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetClientsWithMode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 96 · function

```
FInlineClientArray UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetClientsWithMode(const EConcertObjectReplicationMode Mode) const
```

AST · строки 96–108

```
98 Объявляет — FInlineClientArray Result = ClientsAttribute.Get();
99 Цикл — for (auto It = Result.CreateIterator(); It; ++It)
101   Объявляет — const TOptional<EConcertObjectReplicationMode> ClientMode = FrequencyUtils::FindSharedReplicationMode(ContextObject, { *It }, *ClientManager);
102   Если (!ClientMode || *ClientMode != Mode)
104     Вызывает It.RemoveCurrent()
107 Возвращает Result
```

<a id="sym-138923"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetIsEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 111 · function

```
bool UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetIsEnabled() const
```

AST · строки 111–115

```
113 Объявляет — const FInlineClientArray Clients = GetClientsWithMode(EConcertObjectReplicationMode::SpecifiedRate);
114 Возвращает !InProgressChange && !Clients.IsEmpty() && FrequencyUtils::CanChangeFrequencySettings(ContextObject, Clients, *ClientManager)
```

<a id="sym-138924"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 117 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted(uint8 NewValue,ETextCommit::Type CommitType)
```

AST · строки 117–143

```
119 Если (CommitType != ETextCommit::OnEnter || NewValue == 0 || InProgressChange.IsSet())
121   Завершает вызов без значения
124 Объявляет — const TSharedPtr<IParallelSubmissionOperation> ChangeOperation = FrequencyUtils::SetFrequencySettingForClients(ContextObject, GetClientsWithMode(EConcertObjectReplicationMode::SpecifiedRate), *ClientManager, [NewValue](FConcertObjectReplicationSettings& Override) { Override.ReplicationRate = NewValue; });
129 Записывает в InProgressChange значение { ChangeOperation, NewValue }
133 Вызывает InProgressChange->ChangeOperation->OnCompletedFuture_AnyThread() .Next([WeakThis = TWeakPtr<SFrequencyNumericBox>(SharedThis(this))](FParallelExecutionResult&& ExecutionResult) { // User may have close the menu containing this widget before the request completed. if (const TSharedPtr<SFrequencyNumericBox> ThisPin = WeakThis.Pin()) { // GuardedExecuteOnGameThread internally checks that "this" is valid before executing lambda ThisPin->GuardedExecuteOnGameThread([WeakThis]() { WeakThis.Pin()->InProgressChange.Reset(); }); } })
```

<a id="sym-138925"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 126 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0202(FConcertObjectReplicationSettings& Override)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [NewValue]
127 Записывает в Override.ReplicationRate значение NewValue
```

<a id="sym-138926"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 135 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0302(FParallelExecutionResult&& ExecutionResult)
```

Лямбда AST · строки 135–142

```
134 Захват лямбды — [WeakThis = TWeakPtr<SFrequencyNumericBox>(SharedThis(this))]
137 Если (const TSharedPtr<SFrequencyNumericBox> ThisPin = WeakThis.Pin())
140   Вызывает ThisPin->GuardedExecuteOnGameThread([WeakThis]() { WeakThis.Pin()->InProgressChange.Reset(); })
```

<a id="sym-138927"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0302::__anona1faa2ad0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 140 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::OnValueCommitted::__anona1faa2ad0302::__anona1faa2ad0402()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [WeakThis]
140 Вызывает WeakThis.Pin()->InProgressChange.Reset()
```

<a id="sym-138928"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GuardedExecuteOnGameThread

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 145 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GuardedExecuteOnGameThread(TUniqueFunction<void ()> Callback) const
```

AST · строки 145–161

```
147 Если (IsInGameThread())
149   Вызывает Callback()
151 Иначе
153   Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), WeakThis = AsWeak()]() { if (WeakThis.IsValid()) { Callback(); } })
```

<a id="sym-138929"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GuardedExecuteOnGameThread::__anona1faa2ad0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 154 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GuardedExecuteOnGameThread::__anona1faa2ad0502()
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — [Callback = MoveTemp(Callback), WeakThis = AsWeak()]
155 Если (WeakThis.IsValid())
157   Вызывает Callback()
```

<a id="sym-138930"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetValue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 163 · function

```
TOptional<uint8> UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetValue() const
```

AST · строки 163–169

```
166 Возвращает InProgressChange ? InProgressChange->ValueBeingSet : FrequencyUtils::FindSharedFrequencyRate(ContextObject, GetClientsWithMode(EConcertObjectReplicationMode::SpecifiedRate), *ClientManager)
```

<a id="sym-138931"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 171 · function

```
FText UE::MultiUserClient::Replication::ContextMenuUtils::Private::SFrequencyNumericBox::GetToolTipText() const
```

AST · строки 171–182

```
173 Если (GetValue())
175   Возвращает GetEditBoxInstructionsTooltip()
178 Объявляет — const TOptional<EConcertObjectReplicationMode> Mode = FrequencyUtils::FindSharedReplicationMode(ContextObject, GetClientsWithMode(EConcertObjectReplicationMode::SpecifiedRate), *ClientManager);
179 Возвращает Mode ? LOCTEXT("NotApplicable.Mixed", "Multiple clients are replicating this object with different rates.") : LOCTEXT("NotApplicable.AllRealtime", "This object is repliacting in realtime")
```

<a id="sym-138932"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 185 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObject,TAttribute<FInlineClientArray> Clients,FOnlineClientManager & InClientManager)
```

AST · строки 185–239

```
187 Объявляет — const auto SetReplicationMode = [ContextObject, Clients, &InClientManager](const EConcertObjectReplicationMode ModeToSet) { FrequencyUtils::SetFrequencySettingForClients(ContextObject, Clients.Get(), InClientManager, [ModeToSet](FConcertObjectReplicationSettings& SettingToOverride) { SettingToOverride.ReplicationMode = ModeToSet; }); };
196 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ListView_Realtime.Label", "Realtime"), GetRealtimeTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetReplicationMode]() { SetReplicationMode(EConcertObjectReplicationMode::Realtime); }), FCanExecuteAction::CreateLambda([ContextObject, Clients, &InClientManager]() { return FrequencyUtils::CanChangeFrequencySettings(ContextObject, Clients.Get(), InClientManager); }), FIsActionChecked::CreateLambda([ContextObject, Clients, &InClientManager]() { return FrequencyUtils::AllClientsHaveMode(EConcertObjectReplicationMode::Realtime, ContextObject, Clients.Get(), InClientManager); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
218 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ListView_SpecifiedRate.Label", "Specified rate"), GetSpecifiedRateTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetReplicationMode]() { SetReplicationMode(EConcertObjectReplicationMode::SpecifiedRate); }), FCanExecuteAction::CreateLambda([ContextObject, Clients, &InClientManager]() { return FrequencyUtils::CanChangeFrequencySettings(ContextObject, Clients.Get(), InClientManager); }), FIsActionChecked::CreateLambda([ContextObject, Clients, &InClientManager]() { return FrequencyUtils::AllClientsHaveMode(EConcertObjectReplicationMode::SpecifiedRate, ContextObject, Clients.Get(), InClientManager); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-138933"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 188 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0602(const EConcertObjectReplicationMode ModeToSet)
```

Лямбда AST · строки 188–194

```
187 Захват лямбды — [ContextObject, Clients, &InClientManager]
189 Вызывает FrequencyUtils::SetFrequencySettingForClients(ContextObject, Clients.Get(), InClientManager, [ModeToSet](FConcertObjectReplicationSettings& SettingToOverride) { SettingToOverride.ReplicationMode = ModeToSet; })
```

<a id="sym-138934"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0602::__anona1faa2ad0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 191 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0602::__anona1faa2ad0702(FConcertObjectReplicationSettings& SettingToOverride)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [ModeToSet]
192 Записывает в SettingToOverride.ReplicationMode значение ModeToSet
```

<a id="sym-138935"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 202 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0802()
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [SetReplicationMode]
203 Вызывает SetReplicationMode(EConcertObjectReplicationMode::Realtime)
```

<a id="sym-138936"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 206 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0902()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [ContextObject, Clients, &InClientManager]
207 Возвращает FrequencyUtils::CanChangeFrequencySettings(ContextObject, Clients.Get(), InClientManager)
```

<a id="sym-138937"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 210 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0a02()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [ContextObject, Clients, &InClientManager]
211 Возвращает FrequencyUtils::AllClientsHaveMode(EConcertObjectReplicationMode::Realtime, ContextObject, Clients.Get(), InClientManager)
```

<a id="sym-138938"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 224 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0b02()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [SetReplicationMode]
225 Вызывает SetReplicationMode(EConcertObjectReplicationMode::SpecifiedRate)
```

<a id="sym-138939"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 228 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0c02()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [ContextObject, Clients, &InClientManager]
229 Возвращает FrequencyUtils::CanChangeFrequencySettings(ContextObject, Clients.Get(), InClientManager)
```

<a id="sym-138940"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 232 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReplicationModeSubMenu::__anona1faa2ad0d02()
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [ContextObject, Clients, &InClientManager]
233 Возвращает FrequencyUtils::AllClientsHaveMode(EConcertObjectReplicationMode::SpecifiedRate, ContextObject, Clients.Get(), InClientManager)
```

<a id="sym-138941"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AppendFrequencyEditingToMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 241 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::AppendFrequencyEditingToMenu(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObject,TAttribute<FInlineClientArray> GetClientsAttribute,FOnlineClientManager & InClientManager)
```

AST · строки 241–267

```
249 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Frequency.Mode", "Mode"))
250 Вызывает AddReplicationModeSubMenu(MenuBuilder, ContextObject, GetClientsAttribute, InClientManager)
251 Вызывает MenuBuilder.EndSection()
253 Вызывает MenuBuilder.AddSeparator()
256 Объявляет — constexpr bool bNoIndent = false;
257 Объявляет — constexpr bool bSearchable = true;
258 Вызывает MenuBuilder.AddWidget( SNew(Private::SFrequencyNumericBox, InClientManager) .SelectedObject(ContextObject) .Clients(MoveTemp(GetClientsAttribute)), LOCTEXT("Frequency.Label", "Replication Rate"), bNoIndent, bSearchable, GetEditBoxInstructionsTooltip() )
```

<a id="sym-138942"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 269 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObject,TFunction<FInlineClientArray (const FSoftObjectPath & Object)> GetClientsForObjectFunc,FOnlineClientManager & InClientManager)
```

AST с фрагментами · строки 269–318

```
276 Объявляет — bool bAddedSubmenu = false;
277 Объявляет — const auto OnAddSubmenu = [&MenuBuilder, &bAddedSubmenu]() { if (!bAddedSubmenu) { bAddedSubmenu = true; MenuBuilder.BeginSection(NAME_None, LOCTEXT("Frequency.Change", "Change Frequency")); } };
285 Операция — ON_SCOPE_EXIT{ if(bAddedSubmenu){ MenuBuilder.EndSection(); } }
287 Объявляет — const auto MakeSubmenu = [&MenuBuilder, &GetClientsForObjectFunc, &InClientManager, &OnAddSubmenu](const FSoftObjectPath& Object) { OnAddSubmenu(); constexpr bool bOpenOnClick = false; constexpr bool bCloseWindowAfterMenuSelection = false; MenuBuilder.AddSubMenu( ConcertClientSharedSlate::GetObjectDisplayName(TSoftObjectPtr(Object)), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([Object, GetClientsForObjectFunc, &InClientManager](FMenuBuilder& MenuBuilder) { TAttribute<FInlineClientArray> ClientAttribute = TAttribute<FInlineClientArray>::CreateLambda([Object, GetClientsForObjectFunc]() { return GetClientsForObjectFunc(Object); }); AppendFrequencyEditingToMenu(MenuBuilder, Object, MoveTemp(ClientAttribute), InClientManager); }), bOpenOnClick, FSlateIcon(), bCloseWindowAfterMenuSelection); };
306 Если (!GetClientsForObjectFunc(ContextObject).IsEmpty())
308   Вызывает MakeSubmenu(ContextObject)
311 Объявляет — using namespace ConcertSyncCore;
312 Объявляет — const FObjectPathHierarchy& Hierarchy = InClientManager.GetAuthorityCache().GetStreamObjectHierarchy();
313 Вызывает Hierarchy.TraverseTopToBottom([&MakeSubmenu](const FChildRelation& Relation) { MakeSubmenu(Relation.Child.Object); return ETreeTraversalBehavior::Continue; }, ContextObject)
```

<a id="sym-138943"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 278 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0e02()
```

Лямбда AST · строки 278–284

```
277 Захват лямбды — [&MenuBuilder, &bAddedSubmenu]
279 Если (!bAddedSubmenu)
281   Записывает в bAddedSubmenu значение true
282   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Frequency.Change", "Change Frequency"))
```

<a id="sym-138944"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 288 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02(const FSoftObjectPath& Object)
```

Лямбда AST · строки 288–304

```
287 Захват лямбды — [&MenuBuilder, &GetClientsForObjectFunc, &InClientManager, &OnAddSubmenu]
289 Вызывает OnAddSubmenu()
291 Объявляет — constexpr bool bOpenOnClick = false;
292 Объявляет — constexpr bool bCloseWindowAfterMenuSelection = false;
293 Вызывает MenuBuilder.AddSubMenu( ConcertClientSharedSlate::GetObjectDisplayName(TSoftObjectPtr(Object)), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([Object, GetClientsForObjectFunc, &InClientManager](FMenuBuilder& MenuBuilder) { TAttribute<FInlineClientArray> ClientAttribute = TAttribute<FInlineClientArray>::CreateLambda([Object, GetClientsForObjectFunc]() { return GetClientsForObjectFunc(Object); }); AppendFrequencyEditingToMenu(MenuBuilder, Object, MoveTemp(ClientAttribute), InClientManager); }), bOpenOnClick, FSlateIcon(), bCloseWindowAfterMenuSelection)
```

<a id="sym-138945"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02::__anona1faa2ad1002

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 297 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02::__anona1faa2ad1002(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 297–303

```
296 Захват лямбды — [Object, GetClientsForObjectFunc, &InClientManager]
298 Объявляет — TAttribute<FInlineClientArray> ClientAttribute = TAttribute<FInlineClientArray>::CreateLambda([Object, GetClientsForObjectFunc]() { return GetClientsForObjectFunc(Object); });
302 Вызывает AppendFrequencyEditingToMenu(MenuBuilder, Object, MoveTemp(ClientAttribute), InClientManager)
```

<a id="sym-138946"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02::__anona1faa2ad1002::__anona1faa2ad1102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 299 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad0f02::__anona1faa2ad1002::__anona1faa2ad1102()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [Object, GetClientsForObjectFunc]
300 Возвращает GetClientsForObjectFunc(Object)
```

<a id="sym-138947"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad1202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 314 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddSubMenuForEachObjectInHierarchy::__anona1faa2ad1202(const FChildRelation& Relation)
```

Лямбда AST · строки 314–317

```
313 Захват лямбды — [&MakeSubmenu]
315 Вызывает MakeSubmenu(Relation.Child.Object)
316 Возвращает ETreeTraversalBehavior::Continue
```

<a id="sym-138948"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 321 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObject,FOnlineClientManager & InClientManager)
```

AST · строки 321–340

```
323 Объявляет — using namespace Private;
324 Объявляет — const auto GetClientsForObject = [&InClientManager](const FSoftObjectPath& Object) { FInlineClientArray Result; InClientManager.ForEachClient([&Object, &Result](const FOnlineClient& Client) { // Only clients that have the object registered should be considered if (Client.GetStreamSynchronizer().GetServerState().HasProperties(Object)) { Result.Add(Client.GetEndpointId()); } return EBreakBehavior::Continue; }); return Result; };
339 Вызывает AddSubMenuForEachObjectInHierarchy(MenuBuilder, ContextObject, GetClientsForObject, InClientManager)
```

<a id="sym-138949"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients::__anona1faa2ad1302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 325 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients::__anona1faa2ad1302(const FSoftObjectPath& Object)
```

Лямбда AST · строки 325–337

```
324 Захват лямбды — [&InClientManager]
326 Объявляет — FInlineClientArray Result;
327 Вызывает InClientManager.ForEachClient([&Object, &Result](const FOnlineClient& Client) { // Only clients that have the object registered should be considered if (Client.GetStreamSynchronizer().GetServerState().HasProperties(Object)) { Result.Add(Client.GetEndpointId()); } return EBreakBehavior::Continue; })
336 Возвращает Result
```

<a id="sym-138950"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients::__anona1faa2ad1302::__anona1faa2ad1402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Frequency.cpp, строка 328 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::AddFrequencyOptionsForMultipleClients::__anona1faa2ad1302::__anona1faa2ad1402(const FOnlineClient& Client)
```

Лямбда AST · строки 328–335

```
327 Захват лямбды — [&Object, &Result]
330 Если (Client.GetStreamSynchronizer().GetServerState().HasProperties(Object))
332   Вызывает Result.Add(Client.GetEndpointId())
334 Возвращает EBreakBehavior::Continue
```

<a id="sym-138951"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetChildrenOfManagedObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 26 · function

```
FInlineObjectPathArray UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetChildrenOfManagedObject(ConcertSharedSlate::IObjectHierarchyModel & ObjectHierarchy,TSoftObjectPtr<> ManagedObject)
```

AST · строки 26–34

```
28 Объявляет — FInlineObjectPathArray Result;
29 Вызывает Algo::Transform(ObjectHierarchy.GetChildrenRecursive<FInlineAllocator>(ManagedObject), Result, [](const TSoftObjectPtr<>& Object) { return Object.GetUniqueID(); })
33 Возвращает Result
```

<a id="sym-138952"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetChildrenOfManagedObject::__anon939f540b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 30 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::GetChildrenOfManagedObject::__anon939f540b0102(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
31 Возвращает Object.GetUniqueID()
```

<a id="sym-138953"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 36 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection(FMenuBuilder & MenuBuilder,const TArray<const FOnlineClient * > & SortedClients,TAttribute<FInlineObjectPathArray> ObjectsToAssign,const IConcertClient & ConcertClient,FReassignObjectPropertiesLogic & ReassignmentLogic,ConcertSharedSlate::IMultiReplicationStreamEditor & MultiStreamEditor)
```

AST · строки 36–72

```
45 Перебор — for (const FOnlineClient* Client : SortedClients)
47   Объявляет — const FGuid& ClientId = Client->GetEndpointId();
48   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(ClientUtils::GetClientDisplayName(ConcertClient, Client->GetEndpointId())), TAttribute<FText>::CreateLambda([ClientId, ObjectsToAssign, &ReassignmentLogic]() { FText CannotEditReason; const bool bCanReassign = ReassignmentLogic.CanReassignAnyTo(ObjectsToAssign.Get(), ClientId, &CannotEditReason); return bCanReassign ? LOCTEXT("DoReassign", "Reassign to this client") : CannotEditReason; }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ObjectsToAssign, ClientId, &ReassignmentLogic, &MultiStreamEditor]() { TArray<FSoftObjectPath> ObjectsNotInline; Algo::Transform(ObjectsToAssign.Get(), ObjectsNotInline, [](const FSoftObjectPath& ObjectPath){ return ObjectPath; }); ReassignmentLogic.ReassignAllTo(ObjectsNotInline, ClientId); MultiStreamEditor.GetEditorBase().RequestObjectColumnResort(MultiStreamColumns::AssignedClientsColumnId); }), FCanExecuteAction::CreateLambda([ObjectsToAssign, ClientId, &ReassignmentLogic](){ return ReassignmentLogic.CanReassignAnyTo(ObjectsToAssign.Get(), ClientId); }), FIsActionChecked::CreateLambda([ObjectsToAssign, ClientId, &ReassignmentLogic](){ return ReassignmentLogic.OwnsAnyOf(ObjectsToAssign.Get(), ClientId); }) ), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-138954"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 51 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0202()
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [ClientId, ObjectsToAssign, &ReassignmentLogic]
52 Объявляет — FText CannotEditReason;
53 Объявляет — const bool bCanReassign = ReassignmentLogic.CanReassignAnyTo(ObjectsToAssign.Get(), ClientId, &CannotEditReason);
54 Возвращает bCanReassign ? LOCTEXT("DoReassign", "Reassign to this client") : CannotEditReason
```

<a id="sym-138955"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 59 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0302()
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [ObjectsToAssign, ClientId, &ReassignmentLogic, &MultiStreamEditor]
60 Объявляет — TArray<FSoftObjectPath> ObjectsNotInline;
61 Вызывает Algo::Transform(ObjectsToAssign.Get(), ObjectsNotInline, [](const FSoftObjectPath& ObjectPath){ return ObjectPath; })
62 Вызывает ReassignmentLogic.ReassignAllTo(ObjectsNotInline, ClientId)
63 Вызывает MultiStreamEditor.GetEditorBase().RequestObjectColumnResort(MultiStreamColumns::AssignedClientsColumnId)
```

<a id="sym-138956"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0302::__anon939f540b0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 61 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0302::__anon939f540b0402(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает ObjectPath
```

<a id="sym-138957"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 65 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0502()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [ObjectsToAssign, ClientId, &ReassignmentLogic]
65 Возвращает ReassignmentLogic.CanReassignAnyTo(ObjectsToAssign.Get(), ClientId)
```

<a id="sym-138958"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 66 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::Private::AddReassignSection::__anon939f540b0602()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [ObjectsToAssign, ClientId, &ReassignmentLogic]
66 Возвращает ReassignmentLogic.OwnsAnyOf(ObjectsToAssign.Get(), ClientId)
```

<a id="sym-138959"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 75 · function

```
void UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions(FMenuBuilder & MenuBuilder,const TSoftObjectPtr<> & ContextObject,const IConcertClient & ConcertClient,const FOnlineClientManager & ReplicationManager,ConcertSharedSlate::IObjectHierarchyModel & ObjectHierarchy,FReassignObjectPropertiesLogic & ReassignmentLogic,ConcertSharedSlate::IMultiReplicationStreamEditor & MultiStreamEditor)
```

AST · строки 75–98

```
85 Объявляет — const TArray<const FOnlineClient*> SortedClients = ClientUtils::GetSortedClientList(ConcertClient, ReplicationManager);
87 Вызывает MenuBuilder.BeginSection(TEXT("Reassign.All"), LOCTEXT("Reassign.All", "Reassign all to"))
88 Вызывает Private::AddReassignSection(MenuBuilder, SortedClients, TAttribute<Private::FInlineObjectPathArray>::CreateLambda([ContextObject, &ObjectHierarchy]() { Private::FInlineObjectPathArray Result = Private::GetChildrenOfManagedObject(ObjectHierarchy, ContextObject); Result.Add(ContextObject.GetUniqueID()); return Result; }), ConcertClient, ReassignmentLogic, MultiStreamEditor )
97 Вызывает MenuBuilder.EndSection()
```

<a id="sym-138960"></a>

## UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions::__anon939f540b0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Context/ContextMenuUtils_Reassignment.cpp, строка 90 · function

```
UE::MultiUserClient::Replication::ContextMenuUtils::AddReassignmentOptions::__anon939f540b0702()
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — [ContextObject, &ObjectHierarchy]
91 Объявляет — Private::FInlineObjectPathArray Result = Private::GetChildrenOfManagedObject(ObjectHierarchy, ContextObject);
92 Вызывает Result.Add(ContextObject.GetUniqueID())
93 Возвращает Result
```

<a id="sym-138961"></a>

## UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsForSingleClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/FrequencyContextMenuUtils.h, строка 19 · prototype

```
void UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsForSingleClient(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObjects,const FGuid & ClientId,FOnlineClientManager & InClientManager)
```

Комментарий исходника

```
Adds an edit box for changing the selected object's frequencies.
```

<a id="sym-138962"></a>

## UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsForMultipleClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/FrequencyContextMenuUtils.h, строка 21 · prototype

```
void UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsForMultipleClients(FMenuBuilder & MenuBuilder,const FSoftObjectPath & ContextObjects,FOnlineClientManager & InClientManager)
```

Комментарий исходника

```
Adds an edit box for batch reassigning the select object's frequencies for all replicating clients.
```

<a id="sym-138963"></a>

## UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsIfOneContextObject_SingleClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/FrequencyContextMenuUtils.h, строка 24 · function

```
void UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsIfOneContextObject_SingleClient(FMenuBuilder & MenuBuilder,TConstArrayView<FSoftObjectPath> ContextObjects,const FGuid & ClientId,FOnlineClientManager & InClientManager)
```

AST · строки 24–30

```
26 Если (ContextObjects.Num() == 1)
28   Вызывает AddFrequencyOptionsForSingleClient(MenuBuilder, ContextObjects[0], ClientId, InClientManager)
```

<a id="sym-138964"></a>

## UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsIfOneContextObject_MultiClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/FrequencyContextMenuUtils.h, строка 32 · function

```
void UE::MultiUserClient::Replication::FrequencyContextMenuUtils::AddFrequencyOptionsIfOneContextObject_MultiClient(FMenuBuilder & MenuBuilder,TConstArrayView<FSoftObjectPath> ContextObjects,FOnlineClientManager & InClientManager)
```

AST · строки 32–38

```
34 Если (ContextObjects.Num() == 1)
36   Вызывает AddFrequencyOptionsForMultipleClients(MenuBuilder, ContextObjects[0], InClientManager)
```

<a id="sym-138965"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AssignPropertyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 21 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AssignPropertyTo(ConcertSharedSlate::IEditableReplicationStreamModel & ClientEditModel,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property)
```

AST · строки 21–40

```
27 Перебор — for (const TSoftObjectPtr<>& Object : Objects)
29   Объявляет — const FSoftObjectPath& ObjectPath = Object.GetUniqueID();
30   Если (!ClientEditModel.ContainsObjects({ ObjectPath }))
32     Вызывает ClientEditModel.AddObjects({ Object.Get() })
35   Объявляет — const FSoftClassPath ClassPath = ClientEditModel.GetObjectClass(ObjectPath);
36   Объявляет — TArray AddedProperties { Property };
37   Вызывает ConcertClientSharedSlate::PropertyUtils::AppendAdditionalPropertiesToAdd(ClassPath, AddedProperties)
38   Вызывает ClientEditModel.AddProperties(ObjectPath, AddedProperties)
```

<a id="sym-138966"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AddOwningActorIfHierarchyIsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 42 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AddOwningActorIfHierarchyIsEmpty(ConcertSharedSlate::IEditableReplicationStreamModel & ClientEditModel,const FSoftObjectPath & ObjectPath)
```

AST · строки 42–61

```
44 Объявляет — const TOptional<FSoftObjectPath> ActorPath = ConcertSyncCore::GetActorPathIn(ObjectPath);
45 Объявляет — UObject* ResolvedObject = ActorPath ? ActorPath->ResolveObject() : nullptr;
46 Если (!ResolvedObject || ClientEditModel.ContainsObjects({ *ActorPath }))
48   Завершает вызов без значения
51 Объявляет — bool bHasChildren = false;
52 Вызывает ClientEditModel.ForEachSubobject(*ActorPath, [&bHasChildren](auto) { bHasChildren = true; return bHasChildren ? EBreakBehavior::Break : EBreakBehavior::Continue; })
57 Если (!bHasChildren)
59   Вызывает ClientEditModel.AddObjects({ ResolvedObject })
```

<a id="sym-138967"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AddOwningActorIfHierarchyIsEmpty::__anonb9bc137b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 53 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::AddOwningActorIfHierarchyIsEmpty::__anonb9bc137b0102(auto)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&bHasChildren]
54 Записывает в bHasChildren значение true
55 Возвращает bHasChildren ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138968"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::RemovePropertiesFromClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 63 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::RemovePropertiesFromClient(ConcertSharedSlate::IEditableReplicationStreamModel & ClientEditModel,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property,bool bIsLocalClient)
```

AST · строки 63–102

```
70 Перебор — for (const TSoftObjectPtr<>& Object : Objects)
72   Объявляет — const FSoftObjectPath& ObjectPath = Object.GetUniqueID();
73   Объявляет — const FSoftClassPath ClassPath = ClientEditModel.GetObjectClass(ObjectPath);
74   Вызывает ClientEditModel.RemoveProperties(ObjectPath, { Property })
76   Если (ClientEditModel.HasAnyPropertyAssigned(ObjectPath))
78     Переходит к следующей итерации — continue;
85   Объявляет — const UClass* ObjectClass = ClassPath.IsValid() ? ClassPath.TryLoadClass<UObject>() : nullptr;
86   Вызывает UE_CLOGF(ClassPath.IsValid() && !ObjectClass, LogConcert, Warning, "SAssignPropertyComboBox: Failed to resolve class %ls", *ClassPath.ToString())
87   Объявляет — const bool bIsSubobject = ObjectClass && !ObjectClass->IsChildOf<AActor>();
88   Если (bIsSubobject)
90     Вызывает ClientEditModel.RemoveObjects({ ObjectPath })
97   Если (bIsLocalClient)
99     Вызывает AddOwningActorIfHierarchyIsEmpty(ClientEditModel, ObjectPath)
```

<a id="sym-138969"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::UnassignPropertyFromClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 106 · function

```
requires std::is_invocable_r_v<bool,TShouldRemove,const FGuid &> void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::UnassignPropertyFromClients(const FUnifiedClientView & ClientView,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property,TShouldRemove && ShouldRemoveFromClient)
```

AST · строки 106–123

```
113 Вызывает ClientView.ForEachOnlineClient([&ClientView, &Objects, &Property, &ShouldRemoveFromClient](const FGuid& EndpointId) { const TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> Stream = ClientView.GetEditableClientStreamById(EndpointId); if (Stream && ShouldRemoveFromClient(EndpointId)) { const bool bIsLocalClient = EndpointId == ClientView.GetLocalClient(); RemovePropertiesFromClient(*Stream, Objects, Property, bIsLocalClient); } return EBreakBehavior::Continue; })
```

<a id="sym-138970"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::UnassignPropertyFromClients::__anonb9bc137b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 114 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyModel::UnassignPropertyFromClients::__anonb9bc137b0202(const FGuid& EndpointId)
```

Лямбда AST · строки 114–122

```
113 Захват лямбды — [&ClientView, &Objects, &Property, &ShouldRemoveFromClient]
115 Объявляет — const TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> Stream = ClientView.GetEditableClientStreamById(EndpointId);
116 Если (Stream && ShouldRemoveFromClient(EndpointId))
118   Объявляет — const bool bIsLocalClient = EndpointId == ClientView.GetLocalClient();
119   Вызывает RemovePropertiesFromClient(*Stream, Objects, Property, bIsLocalClient)
121 Возвращает EBreakBehavior::Continue
```

<a id="sym-138971"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 128 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo(const FUnifiedClientView & ClientView,const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property)
```

AST · строки 128–145

```
135 Если (const TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> StreamModel = ClientView.GetEditableClientStreamById(ClientId))
138   Вызывает AssignPropertyModel::UnassignPropertyFromClients(ClientView, Objects, Property, [ClientId](const FGuid& ClientToRemoveFrom){ return ClientId != ClientToRemoveFrom; } )
143   Вызывает AssignPropertyModel::AssignPropertyTo(*StreamModel, Objects, Property)
```

<a id="sym-138972"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo::__anonb9bc137b0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 139 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo::__anonb9bc137b0302(const FGuid& ClientToRemoveFrom)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [ClientId]
139 Возвращает ClientId != ClientToRemoveFrom
```

<a id="sym-138973"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::FAssignPropertyModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 147 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::FAssignPropertyModel(FUnifiedClientView & InClientView,FMultiViewOptions & InViewOptions)
```

AST · строки 147–154

```
148 Инициализирует — : ClientView(InClientView) , ViewOptions(InViewOptions)
151 Вызывает ClientView.OnClientsChanged().AddRaw(this, &FAssignPropertyModel::BroadcastOnOwnershipChanged)
152 Вызывает ClientView.GetStreamCache().OnCacheChanged().AddRaw(this, &FAssignPropertyModel::BroadcastOnOwnershipChanged)
153 Вызывает ViewOptions.OnOptionsChanged().AddRaw(this, &FAssignPropertyModel::BroadcastOnOwnershipChanged)
```

<a id="sym-138974"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::~FAssignPropertyModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 156 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::~FAssignPropertyModel()
```

AST · строки 156–161

```
158 Вызывает ClientView.OnClientsChanged().RemoveAll(this)
159 Вызывает ClientView.GetStreamCache().OnCacheChanged().RemoveAll(this)
160 Вызывает ViewOptions.OnOptionsChanged().RemoveAll(this)
```

<a id="sym-138975"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanChangePropertyFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 164 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanChangePropertyFor(const FGuid & ClientId,FText * Reason) const
```

AST · строки 164–174

```
166 Объявляет — const TOptional<EClientType> ClientType = ClientView.GetClientType(ClientId);
167 Если (!ClientType || !IsOnlineClient(*ClientType))
169   Вызывает SET_REASON(LOCTEXT("ClientDisconnected", "Client is not online."))
170   Возвращает false
173 Возвращает true
```

<a id="sym-138976"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 177 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear(TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

AST · строки 177–199

```
179 Объявляет — bool bIsAssignedToAnyClient = false;
180 Вызывает ClientView.ForEachOnlineClient([this, &Objects, &Property, &bIsAssignedToAnyClient](const FGuid& EndpointId) { const TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> StreamModel = ClientView.GetClientStreamById(EndpointId); check(StreamModel); for (const TSoftObjectPtr<>& EditedObject : Objects) { if (bIsAssignedToAnyClient) { break; } const bool bHasProperty = StreamModel->HasProperty(EditedObject.GetUniqueID(), Property); bIsAssignedToAnyClient |= bHasProperty; } return bIsAssignedToAnyClient ? EBreakBehavior::Break : EBreakBehavior::Continue; })
198 Возвращает bIsAssignedToAnyClient
```

<a id="sym-138977"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear::__anonb9bc137b0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 181 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear::__anonb9bc137b0402(const FGuid& EndpointId)
```

Лямбда AST · строки 181–197

```
180 Захват лямбды — [this, &Objects, &Property, &bIsAssignedToAnyClient]
182 Объявляет — const TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> StreamModel = ClientView.GetClientStreamById(EndpointId);
183 Вызывает check(StreamModel)
185 Перебор — for (const TSoftObjectPtr<>& EditedObject : Objects)
187   Если (bIsAssignedToAnyClient)
189     Выходит из ближайшего цикла или switch — break;
192   Объявляет — const bool bHasProperty = StreamModel->HasProperty(EditedObject.GetUniqueID(), Property);
193   Обновляет bIsAssignedToAnyClient операцией |= с bHasProperty
196 Возвращает bIsAssignedToAnyClient ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-138978"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::GetPropertyOwnershipState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 201 · function

```
EPropertyOnObjectsOwnershipState UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::GetPropertyOwnershipState(const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

AST · строки 201–231

```
203 Объявляет — const TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> StreamModel = ClientView.GetClientStreamById(ClientId);
204 Объявляет — const TOptional<EClientType> ClientType = ClientView.GetClientType(ClientId);
206 Если (!ClientType || !IsOnlineClient(*ClientType) || !StreamModel)
208   Возвращает EPropertyOnObjectsOwnershipState::NotOwnedOnAllObjects
211 Объявляет — EPropertyOnObjectsOwnershipState Result = EPropertyOnObjectsOwnershipState::Mixed;
212 Перебор — for (const TSoftObjectPtr<>& ObjectPath : Objects)
214   Объявляет — const bool bHasProperty = StreamModel->HasProperty(ObjectPath.GetUniqueID(), Property);
215   Объявляет — const EPropertyOnObjectsOwnershipState ExpectedState = bHasProperty ? EPropertyOnObjectsOwnershipState::OwnedOnAllObjects : EPropertyOnObjectsOwnershipState::NotOwnedOnAllObjects;
219   Если (Result == EPropertyOnObjectsOwnershipState::Mixed)
221     Записывает в Result значение ExpectedState
222     Переходит к следующей итерации — continue;
225   Если (Result != ExpectedState)
227     Возвращает EPropertyOnObjectsOwnershipState::Mixed
230 Возвращает Result
```

<a id="sym-138979"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::TogglePropertyFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 233 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::TogglePropertyFor(const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

AST · строки 233–264

```
240 Если (!ClientView.GetEditableClientStreamById(ClientId))
242   Завершает вызов без значения
245 Объявляет — const FText TransactionText = FText::Format( LOCTEXT("AllClientsAssignFmt", "Assign {0} property"), FText::FromString(Property.ToString(FConcertPropertyChain::EToStringMethod::LeafProperty)) );
249 Объявляет — FScopedTransaction Transaction(TransactionText);
251 Объявляет — const EPropertyOnObjectsOwnershipState OwnershipState = GetPropertyOwnershipState(ClientId, Objects, Property);
252 Объявляет — const bool bRemovePropertyFromEditedClient = OwnershipState == EPropertyOnObjectsOwnershipState::OwnedOnAllObjects;
255 Если (bRemovePropertyFromEditedClient)
258   Вызывает ClearProperty(Objects, Property)
260 Иначе
262   Вызывает AssignPropertyTo(ClientView, ClientId, Objects, Property)
```

<a id="sym-138980"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 266 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty(TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

AST · строки 266–278

```
268 Если (CanClear(Objects, Property))
270   Объявляет — const FText TransactionText = FText::Format( LOCTEXT("ClearAllClientsFmt", "Clear {0} property"), FText::FromString(Property.ToString(FConcertPropertyChain::EToStringMethod::LeafProperty)) );
274   Объявляет — FScopedTransaction Transaction(TransactionText);
276   Вызывает AssignPropertyModel::UnassignPropertyFromClients(ClientView, Objects, Property, [](auto&){ return true; })
```

<a id="sym-138981"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty::__anonb9bc137b0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 276 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty::__anonb9bc137b0502(auto&)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — []
276 Возвращает true
```

<a id="sym-138982"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 280 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient(const FConcertPropertyChain & DisplayedProperty,const TArray<TSoftObjectPtr<>> & EditedObjects,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

AST · строки 280–298

```
286 Объявляет — const EClientEnumerationMode Mode = ViewOptions.ShouldShowOfflineClients() ? EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients : EClientEnumerationMode::SkipOfflineClients;
289 Перебор — for (const TSoftObjectPtr<>& Object : EditedObjects)
291   Вызывает ClientView.GetStreamCache().EnumerateClientsWithObjectAndProperty( Object.ToSoftObjectPath(), DisplayedProperty, [&Callback](const FGuid& ClientId){ return Callback(ClientId); }, Mode )
```

<a id="sym-138983"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient::__anonb9bc137b0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.cpp, строка 294 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient::__anonb9bc137b0602(const FGuid& ClientId)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [&Callback]
294 Возвращает Callback(ClientId)
```

<a id="sym-138984"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 40 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::AssignPropertyTo(const FUnifiedClientView & ClientView,const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property)
```

[Разбор связанной реализации](symbols-0139.md#sym-138971)

Комментарий исходника

```
Assigns the property to the given client and unassigns it from all others.
```

<a id="sym-138985"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::FAssignPropertyModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 47 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::FAssignPropertyModel(FUnifiedClientView & InClientView UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-138986"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::~FAssignPropertyModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 48 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::~FAssignPropertyModel()
```

[Разбор связанной реализации](symbols-0139.md#sym-138974)

<a id="sym-138987"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanChangePropertyFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 51 · prototype

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanChangePropertyFor(const FGuid & ClientId,FText * Reason=nullptr) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138975)

Комментарий исходника

```
@return Whether property ownership can be changed for the given client.
```

<a id="sym-138988"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 53 · prototype

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::CanClear(TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138976)

Комментарий исходника

```
@return Whether it is valid to call ClearProperty with this parameters.
```

<a id="sym-138989"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::GetPropertyOwnershipState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 55 · prototype

```
EPropertyOnObjectsOwnershipState UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::GetPropertyOwnershipState(const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138978)

Комментарий исходника

```
@return How the property is owned by ClientId
```

<a id="sym-138990"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::TogglePropertyFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 58 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::TogglePropertyFor(const FGuid & ClientId,TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138979)

Комментарий исходника

```
Assigns the property to ClientId or unassigns it. Removes the property from all other clients in both cases.
```

<a id="sym-138991"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 60 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ClearProperty(TConstArrayView<TSoftObjectPtr<>> Objects,const FConcertPropertyChain & Property) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138980)

Комментарий исходника

```
Removes the property from all clients.
```

<a id="sym-138992"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 63 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::ForEachAssignedClient(const FConcertPropertyChain & DisplayedProperty,const TArray<TSoftObjectPtr<>> & EditedObjects,TFunctionRef<EBreakBehavior (const FGuid & ClientId)> Callback) const
```

[Разбор связанной реализации](symbols-0139.md#sym-138982)

Комментарий исходника

```
Iterates every client that has DisplayedProperty assigned for any of EditedObjects.
```

<a id="sym-138993"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::OnOwnershipChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 70 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::OnOwnershipChanged()
```

Границы Ctags · строки 70–70

```
70 Возвращает OnOwnershipChangedDelegate
```

<a id="sym-138994"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::BroadcastOnOwnershipChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/AssignPropertyModel.h, строка 86 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignPropertyModel::BroadcastOnOwnershipChanged() const
```

Передаёт управление OnOwnershipChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает OnOwnershipChangedDelegate.Broadcast()
```

<a id="sym-138995"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumnUtils::ForEachClientAssignedToProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 21 · function

```
requires std::is_invocable_v<TLambda,const FGuid &> void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumnUtils::ForEachClientAssignedToProperty(const TArray<TSoftObjectPtr<>> & Objects,const FConcertPropertyChain & Property,const FUnifiedClientView & ClientView,const ConcertSharedSlate::IMultiReplicationStreamEditor & MultiEditor,TLambda && Callback)
```

AST · строки 21–49

```
29 Вызывает MultiEditor.GetMultiStreamModel().ForEachStream( [&Objects, &Property, &ClientView, &Callback](const TSharedRef<ConcertSharedSlate::IReplicationStreamModel>& Stream) { for (const TSoftObjectPtr<>& Object : Objects) { if (!Stream->HasProperty(Object.ToSoftObjectPath() , Property)) { continue; } const TOptional<FGuid> ClientEndpointId = FindClientIdByStream(ClientView, *Stream); if (ensure(ClientEndpointId)) { Callback(*ClientEndpointId); return EBreakBehavior::Continue; } } return EBreakBehavior::Continue; } )
```

<a id="sym-138996"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumnUtils::ForEachClientAssignedToProperty::__anone62ddbe90102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 31 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumnUtils::ForEachClientAssignedToProperty::__anone62ddbe90102(const TSharedRef<ConcertSharedSlate::IReplicationStreamModel>& Stream)
```

Лямбда AST · строки 31–47

```
30 Захват лямбды — [&Objects, &Property, &ClientView, &Callback]
32 Перебор — for (const TSoftObjectPtr<>& Object : Objects)
34   Если (!Stream->HasProperty(Object.ToSoftObjectPath() , Property))
36     Переходит к следующей итерации — continue;
39   Объявляет — const TOptional<FGuid> ClientEndpointId = FindClientIdByStream(ClientView, *Stream);
40   Если (ensure(ClientEndpointId))
42     Вызывает Callback(*ClientEndpointId)
43     Возвращает EBreakBehavior::Continue
46 Возвращает EBreakBehavior::Continue
```

<a id="sym-138997"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 56 · function

```
ConcertSharedSlate::FPropertyColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn(TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamEditor,FUnifiedClientView & InClientView,FMultiViewOptions & InViewOptions,const int32 InColumnsSortPriority)
```

AST с фрагментами · строки 56–154

```
63 Объявляет — using namespace ConcertSharedSlate;
64 Операция — class FPropertyColumn_AssignPropertyColumn : public IPropertyTreeColumn { public: FPropertyColumn_AssignPropertyColumn( TAttribute<TSharedPtr<IMultiReplicationStreamEditor>> MultiStreamEditor, FUnifiedClientView& ClientView UE_LIFETIMEBOUND, FMultiViewOptions& InViewOptions UE_LIFETIMEBOUND ) : MultiStreamEditor(MoveTemp(MultiStreamEditor)) , Model(ClientView, InViewOptions) , ClientView(ClientView) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(AssignPropertyColumnId) .DefaultLabel(LOCTEXT("Owner.Label", "Author")) .ToolTipText(LOCTEXT("Owner.ToolTip", "Client that should replicate this property")) .FillSized(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Property.OwnerSize"))); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { const TArray<TSoftObjectPtr<>> DisplayedObjects = InArgs.RowItem.RowData.GetContextObjects(); return SNew(SAssignPropertyComboBox, Model, ClientView) .DisplayedProperty(InArgs.RowItem.RowData.GetProperty()) .EditedObjects(DisplayedObjects) .HighlightText(InArgs.HighlightText) .OnPropertyAssignmentChanged_Lambda([this]() { if (const TSharedPtr<IMultiReplicationStreamEditor> Editor = MultiStreamEditor.Get()) { Editor->GetEditorBase().RequestPropertyColumnResort(AssignPropertyColumnId); } }); } virtual void PopulateSearchString(const FPropertyTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { AssignPropertyColumnUtils::ForEachClientAssignedToProperty( InItem.RowData.GetContextObjects(), InItem.RowData.GetProperty(), ClientView, *MultiStreamEditor.Get(), [this, &InOutSearchStrings](const FGuid& ClientId) { InOutSearchStrings.Add(GetClientDisplayString(ClientView, ClientId)); }); } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const FPropertyTreeRowContext& Left, const FPropertyTreeRowContext& Right) const override { const TOptional<FString> LeftClientDisplayString = SAssignPropertyComboBox::GetDisplayString( Model, ClientView, Left.RowData.GetProperty(), Left.RowData.GetContextObjects() ); const TOptional<FString> RightClientDisplayString = SAssignPropertyComboBox::GetDisplayString( Model, ClientView, Right.RowData.GetProperty(), Right.RowData.GetContextObjects() ); if (LeftClientDisplayString && RightClientDisplayString) { return *LeftClientDisplayString < *RightClientDisplayString; } // Our rule: set < unset. This way unassigned appears last. return LeftClientDisplayString.IsSet() && !RightClientDisplayString.IsSet(); } private: /** Used to refresh the sort state of the editor, if sorting by this column. */ const TAttribute<TSharedPtr<IMultiReplicationStreamEditor>> MultiStreamEditor; /** The model the view displays. */ FAssignPropertyModel Model; /** Used to get display information about clients. */ FUnifiedClientView& ClientView; }
144 Вызывает check(InMultiStreamEditor.IsBound() || InMultiStreamEditor.IsSet())
145 Возвращает { TReplicationColumnDelegates<FPropertyTreeRowContext>::FCreateColumn::CreateLambda( [MultiStreamEditor = MoveTemp(InMultiStreamEditor), &InClientView, &InViewOptions]() { return MakeShared<FPropertyColumn_AssignPropertyColumn>(MultiStreamEditor, InClientView, InViewOptions); }), AssignPropertyColumnId, { InColumnsSortPriority } }
```

<a id="sym-138998"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 68 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn(TAttribute<TSharedPtr<IMultiReplicationStreamEditor>> MultiStreamEditor,FUnifiedClientView & ClientView UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND)
```

AST · строки 68–76

```
73 Инициализирует — : MultiStreamEditor(MoveTemp(MultiStreamEditor)) , Model(ClientView, InViewOptions) , ClientView(ClientView)
76 Пустое тело функции.
```

<a id="sym-138999"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 78 · function

```
SHeaderRow::FColumn::FArguments UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::CreateHeaderRowArgs() const
```

AST · строки 78–84

```
80 Возвращает SHeaderRow::Column(AssignPropertyColumnId) .DefaultLabel(LOCTEXT("Owner.Label", "Author")) .ToolTipText(LOCTEXT("Owner.ToolTip", "Client that should replicate this property")) .FillSized(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Property.OwnerSize")))
```

<a id="sym-139000"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::GenerateColumnWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 86 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 86–100

```
88 Объявляет — const TArray<TSoftObjectPtr<>> DisplayedObjects = InArgs.RowItem.RowData.GetContextObjects();
89 Возвращает SNew(SAssignPropertyComboBox, Model, ClientView) .DisplayedProperty(InArgs.RowItem.RowData.GetProperty()) .EditedObjects(DisplayedObjects) .HighlightText(InArgs.HighlightText) .OnPropertyAssignmentChanged_Lambda([this]() { if (const TSharedPtr<IMultiReplicationStreamEditor> Editor = MultiStreamEditor.Get()) { Editor->GetEditorBase().RequestPropertyColumnResort(AssignPropertyColumnId); } })
```

